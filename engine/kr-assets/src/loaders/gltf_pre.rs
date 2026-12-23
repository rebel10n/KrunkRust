// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/gltf_pre.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=193 | chunks=5
#[allow(dead_code)]
struct Locals9860B0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: u64,
    i: i64,
    result: i64,
    v10: u32,
    v100: f32,
    v101: u32,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: f32,
    v106: u32,
    v107: i128,
    v108: i128,
    v109: f32,
    v11: u64,
    v110: u32,
    v111: u32,
    v112: i128,
    v113: i128,
    v114: f32,
    v115: i32,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: f32,
    v12: u64,
    v120: i32,
    v121: i128,
    v122: i128,
    v123: f32,
    v124: i32,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i32,
    v129: i128,
    v13: u64,
    v130: i128,
    v131: f32,
    v132: i32,
    v133: i128,
    v134: i128,
    v135: f32,
    v136: i32,
    v137: f32,
    v138: i32,
    v139: i32,
    v14: bool,
    v140: f32,
    v141: i32,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: u32,
    v146: f32,
    v147: i32,
    v148: i128,
    v149: i32,
    v15: i64,
    v150: i128,
    v151: f32,
    v152: i32,
    v153: i128,
    v154: i128,
    v155: f32,
    v156: i32,
    v157: f32,
    v158: i32,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: u32,
    v169: i128,
    v17: u64,
    v170: i128,
    v171: i128,
    v172: f32,
    v173: u32,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: f32,
    v178: u32,
    v179: i128,
    v18: i64,
    v180: f32,
    v181: u32,
    v182: i128,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: u32,
    v187: i128,
    v188: i128,
    v189: f32,
    v19: i64,
    v190: u32,
    v191: i128,
    v192: i128,
    v193: f32,
    v194: u32,
    v195: f32,
    v196: u32,
    v197: i128,
    v198: u32,
    v199: i128,
    v20: u32,
    v200: f32,
    v201: u32,
    v202: i128,
    v203: i128,
    v204: i128,
    v205: f32,
    v206: u32,
    v207: i128,
    v208: i128,
    v209: f32,
    v21: u32,
    v210: u32,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: u32,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: u32,
    v220: i128,
    v221: f32,
    v222: u32,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: f32,
    v227: u32,
    v228: i128,
    v229: i128,
    v23: u32,
    v230: i128,
    v231: f32,
    v232: u32,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: u32,
    v238: i128,
    v239: f32,
    v24: u32,
    v240: u32,
    v241: i128,
    v242: i128,
    v243: f32,
    v244: u32,
    v245: i128,
    v246: f32,
    v247: u32,
    v248: i128,
    v249: u32,
    v25: u32,
    v250: i128,
    v251: i128,
    v252: f32,
    v253: u32,
    v254: i128,
    v255: f32,
    v256: u32,
    v257: i128,
    v258: i128,
    v259: f32,
    v26: u32,
    v260: u32,
    v261: i128,
    v262: u32,
    v263: i128,
    v264: i128,
    v265: f32,
    v266: u32,
    v267: i128,
    v269: i128,
    v27: u32,
    v270: i128,
    v271: i128,
    v272: i128,
    v273: f32,
    v274: u32,
    v275: i32,
    v276: f32,
    v277: f32,
    v278: f32,
    v279: i32,
    v28: i128,
    v280: f32,
    v281: i32,
    v282: bool,
    v283: f32,
    v284: i32,
    v285: i128,
    v286: f32,
    v287: f32,
    v288: f32,
    v289: f32,
    v29: u32,
    v290: i64,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: f32,
    v296: u32,
    v297: i32,
    v298: f32,
    v299: f32,
    v30: u32,
    v300: f32,
    v301: i32,
    v302: f32,
    v303: i32,
    v304: f32,
    v305: i128,
    v306: f32,
    v307: f32,
    v308: f32,
    v309: f32,
    v31: u32,
    v310: i64,
    v311: i128,
    v312: i128,
    v313: i128,
    v314: i128,
    v315: i128,
    v316: i128,
    v317: u32,
    v318: u32,
    v319: u32,
    v32: u32,
    v320: u32,
    v321: u32,
    v322: u32,
    v323: u32,
    v324: i128,
    v325: i128,
    v326: i128,
    v327: i128,
    v328: i128,
    v329: i128,
    v33: i128,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i64,
    v338: u64,
    v339: i64,
    v34: i128,
    v340: i64,
    v341: u64,
    v342: i128,
    v343: i128,
    v344: i128,
    v345: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: i128,
    v40: u32,
    v41: u32,
    v42: u32,
    v43: u32,
    v44: u32,
    v45: u32,
    v46: u32,
    v47: u32,
    v48: i128,
    v49: u32,
    v50: u32,
    v51: u32,
    v52: u32,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v70: i128,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: u64,
    v90: i128,
    v91: i128,
    v92: u32,
    v93: i128,
    v94: i128,
    v95: f32,
    v96: u32,
    v97: u32,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/5 | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9860b0_part0(l: &mut Locals9860B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v6 = l.a1;
            return Some(if (((l.a5 as i64) != 8_i64) && ((l.a5 as i64) != 4_i64)) { 1 } else { 6 });
        }
        1 => {
            l.result = malloc(&[17_i64]);
            return Some(if (l.result != 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = qmemcpy(&[l.result, ("octahedral stride".as_ptr() as i64), 17_i64]);
            return Some(9);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_16c973(&[1_i64, 17_i64]);
            let _ = sub_172658(&[5_i64, 5_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            return Some(if ((l.a3 as i64) < (l.a4.wrapping_mul((l.a5 as i64)))) { 7 } else { 13 });
        }
        7 => {
            l.result = malloc(&[17_i64]);
            return Some(if (l.result != 0_i64) { 8 } else { 11 });
        }
        8 => {
            let _ = qmemcpy(&[l.result, ("octahedral buffer".as_ptr() as i64), 17_i64]);
            return Some(9);
        }
        9 => {
            let _ = (l.v6, 17_i64);
            let _ = ((l.v6.wrapping_add(1_i64)), l.result);
            let _ = ((l.v6.wrapping_add(2_i64)), 17_i64);
            l._ret = l.result;
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(5);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((((l.a5 as i64) | (l.a3 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 14 } else { 19 });
        }
        14 => {
            l.result = ({ let _d = (l.a5 as i64); if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_div(_d) } });
            l.v9 = (({ let _d = (l.a5 as i64); if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if (l.a4 == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(191);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(21);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v10 = ((l.a3 as i64) as u32);
            l.v9 = (({ let _d = (l.a5 as i64); if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_rem(_d) } }) as u64);
            l.result = ({ let _d = (l.a5 as i64); if _d == 0 { 0_i64 } else { (l.v10 as i64).wrapping_div(_d) } });
            return Some(if (l.a4 != 0_i64) { 20 } else { 190 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v11 = (((l.a3 as i64).wrapping_sub((l.v9 as i64))) as u64);
            return Some(if ((l.a5 as i64) != 4_i64) { 22 } else { 55 });
        }
        22 => {
            l.v290 = (l.a2.wrapping_add(4_i64));
            l.result = 2147483647_i64;
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 54 });
        }
        24 => {
            l.v282 = ((if ((l.v11 as i64) < (l.a5 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v11 = ((l.v11 as i64).wrapping_sub((l.a5 as i64)) as u64);
            return Some(if ((l.v282 as i64) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(191);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v304 = ((l.v290.wrapping_sub(2_i64)) as f32);
            l.v305 = (0_i64 as i128);
            let _ = (((l.v305 as i64).wrapping_add(0_i64)), ((l.v290.wrapping_sub(fabs(&[(l.v304 as i64)]))).wrapping_sub(fabs(&[(l.v290.wrapping_sub(1_i64))]))));
            l.v306 = ((_mm_andnot_ps(&[_mm_cmple_ss(&[0_i64, (l.v305 as i64)]), (l.v305 as i64)]).wrapping_add(0_i64)) as f32);
            l.v307 = (((l.v306 as i64).wrapping_neg()) as f32);
            l.v308 = (((l.v306 as i64).wrapping_neg()) as f32);
            return Some(if (((l.v290.wrapping_sub(3_i64)) & 128_i64) != 0_i64) { 28 } else { 32 });
        }
        28 => {
            return Some(if (((l.v290.wrapping_sub(1_i64)) & 128_i64) != 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(34);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(40);
        }
        32 => {
            l.v308 = ((l.v306 as i64) as f32);
            return Some(if (((l.v290.wrapping_sub(1_i64)) & 128_i64) != 0_i64) { 33 } else { 39 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v309 = (((0.5_f64).to_bits() as i64) as f32);
            return Some(if (((l.v305 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(42);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(44);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9860b0_part1(l: &mut Locals9860B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v307 = ((l.v306 as i64) as f32);
            l.v309 = (((0.5_f64).to_bits() as i64) as f32);
            return Some(if (((l.v305 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 41 } else { 43 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v309 = (((-0.5_f64).to_bits() as i64) as f32);
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.a4 = (l.a4 as i64).wrapping_sub(1_i64) as i64;
            let _ = (((l.v291 as i64).wrapping_add(0_i64)), ((l.v308 as i64).wrapping_add((l.v304 as i64))));
            let _ = (((l.v292 as i64).wrapping_add(0_i64)), ((l.v307 as i64).wrapping_add((l.v290.wrapping_sub(1_i64)))));
            l.v293 = (_mm_cmpgt_ss(&[0_i64, (l.v291 as i64)]) as i128);
            l.v294 = (_mm_cmpgt_ss(&[0_i64, (l.v292 as i64)]) as i128);
            l.v295 = (({ let _d = fsqrt(&[((((l.v305 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v305 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v292 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v292 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v291 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v291 as i64).wrapping_add(0_i64))))))))]); if _d == 0 { 0_i64 } else { ((32767.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f32);
            l.v296 = ((((l.v293 as i64).wrapping_add(0_i64)) & 3204448256_i64) as u32);
            let _ = (((l.v292 as i64).wrapping_add(0_i64)), ((((l.v292 as i64).wrapping_add(0_i64)).wrapping_mul((l.v295 as i64))).wrapping_add(((((_mm_andnot_ps(&[(l.v294 as i64), 1056964608_i64]).wrapping_add(0_i64)) | (((l.v294 as i64).wrapping_add(0_i64)) & 3204448256_i64)) as u32) as i64))));
            l.v297 = (((l.v292 as i64).wrapping_add(0_i64)) as i32);
            l.v298 = ((_mm_andnot_ps(&[(l.v293 as i64), 1056964608_i64]).wrapping_add(0_i64)) as f32);
            return Some(if (((l.v292 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 45 } else { 46 });
        }
        45 => {
            l.v297 = ((((((l.v297 as i64) >> 16) << 16) | ((-1_i64 as u16) as i64))) as i32);
            return Some(46);
        }
        46 => {
            l.v299 = ((((l.v305 as i64).wrapping_add(0_i64)).wrapping_mul((l.v295 as i64))) as f32);
            l.v300 = ((((l.v295 as i64).wrapping_mul(((l.v291 as i64).wrapping_add(0_i64)))).wrapping_add(((((((l.v298 as i64) as u32) as i64) | (l.v296 as i64)) as u32) as i64))) as f32);
            l.v301 = ((l.v300 as i64) as i32);
            l.v302 = (((l.v299 as i64).wrapping_add((l.v309 as i64))) as f32);
            return Some(if ((l.v300 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 47 } else { 48 });
        }
        47 => {
            l.v301 = ((((((l.v301 as i64) >> 16) << 16) | ((-1_i64 as u16) as i64))) as i32);
            return Some(48);
        }
        48 => {
            l.v303 = ((l.v302 as i64) as i32);
            return Some(if ((l.v302 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 49 } else { 50 });
        }
        49 => {
            l.v303 = ((((((l.v303 as i64) >> 16) << 16) | ((-1_i64 as u16) as i64))) as i32);
            return Some(50);
        }
        50 => {
            let _ = ((l.v290.wrapping_sub(2_i64)), (l.v301 as i64));
            let _ = ((l.v290.wrapping_sub(1_i64)), (l.v297 as i64));
            let _ = (l.v290, (l.v303 as i64));
            l.v290 = (l.v290.wrapping_add((l.a5 as i64)));
            return Some(if (l.a4 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(191);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(23);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v12 = (((l.v11 as i64).wrapping_shr((2_i64 as u32))) as u64);
            return Some(if (((l.v11 as i64).wrapping_shr((2_i64 as u32))) >= (l.a4.wrapping_sub(1_i64))) { 56 } else { 57 });
        }
        56 => {
            l.v12 = ((l.a4.wrapping_sub(1_i64)) as u64);
            return Some(57);
        }
        57 => {
            return Some(if ((l.v12 as i64) >= 16_i64) { 58 } else { 159 });
        }
        58 => {
            l.v340 = l.a1;
            l.v13 = (((l.v12 as i64).wrapping_add(1_i64)) as u64);
            l.v14 = ((if ((((l.v12 as i64).wrapping_add(1_i64)) & 15_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v15 = (((l.v12 as i64).wrapping_add(1_i64)) & 15_i64);
            l.v16 = 16_i64;
            return Some(if (!((l.v14 as i64) != 0_i64)) { 59 } else { 60 });
        }
        59 => {
            l.v16 = l.v15;
            return Some(60);
        }
        60 => {
            l.v17 = (((l.v13 as i64).wrapping_sub(l.v16)) as u64);
            l.v339 = (l.a4.wrapping_sub((l.v17 as i64)));
            l.v341 = ((l.v17 as i64) as u64);
            l.v337 = (l.a2.wrapping_add((4_i64.wrapping_mul((l.v17 as i64)))));
            l.v338 = (((l.v11 as i64).wrapping_sub((4_i64.wrapping_mul((l.v17 as i64))))) as u64);
            l.v18 = (l.a2.wrapping_add(62_i64));
            l.v19 = 0_i64;
            l.v310 = l.v18;
            return Some(61);
        }
        61 => {
            l.v20 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(2_i64)))) as u32);
            l.v21 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(6_i64)))) as u32);
            l.v22 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(10_i64)))) as u32);
            l.v23 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(14_i64)))) as u32);
            l.v24 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(18_i64)))) as u32);
            l.v25 = ((l.v18.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(22_i64)))) as u32);
            l.v26 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(26_i64)))) as u32);
            l.v27 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(30_i64)))) as u32);
            l.v28 = (_mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v27 as i64)]), _mm_cvtsi32_si128(&[(l.v26 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v25 as i64)]), _mm_cvtsi32_si128(&[(l.v24 as i64)])])]), _mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v23 as i64)]), _mm_cvtsi32_si128(&[(l.v22 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v21 as i64)]), _mm_cvtsi32_si128(&[(l.v20 as i64)])])])]) as i128);
            l.v29 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(34_i64)))) as u32);
            l.v30 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(38_i64)))) as u32);
            l.v31 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(42_i64)))) as u32);
            l.v32 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(46_i64)))) as u32);
            l.v33 = (_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v32 as i64)]), _mm_cvtsi32_si128(&[(l.v31 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v30 as i64)]), _mm_cvtsi32_si128(&[(l.v29 as i64)])])]) as i128);
            l.v34 = (_mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(62_i64))))]), _mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(58_i64))))])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(54_i64))))]), _mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(50_i64))))])])]), (l.v33 as i64)]) as i128);
            l.v35 = (_mm_unpacklo_epi8(&[(l.v33 as i64), (l.v34 as i64)]) as i128);
            l.v36 = (_mm_unpacklo_epi64(&[(l.v34 as i64), (l.v28 as i64)]) as i128);
            l.v324 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[_mm_unpacklo_epi16(&[(l.v28 as i64), (l.v35 as i64)]), 24_i64])]) as i128);
            l.v37 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v32 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v31 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v30 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v29 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v38 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v27 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v26 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v25 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v24 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v39 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v23 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v22 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v21 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v20 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v40 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(1_i64)))) as u32);
            l.v41 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(5_i64)))) as u32);
            l.v42 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(9_i64)))) as u32);
            l.v43 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(13_i64)))) as u32);
            l.v44 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(17_i64)))) as u32);
            l.v45 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(21_i64)))) as u32);
            l.v46 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(25_i64)))) as u32);
            l.v47 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(29_i64)))) as u32);
            l.v48 = (_mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v47 as i64)]), _mm_cvtsi32_si128(&[(l.v46 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v45 as i64)]), _mm_cvtsi32_si128(&[(l.v44 as i64)])])]), _mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v43 as i64)]), _mm_cvtsi32_si128(&[(l.v42 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v41 as i64)]), _mm_cvtsi32_si128(&[(l.v40 as i64)])])])]) as i128);
            l.v49 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(33_i64)))) as u32);
            l.v50 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(37_i64)))) as u32);
            l.v51 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(41_i64)))) as u32);
            l.v52 = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(45_i64)))) as u32);
            l.v53 = (_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(53_i64))))]), _mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(49_i64))))])]) as i128);
            l.v54 = (_mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(61_i64))))]), _mm_cvtsi32_si128(&[(l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(57_i64))))])]), (l.v53 as i64)]), _mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v52 as i64)]), _mm_cvtsi32_si128(&[(l.v51 as i64)])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v50 as i64)]), _mm_cvtsi32_si128(&[(l.v49 as i64)])])])]) as i128);
            l.v55 = (_mm_unpacklo_epi8(&[(l.v53 as i64), (l.v54 as i64)]) as i128);
            l.v56 = (_mm_unpacklo_epi64(&[(l.v54 as i64), (l.v48 as i64)]) as i128);
            l.v333 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[_mm_unpacklo_epi16(&[(l.v48 as i64), (l.v55 as i64)]), 24_i64])]) as i128);
            l.v335 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v43 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v42 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v41 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v40 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v331 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v47 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v46 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v45 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v44 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v332 = (_mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v52 as i64).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v51 as i64).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v50 as i64).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v49 as i64).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]) as i128);
            l.v57 = ((l.v38 as i64) as i128);
            l.v58 = (_mm_sub_ps(&[({ let _ = _mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(28_i64)))).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(24_i64)))).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(20_i64)))).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(16_i64)))).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]); _mm_and_ps(&[(l.v38 as i64), 0_i64]) })]) as i128);
            l.v59 = ((l.v37 as i64) as i128);
            l.v60 = (_mm_sub_ps(&[({ let _ = _mm_sub_ps(&[({ let _ = _mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(44_i64)))).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(40_i64)))).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(36_i64)))).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(32_i64)))).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]); _mm_and_ps(&[(l.v37 as i64), 0_i64]) })]); _mm_and_ps(&[(l.v332 as i64), 0_i64]) })]) as i128);
            l.v61 = (_mm_sub_ps(&[({ let _ = _mm_sub_ps(&[({ let _ = _mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(12_i64)))).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(8_i64)))).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(4_i64)))).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v310.wrapping_add((4_i64.wrapping_mul(l.v19)))).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]); _mm_and_ps(&[(l.v39 as i64), 0_i64]) })]); _mm_and_ps(&[(l.v335 as i64), 0_i64]) })]) as i128);
            l.v311 = (_mm_sub_ps(&[({ let _ = _mm_sub_ps(&[({ let _ = _mm_cvtepi32_ps(&[_mm_srai_epi32(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[({ let _ = _mm_insert_epi16(&[0_i64, ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(60_i64)))).wrapping_shl((8_i64 as u32))); 1_i64 })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(56_i64)))).wrapping_shl((8_i64 as u32))); 3_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(52_i64)))).wrapping_shl((8_i64 as u32))); 5_i64 }) })]); ({ let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(48_i64)))).wrapping_shl((8_i64 as u32))); 7_i64 }) })]); 24_i64 })])]); _mm_and_ps(&[(l.v324 as i64), 0_i64]) })]); _mm_and_ps(&[(l.v333 as i64), 0_i64]) })]) as i128);
            l.v336 = (_mm_cmple_ps(&[0_i64, (l.v311 as i64)]) as i128);
            l.v62 = (_mm_cmpgt_epi8(&[0_i64, (l.v36 as i64)]) as i128);
            l.v63 = (_mm_andnot_ps(&[(l.v336 as i64), (l.v311 as i64)]) as i128);
            l.v64 = (_mm_unpacklo_epi8(&[(l.v62 as i64), (l.v62 as i64)]) as i128);
            l.v65 = (_mm_unpacklo_epi16(&[(l.v64 as i64), (l.v64 as i64)]) as i128);
            l.v66 = (_mm_xor_ps(&[(l.v63 as i64), 0_i64]) as i128);
            l.v327 = ((l.v61 as i64) as i128);
            l.v345 = (_mm_cmple_ps(&[0_i64, (l.v61 as i64)]) as i128);
            l.v334 = (_mm_andnot_ps(&[(l.v345 as i64), (l.v61 as i64)]) as i128);
            l.v67 = (_mm_unpackhi_epi8(&[(l.v62 as i64), (l.v62 as i64)]) as i128);
            l.v68 = (_mm_unpackhi_epi16(&[(l.v67 as i64), (l.v67 as i64)]) as i128);
            l.v330 = (_mm_xor_ps(&[(l.v334 as i64), 0_i64]) as i128);
            l.v69 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v68 as i64), (l.v334 as i64)]), _mm_and_ps(&[(l.v330 as i64), (l.v68 as i64)])]) as i128);
            l.v315 = (_mm_sub_ps(&[(l.v58 as i64), _mm_and_ps(&[(l.v331 as i64), 0_i64])]) as i128);
            l.v344 = (_mm_cmple_ps(&[0_i64, (l.v315 as i64)]) as i128);
            l.v70 = (_mm_andnot_ps(&[(l.v344 as i64), (l.v315 as i64)]) as i128);
            l.v71 = (_mm_unpacklo_epi16(&[(l.v67 as i64), (l.v67 as i64)]) as i128);
            l.v72 = (_mm_xor_ps(&[(l.v70 as i64), 0_i64]) as i128);
            l.v313 = ((l.v60 as i64) as i128);
            l.v343 = (_mm_cmple_ps(&[0_i64, (l.v60 as i64)]) as i128);
            l.v73 = (_mm_andnot_ps(&[(l.v343 as i64), (l.v60 as i64)]) as i128);
            l.v74 = (_mm_unpackhi_epi16(&[(l.v64 as i64), (l.v64 as i64)]) as i128);
            l.v75 = (_mm_xor_ps(&[(l.v73 as i64), 0_i64]) as i128);
            l.v76 = (_mm_add_ps(&[_mm_or_ps(&[_mm_andnot_ps(&[(l.v65 as i64), (l.v63 as i64)]), _mm_and_ps(&[(l.v66 as i64), (l.v65 as i64)])]), (l.v324 as i64)]) as i128);
            l.v77 = (_mm_add_ps(&[_mm_or_ps(&[_mm_andnot_ps(&[(l.v74 as i64), (l.v73 as i64)]), _mm_and_ps(&[(l.v75 as i64), (l.v74 as i64)])]), (l.v59 as i64)]) as i128);
            l.v325 = (_mm_add_ps(&[_mm_or_ps(&[_mm_andnot_ps(&[(l.v71 as i64), (l.v70 as i64)]), _mm_and_ps(&[(l.v72 as i64), (l.v71 as i64)])]), (l.v57 as i64)]) as i128);
            l.v342 = (_mm_add_ps(&[(l.v69 as i64), (l.v39 as i64)]) as i128);
            l.v78 = (_mm_cmpgt_epi8(&[0_i64, (l.v56 as i64)]) as i128);
            l.v79 = (_mm_unpacklo_epi8(&[(l.v78 as i64), (l.v78 as i64)]) as i128);
            l.v80 = (_mm_unpacklo_epi16(&[(l.v79 as i64), (l.v79 as i64)]) as i128);
            l.v81 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v80 as i64), (l.v63 as i64)]), _mm_and_ps(&[(l.v66 as i64), (l.v80 as i64)])]) as i128);
            l.v82 = (_mm_unpackhi_epi8(&[(l.v78 as i64), (l.v78 as i64)]) as i128);
            l.v83 = (_mm_unpacklo_epi16(&[(l.v82 as i64), (l.v82 as i64)]) as i128);
            l.v84 = (_mm_unpackhi_epi16(&[(l.v79 as i64), (l.v79 as i64)]) as i128);
            l.v85 = (_mm_add_ps(&[(l.v81 as i64), (l.v333 as i64)]) as i128);
            l.v86 = (_mm_add_ps(&[_mm_or_ps(&[_mm_andnot_ps(&[(l.v84 as i64), (l.v73 as i64)]), _mm_and_ps(&[(l.v75 as i64), (l.v84 as i64)])]), (l.v332 as i64)]) as i128);
            l.v87 = (_mm_add_ps(&[_mm_or_ps(&[_mm_andnot_ps(&[(l.v83 as i64), (l.v70 as i64)]), _mm_and_ps(&[(l.v72 as i64), (l.v83 as i64)])]), (l.v331 as i64)]) as i128);
            l.v88 = (_mm_cmpnle_ps(&[0_i64, (l.v85 as i64)]) as i128);
            l.v89 = (_mm_div_ps(&[0_i64, _mm_sqrt_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v311 as i64), (l.v311 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[(l.v85 as i64), (l.v85 as i64)]), _mm_mul_ps(&[(l.v76 as i64), (l.v76 as i64)])])])])]) as i128);
            l.v90 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v85 as i64), (l.v89 as i64)]), _mm_or_ps(&[_mm_andnot_ps(&[(l.v88 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v88 as i64)])])]) as i128);
            l.v91 = (_mm_cmpnle_ps(&[0_i64, (l.v86 as i64)]) as i128);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), (_mm_shuffle_ps(&[(l.v90 as i64), (l.v90 as i64), 255_i64]).wrapping_add(0_i64)));
            l.v92 = (((l.v71 as i64).wrapping_add(0_i64)) as u32);
            l.v93 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v91 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v91 as i64)])]) as i128);
            return Some(if (((l.v71 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 62 } else { 63 });
        }
        62 => {
            l.v92 = (2147483647_i64 as u32);
            return Some(63);
        }
        63 => {
            l.v94 = (_mm_mul_ps(&[(l.v77 as i64), (l.v77 as i64)]) as i128);
            l.v95 = (_mm_unpackhi_pd(&[(l.v90 as i64), (l.v90 as i64)]) as f32);
            l.v96 = ((l.v95 as i64) as u32);
            return Some(if ((l.v95 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 64 } else { 65 });
        }
        64 => {
            l.v96 = (2147483647_i64 as u32);
            return Some(65);
        }
        65 => {
            l.v97 = (((l.v90 as i64).wrapping_add(0_i64)) as u32);
            l.v98 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v313 as i64), (l.v313 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[(l.v86 as i64), (l.v86 as i64)]), (l.v94 as i64)])]) as i128);
            return Some(if (((l.v90 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 66 } else { 67 });
        }
        66 => {
            l.v97 = (2147483647_i64 as u32);
            return Some(67);
        }
        67 => {
            l.v99 = (_mm_div_ps(&[0_i64, _mm_sqrt_ps(&[(l.v98 as i64)])]) as i128);
            l.v100 = ((_mm_shuffle_ps(&[(l.v90 as i64), (l.v90 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v101 = ((l.v100 as i64) as u32);
            l.v102 = (_mm_mul_ps(&[(l.v86 as i64), (l.v99 as i64)]) as i128);
            return Some(if ((l.v100 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 68 } else { 69 });
        }
        68 => {
            l.v101 = (2147483647_i64 as u32);
            return Some(69);
        }
        69 => {
            l.v103 = (_mm_add_ps(&[(l.v102 as i64), (l.v93 as i64)]) as i128);
            l.v104 = (_mm_cmpnle_ps(&[0_i64, (l.v87 as i64)]) as i128);
            l.v105 = ((_mm_shuffle_ps(&[(l.v103 as i64), (l.v103 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v106 = ((l.v105 as i64) as u32);
            l.v107 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v104 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v104 as i64)])]) as i128);
            return Some(if ((l.v105 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v106 = (2147483647_i64 as u32);
            return Some(71);
        }
        71 => {
            l.v108 = (_mm_mul_ps(&[(l.v325 as i64), (l.v325 as i64)]) as i128);
            l.v109 = (_mm_unpackhi_pd(&[(l.v103 as i64), (l.v103 as i64)]) as f32);
            l.v110 = ((l.v109 as i64) as u32);
            return Some(if ((l.v109 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 72 } else { 73 });
        }
        72 => {
            l.v110 = (2147483647_i64 as u32);
            return Some(73);
        }
        73 => {
            l.v111 = (((l.v103 as i64).wrapping_add(0_i64)) as u32);
            l.v112 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v315 as i64), (l.v315 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[(l.v87 as i64), (l.v87 as i64)]), (l.v108 as i64)])]) as i128);
            return Some(if (((l.v103 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 74 } else { 75 });
        }
        74 => {
            l.v111 = (2147483647_i64 as u32);
            return Some(75);
        }
        75 => {
            l.v113 = (_mm_div_ps(&[0_i64, _mm_sqrt_ps(&[(l.v112 as i64)])]) as i128);
            l.v114 = ((_mm_shuffle_ps(&[(l.v103 as i64), (l.v103 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v115 = ((l.v114 as i64) as i32);
            l.v116 = (_mm_mul_ps(&[(l.v87 as i64), (l.v113 as i64)]) as i128);
            return Some(if ((l.v114 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 76 } else { 77 });
        }
        76 => {
            l.v115 = (2147483647_i64 as i32);
            return Some(77);
        }
        77 => {
            l.v117 = (_mm_add_ps(&[(l.v116 as i64), (l.v107 as i64)]) as i128);
            l.v118 = (_mm_unpackhi_epi16(&[(l.v82 as i64), (l.v82 as i64)]) as i128);
            let _ = (((l.v333 as i64).wrapping_add(0_i64)), (l.v115 as i64));
            l.v119 = ((_mm_shuffle_ps(&[(l.v117 as i64), (l.v117 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v120 = ((l.v119 as i64) as i32);
            l.v121 = (_mm_and_si128(&[_mm_load_si128(&[(l.v330 as i64)]), (l.v118 as i64)]) as i128);
            return Some(if ((l.v119 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 78 } else { 79 });
        }
        78 => {
            l.v120 = (2147483647_i64 as i32);
            return Some(79);
        }
        79 => {
            l.v122 = (_mm_add_ps(&[_mm_or_si128(&[_mm_andnot_si128(&[(l.v118 as i64), (l.v334 as i64)]), (l.v121 as i64)]), (l.v335 as i64)]) as i128);
            let _ = (((l.v335 as i64).wrapping_add(0_i64)), (l.v120 as i64));
            l.v123 = (_mm_unpackhi_pd(&[(l.v117 as i64), (l.v117 as i64)]) as f32);
            l.v124 = ((l.v123 as i64) as i32);
            l.v125 = (_mm_cmpnle_ps(&[0_i64, (l.v122 as i64)]) as i128);
            l.v126 = (_mm_and_ps(&[0_i64, (l.v125 as i64)]) as i128);
            return Some(if ((l.v123 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9860b0_part2(l: &mut Locals9860B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v124 = (2147483647_i64 as i32);
            return Some(81);
        }
        81 => {
            l.v127 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v125 as i64), 0_i64]), (l.v126 as i64)]) as i128);
            let _ = (((l.v334 as i64).wrapping_add(0_i64)), (l.v124 as i64));
            l.v128 = (((l.v117 as i64).wrapping_add(0_i64)) as i32);
            l.v129 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v122 as i64), (l.v122 as i64)]), _mm_mul_ps(&[(l.v342 as i64), (l.v342 as i64)])]) as i128);
            l.v130 = (_mm_mul_ps(&[(l.v327 as i64), (l.v327 as i64)]) as i128);
            return Some(if (((l.v117 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 82 } else { 83 });
        }
        82 => {
            l.v128 = (2147483647_i64 as i32);
            return Some(83);
        }
        83 => {
            let _ = (((l.v332 as i64).wrapping_add(0_i64)), (l.v128 as i64));
            l.v131 = ((_mm_shuffle_ps(&[(l.v117 as i64), (l.v117 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v132 = ((l.v131 as i64) as i32);
            l.v133 = (_mm_div_ps(&[0_i64, _mm_sqrt_ps(&[_mm_add_ps(&[(l.v130 as i64), (l.v129 as i64)])])]) as i128);
            return Some(if ((l.v131 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 84 } else { 85 });
        }
        84 => {
            l.v132 = (2147483647_i64 as i32);
            return Some(85);
        }
        85 => {
            l.v134 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v122 as i64), (l.v133 as i64)]), (l.v127 as i64)]) as i128);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), (l.v132 as i64));
            l.v135 = ((_mm_shuffle_ps(&[(l.v134 as i64), (l.v134 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v136 = ((l.v135 as i64) as i32);
            return Some(if ((l.v135 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 86 } else { 87 });
        }
        86 => {
            l.v136 = (2147483647_i64 as i32);
            return Some(87);
        }
        87 => {
            l.v323 = ((l.v136 as i64) as u32);
            l.v137 = (_mm_unpackhi_pd(&[(l.v134 as i64), (l.v134 as i64)]) as f32);
            l.v138 = ((l.v137 as i64) as i32);
            return Some(if ((l.v137 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 88 } else { 89 });
        }
        88 => {
            l.v138 = (2147483647_i64 as i32);
            return Some(89);
        }
        89 => {
            let _ = (((l.v330 as i64).wrapping_add(0_i64)), (l.v138 as i64));
            l.v139 = (((l.v134 as i64).wrapping_add(0_i64)) as i32);
            return Some(if (((l.v134 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 90 } else { 91 });
        }
        90 => {
            l.v139 = (2147483647_i64 as i32);
            return Some(91);
        }
        91 => {
            l.v322 = ((l.v139 as i64) as u32);
            l.v140 = ((_mm_shuffle_ps(&[(l.v134 as i64), (l.v134 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v141 = ((l.v140 as i64) as i32);
            return Some(if ((l.v140 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 92 } else { 93 });
        }
        92 => {
            l.v141 = (2147483647_i64 as i32);
            return Some(93);
        }
        93 => {
            l.v142 = (_mm_cmpnle_ps(&[0_i64, (l.v76 as i64)]) as i128);
            l.v143 = (_mm_mul_ps(&[(l.v311 as i64), (l.v89 as i64)]) as i128);
            l.v321 = ((l.v141 as i64) as u32);
            l.v144 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v89 as i64), (l.v76 as i64)]), _mm_or_ps(&[_mm_andnot_ps(&[(l.v142 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v142 as i64)])])]) as i128);
            let _ = (((l.v142 as i64).wrapping_add(0_i64)), (_mm_shuffle_ps(&[(l.v144 as i64), (l.v144 as i64), 255_i64]).wrapping_add(0_i64)));
            l.v145 = (((l.v142 as i64).wrapping_add(0_i64)) as u32);
            return Some(if (((l.v142 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 94 } else { 95 });
        }
        94 => {
            l.v145 = (2147483647_i64 as u32);
            return Some(95);
        }
        95 => {
            l.v146 = (_mm_unpackhi_pd(&[(l.v144 as i64), (l.v144 as i64)]) as f32);
            l.v147 = ((l.v146 as i64) as i32);
            return Some(if ((l.v146 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 96 } else { 97 });
        }
        96 => {
            l.v147 = (2147483647_i64 as i32);
            return Some(97);
        }
        97 => {
            l.v148 = (_mm_cmpnle_ps(&[0_i64, (l.v77 as i64)]) as i128);
            l.v320 = ((l.v147 as i64) as u32);
            l.v149 = (((l.v144 as i64).wrapping_add(0_i64)) as i32);
            return Some(if (((l.v144 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 98 } else { 99 });
        }
        98 => {
            l.v149 = (2147483647_i64 as i32);
            return Some(99);
        }
        99 => {
            l.v150 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v148 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v148 as i64)])]) as i128);
            l.v319 = ((l.v149 as i64) as u32);
            l.v151 = ((_mm_shuffle_ps(&[(l.v144 as i64), (l.v144 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v152 = ((l.v151 as i64) as i32);
            l.v153 = (_mm_mul_ps(&[(l.v313 as i64), (l.v99 as i64)]) as i128);
            return Some(if ((l.v151 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 100 } else { 101 });
        }
        100 => {
            l.v152 = (2147483647_i64 as i32);
            return Some(101);
        }
        101 => {
            l.v154 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v99 as i64), (l.v77 as i64)]), (l.v150 as i64)]) as i128);
            l.v318 = ((l.v152 as i64) as u32);
            l.v155 = ((_mm_shuffle_ps(&[(l.v154 as i64), (l.v154 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v156 = ((l.v155 as i64) as i32);
            return Some(if ((l.v155 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 102 } else { 103 });
        }
        102 => {
            l.v156 = (2147483647_i64 as i32);
            return Some(103);
        }
        103 => {
            l.v317 = ((l.v156 as i64) as u32);
            l.v157 = (_mm_unpackhi_pd(&[(l.v154 as i64), (l.v154 as i64)]) as f32);
            l.v158 = ((l.v157 as i64) as i32);
            return Some(if ((l.v157 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 104 } else { 105 });
        }
        104 => {
            l.v158 = (2147483647_i64 as i32);
            return Some(105);
        }
        105 => {
            l.v159 = (_mm_cmpnle_ps(&[0_i64, (l.v342 as i64)]) as i128);
            l.v160 = (_mm_cmpnle_ps(&[0_i64, (l.v325 as i64)]) as i128);
            l.v161 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v160 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v160 as i64)])]) as i128);
            l.v162 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v159 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v159 as i64)])]) as i128);
            l.v163 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v336 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v336 as i64)])]) as i128);
            l.v164 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v343 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v343 as i64)])]) as i128);
            l.v165 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v344 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v344 as i64)])]) as i128);
            l.v166 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v345 as i64), 0_i64]), _mm_and_ps(&[0_i64, (l.v345 as i64)])]) as i128);
            l.v167 = (_mm_cvtsi32_si128(&[(l.v92 as i64)]) as i128);
            let _ = (((l.v336 as i64).wrapping_add(0_i64)), (l.v158 as i64));
            l.v168 = (((l.v154 as i64).wrapping_add(0_i64)) as u32);
            l.v312 = (_mm_add_ps(&[(l.v143 as i64), (l.v163 as i64)]) as i128);
            return Some(if (((l.v154 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 106 } else { 107 });
        }
        106 => {
            l.v168 = (2147483647_i64 as u32);
            return Some(107);
        }
        107 => {
            l.v169 = (_mm_cvtsi32_si128(&[(l.v96 as i64)]) as i128);
            l.v170 = (_mm_mul_ps(&[(l.v315 as i64), (l.v113 as i64)]) as i128);
            l.v171 = (_mm_mul_ps(&[(l.v113 as i64), (l.v325 as i64)]) as i128);
            l.v172 = ((_mm_shuffle_ps(&[(l.v154 as i64), (l.v154 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v173 = ((l.v172 as i64) as u32);
            l.v174 = (_mm_cvtsi32_si128(&[(l.v97 as i64)]) as i128);
            return Some(if ((l.v172 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 108 } else { 109 });
        }
        108 => {
            l.v173 = (2147483647_i64 as u32);
            return Some(109);
        }
        109 => {
            l.v175 = (_mm_add_ps(&[(l.v171 as i64), (l.v161 as i64)]) as i128);
            l.v176 = (_mm_cvtsi32_si128(&[(l.v101 as i64)]) as i128);
            l.v177 = ((_mm_shuffle_ps(&[(l.v175 as i64), (l.v175 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v178 = ((l.v177 as i64) as u32);
            l.v314 = (_mm_add_ps(&[(l.v153 as i64), (l.v164 as i64)]) as i128);
            return Some(if ((l.v177 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v178 = (2147483647_i64 as u32);
            return Some(111);
        }
        111 => {
            l.v179 = (_mm_cvtsi32_si128(&[(l.v106 as i64)]) as i128);
            l.v316 = (_mm_add_ps(&[(l.v170 as i64), (l.v165 as i64)]) as i128);
            l.v180 = (_mm_unpackhi_pd(&[(l.v175 as i64), (l.v175 as i64)]) as f32);
            l.v181 = ((l.v180 as i64) as u32);
            l.v182 = (_mm_cvtsi32_si128(&[(l.v110 as i64)]) as i128);
            return Some(if ((l.v180 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 112 } else { 113 });
        }
        112 => {
            l.v181 = (2147483647_i64 as u32);
            return Some(113);
        }
        113 => {
            l.v183 = (_mm_cvtsi32_si128(&[(l.v111 as i64)]) as i128);
            l.v184 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v327 as i64), (l.v133 as i64)]), (l.v166 as i64)]) as i128);
            l.v185 = (_mm_cvtsi32_si128(&[((l.v333 as i64).wrapping_add(0_i64))]) as i128);
            l.v186 = (((l.v175 as i64).wrapping_add(0_i64)) as u32);
            l.v187 = (_mm_unpacklo_epi32(&[(l.v169 as i64), (l.v167 as i64)]) as i128);
            return Some(if (((l.v175 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 114 } else { 115 });
        }
        114 => {
            l.v186 = (2147483647_i64 as u32);
            return Some(115);
        }
        115 => {
            l.v188 = (_mm_unpacklo_epi32(&[(l.v174 as i64), (l.v176 as i64)]) as i128);
            l.v189 = ((_mm_shuffle_ps(&[(l.v175 as i64), (l.v175 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v190 = ((l.v189 as i64) as u32);
            l.v191 = (_mm_mul_ps(&[(l.v133 as i64), (l.v342 as i64)]) as i128);
            return Some(if ((l.v189 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 116 } else { 117 });
        }
        116 => {
            l.v190 = (2147483647_i64 as u32);
            return Some(117);
        }
        117 => {
            l.v192 = (_mm_add_ps(&[(l.v191 as i64), (l.v162 as i64)]) as i128);
            l.v193 = ((_mm_shuffle_ps(&[(l.v192 as i64), (l.v192 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v194 = ((l.v193 as i64) as u32);
            return Some(if ((l.v193 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 118 } else { 119 });
        }
        118 => {
            l.v194 = (2147483647_i64 as u32);
            return Some(119);
        }
        119 => {
            l.v328 = (_mm_unpacklo_epi64(&[(l.v188 as i64), (l.v187 as i64)]) as i128);
            l.v195 = (_mm_unpackhi_pd(&[(l.v192 as i64), (l.v192 as i64)]) as f32);
            l.v196 = ((l.v195 as i64) as u32);
            l.v197 = (_mm_unpacklo_epi32(&[(l.v182 as i64), (l.v179 as i64)]) as i128);
            return Some(if ((l.v195 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9860b0_part3(l: &mut Locals9860B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v196 = (2147483647_i64 as u32);
            return Some(121);
        }
        121 => {
            l.v198 = (((l.v192 as i64).wrapping_add(0_i64)) as u32);
            l.v326 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[(l.v183 as i64), (l.v185 as i64)]), (l.v197 as i64)]) as i128);
            return Some(if (((l.v192 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 122 } else { 123 });
        }
        122 => {
            l.v198 = (2147483647_i64 as u32);
            return Some(123);
        }
        123 => {
            l.v199 = (_mm_cvtsi32_si128(&[(l.v145 as i64)]) as i128);
            l.v200 = ((_mm_shuffle_ps(&[(l.v192 as i64), (l.v192 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v201 = ((l.v200 as i64) as u32);
            l.v202 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[((l.v332 as i64).wrapping_add(0_i64)), ((l.v331 as i64).wrapping_add(0_i64))]), _mm_unpacklo_ps(&[((l.v334 as i64).wrapping_add(0_i64)), ((l.v335 as i64).wrapping_add(0_i64))])]) as i128);
            return Some(if ((l.v200 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 124 } else { 125 });
        }
        124 => {
            l.v201 = (2147483647_i64 as u32);
            return Some(125);
        }
        125 => {
            l.v203 = (_mm_unpacklo_ps(&[((l.v330 as i64).wrapping_add(0_i64)), (l.v323 as i64)]) as i128);
            l.v204 = (_mm_cvtsi32_si128(&[(l.v320 as i64)]) as i128);
            l.v205 = ((_mm_shuffle_ps(&[(l.v312 as i64), (l.v312 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v206 = ((l.v205 as i64) as u32);
            l.v207 = (_mm_cvtsi32_si128(&[(l.v319 as i64)]) as i128);
            return Some(if ((l.v205 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 126 } else { 127 });
        }
        126 => {
            l.v206 = (2147483647_i64 as u32);
            return Some(127);
        }
        127 => {
            l.v208 = (_mm_cvtsi32_si128(&[(l.v318 as i64)]) as i128);
            l.v209 = (_mm_unpackhi_pd(&[(l.v312 as i64), (l.v312 as i64)]) as f32);
            l.v210 = ((l.v209 as i64) as u32);
            l.v211 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v322 as i64), (l.v321 as i64)]), (l.v203 as i64)]) as i128);
            return Some(if ((l.v209 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 128 } else { 129 });
        }
        128 => {
            l.v210 = (2147483647_i64 as u32);
            return Some(129);
        }
        129 => {
            l.v212 = (_mm_cvtsi32_si128(&[(l.v317 as i64)]) as i128);
            l.v213 = (_mm_cvtsi32_si128(&[((l.v336 as i64).wrapping_add(0_i64))]) as i128);
            l.v214 = (_mm_unpacklo_epi32(&[(l.v204 as i64), (l.v199 as i64)]) as i128);
            l.v215 = (_mm_cvtsi32_si128(&[(l.v168 as i64)]) as i128);
            l.v216 = (((l.v312 as i64).wrapping_add(0_i64)) as u32);
            l.v217 = (_mm_unpacklo_epi32(&[(l.v207 as i64), (l.v208 as i64)]) as i128);
            return Some(if (((l.v312 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 130 } else { 131 });
        }
        130 => {
            l.v216 = (2147483647_i64 as u32);
            return Some(131);
        }
        131 => {
            l.v218 = (_mm_cvtsi32_si128(&[(l.v173 as i64)]) as i128);
            l.v219 = (_mm_unpacklo_epi64(&[(l.v217 as i64), (l.v214 as i64)]) as i128);
            l.v220 = (_mm_cvtsi32_si128(&[(l.v178 as i64)]) as i128);
            l.v221 = ((_mm_shuffle_ps(&[(l.v312 as i64), (l.v312 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v222 = ((l.v221 as i64) as u32);
            l.v223 = (_mm_unpacklo_epi32(&[(l.v213 as i64), (l.v212 as i64)]) as i128);
            return Some(if ((l.v221 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 132 } else { 133 });
        }
        132 => {
            l.v222 = (2147483647_i64 as u32);
            return Some(133);
        }
        133 => {
            l.v224 = (_mm_unpacklo_epi32(&[(l.v215 as i64), (l.v218 as i64)]) as i128);
            l.v225 = (_mm_cvtsi32_si128(&[(l.v181 as i64)]) as i128);
            l.v226 = ((_mm_shuffle_ps(&[(l.v314 as i64), (l.v314 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v227 = ((l.v226 as i64) as u32);
            l.v228 = (_mm_cvtsi32_si128(&[(l.v186 as i64)]) as i128);
            return Some(if ((l.v226 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 134 } else { 135 });
        }
        134 => {
            l.v227 = (2147483647_i64 as u32);
            return Some(135);
        }
        135 => {
            l.v229 = (_mm_unpacklo_epi64(&[(l.v224 as i64), (l.v223 as i64)]) as i128);
            l.v230 = (_mm_cvtsi32_si128(&[(l.v190 as i64)]) as i128);
            l.v231 = (_mm_unpackhi_pd(&[(l.v314 as i64), (l.v314 as i64)]) as f32);
            l.v232 = ((l.v231 as i64) as u32);
            l.v233 = (_mm_unpacklo_epi32(&[(l.v225 as i64), (l.v220 as i64)]) as i128);
            return Some(if ((l.v231 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 136 } else { 137 });
        }
        136 => {
            l.v232 = (2147483647_i64 as u32);
            return Some(137);
        }
        137 => {
            l.v234 = (_mm_cvtsi32_si128(&[(l.v194 as i64)]) as i128);
            l.v235 = (_mm_cvtsi32_si128(&[(l.v196 as i64)]) as i128);
            l.v236 = (_mm_cvtsi32_si128(&[(l.v198 as i64)]) as i128);
            l.v237 = (((l.v314 as i64).wrapping_add(0_i64)) as u32);
            l.v238 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[(l.v228 as i64), (l.v230 as i64)]), (l.v233 as i64)]) as i128);
            return Some(if (((l.v314 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 138 } else { 139 });
        }
        138 => {
            l.v237 = (2147483647_i64 as u32);
            return Some(139);
        }
        139 => {
            l.v239 = ((_mm_shuffle_ps(&[(l.v314 as i64), (l.v314 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v240 = ((l.v239 as i64) as u32);
            l.v241 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[(l.v236 as i64), _mm_cvtsi32_si128(&[(l.v201 as i64)])]), _mm_unpacklo_epi32(&[(l.v235 as i64), (l.v234 as i64)])]) as i128);
            return Some(if ((l.v239 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 140 } else { 141 });
        }
        140 => {
            l.v240 = (2147483647_i64 as u32);
            return Some(141);
        }
        141 => {
            l.v242 = (_mm_cvtsi32_si128(&[(l.v210 as i64)]) as i128);
            l.v243 = ((_mm_shuffle_ps(&[(l.v316 as i64), (l.v316 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v244 = ((l.v243 as i64) as u32);
            l.v245 = (_mm_unpacklo_epi32(&[(l.v242 as i64), _mm_cvtsi32_si128(&[(l.v206 as i64)])]) as i128);
            return Some(if ((l.v243 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 142 } else { 143 });
        }
        142 => {
            l.v244 = (2147483647_i64 as u32);
            return Some(143);
        }
        143 => {
            l.v246 = (_mm_unpackhi_pd(&[(l.v316 as i64), (l.v316 as i64)]) as f32);
            l.v247 = ((l.v246 as i64) as u32);
            l.v248 = (_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.v216 as i64)]), _mm_cvtsi32_si128(&[(l.v222 as i64)])]) as i128);
            return Some(if ((l.v246 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 144 } else { 145 });
        }
        144 => {
            l.v247 = (2147483647_i64 as u32);
            return Some(145);
        }
        145 => {
            l.v249 = (((l.v316 as i64).wrapping_add(0_i64)) as u32);
            l.v250 = (_mm_unpacklo_epi64(&[(l.v248 as i64), (l.v245 as i64)]) as i128);
            return Some(if (((l.v316 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 146 } else { 147 });
        }
        146 => {
            l.v249 = (2147483647_i64 as u32);
            return Some(147);
        }
        147 => {
            l.v251 = (_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.v232 as i64)]), _mm_cvtsi32_si128(&[(l.v227 as i64)])]) as i128);
            l.v252 = ((_mm_shuffle_ps(&[(l.v316 as i64), (l.v316 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v253 = ((l.v252 as i64) as u32);
            l.v254 = (_mm_cvtsi32_si128(&[(l.v237 as i64)]) as i128);
            return Some(if ((l.v252 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 148 } else { 149 });
        }
        148 => {
            l.v253 = (2147483647_i64 as u32);
            return Some(149);
        }
        149 => {
            l.v255 = ((_mm_shuffle_ps(&[(l.v184 as i64), (l.v184 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v256 = ((l.v255 as i64) as u32);
            l.v257 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[(l.v254 as i64), _mm_cvtsi32_si128(&[(l.v240 as i64)])]), (l.v251 as i64)]) as i128);
            return Some(if ((l.v255 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 150 } else { 151 });
        }
        150 => {
            l.v256 = (2147483647_i64 as u32);
            return Some(151);
        }
        151 => {
            l.v258 = (_mm_cvtsi32_si128(&[(l.v244 as i64)]) as i128);
            l.v259 = (_mm_unpackhi_pd(&[(l.v184 as i64), (l.v184 as i64)]) as f32);
            l.v260 = ((l.v259 as i64) as u32);
            l.v261 = (_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.v247 as i64)]), (l.v258 as i64)]) as i128);
            return Some(if ((l.v259 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 152 } else { 153 });
        }
        152 => {
            l.v260 = (2147483647_i64 as u32);
            return Some(153);
        }
        153 => {
            l.v262 = (((l.v184 as i64).wrapping_add(0_i64)) as u32);
            l.v263 = (_mm_cvtsi32_si128(&[(l.v249 as i64)]) as i128);
            return Some(if (((l.v184 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 154 } else { 155 });
        }
        154 => {
            l.v262 = (2147483647_i64 as u32);
            return Some(155);
        }
        155 => {
            l.v264 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[(l.v263 as i64), _mm_cvtsi32_si128(&[(l.v253 as i64)])]), (l.v261 as i64)]) as i128);
            l.v265 = ((_mm_shuffle_ps(&[(l.v184 as i64), (l.v184 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v266 = ((l.v265 as i64) as u32);
            l.v267 = (_mm_cvtsi32_si128(&[(l.v256 as i64)]) as i128);
            return Some(if ((l.v265 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 156 } else { 157 });
        }
        156 => {
            l.v266 = (2147483647_i64 as u32);
            return Some(157);
        }
        157 => {
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(62_i64)))), ((l.v219 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(58_i64)))), ((l.v219 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(54_i64)))), ((l.v219 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(50_i64)))), ((l.v219 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(46_i64)))), ((l.v229 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(42_i64)))), ((l.v229 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(38_i64)))), ((l.v229 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(34_i64)))), ((l.v229 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(30_i64)))), ((l.v238 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(26_i64)))), ((l.v238 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(22_i64)))), ((l.v238 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(18_i64)))), ((l.v238 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(14_i64)))), ((l.v241 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(10_i64)))), ((l.v241 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(6_i64)))), ((l.v241 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(2_i64)))), ((l.v241 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(61_i64)))), ((l.v328 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(57_i64)))), ((l.v328 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(53_i64)))), ((l.v328 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(49_i64)))), ((l.v328 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(45_i64)))), ((l.v326 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(41_i64)))), ((l.v326 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(37_i64)))), ((l.v326 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(33_i64)))), ((l.v326 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(29_i64)))), ((l.v202 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(25_i64)))), ((l.v202 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(21_i64)))), ((l.v202 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(17_i64)))), ((l.v202 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(13_i64)))), ((l.v211 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(9_i64)))), ((l.v211 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(5_i64)))), ((l.v211 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(1_i64)))), ((l.v211 as i64).wrapping_add(12_i64)));
            l.v329 = (_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.v262 as i64)]), _mm_cvtsi32_si128(&[(l.v266 as i64)])]), _mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.v260 as i64)]), (l.v267 as i64)])]) as i128);
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(60_i64)))), ((l.v250 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(56_i64)))), ((l.v250 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(52_i64)))), ((l.v250 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(48_i64)))), ((l.v250 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(44_i64)))), ((l.v257 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(40_i64)))), ((l.v257 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(36_i64)))), ((l.v257 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(32_i64)))), ((l.v257 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(28_i64)))), ((l.v264 as i64).wrapping_add(0_i64)));
            l.v18 = l.v310;
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(24_i64)))), ((l.v264 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(20_i64)))), ((l.v264 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(16_i64)))), ((l.v264 as i64).wrapping_add(12_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(12_i64)))), ((l.v329 as i64).wrapping_add(0_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(8_i64)))), ((l.v329 as i64).wrapping_add(4_i64)));
            let _ = ((l.v310.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(4_i64)))), ((l.v329 as i64).wrapping_add(8_i64)));
            let _ = ((l.v310.wrapping_add((4_i64.wrapping_mul(l.v19)))), ((l.v329 as i64).wrapping_add(12_i64)));
            l.v19 = (l.v19 as i64).wrapping_add(16_i64);
            return Some(if ((l.v341 as i64) != l.v19) { 61 } else { 158 });
        }
        158 => {
            l.a2 = l.v337;
            l.v6 = l.v340;
            l.a4 = l.v339;
            l.v11 = ((l.v338 as i64) as u64);
            return Some(159);
        }
        159 => {
            l.result = 0_i64;
            l.i = 0_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x9860b0 | source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | blocks=160..193
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9860b0_part4(l: &mut Locals9860B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (l.a4 != l.i) { 161 } else { 189 });
        }
        161 => {
            l.v282 = ((if ((l.v11 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v11 = ((l.v11 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v282 as i64) != 0_i64) { 163 } else { 165 });
        }
        162 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(160);
        }
        163 => {
            return Some(189);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v283 = ((l.a2.wrapping_add((4_i64.wrapping_mul(l.i)))) as f32);
            l.v284 = ((l.a2.wrapping_add(((4_i64.wrapping_mul(l.i)).wrapping_add(1_i64)))) as i32);
            l.v285 = (0_i64 as i128);
            let _ = (((l.v285 as i64).wrapping_add(0_i64)), (((l.a2.wrapping_add(((4_i64.wrapping_mul(l.i)).wrapping_add(2_i64)))).wrapping_sub(fabs(&[(l.v283 as i64)]))).wrapping_sub(fabs(&[(l.v284 as i64)]))));
            l.v286 = ((_mm_andnot_ps(&[_mm_cmple_ss(&[0_i64, (l.v285 as i64)]), (l.v285 as i64)]).wrapping_add(0_i64)) as f32);
            l.v287 = (((l.v286 as i64).wrapping_neg()) as f32);
            l.v288 = (((l.v286 as i64).wrapping_neg()) as f32);
            return Some(if ((l.a2.wrapping_add((4_i64.wrapping_mul(l.i)))) >= 0_i64) { 166 } else { 174 });
        }
        166 => {
            l.v288 = ((l.v286 as i64) as f32);
            return Some(if (((l.v284 as i64) & 128_i64) != 0_i64) { 167 } else { 173 });
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v289 = (((0.5_f64).to_bits() as i64) as f32);
            return Some(if (((l.v285 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 169 } else { 171 });
        }
        169 => {
            return Some(180);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(182);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(178);
        }
        174 => {
            return Some(if (((l.v284 as i64) & 128_i64) != 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(168);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v287 = ((l.v286 as i64) as f32);
            l.v289 = (((0.5_f64).to_bits() as i64) as f32);
            return Some(if (((l.v285 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 179 } else { 181 });
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v289 = (((-0.5_f64).to_bits() as i64) as f32);
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = (((l.v269 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add((l.v283 as i64))));
            let _ = (((l.v270 as i64).wrapping_add(0_i64)), ((l.v287 as i64).wrapping_add((l.v284 as i64))));
            l.v271 = (_mm_cmpgt_ss(&[0_i64, (l.v269 as i64)]) as i128);
            l.v272 = (_mm_cmpgt_ss(&[0_i64, (l.v270 as i64)]) as i128);
            l.v273 = (({ let _d = fsqrt(&[((((l.v285 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v285 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v270 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v270 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v269 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v269 as i64).wrapping_add(0_i64))))))))]); if _d == 0 { 0_i64 } else { ((127.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f32);
            l.v274 = ((((l.v271 as i64).wrapping_add(0_i64)) & 3204448256_i64) as u32);
            let _ = (((l.v270 as i64).wrapping_add(0_i64)), ((((l.v270 as i64).wrapping_add(0_i64)).wrapping_mul((l.v273 as i64))).wrapping_add(((((_mm_andnot_ps(&[(l.v272 as i64), 1056964608_i64]).wrapping_add(0_i64)) | (((l.v272 as i64).wrapping_add(0_i64)) & 3204448256_i64)) as u32) as i64))));
            l.v275 = (((l.v270 as i64).wrapping_add(0_i64)) as i32);
            l.v276 = ((_mm_andnot_ps(&[(l.v271 as i64), 1056964608_i64]).wrapping_add(0_i64)) as f32);
            return Some(if (((l.v270 as i64).wrapping_add(0_i64)) > ((2147483500.0_f64).to_bits() as i64)) { 183 } else { 184 });
        }
        183 => {
            l.v275 = ((((((l.v275 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(184);
        }
        184 => {
            l.v277 = ((((l.v285 as i64).wrapping_add(0_i64)).wrapping_mul((l.v273 as i64))) as f32);
            l.v278 = ((((l.v273 as i64).wrapping_mul(((l.v269 as i64).wrapping_add(0_i64)))).wrapping_add(((((((l.v276 as i64) as u32) as i64) | (l.v274 as i64)) as u32) as i64))) as f32);
            l.v279 = ((l.v278 as i64) as i32);
            l.v280 = (((l.v277 as i64).wrapping_add((l.v289 as i64))) as f32);
            return Some(if ((l.v278 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 185 } else { 186 });
        }
        185 => {
            l.v279 = ((((((l.v279 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(186);
        }
        186 => {
            l.v281 = ((l.v280 as i64) as i32);
            return Some(if ((l.v280 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 187 } else { 188 });
        }
        187 => {
            l.v281 = ((((((l.v281 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(188);
        }
        188 => {
            let _ = ((l.a2.wrapping_add((4_i64.wrapping_mul(l.i)))), (l.v279 as i64));
            let _ = ((l.a2.wrapping_add(((4_i64.wrapping_mul(l.i)).wrapping_add(1_i64)))), (l.v275 as i64));
            let _ = ((l.a2.wrapping_add(((4_i64.wrapping_mul(l.i)).wrapping_add(2_i64)))), (l.v281 as i64));
            return Some(160);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = (l.v6, -1_i64);
            l._ret = l.result;
            return None;
        }
        192 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9860b0 | size=6680B | source=crates/kr-assets/src/loaders/gltf_pre.rs:78
// attributed_module=kr_assets::loaders::gltf_pre | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/gltf_pre.rs:78 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9860b0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64) -> i64 {
    let mut l = Locals9860B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        result: 0_i64,
        v10: 0_u32,
        v100: 0.0_f32,
        v101: 0_u32,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0.0_f32,
        v106: 0_u32,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0.0_f32,
        v11: 0_u64,
        v110: 0_u32,
        v111: 0_u32,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0.0_f32,
        v115: 0_i32,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0.0_f32,
        v12: 0_u64,
        v120: 0_i32,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0.0_f32,
        v124: 0_i32,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i32,
        v129: 0_i128,
        v13: 0_u64,
        v130: 0_i128,
        v131: 0.0_f32,
        v132: 0_i32,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0.0_f32,
        v136: 0_i32,
        v137: 0.0_f32,
        v138: 0_i32,
        v139: 0_i32,
        v14: false,
        v140: 0.0_f32,
        v141: 0_i32,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_u32,
        v146: 0.0_f32,
        v147: 0_i32,
        v148: 0_i128,
        v149: 0_i32,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0.0_f32,
        v152: 0_i32,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0.0_f32,
        v156: 0_i32,
        v157: 0.0_f32,
        v158: 0_i32,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_u32,
        v169: 0_i128,
        v17: 0_u64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0.0_f32,
        v173: 0_u32,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0.0_f32,
        v178: 0_u32,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0.0_f32,
        v181: 0_u32,
        v182: 0_i128,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_u32,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0.0_f32,
        v19: 0_i64,
        v190: 0_u32,
        v191: 0_i128,
        v192: 0_i128,
        v193: 0.0_f32,
        v194: 0_u32,
        v195: 0.0_f32,
        v196: 0_u32,
        v197: 0_i128,
        v198: 0_u32,
        v199: 0_i128,
        v20: 0_u32,
        v200: 0.0_f32,
        v201: 0_u32,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0.0_f32,
        v206: 0_u32,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0.0_f32,
        v21: 0_u32,
        v210: 0_u32,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_u32,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_u32,
        v220: 0_i128,
        v221: 0.0_f32,
        v222: 0_u32,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0.0_f32,
        v227: 0_u32,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_u32,
        v230: 0_i128,
        v231: 0.0_f32,
        v232: 0_u32,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0_u32,
        v238: 0_i128,
        v239: 0.0_f32,
        v24: 0_u32,
        v240: 0_u32,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0.0_f32,
        v244: 0_u32,
        v245: 0_i128,
        v246: 0.0_f32,
        v247: 0_u32,
        v248: 0_i128,
        v249: 0_u32,
        v25: 0_u32,
        v250: 0_i128,
        v251: 0_i128,
        v252: 0.0_f32,
        v253: 0_u32,
        v254: 0_i128,
        v255: 0.0_f32,
        v256: 0_u32,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0.0_f32,
        v26: 0_u32,
        v260: 0_u32,
        v261: 0_i128,
        v262: 0_u32,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0.0_f32,
        v266: 0_u32,
        v267: 0_i128,
        v269: 0_i128,
        v27: 0_u32,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0.0_f32,
        v274: 0_u32,
        v275: 0_i32,
        v276: 0.0_f32,
        v277: 0.0_f32,
        v278: 0.0_f32,
        v279: 0_i32,
        v28: 0_i128,
        v280: 0.0_f32,
        v281: 0_i32,
        v282: false,
        v283: 0.0_f32,
        v284: 0_i32,
        v285: 0_i128,
        v286: 0.0_f32,
        v287: 0.0_f32,
        v288: 0.0_f32,
        v289: 0.0_f32,
        v29: 0_u32,
        v290: 0_i64,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0.0_f32,
        v296: 0_u32,
        v297: 0_i32,
        v298: 0.0_f32,
        v299: 0.0_f32,
        v30: 0_u32,
        v300: 0.0_f32,
        v301: 0_i32,
        v302: 0.0_f32,
        v303: 0_i32,
        v304: 0.0_f32,
        v305: 0_i128,
        v306: 0.0_f32,
        v307: 0.0_f32,
        v308: 0.0_f32,
        v309: 0.0_f32,
        v31: 0_u32,
        v310: 0_i64,
        v311: 0_i128,
        v312: 0_i128,
        v313: 0_i128,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i128,
        v317: 0_u32,
        v318: 0_u32,
        v319: 0_u32,
        v32: 0_u32,
        v320: 0_u32,
        v321: 0_u32,
        v322: 0_u32,
        v323: 0_u32,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i128,
        v327: 0_i128,
        v328: 0_i128,
        v329: 0_i128,
        v33: 0_i128,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i64,
        v338: 0_u64,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i64,
        v341: 0_u64,
        v342: 0_i128,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v40: 0_u32,
        v41: 0_u32,
        v42: 0_u32,
        v43: 0_u32,
        v44: 0_u32,
        v45: 0_u32,
        v46: 0_u32,
        v47: 0_u32,
        v48: 0_i128,
        v49: 0_u32,
        v50: 0_u32,
        v51: 0_u32,
        v52: 0_u32,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_u64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_u32,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0.0_f32,
        v96: 0_u32,
        v97: 0_u32,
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
            0 => sub_9860b0_part0(&mut l, _pc),
            1 => sub_9860b0_part1(&mut l, _pc),
            2 => sub_9860b0_part2(&mut l, _pc),
            3 => sub_9860b0_part3(&mut l, _pc),
            4 => sub_9860b0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x974950 | size=732B | source=crates/kr-assets/src/loaders/gltf_pre.rs:148
// attributed_module=kr_assets::loaders::gltf_pre | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/gltf_pre.rs:148 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_974950(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) -> i64 {
    let mut i: i64 = 0_i64;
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
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e05c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v7 = a2;
                i = (a2.wrapping_add(2_i64));
                _pc = 1;
            }
            1 => {
                _pc = if ((i & 3_i64) != 0_i64) { 2 } else { 6 };
            }
            2 => {
                _pc = if (i == v7) { 4 } else { 5 };
            }
            3 => {
                let _ = ((a2.wrapping_add(2_i64)), i);
                _pc = 1;
            }
            4 => {
                let _ = sub_16cac0(&[a2]);
                v7 = a2;
                _pc = 5;
            }
            5 => {
                let _ = (((a2.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                _pc = 1;
            }
            6 => {
                _pc = if ((a4 as i64) > (v7.wrapping_sub(i))) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_1925a0(&[a2, i, (a4 as i64), 1_i64, 1_i64]);
                v9 = (a2.wrapping_add(2_i64));
                _pc = 12;
            }
            8 => {
                v9 = i;
                _pc = if ((a4 as i64) == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 13;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = memcpy(&[(v9.wrapping_add((a2.wrapping_add(1_i64)))), a3, (a4 as i64)]);
                _pc = 13;
            }
            13 => {
                let _ = ((a2.wrapping_add(2_i64)), ((a4 as i64).wrapping_add(v9)));
                let _ = ((v31 as i64), 0_i64);
                v32 = 0_i64;
                v10 = malloc(&[6_i64]);
                _pc = if (v10 == 0_i64) { 14 } else { 17 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = sub_16c973(&[1_i64, 6_i64]);
                return sub_974c30(&[v24, v25, v22, v23]);
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = ((v10.wrapping_add(2_i64)), 29285_i64);
                let _ = (v10, 1717990754_i64);
                v26 = 6_i64;
                v27 = v10;
                v28 = 6_i64;
                let _ = ((v29.wrapping_add(0_i64)), 2_i64);
                v30 = (0_i64 as i128);
                let _ = sub_9e05c0(&[v34, (v31 as i64), v26, v29]);
                let _ = sub_8e6370(&[v34]);
                v11 = malloc(&[10_i64]);
                _pc = if (v11 != 0_i64) { 18 } else { 26 };
            }
            18 => {
                let _ = qmemcpy(&[v11, ("byteOffset".as_ptr() as i64), 10_i64]);
                v26 = 10_i64;
                v27 = v11;
                v28 = 10_i64;
                let _ = ((v29.wrapping_add(0_i64)), 2_i64);
                let _ = ((v30 as i64), 0_i64);
                let _ = (((v30 as i64).wrapping_add(1_i64)), i);
                let _ = sub_9e05c0(&[v34, (v31 as i64), v26, v29]);
                let _ = sub_8e6370(&[v34]);
                v12 = malloc(&[10_i64]);
                _pc = if (v12 != 0_i64) { 19 } else { 25 };
            }
            19 => {
                let _ = qmemcpy(&[v12, ("byteLength".as_ptr() as i64), 10_i64]);
                v26 = 10_i64;
                v27 = v12;
                v28 = 10_i64;
                let _ = ((v29.wrapping_add(0_i64)), 2_i64);
                let _ = ((v30 as i64), 0_i64);
                let _ = (((v30 as i64).wrapping_add(1_i64)), (a4 as i64));
                let _ = sub_9e05c0(&[v34, (v31 as i64), v26, v29]);
                let _ = sub_8e6370(&[v34]);
                let _ = (((v30 as i64).wrapping_add(1_i64)), v32);
                let _ = ((v33.wrapping_add(7_i64)), (v31 as i64));
                let _ = ((v33.wrapping_add(23_i64)), v32);
                v13 = sub_1778620(&[0_i64, 11_i64]);
                _pc = if (v13 != 4_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = sub_172730(&[0_i64, 11_i64, 0_i64, v14, v15, v16]);
                _pc = 21;
            }
            21 => {
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                v17 = (v13.wrapping_add(24_i64));
                _pc = if (v17 == (v13.wrapping_add(8_i64))) { 22 } else { 23 };
            }
            22 => {
                v21 = v13;
                let _ = sub_21d450(&[(v13.wrapping_add(8_i64))]);
                v13 = v21;
                _pc = 23;
            }
            23 => {
                v18 = (v13.wrapping_add(16_i64));
                v19 = (32_i64.wrapping_mul(v17));
                let _ = ((v18.wrapping_add(v19)), 5_i64);
                let _ = qmemcpy(&[(v18.wrapping_add((v19.wrapping_add(1_i64)))), v33, 31_i64]);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((v13.wrapping_add(24_i64)), (v17.wrapping_add(1_i64)));
                return v17;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                let _ = sub_16c973(&[1_i64, 10_i64]);
                _pc = 15;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3278 | chunks=82
#[allow(dead_code)]
struct Locals91D800 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    i: i64,
    i1: i64,
    ii: i64,
    j: u64,
    jj: i64,
    k: u64,
    kk: u64,
    len: u32,
    m: i64,
    mm: i64,
    n: u64,
    nmemb: u64,
    nn: i64,
    si128: i128,
    size: u64,
    skin_weights_ptr: i64,
    v10: i64,
    v100: i64,
    v1000: bool,
    v1001: i64,
    v1002: u64,
    v1003: u64,
    v1004: u64,
    v1005: i64,
    v1006: i64,
    v1007: i64,
    v1008: u64,
    v1009: u64,
    v101: i64,
    v1010: u64,
    v1011: u64,
    v1012: i64,
    v1013: i64,
    v1014: bool,
    v1015: i64,
    v1016: u64,
    v1017: u64,
    v1018: u64,
    v1019: i64,
    v102: i64,
    v1020: i64,
    v1021: i64,
    v1022: u64,
    v1023: u64,
    v1024: u64,
    v1025: u64,
    v1026: i64,
    v1027: i64,
    v1028: bool,
    v1029: i64,
    v103: i64,
    v1030: u64,
    v1031: u64,
    v1032: u64,
    v1033: i64,
    v1034: i64,
    v1035: i64,
    v1036: u64,
    v1037: u64,
    v1038: u64,
    v1039: u64,
    v104: i64,
    v1040: i64,
    v1041: i64,
    v1042: bool,
    v1043: i64,
    v1044: u64,
    v1045: u64,
    v1046: u64,
    v1047: i64,
    v1048: i64,
    v1049: i64,
    v105: i64,
    v1050: u64,
    v1051: u64,
    v1052: u64,
    v1053: u64,
    v1054: i64,
    v1055: i64,
    v1056: bool,
    v1057: i64,
    v1058: u64,
    v1059: u64,
    v106: u64,
    v1060: u64,
    v1061: u64,
    v1062: u64,
    v1063: u64,
    v1064: i64,
    v1065: i64,
    v1066: bool,
    v1067: u64,
    v1068: u64,
    v1069: u64,
    v107: i128,
    v1070: i64,
    v1071: i64,
    v1072: bool,
    v1073: u64,
    v1074: u64,
    v1075: u64,
    v1076: i64,
    v1077: i64,
    v1078: bool,
    v1079: u64,
    v108: i128,
    v1080: u64,
    v1081: u64,
    v1082: i64,
    v1083: i64,
    v1084: bool,
    v1085: u64,
    v1086: u64,
    v1087: u64,
    v1088: i64,
    v1089: i64,
    v1090: bool,
    v1091: u64,
    v1092: u64,
    v1093: u64,
    v1094: i64,
    v1095: i64,
    v1096: bool,
    v1097: u64,
    v1098: u64,
    v1099: u64,
    v11: i64,
    v110: i64,
    v1100: i64,
    v1101: i64,
    v1102: bool,
    v1103: u64,
    v1104: u64,
    v1105: u64,
    v1106: i64,
    v1107: i64,
    v1108: bool,
    v1109: u64,
    v1110: u64,
    v1111: u64,
    v1112: i64,
    v1113: i64,
    v1114: bool,
    v1115: i64,
    v1116: u64,
    v1117: i64,
    v1118: u64,
    v1119: i64,
    v112: i128,
    v1120: u64,
    v1121: i64,
    v1122: u64,
    v1123: i64,
    v1124: u64,
    v1125: i64,
    v1126: u64,
    v1127: i64,
    v1128: u64,
    v1129: i64,
    v113: i64,
    v1130: u64,
    v1131: i64,
    v1132: u64,
    v1133: u64,
    v1134: i128,
    v1135: i8,
    v1136: u64,
    v1137: i64,
    v1138: i64,
    v1139: i64,
    v114: i64,
    v1140: i128,
    v1141: i128,
    v1142: i128,
    v1143: i128,
    v1144: i32,
    v1145: i64,
    v1146: u64,
    v1147: u64,
    v1148: i64,
    v1149: i64,
    v115: i64,
    v1150: i128,
    v1151: i128,
    v1152: i64,
    v1154: i128,
    v1155: i64,
    v1156: f64,
    v1157: i64,
    v1158: i64,
    v1159: i64,
    v116: i64,
    v1160: i128,
    v1161: i128,
    v1162: i64,
    v1163: f64,
    v1164: i64,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1168: i64,
    v1169: i64,
    v117: i128,
    v1170: i64,
    v1171: i64,
    v1172: u64,
    v1173: i64,
    v1174: u64,
    v1175: i64,
    v1176: i64,
    v1177: i64,
    v1178: i64,
    v1179: i64,
    v118: i64,
    v1180: i64,
    v1181: i64,
    v1182: i64,
    v1183: i64,
    v1184: i64,
    v1185: i64,
    v1186: i64,
    v1187: i64,
    v1188: u64,
    v1189: i64,
    v119: i64,
    v1190: i64,
    v1191: i64,
    v1192: u64,
    v1193: i64,
    v1194: i64,
    v1195: i64,
    v1196: i32,
    v1197: u64,
    v1198: i128,
    v1199: i64,
    v12: i64,
    v120: i64,
    v1200: i64,
    v1201: i64,
    v1202: u64,
    v1203: u64,
    v1204: u64,
    v1205: i64,
    v1206: i64,
    v1207: i128,
    v1208: i64,
    v1209: i64,
    v121: u64,
    v1210: i64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: u64,
    v1215: i64,
    v1216: i64,
    v1217: i128,
    v1218: i64,
    v1219: i64,
    v122: i64,
    v1220: i64,
    v1221: i64,
    v1222: i64,
    v1223: i64,
    v1224: u64,
    v1226: i128,
    v1227: i128,
    v1228: i128,
    v1229: i8,
    v123: i8,
    v1231: i128,
    v1232: i128,
    v1233: i128,
    v1235: i64,
    v1238: i8,
    v1239: i64,
    v124: i64,
    v1240: i64,
    v1241: i64,
    v1242: i64,
    v1243: i32,
    v1244: i128,
    v1245: i64,
    v1246: i32,
    v1247: i128,
    v1248: i32,
    v1249: i8,
    v125: i64,
    v1250: i8,
    v1251: i32,
    v1252: i8,
    v1253: u64,
    v1254: i64,
    v1255: i64,
    v1256: i64,
    v1257: i64,
    v1258: i64,
    v1259: u64,
    v126: i64,
    v1260: i64,
    v1261: i128,
    v1262: i64,
    v1263: u64,
    v1264: i64,
    v1265: i64,
    v1266: i64,
    v1267: i64,
    v1268: i64,
    v1269: i64,
    v127: i64,
    v1270: i128,
    v1271: i64,
    v1272: i128,
    v1273: i64,
    v1274: u64,
    v1275: u64,
    v1276: i64,
    v1277: i64,
    v1278: i64,
    v1279: i64,
    v128: i64,
    v1280: i128,
    v1281: i64,
    v1282: i64,
    v1283: i32,
    v1284: i8,
    v1285: i64,
    v1286: i64,
    v1287: u64,
    v1288: i64,
    v1289: i64,
    v129: i64,
    v1290: i64,
    v1291: u64,
    v1292: i128,
    v1293: i64,
    v1294: i128,
    v1296: u64,
    v1297: i128,
    v1298: i64,
    v13: i64,
    v130: i64,
    v1300: u64,
    v1301: i128,
    v1302: i8,
    v1303: i64,
    v1304: i64,
    v1305: i64,
    v1306: i64,
    v1307: u64,
    v1308: i64,
    v131: i64,
    v1310: i64,
    v1311: u64,
    v1312: i64,
    v1313: u64,
    v1314: i64,
    v1315: u64,
    v1316: i64,
    v1317: u64,
    v1318: i64,
    v1319: u64,
    v132: u64,
    v1320: i64,
    v1321: u64,
    v1322: i32,
    v1323: u32,
    v1324: i64,
    v1325: i64,
    v1327: u64,
    v1328: i64,
    v133: u64,
    v134: u64,
    v135: u64,
    v136: i64,
    v137: i64,
    v138: u64,
    v139: i64,
    v14: u64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: u64,
    v145: i128,
    v146: i64,
    v15: i64,
    v151: i128,
    v152: i128,
    v153: f64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: u64,
    v175: i64,
    v176: i64,
    v177: u64,
    v178: u64,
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
    v189: u64,
    v19: i64,
    v190: u64,
    v192: i64,
    v194: u64,
    v195: i64,
    v196: u64,
    v197: u64,
    v198: i64,
    v199: u64,
    v20: i64,
    v200: u64,
    v201: i64,
    v202: i64,
    v203: u64,
    v204: i64,
    v205: i64,
    v206: u64,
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
    v238: i128,
    v239: i128,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i128,
    v244: u64,
    v245: i128,
    v246: i128,
    v247: i64,
    v248: i128,
    v249: i32,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i32,
    v253: i64,
    v254: i128,
    v255: i8,
    v256: u64,
    v257: i8,
    v258: i32,
    v259: i128,
    v26: i64,
    v260: i64,
    v261: i128,
    v262: i128,
    v263: i32,
    v264: u64,
    v265: u64,
    v266: i32,
    v267: u64,
    v268: u64,
    v269: u64,
    v27: i64,
    v270: u64,
    v271: i64,
    v272: u64,
    v273: u64,
    v274: i64,
    v275: i64,
    v276: u32,
    v277: i64,
    v278: i32,
    v279: u8,
    v28: bool,
    v280: i64,
    v281: i128,
    v282: i128,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: u64,
    v289: u64,
    v29: i64,
    v290: i64,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: u64,
    v299: i64,
    v30: u128,
    v300: i64,
    v301: i128,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i128,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v316: i64,
    v317: i64,
    v318: u64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: u64,
    v323: u64,
    v324: i64,
    v325: u64,
    v326: u64,
    v327: u64,
    v328: u64,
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
    v34: bool,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: u64,
    v345: i64,
    v347: u64,
    v348: i64,
    v349: u64,
    v35: i64,
    v350: u64,
    v351: i64,
    v352: u64,
    v353: i64,
    v354: i64,
    v355: u64,
    v356: u64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: u64,
    v361: i64,
    v362: i64,
    v363: i128,
    v364: i64,
    v365: i64,
    v366: i128,
    v367: u64,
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
    v379: u64,
    v38: i64,
    v380: u64,
    v381: i64,
    v382: i128,
    v383: u64,
    v384: u64,
    v385: i64,
    v386: u64,
    v387: i64,
    v388: u64,
    v389: u64,
    v39: i64,
    v390: i64,
    v391: u64,
    v392: i64,
    v393: u64,
    v394: u64,
    v395: u64,
    v396: i64,
    v397: i64,
    v398: u64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: u64,
    v401: i64,
    v402: i64,
    v403: u64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: u64,
    v408: u64,
    v409: i32,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: i64,
    v413: u32,
    v414: i64,
    v415: i64,
    v416: u64,
    v417: i64,
    v418: u64,
    v419: i64,
    v42: bool,
    v420: u64,
    v421: i128,
    v422: i128,
    v424: i64,
    v425: i64,
    v426: u64,
    v427: u64,
    v428: i64,
    v429: u64,
    v43: i64,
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
    v44: i64,
    v440: i128,
    v441: i128,
    v442: i128,
    v443: i128,
    v444: i128,
    v445: i128,
    v446: i128,
    v447: i128,
    v448: i128,
    v449: i64,
    v45: u64,
    v450: i64,
    v451: i64,
    v452: u64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i128,
    v457: i64,
    v458: i64,
    v459: i8,
    v46: i64,
    v460: i64,
    v461: i128,
    v462: i128,
    v463: i128,
    v464: i32,
    v465: i128,
    v466: i128,
    v467: i128,
    v468: i64,
    v469: i128,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: u64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: u64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: u64,
    v498: i64,
    v499: i64,
    v5: u64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i128,
    v509: i128,
    v51: i64,
    v510: i128,
    v511: i128,
    v512: i32,
    v513: i128,
    v514: i32,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i128,
    v527: i128,
    v528: i128,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: u64,
    v533: u64,
    v534: i64,
    v535: u64,
    v536: i64,
    v537: u64,
    v538: u64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i128,
    v547: i128,
    v548: u64,
    v549: u64,
    v55: i64,
    v550: u64,
    v551: i64,
    v552: i64,
    v553: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i32,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: u64,
    v563: i64,
    v564: u64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: u64,
    v569: i64,
    v57: i64,
    v570: i64,
    v571: u64,
    v572: i64,
    v573: i64,
    v574: u64,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: u64,
    v58: i64,
    v580: u64,
    v581: i64,
    v582: u64,
    v583: u64,
    v584: u64,
    v585: u64,
    v586: i64,
    v587: i64,
    v588: u64,
    v589: i64,
    v59: i64,
    v590: u64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: u64,
    v595: i64,
    v596: u64,
    v597: i64,
    v598: u64,
    v599: u64,
    v6: u64,
    v60: i64,
    v600: i64,
    v601: bool,
    v602: u64,
    v603: u64,
    v604: i64,
    v605: bool,
    v606: u64,
    v607: u64,
    v608: u64,
    v609: i64,
    v61: i64,
    v610: u64,
    v611: u64,
    v612: i64,
    v613: bool,
    v614: u64,
    v615: u64,
    v616: u64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i64,
    v620: i128,
    v621: i128,
    v622: i128,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: u64,
    v629: u64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: bool,
    v633: u64,
    v634: i64,
    v635: u64,
    v636: i64,
    v637: i128,
    v638: i128,
    v639: i128,
    v64: u64,
    v640: i128,
    v641: i128,
    v642: i128,
    v644: i128,
    v645: i128,
    v646: i128,
    v647: i64,
    v648: u64,
    v649: i64,
    v65: i64,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i128,
    v655: i128,
    v656: i128,
    v657: i128,
    v658: i64,
    v659: i64,
    v66: u64,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: u64,
    v665: i64,
    v666: i64,
    v667: i32,
    v668: i64,
    v669: u64,
    v67: i64,
    v670: i64,
    v671: u64,
    v672: i32,
    v673: u64,
    v674: u64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i128,
    v685: i128,
    v686: i128,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i128,
    v690: i64,
    v692: i32,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: u64,
    v697: i64,
    v698: u64,
    v699: i64,
    v7: i64,
    v70: f32,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i64,
    v704: i32,
    v705: i64,
    v706: i64,
    v707: u64,
    v708: i64,
    v709: i64,
    v71: i128,
    v710: u64,
    v711: u64,
    v712: i128,
    v713: i128,
    v714: i128,
    v715: i128,
    v716: i32,
    v717: i64,
    v718: u64,
    v719: u64,
    v72: i128,
    v720: u64,
    v721: u64,
    v722: u64,
    v723: i128,
    v724: i128,
    v725: i64,
    v726: i64,
    v727: i64,
    v729: u64,
    v73: i32,
    v730: i64,
    v731: u64,
    v732: i64,
    v733: u64,
    v734: u64,
    v735: i64,
    v736: i128,
    v737: i128,
    v738: i128,
    v739: i64,
    v74: i64,
    v740: i128,
    v741: i32,
    v742: i64,
    v743: i64,
    v744: u64,
    v745: i64,
    v746: i64,
    v747: u64,
    v748: u64,
    v749: i64,
    v75: i128,
    v750: i64,
    v751: i64,
    v752: i64,
    v753: i64,
    v754: i64,
    v755: i64,
    v756: i64,
    v757: i64,
    v758: i32,
    v759: u64,
    v76: i32,
    v760: i64,
    v761: i32,
    v762: i64,
    v763: i64,
    v764: u64,
    v765: i64,
    v766: u64,
    v767: i64,
    v768: u64,
    v769: i64,
    v77: i64,
    v770: u64,
    v771: i64,
    v772: u64,
    v773: i64,
    v774: u64,
    v775: i64,
    v776: u64,
    v777: i64,
    v778: u64,
    v779: i64,
    v78: i64,
    v780: u64,
    v781: u64,
    v782: i128,
    v783: i128,
    v784: i128,
    v785: i128,
    v786: i128,
    v787: i64,
    v788: i8,
    v789: i64,
    v79: i64,
    v790: i64,
    v791: u64,
    v792: u64,
    v793: u64,
    v794: u64,
    v795: u64,
    v796: u64,
    v797: u64,
    v798: u64,
    v799: u64,
    v8: u64,
    v80: i64,
    v800: u64,
    v801: u64,
    v802: u64,
    v803: u64,
    v804: u64,
    v805: u64,
    v806: u64,
    v807: u64,
    v808: u64,
    v809: u64,
    v81: i64,
    v810: u64,
    v811: u64,
    v812: i64,
    v813: i64,
    v814: bool,
    v815: u64,
    v816: u64,
    v817: i64,
    v818: i64,
    v819: bool,
    v82: i128,
    v820: u64,
    v821: u64,
    v822: i64,
    v823: i64,
    v824: bool,
    v825: u64,
    v826: u64,
    v827: i64,
    v828: i64,
    v829: bool,
    v83: i64,
    v830: u64,
    v831: u64,
    v832: i64,
    v833: i64,
    v834: bool,
    v835: u64,
    v836: u64,
    v837: i64,
    v838: i64,
    v839: bool,
    v84: i128,
    v840: u64,
    v841: u64,
    v842: i64,
    v843: i64,
    v844: bool,
    v845: u64,
    v846: u64,
    v847: i64,
    v848: i64,
    v849: bool,
    v85: i64,
    v850: u64,
    v851: u64,
    v852: i64,
    v853: i64,
    v854: bool,
    v855: u64,
    v856: u64,
    v857: u64,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: bool,
    v861: u64,
    v862: u64,
    v863: u64,
    v864: i64,
    v865: i64,
    v866: bool,
    v867: u64,
    v868: u64,
    v869: u64,
    v87: i64,
    v870: i64,
    v871: i64,
    v872: bool,
    v873: u64,
    v874: u64,
    v875: u64,
    v876: i64,
    v877: i64,
    v878: bool,
    v879: u64,
    v88: i64,
    v880: u64,
    v881: u64,
    v882: i64,
    v883: i64,
    v884: bool,
    v885: u64,
    v886: u64,
    v887: u64,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: bool,
    v891: u64,
    v892: u64,
    v893: u64,
    v894: i64,
    v895: i64,
    v896: bool,
    v897: u64,
    v898: u64,
    v899: u64,
    v9: i64,
    v90: i64,
    v900: i64,
    v901: i64,
    v902: bool,
    v903: u64,
    v904: u64,
    v905: u64,
    v906: i64,
    v907: i64,
    v908: bool,
    v909: i64,
    v91: i64,
    v910: u64,
    v911: i64,
    v912: i128,
    v913: i64,
    v914: u64,
    v915: i64,
    v916: i64,
    v917: i64,
    v918: i64,
    v919: u64,
    v92: i64,
    v920: u64,
    v921: i64,
    v922: i64,
    v923: i64,
    v924: i128,
    v925: i128,
    v926: i128,
    v928: i64,
    v929: i64,
    v93: i64,
    v930: u64,
    v931: i64,
    v932: u64,
    v933: i64,
    v934: u64,
    v935: i64,
    v936: i64,
    v937: i64,
    v938: u64,
    v939: u64,
    v94: i64,
    v940: u64,
    v941: u64,
    v942: i64,
    v943: i64,
    v944: bool,
    v945: i64,
    v946: u64,
    v947: u64,
    v948: u64,
    v949: i64,
    v95: u64,
    v950: i64,
    v951: i64,
    v952: u64,
    v953: u64,
    v954: u64,
    v955: u64,
    v956: i64,
    v957: i64,
    v958: bool,
    v959: i64,
    v96: i64,
    v960: u64,
    v961: u64,
    v962: u64,
    v963: i64,
    v964: i64,
    v965: i64,
    v966: u64,
    v967: u64,
    v968: u64,
    v969: u64,
    v97: i64,
    v970: i64,
    v971: i64,
    v972: bool,
    v973: i64,
    v974: u64,
    v975: u64,
    v976: u64,
    v977: i64,
    v978: i64,
    v979: i64,
    v98: u64,
    v980: u64,
    v981: u64,
    v982: u64,
    v983: u64,
    v984: i64,
    v985: i64,
    v986: bool,
    v987: i64,
    v988: u64,
    v989: u64,
    v990: u64,
    v991: i64,
    v992: i64,
    v993: i64,
    v994: u64,
    v995: u64,
    v996: u64,
    v997: u64,
    v998: i64,
    v999: i64,
}

// split-helper 1/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part0(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e67a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9725d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v1225;
            // __m256i v1230;
            // __m256i v1234;
            // __m256i v1236;
            // __m256i v1237;
            // __m256i v1295;
            // __m256i ptr;
            let _ = ((l.v1209.wrapping_add(0_i64)), l.a4);
            l.v1288 = l.a1;
            l.v7 = -1_i64;
            return Some(if ((l.a3 as i64) < 28_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(330);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (l.a2 != 1179937895_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(330);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v5 = ((l.a2.wrapping_add(3_i64)) as u64);
            l.v4 = ((l.v5 as i64).wrapping_add(20_i64));
            return Some(if (((l.v5 as i64).wrapping_add(20_i64)) > (l.a3 as i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(330);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v8 = ((l.a3 as i64) as u64);
            l.v1178 = l.a2;
            let _ = ((0_i64.wrapping_add(3_i64)), (l.a2.wrapping_add(5_i64)));
            l.v1300 = ((l.v5 as i64) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v1301 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            l.v1302 = (128_i64 as i8);
            let _ = sub_9725d0(&[l.v1255, 0_i64]);
            l.v6 = ((l.v1255.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v1255.wrapping_add(0_i64)) == 255_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(37);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.a3 = ((l.v8 as i64) as u64);
            return Some(if ((l.v1301 as i64) < (l.v1300 as i64)) { 13 } else { 46 });
        }
        13 => {
            l.v9 = (l.v1255.wrapping_add(8_i64));
            l.v10 = (l.v1255.wrapping_add(16_i64));
            l.v11 = (l.v1255.wrapping_add(24_i64));
            l.v12 = ((l.v1301 as i64).wrapping_add(1_i64));
            l.v13 = 4294977024_i64;
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 22 });
        }
        15 => {
            l.v14 = (((0_i64.wrapping_add(3_i64)).wrapping_add((l.v12.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v14 as i64) > 32_i64) || (!(_bittest64(&[l.v13, (l.v14 as i64)]) != 0_i64))) { 16 } else { 18 });
        }
        16 => {
            return Some(22);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.v1301 as i64), l.v12);
            l.v15 = ((l.v12.wrapping_sub((l.v1300 as i64))).wrapping_add(1_i64));
            l.v12 = (l.v12 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v15 == 1_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(47);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(14);
        }
        22 => {
            let _ = (l.v1235, 22_i64);
            l.v22 = sub_1776aa0(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)), (l.v8 as i64)]);
            let _ = ((l.v1255.wrapping_add(8_i64)), sub_21cac0(&[l.v1235, l.v22]));
            let _ = ((l.v1255.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v6 as i64) < 3_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(37);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((l.v6 as i64) != 3_i64) { 26 } else { 42 });
        }
        26 => {
            return Some(if ((l.v6 as i64) != 4_i64) { 27 } else { 41 });
        }
        27 => {
            return Some(if (l.v9 != 0_i64) { 28 } else { 29 });
        }
        28 => {
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v9);
            let _ = ((l.v1235.wrapping_add(24_i64)), l.v10);
            let _ = ((l.v1235.wrapping_add(40_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v9);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v10);
            l.v92 = 1_i64;
            return Some(30);
        }
        29 => {
            l.v92 = 0_i64;
            l.v11 = 0_i64;
            return Some(30);
        }
        30 => {
            let _ = (l.v1235, l.v92);
            let _ = ((l.v1235.wrapping_add(32_i64)), l.v92);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v11);
            l.v5 = (l.v1267 as u64);
            return Some(31);
        }
        31 => {
            return Some(if true { 32 } else { 36 });
        }
        32 => {
            let _ = sub_17772f0(&[l.v1267, l.v1235]);
            return Some(if ((l.v1267.wrapping_add(0_i64)) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(36);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_8e67a0(&[l.v1267]);
            return Some(31);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(39);
        }
        39 => {
            l.v4 = sub_975ea0(&[l.v1255]);
            l.v7 = -1_i64;
            return Some(328);
        }
        _ => None,
    }
}

// split-helper 2/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part1(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_173ab00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9735d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_973760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = sub_8e6910(&[l.v10, l.v11]);
            return Some(42);
        }
        42 => {
            return Some(if (l.v9 != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[l.v10]);
            return Some(44);
        }
        44 => {
            return Some(37);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.a3 = ((l.v8 as i64) as u64);
            return Some(49);
        }
        49 => {
            let _ = (l.v1267, l.v1255);
            let _ = (l.v1268, (l.v1255.wrapping_add(16_i64)));
            l.a2 = l.v1178;
            return Some(if (((l.v5 as i64).wrapping_add(24_i64)) > (l.a3 as i64)) { 50 } else { 52 });
        }
        50 => {
            return Some(316);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v16 = ((l.v1178.wrapping_add(((l.v5 as i64).wrapping_add(20_i64)))) as u64);
            return Some(if (((l.v5 as i64).wrapping_add(((l.v16 as i64).wrapping_add(28_i64)))) > (l.a3 as i64)) { 53 } else { 55 });
        }
        53 => {
            return Some(316);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = sub_4fa770(&[l.v1235, (l.v1178.wrapping_add(((l.v5 as i64).wrapping_add(20_i64)))), 1_i64, 1_i64]);
            l.v17 = (l.v1235.wrapping_add(8_i64));
            return Some(if (l.v1235 == 1_i64) { 56 } else { 58 });
        }
        56 => {
            let _ = sub_16c973(&[(l.v1235.wrapping_add(8_i64)), (l.v1235.wrapping_add(16_i64))]);
            return Some(169);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v6 = ((l.v1235.wrapping_add(16_i64)) as u64);
            l.v1219 = (l.v1235.wrapping_add(8_i64));
            l.v1220 = (l.v1235.wrapping_add(16_i64));
            l.v1221 = 0_i64;
            return Some(if ((l.v16 as i64) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = memcpy(&[(l.v1235.wrapping_add(16_i64)), (l.v1178.wrapping_add(((l.v5 as i64).wrapping_add(28_i64)))), (l.v16 as i64)]);
            l.v1221 = (l.v16 as i64);
            return Some(61);
        }
        60 => {
            l.v16 = (0_i64 as u64);
            return Some(61);
        }
        61 => {
            l.v5 = (sub_9735d0(&[l.v1267]) as u64);
            let _ = sub_973760(&[l.v1235, l.v1267]);
            l.v18 = (l.v1235.wrapping_add(16_i64));
            return Some(if (l.v1235 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[(l.v1235.wrapping_add(8_i64))]);
            return Some(63);
        }
        63 => {
            return Some(if (((l.v5 as i64) | (if (l.v18 != 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(313);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v19 = sub_177ccd0(&[0_i64, 7_i64]);
            return Some(if (l.v19 == 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v19 = 0_i64;
            return Some(68);
        }
        68 => {
            return Some(if ((l.v19 != 4_i64) || (((l.v19.wrapping_add(3_i64)) == 0_i64) || (sub_177ccd0(&[0_i64, 3_i64]) != 0_i64))) { 69 } else { 71 });
        }
        69 => {
            return Some(313);
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = sub_173ab00(&[l.v1222, (l.v6 as i64), (l.v16 as i64)]);
            return Some(if ((l.v5 as i64) != 0_i64) { 72 } else { 146 });
        }
        72 => {
            l.v20 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if (l.v20 == 0_i64) { 73 } else { 74 });
        }
        73 => {
            l.v20 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if (l.v20 == 4_i64) { 75 } else { 145 });
        }
        75 => {
            l.v5 = ((l.v20.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v5 as i64) != 0_i64) { 76 } else { 144 });
        }
        76 => {
            l.v21 = 0_i64;
            l.v6 = (l.v1267 as u64);
            l.v1204 = ((l.v20.wrapping_add(3_i64)) as u64);
            return Some(77);
        }
        77 => {
            let _ = sub_177ccd0(&[0_i64, 11_i64]);
            let _ = sub_177ccd0(&[0_i64, 10_i64]);
            l.v23 = sub_177ccd0(&[0_i64, 23_i64]);
            return Some(if (l.v23 == 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v23 = 0_i64;
            return Some(79);
        }
        79 => {
            return Some(if (l.v23 == 5_i64) { 80 } else { 142 });
        }
        _ => None,
    }
}

// split-helper 3/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part2(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9752a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_975260(&[(l.v1255.wrapping_add(8_i64)), (l.v23.wrapping_add(8_i64))]);
            let _ = ((l.v1255.wrapping_add(0_i64)), 5_i64);
            l.v24 = sub_177ccd0(&[0_i64, 6_i64]);
            return Some(if (l.v24 == 0_i64) { 81 } else { 82 });
        }
        81 => {
            l.v24 = 0_i64;
            return Some(82);
        }
        82 => {
            return Some(if ((l.v24 != 2_i64) || (((l.v24.wrapping_add(1_i64)) != 0_i64) || ((l.v24.wrapping_add(2_i64)) != 0_i64))) { 83 } else { 85 });
        }
        83 => {
            return Some(108);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v25 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v25 == 0_i64) { 86 } else { 87 });
        }
        86 => {
            l.v25 = 0_i64;
            return Some(87);
        }
        87 => {
            return Some(if ((l.v25 == 2_i64) && ((l.v25.wrapping_add(1_i64)) == 0_i64)) { 88 } else { 89 });
        }
        88 => {
            l.v5 = ((l.v25.wrapping_add(2_i64)) as u64);
            return Some(90);
        }
        89 => {
            l.v5 = (0_i64 as u64);
            return Some(90);
        }
        90 => {
            l.v26 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v26 == 0_i64) { 91 } else { 92 });
        }
        91 => {
            l.v26 = 0_i64;
            return Some(92);
        }
        92 => {
            return Some(if (l.v26 != 2_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(108);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(if ((l.v26.wrapping_add(1_i64)) != 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(108);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v27 = (l.v26.wrapping_add(2_i64));
            l.v28 = ((if ((l.v5 as i64) as u64).overflowing_add(l.v27 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v29 = ((l.v5 as i64).wrapping_add(l.v27));
            return Some(if (((l.v28 as i64) != 0_i64) || (l.v29 > (l.v1222.wrapping_add(16_i64)))) { 99 } else { 101 });
        }
        99 => {
            return Some(108);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), l.v21);
            l.v6 = (0_i64 as u64);
            l.v5 = ((l.v5 as i64).wrapping_add((l.v1222.wrapping_add(8_i64))) as u64);
            let _ = sub_9752a0(&[0_i64, l.v1255, (l.v5 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 102 } else { 110 });
        }
        102 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            return Some(if (0_i64 > 1_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v1235, 0_i64);
            let _ = ((l.v1235.wrapping_add(8_i64)), 28_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(24_i64)), 28_i64);
            let _ = ((l.v1235.wrapping_add(32_i64)), 0_i64);
            let _ = sub_975e00(&[0_i64, l.v1235]);
            return Some(104);
        }
        104 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 105 } else { 107 });
        }
        105 => {
            l.v93 = (0_i64.wrapping_add(1_i64));
            return Some(134);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            let _ = sub_8e6510(&[l.v1255]);
            return Some(310);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v1218 = (0_i64.wrapping_add(1_i64));
            l.v30 = ((0_i64.wrapping_add(2_i64)) as u128);
            let _ = sub_974570(&[l.v1219]);
            l.v1193 = l.v1221;
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), ((l.v30 as i64).wrapping_shr((64_i64 as u32))));
            l.v1208 = (l.v30 as i64);
            let _ = sub_974640(&[l.v1219, (l.v30 as i64), ((l.v30 as i64).wrapping_add(1_i64))]);
            l.v31 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v31 == 0_i64) { 111 } else { 112 });
        }
        111 => {
            l.v31 = 0_i64;
            return Some(112);
        }
        112 => {
            return Some(if (l.v31 == 2_i64) { 113 } else { 117 });
        }
        113 => {
            return Some(if ((l.v31.wrapping_add(1_i64)) != 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v1223 = (((((l.v1223 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(116);
        }
        115 => {
            l.v32 = (l.v31.wrapping_add(2_i64));
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), l.v32);
            l.v32 = (((((l.v32 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v1223 = (((((l.v1223 as i64) >> 32) << 32) | ((l.v32 as u32) as i64)));
            return Some(116);
        }
        116 => {
            return Some(118);
        }
        117 => {
            l.v1223 = (((((l.v1223 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(118);
        }
        118 => {
            l.v33 = sub_177ccd0(&[0_i64, 4_i64]);
            return Some(if (l.v33 == 0_i64) { 119 } else { 120 });
        }
        119 => {
            l.v33 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part3(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1777f80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90bce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_973760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9745c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v21 = (l.v1206.wrapping_add(0_i64));
            l.v34 = ((if ((l.v33 == 3_i64) && (((l.v33.wrapping_add(3_i64)) == 10_i64) && (bcmp(&[(l.v33.wrapping_add(2_i64)), 0_i64, 10_i64]) == 0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v35 = sub_1778620(&[0_i64, 11_i64]);
            let _ = (l.v1235, (l.v1206.wrapping_add(0_i64)));
            l.v6 = (sub_1777f80(&[l.v1235, l.v35]) as u64);
            l.v36 = sub_1778620(&[0_i64, 6_i64]);
            let _ = sub_8e6510(&[l.v36]);
            let _ = (l.v36, 2_i64);
            let _ = ((l.v36.wrapping_add(8_i64)), 0_i64);
            l.v37 = sub_1778620(&[0_i64, 10_i64]);
            let _ = sub_8e6510(&[l.v37]);
            let _ = (l.v37, 2_i64);
            let _ = ((l.v37.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v37.wrapping_add(16_i64)), l.v1193);
            l.v38 = sub_1778620(&[0_i64, 10_i64]);
            let _ = sub_8e6510(&[l.v38]);
            let _ = (l.v38, 2_i64);
            let _ = ((l.v38.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(16_i64)), ((l.v1207 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v34 as i64) != 0_i64) { 121 } else { 125 });
        }
        121 => {
            l.v5 = (l.v1255 as u64);
            return Some(if (l.v1223 == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(132);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v39 = sub_1778620(&[0_i64, 10_i64]);
            let _ = sub_8e6510(&[l.v39]);
            let _ = (l.v39, 2_i64);
            let _ = ((l.v39.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(16_i64)), ((l.v1217 as i64).wrapping_add(0_i64)));
            return Some(128);
        }
        125 => {
            return Some(if ((l.v6 as i64) == 5_i64) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_974c30(&[l.v1235, ((l.v6 as i64).wrapping_add(8_i64)), 0_i64, 10_i64]);
            let _ = sub_8e6370(&[l.v1235]);
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v40 = sub_1778620(&[0_i64, 10_i64]);
            return Some(if (l.v40 == 5_i64) { 129 } else { 139 });
        }
        129 => {
            l.v41 = l.v40;
            let _ = sub_974c30(&[l.v1235, (l.v40.wrapping_add(8_i64)), 0_i64, 23_i64]);
            let _ = sub_8e6370(&[l.v1235]);
            l.v42 = ((if ((l.v41.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v5 = (l.v1255 as u64);
            return Some(if ((l.v42 as i64) != 0_i64) { 130 } else { 138 });
        }
        130 => {
            return Some(if ((l.v6 as i64) != 5_i64) { 131 } else { 137 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if (l.v1218 != 0_i64) { 133 } else { 135 });
        }
        133 => {
            l.v93 = l.v1208;
            return Some(134);
        }
        134 => {
            let _ = free(&[l.v93]);
            return Some(135);
        }
        135 => {
            return Some(108);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = sub_974c30(&[l.v1235, ((l.v6 as i64).wrapping_add(8_i64)), 0_i64, 10_i64]);
            let _ = sub_8e6370(&[l.v1235]);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if (l.v1218 != 0_i64) { 140 } else { 141 });
        }
        140 => {
            let _ = free(&[l.v1208]);
            return Some(141);
        }
        141 => {
            let _ = sub_8e6510(&[l.v1255]);
            l.v5 = ((l.v1204 as i64) as u64);
            l.v6 = (l.v1267 as u64);
            return Some(142);
        }
        142 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v21 != (l.v5 as i64)) { 77 } else { 143 });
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
            let _ = sub_973760(&[l.v1235, l.v1267]);
            l.v43 = l.v1235;
            l.v5 = ((l.v1235.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(16_i64)) == 0_i64) { 147 } else { 171 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (l.v43 != 0_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = free(&[(l.v5 as i64)]);
            return Some(150);
        }
        150 => {
            let _ = sub_974570(&[l.v1219]);
            l.v5 = (l.v1221 as u64);
            l.v85 = sub_1778620(&[0_i64, 7_i64]);
            let _ = (l.v1235, 0_i64);
            let _ = sub_1777f80(&[l.v1235, l.v85]);
            l.v86 = sub_1778620(&[0_i64, 10_i64]);
            let _ = sub_8e6510(&[l.v86]);
            let _ = (l.v86, 2_i64);
            let _ = ((l.v86.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v86.wrapping_add(16_i64)), (l.v5 as i64));
            let _ = sub_9745c0(&[l.v1235, l.v1267]);
            return Some(if (l.v1235 == -1_i64) { 151 } else { 153 });
        }
        151 => {
            let _ = sub_90bce0(&[(l.v1235.wrapping_add(8_i64))]);
            return Some(310);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v87 = (l.v1235.wrapping_add(16_i64));
            let _ = qmemcpy(&[0_i64, l.v1235, 24_i64]);
            return Some(if (((l.v1235.wrapping_add(16_i64)) & 3_i64) != 0_i64) { 154 } else { 159 });
        }
        154 => {
            l.v88 = (0_i64.wrapping_add(0_i64));
            return Some(155);
        }
        155 => {
            return Some(if (l.v87 == l.v88) { 156 } else { 157 });
        }
        156 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v88 = (0_i64.wrapping_add(0_i64));
            return Some(157);
        }
        157 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64)), 32_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v87);
            return Some(if ((l.v87 & 3_i64) != 0_i64) { 155 } else { 158 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = sub_4fa770(&[l.v1235, (l.v87.wrapping_add(((l.v5 as i64).wrapping_add(28_i64)))), 1_i64, 1_i64]);
            l.v61 = (l.v1235.wrapping_add(8_i64));
            return Some(if ((l.v1235.wrapping_add(0_i64)) == 0_i64) { 160 } else { 168 });
        }
        _ => None,
    }
}

// split-helper 5/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part4(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9746b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9747e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = (l.v1235, (l.v1235.wrapping_add(8_i64)));
            let _ = ((l.v1235.wrapping_add(8_i64)), (l.v1235.wrapping_add(16_i64)));
            let _ = ((l.v1235.wrapping_add(16_i64)), 0_i64);
            let _ = sub_974640(&[l.v1235, 0_i64, 4_i64]);
            let _ = (l.v1255, 2_i64);
            let _ = sub_974640(&[l.v1235, l.v1255, 4_i64]);
            let _ = (l.v1255, (l.v87.wrapping_add(((l.v5 as i64).wrapping_add(28_i64)))));
            let _ = sub_974640(&[l.v1235, l.v1255, 4_i64]);
            let _ = (l.v1255, l.v87);
            let _ = sub_974640(&[l.v1235, l.v1255, 4_i64]);
            let _ = sub_974640(&[l.v1235, 0_i64, 4_i64]);
            l.v89 = (0_i64.wrapping_add(1_i64));
            let _ = sub_974640(&[l.v1235, (0_i64.wrapping_add(1_i64)), l.v87]);
            let _ = (l.v1255, (l.v5 as i64));
            let _ = sub_974640(&[l.v1235, l.v1255, 4_i64]);
            let _ = sub_974640(&[l.v1235, ("BIN".as_ptr() as i64), 4_i64]);
            l.v90 = l.v1220;
            let _ = sub_974640(&[l.v1235, l.v1220, (l.v5 as i64)]);
            l.v91 = l.v1235;
            l.v6 = ((l.v1235.wrapping_add(8_i64)) as u64);
            l.v5 = ((l.v1235.wrapping_add(16_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = free(&[l.v89]);
            return Some(162);
        }
        162 => {
            return Some(if (l.v1222 != 0_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = free(&[(l.v1222.wrapping_add(8_i64))]);
            return Some(164);
        }
        164 => {
            return Some(if (l.v1219 != 0_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = free(&[l.v90]);
            return Some(166);
        }
        166 => {
            let _ = sub_8e6510(&[l.v1267]);
            l.a2 = l.v1178;
            l.a3 = ((l.v8 as i64) as u64);
            l.v7 = l.v91;
            l.v4 = (l.v6 as i64);
            return Some(330);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = sub_16c973(&[l.v61, (l.v1235.wrapping_add(16_i64))]);
            return Some(170);
        }
        170 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(171);
        }
        171 => {
            l.v1199 = ((l.v1235.wrapping_add(8_i64)).wrapping_add((8_i64.wrapping_mul((l.v1235.wrapping_add(16_i64))))));
            l.v6 = (l.v1267 as u64);
            l.v44 = (l.v1235.wrapping_add(8_i64));
            l.v1212 = (l.v1235.wrapping_add(8_i64));
            l.v1187 = l.v1235;
            return Some(172);
        }
        172 => {
            return Some(if true { 173 } else { 307 });
        }
        173 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v44);
            l.v45 = (l.v44 as u64);
            l.v46 = sub_177ccd0(&[0_i64, 9_i64]);
            return Some(if (l.v46 == 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v46 = 0_i64;
            return Some(175);
        }
        175 => {
            l.v47 = 0_i64;
            return Some(if (l.v46 == 4_i64) { 176 } else { 179 });
        }
        176 => {
            l.v47 = 0_i64;
            return Some(if ((l.v45 as i64) < (l.v46.wrapping_add(3_i64))) { 177 } else { 178 });
        }
        177 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v47 = ((l.v46.wrapping_add(2_i64)).wrapping_add((32_i64.wrapping_mul((l.v45 as i64)))));
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v1188 = ((l.v45 as i64) as u64);
            let _ = sub_9746b0(&[l.v1255, l.v47]);
            l.v48 = sub_177ccd0(&[0_i64, 13_i64]);
            return Some(if (l.v48 == 0_i64) { 180 } else { 181 });
        }
        180 => {
            l.v48 = 0_i64;
            return Some(181);
        }
        181 => {
            return Some(if ((l.v48 != 2_i64) || ((l.v48.wrapping_add(1_i64)) != 0_i64)) { 182 } else { 184 });
        }
        182 => {
            return Some(307);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v1218 = (l.v48.wrapping_add(2_i64));
            l.v49 = sub_177ccd0(&[0_i64, 4_i64]);
            return Some(if (l.v49 == 0_i64) { 185 } else { 186 });
        }
        185 => {
            l.v49 = 0_i64;
            return Some(186);
        }
        186 => {
            return Some(if (l.v49 != 3_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(307);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), sub_9747e0(&[(l.v49.wrapping_add(2_i64)), (l.v49.wrapping_add(3_i64))]));
            l.v50 = sub_177ccd0(&[0_i64, 5_i64]);
            return Some(if (l.v50 == 0_i64) { 190 } else { 191 });
        }
        190 => {
            l.v50 = 0_i64;
            return Some(191);
        }
        191 => {
            return Some(if ((l.v50 != 2_i64) || ((l.v50.wrapping_add(1_i64)) != 0_i64)) { 192 } else { 194 });
        }
        192 => {
            return Some(307);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v1224 = ((l.v50.wrapping_add(2_i64)) as u64);
            l.v51 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v51 == 0_i64) { 195 } else { 196 });
        }
        195 => {
            l.v51 = 0_i64;
            return Some(196);
        }
        196 => {
            return Some(if (l.v51 == 1_i64) { 197 } else { 198 });
        }
        197 => {
            l.v1204 = ((((((l.v1204 as i64) >> 32) << 32) | (((l.v51.wrapping_add(1_i64)) as u32) as i64))) as u64);
            return Some(199);
        }
        198 => {
            l.v1204 = ((((((l.v1204 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(199);
        }
        199 => {
            let _ = sub_177ccd0(&[0_i64, 11_i64]);
            l.v52 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v52 == 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part5(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v52 = 0_i64;
            return Some(201);
        }
        201 => {
            return Some(if ((l.v52 != 2_i64) || ((l.v52.wrapping_add(1_i64)) != 0_i64)) { 202 } else { 204 });
        }
        202 => {
            return Some(307);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v53 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v53 == 0_i64) { 205 } else { 206 });
        }
        205 => {
            l.v53 = 0_i64;
            return Some(206);
        }
        206 => {
            return Some(if ((l.v53 == 2_i64) && ((l.v53.wrapping_add(1_i64)) == 0_i64)) { 207 } else { 208 });
        }
        207 => {
            l.v1197 = ((l.v53.wrapping_add(2_i64)) as u64);
            return Some(209);
        }
        208 => {
            l.v1197 = (0_i64 as u64);
            return Some(209);
        }
        209 => {
            l.v54 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v54 == 0_i64) { 210 } else { 211 });
        }
        210 => {
            l.v54 = 0_i64;
            return Some(211);
        }
        211 => {
            return Some(if (l.v54 == 2_i64) { 212 } else { 216 });
        }
        212 => {
            l.v55 = l.v1218;
            return Some(if ((l.v54.wrapping_add(1_i64)) != 0_i64) { 213 } else { 214 });
        }
        213 => {
            l.v56 = 0_i64;
            return Some(215);
        }
        214 => {
            l.v56 = (l.v54.wrapping_add(2_i64));
            return Some(215);
        }
        215 => {
            return Some(217);
        }
        216 => {
            l.v56 = 0_i64;
            l.v55 = l.v1218;
            return Some(217);
        }
        217 => {
            l.v54 = (((((l.v54 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), l.v54);
            return Some(if ((l.v55.wrapping_sub(5122_i64)) < 2_i64) { 218 } else { 219 });
        }
        218 => {
            l.v57 = (0_i64.wrapping_add(2_i64));
            return Some(223);
        }
        219 => {
            return Some(if ((l.v55.wrapping_sub(5120_i64)) <= 1_i64) { 220 } else { 222 });
        }
        220 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(224);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v57 = 0_i64;
            return Some(223);
        }
        223 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), l.v57);
            return Some(224);
        }
        224 => {
            l.v58 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v58 == 0_i64) { 225 } else { 226 });
        }
        225 => {
            l.v58 = 0_i64;
            return Some(226);
        }
        226 => {
            return Some(if ((l.v58 == 2_i64) && ((l.v58.wrapping_add(1_i64)) == 0_i64)) { 227 } else { 228 });
        }
        227 => {
            l.v60 = (l.v58.wrapping_add(2_i64));
            l.v59 = ((l.v1207 as i64).wrapping_add(0_i64));
            return Some(229);
        }
        228 => {
            l.v59 = ((l.v1207 as i64).wrapping_add(0_i64));
            l.v60 = (((l.v1207 as i64).wrapping_add(0_i64)).wrapping_mul((l.v1206.wrapping_add(0_i64))));
            return Some(229);
        }
        229 => {
            let _ = sub_4fa770(&[l.v1235, (4_i64.wrapping_mul(((l.v1224 as i64).wrapping_mul(l.v59)))), 1_i64, 1_i64]);
            l.v61 = (l.v1235.wrapping_add(8_i64));
            return Some(if ((l.v1235.wrapping_add(0_i64)) != 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(169);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = ((l.v1260.wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            l.v1215 = (l.v1235.wrapping_add(16_i64));
            let _ = ((l.v1260.wrapping_add(1_i64)), (l.v1235.wrapping_add(16_i64)));
            let _ = (((l.v1261 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_974860(&[0_i64, l.v59, ((3.4028235e38_f64).to_bits() as i64)]);
            let _ = sub_974860(&[0_i64, l.v59, ((-3.4028235e38_f64).to_bits() as i64)]);
            l.v1208 = (0_i64.wrapping_add(2_i64));
            l.v1194 = (0_i64.wrapping_add(1_i64));
            l.v1223 = (0_i64.wrapping_add(2_i64));
            l.v6 = ((0_i64.wrapping_add(1_i64)) as u64);
            let _ = ((l.v1216.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            l.v1213 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v59 != 0_i64) { 233 } else { 289 });
        }
        233 => {
            l.v62 = 0_i64;
            return Some(if ((l.v1224 as i64) == 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(290);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v1205 = l.v60;
            l.v63 = l.v1220;
            l.v64 = (l.v1221 as u64);
            l.v65 = ((l.v1197 as i64).wrapping_add(l.v56));
            l.v66 = (0_i64 as u64);
            return Some(237);
        }
        237 => {
            l.v1197 = (((l.v66 as i64).wrapping_add(1_i64)) as u64);
            l.v1215 = l.v65;
            l.v67 = 0_i64;
            return Some(238);
        }
        238 => {
            return Some(if true { 239 } else { 280 });
        }
        239 => {
            l.v68 = (l.v65.wrapping_add((l.v1206.wrapping_add(0_i64))));
            return Some(if (((if (l.v65 as u64).overflowing_add((l.v1206.wrapping_add(0_i64)) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || (l.v68 > (l.v64 as i64))) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part6(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_974640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(280);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(match l.v1218 {
                5120_i64 => 244, /* unrecovered variant at 0x91d800 */
                5121_i64 => 249, /* unrecovered variant at 0x91d800 */
                5122_i64 => 253, /* unrecovered variant at 0x91d800 */
                5123_i64 => 260, /* unrecovered variant at 0x91d800 */
                _ => 266, /* unrecovered default arm at 0x91d800 */
            });
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v69 = (0_i64 as i128);
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), (l.v65.wrapping_add(l.v63)));
            return Some(if ((l.v1204 as i64) == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(269);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v70 = (({ let _d = ((127.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v69 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as f32);
            return Some(268);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v69 = (0_i64 as i128);
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), (l.v65.wrapping_add(l.v63)));
            return Some(if ((l.v1204 as i64) != 0_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), ({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v69 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            return Some(251);
        }
        251 => {
            return Some(269);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(if (((l.v1217 as i64).wrapping_add(0_i64)) == 0_i64) { 254 } else { 255 });
        }
        254 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(255);
        }
        255 => {
            l.v69 = (0_i64 as i128);
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), (l.v65.wrapping_add(l.v63)));
            return Some(if ((l.v1204 as i64) == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(269);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v70 = (({ let _d = ((32767.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v69 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as f32);
            return Some(268);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if (((l.v1217 as i64).wrapping_add(0_i64)) == 0_i64) { 261 } else { 262 });
        }
        261 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(262);
        }
        262 => {
            l.v69 = (0_i64 as i128);
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), (l.v65.wrapping_add(l.v63)));
            return Some(if ((l.v1204 as i64) != 0_i64) { 263 } else { 264 });
        }
        263 => {
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), ({ let _d = ((65535.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v69 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            return Some(264);
        }
        264 => {
            return Some(269);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(281);
        }
        267 => {
            return Some(268);
        }
        268 => {
            let _ = (((l.v69 as i64).wrapping_add(0_i64)), fmaxf(&[(l.v70 as i64), ((-1.0_f64).to_bits() as i64)]));
            return Some(269);
        }
        269 => {
            return Some(if (l.v1208 == l.v67) { 270 } else { 271 });
        }
        270 => {
            let _ = sub_172658(&[l.v1208, l.v1208, 0_i64]);
            return Some(271);
        }
        271 => {
            l.v71 = ((l.v1194.wrapping_add(l.v67)) as i128);
            l.v72 = (_mm_cmpunord_ss(&[(l.v69 as i64), (l.v69 as i64)]) as i128);
            l.v73 = ((((l.v72 as i64).wrapping_add(0_i64)) & ((l.v71 as i64).wrapping_add(0_i64))) as i32);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), fminf(&[((l.v71 as i64).wrapping_add(0_i64)), ((l.v69 as i64).wrapping_add(0_i64))]));
            let _ = ((l.v1194.wrapping_add(l.v67)), ((_mm_andnot_ps(&[(l.v72 as i64), (l.v71 as i64)]).wrapping_add(0_i64)) | (l.v73 as i64)));
            return Some(if (l.v1223 == l.v67) { 272 } else { 273 });
        }
        272 => {
            let _ = sub_172658(&[l.v1223, l.v1223, 0_i64]);
            return Some(273);
        }
        273 => {
            l.v74 = (l.v67.wrapping_add(1_i64));
            l.v75 = (((l.v6 as i64).wrapping_add((4_i64.wrapping_mul(l.v67)))) as i128);
            l.v76 = ((((l.v72 as i64).wrapping_add(0_i64)) & ((l.v75 as i64).wrapping_add(0_i64))) as i32);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), fmaxf(&[((l.v75 as i64).wrapping_add(0_i64)), ((l.v69 as i64).wrapping_add(0_i64))]));
            let _ = (((l.v6 as i64).wrapping_add((4_i64.wrapping_mul(l.v67)))), ((((_mm_andnot_ps(&[(l.v72 as i64), (l.v75 as i64)]).wrapping_add(0_i64)) as u32) as i64) | (l.v76 as i64)));
            let _ = (l.v1235, ((l.v69 as i64).wrapping_add(0_i64)));
            let _ = sub_974640(&[l.v1260, l.v1235, 4_i64]);
            l.v65 = l.v68;
            l.v67 = l.v74;
            return Some(if (((l.v1207 as i64).wrapping_add(0_i64)) == l.v74) { 274 } else { 279 });
        }
        274 => {
            l.v65 = (l.v1215.wrapping_add(l.v1205));
            l.v66 = ((l.v1197 as i64) as u64);
            return Some(if ((l.v1197 as i64) == (l.v1224 as i64)) { 275 } else { 277 });
        }
        275 => {
            l.v1215 = (l.v1260.wrapping_add(1_i64));
            l.v62 = ((l.v1261 as i64).wrapping_add(0_i64));
            return Some(290);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(237);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(238);
        }
        _ => None,
    }
}

// split-helper 8/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part7(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1777f80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_974c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9750c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if (l.v1213 != 0_i64) { 282 } else { 283 });
        }
        282 => {
            let _ = free(&[(l.v6 as i64)]);
            return Some(283);
        }
        283 => {
            l.v5 = (l.v1212 as u64);
            return Some(if ((l.v1216.wrapping_add(0_i64)) != 0_i64) { 284 } else { 285 });
        }
        284 => {
            let _ = free(&[l.v1194]);
            return Some(285);
        }
        285 => {
            l.v43 = l.v1187;
            return Some(if ((l.v1260.wrapping_add(0_i64)) != 0_i64) { 286 } else { 287 });
        }
        286 => {
            let _ = free(&[(l.v1260.wrapping_add(1_i64))]);
            return Some(287);
        }
        287 => {
            return Some(307);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v62 = 0_i64;
            return Some(290);
        }
        290 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), sub_974950(&[l.v1267, l.v1219, l.v1215, l.v62]));
            l.v77 = sub_1778620(&[0_i64, 9_i64]);
            let _ = (l.v1235, (l.v1188 as i64));
            l.v78 = sub_1777f80(&[l.v1235, l.v77]);
            l.v79 = sub_1778620(&[0_i64, 10_i64]);
            let _ = sub_8e6510(&[l.v79]);
            let _ = (l.v79, 2_i64);
            let _ = ((l.v79.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(16_i64)), (l.v1206.wrapping_add(0_i64)));
            l.v80 = sub_1778620(&[0_i64, 13_i64]);
            let _ = sub_8e6510(&[l.v80]);
            let _ = (l.v80, 2_i64);
            let _ = ((l.v80.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v80.wrapping_add(16_i64)), 5126_i64);
            return Some(if (l.v78 == 5_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = sub_974c30(&[l.v1235, (l.v78.wrapping_add(8_i64)), 0_i64, 10_i64]);
            let _ = sub_8e6370(&[l.v1235]);
            let _ = sub_974c30(&[l.v1235, (l.v78.wrapping_add(8_i64)), 0_i64, 10_i64]);
            let _ = sub_8e6370(&[l.v1235]);
            return Some(292);
        }
        292 => {
            let _ = sub_9750c0(&[l.v1235, l.v1194, l.v1208]);
            return Some(if ((l.v1235.wrapping_add(0_i64)) == 255_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(170);
        }
        294 => {
            return Some(295);
        }
        295 => {
            let _ = (0_i64, l.v1235);
            l.v81 = sub_1778620(&[0_i64, 3_i64]);
            let _ = sub_8e6510(&[l.v81]);
            l.v82 = (0_i64 as i128);
            let _ = ((l.v81.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v81, (l.v82 as i64));
            let _ = sub_9750c0(&[l.v1235, (l.v6 as i64), l.v1223]);
            return Some(if ((l.v1235.wrapping_add(0_i64)) == 255_i64) { 296 } else { 297 });
        }
        296 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(297);
        }
        297 => {
            let _ = (0_i64, l.v1235);
            l.v83 = sub_1778620(&[0_i64, 3_i64]);
            let _ = sub_8e6510(&[l.v83]);
            l.v84 = (0_i64 as i128);
            let _ = ((l.v83.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v83, (l.v84 as i64));
            return Some(if (l.v1213 != 0_i64) { 298 } else { 299 });
        }
        298 => {
            let _ = free(&[(l.v6 as i64)]);
            return Some(299);
        }
        299 => {
            l.v5 = (l.v1212 as u64);
            return Some(if ((l.v1216.wrapping_add(0_i64)) != 0_i64) { 300 } else { 301 });
        }
        300 => {
            let _ = free(&[l.v1194]);
            return Some(301);
        }
        301 => {
            l.v43 = l.v1187;
            l.v6 = (l.v1267 as u64);
            return Some(if ((l.v1260.wrapping_add(0_i64)) != 0_i64) { 302 } else { 303 });
        }
        302 => {
            let _ = free(&[l.v1215]);
            return Some(303);
        }
        303 => {
            l.v44 = (((l.v1198 as i64).wrapping_add(0_i64)).wrapping_add(8_i64));
            let _ = sub_8e6510(&[l.v1255]);
            return Some(if ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)) == l.v1199) { 304 } else { 306 });
        }
        304 => {
            return Some(148);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(172);
        }
        307 => {
            let _ = sub_8e6510(&[l.v1255]);
            return Some(if (l.v43 != 0_i64) { 308 } else { 309 });
        }
        308 => {
            let _ = free(&[(l.v5 as i64)]);
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(if (l.v1222 != 0_i64) { 311 } else { 312 });
        }
        311 => {
            let _ = free(&[(l.v1222.wrapping_add(8_i64))]);
            return Some(312);
        }
        312 => {
            l.v17 = l.v1219;
            return Some(313);
        }
        313 => {
            l.a2 = l.v1178;
            l.a3 = ((l.v8 as i64) as u64);
            return Some(if (l.v17 != 0_i64) { 314 } else { 315 });
        }
        314 => {
            let _ = free(&[l.v1220]);
            l.a3 = ((l.v8 as i64) as u64);
            l.a2 = l.v1178;
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v4 = (((l.v1267.wrapping_add(0_i64)) as u8) as i64);
            l.v7 = -1_i64;
            return Some(if ((((l.v1267.wrapping_add(0_i64)) as u8) as i64) >= 3_i64) { 317 } else { 329 });
        }
        317 => {
            return Some(if ((((l.v1267.wrapping_add(0_i64)) as u8) as i64) == 3_i64) { 318 } else { 322 });
        }
        318 => {
            return Some(if ((l.v1267.wrapping_add(1_i64)) != 0_i64) { 319 } else { 320 });
        }
        319 => {
            let _ = free(&[(l.v1268.wrapping_add(0_i64))]);
            l.a3 = ((l.v8 as i64) as u64);
            l.a2 = l.v1178;
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part8(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3fea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(330);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if ((((l.v1267.wrapping_add(0_i64)) as u8) as i64) == 4_i64) { 323 } else { 326 });
        }
        323 => {
            l.v5 = ((l.v1268.wrapping_add(0_i64)) as u64);
            l.v4 = sub_8e6910(&[(l.v1268.wrapping_add(0_i64)), (l.v1268.wrapping_add(1_i64))]);
            return Some(if ((l.v1267.wrapping_add(1_i64)) != 0_i64) { 324 } else { 325 });
        }
        324 => {
            let _ = free(&[(l.v5 as i64)]);
            return Some(325);
        }
        325 => {
            return Some(327);
        }
        326 => {
            l.v4 = sub_8e6470(&[(l.v1267.wrapping_add(1_i64)), l.a2, (l.a3 as i64)]);
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.a2 = l.v1178;
            l.a3 = ((l.v8 as i64) as u64);
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v1218 = l.v7;
            return Some(if (l.v7 == -1_i64) { 331 } else { 332 });
        }
        331 => {
            l.v5 = ((l.a3 as i64) as u64);
            return Some(332);
        }
        332 => {
            l.v1223 = l.v4;
            return Some(if (l.v7 != -1_i64) { 333 } else { 334 });
        }
        333 => {
            l.a2 = l.v4;
            return Some(334);
        }
        334 => {
            let _ = sub_3fea60(&[l.v1235, l.a2, (l.v5 as i64)]);
            l.v94 = l.v1235;
            return Some(if (l.v1235 == 2_i64) { 335 } else { 390 });
        }
        335 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v1235.wrapping_add(24_i64)));
            let _ = (0_i64, (l.v1235.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v1268.wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.v1267.wrapping_add(0_i64)), 0_i64);
            l.v95 = (3_i64 as u64);
            return Some(if ((l.v1235.wrapping_add(8_i64)) < 0_i64) { 336 } else { 337 });
        }
        336 => {
            l.v95 = (((0_i64.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(337);
        }
        337 => {
            let _ = ((l.v1267.wrapping_add(1_i64)), 0_i64);
            return Some(match (l.v95 as i64) {
                0_i64 => 339, /* serde enum PrefabGen::CustomAsset */
                _ => 389, /* unrecovered default arm at 0x91d800 */
            });
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(match (0_i64.wrapping_add(8_i64)) {
                0_i64 => 341, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 343, /* serde enum PrefabGen::Geo */
                2_i64 => 345, /* serde enum PrefabGen::LoadObj */
                3_i64 => 347, /* serde enum PrefabGen::Sprite */
                4_i64 => 349, /* serde enum PrefabGen::Unknown */
                5_i64 => 351, /* unrecovered variant at 0x91d800 */
                6_i64 => 356, /* unrecovered variant at 0x91d800 */
                _ => 358, /* unrecovered default arm at 0x91d800 */
            });
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v96 = (0_i64.wrapping_add(2_i64));
            return Some(371);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v167 = (0_i64.wrapping_add(1_i64));
            l.v169 = 0_i64;
            return Some(358);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v167 = (0_i64.wrapping_add(5_i64));
            l.v169 = 0_i64;
            return Some(358);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v167 = (0_i64.wrapping_add(4_i64));
            l.v169 = 0_i64;
            return Some(358);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v166 = (0_i64.wrapping_add(9_i64));
            l.v167 = ((0_i64.wrapping_add(9_i64)).wrapping_add(39_i64));
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            return Some(352);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v166 = (0_i64.wrapping_add(9_i64));
            l.v167 = ((0_i64.wrapping_add(9_i64)).wrapping_add(28_i64));
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            return Some(352);
        }
        352 => {
            return Some(if (l.v166 != 0_i64) { 353 } else { 354 });
        }
        353 => {
            l.v169 = l.v168;
            return Some(354);
        }
        354 => {
            return Some(358);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v167 = 0_i64;
            l.v169 = 0_i64;
            return Some(358);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v1219 = l.v169;
            l.v1220 = l.v167;
            let _ = (l.v1255, l.v1219);
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            l.v127 = 0_i64;
            return Some(362);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part9(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35c100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8ebad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add(24_i64)) != 0_i64) { 361 } else { 363 });
        }
        361 => {
            let _ = (l.v1255, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v1255.wrapping_add(16_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(24_i64)));
            let _ = ((l.v1255.wrapping_add(24_i64)), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v1255.wrapping_add(32_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(32_i64)));
            let _ = ((l.v1255.wrapping_add(40_i64)), 0_i64);
            l.v127 = 0_i64;
            return Some(362);
        }
        362 => {
            l.v123 = (sub_34ccb0(&[0_i64, 0_i64, l.v127, l.v1255]) as i8);
            return Some(364);
        }
        363 => {
            l.v123 = (sub_1774c90(&[(0_i64.wrapping_add(1_i64)), l.v1267]) as i8);
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(if ((l.v123 as i64) == 0_i64) { 366 } else { 368 });
        }
        366 => {
            return Some(384);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(380);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v96 = (0_i64.wrapping_add(1_i64));
            return Some(371);
        }
        371 => {
            l.v123 = (sub_35c100(&[l.v96, l.v1267]) as i8);
            return Some(365);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(if (sub_8ebad0(&[0_i64, 0_i64, 13_i64]) != 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(380);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 377 } else { 383 });
        }
        377 => {
            l.v124 = (0_i64.wrapping_add(1_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v125 = ((0_i64.wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul((0_i64.wrapping_add(2_i64))))));
            return Some(378);
        }
        378 => {
            let _ = ((l.v1254.wrapping_add(0_i64)), l.v124);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v126 = (l.v124.wrapping_add(24_i64));
            l.v1219 = l.v126;
            let _ = (l.v1255, l.v1254);
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(16_i64)), l.v1219);
            let _ = ((l.v1255.wrapping_add(24_i64)), 0_i64);
            return Some(if (sub_34ccb0(&[0_i64, 0_i64, 0_i64, l.v1255]) != 0_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(380);
        }
        380 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v1229 as i64), 0_i64, 0_i64]);
            return Some(381);
        }
        381 => {
            l.v124 = (l.v126.wrapping_add(8_i64));
            return Some(if (l.v124 != l.v125) { 378 } else { 382 });
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            let _ = (((l.v1261 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v1260, 0_i64);
            let _ = sub_975ff0(&[(l.v1235.wrapping_add(8_i64))]);
            let _ = ((l.v1222.wrapping_add(16_i64)), ((l.v1261 as i64).wrapping_add(0_i64)));
            l.si128 = (_mm_load_si128(&[l.v1260]) as i128);
            let _ = (l.v1222, (l.si128 as i64));
            l.v171 = l.v1288;
            let _ = ((l.v1288.wrapping_add(3_i64)), ((l.v1261 as i64).wrapping_add(0_i64)));
            let _ = ((l.v171.wrapping_add(8_i64)), (l.si128 as i64));
            let _ = (l.v171, -1_i64);
            return Some(if ((l.v1218.wrapping_sub(1_i64)) < -2_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(3276);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return None;
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            let _ = (((l.v1261 as i64).wrapping_add(0_i64)), (l.v1235.wrapping_add(24_i64)));
            let _ = (l.v1260, (l.v1235.wrapping_add(8_i64)));
            let _ = memcpy(&[(l.v1300 as i64), (l.v1235.wrapping_add(32_i64)), 528_i64]);
            let _ = (l.v1222, _mm_load_si128(&[l.v1260]));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v1222);
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v1261 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v94);
            l.v1200 = 0_i64;
            l.v1201 = 0_i64;
            l.v1202 = (0_i64 as u64);
            l.v97 = l.v1305;
            l.v98 = ((l.v1305.wrapping_add((13_i64.wrapping_mul(l.v1306)))) as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), ((l.v1209.wrapping_add(0_i64)).wrapping_add(3_i64)));
            l.v1195 = ((l.v1209.wrapping_add(0_i64)).wrapping_add(4_i64));
            l.v1208 = ((l.v1209.wrapping_add(0_i64)).wrapping_add(5_i64));
            l.v1179 = (l.v1209.wrapping_add(0_i64));
            let _ = ((l.v1206.wrapping_add(0_i64)), ((l.v1209.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            l.v1204 = ((l.v98 as i64) as u64);
            return Some(if (l.v1305 != (l.v98 as i64)) { 391 } else { 393 });
        }
        391 => {
            return Some(1882);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v100 = (l.nmemb as i64);
            return Some(if ((l.nmemb as i64) != 0_i64) { 395 } else { 399 });
        }
        395 => {
            l.v101 = calloc(&[(l.nmemb as i64), 1_i64]);
            return Some(if (l.v101 == 0_i64) { 396 } else { 398 });
        }
        396 => {
            return Some(1870);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(400);
        }
        399 => {
            l.v101 = (0_i64.wrapping_add(1_i64));
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part10(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_976110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9764f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f2a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v1289 = l.v100;
            l.v1290 = l.v101;
            l.v1291 = (l.v100 as u64);
            l.v128 = (592_i64.wrapping_mul((l.v1311 as i64)));
            l.v129 = l.v1310;
            l.v130 = 0_i64;
            l.v131 = l.v1310;
            return Some(401);
        }
        401 => {
            return Some(if (l.v128 != l.v130) { 402 } else { 417 });
        }
        402 => {
            return Some(if ((l.v131.wrapping_add(8_i64)) != -2_i64) { 403 } else { 409 });
        }
        403 => {
            l.v132 = ((l.v129.wrapping_add((l.v130.wrapping_add(120_i64)))) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v132 as i64)) { 404 } else { 406 });
        }
        404 => {
            return Some(608);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(if (((sub_97f2a0(&[0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v132 as i64)))))]) & 1_i64) != 0_i64) && (((l.v133 as i64) < (l.v1291 as i64)) && (l.v1290 != 0_i64))) { 407 } else { 408 });
        }
        407 => {
            let _ = ((l.v1290.wrapping_add((l.v133 as i64))), 1_i64);
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(if ((l.v131.wrapping_add(116_i64)) != -2_i64) { 410 } else { 416 });
        }
        410 => {
            l.v134 = ((l.v129.wrapping_add((l.v130.wrapping_add(552_i64)))) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v134 as i64)) { 411 } else { 413 });
        }
        411 => {
            return Some(648);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(if ((sub_97f2a0(&[0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v134 as i64)))))]) == 1_i64) && (((l.v135 as i64) < (l.v1291 as i64)) && (l.v1290 != 0_i64))) { 414 } else { 415 });
        }
        414 => {
            let _ = ((l.v1290.wrapping_add((l.v135 as i64))), 1_i64);
            return Some(415);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v131 = (l.v131 as i64).wrapping_add(592_i64);
            l.v130 = (l.v130 as i64).wrapping_add(592_i64);
            return Some(401);
        }
        417 => {
            let _ = (l.v1255, l.v1308);
            let _ = ((l.v1255.wrapping_add(8_i64)), (l.v1308.wrapping_add(((l.nmemb as i64).wrapping_shl((7_i64 as u32))))));
            let _ = ((l.v1255.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(32_i64)), l.v1289);
            let _ = ((l.v1255.wrapping_add(40_i64)), l.v1200);
            let _ = ((l.v1255.wrapping_add(48_i64)), (l.v1209.wrapping_add(0_i64)));
            let _ = sub_976110(&[0_i64, l.v1255]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 418 } else { 420 });
        }
        418 => {
            let _ = sub_153e4a0(&[]);
            l.v140 = 0_i64;
            l.v163 = 0_i64;
            l.v162 = 8_i64;
            return Some(472);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v136 = 3_i64;
            return Some(if ((((l.v1255.wrapping_add(8_i64)).wrapping_sub(l.v1255)).wrapping_shr((7_i64 as u32))) >= 4_i64) { 421 } else { 422 });
        }
        421 => {
            l.v136 = (((l.v1255.wrapping_add(8_i64)).wrapping_sub(l.v1255)).wrapping_shr((7_i64 as u32)));
            return Some(422);
        }
        422 => {
            l.v137 = (l.v136.wrapping_add(1_i64));
            l.v138 = ((32_i64.wrapping_mul(l.v137)) as u64);
            l.v139 = malloc(&[(32_i64.wrapping_mul(l.v137))]);
            return Some(if (l.v139 == 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(3233);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v140 = l.v139;
            l.v141 = (0_i64 as i128);
            let _ = ((l.v139.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v139, (l.v141 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v137);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v139);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1255.wrapping_add(48_i64)));
            l.v142 = (_mm_loadu_si128(&[l.v1255]) as i128);
            let _ = ((l.v1235.wrapping_add(32_i64)), (l.v1255.wrapping_add(32_i64)));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v1255.wrapping_add(16_i64)));
            let _ = (l.v1235, (l.v142 as i64));
            l.v143 = (1_i64 as u64);
            l.i = 0_i64;
            return Some(426);
        }
        426 => {
            return Some(if true { 427 } else { 434 });
        }
        427 => {
            let _ = sub_976110(&[l.v1267, l.v1235]);
            return Some(if ((l.v1267.wrapping_add(0_i64)) == -1_i64) { 429 } else { 431 });
        }
        428 => {
            l.i = (l.i as i64).wrapping_add(32_i64);
            return Some(426);
        }
        429 => {
            return Some(434);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(if ((l.v143 as i64) == (0_i64.wrapping_add(0_i64))) { 432 } else { 433 });
        }
        432 => {
            let _ = sub_1925a0(&[0_i64, (l.v143 as i64), ({ let _ = ((((l.v1235.wrapping_add(8_i64)).wrapping_sub(l.v1235)).wrapping_shr((7_i64 as u32))).wrapping_add(1_i64)); ({ let _ = 8_i64; 32_i64 }) })]);
            l.v140 = (0_i64.wrapping_add(1_i64));
            return Some(433);
        }
        433 => {
            l.v145 = (_mm_loadu_si128(&[l.v1267]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v140.wrapping_add((l.i.wrapping_add(48_i64)))), l.v1268);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v140.wrapping_add((l.i.wrapping_add(32_i64)))), (l.v145 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(426);
        }
        434 => {
            l.v146 = (0_i64.wrapping_add(0_i64));
            return Some(if ((sub_153e4a0(&[]) > 1_i64) && ((l.v143 as i64) >= 2_i64)) { 435 } else { 446 });
        }
        435 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v143 as i64));
            let _ = sub_1925a0(&[0_i64, 0_i64, (l.v143 as i64), 8_i64, 8_i64]);
            l.v163 = (0_i64.wrapping_add(0_i64));
            l.v172 = (0_i64.wrapping_add(2_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64)))) < (l.v143 as i64)) { 436 } else { 437 });
        }
        436 => {
            let _ = sub_172620(&[0_i64, 47_i64, 0_i64]);
            return Some(437);
        }
        437 => {
            l.v173 = (l.v146 as u64);
            l.v165 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v1255, (l.v173 as i64));
            let _ = ((l.v1255.wrapping_add(8_i64)), l.v140);
            let _ = ((l.v1255.wrapping_add(16_i64)), (l.v143 as i64));
            let _ = ((l.v1235.wrapping_add(24_i64)), (l.v143 as i64));
            let _ = (l.v1235, (l.v1255.wrapping_add(24_i64)));
            let _ = ((l.v1235.wrapping_add(8_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))))));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v143 as i64));
            return Some(if ((l.v173 as i64) < (l.v143 as i64)) { 438 } else { 439 });
        }
        438 => {
            let _ = sub_172620(&[0_i64, 47_i64, 0_i64]);
            return Some(439);
        }
        439 => {
            l.v174 = (sub_153e4a0(&[]) as u64);
            let _ = sub_9764f0(&[l.v1267, (l.v143 as i64), 0_i64, (l.v174 as i64), 1_i64, l.v140, (l.v143 as i64), l.v1235]);
            let _ = free(&[l.v140]);
            let _ = (l.v1255, (l.v1268.wrapping_add(0_i64)));
            return Some(if ((l.v1268.wrapping_add(0_i64)) != (l.v143 as i64)) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part11(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = (l.v1235, 0_i64);
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v1255);
            let _ = ((l.v1235.wrapping_add(24_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, l.v1235, 0_i64]);
            return Some(441);
        }
        441 => {
            l.v164 = (((l.v143 as i64).wrapping_add(l.v172)) as u64);
            return Some(if ((l.v164 as i64) > 576460752303423487_i64) { 442 } else { 444 });
        }
        442 => {
            return Some(3188);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(476);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v1179 = l.v146;
            l.v154 = (l.v140.wrapping_add((32_i64.wrapping_mul((l.v143 as i64)))));
            l.v155 = 0_i64;
            return Some(447);
        }
        447 => {
            return Some(if (2_i64 != 0_i64) { 448 } else { 471 });
        }
        448 => {
            l.v158 = l.v155;
            l.v159 = (l.v140.wrapping_add((4_i64.wrapping_mul(l.v155))));
            l.v160 = (l.v140.wrapping_add(((4_i64.wrapping_mul(l.v155)).wrapping_add(8_i64))));
            l.v157 = ((l.v140.wrapping_add(((4_i64.wrapping_mul(l.v155)).wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v157 as i64) == 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(455);
        }
        450 => {
            return Some(451);
        }
        451 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_8f6b20(&[l.v1255, (l.v140.wrapping_add(((4_i64.wrapping_mul(l.v155)).wrapping_add(8_i64)))), (l.v157 as i64), (l.v140.wrapping_add(((4_i64.wrapping_mul(l.v155)).wrapping_add(24_i64))))]);
            return Some(if (l.v1255 == -1_i64) { 452 } else { 460 });
        }
        452 => {
            return Some(if ((l.v1255.wrapping_add(8_i64)) != 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = free(&[(l.v1255.wrapping_add(16_i64))]);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v156 = 0_i64;
            return Some(if (l.v159 == 0_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(466);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(464);
        }
        459 => {
            return Some(460);
        }
        460 => {
            let _ = qmemcpy(&[l.v1235, l.v1255, 40_i64]);
            l.v161 = malloc(&[56_i64]);
            return Some(if (l.v161 == 0_i64) { 461 } else { 462 });
        }
        461 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(462);
        }
        462 => {
            l.v156 = l.v161;
            let _ = ((l.v161.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v161.wrapping_add(1_i64)), 1_i64);
            l.v151 = ((l.v1235.wrapping_add(16_i64)) as i128);
            let _ = ((l.v161.wrapping_add(1_i64)), _mm_load_si128(&[l.v1235]));
            let _ = ((l.v161.wrapping_add(2_i64)), (l.v151 as i64));
            let _ = (((l.v161.wrapping_add(3_i64)).wrapping_add(0_i64)), (l.v1235.wrapping_add(32_i64)));
            return Some(if (l.v159 != 0_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(464);
        }
        464 => {
            let _ = free(&[l.v160]);
            return Some(465);
        }
        465 => {
            return Some(466);
        }
        466 => {
            let _ = ((l.v140.wrapping_add(l.v158)), l.v156);
            l.v155 = (l.v158.wrapping_add(8_i64));
            return Some(if ((l.v140.wrapping_add(((4_i64.wrapping_mul(l.v158)).wrapping_add(32_i64)))) != l.v154) { 467 } else { 469 });
        }
        467 => {
            return Some(447);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(471);
        }
        470 => {
            return Some(447);
        }
        471 => {
            l.v162 = (l.v140.wrapping_add((l.v158.wrapping_add(8_i64))));
            l.v163 = (4_i64.wrapping_mul(l.v1179));
            return Some(472);
        }
        472 => {
            l.v164 = (((l.v162.wrapping_sub(l.v140)).wrapping_shr((3_i64 as u32))) as u64);
            l.v165 = l.v140;
            return Some(if ((l.v164 as i64) > 576460752303423487_i64) { 473 } else { 475 });
        }
        473 => {
            return Some(3188);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(if ((l.v164 as i64) != 0_i64) { 477 } else { 492 });
        }
        477 => {
            l.v138 = ((16_i64.wrapping_mul((l.v164 as i64))) as u64);
            l.v175 = malloc(&[(16_i64.wrapping_mul((l.v164 as i64)))]);
            return Some(if (l.v175 == 0_i64) { 478 } else { 480 });
        }
        478 => {
            return Some(3233);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part12(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44df10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v176 = l.v175;
            l.v177 = ((((l.v164 as i64).wrapping_add(2305843009213693951_i64)) & 2305843009213693951_i64) as u64);
            l.v178 = (((l.v164 as i64) & 3_i64) as u64);
            return Some(if ((l.v177 as i64) >= 3_i64) { 481 } else { 487 });
        }
        481 => {
            l.v181 = (((l.v177 as i64).wrapping_add(1_i64)) & 4611686018427387900_i64);
            let _ = (0_i64, 0_i64);
            l.v179 = 0_i64;
            return Some(482);
        }
        482 => {
            l.v157 = (0_i64 as u64);
            l.v182 = (l.v165.wrapping_add(0_i64));
            let _ = ((l.v176.wrapping_add((2_i64.wrapping_mul((l.v157 as i64))))), 0_i64);
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(8_i64)))), l.v182);
            l.v183 = (l.v165.wrapping_add(((l.v157 as i64).wrapping_add(8_i64))));
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(16_i64)))), 0_i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(24_i64)))), l.v183);
            l.v184 = (l.v165.wrapping_add(((l.v157 as i64).wrapping_add(16_i64))));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(40_i64)))), l.v184);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v185 = (l.v165.wrapping_add(((l.v157 as i64).wrapping_add(24_i64))));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v176.wrapping_add(((2_i64.wrapping_mul((l.v157 as i64))).wrapping_add(56_i64)))), l.v185);
            l.v179 = (l.v179 as i64).wrapping_add(4_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (0_i64, ((l.v157 as i64).wrapping_add(32_i64)));
            return Some(if (l.v181 != l.v179) { 482 } else { 483 });
        }
        483 => {
            return Some(if (((l.v164 as i64) & 3_i64) != 0_i64) { 484 } else { 486 });
        }
        484 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v180 = (l.v165.wrapping_add(((l.v157 as i64).wrapping_add(32_i64))));
            return Some(488);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(491);
        }
        487 => {
            l.v179 = 0_i64;
            l.v180 = l.v165;
            return Some(488);
        }
        488 => {
            l.v157 = ((l.v176.wrapping_add(((16_i64.wrapping_mul(l.v179)).wrapping_add(8_i64)))) as u64);
            let _ = (0_i64, (8_i64.wrapping_mul((l.v178 as i64))));
            l.v179 = (l.v179 as i64).wrapping_add((l.v178 as i64));
            l.v186 = 0_i64;
            return Some(489);
        }
        489 => {
            let _ = (0_i64, (l.v180.wrapping_add(l.v186)));
            let _ = (((l.v157 as i64).wrapping_add(((2_i64.wrapping_mul(l.v186)).wrapping_sub(8_i64)))), 0_i64);
            let _ = (((l.v157 as i64).wrapping_add((2_i64.wrapping_mul(l.v186)))), 0_i64);
            l.v186 = (l.v186 as i64).wrapping_add(8_i64);
            return Some(if (0_i64 != l.v186) { 489 } else { 490 });
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(493);
        }
        492 => {
            l.v176 = 8_i64;
            l.v164 = (0_i64 as u64);
            l.v179 = 0_i64;
            return Some(493);
        }
        493 => {
            return Some(if (l.v163 != 0_i64) { 494 } else { 495 });
        }
        494 => {
            let _ = free(&[l.v165]);
            return Some(495);
        }
        495 => {
            l.v1284 = (1_i64 as i8);
            l.v1283 = (0_i64 as i32);
            let _ = ((l.v1267.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1267.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v1268, 0_i64);
            l.v1269 = 16_i64;
            l.v1270 = (0_i64 as i128);
            l.v1271 = 16_i64;
            l.v1272 = (0_i64 as i128);
            l.v1273 = 8_i64;
            l.v1274 = (0_i64 as u64);
            l.v1275 = ((l.v164 as i64) as u64);
            l.v1276 = l.v176;
            l.v1277 = l.v179;
            l.v1278 = 0_i64;
            l.v1279 = 16_i64;
            l.v1280 = (0_i64 as i128);
            l.v1281 = 8_i64;
            l.v1282 = 0_i64;
            return Some(if (l.v1324 != -1_i64) { 496 } else { 497 });
        }
        496 => {
            l.v1284 = (2_i64 as i8);
            return Some(497);
        }
        497 => {
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 498 } else { 499 });
        }
        498 => {
            l.v187 = __readfsqword(&[4294967272_i64]);
            l.v157 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(500);
        }
        499 => {
            l.v187 = sub_1846ab0(&[0_i64, 0_i64, (l.v157 as i64)]);
            let _ = __writefsqword(&[4294967280_i64, (l.v157 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(500);
        }
        500 => {
            l.v1224 = (1152921504606846976_i64 as u64);
            let _ = __writefsqword(&[4294967272_i64, (l.v187.wrapping_add(1_i64))]);
            let _ = (l.v1260, 0_i64);
            l.v1261 = (_mm_load_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v1262 = l.v187;
            l.v1263 = ((l.v157 as i64) as u64);
            l.v188 = l.v1312;
            l.v189 = ((l.v1312.wrapping_add((15_i64.wrapping_mul((l.v1313 as i64))))) as u64);
            let _ = ((l.v1206.wrapping_add(0_i64)), (l.v189 as i64));
            return Some(501);
        }
        501 => {
            return Some(if (l.v188 != (l.v1206.wrapping_add(0_i64))) { 502 } else { 552 });
        }
        502 => {
            l.v189 = ((l.v188.wrapping_add(15_i64)) as u64);
            l.v1179 = (l.v188.wrapping_add(15_i64));
            l.v157 = ((l.v188.wrapping_add(5_i64)) as u64);
            l.v190 = (((l.v157 as i64).wrapping_add((120_i64.wrapping_mul((l.v188.wrapping_add(6_i64)))))) as u64);
            return Some(503);
        }
        503 => {
            return Some(if true { 504 } else { 551 });
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(if true { 507 } else { 516 });
        }
        507 => {
            return Some(if ((l.v157 as i64) == (l.v190 as i64)) { 508 } else { 510 });
        }
        508 => {
            l.v188 = l.v1179;
            return Some(501);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v196 = (((l.v157 as i64).wrapping_add(120_i64)) as u64);
            return Some(if (((l.v157 as i64).wrapping_add(64_i64)) == 1_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(516);
        }
        512 => {
            return Some(513);
        }
        513 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if (0_i64 != 0_i64) { 514 } else { 515 });
        }
        514 => {
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1235, l.v1255);
            let _ = sub_225270(&[0_i64, 0_i64, l.v1235, 0_i64, 0_i64]);
            return Some(515);
        }
        515 => {
            l.v157 = ((l.v196 as i64) as u64);
            return Some(506);
        }
        516 => {
            l.v197 = (((l.v157 as i64).wrapping_add(68_i64)) as u64);
            return Some(if ((l.v1311 as i64) <= (l.v197 as i64)) { 517 } else { 518 });
        }
        517 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(518);
        }
        518 => {
            let _ = sub_44df10(&[l.v1235, 0_i64, (l.v157 as i64), 0_i64]);
            l.v157 = ((l.v196 as i64) as u64);
            return Some(if (l.v1235 == 0_i64) { 505 } else { 519 });
        }
        519 => {
            l.v198 = l.v1262;
            l.v199 = ((l.v1263 as i64) as u64);
            return Some(if (((l.v1261 as i64).wrapping_add(0_i64)) == 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part13(l: &mut Locals91D800, pc: usize) -> Option<usize> {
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
    #[allow(non_snake_case)] let sub_18fcb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = sub_18fcb0(&[l.v1260, l.v1262]);
            return Some(521);
        }
        521 => {
            l.v200 = (((l.v199 as i64) ^ (l.v197 as i64)) as u64);
            l.v201 = ((l.v199 as i64) ^ 7237128888997146477_i64);
            l.v200 = (((l.v200 as i64) ^ 0_i64) as u64);
            l.v202 = (l.v201.wrapping_add((l.v198 ^ 8317987319222330741_i64)));
            l.v203 = (((l.v200 as i64).wrapping_add((l.v198 ^ 7816392313619706465_i64))) as u64);
            l.v204 = (l.v202 ^ ((l.v201 as u64).rotate_left(13_i64 as u32) as i64));
            l.v205 = ((l.v203 as i64) ^ (((l.v200 as i64) as u64).rotate_left(16_i64 as u32) as i64));
            l.v206 = ((l.v204.wrapping_add((l.v203 as i64))) as u64);
            l.v207 = (l.v205.wrapping_add(((l.v202 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v208 = ((l.v206 as i64) ^ ((l.v204 as u64).rotate_left(17_i64 as u32) as i64));
            l.v209 = ((l.v197 as i64) ^ l.v207);
            let _ = (0_i64, 576460752303423488_i64);
            l.v210 = (((l.v205 as u64).rotate_left(21_i64 as u32) as i64) ^ (l.v207 ^ 576460752303423488_i64));
            l.v211 = (l.v208.wrapping_add(l.v209));
            l.v212 = (l.v210.wrapping_add((((l.v206 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v213 = (l.v211 ^ ((l.v208 as u64).rotate_left(13_i64 as u32) as i64));
            l.v214 = (l.v212 ^ ((l.v210 as u64).rotate_left(16_i64 as u32) as i64));
            l.v215 = (l.v213.wrapping_add(l.v212));
            l.v216 = (l.v214.wrapping_add(((l.v211 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v217 = (l.v215 ^ ((l.v213 as u64).rotate_left(17_i64 as u32) as i64));
            l.v218 = (l.v216 ^ ((l.v214 as u64).rotate_left(21_i64 as u32) as i64));
            l.v219 = (l.v217.wrapping_add((l.v216 ^ 576460752303423488_i64)));
            l.v220 = (l.v218.wrapping_add((((l.v215 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v221 = (l.v219 ^ ((l.v217 as u64).rotate_left(13_i64 as u32) as i64));
            l.v222 = (l.v220 ^ ((l.v218 as u64).rotate_left(16_i64 as u32) as i64));
            l.v223 = (l.v221.wrapping_add(l.v220));
            l.v224 = (l.v222.wrapping_add(((l.v219 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v225 = (l.v223 ^ ((l.v221 as u64).rotate_left(17_i64 as u32) as i64));
            l.v226 = (l.v224 ^ ((l.v222 as u64).rotate_left(21_i64 as u32) as i64));
            l.v227 = (l.v225.wrapping_add(l.v224));
            l.v228 = (l.v226.wrapping_add(((l.v223 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v229 = (l.v227 ^ ((l.v225 as u64).rotate_left(13_i64 as u32) as i64));
            l.v230 = (l.v228 ^ ((l.v226 as u64).rotate_left(16_i64 as u32) as i64));
            l.v231 = (l.v229.wrapping_add(l.v228));
            l.v232 = (l.v230.wrapping_add(((l.v227 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v233 = (l.v231 ^ ((l.v229 as u64).rotate_left(17_i64 as u32) as i64));
            l.v234 = (l.v232 ^ ((l.v230 as u64).rotate_left(21_i64 as u32) as i64));
            l.v235 = (l.v234.wrapping_add(((l.v231 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v236 = ((l.v233.wrapping_add(l.v232)) ^ ((l.v233 as u64).rotate_left(13_i64 as u32) as i64));
            l.v194 = ((((l.v236 as u64).rotate_left(17_i64 as u32) as i64) ^ ((((l.v235 ^ ((l.v234 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ ((l.v236.wrapping_add(l.v235)) ^ (((l.v236.wrapping_add(l.v235)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v237 = (l.v1260.wrapping_add(0_i64));
            l.v189 = (((l.v194 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v238 = (_mm_cvtsi32_si128(&[((l.v194 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v239 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v238 as i64), (l.v238 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.j = (0_i64 as u64);
            return Some(522);
        }
        522 => {
            return Some(if true { 523 } else { 540 });
        }
        523 => {
            let _ = (0_i64, ((l.v1260.wrapping_add(1_i64)) & (l.v194 as i64)));
            l.v151 = (_mm_loadu_si128(&[((l.v1260.wrapping_add(0_i64)).wrapping_add(0_i64))]) as i128);
            l.v152 = (_mm_cmpeq_epi8(&[(l.v151 as i64), (l.v239 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v152 as i64)]));
            return Some(if (0_i64 != 0_i64) { 525 } else { 527 });
        }
        524 => {
            l.j = ((l.j as i64).wrapping_add(16_i64) as u64);
            return Some(522);
        }
        525 => {
            return Some(540);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(if (0_i64 != 1_i64) { 529 } else { 533 });
        }
        529 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v151 as i64)]));
            return Some(if (0_i64 == 0_i64) { 530 } else { 532 });
        }
        530 => {
            let _ = (0_i64, 0_i64);
            return Some(539);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v1260.wrapping_add(1_i64)) & (0_i64.wrapping_add(0_i64))));
            return Some(533);
        }
        533 => {
            let _ = (((l.v152 as i64).wrapping_add(0_i64)), -1_i64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v151 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 534 } else { 538 });
        }
        534 => {
            let _ = (0_i64, ((l.v1260.wrapping_add(0_i64)).wrapping_add(0_i64)));
            return Some(if ((0_i64 & 128_i64) == 0_i64) { 535 } else { 536 });
        }
        535 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.v1260.wrapping_add(0_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v1260.wrapping_add(0_i64)).wrapping_add(0_i64)));
            return Some(536);
        }
        536 => {
            let _ = (((0_i64 as u8) as i64), (0_i64 & 1_i64));
            l.j = (((l.v1260.wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64))) as u64);
            let _ = (((l.v1260.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v189 as i64));
            let _ = ((l.v237.wrapping_add(((l.j as i64).wrapping_add(16_i64)))), (l.v189 as i64));
            l.v189 = (0_i64 as u64);
            l.v151 = (_mm_shuffle_pd(&[_mm_cvtsi32_si128(&[0_i64]), 0_i64, 2_i64]) as i128);
            l.v1261 = (_mm_sub_epi64(&[_mm_load_si128(&[(l.v1261 as i64)]), (l.v151 as i64)]) as i128);
            l.v195 = (0_i64.wrapping_neg());
            let _ = (0_i64, -16_i64);
            let _ = ((l.v237.wrapping_add((0_i64.wrapping_sub(16_i64)))), (l.v197 as i64));
            return Some(550);
        }
        537 => {
            return Some(538);
        }
        538 => {
            let _ = (0_i64, 1_i64);
            return Some(539);
        }
        539 => {
            l.v194 = (((l.j as i64).wrapping_add((0_i64.wrapping_add(16_i64)))) as u64);
            return Some(522);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(if true { 542 } else { 549 });
        }
        542 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v192 = ((l.v1260.wrapping_add(1_i64)) & (0_i64.wrapping_add(0_i64)));
            return Some(if ((l.v197 as i64) == ((l.v1260.wrapping_add(0_i64)).wrapping_sub(((2_i64.wrapping_mul(l.v192)).wrapping_sub(2_i64))))) { 543 } else { 545 });
        }
        543 => {
            return Some(549);
        }
        544 => {
            return Some(545);
        }
        545 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(528);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(541);
        }
        549 => {
            l.v195 = (l.v192.wrapping_neg());
            return Some(550);
        }
        550 => {
            let _ = ((l.v237.wrapping_add(((16_i64.wrapping_mul(l.v195)).wrapping_sub(8_i64)))), 1_i64);
            l.v157 = ((l.v196 as i64) as u64);
            return Some(503);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v6 = (l.v1310 as u64);
            l.v240 = (l.v1310.wrapping_add((592_i64.wrapping_mul((l.v1311 as i64)))));
            l.v241 = 0_i64;
            l.v242 = 4575657222473777152_i64;
            l.v243 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if (l.v1310 != l.v240) { 553 } else { 740 });
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(if true { 555 } else { 739 });
        }
        555 => {
            return Some(if (((l.v1261 as i64).wrapping_add(1_i64)) != 0_i64) { 556 } else { 582 });
        }
        556 => {
            l.v244 = (sub_5891a0(&[l.v1262, (l.v1263 as i64), l.v241]) as u64);
            l.v157 = ((l.v1260.wrapping_add(1_i64)) as u64);
            l.v245 = (_mm_cvtsi32_si128(&[((l.v244 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v246 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v245 as i64), (l.v245 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(557);
        }
        557 => {
            return Some(if true { 558 } else { 567 });
        }
        558 => {
            l.v247 = ((l.v1260.wrapping_add(1_i64)) & (l.v244 as i64));
            l.v248 = (_mm_loadu_si128(&[((l.v1260.wrapping_add(0_i64)).wrapping_add(l.v247))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v248 as i64), (l.v246 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 560 } else { 562 });
        }
        559 => {
            let _ = (0_i64, 16_i64);
            return Some(557);
        }
        _ => None,
    }
}

// split-helper 15/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part14(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(567);
        }
        561 => {
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v248 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(583);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v244 = ((0_i64.wrapping_add((l.v247.wrapping_add(16_i64)))) as u64);
            return Some(557);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(if true { 569 } else { 576 });
        }
        569 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul(((l.v1260.wrapping_add(1_i64)) & (l.v247.wrapping_add(0_i64))))));
            l.j = (((l.v1260.wrapping_add(0_i64)).wrapping_sub(0_i64)) as u64);
            return Some(if (l.v241 == ((l.v1260.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 570 } else { 572 });
        }
        570 => {
            return Some(576);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.j = ((0_i64.wrapping_sub(1_i64)) as u64);
            l.j = ((((((l.j as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u64);
            let _ = (0_i64, (l.j as i64));
            return Some(if ((l.j as i64) == 0_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(563);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(568);
        }
        576 => {
            l.v97 = l.v241;
            l.v249 = (((l.j as i64).wrapping_sub(8_i64)) as i32);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v6 as i64).wrapping_add(392_i64)) == -1_i64) { 577 } else { 581 });
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v1179 = (((((l.v1179 as i64) >> 8) << 8) | (((l.v249 as i64) as u8) as i64)));
            return Some(579);
        }
        579 => {
            l.v100 = 0_i64;
            return Some(597);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(587);
        }
        582 => {
            return Some(583);
        }
        583 => {
            l.v97 = l.v241;
            l.v249 = (0_i64 as i32);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v6 as i64).wrapping_add(392_i64)) == -1_i64) { 584 } else { 586 });
        }
        584 => {
            return Some(578);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            l.v100 = ((l.v6 as i64).wrapping_add(408_i64));
            return Some(if (l.v100 < 0_i64) { 588 } else { 590 });
        }
        588 => {
            return Some(3188);
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v1179 = (((((l.v1179 as i64) >> 32) << 32) | (((l.v249 as i64) as u32) as i64)));
            return Some(if (l.v100 == 0_i64) { 591 } else { 593 });
        }
        591 => {
            return Some(579);
        }
        592 => {
            return Some(593);
        }
        593 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), l.v240);
            l.v250 = l.v242;
            l.v98 = (((l.v6 as i64).wrapping_add(400_i64)) as u64);
            l.v251 = sub_308640(&[l.v100, 1_i64]);
            return Some(if (l.v251 == 0_i64) { 594 } else { 596 });
        }
        594 => {
            return Some(1870);
        }
        595 => {
            return Some(596);
        }
        596 => {
            let _ = (0_i64, l.v251);
            let _ = memcpy(&[l.v251, (l.v98 as i64), l.v100]);
            l.v242 = l.v250;
            l.v240 = (l.v1206.wrapping_add(0_i64));
            return Some(597);
        }
        597 => {
            l.v252 = (((l.v6 as i64).wrapping_add(424_i64)) as i32);
            return Some(if ((l.v252 as i64) == 2_i64) { 598 } else { 601 });
        }
        598 => {
            l.v253 = ((l.v6 as i64).wrapping_add(224_i64));
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v254 = (((l.v6 as i64).wrapping_add(256_i64)) as i128);
            l.v255 = (((l.v6 as i64).wrapping_add(588_i64)) as i8);
            l.v256 = (((l.v6 as i64).wrapping_add(576_i64)) as u64);
            l.v257 = (2_i64 as i8);
            return Some(599);
        }
        599 => {
            l.v258 = (1065353216_i64 as i32);
            return Some(605);
        }
        _ => None,
    }
}

// split-helper 16/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part15(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v257 = ((((l.v6 as i64).wrapping_add(456_i64)) | 2_i64) as i8);
            l.v253 = ((l.v6 as i64).wrapping_add(224_i64));
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v254 = (((l.v6 as i64).wrapping_add(256_i64)) as i128);
            l.v255 = (((l.v6 as i64).wrapping_add(588_i64)) as i8);
            l.v256 = (((l.v6 as i64).wrapping_add(576_i64)) as u64);
            return Some(if (((l.v252 as i64) & 1_i64) == 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(599);
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v258 = (((l.v6 as i64).wrapping_add(428_i64)) as i32);
            return Some(605);
        }
        605 => {
            let _ = (l.v1235, l.v100);
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v100);
            l.v1252 = ((l.v257 as i64) as i8);
            l.v259 = (l.v253 as i128);
            let _ = ((l.v1235.wrapping_add(32_i64)), l.v253);
            l.v260 = l.v1242;
            let _ = ((l.v1242.wrapping_add(2_i64)), ((l.v256 as i64).wrapping_add(8_i64)));
            let _ = (l.v1242, (l.v256 as i64));
            l.v1243 = ((l.v258 as i64) as i32);
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), ((2.866728105550484e-12_f64).to_bits() as i64));
            l.v1244 = (0_i64 as i128);
            let _ = _mm_storel_ps(&[l.v1245, (l.v254 as i64)]);
            l.v1249 = (0_i64 as i8);
            let _ = ((l.v1235.wrapping_add(24_i64)), 0_i64);
            l.v1250 = ((l.v255 as i64) as i8);
            let _ = ((0_i64.wrapping_add(10_i64)), 2_i64);
            l.v1238 = (2_i64 as i8);
            let _ = ((l.v1239.wrapping_add(34_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v242);
            let _ = ((l.v1239.wrapping_add(70_i64)), 2_i64);
            let _ = ((l.v1239.wrapping_add(106_i64)), 2_i64);
            let _ = ((l.v1239.wrapping_add(142_i64)), 2_i64);
            let _ = ((l.v1240.wrapping_add(34_i64)), 2_i64);
            let _ = ((l.v1241.wrapping_add(34_i64)), 2_i64);
            let _ = ((l.v1241.wrapping_add(70_i64)), 2_i64);
            let _ = ((l.v1241.wrapping_add(106_i64)), 2_i64);
            l.v1247 = (0_i64 as i128);
            l.v1251 = (0_i64 as i32);
            l.v1248 = (0_i64 as i32);
            l.v262 = (_mm_cvtsi32_si128(&[(l.v1235.wrapping_add(44_i64))]) as i128);
            l.v1246 = (_mm_cvtsi128_si32(&[(l.v262 as i64)]) as i32);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v263 = (((l.v6 as i64).wrapping_add(32_i64)) as i32);
            return Some(if ((l.v263 as i64) != -2_i64) { 606 } else { 615 });
        }
        606 => {
            l.v264 = (((l.v6 as i64).wrapping_add(120_i64)) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v264 as i64)) { 607 } else { 609 });
        }
        607 => {
            return Some(608);
        }
        608 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(609);
        }
        609 => {
            return Some(if ((l.v263 as i64) == -1_i64) { 610 } else { 611 });
        }
        610 => {
            l.v265 = (0_i64 as u64);
            return Some(614);
        }
        611 => {
            l.v265 = (0_i64 as u64);
            return Some(if ((l.v263 as i64) != 2_i64) { 612 } else { 613 });
        }
        612 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v265 = (((l.v6 as i64).wrapping_add(32_i64)) as u64);
            return Some(613);
        }
        613 => {
            return Some(614);
        }
        614 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = sub_97f080(&[(0_i64.wrapping_add(1_i64)), 0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v264 as i64))))), ((l.v6 as i64).wrapping_add(124_i64)), (l.v265 as i64), 1_i64]);
            return Some(615);
        }
        615 => {
            l.v266 = (((l.v6 as i64).wrapping_add(128_i64)) as i32);
            return Some(if ((l.v266 as i64) != -2_i64) { 616 } else { 624 });
        }
        616 => {
            l.v267 = (((l.v6 as i64).wrapping_add(216_i64)) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v267 as i64)) { 617 } else { 618 });
        }
        617 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(618);
        }
        618 => {
            return Some(if ((l.v266 as i64) == -1_i64) { 619 } else { 620 });
        }
        619 => {
            l.v268 = (0_i64 as u64);
            return Some(623);
        }
        620 => {
            l.v268 = (0_i64 as u64);
            return Some(if ((l.v266 as i64) != 2_i64) { 621 } else { 622 });
        }
        621 => {
            l.v268 = (((l.v6 as i64).wrapping_add(128_i64)) as u64);
            return Some(622);
        }
        622 => {
            return Some(623);
        }
        623 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = sub_97f080(&[l.v1241, 0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v267 as i64))))), ((l.v6 as i64).wrapping_add(220_i64)), (l.v268 as i64), 0_i64]);
            return Some(624);
        }
        624 => {
            return Some(if (((l.v6 as i64).wrapping_add(264_i64)) != 2_i64) { 625 } else { 630 });
        }
        625 => {
            l.v269 = (((l.v6 as i64).wrapping_add(312_i64)) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v269 as i64)) { 626 } else { 627 });
        }
        626 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(627);
        }
        627 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = sub_97f080(&[l.v1239, 0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v269 as i64))))), ((l.v6 as i64).wrapping_add(320_i64)), 0_i64, 0_i64]);
            l.v262 = (_mm_cvtsi32_si128(&[((l.v6 as i64).wrapping_add(316_i64))]) as i128);
            l.v261 = ((l.v262 as i64) as i128);
            return Some(if (l.v1179 == 0_i64) { 628 } else { 629 });
        }
        628 => {
            l.v261 = (_mm_xor_si128(&[(l.v262 as i64), 0_i64]) as i128);
            return Some(629);
        }
        629 => {
            let _ = ((0_i64.wrapping_add(0_i64)), __PAIR64__(&[_mm_cvtsi128_si32(&[(l.v261 as i64)]), _mm_cvtsi128_si32(&[(l.v262 as i64)])]));
            return Some(630);
        }
        630 => {
            return Some(if (((l.v6 as i64).wrapping_add(328_i64)) != 2_i64) { 631 } else { 634 });
        }
        631 => {
            l.v270 = (((l.v6 as i64).wrapping_add(376_i64)) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v270 as i64)) { 632 } else { 633 });
        }
        632 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(633);
        }
        633 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = sub_97f080(&[l.v1240, 0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v270 as i64))))), ((l.v6 as i64).wrapping_add(384_i64)), 0_i64, 0_i64]);
            l.v262 = (_mm_cvtsi32_si128(&[((l.v6 as i64).wrapping_add(380_i64))]) as i128);
            let _ = (DWORD1(&[(l.v1247 as i64)]), _mm_cvtsi128_si32(&[(l.v262 as i64)]));
            return Some(634);
        }
        634 => {
            l.v271 = ((l.v6 as i64).wrapping_add(464_i64));
            return Some(if (l.v271 == -2_i64) { 635 } else { 646 });
        }
        635 => {
            return Some(match ((l.v6 as i64).wrapping_add(589_i64)) {
                0_i64 => 637, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 639, /* serde enum PrefabGen::Geo */
                2_i64 => 641, /* serde enum PrefabGen::LoadObj */
                3_i64 => 643, /* serde enum PrefabGen::Sprite */
                _ => 645, /* unrecovered default arm at 0x91d800 */
            });
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(3125);
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(667);
        }
        _ => None,
    }
}

// split-helper 17/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part16(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8eb910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(661);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(666);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v272 = (((l.v6 as i64).wrapping_add(552_i64)) as u64);
            return Some(if ((l.v1321 as i64) <= (l.v272 as i64)) { 647 } else { 649 });
        }
        647 => {
            return Some(648);
        }
        648 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(649);
        }
        649 => {
            return Some(if (l.v271 == -1_i64) { 650 } else { 651 });
        }
        650 => {
            l.v273 = (0_i64 as u64);
            return Some(654);
        }
        651 => {
            l.v273 = (0_i64 as u64);
            return Some(if (l.v271 != 2_i64) { 652 } else { 653 });
        }
        652 => {
            l.v273 = (((l.v6 as i64).wrapping_add(464_i64)) as u64);
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = sub_97f080(&[((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64, (l.v1320.wrapping_add((88_i64.wrapping_mul((l.v272 as i64))))), ((l.v6 as i64).wrapping_add(556_i64)), (l.v273 as i64), 1_i64]);
            return Some(match ((l.v6 as i64).wrapping_add(589_i64)) {
                0_i64 => 656, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 658, /* serde enum PrefabGen::Geo */
                2_i64 => 660, /* serde enum PrefabGen::LoadObj */
                3_i64 => 665, /* serde enum PrefabGen::Sprite */
                _ => 738, /* unrecovered default arm at 0x91d800 */
            });
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(3125);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(667);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(661);
        }
        661 => {
            l.v262 = (_mm_cvtsi32_si128(&[1056964608_i64]) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(416_i64)) != 0_i64) { 662 } else { 663 });
        }
        662 => {
            l.v262 = (_mm_cvtsi32_si128(&[((l.v6 as i64).wrapping_add(420_i64))]) as i128);
            return Some(663);
        }
        663 => {
            let _ = ((l.v1235.wrapping_add(24_i64)), 1_i64);
            let _ = ((l.v1235.wrapping_add(28_i64)), _mm_cvtsi128_si32(&[(l.v262 as i64)]));
            return Some(667);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            let _ = ((l.v1235.wrapping_add(24_i64)), 2_i64);
            l.v1249 = (1_i64 as i8);
            let _ = ((((((l.v1251 as i64) as u64) >> 16) as u8) as i64), 0_i64);
            return Some(667);
        }
        667 => {
            l.v274 = ((l.v6 as i64).wrapping_add(560_i64));
            return Some(if (l.v274 == 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(731);
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v275 = ((l.v6 as i64).wrapping_add(568_i64));
            let _ = (l.v1255, ((l.v6 as i64).wrapping_add(560_i64)));
            let _ = ((l.v1255.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v1255.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(32_i64)), l.v274);
            let _ = ((l.v1255.wrapping_add(40_i64)), l.v275);
            let _ = sub_8eb910(&[0_i64, l.v1255, (l.v1255.wrapping_add(16_i64))]);
            l.v276 = ((0_i64.wrapping_add(0_i64)) as u32);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 255_i64) { 671 } else { 673 });
        }
        671 => {
            let _ = sub_975ea0(&[0_i64]);
            return Some(731);
        }
        672 => {
            return Some(673);
        }
        673 => {
            let _ = (0_i64, 0_i64);
            l.v277 = sub_177ccd0(&[0_i64, 5_i64]);
            return Some(if (l.v277 != 0_i64) { 674 } else { 687 });
        }
        674 => {
            l.v278 = (l.v277 as i32);
            return Some(if ((l.v278 as i64) == 2_i64) { 675 } else { 682 });
        }
        675 => {
            l.v280 = (l.v277.wrapping_add(1_i64));
            return Some(if (l.v280 != 0_i64) { 676 } else { 680 });
        }
        676 => {
            return Some(if (l.v280 == 1_i64) { 677 } else { 678 });
        }
        677 => {
            l.v281 = (0_i64 as i128);
            let _ = (((l.v281 as i64).wrapping_add(0_i64)), (l.v277.wrapping_add(2_i64)));
            return Some(679);
        }
        678 => {
            l.v281 = ((l.v277.wrapping_add(2_i64)) as i128);
            return Some(679);
        }
        679 => {
            return Some(681);
        }
        _ => None,
    }
}

// split-helper 18/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part17(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v282 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v277.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v281 = (_mm_unpackhi_pd(&[(l.v282 as i64), (l.v282 as i64)]) as i128);
            let _ = (((l.v281 as i64).wrapping_add(0_i64)), (((l.v281 as i64).wrapping_add(0_i64)).wrapping_add(((l.v282 as i64).wrapping_add(0_i64)))));
            return Some(681);
        }
        681 => {
            l.v279 = (((((_mm_cmpneq_sd(&[(l.v281 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as u8);
            return Some(686);
        }
        682 => {
            return Some(if ((l.v278 as i64) == 1_i64) { 683 } else { 684 });
        }
        683 => {
            l.v279 = ((l.v277.wrapping_add(1_i64)) as u8);
            return Some(685);
        }
        684 => {
            l.v279 = ((if (l.v277 != 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(688);
        }
        687 => {
            l.v279 = (0_i64 as u8);
            return Some(688);
        }
        688 => {
            let _ = ((((((l.v1251 as i64) as u64) >> 8) as u8) as i64), (l.v279 as i64));
            l.v283 = sub_177ccd0(&[0_i64, 3_i64]);
            let _ = (((l.v262 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v283 == 0_i64) { 689 } else { 691 });
        }
        689 => {
            return Some(706);
        }
        690 => {
            return Some(691);
        }
        691 => {
            l.v271 = l.v283;
            return Some(if (l.v271 == 2_i64) { 692 } else { 700 });
        }
        692 => {
            l.v271 = (l.v283.wrapping_add(1_i64));
            return Some(if (l.v271 == 2_i64) { 693 } else { 694 });
        }
        693 => {
            let _ = (((l.v262 as i64).wrapping_add(0_i64)), (l.v283.wrapping_add(2_i64)));
            return Some(698);
        }
        694 => {
            return Some(if (l.v271 == 1_i64) { 695 } else { 696 });
        }
        695 => {
            let _ = ((l.v262 as i64), (l.v283.wrapping_add(2_i64)));
            return Some(697);
        }
        696 => {
            l.v261 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v283.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            let _ = ((l.v262 as i64), ((_mm_unpackhi_pd(&[(l.v261 as i64), (l.v261 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v261 as i64).wrapping_add(0_i64)))));
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(703);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(if (l.v271 == 3_i64) { 701 } else { 705 });
        }
        701 => {
            l.v284 = sub_a05910(&[(l.v283.wrapping_add(2_i64)), (l.v283.wrapping_add(3_i64))]);
            let _ = sub_35b2c0(&[l.v1255, l.v284, l.v285]);
            let _ = (((l.v262 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v1255.wrapping_add(0_i64)) == 0_i64) { 702 } else { 704 });
        }
        702 => {
            let _ = (((l.v262 as i64).wrapping_add(0_i64)), (l.v1255.wrapping_add(8_i64)));
            return Some(703);
        }
        703 => {
            let _ = ((l.v262 as i64), (l.v262 as i64));
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(706);
        }
        706 => {
            l.v1248 = (((l.v262 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.v276 as i64) < 3_i64) { 707 } else { 709 });
        }
        707 => {
            return Some(731);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(if ((l.v276 as i64) == 3_i64) { 710 } else { 714 });
        }
        710 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 711 } else { 713 });
        }
        711 => {
            l.v287 = (0_i64.wrapping_add(2_i64));
            return Some(728);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(730);
        }
        714 => {
            return Some(if ((l.v276 as i64) != 4_i64) { 715 } else { 726 });
        }
        715 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 716 } else { 717 });
        }
        716 => {
            l.v289 = ((0_i64.wrapping_add(3_i64)) as u64);
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1255.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(48_i64)), (0_i64.wrapping_add(1_i64)));
            l.v290 = 1_i64;
            return Some(718);
        }
        717 => {
            l.v290 = 0_i64;
            l.v289 = (0_i64 as u64);
            return Some(718);
        }
        718 => {
            let _ = (l.v1255, l.v290);
            let _ = ((l.v1255.wrapping_add(32_i64)), l.v290);
            let _ = (l.v1255, (l.v289 as i64));
            return Some(719);
        }
        719 => {
            return Some(if true { 720 } else { 724 });
        }
        _ => None,
    }
}

// split-helper 19/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part18(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e67a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_976a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            let _ = sub_17772f0(&[0_i64, l.v1255]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 721 } else { 723 });
        }
        721 => {
            return Some(724);
        }
        722 => {
            return Some(723);
        }
        723 => {
            let _ = sub_8e67a0(&[0_i64]);
            return Some(719);
        }
        724 => {
            return Some(731);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v286 = (0_i64.wrapping_add(2_i64));
            let _ = sub_8e6910(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 727 } else { 729 });
        }
        727 => {
            l.v287 = l.v286;
            return Some(728);
        }
        728 => {
            let _ = free(&[l.v287]);
            return Some(729);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            l.v288 = ((l.v1274 as i64) as u64);
            return Some(if ((l.v1274 as i64) == ((l.v1272 as i64).wrapping_add(1_i64))) { 732 } else { 733 });
        }
        732 => {
            let _ = sub_193b70(&[((l.v1272 as i64).wrapping_add(8_i64)), l.v260, (l.v256 as i64), l.v271, (l.j as i64), 0_i64, (l.v262 as i64), ((l.v261 as i64).wrapping_add(0_i64)), (l.v259 as i64), (l.v153 as i64)]);
            return Some(733);
        }
        733 => {
            l.v6 = ((l.v6 as i64).wrapping_add(592_i64) as u64);
            l.v241 = (l.v97.wrapping_add(1_i64));
            let _ = memcpy(&[(l.v1273.wrapping_add((488_i64.wrapping_mul((l.v288 as i64))))), l.v1235, 488_i64]);
            l.v1274 = (((l.v288 as i64).wrapping_add(1_i64)) as u64);
            l.v243 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v6 as i64) == l.v240) { 734 } else { 736 });
        }
        734 => {
            return Some(741);
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(738);
        }
        737 => {
            return Some(738);
        }
        738 => {
            return Some(554);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.v291 = ((l.v1274 as i64) as u64);
            return Some(if ((l.v1274 as i64) == ((l.v1272 as i64).wrapping_add(1_i64))) { 742 } else { 743 });
        }
        742 => {
            let _ = sub_193b70(&[((l.v1272 as i64).wrapping_add(8_i64)), 0_i64, (l.v157 as i64), (l.v189 as i64), (l.j as i64), 0_i64, (l.v243 as i64), (l.v151 as i64), (l.v152 as i64), (l.v153 as i64)]);
            l.v243 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(743);
        }
        743 => {
            l.v292 = l.v1273;
            l.v293 = (488_i64.wrapping_mul((l.v291 as i64)));
            let _ = ((l.v1273.wrapping_add(l.v293)), 0_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(16_i64)))), 0_i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(24_i64)))), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(32_i64)))), (l.v243 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(48_i64)))), l.v242);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(90_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(126_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(162_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(198_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(234_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(270_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(306_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(342_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(378_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(414_i64)))), 2_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(464_i64)))), 4575657222473777152_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(472_i64)))), 1065353216_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(476_i64)))), 0_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(484_i64)))), 1_i64);
            let _ = ((l.v292.wrapping_add((l.v293.wrapping_add(486_i64)))), 2_i64);
            l.v1212 = (l.v291 as i64);
            l.v1274 = (((l.v291 as i64).wrapping_add(1_i64)) as u64);
            l.v1264 = 0_i64;
            l.v1265 = 0_i64;
            l.v1266 = 0_i64;
            l.v294 = l.v1312;
            l.v1286 = (l.v1312.wrapping_add((15_i64.wrapping_mul((l.v1313 as i64)))));
            l.v295 = 0_i64;
            l.v1253 = (128102389400760775_i64 as u64);
            l.v1285 = 2305843009213693948_i64;
            l.v1211 = 144115188075855870_i64;
            l.v296 = 0_i64;
            return Some(if (l.v1312 == l.v1286) { 744 } else { 746 });
        }
        744 => {
            return Some(1234);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(747);
        }
        747 => {
            l.v1180 = l.v296;
            l.v1199 = (l.v294.wrapping_add(15_i64));
            l.v1205 = (l.v295.wrapping_add(1_i64));
            l.v98 = ((l.v294.wrapping_add(5_i64)) as u64);
            let _ = ((l.v1206.wrapping_add(0_i64)), l.v294);
            l.v297 = (120_i64.wrapping_mul((l.v294.wrapping_add(6_i64))));
            l.v298 = (((l.v98 as i64).wrapping_add(l.v297)) as u64);
            l.v299 = 0_i64;
            return Some(if (l.v297 == 0_i64) { 748 } else { 754 });
        }
        748 => {
            return Some(749);
        }
        749 => {
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v1297 as i64).wrapping_add(1_i64)), 8_i64);
            l.v1298 = 0_i64;
            l.v301 = (0_i64 as i128);
            l.v302 = l.v1180;
            return Some(750);
        }
        750 => {
            return Some(if (l.v302 == l.v1264) { 751 } else { 752 });
        }
        751 => {
            let _ = sub_193fd0(&[l.v1264]);
            l.v301 = (0_i64 as i128);
            return Some(752);
        }
        752 => {
            l.v312 = l.v1265;
            l.v313 = (80_i64.wrapping_mul(l.v302));
            let _ = ((l.v1265.wrapping_add(l.v313)), 0_i64);
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(8_i64)))), 4_i64);
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(16_i64)))), (l.v301 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(32_i64)))), 8_i64);
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(40_i64)))), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(56_i64)))), 0_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(64_i64)))), 4_i64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v312.wrapping_add((l.v313.wrapping_add(72_i64)))), 0_i64);
            l.v296 = (l.v302.wrapping_add(1_i64));
            l.v1266 = l.v296;
            return Some(1232);
        }
        753 => {
            return Some(754);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(if true { 756 } else { 763 });
        }
        756 => {
            let _ = (l.v1255, 0_i64);
            let _ = ((l.v1255.wrapping_add(8_i64)), (l.v1206.wrapping_add(0_i64)));
            let _ = ((l.v1255.wrapping_add(16_i64)), l.v295);
            let _ = ((l.v1255.wrapping_add(24_i64)), (l.v98 as i64));
            l.v98 = ((l.v98 as i64).wrapping_add(120_i64) as u64);
            let _ = ((l.v1255.wrapping_add(32_i64)), l.v299);
            let _ = sub_976a30(&[l.v1235, l.v1255, l.v1201, (l.v1202 as i64)]);
            l.v300 = l.v1235;
            return Some(if (l.v1235 != 2_i64) { 757 } else { 759 });
        }
        757 => {
            return Some(763);
        }
        758 => {
            return Some(759);
        }
        759 => {
            l.v297 = (l.v297 as i64).wrapping_sub(120_i64);
            l.v299 = (l.v299 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v297 == 0_i64) { 760 } else { 762 });
        }
        _ => None,
    }
}

// split-helper 20/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part19(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_976a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(749);
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(755);
        }
        763 => {
            let _ = memcpy(&[l.v1255, (l.v1235.wrapping_add(8_i64)), 160_i64]);
            l.v303 = malloc(&[672_i64]);
            return Some(if (l.v303 == 0_i64) { 764 } else { 766 });
        }
        764 => {
            let _ = sub_16c973(&[8_i64, 672_i64]);
            return Some(765);
        }
        765 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(766);
        }
        766 => {
            l.v304 = l.v303;
            l.v97 = (l.v299.wrapping_add(1_i64));
            let _ = memcpy(&[(l.v303.wrapping_add(1_i64)), l.v1255, 160_i64]);
            let _ = (l.v304, l.v300);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            l.v1179 = l.v304;
            let _ = ((0_i64.wrapping_add(1_i64)), l.v304);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            l.v305 = 1_i64;
            return Some(767);
        }
        767 => {
            return Some(if ((l.v98 as i64) != (l.v298 as i64)) { 768 } else { 773 });
        }
        768 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v1206.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v295);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v98 as i64));
            l.v98 = ((l.v98 as i64).wrapping_add(120_i64) as u64);
            let _ = (((l.v1231 as i64).wrapping_add(0_i64)), l.v97);
            l.v97 = (l.v97.wrapping_add(1_i64));
            let _ = sub_976a30(&[l.v1235, 0_i64, l.v1201, (l.v1202 as i64)]);
            l.v306 = l.v1235;
            return Some(if (l.v1235 != 2_i64) { 769 } else { 772 });
        }
        769 => {
            let _ = memcpy(&[l.v1255, (l.v1235.wrapping_add(8_i64)), 160_i64]);
            l.v307 = l.v305;
            return Some(if (l.v305 == (0_i64.wrapping_add(0_i64))) { 770 } else { 771 });
        }
        770 => {
            let _ = sub_1925a0(&[0_i64, l.v305, 1_i64, 8_i64, 168_i64]);
            l.v307 = l.v305;
            l.v1179 = (0_i64.wrapping_add(1_i64));
            return Some(771);
        }
        771 => {
            l.v308 = (168_i64.wrapping_mul(l.v307));
            let _ = ((l.v1179.wrapping_add(l.v308)), l.v306);
            let _ = memcpy(&[(l.v1179.wrapping_add((l.v308.wrapping_add(8_i64)))), l.v1255, 160_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(772);
        }
        772 => {
            return Some(767);
        }
        773 => {
            l.v1297 = (_mm_loadu_si128(&[0_i64]) as i128);
            l.v1298 = (0_i64.wrapping_add(2_i64));
            l.v1189 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 774 } else { 776 });
        }
        774 => {
            l.v302 = l.v1266;
            l.v301 = (0_i64 as i128);
            return Some(750);
        }
        775 => {
            return Some(776);
        }
        776 => {
            let _ = (0_i64, 1_i64);
            l.v309 = (0_i64 as i128);
            return Some(if (((l.v1206.wrapping_add(0_i64)).wrapping_add(7_i64)) == -1_i64) { 777 } else { 778 });
        }
        777 => {
            l.v100 = 0_i64;
            return Some(788);
        }
        778 => {
            l.v100 = ((l.v1206.wrapping_add(0_i64)).wrapping_add(9_i64));
            l.v6 = (0_i64 as u64);
            return Some(if (l.v100 < 0_i64) { 779 } else { 781 });
        }
        779 => {
            return Some(3188);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(if (l.v100 != 0_i64) { 782 } else { 786 });
        }
        782 => {
            l.v310 = ((l.v1206.wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v311 = sub_308640(&[l.v100, 1_i64]);
            return Some(if (l.v311 == 0_i64) { 783 } else { 785 });
        }
        783 => {
            return Some(1870);
        }
        784 => {
            return Some(785);
        }
        785 => {
            let _ = (0_i64, l.v311);
            let _ = memcpy(&[l.v311, l.v310, l.v100]);
            l.v309 = (0_i64 as i128);
            return Some(787);
        }
        786 => {
            l.v100 = 0_i64;
            return Some(787);
        }
        787 => {
            return Some(788);
        }
        788 => {
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, (l.v309 as i64));
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, (l.v309 as i64));
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, -1_i64);
            let _ = (l.v1255, l.v100);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, l.v100);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, -1_i64);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, 1_i64);
            l.v314 = ((l.v1297 as i64).wrapping_add(1_i64));
            l.n = ((168_i64.wrapping_mul(l.v1189)) as u64);
            l.v1187 = (((l.v1297 as i64).wrapping_add(1_i64)).wrapping_add((168_i64.wrapping_mul(l.v1189))));
            l.v316 = (168_i64.wrapping_mul(l.v1189));
            l.v317 = ((l.v1297 as i64).wrapping_add(1_i64));
            return Some(789);
        }
        789 => {
            l.v318 = (l.v316 as u64);
            return Some(if (l.v316 == 0_i64) { 790 } else { 792 });
        }
        790 => {
            return Some(793);
        }
        791 => {
            return Some(792);
        }
        792 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v42 = ((if ((l.v317.wrapping_add(88_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v317 = (l.v317 as i64).wrapping_add(168_i64);
            l.v316 = (l.v316 as i64).wrapping_sub(168_i64);
            return Some(if ((l.v42 as i64) != 0_i64) { 789 } else { 793 });
        }
        793 => {
            l.v319 = (168_i64.wrapping_mul(l.v1189));
            l.v320 = ((l.v1297 as i64).wrapping_add(1_i64));
            return Some(794);
        }
        794 => {
            l.v321 = l.v319;
            return Some(if (l.v319 == 0_i64) { 795 } else { 797 });
        }
        795 => {
            return Some(798);
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v42 = ((if ((l.v320.wrapping_add(136_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v320 = (l.v320 as i64).wrapping_add(168_i64);
            l.v319 = (l.v319 as i64).wrapping_sub(168_i64);
            return Some(if ((l.v42 as i64) != 0_i64) { 794 } else { 798 });
        }
        798 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v322 = ((((l.v1297 as i64).wrapping_add(1_i64)).wrapping_add(80_i64)) as u64);
            return Some(if (l.v1189 == 1_i64) { 799 } else { 801 });
        }
        799 => {
            return Some(843);
        }
        _ => None,
    }
}

// split-helper 21/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part20(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            l.v323 = ((-3513665537849438403_i64.wrapping_mul((((l.n as i64).wrapping_sub(168_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if (((l.v323 as i64).wrapping_sub(1_i64)) >= 3_i64) { 802 } else { 837 });
        }
        802 => {
            l.v324 = ((l.v323 as i64) & 144115188075855868_i64);
            let _ = (0_i64, (((l.v1297 as i64).wrapping_add(1_i64)).wrapping_add(752_i64)));
            l.v157 = (0_i64 as u64);
            return Some(803);
        }
        803 => {
            return Some(if true { 804 } else { 836 });
        }
        804 => {
            l.v325 = ((l.v322 as i64) as u64);
            return Some(if ((l.v322 as i64) > (0_i64.wrapping_sub(504_i64))) { 805 } else { 813 });
        }
        805 => {
            l.v326 = ((0_i64.wrapping_sub(336_i64)) as u64);
            return Some(if ((l.v322 as i64) > (l.v326 as i64)) { 806 } else { 812 });
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v327 = ((0_i64.wrapping_sub(168_i64)) as u64);
            return Some(if ((l.v325 as i64) <= (l.v327 as i64)) { 808 } else { 810 });
        }
        808 => {
            return Some(819);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(825);
        }
        811 => {
            return Some(812);
        }
        812 => {
            return Some(817);
        }
        813 => {
            l.v325 = ((0_i64.wrapping_sub(504_i64)) as u64);
            l.v326 = ((0_i64.wrapping_sub(336_i64)) as u64);
            return Some(if ((l.v325 as i64) > (l.v326 as i64)) { 814 } else { 816 });
        }
        814 => {
            return Some(807);
        }
        815 => {
            return Some(816);
        }
        816 => {
            return Some(817);
        }
        817 => {
            l.v325 = ((l.v326 as i64) as u64);
            l.v327 = ((0_i64.wrapping_sub(168_i64)) as u64);
            return Some(if ((l.v325 as i64) <= (l.v327 as i64)) { 818 } else { 824 });
        }
        818 => {
            return Some(819);
        }
        819 => {
            l.v328 = ((l.v327 as i64) as u64);
            let _ = (0_i64, 0_i64);
            l.v322 = ((l.v328 as i64) as u64);
            return Some(if ((l.v328 as i64) <= 0_i64) { 820 } else { 822 });
        }
        820 => {
            return Some(827);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(829);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            let _ = (0_i64, 0_i64);
            l.v322 = ((l.v325 as i64) as u64);
            return Some(if ((l.v325 as i64) <= 0_i64) { 826 } else { 828 });
        }
        826 => {
            return Some(827);
        }
        827 => {
            l.v322 = (0_i64 as u64);
            return Some(828);
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v157 = ((l.v157 as i64).wrapping_add(4_i64) as u64);
            let _ = (0_i64, 672_i64);
            return Some(if (l.v324 == (l.v157 as i64)) { 830 } else { 835 });
        }
        830 => {
            return Some(if (((61_i64.wrapping_mul((((l.n as i64).wrapping_sub(168_i64)).wrapping_shr((3_i64 as u32))))) & 3_i64) != 0_i64) { 831 } else { 833 });
        }
        831 => {
            return Some(838);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(843);
        }
        834 => {
            return Some(835);
        }
        835 => {
            return Some(803);
        }
        836 => {
            return Some(837);
        }
        837 => {
            l.v157 = (0_i64 as u64);
            return Some(838);
        }
        838 => {
            l.v329 = (((l.v1297 as i64).wrapping_add(1_i64)).wrapping_add(((168_i64.wrapping_mul((l.v157 as i64))).wrapping_add(248_i64))));
            l.v157 = (0_i64 as u64);
            return Some(839);
        }
        839 => {
            let _ = (0_i64, (l.v322 as i64));
            l.v322 = ((l.v329.wrapping_add((l.v157 as i64))) as u64);
            return Some(if (0_i64 > (l.v322 as i64)) { 840 } else { 841 });
        }
        _ => None,
    }
}

// split-helper 22/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part21(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v322 = (0_i64 as u64);
            return Some(841);
        }
        841 => {
            l.v157 = ((l.v157 as i64).wrapping_add(168_i64) as u64);
            return Some(if ((168_i64.wrapping_mul(((61_i64.wrapping_mul((((l.n as i64).wrapping_sub(168_i64)).wrapping_shr((3_i64 as u32))))) & 3_i64))) != (l.v157 as i64)) { 839 } else { 842 });
        }
        842 => {
            return Some(843);
        }
        843 => {
            let _ = ((l.v1256.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1256.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            l.v1257 = 0_i64;
            let _ = ((l.v1254.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1254.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1254.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v1258.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1258.wrapping_add(1_i64)), 0_i64);
            l.v1259 = (0_i64 as u64);
            return Some(if ((l.v322 as i64) > (l.v1253 as i64)) { 844 } else { 846 });
        }
        844 => {
            return Some(3188);
        }
        845 => {
            return Some(846);
        }
        846 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v322 as i64));
            l.v1214 = ((72_i64.wrapping_mul((l.v322 as i64))) as u64);
            return Some(if ((l.v322 as i64) == 0_i64) { 847 } else { 849 });
        }
        847 => {
            l.v331 = 8_i64;
            l.v1287 = (0_i64 as u64);
            return Some(864);
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v330 = ((l.v1297 as i64).wrapping_add(1_i64));
            l.v331 = sub_308640(&[(72_i64.wrapping_mul((l.v322 as i64))), 8_i64]);
            return Some(if (l.v331 == 0_i64) { 850 } else { 854 });
        }
        850 => {
            let _ = sub_16c973(&[8_i64, (l.v1214 as i64)]);
            return Some(851);
        }
        851 => {
            let _ = sub_16c973(&[4_i64, l.v330]);
            return Some(852);
        }
        852 => {
            let _ = sub_16c973(&[8_i64, (l.n as i64)]);
            return Some(853);
        }
        853 => {
            let _ = sub_172658(&[(l.n as i64), 0_i64, 0_i64]);
            return Some(854);
        }
        854 => {
            l.v332 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v314 = l.v330;
            return Some(if (((l.v1198 as i64).wrapping_add(0_i64)) == 1_i64) { 855 } else { 856 });
        }
        855 => {
            l.v333 = 0_i64;
            return Some(862);
        }
        856 => {
            l.v334 = (l.v1211 & ((l.v1198 as i64).wrapping_add(0_i64)));
            l.v335 = (l.v331.wrapping_add(120_i64));
            l.v333 = 0_i64;
            return Some(857);
        }
        857 => {
            let _ = ((l.v335.wrapping_sub(15_i64)), 0_i64);
            let _ = ((l.v335.wrapping_sub(14_i64)), 1_i64);
            let _ = ((l.v335.wrapping_sub(13_i64)), 0_i64);
            let _ = ((l.v335.wrapping_sub(11_i64)), 4_i64);
            let _ = ((l.v335.wrapping_sub(10_i64)), 0_i64);
            let _ = ((l.v335.wrapping_sub(9_i64)), -1_i64);
            l.v333 = (l.v333 as i64).wrapping_add(2_i64);
            let _ = ((l.v335.wrapping_sub(6_i64)), 0_i64);
            let _ = ((l.v335.wrapping_sub(5_i64)), 1_i64);
            let _ = ((l.v335.wrapping_sub(2_i64)), 0_i64);
            let _ = ((l.v335.wrapping_sub(2_i64)), 4_i64);
            let _ = ((l.v335.wrapping_sub(1_i64)), 0_i64);
            let _ = (l.v335, -1_i64);
            l.v335 = (l.v335 as i64).wrapping_add(18_i64);
            return Some(if (l.v334 != l.v333) { 857 } else { 858 });
        }
        858 => {
            l.v332 = ((l.v1198 as i64).wrapping_add(0_i64));
            return Some(if ((((l.v1198 as i64).wrapping_add(0_i64)) & 1_i64) == 0_i64) { 859 } else { 861 });
        }
        859 => {
            return Some(863);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(862);
        }
        862 => {
            l.v336 = (9_i64.wrapping_mul(l.v333));
            let _ = ((l.v331.wrapping_add((8_i64.wrapping_mul(l.v336)))), 0_i64);
            let _ = ((l.v331.wrapping_add(((8_i64.wrapping_mul(l.v336)).wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v331.wrapping_add(((8_i64.wrapping_mul(l.v336)).wrapping_add(16_i64)))), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v331.wrapping_add(((8_i64.wrapping_mul(l.v336)).wrapping_add(32_i64)))), 4_i64);
            let _ = ((l.v331.wrapping_add(((8_i64.wrapping_mul(l.v336)).wrapping_add(40_i64)))), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v331.wrapping_add(((8_i64.wrapping_mul(l.v336)).wrapping_add(48_i64)))), -1_i64);
            return Some(863);
        }
        863 => {
            l.v1287 = (l.v332 as u64);
            return Some(864);
        }
        864 => {
            let _ = (((l.v1292 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v1292 as i64).wrapping_add(1_i64)), 4_i64);
            l.v1293 = 0_i64;
            l.v337 = (168_i64.wrapping_mul(l.v1189));
            l.v338 = l.v314;
            return Some(865);
        }
        865 => {
            l.v339 = l.v337;
            return Some(if (l.v337 == 0_i64) { 866 } else { 868 });
        }
        866 => {
            return Some(869);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v42 = ((if ((l.v338.wrapping_add(160_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v338 = (l.v338 as i64).wrapping_add(42_i64);
            l.v337 = (l.v337 as i64).wrapping_sub(168_i64);
            return Some(if (!((l.v42 as i64) != 0_i64)) { 865 } else { 869 });
        }
        869 => {
            let _ = (((((l.v1255 as u64) >> 8) as u8) as i64), (if (l.v339 == 0_i64) { 1_i64 } else { 0_i64 }));
            l.v340 = (168_i64.wrapping_mul(l.v1189));
            l.v341 = l.v314;
            return Some(870);
        }
        870 => {
            l.v342 = l.v340;
            return Some(if (l.v340 == 0_i64) { 871 } else { 873 });
        }
        871 => {
            return Some(874);
        }
        872 => {
            return Some(873);
        }
        873 => {
            l.v42 = ((if ((l.v341.wrapping_add(161_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v341 = (l.v341 as i64).wrapping_add(42_i64);
            l.v340 = (l.v340 as i64).wrapping_sub(168_i64);
            return Some(if (!((l.v42 as i64) != 0_i64)) { 870 } else { 874 });
        }
        874 => {
            let _ = (((((l.v1255 as u64) >> 16) as u8) as i64), (if (l.v342 != 0_i64) { 1_i64 } else { 0_i64 }));
            l.v343 = l.v314;
            return Some(875);
        }
        875 => {
            l.v344 = ((l.n as i64) as u64);
            return Some(if ((l.n as i64) == 0_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(879);
        }
        877 => {
            return Some(878);
        }
        878 => {
            l.v42 = ((if ((l.v343.wrapping_add(162_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v343 = (l.v343 as i64).wrapping_add(42_i64);
            l.n = ((l.n as i64).wrapping_sub(168_i64) as u64);
            return Some(if ((l.v42 as i64) != 0_i64) { 875 } else { 879 });
        }
        879 => {
            let _ = (((((l.v1255 as u64) >> 8) as u8) as i64), (if ((l.v344 as i64) != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = (((l.v1255 as u8) as i64), (l.v314.wrapping_add(163_i64)));
            l.v1210 = l.v331;
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), (l.v331.wrapping_add(48_i64)));
            l.v1213 = 0_i64;
            l.v1203 = (4_i64 as u64);
            l.v1195 = 0_i64;
            l.v1208 = 0_i64;
            let _ = ((((l.v1216.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            l.v1197 = ((l.v318 as i64) as u64);
            let _ = ((l.v1209.wrapping_add(0_i64)), l.v321);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part22(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.len = (l.v1255 as u32);
            l.v347 = (l.v1255 as u64);
            l.v348 = (l.v314.wrapping_add(3_i64));
            l.v349 = ((l.v314.wrapping_add(4_i64)) as u64);
            l.v1181 = l.v314;
            l.v1215 = l.v1255;
            return Some(if ((l.v349 as i64) > (l.v1255.wrapping_sub(l.v1255))) { 881 } else { 882 });
        }
        881 => {
            let _ = sub_1925a0(&[l.v1255, l.v1255, (l.v349 as i64), 4_i64, 48_i64]);
            l.v350 = (l.v1255 as u64);
            return Some(886);
        }
        882 => {
            l.v350 = (l.v1255 as u64);
            return Some(if ((l.v349 as i64) == 0_i64) { 883 } else { 885 });
        }
        883 => {
            return Some(887);
        }
        884 => {
            return Some(885);
        }
        885 => {
            return Some(886);
        }
        886 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = memcpy(&[(l.v1255.wrapping_add((48_i64.wrapping_mul((l.v350 as i64))))), l.v348, (48_i64.wrapping_mul((l.v349 as i64)))]);
            l.v314 = l.v1181;
            l.v347 = (l.v1255 as u64);
            return Some(887);
        }
        887 => {
            let _ = (l.v1255, ((l.v349 as i64).wrapping_add((l.v350 as i64))));
            l.v351 = (l.v314.wrapping_add(6_i64));
            l.v352 = ((l.v314.wrapping_add(7_i64)) as u64);
            return Some(if ((l.v352 as i64) > (l.v1255.wrapping_sub((l.v347 as i64)))) { 888 } else { 892 });
        }
        888 => {
            let _ = sub_1925a0(&[l.v1255, (l.v347 as i64), (l.v314.wrapping_add(7_i64)), 4_i64, 4_i64]);
            l.v314 = l.v1181;
            l.v354 = l.v1255;
            l.v347 = (l.v1255 as u64);
            l.v353 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((l.v352 as i64) < 8_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(908);
        }
        890 => {
            return Some(891);
        }
        891 => {
            return Some(899);
        }
        892 => {
            l.v353 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((l.v352 as i64) == 0_i64) { 893 } else { 895 });
        }
        893 => {
            return Some(918);
        }
        894 => {
            return Some(895);
        }
        895 => {
            l.v354 = l.v1255;
            return Some(if ((l.v352 as i64) < 8_i64) { 896 } else { 898 });
        }
        896 => {
            return Some(908);
        }
        897 => {
            return Some(898);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(if ((l.v351.wrapping_sub((l.v354.wrapping_add((l.v347 as i64))))) <= -32_i64) { 900 } else { 907 });
        }
        900 => {
            l.v362 = (l.v347 as i64);
            l.v355 = (((l.v352 as i64) & -8_i64) as u64);
            l.v347 = ((l.v347 as i64).wrapping_add(((l.v352 as i64) & -8_i64)) as u64);
            l.v363 = (_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[(l.len as i64)]), 0_i64]) as i128);
            l.v364 = (l.v354.wrapping_add((l.v362.wrapping_add(4_i64))));
            l.v365 = 0_i64;
            return Some(901);
        }
        901 => {
            l.v366 = (_mm_add_epi32(&[_mm_loadu_si128(&[(l.v351.wrapping_add(((4_i64.wrapping_mul(l.v365)).wrapping_add(16_i64))))]), (l.v363 as i64)]) as i128);
            let _ = ((l.v364.wrapping_add(((4_i64.wrapping_mul(l.v365)).wrapping_sub(16_i64)))), _mm_add_epi32(&[_mm_loadu_si128(&[(l.v351.wrapping_add((4_i64.wrapping_mul(l.v365))))]), (l.v363 as i64)]));
            let _ = ((l.v364.wrapping_add((4_i64.wrapping_mul(l.v365)))), (l.v366 as i64));
            l.v365 = (l.v365 as i64).wrapping_add(8_i64);
            return Some(if ((l.v355 as i64) != l.v365) { 901 } else { 902 });
        }
        902 => {
            return Some(if ((l.v352 as i64) == (l.v355 as i64)) { 903 } else { 905 });
        }
        903 => {
            return Some(918);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(909);
        }
        906 => {
            return Some(907);
        }
        907 => {
            return Some(908);
        }
        908 => {
            l.v355 = (0_i64 as u64);
            return Some(909);
        }
        909 => {
            l.v356 = ((l.v355 as i64) as u64);
            l.k = (((l.v352 as i64) & 3_i64) as u64);
            return Some(910);
        }
        910 => {
            return Some(if ((l.k as i64) != 0_i64) { 911 } else { 913 });
        }
        911 => {
            l.v322 = (((l.len as i64).wrapping_add((l.v351.wrapping_add((4_i64.wrapping_mul((l.v356 as i64))))))) as u64);
            let _ = ((l.v354.wrapping_add(0_i64)), (l.v322 as i64));
            l.v356 = (l.v356 as i64).wrapping_add(1_i64) as u64;
            return Some(910);
        }
        912 => {
            l.k = (l.k as i64).wrapping_sub(1_i64) as u64;
            return Some(910);
        }
        913 => {
            return Some(if (((l.v355 as i64).wrapping_sub((l.v352 as i64))) <= -4_i64) { 914 } else { 917 });
        }
        914 => {
            l.v358 = (l.v354.wrapping_add(((l.v347 as i64).wrapping_add(3_i64))));
            l.v359 = (l.v351.wrapping_add(((4_i64.wrapping_mul((l.v356 as i64))).wrapping_add(12_i64))));
            l.v360 = (((l.v352 as i64).wrapping_sub((l.v356 as i64))) as u64);
            l.v361 = 0_i64;
            return Some(915);
        }
        915 => {
            let _ = ((l.v358.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(12_i64)))), ((l.len as i64).wrapping_add((l.v359.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(12_i64)))))));
            let _ = ((l.v358.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(8_i64)))), ((l.len as i64).wrapping_add((l.v359.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(8_i64)))))));
            let _ = ((l.v358.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(4_i64)))), ((l.len as i64).wrapping_add((l.v359.wrapping_add(((4_i64.wrapping_mul(l.v361)).wrapping_sub(4_i64)))))));
            let _ = ((l.v358.wrapping_add((4_i64.wrapping_mul(l.v361)))), ((l.len as i64).wrapping_add((l.v359.wrapping_add((4_i64.wrapping_mul(l.v361)))))));
            l.v361 = (l.v361 as i64).wrapping_add(4_i64);
            return Some(if ((l.v360 as i64) != l.v361) { 915 } else { 916 });
        }
        916 => {
            l.v347 = ((l.v347 as i64).wrapping_add(l.v361) as u64);
            return Some(917);
        }
        917 => {
            return Some(918);
        }
        918 => {
            let _ = (l.v1255, (l.v347 as i64));
            l.v367 = ((l.v314.wrapping_add(160_i64)) as u64);
            l.v1204 = ((((((l.v1204 as i64) >> 8) << 8) | (((l.v314.wrapping_add(160_i64)) as u8) as i64))) as u64);
            return Some(if ((l.v318 as i64) == 0_i64) { 919 } else { 921 });
        }
        919 => {
            l.v373 = l.v1195;
            return Some(973);
        }
        _ => None,
    }
}

// split-helper 24/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part23(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            l.v368 = l.v1195;
            return Some(if ((l.v314.wrapping_add(11_i64)) == -1_i64) { 922 } else { 953 });
        }
        922 => {
            l.v369 = (l.v1256.wrapping_add(0_i64));
            return Some(923);
        }
        923 => {
            l.v377 = (l.v314.wrapping_add(4_i64));
            l.v347 = (l.v1257 as u64);
            return Some(if (l.v377 > (l.v369.wrapping_add((l.v1257.wrapping_neg())))) { 924 } else { 925 });
        }
        924 => {
            l.v378 = l.v353;
            let _ = sub_1925a0(&[l.v1256, l.v1257, (l.v314.wrapping_add(4_i64)), 2_i64, 8_i64]);
            l.v347 = (l.v1257 as u64);
            return Some(929);
        }
        925 => {
            return Some(if (l.v377 == 0_i64) { 926 } else { 928 });
        }
        926 => {
            l.v373 = l.v1257;
            l.v1203 = ((l.v1254.wrapping_add(1_i64)) as u64);
            l.v376 = l.v1213;
            return Some(972);
        }
        927 => {
            return Some(928);
        }
        928 => {
            l.v378 = l.v353;
            return Some(929);
        }
        929 => {
            l.v379 = ((l.v347 as i64) as u64);
            let _ = memset(&[((l.v1256.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v347 as i64))))), 0_i64, (8_i64.wrapping_mul(l.v377))]);
            l.v373 = (l.v377.wrapping_add((l.v379 as i64)));
            l.v314 = l.v1181;
            l.v380 = ((l.v1181.wrapping_add(4_i64)) as u64);
            l.v1257 = l.v373;
            l.v347 = (l.v1213 as u64);
            return Some(if ((l.v380 as i64) > ((l.v1254.wrapping_add(0_i64)).wrapping_sub(l.v1213))) { 930 } else { 935 });
        }
        930 => {
            let _ = sub_1925a0(&[l.v1254, l.v1213, (l.v380 as i64), 4_i64, 16_i64]);
            l.v314 = l.v1181;
            l.v381 = (l.v1254.wrapping_add(1_i64));
            l.v383 = ((l.v1254.wrapping_add(2_i64)) as u64);
            l.v382 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            l.v353 = l.v378;
            l.v1203 = ((l.v1254.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v380 as i64) >= 4_i64) { 931 } else { 933 });
        }
        931 => {
            return Some(942);
        }
        932 => {
            return Some(933);
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.v384 = (0_i64 as u64);
            return Some(949);
        }
        935 => {
            l.v381 = (l.v1254.wrapping_add(1_i64));
            l.v382 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            l.v353 = l.v378;
            return Some(if ((l.v380 as i64) == 0_i64) { 936 } else { 938 });
        }
        936 => {
            l.v1203 = ((l.v1254.wrapping_add(1_i64)) as u64);
            return Some(946);
        }
        937 => {
            return Some(938);
        }
        938 => {
            l.v383 = (l.v1213 as u64);
            l.v1203 = ((l.v1254.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v380 as i64) < 4_i64) { 939 } else { 941 });
        }
        939 => {
            return Some(934);
        }
        940 => {
            return Some(941);
        }
        941 => {
            return Some(942);
        }
        942 => {
            l.v384 = (((l.v380 as i64) & -4_i64) as u64);
            l.v347 = (((l.v383 as i64).wrapping_add(((l.v380 as i64) & -4_i64))) as u64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v385 = (l.v381.wrapping_add(((16_i64.wrapping_mul((l.v383 as i64))).wrapping_add(32_i64))));
            l.v367 = (((l.v380 as i64) & -4_i64) as u64);
            return Some(943);
        }
        943 => {
            let _ = ((l.v385.wrapping_add(-1_i64)), (l.v382 as i64));
            let _ = ((l.v385.wrapping_add(-2_i64)), (l.v382 as i64));
            let _ = ((l.v385.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = (l.v385, (l.v382 as i64));
            l.v385 = (l.v385 as i64).wrapping_add(4_i64);
            l.v367 = ((l.v367 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v367 as i64) != 0_i64) { 943 } else { 944 });
        }
        944 => {
            return Some(if ((l.v380 as i64) == (l.v384 as i64)) { 945 } else { 948 });
        }
        945 => {
            return Some(946);
        }
        946 => {
            l.v376 = (l.v347 as i64);
            return Some(972);
        }
        947 => {
            return Some(948);
        }
        948 => {
            l.v383 = ((l.v347 as i64) as u64);
            return Some(949);
        }
        949 => {
            l.v367 = ((l.v381.wrapping_add((16_i64.wrapping_mul((l.v383 as i64))))) as u64);
            l.v386 = (((l.v384 as i64).wrapping_sub((l.v380 as i64))) as u64);
            l.v347 = (0_i64 as u64);
            return Some(950);
        }
        950 => {
            let _ = ((l.v367 as i64), (l.v382 as i64));
            l.v347 = (l.v347 as i64).wrapping_sub(1_i64) as u64;
            l.v367 = ((l.v367 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v386 as i64) != (l.v347 as i64)) { 950 } else { 951 });
        }
        951 => {
            l.v376 = ((l.v383 as i64).wrapping_sub((l.v347 as i64)));
            return Some(972);
        }
        952 => {
            return Some(953);
        }
        953 => {
            l.v369 = (l.v1256.wrapping_add(0_i64));
            return Some(if ((l.v314.wrapping_add(14_i64)) == -1_i64) { 954 } else { 956 });
        }
        954 => {
            return Some(923);
        }
        955 => {
            return Some(956);
        }
        956 => {
            l.v370 = (l.v314.wrapping_add(12_i64));
            l.v371 = (l.v314.wrapping_add(13_i64));
            return Some(if (l.v371 > ((l.v1256.wrapping_add(0_i64)).wrapping_sub(l.v1195))) { 957 } else { 958 });
        }
        957 => {
            l.v417 = (l.v314.wrapping_add(12_i64));
            let _ = sub_1925a0(&[l.v1256, l.v1195, (l.v314.wrapping_add(13_i64)), 2_i64, 8_i64]);
            l.v370 = l.v417;
            l.v372 = l.v1257;
            return Some(962);
        }
        958 => {
            l.v372 = l.v1195;
            return Some(if (l.v371 == 0_i64) { 959 } else { 961 });
        }
        959 => {
            return Some(963);
        }
        _ => None,
    }
}

// split-helper 25/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part24(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            return Some(962);
        }
        962 => {
            let _ = memcpy(&[((l.v1256.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v372)))), l.v370, (8_i64.wrapping_mul(l.v371))]);
            l.v314 = l.v1181;
            return Some(963);
        }
        963 => {
            l.v373 = (l.v371.wrapping_add(l.v372));
            l.v1257 = (l.v371.wrapping_add(l.v372));
            l.v347 = ((l.v314.wrapping_add(15_i64)) as u64);
            l.v374 = (l.v314.wrapping_add(16_i64));
            return Some(if (l.v374 > ((l.v1254.wrapping_add(0_i64)).wrapping_sub(l.v1213))) { 964 } else { 967 });
        }
        964 => {
            l.v418 = ((l.v314.wrapping_add(15_i64)) as u64);
            let _ = sub_1925a0(&[l.v1254, l.v1213, (l.v314.wrapping_add(16_i64)), 4_i64, 16_i64]);
            l.v347 = ((l.v418 as i64) as u64);
            l.v1203 = ((l.v1254.wrapping_add(1_i64)) as u64);
            l.v375 = (l.v1254.wrapping_add(2_i64));
            return Some(965);
        }
        965 => {
            let _ = ({ let _ = ((l.v1203 as i64).wrapping_add((16_i64.wrapping_mul(l.v375)))); ({ let _ = (l.v347 as i64); ({ let _ = (16_i64.wrapping_mul(l.v374)); ({ let _ = l.v368; ({ let _ = (l.v322 as i64); l.v353 }) }) }) }) });
            l.v314 = l.v1181;
            return Some(971);
        }
        966 => {
            return Some(967);
        }
        967 => {
            l.v375 = l.v1213;
            return Some(if (l.v374 != 0_i64) { 968 } else { 970 });
        }
        968 => {
            return Some(965);
        }
        969 => {
            return Some(970);
        }
        970 => {
            return Some(971);
        }
        971 => {
            l.v376 = (l.v374.wrapping_add(l.v375));
            l.v353 = (l.v1209.wrapping_add(0_i64));
            return Some(972);
        }
        972 => {
            l.v1213 = l.v376;
            let _ = ((l.v1254.wrapping_add(2_i64)), l.v376);
            return Some(973);
        }
        973 => {
            l.v1195 = l.v373;
            return Some(if (l.v353 == 0_i64) { 974 } else { 976 });
        }
        974 => {
            return Some(1004);
        }
        975 => {
            return Some(976);
        }
        976 => {
            return Some(if ((l.v314.wrapping_add(17_i64)) != -1_i64) { 977 } else { 986 });
        }
        977 => {
            l.v347 = ((l.v314.wrapping_add(18_i64)) as u64);
            l.v387 = (l.v314.wrapping_add(19_i64));
            l.v388 = ((l.v1259 as i64) as u64);
            return Some(if (l.v387 > ((l.v1258.wrapping_add(0_i64)).wrapping_sub((l.v1259 as i64)))) { 978 } else { 980 });
        }
        978 => {
            l.v416 = ((l.v314.wrapping_add(18_i64)) as u64);
            let _ = sub_1925a0(&[l.v1258, (l.v1259 as i64), (l.v314.wrapping_add(19_i64)), 4_i64, 8_i64]);
            l.v347 = ((l.v416 as i64) as u64);
            l.v388 = ((l.v1259 as i64) as u64);
            return Some(979);
        }
        979 => {
            let _ = memcpy(&[((l.v1258.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v388 as i64))))), (l.v347 as i64), (8_i64.wrapping_mul(l.v387))]);
            l.v314 = l.v1181;
            return Some(984);
        }
        980 => {
            return Some(if (l.v387 != 0_i64) { 981 } else { 983 });
        }
        981 => {
            return Some(979);
        }
        982 => {
            return Some(983);
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v389 = ((l.v387.wrapping_add((l.v388 as i64))) as u64);
            return Some(1003);
        }
        985 => {
            return Some(986);
        }
        986 => {
            l.v390 = (l.v314.wrapping_add(3_i64));
            l.v391 = ((l.v314.wrapping_add(4_i64)) as u64);
            l.v389 = ((l.v1259 as i64) as u64);
            return Some(if ((l.v391 as i64) > ((l.v1258.wrapping_add(0_i64)).wrapping_sub((l.v1259 as i64)))) { 987 } else { 988 });
        }
        987 => {
            let _ = sub_1925a0(&[l.v1258, (l.v1259 as i64), (l.v314.wrapping_add(4_i64)), 4_i64, 8_i64]);
            l.v314 = l.v1181;
            l.v392 = (l.v1258.wrapping_add(1_i64));
            l.v389 = ((l.v1259 as i64) as u64);
            return Some(992);
        }
        988 => {
            return Some(if ((l.v391 as i64) == 0_i64) { 989 } else { 991 });
        }
        989 => {
            return Some(1003);
        }
        990 => {
            return Some(991);
        }
        991 => {
            l.v392 = (l.v1258.wrapping_add(1_i64));
            return Some(992);
        }
        992 => {
            l.v393 = (((l.v391 as i64) & 3_i64) as u64);
            return Some(if (((l.v391 as i64).wrapping_sub(1_i64)) >= 3_i64) { 993 } else { 999 });
        }
        993 => {
            l.v395 = (((l.v391 as i64) & -4_i64) as u64);
            l.v367 = ((l.v392.wrapping_add(((l.v389 as i64).wrapping_add(3_i64)))) as u64);
            l.v347 = ((l.v390.wrapping_add(168_i64)) as u64);
            l.v394 = (0_i64 as u64);
            return Some(994);
        }
        994 => {
            l.v322 = ((l.v394 as i64) as u64);
            let _ = ((l.v392.wrapping_add(((l.v389 as i64).wrapping_add((l.v394 as i64))))), ((l.v347 as i64).wrapping_sub(144_i64)));
            let _ = (((l.v367 as i64).wrapping_add(((8_i64.wrapping_mul((l.v394 as i64))).wrapping_sub(16_i64)))), ((l.v347 as i64).wrapping_sub(96_i64)));
            let _ = (((l.v367 as i64).wrapping_add(((8_i64.wrapping_mul((l.v394 as i64))).wrapping_sub(8_i64)))), ((l.v347 as i64).wrapping_sub(48_i64)));
            let _ = (((l.v367 as i64).wrapping_add((8_i64.wrapping_mul((l.v394 as i64))))), (l.v347 as i64));
            l.v394 = ((l.v394 as i64).wrapping_add(4_i64) as u64);
            l.v347 = ((l.v347 as i64).wrapping_add(192_i64) as u64);
            return Some(if ((l.v395 as i64) != (l.v394 as i64)) { 994 } else { 995 });
        }
        995 => {
            l.v389 = ((l.v389 as i64).wrapping_add(((l.v322 as i64).wrapping_add(4_i64))) as u64);
            return Some(if ((l.v393 as i64) == 0_i64) { 996 } else { 998 });
        }
        996 => {
            return Some(1003);
        }
        997 => {
            return Some(998);
        }
        998 => {
            return Some(1000);
        }
        999 => {
            l.v394 = (0_i64 as u64);
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part25(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v367 = ((l.v390.wrapping_add(((48_i64.wrapping_mul((l.v394 as i64))).wrapping_add(24_i64)))) as u64);
            l.v396 = (3_i64.wrapping_mul((2_i64.wrapping_mul((l.v393 as i64)))));
            l.v347 = (0_i64 as u64);
            return Some(1001);
        }
        1001 => {
            let _ = ((l.v392.wrapping_add(0_i64)), ((l.v367 as i64).wrapping_add((8_i64.wrapping_mul((l.v347 as i64))))));
            l.v347 = ((l.v347 as i64).wrapping_add(6_i64) as u64);
            return Some(if (l.v396 != (l.v347 as i64)) { 1001 } else { 1002 });
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            l.v1259 = ((l.v389 as i64) as u64);
            return Some(1004);
        }
        1004 => {
            return Some(if (((l.v1198 as i64).wrapping_add(0_i64)) != 0_i64) { 1005 } else { 1038 });
        }
        1005 => {
            l.v397 = 40_i64;
            l.v398 = ((l.v1214 as i64) as u64);
            l.v399 = ((l.v1217 as i64).wrapping_add(0_i64));
            l.v400 = (0_i64 as u64);
            return Some(1006);
        }
        1006 => {
            return Some(if ((l.v400 as i64) >= (l.v314.wrapping_add(10_i64))) { 1007 } else { 1016 });
        }
        1007 => {
            l.v407 = ((l.v314.wrapping_add(4_i64)) as u64);
            l.v401 = (l.v399.wrapping_sub(1_i64));
            return Some(if ((l.v407 as i64) > ((l.v399.wrapping_sub(3_i64)).wrapping_sub(l.v401))) { 1008 } else { 1009 });
        }
        1008 => {
            let _ = sub_1925a0(&[(l.v399.wrapping_sub(3_i64)), (l.v399.wrapping_sub(1_i64)), (l.v314.wrapping_add(4_i64)), 4_i64, 12_i64]);
            l.v401 = (l.v399.wrapping_sub(1_i64));
            return Some(1013);
        }
        1009 => {
            return Some(if ((l.v407 as i64) == 0_i64) { 1010 } else { 1012 });
        }
        1010 => {
            return Some(1014);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            let _ = memset(&[((l.v399.wrapping_sub(2_i64)).wrapping_add((12_i64.wrapping_mul(l.v401)))), 0_i64, (12_i64.wrapping_mul((l.v407 as i64)))]);
            l.v314 = l.v1181;
            l.v401 = (l.v401 as i64).wrapping_add((l.v407 as i64));
            return Some(1014);
        }
        1014 => {
            let _ = ((l.v399.wrapping_sub(1_i64)), l.v401);
            return Some(1036);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            l.v402 = (l.v314.wrapping_add(9_i64));
            l.v347 = ((l.v402.wrapping_add((l.v397.wrapping_sub(32_i64)))) as u64);
            l.v403 = ((l.v402.wrapping_add((l.v397.wrapping_sub(24_i64)))) as u64);
            l.v404 = (l.v399.wrapping_sub(1_i64));
            return Some(if ((l.v403 as i64) > ((l.v399.wrapping_sub(3_i64)).wrapping_sub(l.v404))) { 1017 } else { 1018 });
        }
        1017 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), (l.v314.wrapping_add(9_i64)));
            l.v1327 = ((l.v347 as i64) as u64);
            let _ = sub_1925a0(&[(l.v399.wrapping_sub(3_i64)), l.v404, (l.v403 as i64), 4_i64, 12_i64]);
            l.v347 = ((l.v1327 as i64) as u64);
            l.v402 = ((l.v1207 as i64).wrapping_add(0_i64));
            l.v404 = (l.v399.wrapping_sub(1_i64));
            return Some(1022);
        }
        1018 => {
            return Some(if ((l.v403 as i64) == 0_i64) { 1019 } else { 1021 });
        }
        1019 => {
            return Some(1023);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), l.v402);
            let _ = memcpy(&[((l.v399.wrapping_sub(2_i64)).wrapping_add((12_i64.wrapping_mul(l.v404)))), (l.v347 as i64), (12_i64.wrapping_mul((l.v403 as i64)))]);
            l.v402 = ((l.v1207 as i64).wrapping_add(0_i64));
            l.v314 = l.v1181;
            return Some(1023);
        }
        1023 => {
            let _ = ((l.v399.wrapping_sub(1_i64)), ((l.v403 as i64).wrapping_add(l.v404)));
            return Some(if ((l.v402.wrapping_add((l.v397.wrapping_sub(16_i64)))) != -1_i64) { 1024 } else { 1035 });
        }
        1024 => {
            l.v405 = l.v399;
            return Some(if (l.v399 == -1_i64) { 1025 } else { 1026 });
        }
        1025 => {
            let _ = (l.v399, 0_i64);
            let _ = ((l.v399.wrapping_add(1_i64)), 4_i64);
            let _ = ((l.v399.wrapping_add(2_i64)), 0_i64);
            l.v405 = 0_i64;
            l.v406 = 0_i64;
            return Some(1027);
        }
        1026 => {
            l.v406 = (l.v399.wrapping_add(2_i64));
            return Some(1027);
        }
        1027 => {
            l.v347 = ((l.v402.wrapping_add((l.v397.wrapping_sub(8_i64)))) as u64);
            l.v408 = ((l.v402.wrapping_add(l.v397)) as u64);
            return Some(if ((l.v408 as i64) > (l.v405.wrapping_sub(l.v406))) { 1028 } else { 1030 });
        }
        1028 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), (l.v402.wrapping_add((l.v397.wrapping_sub(8_i64)))));
            let _ = sub_1925a0(&[l.v399, l.v406, (l.v408 as i64), 4_i64, 12_i64]);
            l.v347 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            l.v406 = (l.v399.wrapping_add(2_i64));
            return Some(1029);
        }
        1029 => {
            let _ = memcpy(&[((l.v399.wrapping_add(1_i64)).wrapping_add((12_i64.wrapping_mul(l.v406)))), (l.v347 as i64), (12_i64.wrapping_mul((l.v408 as i64)))]);
            return Some(1034);
        }
        1030 => {
            return Some(if ((l.v408 as i64) != 0_i64) { 1031 } else { 1033 });
        }
        1031 => {
            return Some(1029);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            let _ = ((l.v399.wrapping_add(2_i64)), ((l.v408 as i64).wrapping_add(l.v406)));
            l.v314 = l.v1181;
            return Some(1035);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            l.v397 = (l.v397 as i64).wrapping_add(48_i64);
            l.v399 = (l.v399 as i64).wrapping_add(9_i64);
            l.v400 = (l.v400 as i64).wrapping_add(1_i64) as u64;
            l.v398 = ((l.v398 as i64).wrapping_sub(72_i64) as u64);
            return Some(if ((l.v398 as i64) != 0_i64) { 1006 } else { 1037 });
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(if (l.v1189 != 1_i64) { 1039 } else { 1042 });
        }
        1039 => {
            l.v409 = ((l.v314.wrapping_add(14_i64)) as i32);
            l.v410 = (l.v1255 as u64);
            return Some(if (l.v1255 == l.v1255) { 1040 } else { 1041 });
        }
        _ => None,
    }
}

// split-helper 27/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part26(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1936e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = sub_1936e0(&[l.v1255]);
            l.v314 = l.v1181;
            return Some(1041);
        }
        1041 => {
            l.v411 = l.v1255;
            l.v412 = (3_i64.wrapping_mul((l.v410 as i64)));
            let _ = ((l.v1255.wrapping_add(l.v412)), l.v1215);
            let _ = ((l.v411.wrapping_add((l.v412.wrapping_add(1_i64)))), (l.v409 as i64));
            l.v367 = ((((l.v1216.wrapping_add(0_i64)) as u32) as i64) as u64);
            let _ = ((l.v411.wrapping_add((l.v412.wrapping_add(2_i64)))), (l.v1216.wrapping_add(0_i64)));
            let _ = (l.v1255, ((l.v410 as i64).wrapping_add(1_i64)));
            return Some(1042);
        }
        1042 => {
            l.v413 = (l.v1212 as u32);
            return Some(if (l.v314 == 1_i64) { 1043 } else { 1044 });
        }
        1043 => {
            l.v413 = ((l.v314.wrapping_add(2_i64)) as u32);
            return Some(1044);
        }
        1044 => {
            l.v414 = l.v1293;
            l.v318 = ((l.v1197 as i64) as u64);
            return Some(if (l.v1293 == ((l.v1292 as i64).wrapping_add(0_i64))) { 1045 } else { 1046 });
        }
        1045 => {
            let _ = sub_44f42a(&[(l.v1292 as i64)]);
            l.v314 = l.v1181;
            return Some(1046);
        }
        1046 => {
            let _ = ((((l.v1292 as i64).wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v414)))), (l.v413 as i64));
            l.v1293 = (l.v414.wrapping_add(1_i64));
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(if (((l.v314.wrapping_add(162_i64)) != 0_i64) && ((l.v1274 as i64) > (l.v413 as i64))) { 1047 } else { 1048 });
        }
        1047 => {
            let _ = ((l.v1273.wrapping_add(((488_i64.wrapping_mul((l.v413 as i64))).wrapping_add(482_i64)))), 1_i64);
            return Some(1048);
        }
        1048 => {
            return Some(if (((l.v314.wrapping_add(160_i64)) == 0_i64) && ((l.v1274 as i64) > (l.v413 as i64))) { 1049 } else { 1050 });
        }
        1049 => {
            let _ = ((l.v1273.wrapping_add(((488_i64.wrapping_mul((l.v413 as i64))).wrapping_add(483_i64)))), 1_i64);
            return Some(1050);
        }
        1050 => {
            l.v314 = (l.v314 as i64).wrapping_add(42_i64);
            let _ = ({ let _ = (0_i64, [(l.v1216.wrapping_add(0_i64))]); 0_i64 });
            l.v345 = l.v1208;
            l.v345 = (((((l.v345 as i64) >> 8) << 8) | (((((l.v1204 as i64) ^ 1_i64) | l.v1208) as u8) as i64)));
            l.v1208 = l.v345;
            return Some(if (l.v314 != l.v1187) { 880 } else { 1051 });
        }
        1051 => {
            l.v419 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v420 = ((l.v1214 as i64) as u64);
            return Some(if ((l.v1197 as i64) != 0_i64) { 1052 } else { 1071 });
        }
        1052 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v1257);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1256);
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v1254, 24_i64]);
            let _ = (0_i64, 0_i64);
            l.v1231 = ((0_i64.wrapping_add(8_i64)) as i128);
            l.v1232 = ((0_i64.wrapping_add(12_i64)) as i128);
            l.v1233 = (l.v1256 as i128);
            let _ = (0_i64, 0_i64);
            let _ = sub_8f48c0(&[l.v1255, (l.v347 as i64), (l.v367 as i64)]);
            let _ = (l.v1255, 0_i64);
            let _ = (l.v1255, (l.v1233 as i64));
            l.v421 = (_mm_load_si128(&[0_i64]) as i128);
            l.v422 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            let _ = ((l.v1255.wrapping_add(48_i64)), (l.v1232 as i64));
            let _ = ((l.v1255.wrapping_add(32_i64)), (l.v1231 as i64));
            let _ = ((l.v1255.wrapping_add(16_i64)), (l.v422 as i64));
            let _ = (l.v1255, (l.v421 as i64));
            let _ = (l.v1255, 0_i64);
            let _ = ((l.v1255.wrapping_add(8_i64)), 16_i64);
            let _ = ((l.v1255.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(32_i64)), 4_i64);
            let _ = ((l.v1255.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v1255.wrapping_add(56_i64)), 8_i64);
            let _ = ((l.v1255.wrapping_add(64_i64)), 0_i64);
            let _ = (l.v1255, 4_i64);
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 1053 } else { 1070 });
        }
        1053 => {
            l.skin_weights_ptr = l.v1255;
            l.v424 = (16_i64.wrapping_mul((0_i64.wrapping_add(3_i64))));
            l.v425 = l.v1255;
            return Some(if (((16_i64.wrapping_mul((0_i64.wrapping_add(3_i64)))).wrapping_sub(16_i64)) < 48_i64) { 1054 } else { 1056 });
        }
        1054 => {
            return Some(1060);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            l.v426 = ((((l.v424.wrapping_sub(16_i64)).wrapping_shr((4_i64 as u32))).wrapping_add(1_i64)) as u64);
            l.v427 = ((l.v1285 & (l.v426 as i64)) as u64);
            l.v425 = (l.v1255.wrapping_add((16_i64.wrapping_mul((l.v1285 & (l.v426 as i64))))));
            l.v428 = l.v1255;
            l.v429 = ((l.v1285 & (l.v426 as i64)) as u64);
            l.v430 = (_mm_load_si128(&[0_i64]) as i128);
            l.v431 = (_mm_load_si128(&[0_i64]) as i128);
            l.v432 = (_mm_load_si128(&[0_i64]) as i128);
            l.v433 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(1057);
        }
        1057 => {
            l.v434 = (_mm_movelh_ps(&[(0_i64.wrapping_add(0_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64]) as i128);
            l.v435 = (_mm_movelh_ps(&[(0_i64.wrapping_add(1_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64]) as i128);
            l.v436 = (_mm_movelh_ps(&[(0_i64.wrapping_add(2_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(2_i64)), 0_i64]) as i128);
            l.v437 = (_mm_movelh_ps(&[(0_i64.wrapping_add(3_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(3_i64)), 0_i64]) as i128);
            l.v438 = (_mm_add_ps(&[_mm_and_ps(&[(l.v437 as i64), 0_i64]), _mm_add_ps(&[_mm_and_ps(&[(l.v436 as i64), 0_i64]), _mm_add_ps(&[_mm_and_ps(&[(l.v435 as i64), 0_i64]), _mm_and_ps(&[(l.v434 as i64), 0_i64])])])]) as i128);
            l.v439 = (_mm_div_ps(&[0_i64, (l.v438 as i64)]) as i128);
            l.v440 = (_mm_and_si128(&[_mm_cmpgt_epi32(&[_mm_xor_si128(&[_mm_add_epi32(&[(l.v438 as i64), -1_i64]), (l.v430 as i64)]), (l.v433 as i64)]), _mm_or_si128(&[_mm_cmpgt_epi32(&[_mm_xor_si128(&[_mm_sub_epi32(&[_mm_and_ps(&[(l.v438 as i64), 0_i64]), (l.v431 as i64)]), (l.v430 as i64)]), (l.v432 as i64)]), _mm_cmpgt_epi32(&[0_i64, (l.v438 as i64)])])]) as i128);
            l.v441 = (_mm_mul_ps(&[(l.v434 as i64), (l.v439 as i64)]) as i128);
            l.v442 = (_mm_mul_ps(&[(l.v435 as i64), (l.v439 as i64)]) as i128);
            l.v443 = (_mm_mul_ps(&[(l.v436 as i64), (l.v439 as i64)]) as i128);
            l.v444 = (_mm_mul_ps(&[(l.v439 as i64), (l.v437 as i64)]) as i128);
            l.v445 = (_mm_or_si128(&[_mm_andnot_si128(&[(l.v440 as i64), (l.v441 as i64)]), _mm_and_si128(&[(l.v440 as i64), 0_i64])]) as i128);
            l.v446 = (_mm_andnot_si128(&[(l.v440 as i64), (l.v442 as i64)]) as i128);
            l.v447 = (_mm_andnot_si128(&[(l.v440 as i64), (l.v443 as i64)]) as i128);
            l.v448 = (_mm_andnot_si128(&[(l.v440 as i64), (l.v444 as i64)]) as i128);
            let _ = ((l.v428.wrapping_add(2_i64)), _mm_shuffle_ps(&[_mm_unpackhi_epi32(&[(l.v445 as i64), (l.v446 as i64)]), _mm_unpackhi_epi64(&[(l.v448 as i64), (l.v447 as i64)]), 36_i64]));
            let _ = ((l.v428.wrapping_add(3_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v446 as i64), (l.v445 as i64), 51_i64]), _mm_unpackhi_epi32(&[(l.v447 as i64), (l.v448 as i64)]), 226_i64]));
            let _ = (l.v428, _mm_shuffle_ps(&[_mm_unpacklo_epi32(&[(l.v445 as i64), (l.v446 as i64)]), _mm_unpacklo_epi64(&[(l.v448 as i64), (l.v447 as i64)]), 36_i64]));
            let _ = ((l.v428.wrapping_add(1_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v446 as i64), (l.v445 as i64), 17_i64]), _mm_unpacklo_epi32(&[(l.v447 as i64), (l.v448 as i64)]), 226_i64]));
            l.v428 = (l.v428 as i64).wrapping_add(4_i64);
            l.v429 = ((l.v429 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v429 as i64) != 0_i64) { 1057 } else { 1058 });
        }
        1058 => {
            return Some(if ((l.v426 as i64) != (l.v427 as i64)) { 1059 } else { 1069 });
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v460 = (l.skin_weights_ptr.wrapping_add(l.v424));
            return Some(1061);
        }
        1061 => {
            l.v461 = (_mm_loadu_si128(&[l.v425]) as i128);
            l.v462 = (_mm_and_si128(&[(l.v461 as i64), 0_i64]) as i128);
            l.v463 = (_mm_shuffle_epi32(&[(l.v462 as i64), 255_i64]) as i128);
            let _ = ((l.v463 as i64), ((l.v463 as i64).wrapping_add((_mm_shuffle_epi32(&[(l.v462 as i64), 238_i64]).wrapping_add((_mm_shuffle_epi32(&[(l.v462 as i64), 85_i64]).wrapping_add((l.v462 as i64))))))));
            l.v464 = (_mm_cvtsi128_si32(&[(l.v463 as i64)]) as i32);
            l.v465 = (1065353216_i64 as i128);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), ({ let _d = (l.v463 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v466 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v465 as i64), (l.v465 as i64), 0_i64]), (l.v461 as i64)]) as i128);
            l.v467 = (1065353216_i64 as i128);
            return Some(if ((l.v464 as i64) >= 0_i64) { 1062 } else { 1063 });
        }
        1062 => {
            l.v467 = ((l.v466 as i64) as i128);
            return Some(1063);
        }
        1063 => {
            return Some(if ((((l.v464 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)) >= 2130706432_i64) { 1064 } else { 1065 });
        }
        1064 => {
            l.v467 = (1065353216_i64 as i128);
            return Some(1065);
        }
        1065 => {
            return Some(if (((l.v464 as i64).wrapping_sub(1_i64)) >= 8388607_i64) { 1066 } else { 1067 });
        }
        1066 => {
            l.v466 = ((l.v467 as i64) as i128);
            return Some(1067);
        }
        1067 => {
            let _ = (0_i64, (l.v466 as i64));
            return Some(if (l.v425 != l.v460) { 1061 } else { 1068 });
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            return Some(1071);
        }
        1071 => {
            return Some(if (l.v415 != 0_i64) { 1072 } else { 1075 });
        }
        1072 => {
            return Some(if (l.v1255 > 0_i64) { 1073 } else { 1074 });
        }
        1073 => {
            let _ = free(&[l.v1255]);
            return Some(1074);
        }
        1074 => {
            let _ = (l.v1255, (l.v1259 as i64));
            let _ = (l.v1255, _mm_loadu_si128(&[l.v1258]));
            return Some(1075);
        }
        1075 => {
            return Some(if (l.v419 != 0_i64) { 1076 } else { 1083 });
        }
        1076 => {
            l.v449 = 0_i64;
            return Some(1077);
        }
        1077 => {
            l.v450 = (((l.v1217 as i64).wrapping_add(0_i64)).wrapping_add(l.v449));
            return Some(if ((l.v450 != -1_i64) && ((((l.v1217 as i64).wrapping_add(0_i64)).wrapping_add((l.v449.wrapping_add(16_i64)))) != l.v1255)) { 1078 } else { 1081 });
        }
        1078 => {
            l.v451 = ((l.v1217 as i64).wrapping_add(0_i64));
            return Some(if (l.v450 != 0_i64) { 1079 } else { 1080 });
        }
        1079 => {
            let _ = free(&[(((l.v1217 as i64).wrapping_add(0_i64)).wrapping_add((l.v449.wrapping_add(8_i64))))]);
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part27(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let kr_assets_geometry_to_non_indexed = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8eb910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f49e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f51f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = ((l.v451.wrapping_add(l.v449)), -1_i64);
            return Some(1081);
        }
        1081 => {
            l.v449 = (l.v449 as i64).wrapping_add(72_i64);
            return Some(if ((l.v420 as i64) != l.v449) { 1077 } else { 1082 });
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            let _ = sub_8f49e0(&[l.v1255]);
            let _ = (l.v1255, (l.v1287 as i64));
            let _ = (l.v1255, l.v1210);
            let _ = (l.v1255, ((l.v1198 as i64).wrapping_add(0_i64)));
            l.n = (l.v1255 as u64);
            return Some(if ((l.v1208 & 1_i64) != 0_i64) { 1084 } else { 1085 });
        }
        1084 => {
            let _ = kr_assets_geometry_to_non_indexed(&[l.v1328, l.v1255, (l.v452 as i64)]);
            let _ = sub_8f51f0(&[l.v1328]);
            let _ = sub_8f5ec0(&[l.v1255]);
            let _ = memcpy(&[l.v1255, l.v1328, 0_i64]);
            return Some(1085);
        }
        1085 => {
            let _ = (((((l.v1255 as u64) >> 8) as u8) as i64), 1_i64);
            l.v453 = (l.v1206.wrapping_add(0_i64));
            l.v454 = ((l.v1206.wrapping_add(0_i64)).wrapping_add(13_i64));
            return Some(if (l.v454 != 0_i64) { 1086 } else { 1189 });
        }
        1086 => {
            l.v455 = ((l.v1206.wrapping_add(0_i64)).wrapping_add(14_i64));
            let _ = (l.v1235, ((l.v1206.wrapping_add(0_i64)).wrapping_add(13_i64)));
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v455);
            let _ = ((l.v1235.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(32_i64)), l.v454);
            let _ = ((l.v1235.wrapping_add(40_i64)), l.v455);
            let _ = sub_8eb910(&[0_i64, l.v1235, (l.v1235.wrapping_add(8_i64))]);
            l.n = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 255_i64) { 1087 } else { 1088 });
        }
        1087 => {
            let _ = sub_975ea0(&[0_i64]);
            l.v453 = (l.v1206.wrapping_add(0_i64));
            return Some(1188);
        }
        1088 => {
            l.v456 = (_mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v456 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            l.v457 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if (l.v457 != 0_i64) { 1089 } else { 1111 });
        }
        1089 => {
            l.v459 = (l.v457 as i8);
            return Some(match l.v457 {
                0_i64 => 1091, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 1093, /* serde enum PrefabGen::Geo */
                2_i64 => 1095, /* serde enum PrefabGen::LoadObj */
                3_i64 => 1097, /* serde enum PrefabGen::Sprite */
                4_i64 => 1099, /* serde enum PrefabGen::Unknown */
                5_i64 => 1101, /* unrecovered variant at 0x91d800 */
                _ => 1110, /* unrecovered default arm at 0x91d800 */
            });
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            return Some(1108);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            let _ = ((l.v1235.wrapping_add(1_i64)), (l.v457.wrapping_add(1_i64)));
            return Some(1108);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            let _ = ((l.v1235.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v457.wrapping_add(8_i64))]));
            return Some(1108);
        }
        1096 => {
            return Some(1097);
        }
        1097 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_30da80(&[(l.v1235.wrapping_add(8_i64)), (l.v457.wrapping_add(16_i64)), (l.v457.wrapping_add(24_i64))]);
            return Some(1108);
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_97e780(&[(l.v1235.wrapping_add(8_i64)), (l.v457.wrapping_add(16_i64)), (l.v457.wrapping_add(24_i64))]);
            return Some(1108);
        }
        1100 => {
            return Some(1101);
        }
        1101 => {
            return Some(if ((l.v457.wrapping_add(24_i64)) != 0_i64) { 1102 } else { 1106 });
        }
        1102 => {
            l.v468 = (l.v457.wrapping_add(8_i64));
            return Some(if (l.v468 == 0_i64) { 1103 } else { 1105 });
        }
        1103 => {
            return Some(1267);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            let _ = sub_97e980(&[0_i64, l.v468, (l.v457.wrapping_add(16_i64))]);
            return Some(1107);
        }
        1106 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(1107);
        }
        1107 => {
            let _ = ((l.v1235.wrapping_add(8_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v1235.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1108);
        }
        1108 => {
            l.v469 = (_mm_loadu_si128(&[(l.v1235.wrapping_add(16_i64))]) as i128);
            let _ = (l.v1222, _mm_loadu_si128(&[(l.v1235.wrapping_add(1_i64))]));
            let _ = ((l.v1222.wrapping_add(15_i64)), (l.v469 as i64));
            return Some(1110);
        }
        1109 => {
            return Some(1110);
        }
        1110 => {
            return Some(1112);
        }
        1111 => {
            l.v459 = (-1_i64 as i8);
            return Some(1112);
        }
        1112 => {
            return Some(if ((l.n as i64) >= 3_i64) { 1113 } else { 1135 });
        }
        1113 => {
            return Some(if ((l.n as i64) == 3_i64) { 1114 } else { 1118 });
        }
        1114 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1115 } else { 1117 });
        }
        1115 => {
            l.v470 = (0_i64.wrapping_add(2_i64));
            return Some(1116);
        }
        1116 => {
            let _ = free(&[l.v470]);
            return Some(1117);
        }
        1117 => {
            return Some(1134);
        }
        1118 => {
            return Some(if ((l.n as i64) == 4_i64) { 1119 } else { 1123 });
        }
        1119 => {
            l.n = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = sub_8e6910(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1120 } else { 1122 });
        }
        _ => None,
    }
}

// split-helper 29/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part28(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8df350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e67a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8e6910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v470 = (l.n as i64);
            return Some(1116);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            return Some(1133);
        }
        1123 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1124 } else { 1125 });
        }
        1124 => {
            l.v471 = (0_i64.wrapping_add(3_i64));
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1235.wrapping_add(40_i64)), 0_i64);
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v472 = 1_i64;
            return Some(1126);
        }
        1125 => {
            l.v472 = 0_i64;
            l.v471 = 0_i64;
            return Some(1126);
        }
        1126 => {
            let _ = (l.v1235, l.v472);
            let _ = ((l.v1235.wrapping_add(32_i64)), l.v472);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v471);
            return Some(1127);
        }
        1127 => {
            return Some(if true { 1128 } else { 1132 });
        }
        1128 => {
            let _ = sub_17772f0(&[0_i64, l.v1235]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1129 } else { 1131 });
        }
        1129 => {
            return Some(1132);
        }
        1130 => {
            return Some(1131);
        }
        1131 => {
            let _ = sub_8e67a0(&[0_i64]);
            return Some(1127);
        }
        1132 => {
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1133);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            l.v453 = (l.v1206.wrapping_add(0_i64));
            return Some(if ((l.v459 as i64) != -1_i64) { 1136 } else { 1187 });
        }
        1136 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v1222.wrapping_add(15_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_load_si128(&[l.v1222]));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v459 as i64));
            let _ = sub_8df350(&[l.v1219, 0_i64, l.v458, (l.v1206.wrapping_add(0_i64))]);
            return Some(if ((l.v459 as i64) >= 3_i64) { 1137 } else { 1159 });
        }
        1137 => {
            return Some(if ((l.v459 as i64) == 3_i64) { 1138 } else { 1142 });
        }
        1138 => {
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1139 } else { 1141 });
        }
        1139 => {
            l.v473 = (0_i64.wrapping_add(2_i64));
            return Some(1140);
        }
        1140 => {
            let _ = free(&[l.v473]);
            return Some(1141);
        }
        1141 => {
            return Some(1158);
        }
        1142 => {
            return Some(if ((l.v459 as i64) == 4_i64) { 1143 } else { 1147 });
        }
        1143 => {
            l.n = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = sub_8e6910(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1144 } else { 1146 });
        }
        1144 => {
            l.v473 = (l.n as i64);
            return Some(1140);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            return Some(1157);
        }
        1147 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1148 } else { 1149 });
        }
        1148 => {
            l.v474 = (0_i64.wrapping_add(3_i64));
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1235.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1235.wrapping_add(40_i64)), 0_i64);
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v475 = 1_i64;
            return Some(1150);
        }
        1149 => {
            l.v475 = 0_i64;
            l.v474 = 0_i64;
            return Some(1150);
        }
        1150 => {
            let _ = (l.v1235, l.v475);
            let _ = ((l.v1235.wrapping_add(32_i64)), l.v475);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v474);
            l.n = (0_i64 as u64);
            return Some(1151);
        }
        1151 => {
            return Some(if true { 1152 } else { 1156 });
        }
        1152 => {
            let _ = sub_17772f0(&[0_i64, l.v1235]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1153 } else { 1155 });
        }
        1153 => {
            return Some(1156);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            let _ = sub_8e67a0(&[0_i64]);
            return Some(1151);
        }
        1156 => {
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1157);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            return Some(1159);
        }
        1159 => {
            l.v476 = l.v1219;
            return Some(if (l.v1219 != -1_i64) { 1160 } else { 1179 });
        }
        _ => None,
    }
}

// split-helper 30/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part29(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v1204 = (l.v1220 as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), l.v1221);
            return Some(1161);
        }
        1161 => {
            return Some(if (l.v1255 != 0_i64) { 1162 } else { 1176 });
        }
        1162 => {
            l.v1208 = l.v476;
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v1195 = (l.v1255.wrapping_add((72_i64.wrapping_mul(l.v1255))));
            l.v487 = ((l.v1204 as i64).wrapping_add(16_i64));
            l.v488 = (l.v1255.wrapping_add(8_i64));
            l.n = (0_i64 as u64);
            return Some(1163);
        }
        1163 => {
            return Some(if ((l.n as i64) >= ((l.v1207 as i64).wrapping_add(0_i64))) { 1164 } else { 1171 });
        }
        1164 => {
            l.v491 = sub_351ce0(&[(l.n as i64), l.v1235]);
            l.v484 = (l.v492 as i64);
            return Some(if ((l.v492 as i64) != 0_i64) { 1165 } else { 1169 });
        }
        1165 => {
            l.v493 = l.v491;
            l.v494 = sub_308640(&[(l.v492 as i64), 1_i64]);
            return Some(if (l.v494 == 0_i64) { 1166 } else { 1168 });
        }
        1166 => {
            return Some(1266);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            l.v489 = l.v494;
            let _ = memcpy(&[l.v494, l.v493, l.v484]);
            return Some(1170);
        }
        1169 => {
            l.v489 = 1_i64;
            return Some(1170);
        }
        1170 => {
            l.v490 = l.v484;
            return Some(1172);
        }
        1171 => {
            let _ = sub_30da80(&[l.v1235, (l.v487.wrapping_sub(1_i64)), l.v487]);
            l.v484 = l.v1235;
            l.v489 = (l.v1235.wrapping_add(8_i64));
            l.v490 = (l.v1235.wrapping_add(16_i64));
            return Some(1172);
        }
        1172 => {
            l.v495 = (l.v488.wrapping_sub(8_i64));
            return Some(if ((l.v488.wrapping_sub(1_i64)) != 0_i64) { 1173 } else { 1174 });
        }
        1173 => {
            l.v1182 = l.v484;
            l.v496 = l.v490;
            let _ = free(&[l.v488]);
            l.v490 = l.v496;
            l.v484 = l.v1182;
            return Some(1174);
        }
        1174 => {
            let _ = ((l.v488.wrapping_sub(1_i64)), l.v484);
            let _ = (l.v488, l.v489);
            let _ = ((l.v488.wrapping_add(1_i64)), l.v490);
            l.v487 = (l.v487 as i64).wrapping_add(3_i64);
            l.v488 = (l.v488 as i64).wrapping_add(72_i64);
            l.n = (l.n as i64).wrapping_add(1_i64) as u64;
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(if ((l.v495.wrapping_add(72_i64)) != l.v1195) { 1163 } else { 1175 });
        }
        1175 => {
            l.v453 = (l.v1206.wrapping_add(0_i64));
            l.v476 = l.v1208;
            return Some(1177);
        }
        1176 => {
            l.v453 = (l.v1206.wrapping_add(0_i64));
            return Some(1177);
        }
        1177 => {
            return Some(1204);
        }
        1178 => {
            return Some(1179);
        }
        1179 => {
            l.n = (l.v1220 as u64);
            return Some(if (l.v1220 == 1_i64) { 1180 } else { 1183 });
        }
        1180 => {
            l.v477 = ((l.v1220.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v477.wrapping_sub(2_i64)) >= 2_i64) && (l.v477 != 0_i64)) { 1181 } else { 1182 });
        }
        1181 => {
            let _ = ((l.v1220.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(1182);
        }
        1182 => {
            return Some(1186);
        }
        1183 => {
            return Some(if ((l.v1220 == 0_i64) && ((l.v1220.wrapping_add(2_i64)) != 0_i64)) { 1184 } else { 1185 });
        }
        1184 => {
            let _ = free(&[(l.v1220.wrapping_add(1_i64))]);
            return Some(1185);
        }
        1185 => {
            return Some(1186);
        }
        1186 => {
            let _ = free(&[(l.n as i64)]);
            l.v453 = (l.v1206.wrapping_add(0_i64));
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1187);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            return Some(1189);
        }
        1189 => {
            l.v476 = l.v1255;
            return Some(if (l.v1255 != 0_i64) { 1190 } else { 1203 });
        }
        1190 => {
            l.n = ((24_i64.wrapping_mul(l.v1255)) as u64);
            l.v478 = sub_308640(&[(24_i64.wrapping_mul(l.v1255)), 8_i64]);
            return Some(if (l.v478 == 0_i64) { 1191 } else { 1193 });
        }
        1191 => {
            return Some(852);
        }
        1192 => {
            return Some(1193);
        }
        1193 => {
            l.v1204 = (l.v478 as u64);
            l.v479 = (l.v478.wrapping_add(16_i64));
            l.n = (0_i64 as u64);
            return Some(1194);
        }
        1194 => {
            l.v481 = l.v476;
            l.v482 = sub_351ce0(&[(l.n as i64), l.v1235]);
            l.v484 = (l.v483 as i64);
            return Some(if ((l.v483 as i64) != 0_i64) { 1195 } else { 1199 });
        }
        1195 => {
            l.v485 = l.v482;
            l.v486 = sub_308640(&[(l.v483 as i64), 1_i64]);
            return Some(if (l.v486 == 0_i64) { 1196 } else { 1198 });
        }
        1196 => {
            return Some(1266);
        }
        1197 => {
            return Some(1198);
        }
        1198 => {
            l.v480 = l.v486;
            let _ = memcpy(&[l.v486, l.v485, l.v484]);
            return Some(1200);
        }
        1199 => {
            l.v480 = 1_i64;
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part30(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1938d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.n = (l.n as i64).wrapping_add(1_i64) as u64;
            let _ = ((l.v479.wrapping_sub(2_i64)), l.v484);
            let _ = ((l.v479.wrapping_sub(1_i64)), l.v480);
            let _ = (l.v479, l.v484);
            l.v479 = (l.v479 as i64).wrapping_add(3_i64);
            l.v476 = l.v481;
            return Some(if (l.v481 != (l.n as i64)) { 1194 } else { 1201 });
        }
        1201 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), l.v481);
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1161);
        }
        1202 => {
            return Some(1203);
        }
        1203 => {
            l.v1204 = (8_i64 as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), 0_i64);
            l.v476 = 0_i64;
            return Some(1204);
        }
        1204 => {
            l.v42 = ((if ((l.v453.wrapping_add(10_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1208 = l.v476;
            return Some(if ((l.v42 as i64) != 0_i64) { 1205 } else { 1212 });
        }
        1205 => {
            l.v497 = (l.v1255 as u64);
            return Some(if (l.v1255 != 0_i64) { 1206 } else { 1210 });
        }
        1206 => {
            l.v330 = (4_i64.wrapping_mul(l.v1255));
            l.v501 = sub_308730(&[(4_i64.wrapping_mul(l.v1255))]);
            return Some(if (l.v501 == 0_i64) { 1207 } else { 1209 });
        }
        1207 => {
            return Some(851);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            l.v500 = l.v501;
            return Some(1211);
        }
        1210 => {
            l.v500 = 4_i64;
            return Some(1211);
        }
        1211 => {
            return Some(1219);
        }
        1212 => {
            l.v497 = ((l.v453.wrapping_add(12_i64)) as u64);
            return Some(if ((l.v497 as i64) != 0_i64) { 1213 } else { 1217 });
        }
        1213 => {
            l.v498 = (l.v453.wrapping_add(11_i64));
            l.v330 = (4_i64.wrapping_mul((l.v497 as i64)));
            l.v499 = sub_308640(&[(4_i64.wrapping_mul((l.v497 as i64))), 4_i64]);
            return Some(if (l.v499 == 0_i64) { 1214 } else { 1216 });
        }
        1214 => {
            return Some(851);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v500 = l.v499;
            let _ = memcpy(&[l.v499, l.v498, (4_i64.wrapping_mul((l.v497 as i64)))]);
            l.v415 = (l.v1209.wrapping_add(0_i64));
            return Some(1218);
        }
        1217 => {
            l.v500 = 4_i64;
            l.v497 = (0_i64 as u64);
            return Some(1218);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            l.v502 = (l.v1272 as i64);
            let _ = memcpy(&[l.v1235, l.v1255, 368_i64]);
            return Some(if (l.v502 == ((l.v1270 as i64).wrapping_add(1_i64))) { 1220 } else { 1221 });
        }
        1220 => {
            let _ = sub_1938d0(&[((l.v1270 as i64).wrapping_add(8_i64))]);
            return Some(1221);
        }
        1221 => {
            let _ = memcpy(&[(l.v1271.wrapping_add((368_i64.wrapping_mul(l.v502)))), l.v1235, 368_i64]);
            let _ = ((l.v1272 as i64), (l.v502.wrapping_add(1_i64)));
            l.v503 = l.v1266;
            return Some(if (l.v1266 == l.v1264) { 1222 } else { 1223 });
        }
        1222 => {
            let _ = sub_193fd0(&[l.v1264]);
            return Some(1223);
        }
        1223 => {
            l.v504 = (80_i64.wrapping_mul(l.v503));
            l.v505 = l.v1265;
            let _ = ((l.v1265.wrapping_add((l.v504.wrapping_add(16_i64)))), l.v1293);
            l.v296 = (l.v503.wrapping_add(1_i64));
            let _ = ((l.v505.wrapping_add(l.v504)), _mm_loadu_si128(&[(l.v1292 as i64)]));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(24_i64)))), l.v1208);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(32_i64)))), (l.v1204 as i64));
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(40_i64)))), ((l.v1207 as i64).wrapping_add(0_i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(52_i64)))), l.v502);
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(56_i64)))), (l.v497 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(64_i64)))), l.v500);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v505.wrapping_add((l.v504.wrapping_add(72_i64)))), (l.v497 as i64));
            l.v1266 = l.v296;
            return Some(if ((l.v415 == 0_i64) && ((l.v1258.wrapping_add(0_i64)) != 0_i64)) { 1224 } else { 1225 });
        }
        1224 => {
            let _ = free(&[(l.v1258.wrapping_add(1_i64))]);
            return Some(1225);
        }
        1225 => {
            return Some(if ((l.v1197 as i64) == 0_i64) { 1226 } else { 1231 });
        }
        1226 => {
            return Some(if ((l.v1254.wrapping_add(0_i64)) != 0_i64) { 1227 } else { 1228 });
        }
        1227 => {
            let _ = free(&[(l.v1254.wrapping_add(1_i64))]);
            return Some(1228);
        }
        1228 => {
            return Some(if ((l.v1256.wrapping_add(0_i64)) != 0_i64) { 1229 } else { 1230 });
        }
        1229 => {
            let _ = free(&[(l.v1256.wrapping_add(1_i64))]);
            return Some(1230);
        }
        1230 => {
            return Some(1231);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            let _ = sub_97e640(&[(l.v1297 as i64)]);
            l.v295 = l.v1205;
            l.v294 = l.v1199;
            return Some(if (l.v1199 != l.v1286) { 747 } else { 1233 });
        }
        1233 => {
            return Some(1234);
        }
        1234 => {
            l.v506 = l.v1314;
            l.v507 = (l.v1314.wrapping_add((264_i64.wrapping_mul((l.v1315 as i64)))));
            l.v98 = (l.v1255 as u64);
            return Some(if (l.v1314 != l.v507) { 1235 } else { 1368 });
        }
        1235 => {
            return Some(1236);
        }
        1236 => {
            return Some(if ((l.v506.wrapping_add(176_i64)) == 1_i64) { 1237 } else { 1239 });
        }
        1237 => {
            l.v508 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(204_i64))]) as i128);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v509 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(208_i64))]) as i128);
            l.v510 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(212_i64))]) as i128);
            l.v511 = ((l.v506.wrapping_add(216_i64)) as i128);
            // field: Geometry::vertices (Vec<GeometryVertex> @ +232)
            l.v512 = ((l.v506.wrapping_add(232_i64)) as i32);
            l.v513 = ((l.v506.wrapping_add(236_i64)) as i128);
            let _ = ((l.v1235.wrapping_add(4_i64)), (l.v506.wrapping_add(180_i64)));
            let _ = ((l.v1235.wrapping_add(20_i64)), (l.v506.wrapping_add(196_i64)));
            l.v514 = (0_i64 as i32);
            l.v515 = (l.v1235.wrapping_add(28_i64));
            l.v516 = (l.v1235.wrapping_add(32_i64));
            l.v517 = (l.v1235.wrapping_add(36_i64));
            l.v518 = (l.v1235.wrapping_add(40_i64));
            l.v519 = (l.v1235.wrapping_add(44_i64));
            l.v520 = 0_i64;
            l.v521 = (0_i64.wrapping_add(1_i64));
            l.v522 = (0_i64.wrapping_add(1_i64));
            l.v523 = (0_i64.wrapping_add(12_i64));
            l.v524 = (0_i64.wrapping_add(4_i64));
            return Some(1258);
        }
        1238 => {
            return Some(1239);
        }
        1239 => {
            l.v508 = (0_i64 as i128);
            l.v509 = (0_i64 as i128);
            l.v510 = (0_i64 as i128);
            return Some(if (((l.v506.wrapping_add(136_i64)) & 1_i64) != 0_i64) { 1240 } else { 1244 });
        }
        _ => None,
    }
}

// split-helper 32/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part31(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44da30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v510 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(148_i64))]) as i128);
            l.v508 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(140_i64))]) as i128);
            l.v509 = (_mm_cvtsi32_si128(&[(l.v506.wrapping_add(144_i64))]) as i128);
            l.v511 = (0_i64 as i128);
            return Some(if (((l.v506.wrapping_add(244_i64)) & 1_i64) == 0_i64) { 1241 } else { 1243 });
        }
        1241 => {
            return Some(1246);
        }
        1242 => {
            return Some(1243);
        }
        1243 => {
            return Some(1252);
        }
        1244 => {
            l.v511 = (0_i64 as i128);
            return Some(if (((l.v506.wrapping_add(244_i64)) & 1_i64) == 0_i64) { 1245 } else { 1251 });
        }
        1245 => {
            return Some(1246);
        }
        1246 => {
            l.v514 = (1_i64 as i32);
            return Some(if (((l.v506.wrapping_add(120_i64)) & 1_i64) != 0_i64) { 1247 } else { 1249 });
        }
        1247 => {
            return Some(1254);
        }
        1248 => {
            return Some(1249);
        }
        1249 => {
            return Some(1257);
        }
        1250 => {
            return Some(1251);
        }
        1251 => {
            return Some(1252);
        }
        1252 => {
            l.v511 = ((l.v506.wrapping_add(248_i64)) as i128);
            l.v514 = (1_i64 as i32);
            return Some(if (((l.v506.wrapping_add(120_i64)) & 1_i64) != 0_i64) { 1253 } else { 1256 });
        }
        1253 => {
            return Some(1254);
        }
        1254 => {
            l.v513 = ((l.v506.wrapping_add(128_i64)) as i128);
            l.v512 = ((l.v506.wrapping_add(124_i64)) as i32);
            l.v515 = (l.v1235.wrapping_add(4_i64));
            l.v516 = (l.v1235.wrapping_add(8_i64));
            l.v517 = (l.v1235.wrapping_add(12_i64));
            l.v518 = (l.v1235.wrapping_add(28_i64));
            l.v519 = (l.v1235.wrapping_add(32_i64));
            l.v520 = (l.v1235.wrapping_add(36_i64));
            l.v521 = (l.v1235.wrapping_add(40_i64));
            l.v522 = (l.v1235.wrapping_add(16_i64));
            l.v523 = (l.v1235.wrapping_add(20_i64));
            l.v524 = (l.v1235.wrapping_add(24_i64));
            return Some(1258);
        }
        1255 => {
            return Some(1256);
        }
        1256 => {
            return Some(1257);
        }
        1257 => {
            l.v515 = (l.v1235.wrapping_add(4_i64));
            l.v516 = (l.v1235.wrapping_add(8_i64));
            l.v517 = (l.v1235.wrapping_add(12_i64));
            l.v518 = (l.v1235.wrapping_add(28_i64));
            l.v519 = (l.v1235.wrapping_add(32_i64));
            l.v520 = (l.v1235.wrapping_add(36_i64));
            l.v521 = (l.v1235.wrapping_add(40_i64));
            l.v522 = (l.v1235.wrapping_add(16_i64));
            l.v512 = (1065353216_i64 as i32);
            l.v523 = (l.v1235.wrapping_add(20_i64));
            l.v524 = (l.v1235.wrapping_add(24_i64));
            l.v513 = (0_i64 as i128);
            return Some(1258);
        }
        1258 => {
            let _ = (l.v515, _mm_cvtsi128_si32(&[(l.v508 as i64)]));
            let _ = (l.v516, _mm_cvtsi128_si32(&[(l.v509 as i64)]));
            let _ = (l.v517, _mm_cvtsi128_si32(&[(l.v510 as i64)]));
            let _ = (l.v518, ((l.v511 as i64).wrapping_add(0_i64)));
            let _ = (l.v519, (_mm_shuffle_ps(&[(l.v511 as i64), (l.v511 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = ((l.v520.wrapping_add(0_i64)), (((_mm_unpackhi_pd(&[(l.v511 as i64), (l.v511 as i64)]).wrapping_add(0_i64)) as u32) as i64));
            let _ = (l.v521, (_mm_shuffle_ps(&[(l.v511 as i64), (l.v511 as i64), 255_i64]).wrapping_add(0_i64)));
            let _ = (l.v522, (l.v512 as i64));
            let _ = (l.v523, ((l.v513 as i64).wrapping_add(0_i64)));
            let _ = (l.v524, (_mm_shuffle_ps(&[(l.v513 as i64), (l.v513 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = (l.v1235, (l.v514 as i64));
            let _ = sub_44da30(&[l.v1255, l.v1235]);
            l.v526 = (_mm_load_si128(&[l.v1255]) as i128);
            l.v527 = (_mm_load_si128(&[(l.v1255.wrapping_add(16_i64))]) as i128);
            l.v528 = (_mm_loadl_epi64(&[(l.v1255.wrapping_add(32_i64))]) as i128);
            return Some(if ((l.v506.wrapping_add(56_i64)) == -1_i64) { 1259 } else { 1260 });
        }
        1259 => {
            l.v1195 = 1_i64;
            l.v484 = 0_i64;
            return Some(1271);
        }
        1260 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v484 = (l.v506.wrapping_add(72_i64));
            return Some(if (l.v484 < 0_i64) { 1261 } else { 1263 });
        }
        1261 => {
            return Some(3188);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            l.v1195 = 1_i64;
            let _ = (l.v1209, (l.v528 as i64));
            l.v1207 = ((l.v527 as i64) as i128);
            let _ = (l.v1206, (l.v526 as i64));
            return Some(if (l.v484 != 0_i64) { 1264 } else { 1269 });
        }
        1264 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v529 = (l.v506.wrapping_add(64_i64));
            l.v1195 = sub_308640(&[l.v484, 1_i64]);
            return Some(if (l.v1195 == 0_i64) { 1265 } else { 1268 });
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            let _ = sub_16c973(&[1_i64, l.v484]);
            return Some(1267);
        }
        1267 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1268);
        }
        1268 => {
            let _ = memcpy(&[l.v1195, l.v529, l.v484]);
            return Some(1270);
        }
        1269 => {
            l.v484 = 0_i64;
            return Some(1270);
        }
        1270 => {
            l.v526 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v527 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v528 = (_mm_load_si128(&[l.v1209]) as i128);
            return Some(1271);
        }
        1271 => {
            l.v1208 = l.v507;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v42 = ((if ((l.v506.wrapping_add(32_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v1206, (l.v526 as i64));
            l.v1207 = ((l.v527 as i64) as i128);
            let _ = (l.v1209, (l.v528 as i64));
            l.v1204 = (l.v484 as u64);
            return Some(if (((l.v42 as i64) != 0_i64) || ({ let _ = ({ l.v530 = (l.v506.wrapping_add(48_i64)); (l.v530 as i64) }); ((4_i64.wrapping_mul(l.v530)) == 0_i64) })) { 1272 } else { 1273 });
        }
        1272 => {
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), 4_i64);
            let _ = ((l.v1216.wrapping_add(0_i64)), 0_i64);
            l.v536 = 0_i64;
            return Some(1296);
        }
        1273 => {
            l.v531 = (l.v506.wrapping_add(40_i64));
            l.v98 = (l.v531 as u64);
            return Some(if ((l.v1315 as i64) <= (l.v98 as i64)) { 1274 } else { 1276 });
        }
        1274 => {
            return Some(765);
        }
        1275 => {
            return Some(1276);
        }
        1276 => {
            l.v532 = ((((4_i64.wrapping_mul(l.v530)).wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))) as u64);
            return Some(if ((l.v532 as i64) < 4_i64) { 1277 } else { 1278 });
        }
        1277 => {
            l.v532 = (3_i64 as u64);
            return Some(1278);
        }
        1278 => {
            l.v533 = (((4_i64.wrapping_mul((l.v532 as i64))).wrapping_add(4_i64)) as u64);
            return Some(if (((4_i64.wrapping_mul(l.v530)) == 0_i64) || ((l.v533 as i64) > 9223372036854775804_i64)) { 1279 } else { 1281 });
        }
        1279 => {
            return Some(3188);
        }
        _ => None,
    }
}

// split-helper 33/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part32(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(1281);
        }
        1281 => {
            return Some(if ((4_i64.wrapping_mul((l.v532 as i64))) == -4_i64) { 1282 } else { 1283 });
        }
        1282 => {
            l.v534 = 0_i64;
            l.v535 = (0_i64 as u64);
            return Some(1287);
        }
        1283 => {
            l.v534 = sub_308640(&[((4_i64.wrapping_mul((l.v532 as i64))).wrapping_add(4_i64)), 4_i64]);
            return Some(if (l.v534 == 0_i64) { 1284 } else { 1286 });
        }
        1284 => {
            return Some(3139);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            l.v535 = (((l.v532 as i64).wrapping_add(1_i64)) as u64);
            return Some(1287);
        }
        1287 => {
            let _ = (l.v534, (l.v98 as i64));
            let _ = (l.v1235, (l.v535 as i64));
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v534);
            let _ = ((l.v1235.wrapping_add(16_i64)), 1_i64);
            l.v537 = (((4_i64.wrapping_mul(l.v530)).wrapping_sub(8_i64)) as u64);
            l.v536 = 1_i64;
            return Some(1288);
        }
        1288 => {
            return Some(if ((l.v537 as i64) != -4_i64) { 1289 } else { 1295 });
        }
        1289 => {
            l.v98 = ((l.v531.wrapping_add(l.v536)) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v98 as i64)) { 1290 } else { 1292 });
        }
        1290 => {
            return Some(765);
        }
        1291 => {
            return Some(1292);
        }
        1292 => {
            return Some(if (l.v536 == l.v1235) { 1293 } else { 1294 });
        }
        1293 => {
            let _ = sub_1925a0(&[l.v1235, l.v536, ({ let _ = (((l.v537 as i64).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)); ({ let _ = 4_i64; 4_i64 }) })]);
            l.v534 = (l.v1235.wrapping_add(8_i64));
            return Some(1294);
        }
        1294 => {
            let _ = ((l.v534.wrapping_add(0_i64)), (l.v98 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v536);
            l.v537 = ((l.v537 as i64).wrapping_sub(4_i64) as u64);
            return Some(1288);
        }
        1295 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), l.v1235);
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            return Some(1296);
        }
        1296 => {
            return Some(if ((l.v506.wrapping_add(112_i64)) == 1_i64) { 1297 } else { 1351 });
        }
        1297 => {
            l.v538 = ((l.v506.wrapping_add(116_i64)) as u64);
            return Some(if ((l.v1313 as i64) <= (l.v538 as i64)) { 1298 } else { 1299 });
        }
        1298 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1299);
        }
        1299 => {
            return Some(if (l.v1266 <= (l.v538 as i64)) { 1300 } else { 1301 });
        }
        1300 => {
            let _ = sub_172658(&[(l.v538 as i64), l.v1266, 0_i64]);
            return Some(1301);
        }
        1301 => {
            l.v157 = ((((((l.v157 as i64) >> 32) << 32) | ((l.v1265 as u32) as i64))) as u64);
            l.v539 = (80_i64.wrapping_mul((l.v538 as i64)));
            l.v1183 = 0_i64;
            return Some(if ((l.v1265.wrapping_add(((80_i64.wrapping_mul((l.v538 as i64))).wrapping_add(48_i64)))) != 0_i64) { 1302 } else { 1349 });
        }
        1302 => {
            l.v1197 = ((((((l.v1197 as i64) >> 32) << 32) | (((l.v1265.wrapping_add((l.v539.wrapping_add(52_i64)))) as u32) as i64))) as u64);
            l.v1190 = (l.v1265.wrapping_add(l.v539));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v1265.wrapping_add((l.v539.wrapping_add(16_i64)))));
            return Some(if (((l.v1198 as i64).wrapping_add(0_i64)) != 0_i64) { 1303 } else { 1307 });
        }
        1303 => {
            l.v540 = (l.v1190.wrapping_add(1_i64));
            l.v533 = ((4_i64.wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))) as u64);
            l.v1212 = sub_308640(&[(4_i64.wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))), 4_i64]);
            return Some(if (l.v1212 == 0_i64) { 1304 } else { 1306 });
        }
        1304 => {
            return Some(3139);
        }
        1305 => {
            return Some(1306);
        }
        1306 => {
            let _ = memcpy(&[l.v1212, l.v540, (l.v533 as i64)]);
            return Some(1308);
        }
        1307 => {
            l.v1212 = 0_i64;
            return Some(1308);
        }
        1308 => {
            return Some(if ((l.v506.wrapping_add(152_i64)) == 1_i64) { 1309 } else { 1315 });
        }
        1309 => {
            return Some(if ((l.v1319 as i64) <= (l.v506.wrapping_add(156_i64))) { 1310 } else { 1312 });
        }
        1310 => {
            return Some(1737);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            l.v549 = ((l.v1190.wrapping_add(13_i64)) as u64);
            l.v550 = ((l.v1272 as i64) as u64);
            return Some(if ((l.v1272 as i64) <= (l.v549 as i64)) { 1313 } else { 1314 });
        }
        1313 => {
            let _ = sub_172658(&[(l.v549 as i64), (l.v1272 as i64), 0_i64]);
            return Some(1314);
        }
        1314 => {
            l.v551 = l.v1271;
            l.v551 = (((((l.v551 as i64) >> 8) << 8) | ((((if ((l.v1271.wrapping_add(((368_i64.wrapping_mul((l.v549 as i64))).wrapping_add(184_i64)))) == -1_i64) { 1_i64 } else { 0_i64 }) ^ 3_i64) as u8) as i64)));
            return Some(1316);
        }
        1315 => {
            l.v551 = l.v1190;
            l.v549 = ((l.v1190.wrapping_add(13_i64)) as u64);
            l.v550 = ((l.v1272 as i64) as u64);
            l.v551 = (((((l.v551 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(1316);
        }
        1316 => {
            l.v1199 = l.v551;
            return Some(if ((l.v550 as i64) <= (l.v549 as i64)) { 1317 } else { 1318 });
        }
        1317 => {
            let _ = sub_172658(&[(l.v549 as i64), (l.v550 as i64), 0_i64]);
            return Some(1318);
        }
        1318 => {
            return Some(if ((l.v1271.wrapping_add(((368_i64.wrapping_mul((l.v549 as i64))).wrapping_add(344_i64)))) != 0_i64) { 1319 } else { 1347 });
        }
        1319 => {
            l.v1187 = (l.v1190.wrapping_add(5_i64));
            return Some(if (l.v1187 != 0_i64) { 1320 } else { 1332 });
        }
        _ => None,
    }
}

// split-helper 34/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part33(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            l.v552 = (l.v1190.wrapping_add(4_i64));
            l.v1213 = (24_i64.wrapping_mul(l.v1187));
            l.v1183 = sub_308640(&[(24_i64.wrapping_mul(l.v1187)), 8_i64]);
            return Some(if (l.v1183 == 0_i64) { 1321 } else { 1324 });
        }
        1321 => {
            let _ = sub_16c973(&[8_i64, l.v1213]);
            return Some(1322);
        }
        1322 => {
            let _ = sub_16c973(&[4_i64, (l.v98 as i64)]);
            return Some(1323);
        }
        1323 => {
            let _ = sub_172658(&[0_i64, (l.v1206.wrapping_add(0_i64)), 0_i64]);
            return Some(1324);
        }
        1324 => {
            l.v553 = 0_i64;
            l.m = l.v1187;
            return Some(1325);
        }
        1325 => {
            return Some(if (l.m != 0_i64) { 1326 } else { 1331 });
        }
        1326 => {
            return Some(if (l.v1213 == l.v553) { 1328 } else { 1330 });
        }
        1327 => {
            l.m = (l.m as i64).wrapping_sub(1_i64) as i64;
            return Some(1325);
        }
        1328 => {
            return Some(1331);
        }
        1329 => {
            return Some(1330);
        }
        1330 => {
            let _ = sub_30da80(&[l.v1235, (l.v552.wrapping_add(8_i64)), (l.v552.wrapping_add(16_i64))]);
            let _ = ((l.v1183.wrapping_add((l.v553.wrapping_add(16_i64)))), (l.v1235.wrapping_add(16_i64)));
            let _ = ((l.v1183.wrapping_add(l.v553)), _mm_loadu_si128(&[l.v1235]));
            l.v553 = (l.v553 as i64).wrapping_add(24_i64);
            l.v552 = (l.v552 as i64).wrapping_add(24_i64);
            return Some(1325);
        }
        1331 => {
            return Some(1333);
        }
        1332 => {
            l.v1183 = 0_i64;
            return Some(1333);
        }
        1333 => {
            return Some(if ((l.v506.wrapping_add(80_i64)) == -1_i64) { 1334 } else { 1338 });
        }
        1334 => {
            l.v543 = (l.v1190.wrapping_add(9_i64));
            return Some(if (l.v543 != 0_i64) { 1335 } else { 1337 });
        }
        1335 => {
            l.v555 = (l.v1190.wrapping_add(8_i64));
            return Some(1340);
        }
        1336 => {
            return Some(1337);
        }
        1337 => {
            return Some(1346);
        }
        1338 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v543 = (l.v506.wrapping_add(96_i64));
            return Some(if (l.v543 != 0_i64) { 1339 } else { 1345 });
        }
        1339 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v555 = (l.v506.wrapping_add(88_i64));
            return Some(1340);
        }
        1340 => {
            l.v98 = ((4_i64.wrapping_mul(l.v543)) as u64);
            l.v556 = sub_308640(&[(4_i64.wrapping_mul(l.v543)), 4_i64]);
            return Some(if (l.v556 == 0_i64) { 1341 } else { 1343 });
        }
        1341 => {
            return Some(1322);
        }
        1342 => {
            return Some(1343);
        }
        1343 => {
            l.v557 = l.v556;
            let _ = memcpy(&[l.v556, l.v555, (4_i64.wrapping_mul(l.v543))]);
            l.v544 = l.v557;
            l.v98 = (l.v1255 as u64);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            let _ = (0_i64, l.v1212);
            l.v542 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v157 = ((((((l.v157 as i64) >> 32) << 32) | (((l.v1197 as i64) as u32) as i64))) as u64);
            l.v525 = l.v1199;
            l.v541 = 1_i64;
            l.v545 = l.v1187;
            return Some(1359);
        }
        1344 => {
            return Some(1345);
        }
        1345 => {
            return Some(1346);
        }
        1346 => {
            l.v543 = 0_i64;
            l.v98 = (l.v1255 as u64);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            let _ = (0_i64, l.v1212);
            l.v542 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v157 = ((((((l.v157 as i64) >> 32) << 32) | (((l.v1197 as i64) as u32) as i64))) as u64);
            l.v525 = l.v1199;
            l.v541 = 1_i64;
            l.v545 = l.v1187;
            return Some(1348);
        }
        1347 => {
            l.v543 = 0_i64;
            l.v545 = 0_i64;
            l.v98 = (l.v1255 as u64);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            let _ = (0_i64, l.v1212);
            l.v542 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v157 = ((((((l.v157 as i64) >> 32) << 32) | (((l.v1197 as i64) as u32) as i64))) as u64);
            l.v525 = l.v1199;
            l.v541 = 1_i64;
            return Some(1348);
        }
        1348 => {
            l.v544 = 4_i64;
            return Some(1350);
        }
        1349 => {
            l.v525 = (((((l.v525 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (0_i64, 4_i64);
            l.v541 = 0_i64;
            l.v542 = 0_i64;
            l.v543 = 0_i64;
            l.v544 = 4_i64;
            l.v545 = 0_i64;
            l.v98 = (l.v1255 as u64);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            return Some(1350);
        }
        1350 => {
            return Some(1358);
        }
        1351 => {
            l.v1183 = 0_i64;
            return Some(if ((l.v506.wrapping_add(104_i64)) == 1_i64) { 1352 } else { 1356 });
        }
        1352 => {
            return Some(if ((l.v1307 as i64) <= (l.v506.wrapping_add(108_i64))) { 1353 } else { 1355 });
        }
        1353 => {
            return Some(3140);
        }
        1354 => {
            return Some(1355);
        }
        1355 => {
            l.v525 = (((((l.v525 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            l.v541 = 0_i64;
            l.v542 = 0_i64;
            l.v543 = 0_i64;
            l.v544 = 4_i64;
            l.v545 = 0_i64;
            return Some(1357);
        }
        1356 => {
            l.v541 = 0_i64;
            l.v542 = 0_i64;
            l.v543 = 0_i64;
            l.v544 = 4_i64;
            l.v545 = 0_i64;
            l.v525 = 0_i64;
            return Some(1357);
        }
        1357 => {
            l.v98 = (l.v1255 as u64);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            let _ = (0_i64, 4_i64);
            return Some(1358);
        }
        1358 => {
            return Some(1359);
        }
        1359 => {
            l.v558 = ((l.v506.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v558 as i64) == 1_i64) { 1360 } else { 1364 });
        }
        _ => None,
    }
}

// split-helper 35/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part34(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            l.v1215 = (l.v506.wrapping_add(156_i64));
            return Some(if ((l.v1319 as i64) <= l.v1215) { 1361 } else { 1363 });
        }
        1361 => {
            return Some(1737);
        }
        1362 => {
            return Some(1363);
        }
        1363 => {
            return Some(1364);
        }
        1364 => {
            l.v559 = (l.v1270 as i64);
            return Some(if ((l.v1270 as i64) == (l.v1268.wrapping_add(1_i64))) { 1365 } else { 1366 });
        }
        1365 => {
            l.v1212 = 0_i64;
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v542);
            l.v1197 = ((((((l.v1197 as i64) >> 32) << 32) | (((l.v157 as i64) as u32) as i64))) as u64);
            l.v1199 = l.v525;
            l.v1213 = l.v541;
            l.v1187 = l.v545;
            l.v1191 = l.v544;
            let _ = sub_193be0(&[(l.v1268.wrapping_add(1_i64))]);
            l.v544 = l.v1191;
            l.v545 = l.v1187;
            l.v541 = (((((l.v541 as i64) >> 32) << 32) | ((l.v1213 as u32) as i64)));
            l.v525 = (((((l.v525 as i64) >> 8) << 8) | ((l.v1199 as u8) as i64)));
            l.v157 = ((((((l.v157 as i64) >> 32) << 32) | (((l.v1197 as i64) as u32) as i64))) as u64);
            l.v542 = ((l.v1198 as i64).wrapping_add(0_i64));
            let _ = (0_i64, l.v1212);
            l.v548 = ((_mm_load_si128(&[l.v1209]).wrapping_add(0_i64)) as u64);
            l.v547 = (_mm_load_si128(&[(l.v1207 as i64)]) as i128);
            l.v546 = (_mm_load_si128(&[l.v1206]) as i128);
            return Some(1366);
        }
        1366 => {
            l.v560 = l.v1269;
            l.v561 = (208_i64.wrapping_mul(l.v559));
            let _ = ((l.v1269.wrapping_add(l.v561)), (l.v546 as i64));
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(16_i64)))), (l.v547 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(32_i64)))), (l.v548 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(56_i64)))), l.v541);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(60_i64)))), (l.v157 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(64_i64)))), (l.v558 as i64));
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(68_i64)))), l.v1215);
            l.v562 = ((l.v1204 as i64) as u64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(72_i64)))), (l.v1204 as i64));
            let _ = (0_i64, l.v1195);
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(80_i64)))), l.v1195);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(88_i64)))), (l.v562 as i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(96_i64)))), (l.v1216.wrapping_add(0_i64)));
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(104_i64)))), ((l.v1217 as i64).wrapping_add(0_i64)));
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(112_i64)))), l.v536);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(120_i64)))), l.v542);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(136_i64)))), l.v542);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(144_i64)))), l.v543);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(152_i64)))), l.v544);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(160_i64)))), l.v543);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(168_i64)))), l.v545);
            l.v157 = (l.v1183 as u64);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(176_i64)))), l.v1183);
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(184_i64)))), l.v545);
            let _ = ((l.v560.wrapping_add((l.v561.wrapping_add(192_i64)))), l.v525);
            let _ = ((l.v1270 as i64), (l.v559.wrapping_add(1_i64)));
            l.v506 = (l.v506 as i64).wrapping_add(264_i64);
            l.v507 = l.v1208;
            return Some(if (l.v506 != l.v1208) { 1236 } else { 1367 });
        }
        1367 => {
            return Some(1368);
        }
        1368 => {
            l.v6 = ((l.v1270 as i64) as u64);
            return Some(if ((l.v1270 as i64) != 0_i64) { 1369 } else { 1399 });
        }
        1369 => {
            l.n = (0_i64 as u64);
            return Some(1370);
        }
        1370 => {
            return Some(if ((l.n as i64) != (l.v6 as i64)) { 1371 } else { 1398 });
        }
        1371 => {
            let _ = (0_i64, (l.v1270 as i64));
            return Some(if ((l.n as i64) >= (l.v1270 as i64)) { 1373 } else { 1375 });
        }
        1372 => {
            l.n = (l.n as i64).wrapping_add(1_i64) as u64;
            return Some(1370);
        }
        1373 => {
            return Some(853);
        }
        1374 => {
            return Some(1375);
        }
        1375 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v563 = (l.v1269.wrapping_add(((208_i64.wrapping_mul((l.n as i64))).wrapping_add(112_i64))));
            return Some(if (l.v563 != 0_i64) { 1376 } else { 1397 });
        }
        1376 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v98 = ((l.v1269.wrapping_add(((208_i64.wrapping_mul((l.n as i64))).wrapping_add(104_i64)))) as u64);
            l.v564 = ((4_i64.wrapping_mul(l.v563)) as u64);
            l.v565 = sub_308640(&[(l.v564 as i64), 4_i64]);
            return Some(if (l.v565 == 0_i64) { 1377 } else { 1379 });
        }
        1377 => {
            return Some(1736);
        }
        1378 => {
            return Some(1379);
        }
        1379 => {
            l.v566 = l.v565;
            let _ = memcpy(&[l.v565, (l.v98 as i64), (l.v564 as i64)]);
            l.v567 = l.v566;
            return Some(if ((((l.v564 as i64).wrapping_sub(4_i64)) & 4_i64) == 0_i64) { 1380 } else { 1383 });
        }
        1380 => {
            l.v567 = (l.v566.wrapping_add(1_i64));
            l.v568 = (l.v566 as u64);
            return Some(if ((l.v1270 as i64) > (l.v568 as i64)) { 1381 } else { 1382 });
        }
        1381 => {
            l.v569 = l.v1269;
            l.v570 = (208_i64.wrapping_mul((l.v568 as i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v1269.wrapping_add((l.v570.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v569.wrapping_add((l.v570.wrapping_add(52_i64)))), (l.n as i64));
            return Some(1382);
        }
        1382 => {
            return Some(1383);
        }
        1383 => {
            return Some(if ((l.v564 as i64) != 4_i64) { 1384 } else { 1396 });
        }
        1384 => {
            return Some(1385);
        }
        1385 => {
            l.v571 = (l.v567 as u64);
            return Some(if ((l.v1270 as i64) <= (l.v571 as i64)) { 1386 } else { 1390 });
        }
        1386 => {
            l.v574 = ((l.v567.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v1270 as i64) > (l.v574 as i64)) { 1387 } else { 1389 });
        }
        1387 => {
            return Some(1388);
        }
        1388 => {
            l.v575 = l.v1269;
            l.v576 = (208_i64.wrapping_mul((l.v574 as i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v1269.wrapping_add((l.v576.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v575.wrapping_add((l.v576.wrapping_add(52_i64)))), (l.n as i64));
            return Some(1389);
        }
        1389 => {
            return Some(1394);
        }
        1390 => {
            l.v572 = l.v1269;
            l.v573 = (208_i64.wrapping_mul((l.v571 as i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v1269.wrapping_add((l.v573.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v572.wrapping_add((l.v573.wrapping_add(52_i64)))), (l.n as i64));
            l.v574 = ((l.v567.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v1270 as i64) > (l.v574 as i64)) { 1391 } else { 1393 });
        }
        1391 => {
            return Some(1388);
        }
        1392 => {
            return Some(1393);
        }
        1393 => {
            return Some(1394);
        }
        1394 => {
            l.v567 = (l.v567 as i64).wrapping_add(2_i64);
            return Some(if (l.v567 != (l.v566.wrapping_add(({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v564 as i64).wrapping_div(_d) } })))) { 1385 } else { 1395 });
        }
        1395 => {
            return Some(1396);
        }
        1396 => {
            let _ = free(&[l.v566]);
            return Some(1397);
        }
        1397 => {
            return Some(1370);
        }
        1398 => {
            return Some(1399);
        }
        1399 => {
            l.v577 = l.v1318;
            let _ = ((l.v1206.wrapping_add(0_i64)), (l.v1318.wrapping_add((112_i64.wrapping_mul((l.v1319 as i64))))));
            l.v1208 = l.v1255;
            let _ = ((l.v1209.wrapping_add(0_i64)), 288230376151711743_i64);
            return Some(if (l.v1318 != (l.v1206.wrapping_add(0_i64))) { 1400 } else { 1657 });
        }
        _ => None,
    }
}

// split-helper 36/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part35(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(1401);
        }
        1401 => {
            return Some(if (2_i64 != 0_i64) { 1402 } else { 1652 });
        }
        1402 => {
            l.v1184 = (l.v577.wrapping_add(6_i64));
            return Some(if (l.v1184 != 0_i64) { 1403 } else { 1444 });
        }
        1403 => {
            l.v578 = (l.v577.wrapping_add(5_i64));
            l.v579 = (l.v578 as u64);
            return Some(if ((l.v1315 as i64) <= (l.v579 as i64)) { 1404 } else { 1406 });
        }
        1404 => {
            return Some(1421);
        }
        1405 => {
            return Some(1406);
        }
        1406 => {
            l.v580 = ((((4_i64.wrapping_mul(l.v1184)).wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))) as u64);
            return Some(if ((l.v580 as i64) < 4_i64) { 1407 } else { 1408 });
        }
        1407 => {
            l.v580 = (3_i64 as u64);
            return Some(1408);
        }
        1408 => {
            l.v533 = (((4_i64.wrapping_mul((l.v580 as i64))).wrapping_add(4_i64)) as u64);
            return Some(if ((l.v533 as i64) > 9223372036854775804_i64) { 1409 } else { 1411 });
        }
        1409 => {
            return Some(3188);
        }
        1410 => {
            return Some(1411);
        }
        1411 => {
            return Some(if ((4_i64.wrapping_mul((l.v580 as i64))) == -4_i64) { 1412 } else { 1413 });
        }
        1412 => {
            l.v581 = 0_i64;
            l.v582 = (0_i64 as u64);
            return Some(1417);
        }
        1413 => {
            l.v581 = sub_308640(&[((4_i64.wrapping_mul((l.v580 as i64))).wrapping_add(4_i64)), 4_i64]);
            return Some(if (l.v581 == 0_i64) { 1414 } else { 1416 });
        }
        1414 => {
            return Some(3139);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            l.v582 = (((l.v580 as i64).wrapping_add(1_i64)) as u64);
            return Some(1417);
        }
        1417 => {
            let _ = (l.v581, (l.v579 as i64));
            let _ = (l.v1235, (l.v582 as i64));
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v581);
            let _ = ((l.v1235.wrapping_add(16_i64)), 1_i64);
            l.v584 = (((4_i64.wrapping_mul(l.v1184)).wrapping_sub(8_i64)) as u64);
            l.v583 = (1_i64 as u64);
            return Some(1418);
        }
        1418 => {
            return Some(if ((l.v584 as i64) != -4_i64) { 1419 } else { 1425 });
        }
        1419 => {
            l.v585 = ((l.v578.wrapping_add((l.v583 as i64))) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v585 as i64)) { 1420 } else { 1422 });
        }
        1420 => {
            return Some(1421);
        }
        1421 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1422);
        }
        1422 => {
            return Some(if ((l.v583 as i64) == l.v1235) { 1423 } else { 1424 });
        }
        1423 => {
            let _ = sub_1925a0(&[l.v1235, (l.v583 as i64), ({ let _ = (((l.v584 as i64).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)); ({ let _ = 4_i64; 4_i64 }) })]);
            l.v581 = (l.v1235.wrapping_add(8_i64));
            return Some(1424);
        }
        1424 => {
            let _ = ((l.v581.wrapping_add(0_i64)), (l.v585 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v583 as i64));
            l.v584 = ((l.v584 as i64).wrapping_sub(4_i64) as u64);
            return Some(1418);
        }
        1425 => {
            l.v1195 = l.v1235;
            l.v586 = (l.v1235.wrapping_add(8_i64));
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            return Some(if (((l.v583 as i64) & 1_i64) != 0_i64) { 1426 } else { 1431 });
        }
        1426 => {
            l.v586 = (((l.v1207 as i64).wrapping_add(0_i64)).wrapping_add(4_i64));
            l.v157 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v1270 as i64) > (l.v157 as i64)) { 1427 } else { 1430 });
        }
        1427 => {
            l.v157 = ((l.v157 as i64).wrapping_mul(208_i64) as u64);
            return Some(if ((l.v1269.wrapping_add(((l.v157 as i64).wrapping_add(56_i64)))) == 0_i64) { 1428 } else { 1429 });
        }
        1428 => {
            let _ = (((l.v157 as i64).wrapping_add((l.v1269.wrapping_add(192_i64)))), 4_i64);
            return Some(1429);
        }
        1429 => {
            return Some(1430);
        }
        1430 => {
            return Some(1431);
        }
        1431 => {
            return Some(if ((l.v583 as i64) != 1_i64) { 1432 } else { 1443 });
        }
        1432 => {
            l.v587 = (((l.v1207 as i64).wrapping_add(0_i64)).wrapping_add((4_i64.wrapping_mul((l.v583 as i64)))));
            return Some(1433);
        }
        1433 => {
            l.v588 = (l.v586 as u64);
            return Some(if ((l.v1270 as i64) > (l.v588 as i64)) { 1434 } else { 1437 });
        }
        1434 => {
            l.v157 = (l.v1269 as u64);
            l.v589 = (208_i64.wrapping_mul((l.v588 as i64)));
            return Some(if ((l.v1269.wrapping_add((l.v589.wrapping_add(56_i64)))) == 0_i64) { 1435 } else { 1436 });
        }
        1435 => {
            l.v157 = ((l.v589.wrapping_add(l.v1269)) as u64);
            let _ = ((l.v589.wrapping_add((l.v1269.wrapping_add(192_i64)))), 4_i64);
            return Some(1436);
        }
        1436 => {
            return Some(1437);
        }
        1437 => {
            let _ = (0_i64, (l.v586.wrapping_add(1_i64)));
            return Some(if ((l.v1270 as i64) > 0_i64) { 1438 } else { 1441 });
        }
        1438 => {
            l.v157 = (l.v1269 as u64);
            let _ = (0_i64, 208_i64);
            return Some(if ((l.v1269.wrapping_add((0_i64.wrapping_add(56_i64)))) == 0_i64) { 1439 } else { 1440 });
        }
        1439 => {
            l.v157 = ((0_i64.wrapping_add(l.v1269)) as u64);
            let _ = ((0_i64.wrapping_add((l.v1269.wrapping_add(192_i64)))), 4_i64);
            return Some(1440);
        }
        _ => None,
    }
}

// split-helper 37/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part36(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            return Some(1441);
        }
        1441 => {
            l.v586 = (l.v586 as i64).wrapping_add(2_i64);
            return Some(if (l.v586 != l.v587) { 1433 } else { 1442 });
        }
        1442 => {
            return Some(1443);
        }
        1443 => {
            return Some(1445);
        }
        1444 => {
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), 4_i64);
            l.v583 = (0_i64 as u64);
            l.v1195 = 0_i64;
            return Some(1445);
        }
        1445 => {
            return Some(if ((l.v577.wrapping_add(20_i64)) != 1_i64) { 1446 } else { 1448 });
        }
        1446 => {
            return Some(1481);
        }
        1447 => {
            return Some(1448);
        }
        1448 => {
            l.v590 = ((l.v577.wrapping_add(21_i64)) as u64);
            return Some(if (((l.v1301 as i64).wrapping_add(1_i64)) <= (l.v590 as i64)) { 1449 } else { 1450 });
        }
        1449 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1450);
        }
        1450 => {
            l.v591 = (272_i64.wrapping_mul((l.v590 as i64)));
            l.v592 = ((l.v1301 as i64).wrapping_add(l.v591));
            return Some(if (((l.v1301 as i64).wrapping_add((l.v591.wrapping_add(168_i64)))) == 2_i64) { 1451 } else { 1516 });
        }
        1451 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, ((l.v1301 as i64).wrapping_add(l.v591))]);
            return Some(if (l.v1235 != 0_i64) { 1452 } else { 1480 });
        }
        1452 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v593 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v593 == 0_i64) { 1453 } else { 1454 });
        }
        1453 => {
            l.v593 = 64_i64;
            return Some(1454);
        }
        1454 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 1455 } else { 1456 });
        }
        1455 => {
            l.v593 = 64_i64;
            return Some(1456);
        }
        1456 => {
            return Some(if (l.v592 == 1_i64) { 1457 } else { 1458 });
        }
        1457 => {
            l.v594 = ((l.v592.wrapping_add(8_i64)) as u64);
            return Some(1459);
        }
        1458 => {
            l.v594 = (0_i64 as u64);
            return Some(1459);
        }
        1459 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 1460 } else { 1461 });
        }
        1460 => {
            l.v157 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(1462);
        }
        1461 => {
            l.v157 = (0_i64 as u64);
            return Some(1462);
        }
        1462 => {
            l.v598 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v598 as i64)) { 1463 } else { 1465 });
        }
        1463 => {
            return Some(1529);
        }
        1464 => {
            return Some(1465);
        }
        1465 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v599 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            let _ = (0_i64, ((l.v599 as i64).wrapping_add((l.v157 as i64))));
            return Some(if ((l.v1202 as i64) <= (l.v598 as i64)) { 1466 } else { 1467 });
        }
        1466 => {
            l.v601 = (0_i64 != 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(1468);
        }
        1467 => {
            l.v600 = (3_i64.wrapping_mul((l.v598 as i64)));
            let _ = (0_i64, (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v598 as i64))).wrapping_add(1_i64)))));
            l.v601 = ((if (0_i64 > (l.v1201.wrapping_add((l.v600.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1468);
        }
        1468 => {
            l.v606 = ((0_i64.wrapping_add((l.v157 as i64))) as u64);
            return Some(if ((l.v601 as i64) != 0_i64) { 1469 } else { 1470 });
        }
        1469 => {
            l.v606 = (0_i64 as u64);
            return Some(1470);
        }
        1470 => {
            return Some(if (0_i64 < (l.v157 as i64)) { 1471 } else { 1472 });
        }
        1471 => {
            l.v606 = (0_i64 as u64);
            return Some(1472);
        }
        1472 => {
            return Some(if (0_i64 == 0_i64) { 1473 } else { 1474 });
        }
        1473 => {
            l.v606 = (0_i64 as u64);
            return Some(1474);
        }
        1474 => {
            return Some(if ((l.v606 as i64) != 0_i64) { 1475 } else { 1479 });
        }
        1475 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v157 = (((l.v594 as i64).wrapping_add(((l.v593.wrapping_mul(((l.v592.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(64_i64)))) as u64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = (0_i64, ((l.v593.wrapping_mul(((l.v592.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(64_i64)));
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v157 as i64) >= (l.v594 as i64)) && ((l.v157 as i64) <= (l.v599 as i64))) { 1476 } else { 1478 });
        }
        1476 => {
            l.v607 = (((l.v594 as i64).wrapping_add((l.v606 as i64))) as u64);
            l.v1215 = -1_i64;
            return Some(1598);
        }
        1477 => {
            return Some(1478);
        }
        1478 => {
            return Some(1479);
        }
        1479 => {
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part37(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            return Some(1481);
        }
        1481 => {
            l.v616 = (((l.v583 as i64).wrapping_shl((6_i64 as u32))) as u64);
            return Some(if ((((l.v583 as i64).wrapping_shl((6_i64 as u32))) > 9223372036854775792_i64) || ((l.v583 as i64) > (l.v1209.wrapping_add(0_i64)))) { 1482 } else { 1484 });
        }
        1482 => {
            return Some(3188);
        }
        1483 => {
            return Some(1484);
        }
        1484 => {
            return Some(if ((l.v616 as i64) != 0_i64) { 1485 } else { 1489 });
        }
        1485 => {
            l.v617 = sub_308640(&[({ let _ = ((l.v583 as i64).wrapping_shl((6_i64 as u32))); 16_i64 })]);
            l.v98 = ((l.v583 as i64) as u64);
            return Some(if (l.v617 == 0_i64) { 1486 } else { 1488 });
        }
        1486 => {
            return Some(1619);
        }
        1487 => {
            return Some(1488);
        }
        1488 => {
            return Some(1490);
        }
        1489 => {
            l.v617 = 16_i64;
            l.v98 = (0_i64 as u64);
            return Some(1490);
        }
        1490 => {
            return Some(if ((l.v583 as i64) >= 2_i64) { 1491 } else { 1512 });
        }
        1491 => {
            l.v157 = (((l.v583 as i64).wrapping_sub(1_i64)) as u64);
            let _ = (0_i64, ((l.v583 as i64).wrapping_sub(2_i64)));
            l.v618 = (((l.v583 as i64).wrapping_sub(1_i64)) & 3_i64);
            l.v619 = l.v617;
            return Some(if (((l.v583 as i64).wrapping_sub(2_i64)) < 3_i64) { 1492 } else { 1494 });
        }
        1492 => {
            return Some(1498);
        }
        1493 => {
            return Some(1494);
        }
        1494 => {
            l.v157 = (((l.v157 as i64) & -4_i64) as u64);
            l.v619 = l.v617;
            return Some(1495);
        }
        1495 => {
            l.v620 = (_mm_load_si128(&[(0_i64.wrapping_add(12_i64))]) as i128);
            let _ = ((l.v619.wrapping_add(3_i64)), (l.v620 as i64));
            l.v621 = (_mm_load_si128(&[(0_i64.wrapping_add(8_i64))]) as i128);
            let _ = ((l.v619.wrapping_add(2_i64)), (l.v621 as i64));
            l.v622 = (_mm_load_si128(&[(0_i64.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v619.wrapping_add(1_i64)), (l.v622 as i64));
            let _ = (l.v619, 0_i64);
            let _ = ((l.v619.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v619.wrapping_add(5_i64)), (l.v622 as i64));
            let _ = ((l.v619.wrapping_add(6_i64)), (l.v621 as i64));
            let _ = ((l.v619.wrapping_add(7_i64)), (l.v620 as i64));
            let _ = ((l.v619.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v619.wrapping_add(9_i64)), (l.v622 as i64));
            let _ = ((l.v619.wrapping_add(10_i64)), (l.v621 as i64));
            let _ = ((l.v619.wrapping_add(11_i64)), (l.v620 as i64));
            let _ = ((l.v619.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v619.wrapping_add(13_i64)), (l.v622 as i64));
            let _ = ((l.v619.wrapping_add(14_i64)), (l.v621 as i64));
            let _ = ((l.v619.wrapping_add(15_i64)), (l.v620 as i64));
            l.v619 = (l.v619 as i64).wrapping_add(16_i64);
            l.v157 = ((l.v157 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v157 as i64) != 0_i64) { 1495 } else { 1496 });
        }
        1496 => {
            return Some(if ((((l.v583 as i64).wrapping_sub(1_i64)) & 3_i64) != 0_i64) { 1497 } else { 1501 });
        }
        1497 => {
            return Some(1498);
        }
        1498 => {
            return Some(1499);
        }
        1499 => {
            let _ = ((l.v619.wrapping_add(3_i64)), (0_i64.wrapping_add(12_i64)));
            let _ = ((l.v619.wrapping_add(2_i64)), (0_i64.wrapping_add(8_i64)));
            let _ = ((l.v619.wrapping_add(1_i64)), (0_i64.wrapping_add(4_i64)));
            let _ = (l.v619, _mm_load_si128(&[0_i64]));
            l.v619 = (l.v619 as i64).wrapping_add(4_i64);
            l.v618 = (l.v618 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v618 != 0_i64) { 1499 } else { 1500 });
        }
        1500 => {
            return Some(1501);
        }
        1501 => {
            return Some(1502);
        }
        1502 => {
            let _ = ((l.v619.wrapping_add(3_i64)), (0_i64.wrapping_add(12_i64)));
            let _ = ((l.v619.wrapping_add(2_i64)), (0_i64.wrapping_add(8_i64)));
            let _ = ((l.v619.wrapping_add(1_i64)), (0_i64.wrapping_add(4_i64)));
            let _ = (l.v619, _mm_load_si128(&[0_i64]));
            l.v623 = (l.v583 as i64);
            l.v624 = (l.v1280 as i64);
            return Some(if ((l.v1280 as i64) != l.v1278) { 1503 } else { 1509 });
        }
        1503 => {
            return Some(1504);
        }
        1504 => {
            l.v577 = (l.v577 as i64).wrapping_add(14_i64);
            l.v625 = l.v1279;
            l.v626 = (112_i64.wrapping_mul(l.v624));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v1279.wrapping_add((l.v626.wrapping_add(48_i64)))), (0_i64.wrapping_add(12_i64)));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(32_i64)))), (0_i64.wrapping_add(8_i64)));
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(16_i64)))), (0_i64.wrapping_add(4_i64)));
            let _ = ((l.v625.wrapping_add(l.v626)), _mm_load_si128(&[0_i64]));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(64_i64)))), l.v1195);
            l.v157 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(72_i64)))), ((l.v1207 as i64).wrapping_add(0_i64)));
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(80_i64)))), (l.v583 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(88_i64)))), (l.v98 as i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(96_i64)))), l.v617);
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v625.wrapping_add((l.v626.wrapping_add(104_i64)))), l.v623);
            l.v6 = ((l.v624.wrapping_add(1_i64)) as u64);
            let _ = ((l.v1280 as i64), (l.v6 as i64));
            return Some(if (l.v577 == (l.v1206.wrapping_add(0_i64))) { 1505 } else { 1507 });
        }
        1505 => {
            return Some(1658);
        }
        1506 => {
            return Some(1507);
        }
        1507 => {
            return Some(1401);
        }
        1508 => {
            return Some(1509);
        }
        1509 => {
            return Some(1510);
        }
        1510 => {
            let _ = sub_193c50(&[l.v1278, 0_i64, (l.v157 as i64)]);
            return Some(1504);
        }
        1511 => {
            return Some(1512);
        }
        1512 => {
            l.v619 = l.v617;
            return Some(if (l.v1184 != 0_i64) { 1513 } else { 1515 });
        }
        1513 => {
            return Some(1502);
        }
        1514 => {
            return Some(1515);
        }
        1515 => {
            return Some(1650);
        }
        1516 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, ((l.v1301 as i64).wrapping_add(l.v591))]);
            return Some(if (l.v1235 != 0_i64) { 1517 } else { 1546 });
        }
        1517 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v595 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v595 == 0_i64) { 1518 } else { 1519 });
        }
        1518 => {
            l.v595 = 0_i64;
            return Some(1519);
        }
        1519 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 1520 } else { 1521 });
        }
        _ => None,
    }
}

// split-helper 39/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part38(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            l.v595 = 0_i64;
            return Some(1521);
        }
        1521 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), l.v595);
            return Some(if (l.v592 == 1_i64) { 1522 } else { 1523 });
        }
        1522 => {
            l.v596 = ((l.v592.wrapping_add(8_i64)) as u64);
            return Some(1524);
        }
        1523 => {
            l.v596 = (0_i64 as u64);
            return Some(1524);
        }
        1524 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 1525 } else { 1526 });
        }
        1525 => {
            l.v157 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(1527);
        }
        1526 => {
            l.v157 = (0_i64 as u64);
            return Some(1527);
        }
        1527 => {
            l.v602 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v602 as i64)) { 1528 } else { 1530 });
        }
        1528 => {
            return Some(1529);
        }
        1529 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1530);
        }
        1530 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v603 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            let _ = (0_i64, ((l.v603 as i64).wrapping_add((l.v157 as i64))));
            return Some(if ((l.v1202 as i64) <= (l.v602 as i64)) { 1531 } else { 1532 });
        }
        1531 => {
            l.v605 = (0_i64 != 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(1533);
        }
        1532 => {
            l.v604 = (3_i64.wrapping_mul((l.v602 as i64)));
            let _ = (0_i64, (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v602 as i64))).wrapping_add(1_i64)))));
            l.v605 = ((if (0_i64 > (l.v1201.wrapping_add((l.v604.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1533);
        }
        1533 => {
            l.v608 = ((0_i64.wrapping_add((l.v157 as i64))) as u64);
            return Some(if ((l.v605 as i64) != 0_i64) { 1534 } else { 1535 });
        }
        1534 => {
            l.v608 = (0_i64 as u64);
            return Some(1535);
        }
        1535 => {
            return Some(if (0_i64 < (l.v157 as i64)) { 1536 } else { 1537 });
        }
        1536 => {
            l.v608 = (0_i64 as u64);
            return Some(1537);
        }
        1537 => {
            return Some(if (0_i64 == 0_i64) { 1538 } else { 1539 });
        }
        1538 => {
            l.v608 = (0_i64 as u64);
            return Some(1539);
        }
        1539 => {
            return Some(if ((l.v608 as i64) == 0_i64) { 1540 } else { 1542 });
        }
        1540 => {
            return Some(1481);
        }
        1541 => {
            return Some(1542);
        }
        1542 => {
            l.v1213 = (l.v592.wrapping_add(240_i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v157 = (((l.v596 as i64).wrapping_add((((l.v1216.wrapping_add(0_i64)).wrapping_mul((l.v1213.wrapping_sub(1_i64)))).wrapping_add(64_i64)))) as u64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = (0_i64, (((l.v1216.wrapping_add(0_i64)).wrapping_mul((l.v1213.wrapping_sub(1_i64)))).wrapping_add(64_i64)));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v157 as i64) < (l.v596 as i64)) || ((l.v157 as i64) > (l.v603 as i64))) { 1543 } else { 1545 });
        }
        1543 => {
            return Some(1481);
        }
        1544 => {
            return Some(1545);
        }
        1545 => {
            l.v597 = ((l.v596 as i64).wrapping_add((l.v608 as i64)));
            return Some(1547);
        }
        1546 => {
            l.v1213 = (l.v592.wrapping_add(240_i64));
            l.v597 = 0_i64;
            return Some(1547);
        }
        1547 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v1204 = ((l.v592.wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, (l.v592.wrapping_add(160_i64))]);
            l.v609 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v592.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v593 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v593 == 0_i64) { 1548 } else { 1549 });
        }
        1548 => {
            l.v593 = l.v609;
            return Some(1549);
        }
        1549 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 1550 } else { 1551 });
        }
        1550 => {
            l.v593 = l.v609;
            return Some(1551);
        }
        1551 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 1552 } else { 1553 });
        }
        1552 => {
            l.v157 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(1554);
        }
        1553 => {
            l.v157 = (0_i64 as u64);
            return Some(1554);
        }
        1554 => {
            l.v610 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v610 as i64)) { 1555 } else { 1557 });
        }
        1555 => {
            return Some(1529);
        }
        1556 => {
            return Some(1557);
        }
        1557 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v611 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            let _ = (0_i64, ((l.v611 as i64).wrapping_add((l.v157 as i64))));
            return Some(if ((l.v1202 as i64) <= (l.v610 as i64)) { 1558 } else { 1559 });
        }
        1558 => {
            l.v613 = (0_i64 != 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(1560);
        }
        1559 => {
            l.v612 = (3_i64.wrapping_mul((l.v610 as i64)));
            let _ = (0_i64, (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v610 as i64))).wrapping_add(1_i64)))));
            l.v613 = ((if (0_i64 > (l.v1201.wrapping_add((l.v612.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1560);
        }
        _ => None,
    }
}

// split-helper 40/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part39(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            l.v614 = ((0_i64.wrapping_add((l.v157 as i64))) as u64);
            return Some(if ((l.v613 as i64) != 0_i64) { 1561 } else { 1562 });
        }
        1561 => {
            l.v614 = (0_i64 as u64);
            return Some(1562);
        }
        1562 => {
            return Some(if (0_i64 < (l.v157 as i64)) { 1563 } else { 1564 });
        }
        1563 => {
            l.v614 = (0_i64 as u64);
            return Some(1564);
        }
        1564 => {
            return Some(if (0_i64 == 0_i64) { 1565 } else { 1566 });
        }
        1565 => {
            l.v614 = (0_i64 as u64);
            return Some(1566);
        }
        1566 => {
            return Some(if ((l.v614 as i64) == 0_i64) { 1567 } else { 1569 });
        }
        1567 => {
            return Some(1481);
        }
        1568 => {
            return Some(1569);
        }
        1569 => {
            let _ = (0_i64, (l.v592.wrapping_add(152_i64)));
            let _ = (0_i64, ((l.v1204 as i64).wrapping_sub(1_i64)));
            l.v1204 = (0_i64 as u64);
            l.v615 = (((0_i64.wrapping_mul(l.v593)).wrapping_add((0_i64.wrapping_add(l.v609)))) as u64);
            l.v1192 = (0_i64 as u64);
            l.v157 = (((l.v615 as i64).wrapping_sub(0_i64)) as u64);
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), ((l.v615 as i64).wrapping_sub(0_i64)));
            return Some(if (((l.v615 as i64) < 0_i64) || ((l.v615 as i64) > (l.v611 as i64))) { 1570 } else { 1572 });
        }
        1570 => {
            return Some(1481);
        }
        1571 => {
            return Some(1572);
        }
        1572 => {
            l.v1215 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v592.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v1235, 0_i64, (l.v592.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v627 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v627 == 0_i64) { 1573 } else { 1574 });
        }
        1573 => {
            l.v627 = 64_i64;
            return Some(1574);
        }
        1574 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 1575 } else { 1576 });
        }
        1575 => {
            l.v627 = 64_i64;
            return Some(1576);
        }
        1576 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 1577 } else { 1578 });
        }
        1577 => {
            l.v157 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(1579);
        }
        1578 => {
            l.v157 = (0_i64 as u64);
            return Some(1579);
        }
        1579 => {
            l.v628 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v628 as i64)) { 1580 } else { 1582 });
        }
        1580 => {
            return Some(1529);
        }
        1581 => {
            return Some(1582);
        }
        1582 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v629 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            let _ = (0_i64, ((l.v629 as i64).wrapping_add((l.v157 as i64))));
            return Some(if ((l.v1202 as i64) <= (l.v628 as i64)) { 1583 } else { 1584 });
        }
        1583 => {
            l.v632 = (0_i64 != 0_i64);
            l.v631 = 0_i64;
            return Some(1585);
        }
        1584 => {
            l.v630 = (3_i64.wrapping_mul((l.v628 as i64)));
            l.v631 = (l.v1201.wrapping_add((l.v630.wrapping_add(1_i64))));
            l.v632 = ((if (0_i64 > (l.v1201.wrapping_add((l.v630.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1585);
        }
        1585 => {
            let _ = (0_i64, (l.v631.wrapping_add((l.v157 as i64))));
            return Some(if ((l.v632 as i64) != 0_i64) { 1586 } else { 1587 });
        }
        1586 => {
            let _ = (0_i64, 0_i64);
            return Some(1587);
        }
        1587 => {
            return Some(if (0_i64 < (l.v157 as i64)) { 1588 } else { 1589 });
        }
        1588 => {
            let _ = (0_i64, 0_i64);
            return Some(1589);
        }
        1589 => {
            return Some(if (l.v631 == 0_i64) { 1590 } else { 1591 });
        }
        1590 => {
            let _ = (0_i64, 0_i64);
            return Some(1591);
        }
        1591 => {
            return Some(if (0_i64 == 0_i64) { 1592 } else { 1594 });
        }
        1592 => {
            return Some(1481);
        }
        1593 => {
            return Some(1594);
        }
        1594 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = (0_i64, (l.v592.wrapping_add(104_i64)));
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v157 = (((l.v627.wrapping_mul((l.v1204 as i64))).wrapping_add(64_i64)) as u64);
            return Some(if (((0_i64.wrapping_add(((l.v627.wrapping_mul((l.v1204 as i64))).wrapping_add(64_i64)))) < 0_i64) || ((0_i64.wrapping_add(((l.v627.wrapping_mul((l.v1204 as i64))).wrapping_add(64_i64)))) > (l.v629 as i64))) { 1595 } else { 1597 });
        }
        1595 => {
            return Some(1481);
        }
        1596 => {
            return Some(1597);
        }
        1597 => {
            l.v607 = (((l.v1192 as i64).wrapping_add((l.v614 as i64))) as u64);
            l.v1203 = (l.v1213 as u64);
            l.v1214 = ((l.v1216.wrapping_add(0_i64)) as u64);
            l.v1205 = ((l.v1198 as i64).wrapping_add(0_i64));
            l.v1199 = l.v597;
            l.v1197 = (l.v627 as u64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v1187 = ((l.v627.wrapping_mul((l.v1204 as i64))).wrapping_add(64_i64));
            l.v1212 = (0_i64.wrapping_add(0_i64));
            return Some(1598);
        }
        1598 => {
            let _ = (l.v1255, l.v1215);
            let _ = ((l.v1255.wrapping_add(8_i64)), (l.v607 as i64));
            let _ = ((l.v1255.wrapping_add(16_i64)), ((l.v1217 as i64).wrapping_add(0_i64)));
            let _ = ((l.v1255.wrapping_add(24_i64)), l.v593);
            let _ = ((l.v1255.wrapping_add(32_i64)), 2_i64);
            let _ = ((l.v1255.wrapping_add(40_i64)), l.v1212);
            let _ = ((l.v1255.wrapping_add(48_i64)), l.v1187);
            let _ = ((l.v1255.wrapping_add(56_i64)), (l.v1197 as i64));
            let _ = (l.v1255, l.v1199);
            let _ = (l.v1255, l.v1205);
            let _ = (l.v1255, (l.v1214 as i64));
            let _ = (l.v1255, (l.v1203 as i64));
            let _ = (((l.v1255 as u32) as i64), 0_i64);
            let _ = sub_97e480(&[0_i64, l.v1255]);
            return Some(if (((0_i64.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 1599 } else { 1649 });
        }
        1599 => {
            return Some(if (l.v1255 == -1_i64) { 1600 } else { 1607 });
        }
        _ => None,
    }
}

// split-helper 41/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part40(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            return Some(if ((l.v1255.wrapping_add(24_i64)) == 0_i64) { 1601 } else { 1603 });
        }
        1601 => {
            return Some(3206);
        }
        1602 => {
            return Some(1603);
        }
        1603 => {
            return Some(if ((((l.v1255.wrapping_add(24_i64)) | (l.v1255.wrapping_add(16_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1604 } else { 1605 });
        }
        1604 => {
            l.v634 = ({ let _d = (l.v1255.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1255.wrapping_add(16_i64)).wrapping_div(_d) } });
            l.v157 = (({ let _d = (l.v1255.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1255.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            return Some(1606);
        }
        1605 => {
            l.v157 = (({ let _d = (l.v1255.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1255.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            l.v634 = ({ let _d = (l.v1255.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1255.wrapping_add(16_i64)).wrapping_div(_d) } });
            return Some(1606);
        }
        1606 => {
            l.v633 = ((l.v634.wrapping_sub(((if ((l.v157 as i64) < 64_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))) as u64);
            return Some(1610);
        }
        1607 => {
            l.v633 = (0_i64 as u64);
            return Some(if (l.v1255 >= ((l.v1255 as u32) as i64)) { 1608 } else { 1609 });
        }
        1608 => {
            l.v633 = ((l.v1255.wrapping_sub(((l.v1255 as u32) as i64))) as u64);
            return Some(1609);
        }
        1609 => {
            return Some(1610);
        }
        1610 => {
            l.v635 = (((l.v633 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v635 as i64) == 0_i64) { 1611 } else { 1612 });
        }
        1611 => {
            l.v635 = (-1_i64 as u64);
            return Some(1612);
        }
        1612 => {
            l.v98 = (4_i64 as u64);
            return Some(if ((l.v635 as i64) >= 5_i64) { 1613 } else { 1614 });
        }
        1613 => {
            l.v98 = ((l.v635 as i64) as u64);
            return Some(1614);
        }
        1614 => {
            l.v616 = (((l.v98 as i64).wrapping_shl((6_i64 as u32))) as u64);
            return Some(if ((((l.v98 as i64).wrapping_shl((6_i64 as u32))) > 9223372036854775792_i64) || ((l.v635 as i64) > (l.v1209.wrapping_add(0_i64)))) { 1615 } else { 1617 });
        }
        1615 => {
            return Some(3188);
        }
        1616 => {
            return Some(1617);
        }
        1617 => {
            l.v636 = sub_308640(&[({ let _ = ((l.v98 as i64).wrapping_shl((6_i64 as u32))); 16_i64 })]);
            return Some(if (l.v636 == 0_i64) { 1618 } else { 1622 });
        }
        1618 => {
            return Some(1619);
        }
        1619 => {
            let _ = sub_16c973(&[16_i64, (l.v616 as i64)]);
            return Some(1620);
        }
        1620 => {
            let _ = sub_16c973(&[16_i64, (l.v98 as i64)]);
            return Some(1621);
        }
        1621 => {
            let _ = sub_172658(&[(l.v616 as i64), (l.v616 as i64), 0_i64]);
            return Some(1622);
        }
        1622 => {
            l.v617 = l.v636;
            l.v637 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v638 = ((l.v1226 as i64) as i128);
            l.v639 = ((l.v1227 as i64) as i128);
            let _ = ((l.v636.wrapping_add(3_i64)), (l.v1228 as i64));
            let _ = ((l.v636.wrapping_add(2_i64)), (l.v639 as i64));
            let _ = ((l.v636.wrapping_add(1_i64)), (l.v638 as i64));
            let _ = (l.v636, (l.v637 as i64));
            let _ = (l.v1222, (l.v98 as i64));
            let _ = ((l.v1222.wrapping_add(8_i64)), l.v636);
            let _ = ((l.v1222.wrapping_add(16_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1255);
            let _ = (0_i64, l.v1255);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1255);
            l.v640 = (_mm_loadu_si128(&[l.v1255]) as i128);
            l.v641 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(16_i64))]) as i128);
            l.v642 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(32_i64))]) as i128);
            let _ = (0_i64, (l.v1255.wrapping_add(48_i64)));
            let _ = ((l.v1235.wrapping_add(32_i64)), (l.v642 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v641 as i64));
            let _ = (l.v1235, (l.v640 as i64));
            l.v623 = 1_i64;
            l.ii = 0_i64;
            return Some(1623);
        }
        1623 => {
            return Some(if true { 1624 } else { 1644 });
        }
        1624 => {
            let _ = sub_97e480(&[0_i64, l.v1235]);
            return Some(if (((0_i64.wrapping_add(0_i64)) & 1_i64) == 0_i64) { 1626 } else { 1628 });
        }
        1625 => {
            l.ii = (l.ii as i64).wrapping_add(64_i64);
            return Some(1623);
        }
        1626 => {
            return Some(1644);
        }
        1627 => {
            return Some(1628);
        }
        1628 => {
            return Some(if (l.v623 == l.v1222) { 1629 } else { 1643 });
        }
        1629 => {
            return Some(if (l.v1235 == -1_i64) { 1630 } else { 1637 });
        }
        1630 => {
            return Some(if ((l.v1235.wrapping_add(24_i64)) == 0_i64) { 1631 } else { 1633 });
        }
        1631 => {
            return Some(3206);
        }
        1632 => {
            return Some(1633);
        }
        1633 => {
            return Some(if ((((l.v1235.wrapping_add(24_i64)) | (l.v1235.wrapping_add(16_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1634 } else { 1635 });
        }
        1634 => {
            l.v647 = ({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_div(_d) } });
            l.v648 = (({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            return Some(1636);
        }
        1635 => {
            l.v648 = (({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            l.v647 = ({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_div(_d) } });
            return Some(1636);
        }
        1636 => {
            l.v649 = (l.v647.wrapping_sub(((if ((l.v648 as i64) < 64_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(1640);
        }
        1637 => {
            l.v649 = 0_i64;
            return Some(if ((0_i64.wrapping_add(1_i64)) >= (0_i64.wrapping_add(4_i64))) { 1638 } else { 1639 });
        }
        1638 => {
            l.v649 = ((0_i64.wrapping_add(1_i64)).wrapping_sub((0_i64.wrapping_add(4_i64))));
            return Some(1639);
        }
        1639 => {
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part41(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            l.v650 = -1_i64;
            l.v651 = (l.v649.wrapping_add(1_i64));
            return Some(if (l.v651 != 0_i64) { 1641 } else { 1642 });
        }
        1641 => {
            l.v650 = l.v651;
            return Some(1642);
        }
        1642 => {
            let _ = sub_1925a0(&[l.v1222, l.v623, l.v650, 16_i64, 64_i64]);
            l.v617 = (l.v1222.wrapping_add(8_i64));
            return Some(1643);
        }
        1643 => {
            l.v644 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v645 = (_mm_load_si128(&[(l.v1231 as i64)]) as i128);
            l.v646 = (_mm_load_si128(&[(l.v1232 as i64)]) as i128);
            let _ = ((l.ii.wrapping_add((l.v617.wrapping_add(112_i64)))), (l.v1233 as i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.ii.wrapping_add((l.v617.wrapping_add(96_i64)))), (l.v646 as i64));
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.ii.wrapping_add((l.v617.wrapping_add(80_i64)))), (l.v645 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.ii.wrapping_add((l.v617.wrapping_add(64_i64)))), (l.v644 as i64));
            let _ = ((l.v1222.wrapping_add(16_i64)), 0_i64);
            return Some(1623);
        }
        1644 => {
            l.v98 = (l.v1222 as u64);
            l.v624 = (l.v1280 as i64);
            return Some(if ((l.v1280 as i64) != l.v1278) { 1645 } else { 1647 });
        }
        1645 => {
            return Some(1504);
        }
        1646 => {
            return Some(1647);
        }
        1647 => {
            return Some(1510);
        }
        1648 => {
            return Some(1649);
        }
        1649 => {
            l.v617 = 16_i64;
            l.v98 = (0_i64 as u64);
            return Some(1650);
        }
        1650 => {
            return Some(1652);
        }
        1651 => {
            return Some(1401);
        }
        1652 => {
            l.v623 = 0_i64;
            l.v624 = (l.v1280 as i64);
            return Some(if ((l.v1280 as i64) != l.v1278) { 1653 } else { 1655 });
        }
        1653 => {
            return Some(1504);
        }
        1654 => {
            return Some(1655);
        }
        1655 => {
            return Some(1510);
        }
        1656 => {
            return Some(1657);
        }
        1657 => {
            return Some(1658);
        }
        1658 => {
            l.v1204 = ((l.v1280 as i64) as u64);
            return Some(if ((l.v1280 as i64) != 0_i64) { 1659 } else { 1680 });
        }
        1659 => {
            l.v652 = l.v1279;
            l.v1195 = (112_i64.wrapping_mul((l.v1204 as i64)));
            let _ = ((l.v1209.wrapping_add(0_i64)), sub_308640(&[(112_i64.wrapping_mul((l.v1204 as i64))), 16_i64]));
            return Some(if ((l.v1209.wrapping_add(0_i64)) == 0_i64) { 1660 } else { 1662 });
        }
        1660 => {
            return Some(1746);
        }
        1661 => {
            return Some(1662);
        }
        1662 => {
            l.v6 = (0_i64 as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), (l.v1204 as i64));
            return Some(1663);
        }
        1663 => {
            return Some(if (l.v1195 == (l.v6 as i64)) { 1664 } else { 1666 });
        }
        1664 => {
            return Some(1679);
        }
        1665 => {
            return Some(1666);
        }
        1666 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v1185 = (l.v652.wrapping_add(80_i64));
            return Some(if (l.v1185 != 0_i64) { 1667 } else { 1671 });
        }
        1667 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v98 = ((l.v652.wrapping_add(72_i64)) as u64);
            l.v564 = ((4_i64.wrapping_mul(l.v1185)) as u64);
            let _ = ((l.v1206.wrapping_add(0_i64)), sub_308640(&[(4_i64.wrapping_mul(l.v1185)), 4_i64]));
            return Some(if ((l.v1206.wrapping_add(0_i64)) == 0_i64) { 1668 } else { 1670 });
        }
        1668 => {
            return Some(1736);
        }
        1669 => {
            return Some(1670);
        }
        1670 => {
            let _ = memcpy(&[(l.v1206.wrapping_add(0_i64)), (l.v98 as i64), (l.v564 as i64)]);
            return Some(1672);
        }
        1671 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), 0_i64);
            return Some(1672);
        }
        1672 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v616 = ((l.v652.wrapping_add(104_i64)) as u64);
            return Some(if ((l.v616 as i64) != 0_i64) { 1673 } else { 1677 });
        }
        1673 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v660 = (l.v652.wrapping_add(96_i64));
            l.v98 = (((l.v616 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v661 = sub_308640(&[({ let _ = ((l.v616 as i64).wrapping_shl((6_i64 as u32))); 16_i64 })]);
            return Some(if (l.v661 == 0_i64) { 1674 } else { 1676 });
        }
        1674 => {
            return Some(1620);
        }
        1675 => {
            return Some(1676);
        }
        1676 => {
            l.v653 = l.v661;
            let _ = memcpy(&[l.v661, l.v660, ((l.v616 as i64).wrapping_shl((6_i64 as u32)))]);
            return Some(1678);
        }
        1677 => {
            l.v653 = 16_i64;
            return Some(1678);
        }
        1678 => {
            l.v157 = ((((l.v1207 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) as u64);
            l.v654 = (_mm_load_si128(&[l.v652]) as i128);
            l.v655 = (_mm_load_si128(&[(l.v652.wrapping_add(16_i64))]) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v656 = (_mm_load_si128(&[(l.v652.wrapping_add(32_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v657 = ((l.v652.wrapping_add(48_i64)) as i128);
            l.v652 = (l.v652 as i64).wrapping_add(112_i64);
            l.v658 = (l.v1209.wrapping_add(0_i64));
            l.v659 = ((l.v1209.wrapping_add(0_i64)).wrapping_add((l.v6 as i64)));
            let _ = ((l.v659.wrapping_add(3_i64)), (l.v657 as i64));
            let _ = ((l.v659.wrapping_add(2_i64)), (l.v656 as i64));
            let _ = ((l.v659.wrapping_add(1_i64)), (l.v655 as i64));
            let _ = (l.v659, (l.v654 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(64_i64)))), l.v1185);
            let _ = (0_i64, (l.v1206.wrapping_add(0_i64)));
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(72_i64)))), (l.v1206.wrapping_add(0_i64)));
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(80_i64)))), l.v1185);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(88_i64)))), (l.v616 as i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(96_i64)))), l.v653);
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v658.wrapping_add(((l.v6 as i64).wrapping_add(104_i64)))), (l.v616 as i64));
            l.v6 = ((l.v6 as i64).wrapping_add(112_i64) as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), (l.v157 as i64));
            return Some(if ((l.v157 as i64) != 0_i64) { 1663 } else { 1679 });
        }
        1679 => {
            return Some(1681);
        }
        _ => None,
    }
}

// split-helper 43/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part42(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            let _ = ((l.v1209.wrapping_add(0_i64)), 0_i64);
            return Some(1681);
        }
        1681 => {
            let _ = ((l.v1206.wrapping_add(0_i64)), (l.v1270 as i64));
            return Some(if ((l.v1270 as i64) != 0_i64) { 1682 } else { 1787 });
        }
        1682 => {
            l.v662 = l.v1269;
            l.v533 = ((8_i64.wrapping_mul((l.v1206.wrapping_add(0_i64)))) as u64);
            l.v1179 = sub_308640(&[(8_i64.wrapping_mul((l.v1206.wrapping_add(0_i64)))), 4_i64]);
            return Some(if (l.v1179 == 0_i64) { 1683 } else { 1685 });
        }
        1683 => {
            return Some(3139);
        }
        1684 => {
            return Some(1685);
        }
        1685 => {
            return Some(if ((l.v1206.wrapping_add(0_i64)) == (0_i64.wrapping_add(1_i64))) { 1686 } else { 1688 });
        }
        1686 => {
            l.v663 = 0_i64;
            return Some(1692);
        }
        1687 => {
            return Some(1688);
        }
        1688 => {
            l.v664 = (((l.v1206.wrapping_add(0_i64)) & -2_i64) as u64);
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v157 = ((l.v662.wrapping_add(256_i64)) as u64);
            l.v663 = 0_i64;
            let _ = (0_i64, l.v1179);
            return Some(1689);
        }
        1689 => {
            let _ = ((l.v1179.wrapping_add((8_i64.wrapping_mul(l.v663)))), _mm_unpacklo_epi64(&[_mm_loadl_epi64(&[((l.v157 as i64).wrapping_sub(208_i64))]), _mm_loadl_epi64(&[(l.v157 as i64)])]));
            l.v663 = (l.v663 as i64).wrapping_add(2_i64);
            l.v157 = ((l.v157 as i64).wrapping_add(416_i64) as u64);
            return Some(if ((l.v664 as i64) != l.v663) { 1689 } else { 1690 });
        }
        1690 => {
            return Some(if (((l.v1206.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 1691 } else { 1693 });
        }
        1691 => {
            return Some(1692);
        }
        1692 => {
            l.v157 = (l.v1179 as u64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            let _ = ((l.v1179.wrapping_add((8_i64.wrapping_mul(l.v663)))), (l.v662.wrapping_add(((208_i64.wrapping_mul(l.v663)).wrapping_add(48_i64)))));
            return Some(1693);
        }
        1693 => {
            return Some(if ((l.v1270 as i64) != 0_i64) { 1694 } else { 1786 });
        }
        1694 => {
            l.v665 = l.v1269;
            l.v533 = ((208_i64.wrapping_mul((l.v1270 as i64))) as u64);
            return Some(if (((l.v1269.wrapping_add(56_i64)) == 1_i64) && ((l.v1269.wrapping_add(64_i64)) != 0_i64)) { 1695 } else { 1697 });
        }
        1695 => {
            l.v666 = l.v1269;
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v98 = ((l.v1269.wrapping_add(208_i64)) as u64);
            return Some(1705);
        }
        1696 => {
            return Some(1697);
        }
        1697 => {
            return Some(if ((l.v1270 as i64) != 1_i64) { 1698 } else { 1785 });
        }
        1698 => {
            l.v98 = ((l.v1269.wrapping_add(416_i64)) as u64);
            l.v157 = (0_i64 as u64);
            return Some(1699);
        }
        1699 => {
            return Some(if ((((l.v98 as i64).wrapping_sub(152_i64)) != 1_i64) || (((l.v98 as i64).wrapping_sub(144_i64)) == 0_i64)) { 1700 } else { 1704 });
        }
        1700 => {
            l.v157 = ((l.v157 as i64).wrapping_sub(208_i64) as u64);
            l.v98 = ((l.v98 as i64).wrapping_add(208_i64) as u64);
            return Some(if ((208_i64.wrapping_sub((l.v533 as i64))) == (l.v157 as i64)) { 1701 } else { 1703 });
        }
        1701 => {
            return Some(1789);
        }
        1702 => {
            return Some(1703);
        }
        1703 => {
            return Some(1699);
        }
        1704 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v666 = (l.v1269.wrapping_add((208_i64.wrapping_sub((l.v157 as i64)))));
            return Some(1705);
        }
        1705 => {
            l.v667 = ((l.v666.wrapping_add(60_i64)) as i32);
            l.v138 = ((l.v666.wrapping_add(68_i64)) as u64);
            l.v668 = malloc(&[32_i64]);
            return Some(if (l.v668 == 0_i64) { 1706 } else { 1708 });
        }
        1706 => {
            return Some(3218);
        }
        1707 => {
            return Some(1708);
        }
        1708 => {
            l.v669 = (((l.v533 as i64).wrapping_add(l.v665)) as u64);
            let _ = (l.v668, (l.v667 as i64));
            let _ = ((l.v668.wrapping_add(1_i64)), (l.v138 as i64));
            let _ = (l.v1235, 4_i64);
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v668);
            let _ = ((l.v1235.wrapping_add(16_i64)), 1_i64);
            l.v670 = 1_i64;
            return Some(if ((l.v98 as i64) != (l.v669 as i64)) { 1709 } else { 1728 });
        }
        1709 => {
            return Some(1710);
        }
        1710 => {
            return Some(if true { 1711 } else { 1721 });
        }
        1711 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v671 = (((l.v98 as i64).wrapping_add(208_i64)) as u64);
            return Some(if ((((l.v98 as i64).wrapping_add(56_i64)) != 1_i64) || (((l.v98 as i64).wrapping_add(64_i64)) == 0_i64)) { 1712 } else { 1714 });
        }
        1712 => {
            return Some(1721);
        }
        1713 => {
            return Some(1714);
        }
        1714 => {
            l.v157 = ((l.v98 as i64) as u64);
            l.v98 = ((l.v98 as i64).wrapping_add(208_i64) as u64);
            return Some(1715);
        }
        1715 => {
            l.v672 = (((l.v157 as i64).wrapping_add(60_i64)) as i32);
            l.v6 = (((l.v157 as i64).wrapping_add(68_i64)) as u64);
            return Some(if (l.v670 == l.v1235) { 1716 } else { 1717 });
        }
        1716 => {
            let _ = sub_1925a0(&[l.v1235, l.v670, 1_i64, 4_i64, 8_i64]);
            l.v668 = (l.v1235.wrapping_add(8_i64));
            return Some(1717);
        }
        1717 => {
            let _ = ((l.v668.wrapping_add((2_i64.wrapping_mul(l.v670)))), (l.v672 as i64));
            let _ = ((l.v668.wrapping_add(((2_i64.wrapping_mul(0_i64)).wrapping_add(1_i64)))), (l.v6 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v670);
            return Some(if ((l.v98 as i64) == (l.v669 as i64)) { 1718 } else { 1720 });
        }
        1718 => {
            return Some(1729);
        }
        1719 => {
            return Some(1720);
        }
        _ => None,
    }
}

// split-helper 44/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part43(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(1710);
        }
        1721 => {
            return Some(1722);
        }
        1722 => {
            return Some(if ((l.v671 as i64) != (l.v669 as i64)) { 1723 } else { 1727 });
        }
        1723 => {
            return Some(if ((((l.v671 as i64).wrapping_add(56_i64)) == 1_i64) && (((l.v671 as i64).wrapping_add(64_i64)) != 0_i64)) { 1724 } else { 1726 });
        }
        1724 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v98 = (((l.v671 as i64).wrapping_add(208_i64)) as u64);
            l.v157 = ((l.v671 as i64) as u64);
            return Some(1715);
        }
        1725 => {
            return Some(1726);
        }
        1726 => {
            l.v671 = ((l.v671 as i64).wrapping_add(208_i64) as u64);
            return Some(1722);
        }
        1727 => {
            return Some(1728);
        }
        1728 => {
            return Some(1729);
        }
        1729 => {
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), l.v1235);
            l.v98 = ((l.v1235.wrapping_add(8_i64)) as u64);
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), ((l.v1235.wrapping_add(8_i64)).wrapping_add((8_i64.wrapping_mul(l.v670)))));
            let _ = ((l.v1216.wrapping_add(0_i64)), (l.v1235.wrapping_add(8_i64)));
            return Some(1730);
        }
        1730 => {
            l.v673 = ((l.v98 as i64) as u64);
            return Some(if ((l.v1272 as i64) > (l.v673 as i64)) { 1731 } else { 1781 });
        }
        1731 => {
            l.v674 = (((l.v98 as i64).wrapping_add(4_i64)) as u64);
            return Some(if ((l.v1204 as i64) > (l.v674 as i64)) { 1732 } else { 1780 });
        }
        1732 => {
            l.v6 = ((l.v1271.wrapping_add((368_i64.wrapping_mul((l.v673 as i64))))) as u64);
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v675 = ((l.v6 as i64).wrapping_add(184_i64));
            return Some(if (l.v675 != -1_i64) { 1733 } else { 1779 });
        }
        1733 => {
            l.v676 = (112_i64.wrapping_mul((l.v674 as i64)));
            l.v677 = ((l.v1209.wrapping_add(0_i64)).wrapping_add(((14_i64.wrapping_mul((l.v674 as i64))).wrapping_add(10_i64))));
            return Some(if (l.v677 != 0_i64) { 1734 } else { 1739 });
        }
        1734 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v1195 = ((l.v1209.wrapping_add(0_i64)).wrapping_add((l.v676.wrapping_add(72_i64))));
            l.v564 = ((4_i64.wrapping_mul(l.v677)) as u64);
            l.v678 = sub_308640(&[(4_i64.wrapping_mul(l.v677)), 4_i64]);
            return Some(if (l.v678 == 0_i64) { 1735 } else { 1738 });
        }
        1735 => {
            return Some(1736);
        }
        1736 => {
            let _ = sub_16c973(&[4_i64, (l.v564 as i64)]);
            return Some(1737);
        }
        1737 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1738);
        }
        1738 => {
            l.v679 = l.v678;
            let _ = memcpy(&[l.v678, l.v1195, (4_i64.wrapping_mul(l.v677))]);
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v675 = ((l.v6 as i64).wrapping_add(184_i64));
            return Some(1740);
        }
        1739 => {
            l.v679 = 4_i64;
            return Some(1740);
        }
        1740 => {
            return Some(if (l.v675 != 0_i64) { 1741 } else { 1742 });
        }
        1741 => {
            let _ = free(&[((l.v6 as i64).wrapping_add(192_i64))]);
            return Some(1742);
        }
        1742 => {
            l.v680 = ((l.v1209.wrapping_add(0_i64)).wrapping_add(l.v676));
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = (((l.v6 as i64).wrapping_add(184_i64)), l.v677);
            let _ = (((l.v6 as i64).wrapping_add(192_i64)), l.v679);
            let _ = (((l.v6 as i64).wrapping_add(200_i64)), l.v677);
            l.v681 = ((l.v680.wrapping_add(6_i64)).wrapping_add(1_i64));
            return Some(if (l.v681 != 0_i64) { 1743 } else { 1749 });
        }
        1743 => {
            l.v1195 = ((l.v680.wrapping_add(6_i64)).wrapping_add(0_i64));
            l.v682 = sub_308640(&[({ let _ = (l.v681.wrapping_shl((6_i64 as u32))); 16_i64 })]);
            return Some(if (l.v682 == 0_i64) { 1744 } else { 1748 });
        }
        1744 => {
            let _ = sub_16c973(&[16_i64, (l.v681.wrapping_shl((6_i64 as u32)))]);
            return Some(1745);
        }
        1745 => {
            let _ = sub_16c973(&[4_i64, l.v1195]);
            return Some(1746);
        }
        1746 => {
            let _ = sub_16c973(&[16_i64, l.v1195]);
            return Some(1747);
        }
        1747 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1748);
        }
        1748 => {
            l.v683 = l.v682;
            let _ = memcpy(&[l.v682, l.v1195, (l.v681.wrapping_shl((6_i64 as u32)))]);
            return Some(1750);
        }
        1749 => {
            l.v683 = 16_i64;
            return Some(1750);
        }
        1750 => {
            return Some(if (((l.v6 as i64).wrapping_add(112_i64)) != 0_i64) { 1751 } else { 1752 });
        }
        1751 => {
            let _ = free(&[((l.v6 as i64).wrapping_add(120_i64))]);
            return Some(1752);
        }
        1752 => {
            let _ = (((l.v6 as i64).wrapping_add(112_i64)), l.v681);
            let _ = (((l.v6 as i64).wrapping_add(120_i64)), l.v683);
            let _ = (((l.v6 as i64).wrapping_add(128_i64)), l.v681);
            l.v684 = (_mm_load_si128(&[l.v680]) as i128);
            l.v685 = (_mm_load_si128(&[(l.v680.wrapping_add(1_i64))]) as i128);
            l.v686 = (_mm_load_si128(&[(l.v680.wrapping_add(2_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v6 as i64).wrapping_add(48_i64)), (l.v680.wrapping_add(3_i64)));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (((l.v6 as i64).wrapping_add(32_i64)), (l.v686 as i64));
            let _ = (((l.v6 as i64).wrapping_add(16_i64)), (l.v685 as i64));
            let _ = ((l.v6 as i64), (l.v684 as i64));
            l.v687 = ((l.v680.wrapping_add(5_i64)).wrapping_add(0_i64));
            return Some(if (l.v687 != 0_i64) { 1753 } else { 1775 });
        }
        1753 => {
            l.v688 = ((l.v680.wrapping_add(4_i64)).wrapping_add(1_i64));
            l.v1195 = (4_i64.wrapping_mul(l.v687));
            l.v689 = sub_308640(&[(4_i64.wrapping_mul(l.v687)), 4_i64]);
            return Some(if (l.v689 == 0_i64) { 1754 } else { 1756 });
        }
        1754 => {
            return Some(1745);
        }
        1755 => {
            return Some(1756);
        }
        1756 => {
            l.v690 = l.v689;
            l.jj = 0_i64;
            return Some(1757);
        }
        1757 => {
            return Some(if (l.jj != l.v687) { 1758 } else { 1774 });
        }
        1758 => {
            let _ = (0_i64, (l.v688.wrapping_add((4_i64.wrapping_mul(l.jj)))));
            return Some(if ((l.v1206.wrapping_add(0_i64)) <= 0_i64) { 1760 } else { 1762 });
        }
        1759 => {
            l.jj = (l.jj as i64).wrapping_add(1_i64) as i64;
            return Some(1757);
        }
        _ => None,
    }
}

// split-helper 45/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part44(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            return Some(1323);
        }
        1761 => {
            return Some(1762);
        }
        1762 => {
            l.v692 = (-1_i64 as i32);
            l.v157 = (l.v1179 as u64);
            return Some(if ((l.v1179.wrapping_add((8_i64.wrapping_mul(0_i64)))) != 0_i64) { 1763 } else { 1772 });
        }
        1763 => {
            l.v157 = (((l.v680.wrapping_add(5_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v157 as i64) != 0_i64) { 1764 } else { 1771 });
        }
        1764 => {
            let _ = (0_i64, (l.v1179.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_add(4_i64)))));
            let _ = (0_i64, ((l.v680.wrapping_add(4_i64)).wrapping_add(1_i64)));
            l.v157 = ((l.v157 as i64).wrapping_mul(4_i64) as u64);
            l.v693 = 0_i64;
            return Some(1765);
        }
        1765 => {
            return Some(if ((0_i64.wrapping_add((4_i64.wrapping_mul(l.v693)))) != 0_i64) { 1766 } else { 1770 });
        }
        1766 => {
            l.v693 = (l.v693 as i64).wrapping_add(1_i64) as i64;
            l.v157 = ((l.v157 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v157 as i64) == 0_i64) { 1767 } else { 1769 });
        }
        1767 => {
            return Some(1773);
        }
        1768 => {
            return Some(1769);
        }
        1769 => {
            return Some(1765);
        }
        1770 => {
            l.v692 = (l.v693 as i32);
            return Some(1771);
        }
        1771 => {
            return Some(1772);
        }
        1772 => {
            return Some(1773);
        }
        1773 => {
            let _ = ((l.v690.wrapping_add((4_i64.wrapping_mul(l.jj)))), (l.v692 as i64));
            return Some(1757);
        }
        1774 => {
            return Some(1776);
        }
        1775 => {
            l.v690 = 4_i64;
            return Some(1776);
        }
        1776 => {
            return Some(if (((l.v6 as i64).wrapping_add(136_i64)) != 0_i64) { 1777 } else { 1778 });
        }
        1777 => {
            let _ = free(&[((l.v6 as i64).wrapping_add(144_i64))]);
            return Some(1778);
        }
        1778 => {
            let _ = (((l.v6 as i64).wrapping_add(136_i64)), l.v687);
            let _ = (((l.v6 as i64).wrapping_add(144_i64)), l.v690);
            let _ = (((l.v6 as i64).wrapping_add(152_i64)), l.v687);
            return Some(1779);
        }
        1779 => {
            return Some(1780);
        }
        1780 => {
            return Some(1781);
        }
        1781 => {
            l.v98 = ((l.v98 as i64).wrapping_add(8_i64) as u64);
            return Some(if ((l.v98 as i64) != ((l.v1207 as i64).wrapping_add(0_i64))) { 1730 } else { 1782 });
        }
        1782 => {
            return Some(if (((l.v1217 as i64).wrapping_add(0_i64)) != 0_i64) { 1783 } else { 1784 });
        }
        1783 => {
            let _ = free(&[(l.v1216.wrapping_add(0_i64))]);
            return Some(1784);
        }
        1784 => {
            return Some(1785);
        }
        1785 => {
            return Some(1786);
        }
        1786 => {
            return Some(1788);
        }
        1787 => {
            l.v1179 = 4_i64;
            return Some(1788);
        }
        1788 => {
            return Some(1789);
        }
        1789 => {
            return Some(if ((l.v1322 as i64) == 1_i64) { 1790 } else { 1820 });
        }
        1790 => {
            return Some(if ((l.v1317 as i64) <= (l.v1323 as i64)) { 1791 } else { 1793 });
        }
        1791 => {
            return Some(1747);
        }
        1792 => {
            return Some(1793);
        }
        1793 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v694 = (l.v1316.wrapping_add((96_i64.wrapping_mul((l.v1323 as i64)))));
            return Some(1794);
        }
        1794 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v695 = (l.v694.wrapping_add(48_i64));
            return Some(if (l.v695 != 0_i64) { 1795 } else { 1819 });
        }
        1795 => {
            l.v98 = ((l.v694.wrapping_add(40_i64)) as u64);
            l.v696 = ((l.v98 as i64) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v696 as i64)) { 1796 } else { 1798 });
        }
        1796 => {
            return Some(1813);
        }
        1797 => {
            return Some(1798);
        }
        1798 => {
            l.v697 = (4_i64.wrapping_mul(l.v695));
            l.v698 = (3_i64 as u64);
            return Some(if (((l.v697.wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))) >= 4_i64) { 1799 } else { 1800 });
        }
        1799 => {
            l.v698 = (((l.v697.wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))) as u64);
            return Some(1800);
        }
        _ => None,
    }
}

// split-helper 46/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part45(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1800 => {
            l.v533 = (((4_i64.wrapping_mul((l.v698 as i64))).wrapping_add(4_i64)) as u64);
            return Some(if ((l.v533 as i64) > 9223372036854775804_i64) { 1801 } else { 1803 });
        }
        1801 => {
            return Some(3188);
        }
        1802 => {
            return Some(1803);
        }
        1803 => {
            return Some(if ((4_i64.wrapping_mul((l.v698 as i64))) == -4_i64) { 1804 } else { 1805 });
        }
        1804 => {
            l.v699 = 0_i64;
            l.v6 = (0_i64 as u64);
            return Some(1809);
        }
        1805 => {
            l.v699 = sub_308640(&[((4_i64.wrapping_mul((l.v698 as i64))).wrapping_add(4_i64)), 4_i64]);
            return Some(if (l.v699 == 0_i64) { 1806 } else { 1808 });
        }
        1806 => {
            return Some(3139);
        }
        1807 => {
            return Some(1808);
        }
        1808 => {
            l.v6 = (((l.v698 as i64).wrapping_add(1_i64)) as u64);
            return Some(1809);
        }
        1809 => {
            let _ = (l.v699, (l.v696 as i64));
            let _ = (l.v1235, (l.v6 as i64));
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v699);
            let _ = ((l.v1235.wrapping_add(16_i64)), 1_i64);
            l.v707 = ((l.v697.wrapping_sub(8_i64)) as u64);
            l.v702 = 1_i64;
            return Some(1810);
        }
        1810 => {
            return Some(if ((l.v707 as i64) != -4_i64) { 1811 } else { 1817 });
        }
        1811 => {
            l.v6 = (((l.v98 as i64).wrapping_add((4_i64.wrapping_mul(l.v702)))) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v6 as i64)) { 1812 } else { 1814 });
        }
        1812 => {
            return Some(1813);
        }
        1813 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1814);
        }
        1814 => {
            return Some(if (l.v702 == l.v1235) { 1815 } else { 1816 });
        }
        1815 => {
            let _ = sub_1925a0(&[l.v1235, l.v702, ({ let _ = (((l.v707 as i64).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)); ({ let _ = 4_i64; 4_i64 }) })]);
            l.v699 = (l.v1235.wrapping_add(8_i64));
            return Some(1816);
        }
        1816 => {
            let _ = ((l.v699.wrapping_add(0_i64)), (l.v6 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v702);
            l.v707 = ((l.v707 as i64).wrapping_sub(4_i64) as u64);
            return Some(1810);
        }
        1817 => {
            return Some(1850);
        }
        1818 => {
            return Some(1819);
        }
        1819 => {
            l.v700 = 0_i64;
            l.v701 = 0_i64;
            l.v702 = 0_i64;
            return Some(1851);
        }
        1820 => {
            return Some(if ((l.v1317 as i64) != 0_i64) { 1821 } else { 1823 });
        }
        1821 => {
            l.v694 = l.v1316;
            return Some(1794);
        }
        1822 => {
            return Some(1823);
        }
        1823 => {
            l.v6 = (l.v1269 as u64);
            l.v616 = ((l.v1270 as i64) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v703 = (l.v1269.wrapping_add(48_i64));
            l.v701 = 0_i64;
            l.v98 = (0_i64 as u64);
            return Some(1824);
        }
        1824 => {
            return Some(if ((l.v1270 as i64) == (l.v98 as i64)) { 1825 } else { 1827 });
        }
        1825 => {
            l.v700 = 0_i64;
            l.v702 = 0_i64;
            return Some(1852);
        }
        1826 => {
            return Some(1827);
        }
        1827 => {
            l.v704 = ((l.v98 as i64) as i32);
            return Some(if ((l.v1270 as i64) == (l.v98 as i64)) { 1828 } else { 1830 });
        }
        1828 => {
            return Some(1621);
        }
        1829 => {
            return Some(1830);
        }
        1830 => {
            l.v98 = (l.v98 as i64).wrapping_add(1_i64) as u64;
            l.v42 = ((if (l.v703 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v703 = (l.v703 as i64).wrapping_add(208_i64);
            return Some(if (!((l.v42 as i64) != 0_i64)) { 1824 } else { 1831 });
        }
        1831 => {
            l.v705 = malloc(&[16_i64]);
            return Some(if (l.v705 == 0_i64) { 1832 } else { 1834 });
        }
        1832 => {
            let _ = sub_16c973(&[4_i64, 16_i64]);
            return Some(1833);
        }
        1833 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1834);
        }
        1834 => {
            let _ = (l.v705, (l.v704 as i64));
            let _ = (l.v1235, 4_i64);
            let _ = ((l.v1235.wrapping_add(8_i64)), l.v705);
            let _ = ((l.v1235.wrapping_add(16_i64)), 1_i64);
            l.v702 = 1_i64;
            let _ = (0_i64, (l.v616 as i64));
            return Some(1835);
        }
        1835 => {
            l.v706 = (l.v98 as i64);
            l.v98 = ((l.v98 as i64) as u64);
            return Some(if ((l.v616 as i64) > (l.v98 as i64)) { 1836 } else { 1837 });
        }
        1836 => {
            l.v706 = (l.v616 as i64);
            return Some(1837);
        }
        1837 => {
            let _ = (0_i64, (l.v98 as i64));
            return Some(if (0_i64 > (l.v98 as i64)) { 1838 } else { 1839 });
        }
        1838 => {
            let _ = (0_i64, 0_i64);
            return Some(1839);
        }
        1839 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v157 = (((l.v6 as i64).wrapping_add(((208_i64.wrapping_mul((l.v98 as i64))).wrapping_add(48_i64)))) as u64);
            return Some(1840);
        }
        _ => None,
    }
}

// split-helper 47/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part46(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            return Some(if (l.v706 != (l.v98 as i64)) { 1841 } else { 1849 });
        }
        1841 => {
            l.v6 = ((l.v98 as i64) as u64);
            return Some(if (0_i64 == (l.v98 as i64)) { 1842 } else { 1843 });
        }
        1842 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1843);
        }
        1843 => {
            l.v98 = (l.v98 as i64).wrapping_add(1_i64) as u64;
            l.v42 = ((if ((l.v157 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v157 = ((l.v157 as i64).wrapping_add(208_i64) as u64);
            return Some(if ((l.v42 as i64) != 0_i64) { 1844 } else { 1848 });
        }
        1844 => {
            return Some(if (l.v702 == l.v1235) { 1845 } else { 1846 });
        }
        1845 => {
            let _ = sub_1925a0(&[l.v1235, l.v702, 1_i64, 4_i64, 4_i64]);
            l.v705 = (l.v1235.wrapping_add(8_i64));
            return Some(1846);
        }
        1846 => {
            let _ = ((l.v705.wrapping_add(0_i64)), (l.v6 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), l.v702);
            l.v6 = (l.v1269 as u64);
            let _ = (0_i64, (l.v1270 as i64));
            return Some(1835);
        }
        1847 => {
            return Some(1848);
        }
        1848 => {
            return Some(1840);
        }
        1849 => {
            return Some(1850);
        }
        1850 => {
            l.v701 = l.v1235;
            l.v700 = (l.v1235.wrapping_add(8_i64));
            return Some(1851);
        }
        1851 => {
            return Some(1852);
        }
        1852 => {
            return Some(if ((l.v1267.wrapping_add(0_i64)) != 0_i64) { 1853 } else { 1854 });
        }
        1853 => {
            let _ = free(&[(l.v1267.wrapping_add(1_i64))]);
            return Some(1854);
        }
        1854 => {
            let _ = ((l.v1267.wrapping_add(0_i64)), l.v701);
            let _ = ((l.v1267.wrapping_add(1_i64)), l.v700);
            let _ = ((l.v1268.wrapping_add(0_i64)), l.v702);
            l.v97 = l.v1303;
            l.v1213 = (l.v1303.wrapping_add((15_i64.wrapping_mul(l.v1304))));
            l.v1224 = (l.v1224 as i64).wrapping_sub(1_i64) as u64;
            l.v1215 = 0_i64;
            return Some(1855);
        }
        1855 => {
            return Some(if (l.v97 == l.v1213) { 1856 } else { 1858 });
        }
        1856 => {
            return Some(3234);
        }
        1857 => {
            return Some(1858);
        }
        1858 => {
            let _ = (0_i64, 1_i64);
            return Some(if ((l.v97.wrapping_add(10_i64)) == -1_i64) { 1859 } else { 1861 });
        }
        1859 => {
            return Some(1866);
        }
        1860 => {
            return Some(1861);
        }
        1861 => {
            l.v100 = (l.v97.wrapping_add(12_i64));
            return Some(if (l.v100 < 0_i64) { 1862 } else { 1864 });
        }
        1862 => {
            return Some(3188);
        }
        1863 => {
            return Some(1864);
        }
        1864 => {
            return Some(if (l.v100 == 0_i64) { 1865 } else { 1868 });
        }
        1865 => {
            return Some(1866);
        }
        1866 => {
            l.v100 = 0_i64;
            return Some(1964);
        }
        1867 => {
            return Some(1868);
        }
        1868 => {
            l.v708 = (l.v97.wrapping_add(11_i64));
            l.v709 = sub_308640(&[(l.v97.wrapping_add(12_i64)), 1_i64]);
            return Some(if (l.v709 == 0_i64) { 1869 } else { 1963 });
        }
        1869 => {
            return Some(1870);
        }
        1870 => {
            let _ = sub_16c973(&[1_i64, l.v100]);
            return Some(1871);
        }
        1871 => {
            l.v100 = 0_i64;
            l.v102 = 0_i64;
            return Some(if (0_i64 == l.v1200) { 1872 } else { 1874 });
        }
        1872 => {
            return Some(1960);
        }
        1873 => {
            return Some(1874);
        }
        1874 => {
            return Some(1875);
        }
        1875 => {
            return Some(if true { 1876 } else { 1962 });
        }
        1876 => {
            return Some(1877);
        }
        1877 => {
            return Some(if true { 1878 } else { 1949 });
        }
        1878 => {
            l.v97 = (l.v97 as i64).wrapping_add(13_i64);
            l.v103 = l.v1201;
            l.v104 = (3_i64.wrapping_mul(0_i64));
            let _ = ((l.v1201.wrapping_add(l.v104)), l.v102);
            let _ = ((l.v103.wrapping_add((l.v104.wrapping_add(1_i64)))), (l.v6 as i64));
            let _ = ((l.v103.wrapping_add((l.v104.wrapping_add(2_i64)))), l.v100);
            l.v1202 = (0_i64 as u64);
            return Some(if (l.v97 == (l.v98 as i64)) { 1879 } else { 1881 });
        }
        1879 => {
            return Some(394);
        }
        _ => None,
    }
}

// split-helper 48/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1880..1920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part47(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97abf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            return Some(1881);
        }
        1881 => {
            return Some(1882);
        }
        1882 => {
            return Some(if ((l.v97.wrapping_add(7_i64)) == -1_i64) { 1883 } else { 1885 });
        }
        1883 => {
            return Some(1949);
        }
        1884 => {
            return Some(1885);
        }
        1885 => {
            l.v6 = ((l.v97.wrapping_add(8_i64)) as u64);
            l.v105 = (l.v97.wrapping_add(9_i64));
            let _ = ((l.v1267.wrapping_add(0_i64)), (l.v6 as i64));
            let _ = ((l.v1267.wrapping_add(1_i64)), l.v105);
            return Some(if ((l.v105 < 5_i64) || (bcmp(&[0_i64, (l.v6 as i64), 5_i64]) != 0_i64)) { 1886 } else { 1936 });
        }
        1886 => {
            return Some(if (((l.v1207 as i64).wrapping_add(0_i64)) == 0_i64) { 1887 } else { 1901 });
        }
        1887 => {
            return Some(1888);
        }
        1888 => {
            let _ = (l.v1255, l.v1267);
            let _ = ((l.v1255.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[l.v1235, 0_i64, l.v1255]);
            l.v117 = (_mm_loadu_si128(&[l.v1235]) as i128);
            l.v118 = (l.v1235.wrapping_add(16_i64));
            l.v119 = l.v1288;
            let _ = ((l.v1288.wrapping_add(8_i64)), (l.v117 as i64));
            let _ = ((l.v119.wrapping_add(3_i64)), l.v118);
            let _ = (l.v119, -1_i64);
            l.v120 = l.v1201;
            l.v121 = ((l.v1202 as i64) as u64);
            return Some(if ((l.v1202 as i64) != 0_i64) { 1889 } else { 1894 });
        }
        1889 => {
            l.v122 = (l.v1201.wrapping_add(8_i64));
            return Some(1890);
        }
        1890 => {
            return Some(if ((l.v122.wrapping_sub(1_i64)) != 0_i64) { 1891 } else { 1892 });
        }
        1891 => {
            return Some(1892);
        }
        1892 => {
            l.v122 = (l.v122 as i64).wrapping_add(3_i64);
            l.v121 = (l.v121 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v121 as i64) != 0_i64) { 1890 } else { 1893 });
        }
        1893 => {
            return Some(1894);
        }
        1894 => {
            return Some(if (l.v1200 != 0_i64) { 1895 } else { 1896 });
        }
        1895 => {
            let _ = free(&[l.v120]);
            return Some(1896);
        }
        1896 => {
            let _ = sub_97abf0(&[(l.v117 as i64)]);
            return Some(if ((l.v1218.wrapping_sub(1_i64)) >= -2_i64) { 1897 } else { 1899 });
        }
        1897 => {
            return None;
        }
        1898 => {
            return Some(1899);
        }
        1899 => {
            return Some(3276);
        }
        1900 => {
            return Some(1901);
        }
        1901 => {
            l.v106 = (sub_a34590(&[l.v1195, l.v1208, (l.v6 as i64), l.v105]) as u64);
            l.v107 = (_mm_cvtsi32_si128(&[((l.v106 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v108 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v107 as i64), (l.v107 as i64)]), 0_i64]), 68_i64]) as i128);
            l.kk = (0_i64 as u64);
            return Some(1902);
        }
        1902 => {
            return Some(if true { 1903 } else { 1912 });
        }
        1903 => {
            l.v110 = ((l.v1206.wrapping_add(0_i64)) & (l.v106 as i64));
            let _ = ((((0_i64 as u64) >> 32) as i64), (((l.v1179 as u64) >> 32) as i64));
            l.v112 = (_mm_loadu_si128(&[(l.v1179.wrapping_add(l.v110))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v112 as i64), (l.v108 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1905 } else { 1907 });
        }
        1904 => {
            l.kk = ((l.kk as i64).wrapping_add(16_i64) as u64);
            return Some(1902);
        }
        1905 => {
            return Some(1912);
        }
        1906 => {
            return Some(1907);
        }
        1907 => {
            return Some(1908);
        }
        1908 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v112 as i64), -1_i64])]) != 0_i64) { 1909 } else { 1911 });
        }
        1909 => {
            return Some(1888);
        }
        1910 => {
            return Some(1911);
        }
        1911 => {
            l.v106 = (((l.kk as i64).wrapping_add((l.v110.wrapping_add(16_i64)))) as u64);
            return Some(1902);
        }
        1912 => {
            l.v1217 = ((l.v108 as i64) as i128);
            l.v1224 = ((l.kk as i64) as u64);
            let _ = (l.v1216, (l.v112 as i64));
            return Some(1913);
        }
        1913 => {
            return Some(if true { 1914 } else { 1923 });
        }
        1914 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (l.v105 == (l.v1179.wrapping_sub(((48_i64.wrapping_mul(((l.v1206.wrapping_add(0_i64)) & (l.v110.wrapping_add(0_i64))))).wrapping_sub(32_i64))))) { 1915 } else { 1919 });
        }
        1915 => {
            l.v98 = ((l.v1179.wrapping_sub((48_i64.wrapping_mul(((l.v1206.wrapping_add(0_i64)) & (l.v110.wrapping_add(0_i64))))))) as u64);
            return Some(if (bcmp(&[(l.v6 as i64), ((l.v98 as i64).wrapping_sub(40_i64)), l.v105]) == 0_i64) { 1916 } else { 1918 });
        }
        1916 => {
            return Some(1923);
        }
        1917 => {
            return Some(1918);
        }
        1918 => {
            return Some(1919);
        }
        1919 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v108 = (_mm_load_si128(&[(l.v1217 as i64)]) as i128);
            l.kk = ((l.v1224 as i64) as u64);
            l.v112 = (_mm_load_si128(&[l.v1216]) as i128);
            return Some(if (0_i64 == 0_i64) { 1920 } else { 1922 });
        }
        _ => None,
    }
}

// split-helper 49/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1920..1960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part48(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1920 => {
            return Some(1908);
        }
        1921 => {
            return Some(1922);
        }
        1922 => {
            return Some(1913);
        }
        1923 => {
            l.v100 = ((l.v98 as i64).wrapping_sub(8_i64));
            return Some(if (l.v100 != 0_i64) { 1924 } else { 1931 });
        }
        1924 => {
            l.v115 = ((l.v98 as i64).wrapping_sub(16_i64));
            l.v116 = malloc(&[((l.v98 as i64).wrapping_sub(8_i64))]);
            return Some(if (l.v116 == 0_i64) { 1925 } else { 1927 });
        }
        1925 => {
            return Some(1870);
        }
        1926 => {
            return Some(1927);
        }
        1927 => {
            l.v6 = (l.v116 as u64);
            let _ = memcpy(&[l.v116, l.v115, l.v100]);
            l.v102 = l.v100;
            l.v98 = ((l.v1204 as i64) as u64);
            let _ = (0_i64, (l.v1202 as i64));
            return Some(if ((l.v1202 as i64) == l.v1200) { 1928 } else { 1930 });
        }
        1928 => {
            return Some(1960);
        }
        1929 => {
            return Some(1930);
        }
        1930 => {
            return Some(1935);
        }
        1931 => {
            l.v6 = (1_i64 as u64);
            l.v100 = 0_i64;
            l.v102 = 0_i64;
            l.v98 = ((l.v1204 as i64) as u64);
            let _ = (0_i64, (l.v1202 as i64));
            return Some(if ((l.v1202 as i64) == l.v1200) { 1932 } else { 1934 });
        }
        1932 => {
            return Some(1960);
        }
        1933 => {
            return Some(1934);
        }
        1934 => {
            return Some(1935);
        }
        1935 => {
            return Some(1948);
        }
        1936 => {
            let _ = sub_905e70(&[l.v1235, (l.v6 as i64), l.v105]);
            return Some(if (l.v1235 == -1_i64) { 1937 } else { 1941 });
        }
        1937 => {
            l.v6 = (1_i64 as u64);
            l.v100 = 0_i64;
            l.v102 = 0_i64;
            let _ = (0_i64, (l.v1202 as i64));
            return Some(if ((l.v1202 as i64) == l.v1200) { 1938 } else { 1940 });
        }
        1938 => {
            return Some(1960);
        }
        1939 => {
            return Some(1940);
        }
        1940 => {
            return Some(1947);
        }
        1941 => {
            l.v102 = (l.v1235.wrapping_add(24_i64));
            l.v100 = (l.v1235.wrapping_add(40_i64));
            l.v6 = ((l.v1235.wrapping_add(32_i64)) as u64);
            return Some(if (l.v1235 != 0_i64) { 1942 } else { 1943 });
        }
        1942 => {
            let _ = free(&[(l.v1235.wrapping_add(8_i64))]);
            return Some(1943);
        }
        1943 => {
            let _ = (0_i64, (l.v1202 as i64));
            return Some(if ((l.v1202 as i64) == l.v1200) { 1944 } else { 1946 });
        }
        1944 => {
            return Some(1960);
        }
        1945 => {
            return Some(1946);
        }
        1946 => {
            return Some(1947);
        }
        1947 => {
            return Some(1948);
        }
        1948 => {
            return Some(1877);
        }
        1949 => {
            l.v6 = (1_i64 as u64);
            return Some(if (l.v1324 == -1_i64) { 1950 } else { 1952 });
        }
        1950 => {
            return Some(1871);
        }
        1951 => {
            return Some(1952);
        }
        1952 => {
            l.v100 = (l.size as i64);
            return Some(if ((l.size as i64) == 0_i64) { 1953 } else { 1955 });
        }
        1953 => {
            return Some(1871);
        }
        1954 => {
            return Some(1955);
        }
        1955 => {
            l.v113 = l.v1325;
            l.v114 = malloc(&[(l.size as i64)]);
            return Some(if (l.v114 == 0_i64) { 1956 } else { 1958 });
        }
        1956 => {
            return Some(1870);
        }
        1957 => {
            return Some(1958);
        }
        1958 => {
            l.v6 = (l.v114 as u64);
            let _ = memcpy(&[l.v114, l.v113, l.v100]);
            l.v102 = l.v100;
            return Some(if (0_i64 == l.v1200) { 1959 } else { 1961 });
        }
        1959 => {
            return Some(1960);
        }
        _ => None,
    }
}

// split-helper 50/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=1960..2000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part49(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97c9d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97cc40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1960 => {
            let _ = sub_224400(&[l.v1200]);
            return Some(1961);
        }
        1961 => {
            return Some(1875);
        }
        1962 => {
            return Some(1963);
        }
        1963 => {
            let _ = (0_i64, l.v709);
            let _ = memcpy(&[l.v709, l.v708, l.v100]);
            return Some(1964);
        }
        1964 => {
            let _ = (((l.v1294 as i64).wrapping_add(0_i64)), l.v100);
            let _ = (((l.v1294 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, l.v100);
            l.v1296 = ((((((l.v1296 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            let _ = ((0_i64.wrapping_add(2_i64)), 8_i64);
            return Some(if (l.v100 == 0_i64) { 1965 } else { 1966 });
        }
        1965 => {
            let _ = (l.v1255, l.v1215);
            let _ = (l.v1235, l.v1255);
            let _ = ((l.v1235.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v1294 as i64), 0_i64, l.v1235]);
            return Some(1966);
        }
        1966 => {
            l.v1212 = (l.v97.wrapping_add(15_i64));
            l.v1215 = (l.v1215.wrapping_add(1_i64));
            l.v138 = ((l.v97.wrapping_add(5_i64)) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v1217 as i64).wrapping_add(0_i64)), ((l.v138 as i64).wrapping_add((48_i64.wrapping_mul((l.v97.wrapping_add(6_i64)))))));
            return Some(1967);
        }
        1967 => {
            return Some(if true { 1968 } else { 3171 });
        }
        1968 => {
            return Some(1969);
        }
        1969 => {
            return Some(if true { 1970 } else { 2010 });
        }
        1970 => {
            return Some(1971);
        }
        1971 => {
            return Some(if ((l.v138 as i64) == ((l.v1217 as i64).wrapping_add(0_i64))) { 1972 } else { 2001 });
        }
        1972 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v1314);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v1314.wrapping_add((264_i64.wrapping_mul((l.v1315 as i64))))));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_97c9d0(&[l.v1255, 0_i64]);
            return Some(if (l.v1255 == -1_i64) { 1973 } else { 1974 });
        }
        1973 => {
            l.v1149 = 0_i64;
            l.v98 = ((((((l.v98 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v1152 = 0_i64;
            return Some(1989);
        }
        1974 => {
            l.v1147 = ((1117984489315730401_i64.wrapping_mul((((0_i64.wrapping_add(1_i64)).wrapping_sub((0_i64.wrapping_add(0_i64)))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v1147 as i64) < 4_i64) { 1975 } else { 1976 });
        }
        1975 => {
            l.v1147 = (3_i64 as u64);
            return Some(1976);
        }
        1976 => {
            l.v138 = ((5_i64.wrapping_mul(((8_i64.wrapping_mul((l.v1147 as i64))).wrapping_add(8_i64)))) as u64);
            l.v1148 = sub_308640(&[(l.v138 as i64), 8_i64]);
            return Some(if (l.v1148 == 0_i64) { 1977 } else { 1979 });
        }
        1977 => {
            return Some(3233);
        }
        1978 => {
            return Some(1979);
        }
        1979 => {
            l.v1149 = l.v1148;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v1148.wrapping_add(32_i64)), (l.v1255.wrapping_add(32_i64)));
            l.v1150 = (l.v1255 as i128);
            let _ = ((l.v1148.wrapping_add(16_i64)), (l.v1255.wrapping_add(16_i64)));
            let _ = (l.v1148, (l.v1150 as i64));
            let _ = (l.v1222, ((l.v1147 as i64).wrapping_add(1_i64)));
            let _ = ((l.v1222.wrapping_add(8_i64)), l.v1148);
            let _ = ((l.v1222.wrapping_add(16_i64)), 1_i64);
            l.v1151 = (_mm_loadu_si128(&[0_i64]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]));
            let _ = (0_i64, (l.v1151 as i64));
            l.v1152 = 1_i64;
            l.mm = 0_i64;
            return Some(1980);
        }
        1980 => {
            return Some(if true { 1981 } else { 1988 });
        }
        1981 => {
            let _ = sub_97c9d0(&[l.v1235, 0_i64]);
            return Some(if (l.v1235 == -1_i64) { 1983 } else { 1985 });
        }
        1982 => {
            l.mm = (l.mm as i64).wrapping_add(5_i64);
            return Some(1980);
        }
        1983 => {
            return Some(1988);
        }
        1984 => {
            return Some(1985);
        }
        1985 => {
            return Some(if (l.v1152 == l.v1222) { 1986 } else { 1987 });
        }
        1986 => {
            let _ = sub_1925a0(&[l.v1222, l.v1152, ({ let _ = ((1117984489315730401_i64.wrapping_mul((((0_i64.wrapping_add(1_i64)).wrapping_sub((0_i64.wrapping_add(0_i64)))).wrapping_shr((3_i64 as u32))))).wrapping_add(1_i64)); ({ let _ = 8_i64; 40_i64 }) })]);
            l.v1149 = (l.v1222.wrapping_add(8_i64));
            return Some(1987);
        }
        1987 => {
            let _ = ((l.v1149.wrapping_add((l.mm.wrapping_add(9_i64)))), (l.v1235.wrapping_add(32_i64)));
            l.v1154 = (_mm_loadu_si128(&[l.v1235]) as i128);
            let _ = ((l.v1149.wrapping_add((l.mm.wrapping_add(7_i64)))), _mm_loadu_si128(&[(l.v1235.wrapping_add(16_i64))]));
            let _ = ((l.v1149.wrapping_add((l.mm.wrapping_add(5_i64)))), (l.v1154 as i64));
            let _ = ((l.v1222.wrapping_add(16_i64)), 0_i64);
            return Some(1980);
        }
        1988 => {
            l.v98 = ((((((l.v98 as i64) >> 8) << 8) | (((if (l.v1222 == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(1989);
        }
        1989 => {
            let _ = qmemcpy(&[l.v1235, (0_i64.wrapping_add(1_i64)), 24_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 8_i64);
            let _ = sub_97cc40(&[l.v1255, l.v1235, l.v1149, l.v1152]);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v1255.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v1255);
            l.v1157 = l.v1282;
            return Some(if (l.v1282 == ((l.v1280 as i64).wrapping_add(1_i64))) { 1990 } else { 1991 });
        }
        1990 => {
            let _ = sub_193a20(&[((l.v1280 as i64).wrapping_add(8_i64)), 0_i64, l.v1155, l.v1255, (l.v1156 as i64)]);
            return Some(1991);
        }
        1991 => {
            l.v1158 = l.v1281;
            l.v1159 = (56_i64.wrapping_mul(l.v1157));
            l.v157 = ((l.v1296 as i64) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v1281.wrapping_add((l.v1159.wrapping_add(48_i64)))), (l.v1296 as i64));
            l.v1160 = (_mm_loadu_si128(&[(l.v1294 as i64)]) as i128);
            l.v1161 = (_mm_loadu_si128(&[0_i64]) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v1158.wrapping_add((l.v1159.wrapping_add(32_i64)))), _mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]));
            let _ = ((l.v1158.wrapping_add((l.v1159.wrapping_add(16_i64)))), (l.v1161 as i64));
            let _ = ((l.v1158.wrapping_add(l.v1159)), (l.v1160 as i64));
            l.v1282 = (l.v1157.wrapping_add(1_i64));
            return Some(if (l.v1152 != 0_i64) { 1992 } else { 1997 });
        }
        1992 => {
            l.v1162 = (l.v1149.wrapping_add(1_i64));
            return Some(1993);
        }
        1993 => {
            return Some(if ((l.v1162.wrapping_sub(1_i64)) != 0_i64) { 1994 } else { 1995 });
        }
        1994 => {
            return Some(1995);
        }
        1995 => {
            l.v1162 = (l.v1162 as i64).wrapping_add(5_i64);
            l.v1152 = (l.v1152 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v1152 != 0_i64) { 1993 } else { 1996 });
        }
        1996 => {
            return Some(1997);
        }
        1997 => {
            l.v97 = l.v1212;
            return Some(if ((l.v98 as i64) == 0_i64) { 1998 } else { 1999 });
        }
        1998 => {
            let _ = free(&[l.v1149]);
            l.v97 = l.v1212;
            return Some(1999);
        }
        1999 => {
            return Some(1855);
        }
        _ => None,
    }
}

// split-helper 51/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2000..2040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part50(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97c440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2000 => {
            return Some(2001);
        }
        2001 => {
            l.v710 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v710 as i64)) { 2002 } else { 2004 });
        }
        2002 => {
            return Some(3122);
        }
        2003 => {
            return Some(2004);
        }
        2004 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v711 = (((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v710 as i64))).wrapping_add(16_i64)))) as u64);
            return Some(if (((l.v1301 as i64).wrapping_add(1_i64)) <= (l.v711 as i64)) { 2005 } else { 2006 });
        }
        2005 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(2006);
        }
        2006 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v1207 as i64).wrapping_add(0_i64)), ((l.v138 as i64).wrapping_add(48_i64)));
            let _ = sub_97c440(&[l.v1235, 0_i64, ((l.v1301 as i64).wrapping_add((272_i64.wrapping_mul((l.v711 as i64))))), l.v1200]);
            return Some(if (l.v1235 != -2_i64) { 2007 } else { 2009 });
        }
        2007 => {
            return Some(2010);
        }
        2008 => {
            return Some(2009);
        }
        2009 => {
            l.v138 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            return Some(1969);
        }
        2010 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            l.v1233 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v712 = (_mm_loadu_si128(&[l.v1235]) as i128);
            l.v713 = (_mm_loadu_si128(&[(l.v1235.wrapping_add(16_i64))]) as i128);
            l.v714 = (_mm_loadu_si128(&[(l.v1235.wrapping_add(32_i64))]) as i128);
            l.v1232 = (0_i64 as i128);
            l.v1231 = ((l.v714 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v713 as i64));
            let _ = (0_i64, (l.v712 as i64));
            let _ = ((l.v715 as i64), sub_97d240(&[0_i64]));
            l.v1196 = (_mm_cvtsi128_si32(&[(l.v715 as i64)]) as i32);
            return Some(if ((l.v716 as i64) == 1_i64) { 2011 } else { 2013 });
        }
        2011 => {
            return Some(3171);
        }
        2012 => {
            return Some(2013);
        }
        2013 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), 0_i64);
            l.v718 = (0_i64 as u64);
            l.v1195 = 0_i64;
            return Some(2014);
        }
        2014 => {
            l.v719 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v719 as i64)) { 2015 } else { 2017 });
        }
        2015 => {
            return Some(3122);
        }
        2016 => {
            return Some(2017);
        }
        2017 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v720 = (((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v719 as i64))).wrapping_add(20_i64)))) as u64);
            return Some(if (((l.v1301 as i64).wrapping_add(1_i64)) <= (l.v720 as i64)) { 2018 } else { 2019 });
        }
        2018 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(2019);
        }
        2019 => {
            l.v6 = (((l.v1301 as i64).wrapping_add((272_i64.wrapping_mul((l.v720 as i64))))) as u64);
            return Some(match ((l.v138 as i64).wrapping_add(36_i64)) {
                0_i64 => 2021, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 2023, /* serde enum PrefabGen::Geo */
                2_i64 => 2037, /* serde enum PrefabGen::LoadObj */
                3_i64 => 2648, /* serde enum PrefabGen::Sprite */
                4_i64 => 2662, /* serde enum PrefabGen::Unknown */
                _ => 3170, /* unrecovered default arm at 0x91d800 */
            });
        }
        2020 => {
            return Some(2021);
        }
        2021 => {
            return Some(3125);
        }
        2022 => {
            return Some(2023);
        }
        2023 => {
            let _ = sub_97d390(&[l.v1235, 0_i64, (l.v6 as i64), l.v1200]);
            return Some(if (l.v1235 == -2_i64) { 2024 } else { 2026 });
        }
        2024 => {
            return Some(2548);
        }
        2025 => {
            return Some(2026);
        }
        2026 => {
            l.v721 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v721 as i64)) { 2027 } else { 2029 });
        }
        2027 => {
            return Some(3122);
        }
        2028 => {
            return Some(2029);
        }
        2029 => {
            l.v1203 = ((((((l.v1203 as i64) >> 8) << 8) | ((((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v721 as i64))).wrapping_add(24_i64)))) as u8) as i64))) as u64);
            return Some(if ((l.v1203 as i64) == 0_i64) { 2030 } else { 2032 });
        }
        2030 => {
            return Some(3125);
        }
        2031 => {
            return Some(2032);
        }
        2032 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v722 = (((l.v138 as i64).wrapping_add(32_i64)) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v722 as i64)) { 2033 } else { 2035 });
        }
        2033 => {
            return Some(1833);
        }
        2034 => {
            return Some(2035);
        }
        2035 => {
            l.v723 = (_mm_loadu_si128(&[(l.v1235.wrapping_add(24_i64))]) as i128);
            l.v1253 = ((((((l.v1253 as i64) >> 32) << 32) | (((l.v1235.wrapping_add(44_i64)) as u32) as i64))) as u64);
            l.v724 = (_mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v1235.wrapping_add(24_i64)), (l.v723 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v724 as i64));
            let _ = sub_97d920(&[l.v1255, l.v1235]);
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v1255.wrapping_add(8_i64)));
            l.v1187 = l.v1255;
            l.i1 = (l.v1255.wrapping_add(16_i64));
            l.v6 = (0_i64 as u64);
            return Some(2640);
        }
        2036 => {
            return Some(2037);
        }
        2037 => {
            return Some(match ((l.v6 as i64).wrapping_add(265_i64)) {
                0_i64 => 2039, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 2041, /* serde enum PrefabGen::Geo */
                2_i64 => 2153, /* serde enum PrefabGen::LoadObj */
                3_i64 => 2265, /* serde enum PrefabGen::Sprite */
                4_i64 => 2377, /* serde enum PrefabGen::Unknown */
                5_i64 => 2489, /* unrecovered variant at 0x91d800 */
                6_i64 => 2490, /* unrecovered variant at 0x91d800 */
                _ => 2646, /* unrecovered default arm at 0x91d800 */
            });
        }
        2038 => {
            return Some(2039);
        }
        2039 => {
            return Some(3125);
        }
        _ => None,
    }
}

// split-helper 52/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2040..2080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part51(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2040 => {
            return Some(2041);
        }
        2041 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2042 } else { 2072 });
        }
        2042 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2043 } else { 2071 });
        }
        2043 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v730 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v730 == 0_i64) { 2044 } else { 2045 });
        }
        2044 => {
            l.v730 = 4_i64;
            return Some(2045);
        }
        2045 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2046 } else { 2047 });
        }
        2046 => {
            l.v730 = 4_i64;
            return Some(2047);
        }
        2047 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v730);
            return Some(if ((l.v6 as i64) == 1_i64) { 2048 } else { 2049 });
        }
        2048 => {
            l.v731 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2050);
        }
        2049 => {
            l.v731 = (0_i64 as u64);
            return Some(2050);
        }
        2050 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2051 } else { 2052 });
        }
        2051 => {
            l.v791 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2053);
        }
        2052 => {
            l.v791 = (0_i64 as u64);
            return Some(2053);
        }
        2053 => {
            l.v809 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v809 as i64)) { 2054 } else { 2056 });
        }
        2054 => {
            return Some(1529);
        }
        2055 => {
            return Some(2056);
        }
        2056 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v810 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v811 = (((l.v810 as i64).wrapping_add((l.v791 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v809 as i64)) { 2057 } else { 2058 });
        }
        2057 => {
            l.v814 = (0_i64 != 0_i64);
            l.v813 = 0_i64;
            return Some(2059);
        }
        2058 => {
            l.v812 = (3_i64.wrapping_mul((l.v809 as i64)));
            l.v813 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v809 as i64))).wrapping_add(1_i64))));
            l.v814 = ((if ((l.v811 as i64) > (l.v1201.wrapping_add((l.v812.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2059);
        }
        2059 => {
            l.v909 = (l.v813.wrapping_add((l.v791 as i64)));
            return Some(if ((l.v814 as i64) != 0_i64) { 2060 } else { 2061 });
        }
        2060 => {
            l.v909 = 0_i64;
            return Some(2061);
        }
        2061 => {
            return Some(if ((l.v811 as i64) < (l.v791 as i64)) { 2062 } else { 2063 });
        }
        2062 => {
            l.v909 = 0_i64;
            return Some(2063);
        }
        2063 => {
            return Some(if (l.v813 == 0_i64) { 2064 } else { 2065 });
        }
        2064 => {
            l.v909 = 0_i64;
            return Some(2065);
        }
        2065 => {
            return Some(if (l.v909 != 0_i64) { 2066 } else { 2070 });
        }
        2066 => {
            l.v910 = (((l.v731 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64)))) as u64);
            l.v1205 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64));
            return Some(if (((l.v910 as i64) >= (l.v731 as i64)) && ((l.v910 as i64) <= (l.v810 as i64))) { 2067 } else { 2069 });
        }
        2067 => {
            l.v911 = ((l.v731 as i64).wrapping_add(l.v909));
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v912 as i64), 0_i64);
            return Some(2606);
        }
        2068 => {
            return Some(2069);
        }
        2069 => {
            return Some(2070);
        }
        2070 => {
            return Some(2071);
        }
        2071 => {
            return Some(2151);
        }
        2072 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2073 } else { 2102 });
        }
        2073 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v763 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v763 == 0_i64) { 2074 } else { 2075 });
        }
        2074 => {
            l.v763 = 4_i64;
            return Some(2075);
        }
        2075 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2076 } else { 2077 });
        }
        2076 => {
            l.v763 = 4_i64;
            return Some(2077);
        }
        2077 => {
            l.v1197 = (l.v763 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2078 } else { 2079 });
        }
        2078 => {
            l.v764 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2080);
        }
        2079 => {
            l.v764 = (0_i64 as u64);
            return Some(2080);
        }
        _ => None,
    }
}

// split-helper 53/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2080..2120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part52(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2080 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2081 } else { 2082 });
        }
        2081 => {
            l.v800 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2083);
        }
        2082 => {
            l.v800 = (0_i64 as u64);
            return Some(2083);
        }
        2083 => {
            l.v855 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v855 as i64)) { 2084 } else { 2086 });
        }
        2084 => {
            return Some(1529);
        }
        2085 => {
            return Some(2086);
        }
        2086 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v856 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v857 = (((l.v856 as i64).wrapping_add((l.v800 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v855 as i64)) { 2087 } else { 2088 });
        }
        2087 => {
            l.v860 = (0_i64 != 0_i64);
            l.v859 = 0_i64;
            return Some(2089);
        }
        2088 => {
            l.v858 = (3_i64.wrapping_mul((l.v855 as i64)));
            l.v859 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v855 as i64))).wrapping_add(1_i64))));
            l.v860 = ((if ((l.v857 as i64) > (l.v1201.wrapping_add((l.v858.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2089);
        }
        2089 => {
            l.v935 = (l.v859.wrapping_add((l.v800 as i64)));
            return Some(if ((l.v860 as i64) != 0_i64) { 2090 } else { 2091 });
        }
        2090 => {
            l.v935 = 0_i64;
            return Some(2091);
        }
        2091 => {
            return Some(if ((l.v857 as i64) < (l.v800 as i64)) { 2092 } else { 2093 });
        }
        2092 => {
            l.v935 = 0_i64;
            return Some(2093);
        }
        2093 => {
            return Some(if (l.v859 == 0_i64) { 2094 } else { 2095 });
        }
        2094 => {
            l.v935 = 0_i64;
            return Some(2095);
        }
        2095 => {
            l.v1187 = l.v935;
            return Some(if (l.v935 == 0_i64) { 2096 } else { 2098 });
        }
        2096 => {
            return Some(2548);
        }
        2097 => {
            return Some(2098);
        }
        2098 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)) as u64);
            return Some(if ((((l.v764 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)))) < (l.v764 as i64)) || (((l.v764 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)))) > (l.v856 as i64))) { 2099 } else { 2101 });
        }
        2099 => {
            return Some(2548);
        }
        2100 => {
            return Some(2101);
        }
        2101 => {
            l.v1187 = ((l.v764 as i64).wrapping_add(l.v935));
            return Some(2103);
        }
        2102 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2103);
        }
        2103 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v936 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v937 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v937 == 0_i64) { 2104 } else { 2105 });
        }
        2104 => {
            l.v937 = l.v936;
            return Some(2105);
        }
        2105 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2106 } else { 2107 });
        }
        2106 => {
            l.v937 = l.v936;
            return Some(2107);
        }
        2107 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v937);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2108 } else { 2109 });
        }
        2108 => {
            l.v938 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2110);
        }
        2109 => {
            l.v938 = (0_i64 as u64);
            return Some(2110);
        }
        2110 => {
            l.v939 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v939 as i64)) { 2111 } else { 2113 });
        }
        2111 => {
            return Some(1529);
        }
        2112 => {
            return Some(2113);
        }
        2113 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v940 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v941 = (((l.v940 as i64).wrapping_add((l.v938 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v939 as i64)) { 2114 } else { 2115 });
        }
        2114 => {
            l.v944 = (0_i64 != 0_i64);
            l.v943 = 0_i64;
            return Some(2116);
        }
        2115 => {
            l.v942 = (3_i64.wrapping_mul((l.v939 as i64)));
            l.v943 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v939 as i64))).wrapping_add(1_i64))));
            l.v944 = ((if ((l.v941 as i64) > (l.v1201.wrapping_add((l.v942.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2116);
        }
        2116 => {
            l.v945 = (l.v943.wrapping_add((l.v938 as i64)));
            return Some(if ((l.v944 as i64) != 0_i64) { 2117 } else { 2118 });
        }
        2117 => {
            l.v945 = 0_i64;
            return Some(2118);
        }
        2118 => {
            return Some(if ((l.v941 as i64) < (l.v938 as i64)) { 2119 } else { 2120 });
        }
        2119 => {
            l.v945 = 0_i64;
            return Some(2120);
        }
        _ => None,
    }
}

// split-helper 54/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2120..2160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part53(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2120 => {
            return Some(if (l.v943 == 0_i64) { 2121 } else { 2122 });
        }
        2121 => {
            l.v945 = 0_i64;
            return Some(2122);
        }
        2122 => {
            return Some(if (l.v945 != 0_i64) { 2123 } else { 2150 });
        }
        2123 => {
            l.v946 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v947 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v946 as i64).wrapping_add(l.v936)))) as u64);
            l.v1211 = (l.v946 as i64);
            l.v1205 = ((l.v947 as i64).wrapping_sub((l.v946 as i64)));
            return Some(if (((l.v947 as i64) >= (l.v946 as i64)) && ((l.v947 as i64) <= (l.v940 as i64))) { 2124 } else { 2149 });
        }
        2124 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v731 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v731 as i64) == 0_i64) { 2125 } else { 2126 });
        }
        2125 => {
            l.v731 = (4_i64 as u64);
            return Some(2126);
        }
        2126 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2127 } else { 2128 });
        }
        2127 => {
            l.v731 = (4_i64 as u64);
            return Some(2128);
        }
        2128 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2129 } else { 2130 });
        }
        2129 => {
            l.v948 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2131);
        }
        2130 => {
            l.v948 = (0_i64 as u64);
            return Some(2131);
        }
        2131 => {
            l.v1061 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1061 as i64)) { 2132 } else { 2134 });
        }
        2132 => {
            return Some(1529);
        }
        2133 => {
            return Some(2134);
        }
        2134 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1062 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1063 = (((l.v1062 as i64).wrapping_add((l.v948 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1061 as i64)) { 2135 } else { 2136 });
        }
        2135 => {
            l.v1066 = (0_i64 != 0_i64);
            l.v1065 = 0_i64;
            return Some(2137);
        }
        2136 => {
            l.v1064 = (3_i64.wrapping_mul((l.v1061 as i64)));
            l.v1065 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1061 as i64))).wrapping_add(1_i64))));
            l.v1066 = ((if ((l.v1063 as i64) > (l.v1201.wrapping_add((l.v1064.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2137);
        }
        2137 => {
            l.v1115 = (l.v1065.wrapping_add((l.v948 as i64)));
            return Some(if ((l.v1066 as i64) != 0_i64) { 2138 } else { 2139 });
        }
        2138 => {
            l.v1115 = 0_i64;
            return Some(2139);
        }
        2139 => {
            return Some(if ((l.v1063 as i64) < (l.v948 as i64)) { 2140 } else { 2141 });
        }
        2140 => {
            l.v1115 = 0_i64;
            return Some(2141);
        }
        2141 => {
            return Some(if (l.v1065 == 0_i64) { 2142 } else { 2143 });
        }
        2142 => {
            l.v1115 = 0_i64;
            return Some(2143);
        }
        2143 => {
            return Some(if (l.v1115 != 0_i64) { 2144 } else { 2148 });
        }
        2144 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1116 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v910 = ((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)) as u64);
            return Some(if ((((l.v1116 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)))) >= (l.v1116 as i64)) && (((l.v1116 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)))) <= (l.v1062 as i64))) { 2145 } else { 2147 });
        }
        2145 => {
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64)))));
            l.v911 = (l.v1211.wrapping_add(l.v945));
            l.v810 = (((l.v1116 as i64).wrapping_add(l.v1115)) as u64);
            let _ = ((l.v912 as i64), 0_i64);
            return Some(2606);
        }
        2146 => {
            return Some(2147);
        }
        2147 => {
            return Some(2148);
        }
        2148 => {
            return Some(2149);
        }
        2149 => {
            return Some(2150);
        }
        2150 => {
            return Some(2151);
        }
        2151 => {
            return Some(2548);
        }
        2152 => {
            return Some(2153);
        }
        2153 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2154 } else { 2184 });
        }
        2154 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2155 } else { 2183 });
        }
        2155 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v749 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v749 == 0_i64) { 2156 } else { 2157 });
        }
        2156 => {
            l.v749 = 4_i64;
            return Some(2157);
        }
        2157 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2158 } else { 2159 });
        }
        2158 => {
            l.v749 = 4_i64;
            return Some(2159);
        }
        2159 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v749);
            return Some(if ((l.v6 as i64) == 1_i64) { 2160 } else { 2161 });
        }
        _ => None,
    }
}

// split-helper 55/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2160..2200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part54(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2160 => {
            l.v731 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2162);
        }
        2161 => {
            l.v731 = (0_i64 as u64);
            return Some(2162);
        }
        2162 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2163 } else { 2164 });
        }
        2163 => {
            l.v793 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2165);
        }
        2164 => {
            l.v793 = (0_i64 as u64);
            return Some(2165);
        }
        2165 => {
            l.v820 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v820 as i64)) { 2166 } else { 2168 });
        }
        2166 => {
            return Some(1529);
        }
        2167 => {
            return Some(2168);
        }
        2168 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v810 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v821 = (((l.v810 as i64).wrapping_add((l.v793 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v820 as i64)) { 2169 } else { 2170 });
        }
        2169 => {
            l.v824 = (0_i64 != 0_i64);
            l.v823 = 0_i64;
            return Some(2171);
        }
        2170 => {
            l.v822 = (3_i64.wrapping_mul((l.v820 as i64)));
            l.v823 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v820 as i64))).wrapping_add(1_i64))));
            l.v824 = ((if ((l.v821 as i64) > (l.v1201.wrapping_add((l.v822.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2171);
        }
        2171 => {
            l.v915 = (l.v823.wrapping_add((l.v793 as i64)));
            return Some(if ((l.v824 as i64) != 0_i64) { 2172 } else { 2173 });
        }
        2172 => {
            l.v915 = 0_i64;
            return Some(2173);
        }
        2173 => {
            return Some(if ((l.v821 as i64) < (l.v793 as i64)) { 2174 } else { 2175 });
        }
        2174 => {
            l.v915 = 0_i64;
            return Some(2175);
        }
        2175 => {
            return Some(if (l.v823 == 0_i64) { 2176 } else { 2177 });
        }
        2176 => {
            l.v915 = 0_i64;
            return Some(2177);
        }
        2177 => {
            return Some(if (l.v915 != 0_i64) { 2178 } else { 2182 });
        }
        2178 => {
            l.v910 = (((l.v731 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64)))) as u64);
            l.v1205 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64));
            return Some(if (((l.v910 as i64) >= (l.v731 as i64)) && ((l.v910 as i64) <= (l.v810 as i64))) { 2179 } else { 2181 });
        }
        2179 => {
            l.v911 = ((l.v731 as i64).wrapping_add(l.v915));
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v912 as i64), 1_i64);
            return Some(2606);
        }
        2180 => {
            return Some(2181);
        }
        2181 => {
            return Some(2182);
        }
        2182 => {
            return Some(2183);
        }
        2183 => {
            return Some(2263);
        }
        2184 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2185 } else { 2214 });
        }
        2185 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v767 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v767 == 0_i64) { 2186 } else { 2187 });
        }
        2186 => {
            l.v767 = 4_i64;
            return Some(2187);
        }
        2187 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2188 } else { 2189 });
        }
        2188 => {
            l.v767 = 4_i64;
            return Some(2189);
        }
        2189 => {
            l.v1197 = (l.v767 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2190 } else { 2191 });
        }
        2190 => {
            l.v768 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2192);
        }
        2191 => {
            l.v768 = (0_i64 as u64);
            return Some(2192);
        }
        2192 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2193 } else { 2194 });
        }
        2193 => {
            l.v802 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2195);
        }
        2194 => {
            l.v802 = (0_i64 as u64);
            return Some(2195);
        }
        2195 => {
            l.v867 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v867 as i64)) { 2196 } else { 2198 });
        }
        2196 => {
            return Some(1529);
        }
        2197 => {
            return Some(2198);
        }
        2198 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v868 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v869 = (((l.v868 as i64).wrapping_add((l.v802 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v867 as i64)) { 2199 } else { 2200 });
        }
        2199 => {
            l.v872 = (0_i64 != 0_i64);
            l.v871 = 0_i64;
            return Some(2201);
        }
        _ => None,
    }
}

// split-helper 56/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2200..2240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part55(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2200 => {
            l.v870 = (3_i64.wrapping_mul((l.v867 as i64)));
            l.v871 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v867 as i64))).wrapping_add(1_i64))));
            l.v872 = ((if ((l.v869 as i64) > (l.v1201.wrapping_add((l.v870.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2201);
        }
        2201 => {
            l.v963 = (l.v871.wrapping_add((l.v802 as i64)));
            return Some(if ((l.v872 as i64) != 0_i64) { 2202 } else { 2203 });
        }
        2202 => {
            l.v963 = 0_i64;
            return Some(2203);
        }
        2203 => {
            return Some(if ((l.v869 as i64) < (l.v802 as i64)) { 2204 } else { 2205 });
        }
        2204 => {
            l.v963 = 0_i64;
            return Some(2205);
        }
        2205 => {
            return Some(if (l.v871 == 0_i64) { 2206 } else { 2207 });
        }
        2206 => {
            l.v963 = 0_i64;
            return Some(2207);
        }
        2207 => {
            l.v1187 = l.v963;
            return Some(if (l.v963 == 0_i64) { 2208 } else { 2210 });
        }
        2208 => {
            return Some(2548);
        }
        2209 => {
            return Some(2210);
        }
        2210 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)) as u64);
            return Some(if ((((l.v768 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)))) < (l.v768 as i64)) || (((l.v768 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(4_i64)))) > (l.v868 as i64))) { 2211 } else { 2213 });
        }
        2211 => {
            return Some(2548);
        }
        2212 => {
            return Some(2213);
        }
        2213 => {
            l.v1187 = ((l.v768 as i64).wrapping_add(l.v963));
            return Some(2215);
        }
        2214 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2215);
        }
        2215 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v964 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v965 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v965 == 0_i64) { 2216 } else { 2217 });
        }
        2216 => {
            l.v965 = l.v964;
            return Some(2217);
        }
        2217 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2218 } else { 2219 });
        }
        2218 => {
            l.v965 = l.v964;
            return Some(2219);
        }
        2219 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v965);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2220 } else { 2221 });
        }
        2220 => {
            l.v966 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2222);
        }
        2221 => {
            l.v966 = (0_i64 as u64);
            return Some(2222);
        }
        2222 => {
            l.v967 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v967 as i64)) { 2223 } else { 2225 });
        }
        2223 => {
            return Some(1529);
        }
        2224 => {
            return Some(2225);
        }
        2225 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v968 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v969 = (((l.v968 as i64).wrapping_add((l.v966 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v967 as i64)) { 2226 } else { 2227 });
        }
        2226 => {
            l.v972 = (0_i64 != 0_i64);
            l.v971 = 0_i64;
            return Some(2228);
        }
        2227 => {
            l.v970 = (3_i64.wrapping_mul((l.v967 as i64)));
            l.v971 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v967 as i64))).wrapping_add(1_i64))));
            l.v972 = ((if ((l.v969 as i64) > (l.v1201.wrapping_add((l.v970.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2228);
        }
        2228 => {
            l.v973 = (l.v971.wrapping_add((l.v966 as i64)));
            return Some(if ((l.v972 as i64) != 0_i64) { 2229 } else { 2230 });
        }
        2229 => {
            l.v973 = 0_i64;
            return Some(2230);
        }
        2230 => {
            return Some(if ((l.v969 as i64) < (l.v966 as i64)) { 2231 } else { 2232 });
        }
        2231 => {
            l.v973 = 0_i64;
            return Some(2232);
        }
        2232 => {
            return Some(if (l.v971 == 0_i64) { 2233 } else { 2234 });
        }
        2233 => {
            l.v973 = 0_i64;
            return Some(2234);
        }
        2234 => {
            return Some(if (l.v973 != 0_i64) { 2235 } else { 2262 });
        }
        2235 => {
            l.v974 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v975 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v974 as i64).wrapping_add(l.v964)))) as u64);
            l.v1211 = (l.v974 as i64);
            l.v1205 = ((l.v975 as i64).wrapping_sub((l.v974 as i64)));
            return Some(if (((l.v975 as i64) >= (l.v974 as i64)) && ((l.v975 as i64) <= (l.v968 as i64))) { 2236 } else { 2261 });
        }
        2236 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v731 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v731 as i64) == 0_i64) { 2237 } else { 2238 });
        }
        2237 => {
            l.v731 = (4_i64 as u64);
            return Some(2238);
        }
        2238 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2239 } else { 2240 });
        }
        2239 => {
            l.v731 = (4_i64 as u64);
            return Some(2240);
        }
        _ => None,
    }
}

// split-helper 57/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2240..2280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part56(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2240 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2241 } else { 2242 });
        }
        2241 => {
            l.v976 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2243);
        }
        2242 => {
            l.v976 = (0_i64 as u64);
            return Some(2243);
        }
        2243 => {
            l.v1073 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1073 as i64)) { 2244 } else { 2246 });
        }
        2244 => {
            return Some(1529);
        }
        2245 => {
            return Some(2246);
        }
        2246 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1074 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1075 = (((l.v1074 as i64).wrapping_add((l.v976 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1073 as i64)) { 2247 } else { 2248 });
        }
        2247 => {
            l.v1078 = (0_i64 != 0_i64);
            l.v1077 = 0_i64;
            return Some(2249);
        }
        2248 => {
            l.v1076 = (3_i64.wrapping_mul((l.v1073 as i64)));
            l.v1077 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1073 as i64))).wrapping_add(1_i64))));
            l.v1078 = ((if ((l.v1075 as i64) > (l.v1201.wrapping_add((l.v1076.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2249);
        }
        2249 => {
            l.v1119 = (l.v1077.wrapping_add((l.v976 as i64)));
            return Some(if ((l.v1078 as i64) != 0_i64) { 2250 } else { 2251 });
        }
        2250 => {
            l.v1119 = 0_i64;
            return Some(2251);
        }
        2251 => {
            return Some(if ((l.v1075 as i64) < (l.v976 as i64)) { 2252 } else { 2253 });
        }
        2252 => {
            l.v1119 = 0_i64;
            return Some(2253);
        }
        2253 => {
            return Some(if (l.v1077 == 0_i64) { 2254 } else { 2255 });
        }
        2254 => {
            l.v1119 = 0_i64;
            return Some(2255);
        }
        2255 => {
            return Some(if (l.v1119 != 0_i64) { 2256 } else { 2260 });
        }
        2256 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1120 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v910 = ((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)) as u64);
            return Some(if ((((l.v1120 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)))) >= (l.v1120 as i64)) && (((l.v1120 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(4_i64)))) <= (l.v1074 as i64))) { 2257 } else { 2259 });
        }
        2257 => {
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64)))));
            l.v911 = (l.v1211.wrapping_add(l.v973));
            l.v810 = (((l.v1120 as i64).wrapping_add(l.v1119)) as u64);
            let _ = ((l.v912 as i64), 1_i64);
            return Some(2606);
        }
        2258 => {
            return Some(2259);
        }
        2259 => {
            return Some(2260);
        }
        2260 => {
            return Some(2261);
        }
        2261 => {
            return Some(2262);
        }
        2262 => {
            return Some(2263);
        }
        2263 => {
            return Some(2548);
        }
        2264 => {
            return Some(2265);
        }
        2265 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2266 } else { 2296 });
        }
        2266 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2267 } else { 2295 });
        }
        2267 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v750 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v750 == 0_i64) { 2268 } else { 2269 });
        }
        2268 => {
            l.v750 = 8_i64;
            return Some(2269);
        }
        2269 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2270 } else { 2271 });
        }
        2270 => {
            l.v750 = 8_i64;
            return Some(2271);
        }
        2271 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v750);
            return Some(if ((l.v6 as i64) == 1_i64) { 2272 } else { 2273 });
        }
        2272 => {
            l.v731 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2274);
        }
        2273 => {
            l.v731 = (0_i64 as u64);
            return Some(2274);
        }
        2274 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2275 } else { 2276 });
        }
        2275 => {
            l.v794 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2277);
        }
        2276 => {
            l.v794 = (0_i64 as u64);
            return Some(2277);
        }
        2277 => {
            l.v825 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v825 as i64)) { 2278 } else { 2280 });
        }
        2278 => {
            return Some(1529);
        }
        2279 => {
            return Some(2280);
        }
        _ => None,
    }
}

// split-helper 58/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2280..2320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part57(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2280 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v810 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v826 = (((l.v810 as i64).wrapping_add((l.v794 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v825 as i64)) { 2281 } else { 2282 });
        }
        2281 => {
            l.v829 = (0_i64 != 0_i64);
            l.v828 = 0_i64;
            return Some(2283);
        }
        2282 => {
            l.v827 = (3_i64.wrapping_mul((l.v825 as i64)));
            l.v828 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v825 as i64))).wrapping_add(1_i64))));
            l.v829 = ((if ((l.v826 as i64) > (l.v1201.wrapping_add((l.v827.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2283);
        }
        2283 => {
            l.v916 = (l.v828.wrapping_add((l.v794 as i64)));
            return Some(if ((l.v829 as i64) != 0_i64) { 2284 } else { 2285 });
        }
        2284 => {
            l.v916 = 0_i64;
            return Some(2285);
        }
        2285 => {
            return Some(if ((l.v826 as i64) < (l.v794 as i64)) { 2286 } else { 2287 });
        }
        2286 => {
            l.v916 = 0_i64;
            return Some(2287);
        }
        2287 => {
            return Some(if (l.v828 == 0_i64) { 2288 } else { 2289 });
        }
        2288 => {
            l.v916 = 0_i64;
            return Some(2289);
        }
        2289 => {
            return Some(if (l.v916 != 0_i64) { 2290 } else { 2294 });
        }
        2290 => {
            l.v910 = (((l.v731 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(8_i64)))) as u64);
            l.v1205 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(8_i64));
            return Some(if (((l.v910 as i64) >= (l.v731 as i64)) && ((l.v910 as i64) <= (l.v810 as i64))) { 2291 } else { 2293 });
        }
        2291 => {
            l.v911 = ((l.v731 as i64).wrapping_add(l.v916));
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v912 as i64), 2_i64);
            return Some(2606);
        }
        2292 => {
            return Some(2293);
        }
        2293 => {
            return Some(2294);
        }
        2294 => {
            return Some(2295);
        }
        2295 => {
            return Some(2375);
        }
        2296 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2297 } else { 2326 });
        }
        2297 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v769 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v769 == 0_i64) { 2298 } else { 2299 });
        }
        2298 => {
            l.v769 = 8_i64;
            return Some(2299);
        }
        2299 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2300 } else { 2301 });
        }
        2300 => {
            l.v769 = 8_i64;
            return Some(2301);
        }
        2301 => {
            l.v1197 = (l.v769 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2302 } else { 2303 });
        }
        2302 => {
            l.v770 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2304);
        }
        2303 => {
            l.v770 = (0_i64 as u64);
            return Some(2304);
        }
        2304 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2305 } else { 2306 });
        }
        2305 => {
            l.v803 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2307);
        }
        2306 => {
            l.v803 = (0_i64 as u64);
            return Some(2307);
        }
        2307 => {
            l.v873 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v873 as i64)) { 2308 } else { 2310 });
        }
        2308 => {
            return Some(1529);
        }
        2309 => {
            return Some(2310);
        }
        2310 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v874 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v875 = (((l.v874 as i64).wrapping_add((l.v803 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v873 as i64)) { 2311 } else { 2312 });
        }
        2311 => {
            l.v878 = (0_i64 != 0_i64);
            l.v877 = 0_i64;
            return Some(2313);
        }
        2312 => {
            l.v876 = (3_i64.wrapping_mul((l.v873 as i64)));
            l.v877 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v873 as i64))).wrapping_add(1_i64))));
            l.v878 = ((if ((l.v875 as i64) > (l.v1201.wrapping_add((l.v876.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2313);
        }
        2313 => {
            l.v977 = (l.v877.wrapping_add((l.v803 as i64)));
            return Some(if ((l.v878 as i64) != 0_i64) { 2314 } else { 2315 });
        }
        2314 => {
            l.v977 = 0_i64;
            return Some(2315);
        }
        2315 => {
            return Some(if ((l.v875 as i64) < (l.v803 as i64)) { 2316 } else { 2317 });
        }
        2316 => {
            l.v977 = 0_i64;
            return Some(2317);
        }
        2317 => {
            return Some(if (l.v877 == 0_i64) { 2318 } else { 2319 });
        }
        2318 => {
            l.v977 = 0_i64;
            return Some(2319);
        }
        2319 => {
            l.v1187 = l.v977;
            return Some(if (l.v977 == 0_i64) { 2320 } else { 2322 });
        }
        _ => None,
    }
}

// split-helper 59/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2320..2360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part58(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2320 => {
            return Some(2548);
        }
        2321 => {
            return Some(2322);
        }
        2322 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)) as u64);
            return Some(if ((((l.v770 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)))) < (l.v770 as i64)) || (((l.v770 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)))) > (l.v874 as i64))) { 2323 } else { 2325 });
        }
        2323 => {
            return Some(2548);
        }
        2324 => {
            return Some(2325);
        }
        2325 => {
            l.v1187 = ((l.v770 as i64).wrapping_add(l.v977));
            return Some(2327);
        }
        2326 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2327);
        }
        2327 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v978 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v979 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v979 == 0_i64) { 2328 } else { 2329 });
        }
        2328 => {
            l.v979 = l.v978;
            return Some(2329);
        }
        2329 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2330 } else { 2331 });
        }
        2330 => {
            l.v979 = l.v978;
            return Some(2331);
        }
        2331 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v979);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2332 } else { 2333 });
        }
        2332 => {
            l.v980 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2334);
        }
        2333 => {
            l.v980 = (0_i64 as u64);
            return Some(2334);
        }
        2334 => {
            l.v981 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v981 as i64)) { 2335 } else { 2337 });
        }
        2335 => {
            return Some(1529);
        }
        2336 => {
            return Some(2337);
        }
        2337 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v982 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v983 = (((l.v982 as i64).wrapping_add((l.v980 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v981 as i64)) { 2338 } else { 2339 });
        }
        2338 => {
            l.v986 = (0_i64 != 0_i64);
            l.v985 = 0_i64;
            return Some(2340);
        }
        2339 => {
            l.v984 = (3_i64.wrapping_mul((l.v981 as i64)));
            l.v985 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v981 as i64))).wrapping_add(1_i64))));
            l.v986 = ((if ((l.v983 as i64) > (l.v1201.wrapping_add((l.v984.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2340);
        }
        2340 => {
            l.v987 = (l.v985.wrapping_add((l.v980 as i64)));
            return Some(if ((l.v986 as i64) != 0_i64) { 2341 } else { 2342 });
        }
        2341 => {
            l.v987 = 0_i64;
            return Some(2342);
        }
        2342 => {
            return Some(if ((l.v983 as i64) < (l.v980 as i64)) { 2343 } else { 2344 });
        }
        2343 => {
            l.v987 = 0_i64;
            return Some(2344);
        }
        2344 => {
            return Some(if (l.v985 == 0_i64) { 2345 } else { 2346 });
        }
        2345 => {
            l.v987 = 0_i64;
            return Some(2346);
        }
        2346 => {
            return Some(if (l.v987 != 0_i64) { 2347 } else { 2374 });
        }
        2347 => {
            l.v988 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v989 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v988 as i64).wrapping_add(l.v978)))) as u64);
            l.v1211 = (l.v988 as i64);
            l.v1205 = ((l.v989 as i64).wrapping_sub((l.v988 as i64)));
            return Some(if (((l.v989 as i64) >= (l.v988 as i64)) && ((l.v989 as i64) <= (l.v982 as i64))) { 2348 } else { 2373 });
        }
        2348 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v731 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v731 as i64) == 0_i64) { 2349 } else { 2350 });
        }
        2349 => {
            l.v731 = (8_i64 as u64);
            return Some(2350);
        }
        2350 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2351 } else { 2352 });
        }
        2351 => {
            l.v731 = (8_i64 as u64);
            return Some(2352);
        }
        2352 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2353 } else { 2354 });
        }
        2353 => {
            l.v990 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2355);
        }
        2354 => {
            l.v990 = (0_i64 as u64);
            return Some(2355);
        }
        2355 => {
            l.v1079 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1079 as i64)) { 2356 } else { 2358 });
        }
        2356 => {
            return Some(1529);
        }
        2357 => {
            return Some(2358);
        }
        2358 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1080 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1081 = (((l.v1080 as i64).wrapping_add((l.v990 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1079 as i64)) { 2359 } else { 2360 });
        }
        2359 => {
            l.v1084 = (0_i64 != 0_i64);
            l.v1083 = 0_i64;
            return Some(2361);
        }
        _ => None,
    }
}

// split-helper 60/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2360..2400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part59(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2360 => {
            l.v1082 = (3_i64.wrapping_mul((l.v1079 as i64)));
            l.v1083 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1079 as i64))).wrapping_add(1_i64))));
            l.v1084 = ((if ((l.v1081 as i64) > (l.v1201.wrapping_add((l.v1082.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2361);
        }
        2361 => {
            l.v1121 = (l.v1083.wrapping_add((l.v990 as i64)));
            return Some(if ((l.v1084 as i64) != 0_i64) { 2362 } else { 2363 });
        }
        2362 => {
            l.v1121 = 0_i64;
            return Some(2363);
        }
        2363 => {
            return Some(if ((l.v1081 as i64) < (l.v990 as i64)) { 2364 } else { 2365 });
        }
        2364 => {
            l.v1121 = 0_i64;
            return Some(2365);
        }
        2365 => {
            return Some(if (l.v1083 == 0_i64) { 2366 } else { 2367 });
        }
        2366 => {
            l.v1121 = 0_i64;
            return Some(2367);
        }
        2367 => {
            return Some(if (l.v1121 != 0_i64) { 2368 } else { 2372 });
        }
        2368 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1122 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v910 = ((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)) as u64);
            return Some(if ((((l.v1122 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)))) >= (l.v1122 as i64)) && (((l.v1122 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)))) <= (l.v1080 as i64))) { 2369 } else { 2371 });
        }
        2369 => {
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64)))));
            l.v911 = (l.v1211.wrapping_add(l.v987));
            l.v810 = (((l.v1122 as i64).wrapping_add(l.v1121)) as u64);
            let _ = ((l.v912 as i64), 2_i64);
            return Some(2606);
        }
        2370 => {
            return Some(2371);
        }
        2371 => {
            return Some(2372);
        }
        2372 => {
            return Some(2373);
        }
        2373 => {
            return Some(2374);
        }
        2374 => {
            return Some(2375);
        }
        2375 => {
            return Some(2548);
        }
        2376 => {
            return Some(2377);
        }
        2377 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2378 } else { 2408 });
        }
        2378 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2379 } else { 2407 });
        }
        2379 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v751 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v751 == 0_i64) { 2380 } else { 2381 });
        }
        2380 => {
            l.v751 = 8_i64;
            return Some(2381);
        }
        2381 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2382 } else { 2383 });
        }
        2382 => {
            l.v751 = 8_i64;
            return Some(2383);
        }
        2383 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v751);
            return Some(if ((l.v6 as i64) == 1_i64) { 2384 } else { 2385 });
        }
        2384 => {
            l.v731 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2386);
        }
        2385 => {
            l.v731 = (0_i64 as u64);
            return Some(2386);
        }
        2386 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2387 } else { 2388 });
        }
        2387 => {
            l.v795 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2389);
        }
        2388 => {
            l.v795 = (0_i64 as u64);
            return Some(2389);
        }
        2389 => {
            l.v830 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v830 as i64)) { 2390 } else { 2392 });
        }
        2390 => {
            return Some(1529);
        }
        2391 => {
            return Some(2392);
        }
        2392 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v810 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v831 = (((l.v810 as i64).wrapping_add((l.v795 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v830 as i64)) { 2393 } else { 2394 });
        }
        2393 => {
            l.v834 = (0_i64 != 0_i64);
            l.v833 = 0_i64;
            return Some(2395);
        }
        2394 => {
            l.v832 = (3_i64.wrapping_mul((l.v830 as i64)));
            l.v833 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v830 as i64))).wrapping_add(1_i64))));
            l.v834 = ((if ((l.v831 as i64) > (l.v1201.wrapping_add((l.v832.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2395);
        }
        2395 => {
            l.v917 = (l.v833.wrapping_add((l.v795 as i64)));
            return Some(if ((l.v834 as i64) != 0_i64) { 2396 } else { 2397 });
        }
        2396 => {
            l.v917 = 0_i64;
            return Some(2397);
        }
        2397 => {
            return Some(if ((l.v831 as i64) < (l.v795 as i64)) { 2398 } else { 2399 });
        }
        2398 => {
            l.v917 = 0_i64;
            return Some(2399);
        }
        2399 => {
            return Some(if (l.v833 == 0_i64) { 2400 } else { 2401 });
        }
        _ => None,
    }
}

// split-helper 61/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2400..2440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part60(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2400 => {
            l.v917 = 0_i64;
            return Some(2401);
        }
        2401 => {
            return Some(if (l.v917 != 0_i64) { 2402 } else { 2406 });
        }
        2402 => {
            l.v910 = (((l.v731 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(8_i64)))) as u64);
            l.v1205 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(8_i64));
            return Some(if (((l.v910 as i64) >= (l.v731 as i64)) && ((l.v910 as i64) <= (l.v810 as i64))) { 2403 } else { 2405 });
        }
        2403 => {
            l.v911 = ((l.v731 as i64).wrapping_add(l.v917));
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v912 as i64), 3_i64);
            return Some(2606);
        }
        2404 => {
            return Some(2405);
        }
        2405 => {
            return Some(2406);
        }
        2406 => {
            return Some(2407);
        }
        2407 => {
            return Some(2487);
        }
        2408 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2409 } else { 2438 });
        }
        2409 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v771 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v771 == 0_i64) { 2410 } else { 2411 });
        }
        2410 => {
            l.v771 = 8_i64;
            return Some(2411);
        }
        2411 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2412 } else { 2413 });
        }
        2412 => {
            l.v771 = 8_i64;
            return Some(2413);
        }
        2413 => {
            l.v1197 = (l.v771 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2414 } else { 2415 });
        }
        2414 => {
            l.v772 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2416);
        }
        2415 => {
            l.v772 = (0_i64 as u64);
            return Some(2416);
        }
        2416 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2417 } else { 2418 });
        }
        2417 => {
            l.v804 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2419);
        }
        2418 => {
            l.v804 = (0_i64 as u64);
            return Some(2419);
        }
        2419 => {
            l.v879 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v879 as i64)) { 2420 } else { 2422 });
        }
        2420 => {
            return Some(1529);
        }
        2421 => {
            return Some(2422);
        }
        2422 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v880 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v881 = (((l.v880 as i64).wrapping_add((l.v804 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v879 as i64)) { 2423 } else { 2424 });
        }
        2423 => {
            l.v884 = (0_i64 != 0_i64);
            l.v883 = 0_i64;
            return Some(2425);
        }
        2424 => {
            l.v882 = (3_i64.wrapping_mul((l.v879 as i64)));
            l.v883 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v879 as i64))).wrapping_add(1_i64))));
            l.v884 = ((if ((l.v881 as i64) > (l.v1201.wrapping_add((l.v882.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2425);
        }
        2425 => {
            l.v991 = (l.v883.wrapping_add((l.v804 as i64)));
            return Some(if ((l.v884 as i64) != 0_i64) { 2426 } else { 2427 });
        }
        2426 => {
            l.v991 = 0_i64;
            return Some(2427);
        }
        2427 => {
            return Some(if ((l.v881 as i64) < (l.v804 as i64)) { 2428 } else { 2429 });
        }
        2428 => {
            l.v991 = 0_i64;
            return Some(2429);
        }
        2429 => {
            return Some(if (l.v883 == 0_i64) { 2430 } else { 2431 });
        }
        2430 => {
            l.v991 = 0_i64;
            return Some(2431);
        }
        2431 => {
            l.v1187 = l.v991;
            return Some(if (l.v991 == 0_i64) { 2432 } else { 2434 });
        }
        2432 => {
            return Some(2548);
        }
        2433 => {
            return Some(2434);
        }
        2434 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)) as u64);
            return Some(if ((((l.v772 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)))) < (l.v772 as i64)) || (((l.v772 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(8_i64)))) > (l.v880 as i64))) { 2435 } else { 2437 });
        }
        2435 => {
            return Some(2548);
        }
        2436 => {
            return Some(2437);
        }
        2437 => {
            l.v1187 = ((l.v772 as i64).wrapping_add(l.v991));
            return Some(2439);
        }
        2438 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2439);
        }
        2439 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v992 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v993 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v993 == 0_i64) { 2440 } else { 2441 });
        }
        _ => None,
    }
}

// split-helper 62/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2440..2480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part61(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2440 => {
            l.v993 = l.v992;
            return Some(2441);
        }
        2441 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2442 } else { 2443 });
        }
        2442 => {
            l.v993 = l.v992;
            return Some(2443);
        }
        2443 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v993);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2444 } else { 2445 });
        }
        2444 => {
            l.v994 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2446);
        }
        2445 => {
            l.v994 = (0_i64 as u64);
            return Some(2446);
        }
        2446 => {
            l.v995 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v995 as i64)) { 2447 } else { 2449 });
        }
        2447 => {
            return Some(1529);
        }
        2448 => {
            return Some(2449);
        }
        2449 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v996 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v997 = (((l.v996 as i64).wrapping_add((l.v994 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v995 as i64)) { 2450 } else { 2451 });
        }
        2450 => {
            l.v1000 = (0_i64 != 0_i64);
            l.v999 = 0_i64;
            return Some(2452);
        }
        2451 => {
            l.v998 = (3_i64.wrapping_mul((l.v995 as i64)));
            l.v999 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v995 as i64))).wrapping_add(1_i64))));
            l.v1000 = ((if ((l.v997 as i64) > (l.v1201.wrapping_add((l.v998.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2452);
        }
        2452 => {
            l.v1001 = (l.v999.wrapping_add((l.v994 as i64)));
            return Some(if ((l.v1000 as i64) != 0_i64) { 2453 } else { 2454 });
        }
        2453 => {
            l.v1001 = 0_i64;
            return Some(2454);
        }
        2454 => {
            return Some(if ((l.v997 as i64) < (l.v994 as i64)) { 2455 } else { 2456 });
        }
        2455 => {
            l.v1001 = 0_i64;
            return Some(2456);
        }
        2456 => {
            return Some(if (l.v999 == 0_i64) { 2457 } else { 2458 });
        }
        2457 => {
            l.v1001 = 0_i64;
            return Some(2458);
        }
        2458 => {
            return Some(if (l.v1001 != 0_i64) { 2459 } else { 2486 });
        }
        2459 => {
            l.v1002 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v1003 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v1002 as i64).wrapping_add(l.v992)))) as u64);
            l.v1211 = (l.v1002 as i64);
            l.v1205 = ((l.v1003 as i64).wrapping_sub((l.v1002 as i64)));
            return Some(if (((l.v1003 as i64) >= (l.v1002 as i64)) && ((l.v1003 as i64) <= (l.v996 as i64))) { 2460 } else { 2485 });
        }
        2460 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v731 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v731 as i64) == 0_i64) { 2461 } else { 2462 });
        }
        2461 => {
            l.v731 = (8_i64 as u64);
            return Some(2462);
        }
        2462 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2463 } else { 2464 });
        }
        2463 => {
            l.v731 = (8_i64 as u64);
            return Some(2464);
        }
        2464 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2465 } else { 2466 });
        }
        2465 => {
            l.v1004 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2467);
        }
        2466 => {
            l.v1004 = (0_i64 as u64);
            return Some(2467);
        }
        2467 => {
            l.v1085 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1085 as i64)) { 2468 } else { 2470 });
        }
        2468 => {
            return Some(1529);
        }
        2469 => {
            return Some(2470);
        }
        2470 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1086 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1087 = (((l.v1086 as i64).wrapping_add((l.v1004 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1085 as i64)) { 2471 } else { 2472 });
        }
        2471 => {
            l.v1090 = (0_i64 != 0_i64);
            l.v1089 = 0_i64;
            return Some(2473);
        }
        2472 => {
            l.v1088 = (3_i64.wrapping_mul((l.v1085 as i64)));
            l.v1089 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1085 as i64))).wrapping_add(1_i64))));
            l.v1090 = ((if ((l.v1087 as i64) > (l.v1201.wrapping_add((l.v1088.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2473);
        }
        2473 => {
            l.v1123 = (l.v1089.wrapping_add((l.v1004 as i64)));
            return Some(if ((l.v1090 as i64) != 0_i64) { 2474 } else { 2475 });
        }
        2474 => {
            l.v1123 = 0_i64;
            return Some(2475);
        }
        2475 => {
            return Some(if ((l.v1087 as i64) < (l.v1004 as i64)) { 2476 } else { 2477 });
        }
        2476 => {
            l.v1123 = 0_i64;
            return Some(2477);
        }
        2477 => {
            return Some(if (l.v1089 == 0_i64) { 2478 } else { 2479 });
        }
        2478 => {
            l.v1123 = 0_i64;
            return Some(2479);
        }
        2479 => {
            return Some(if (l.v1123 != 0_i64) { 2480 } else { 2484 });
        }
        _ => None,
    }
}

// split-helper 63/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2480..2520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part62(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2480 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1124 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v910 = ((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)) as u64);
            return Some(if ((((l.v1124 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)))) >= (l.v1124 as i64)) && (((l.v1124 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(8_i64)))) <= (l.v1086 as i64))) { 2481 } else { 2483 });
        }
        2481 => {
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64)))));
            l.v911 = (l.v1211.wrapping_add(l.v1001));
            l.v810 = (((l.v1124 as i64).wrapping_add(l.v1123)) as u64);
            let _ = ((l.v912 as i64), 3_i64);
            return Some(2606);
        }
        2482 => {
            return Some(2483);
        }
        2483 => {
            return Some(2484);
        }
        2484 => {
            return Some(2485);
        }
        2485 => {
            return Some(2486);
        }
        2486 => {
            return Some(2487);
        }
        2487 => {
            return Some(2548);
        }
        2488 => {
            return Some(2489);
        }
        2489 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(2490);
        }
        2490 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2491 } else { 2523 });
        }
        2491 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 == 0_i64) { 2492 } else { 2494 });
        }
        2492 => {
            return Some(2548);
        }
        2493 => {
            return Some(2494);
        }
        2494 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v752 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v752 == 0_i64) { 2495 } else { 2496 });
        }
        2495 => {
            l.v752 = 16_i64;
            return Some(2496);
        }
        2496 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2497 } else { 2498 });
        }
        2497 => {
            l.v752 = 16_i64;
            return Some(2498);
        }
        2498 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v752);
            return Some(if ((l.v6 as i64) == 1_i64) { 2499 } else { 2500 });
        }
        2499 => {
            l.v731 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2501);
        }
        2500 => {
            l.v731 = (0_i64 as u64);
            return Some(2501);
        }
        2501 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2502 } else { 2503 });
        }
        2502 => {
            l.v796 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2504);
        }
        2503 => {
            l.v796 = (0_i64 as u64);
            return Some(2504);
        }
        2504 => {
            l.v835 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v835 as i64)) { 2505 } else { 2507 });
        }
        2505 => {
            return Some(1529);
        }
        2506 => {
            return Some(2507);
        }
        2507 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v810 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v836 = (((l.v810 as i64).wrapping_add((l.v796 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v835 as i64)) { 2508 } else { 2509 });
        }
        2508 => {
            l.v839 = (0_i64 != 0_i64);
            l.v838 = 0_i64;
            return Some(2510);
        }
        2509 => {
            l.v837 = (3_i64.wrapping_mul((l.v835 as i64)));
            l.v838 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v835 as i64))).wrapping_add(1_i64))));
            l.v839 = ((if ((l.v836 as i64) > (l.v1201.wrapping_add((l.v837.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2510);
        }
        2510 => {
            l.v918 = (l.v838.wrapping_add((l.v796 as i64)));
            return Some(if ((l.v839 as i64) != 0_i64) { 2511 } else { 2512 });
        }
        2511 => {
            l.v918 = 0_i64;
            return Some(2512);
        }
        2512 => {
            return Some(if ((l.v836 as i64) < (l.v796 as i64)) { 2513 } else { 2514 });
        }
        2513 => {
            l.v918 = 0_i64;
            return Some(2514);
        }
        2514 => {
            return Some(if (l.v838 == 0_i64) { 2515 } else { 2516 });
        }
        2515 => {
            l.v918 = 0_i64;
            return Some(2516);
        }
        2516 => {
            return Some(if (l.v918 == 0_i64) { 2517 } else { 2519 });
        }
        2517 => {
            return Some(2548);
        }
        2518 => {
            return Some(2519);
        }
        2519 => {
            l.v910 = (((l.v731 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(16_i64)))) as u64);
            l.v1205 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(16_i64));
            return Some(if (((l.v910 as i64) < (l.v731 as i64)) || ((l.v910 as i64) > (l.v810 as i64))) { 2520 } else { 2522 });
        }
        _ => None,
    }
}

// split-helper 64/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2520..2560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part63(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2520 => {
            return Some(2548);
        }
        2521 => {
            return Some(2522);
        }
        2522 => {
            l.v911 = ((l.v731 as i64).wrapping_add(l.v918));
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v912 as i64), 4_i64);
            return Some(2605);
        }
        2523 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2524 } else { 2553 });
        }
        2524 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v773 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v773 == 0_i64) { 2525 } else { 2526 });
        }
        2525 => {
            l.v773 = 16_i64;
            return Some(2526);
        }
        2526 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2527 } else { 2528 });
        }
        2527 => {
            l.v773 = 16_i64;
            return Some(2528);
        }
        2528 => {
            l.v1197 = (l.v773 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2529 } else { 2530 });
        }
        2529 => {
            l.v774 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2531);
        }
        2530 => {
            l.v774 = (0_i64 as u64);
            return Some(2531);
        }
        2531 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2532 } else { 2533 });
        }
        2532 => {
            l.v805 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2534);
        }
        2533 => {
            l.v805 = (0_i64 as u64);
            return Some(2534);
        }
        2534 => {
            l.v885 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v885 as i64)) { 2535 } else { 2537 });
        }
        2535 => {
            return Some(1529);
        }
        2536 => {
            return Some(2537);
        }
        2537 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v886 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v887 = (((l.v886 as i64).wrapping_add((l.v805 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v885 as i64)) { 2538 } else { 2539 });
        }
        2538 => {
            l.v890 = (0_i64 != 0_i64);
            l.v889 = 0_i64;
            return Some(2540);
        }
        2539 => {
            l.v888 = (3_i64.wrapping_mul((l.v885 as i64)));
            l.v889 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v885 as i64))).wrapping_add(1_i64))));
            l.v890 = ((if ((l.v887 as i64) > (l.v1201.wrapping_add((l.v888.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2540);
        }
        2540 => {
            l.v1005 = (l.v889.wrapping_add((l.v805 as i64)));
            return Some(if ((l.v890 as i64) != 0_i64) { 2541 } else { 2542 });
        }
        2541 => {
            l.v1005 = 0_i64;
            return Some(2542);
        }
        2542 => {
            return Some(if ((l.v887 as i64) < (l.v805 as i64)) { 2543 } else { 2544 });
        }
        2543 => {
            l.v1005 = 0_i64;
            return Some(2544);
        }
        2544 => {
            return Some(if (l.v889 == 0_i64) { 2545 } else { 2546 });
        }
        2545 => {
            l.v1005 = 0_i64;
            return Some(2546);
        }
        2546 => {
            l.v1187 = l.v1005;
            return Some(if ((l.v1005 == 0_i64) || (({ let _ = ({ l.v1199 = ((l.v6 as i64).wrapping_add(240_i64)); (l.v1199 as i64) }); ({ let _ = ({ l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(16_i64)) as u64); (l.v1214 as i64) }); (((l.v774 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(16_i64)))) < (l.v774 as i64)) }) }) || (((l.v774 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(16_i64)))) > (l.v886 as i64)))) { 2547 } else { 2552 });
        }
        2547 => {
            return Some(2548);
        }
        2548 => {
            return Some(if ((l.v718 as i64) != 0_i64) { 2549 } else { 2550 });
        }
        2549 => {
            let _ = free(&[(l.v1216.wrapping_add(0_i64))]);
            return Some(2550);
        }
        2550 => {
            l.v138 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            return Some(1971);
        }
        2551 => {
            return Some(2552);
        }
        2552 => {
            l.v1187 = ((l.v774 as i64).wrapping_add(l.v1005));
            return Some(2554);
        }
        2553 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2554);
        }
        2554 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v1006 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v1007 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v1007 == 0_i64) { 2555 } else { 2556 });
        }
        2555 => {
            l.v1007 = l.v1006;
            return Some(2556);
        }
        2556 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2557 } else { 2558 });
        }
        2557 => {
            l.v1007 = l.v1006;
            return Some(2558);
        }
        2558 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v1007);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2559 } else { 2560 });
        }
        2559 => {
            l.v1008 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2561);
        }
        _ => None,
    }
}

// split-helper 65/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2560..2600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part64(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2560 => {
            l.v1008 = (0_i64 as u64);
            return Some(2561);
        }
        2561 => {
            l.v1009 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1009 as i64)) { 2562 } else { 2564 });
        }
        2562 => {
            return Some(1529);
        }
        2563 => {
            return Some(2564);
        }
        2564 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1010 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1011 = (((l.v1010 as i64).wrapping_add((l.v1008 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1009 as i64)) { 2565 } else { 2566 });
        }
        2565 => {
            l.v1014 = (0_i64 != 0_i64);
            l.v1013 = 0_i64;
            return Some(2567);
        }
        2566 => {
            l.v1012 = (3_i64.wrapping_mul((l.v1009 as i64)));
            l.v1013 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1009 as i64))).wrapping_add(1_i64))));
            l.v1014 = ((if ((l.v1011 as i64) > (l.v1201.wrapping_add((l.v1012.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2567);
        }
        2567 => {
            l.v1015 = (l.v1013.wrapping_add((l.v1008 as i64)));
            return Some(if ((l.v1014 as i64) != 0_i64) { 2568 } else { 2569 });
        }
        2568 => {
            l.v1015 = 0_i64;
            return Some(2569);
        }
        2569 => {
            return Some(if ((l.v1011 as i64) < (l.v1008 as i64)) { 2570 } else { 2571 });
        }
        2570 => {
            l.v1015 = 0_i64;
            return Some(2571);
        }
        2571 => {
            return Some(if (l.v1013 == 0_i64) { 2572 } else { 2573 });
        }
        2572 => {
            l.v1015 = 0_i64;
            return Some(2573);
        }
        2573 => {
            return Some(if (l.v1015 == 0_i64) { 2574 } else { 2576 });
        }
        2574 => {
            return Some(2548);
        }
        2575 => {
            return Some(2576);
        }
        2576 => {
            l.v1016 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v1017 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v1016 as i64).wrapping_add(l.v1006)))) as u64);
            l.v1211 = (l.v1016 as i64);
            l.v1205 = ((l.v1017 as i64).wrapping_sub((l.v1016 as i64)));
            return Some(if (((l.v1017 as i64) < (l.v1016 as i64)) || ((l.v1017 as i64) > (l.v1010 as i64))) { 2577 } else { 2579 });
        }
        2577 => {
            return Some(2548);
        }
        2578 => {
            return Some(2579);
        }
        2579 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v731 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v731 as i64) == 0_i64) { 2580 } else { 2581 });
        }
        2580 => {
            l.v731 = (16_i64 as u64);
            return Some(2581);
        }
        2581 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2582 } else { 2583 });
        }
        2582 => {
            l.v731 = (16_i64 as u64);
            return Some(2583);
        }
        2583 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2584 } else { 2585 });
        }
        2584 => {
            l.v1018 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2586);
        }
        2585 => {
            l.v1018 = (0_i64 as u64);
            return Some(2586);
        }
        2586 => {
            l.v1091 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1091 as i64)) { 2587 } else { 2589 });
        }
        2587 => {
            return Some(1529);
        }
        2588 => {
            return Some(2589);
        }
        2589 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1092 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1093 = (((l.v1092 as i64).wrapping_add((l.v1018 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1091 as i64)) { 2590 } else { 2591 });
        }
        2590 => {
            l.v1096 = (0_i64 != 0_i64);
            l.v1095 = 0_i64;
            return Some(2592);
        }
        2591 => {
            l.v1094 = (3_i64.wrapping_mul((l.v1091 as i64)));
            l.v1095 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1091 as i64))).wrapping_add(1_i64))));
            l.v1096 = ((if ((l.v1093 as i64) > (l.v1201.wrapping_add((l.v1094.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2592);
        }
        2592 => {
            l.v1125 = (l.v1095.wrapping_add((l.v1018 as i64)));
            return Some(if ((l.v1096 as i64) != 0_i64) { 2593 } else { 2594 });
        }
        2593 => {
            l.v1125 = 0_i64;
            return Some(2594);
        }
        2594 => {
            return Some(if ((l.v1093 as i64) < (l.v1018 as i64)) { 2595 } else { 2596 });
        }
        2595 => {
            l.v1125 = 0_i64;
            return Some(2596);
        }
        2596 => {
            return Some(if (l.v1095 == 0_i64) { 2597 } else { 2598 });
        }
        2597 => {
            l.v1125 = 0_i64;
            return Some(2598);
        }
        2598 => {
            return Some(if (l.v1125 == 0_i64) { 2599 } else { 2601 });
        }
        2599 => {
            return Some(2548);
        }
        _ => None,
    }
}

// split-helper 66/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2600..2640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part65(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_929980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97df40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e2a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2600 => {
            return Some(2601);
        }
        2601 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1126 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v910 = ((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(16_i64)) as u64);
            return Some(if ((((l.v1126 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(16_i64)))) < (l.v1126 as i64)) || (((l.v1126 as i64).wrapping_add((((l.v731 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(16_i64)))) > (l.v1092 as i64))) { 2602 } else { 2604 });
        }
        2602 => {
            return Some(2548);
        }
        2603 => {
            return Some(2604);
        }
        2604 => {
            let _ = (((l.v912 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64)))));
            l.v911 = (l.v1211.wrapping_add(l.v1015));
            l.v810 = (((l.v1126 as i64).wrapping_add(l.v1125)) as u64);
            let _ = ((l.v912 as i64), 4_i64);
            return Some(2605);
        }
        2605 => {
            return Some(2606);
        }
        2606 => {
            l.v919 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v919 as i64)) { 2607 } else { 2609 });
        }
        2607 => {
            return Some(3122);
        }
        2608 => {
            return Some(2609);
        }
        2609 => {
            l.v1203 = ((((((l.v1203 as i64) >> 8) << 8) | ((((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v919 as i64))).wrapping_add(24_i64)))) as u8) as i64))) as u64);
            return Some(if ((l.v1203 as i64) == 0_i64) { 2610 } else { 2612 });
        }
        2610 => {
            return Some(3125);
        }
        2611 => {
            return Some(2612);
        }
        2612 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v722 = (((l.v138 as i64).wrapping_add(32_i64)) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v722 as i64)) { 2613 } else { 2615 });
        }
        2613 => {
            return Some(1833);
        }
        2614 => {
            return Some(2615);
        }
        2615 => {
            let _ = (l.v1255, (l.v912 as i64));
            let _ = ((l.v1255.wrapping_add(16_i64)), l.v911);
            let _ = ((l.v1255.wrapping_add(24_i64)), l.v1205);
            let _ = ((l.v1255.wrapping_add(32_i64)), ((l.v1198 as i64).wrapping_add(0_i64)));
            let _ = ((l.v1255.wrapping_add(40_i64)), 2_i64);
            let _ = ((l.v1255.wrapping_add(44_i64)), (l.v1253 as i64));
            let _ = ((l.v1255.wrapping_add(48_i64)), (l.v810 as i64));
            let _ = ((l.v1255.wrapping_add(56_i64)), (l.v910 as i64));
            let _ = (l.v1255, (l.v731 as i64));
            let _ = (l.v1255, l.v1187);
            let _ = (l.v1255, (l.v1214 as i64));
            let _ = (l.v1255, (l.v1197 as i64));
            let _ = (l.v1255, l.v1199);
            let _ = (((l.v1255 as u32) as i64), 0_i64);
            let _ = ((((l.v1255 as u64) >> 32) as i64), l.v1285);
            let _ = sub_97df40(&[l.v1235, l.v1255]);
            return Some(if (((l.v1235.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 2616 } else { 2638 });
        }
        2616 => {
            l.v1198 = ((l.v1235.wrapping_add(16_i64)) as i128);
            let _ = sub_97e2a0(&[0_i64, l.v1255]);
            l.v920 = (((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 2617 } else { 2618 });
        }
        2617 => {
            l.v920 = (-1_i64 as u64);
            return Some(2618);
        }
        2618 => {
            l.v921 = 4_i64;
            return Some(if ((l.v920 as i64) >= 5_i64) { 2619 } else { 2620 });
        }
        2619 => {
            l.v921 = (l.v920 as i64);
            return Some(2620);
        }
        2620 => {
            return Some(if (((16_i64.wrapping_mul(l.v921)) > 9223372036854775792_i64) || ((l.v920 as i64) > (l.v1224 as i64))) { 2621 } else { 2623 });
        }
        2621 => {
            return Some(3188);
        }
        2622 => {
            return Some(2623);
        }
        2623 => {
            l.v922 = sub_308640(&[(16_i64.wrapping_mul(l.v921)), 16_i64]);
            return Some(if (l.v922 == 0_i64) { 2624 } else { 2626 });
        }
        2624 => {
            let _ = sub_16c973(&[16_i64, (16_i64.wrapping_mul(l.v921))]);
            let _ = sub_929980(&[l.v1176, l.v1177, (l.v1174 as i64), l.v1175]);
            return None;
        }
        2625 => {
            return Some(2626);
        }
        2626 => {
            l.v923 = l.v922;
            let _ = (l.v922, (l.v1198 as i64));
            l.v1219 = l.v921;
            l.v1220 = l.v922;
            l.v1221 = 1_i64;
            let _ = (0_i64, l.v1255);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1255);
            l.v924 = (_mm_loadu_si128(&[l.v1255]) as i128);
            l.v925 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(16_i64))]) as i128);
            l.v926 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(32_i64))]) as i128);
            let _ = (0_i64, (l.v1255.wrapping_add(48_i64)));
            let _ = ((l.v1235.wrapping_add(32_i64)), (l.v926 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v925 as i64));
            let _ = (l.v1235, (l.v924 as i64));
            l.i1 = 1_i64;
            l.nn = 0_i64;
            return Some(2627);
        }
        2627 => {
            return Some(if true { 2628 } else { 2637 });
        }
        2628 => {
            let _ = sub_97df40(&[0_i64, l.v1235]);
            return Some(if (((0_i64.wrapping_add(0_i64)) & 1_i64) == 0_i64) { 2630 } else { 2632 });
        }
        2629 => {
            l.nn = (l.nn as i64).wrapping_add(16_i64);
            return Some(2627);
        }
        2630 => {
            return Some(2637);
        }
        2631 => {
            return Some(2632);
        }
        2632 => {
            l.v1198 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(if (l.i1 == l.v1219) { 2633 } else { 2636 });
        }
        2633 => {
            let _ = sub_97e2a0(&[l.v1222, l.v1235]);
            l.v928 = (l.v1222.wrapping_add(1_i64));
            return Some(if (l.v1222 == -1_i64) { 2634 } else { 2635 });
        }
        2634 => {
            l.v928 = -1_i64;
            return Some(2635);
        }
        2635 => {
            let _ = sub_1925a0(&[l.v1219, l.i1, l.v928, 16_i64, 16_i64]);
            l.v923 = l.v1220;
            return Some(2636);
        }
        2636 => {
            let _ = ((l.v923.wrapping_add((l.nn.wrapping_add(16_i64)))), _mm_load_si128(&[(l.v1198 as i64)]));
            l.v1221 = 0_i64;
            return Some(2627);
        }
        2637 => {
            l.v1187 = l.v1219;
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v1220);
            l.v6 = (1_i64 as u64);
            return Some(2639);
        }
        2638 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), 16_i64);
            l.v6 = (1_i64 as u64);
            l.v1187 = 0_i64;
            l.i1 = 0_i64;
            return Some(2639);
        }
        2639 => {
            return Some(2640);
        }
        _ => None,
    }
}

// split-helper 67/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2640..2680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part66(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1939b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2640 => {
            return Some(if (l.v1195 != 0_i64) { 2641 } else { 2642 });
        }
        2641 => {
            l.v726 = l.v1195;
            l.v784 = (((l.v1216.wrapping_add(0_i64)).wrapping_add((l.v1195.wrapping_sub(1_i64)))) as i128);
            l.v785 = ((l.v1296 as i64) as i128);
            let _ = (((l.v785 as i64).wrapping_add(0_i64)), fmaxf(&[(l.v1296 as i64), ((l.v784 as i64).wrapping_add(0_i64))]));
            l.v786 = (_mm_cmpunord_ss(&[(l.v784 as i64), (l.v784 as i64)]) as i128);
            l.v1296 = ((((((l.v1296 as i64) >> 32) << 32) | ((((((l.v786 as i64).wrapping_add(0_i64)) & (l.v1296 as i64)) | (_mm_andnot_ps(&[(l.v786 as i64), (l.v785 as i64)]).wrapping_add(0_i64))) as u32) as i64))) as u64);
            return Some(2642);
        }
        2642 => {
            l.v787 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == (0_i64.wrapping_add(1_i64))) { 2643 } else { 2644 });
        }
        2643 => {
            let _ = sub_1939b0(&[(0_i64.wrapping_add(1_i64)), l.v727, l.v725, l.v726]);
            return Some(2644);
        }
        2644 => {
            l.v788 = (((l.v1203 as i64).wrapping_sub(1_i64)) as i8);
            l.v789 = (0_i64.wrapping_add(2_i64));
            l.v790 = (l.v787.wrapping_shl((6_i64 as u32)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(l.v790)), (l.v718 as i64));
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(8_i64)))), (l.v1216.wrapping_add(0_i64)));
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(16_i64)))), l.v1195);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(24_i64)))), (l.v6 as i64));
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(28_i64)))), l.v1286);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(32_i64)))), l.v1187);
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(40_i64)))), ((l.v1198 as i64).wrapping_add(0_i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(48_i64)))), l.i1);
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(56_i64)))), (l.v722 as i64));
            let _ = ((l.v789.wrapping_add((l.v790.wrapping_add(60_i64)))), (l.v788 as i64));
            l.v98 = ((l.v787.wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v98 as i64));
            l.v138 = (((l.v1207 as i64).wrapping_add(0_i64)) as u64);
            return Some(2646);
        }
        2645 => {
            return Some(2646);
        }
        2646 => {
            return Some(3170);
        }
        2647 => {
            return Some(2648);
        }
        2648 => {
            let _ = sub_97d390(&[l.v1235, 0_i64, (l.v6 as i64), l.v1200]);
            return Some(if (l.v1235 == -2_i64) { 2649 } else { 2651 });
        }
        2649 => {
            return Some(2548);
        }
        2650 => {
            return Some(2651);
        }
        2651 => {
            l.v781 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v781 as i64)) { 2652 } else { 2654 });
        }
        2652 => {
            return Some(3122);
        }
        2653 => {
            return Some(2654);
        }
        2654 => {
            l.v1203 = ((((((l.v1203 as i64) >> 8) << 8) | ((((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v781 as i64))).wrapping_add(24_i64)))) as u8) as i64))) as u64);
            return Some(if ((l.v1203 as i64) == 0_i64) { 2655 } else { 2657 });
        }
        2655 => {
            return Some(3125);
        }
        2656 => {
            return Some(2657);
        }
        2657 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v722 = (((l.v138 as i64).wrapping_add(32_i64)) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v722 as i64)) { 2658 } else { 2660 });
        }
        2658 => {
            return Some(1833);
        }
        2659 => {
            return Some(2660);
        }
        2660 => {
            l.v782 = (_mm_loadu_si128(&[(l.v1235.wrapping_add(24_i64))]) as i128);
            l.v1253 = ((((((l.v1253 as i64) >> 32) << 32) | (((l.v1235.wrapping_add(44_i64)) as u32) as i64))) as u64);
            l.v783 = (_mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v1235.wrapping_add(24_i64)), (l.v782 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v783 as i64));
            let _ = sub_97d920(&[l.v1255, l.v1235]);
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v1255.wrapping_add(8_i64)));
            l.v1187 = l.v1255;
            l.i1 = (l.v1255.wrapping_add(16_i64));
            l.v6 = (2_i64 as u64);
            return Some(2640);
        }
        2661 => {
            return Some(2662);
        }
        2662 => {
            return Some(match ((l.v6 as i64).wrapping_add(265_i64)) {
                0_i64 => 2664, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 2666, /* serde enum PrefabGen::Geo */
                2_i64 => 2778, /* serde enum PrefabGen::LoadObj */
                3_i64 => 2890, /* serde enum PrefabGen::Sprite */
                4_i64 => 3002, /* serde enum PrefabGen::Unknown */
                5_i64 => 3162, /* unrecovered variant at 0x91d800 */
                6_i64 => 3163, /* unrecovered variant at 0x91d800 */
                _ => 3168, /* unrecovered default arm at 0x91d800 */
            });
        }
        2663 => {
            return Some(2664);
        }
        2664 => {
            return Some(3125);
        }
        2665 => {
            return Some(2666);
        }
        2666 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2667 } else { 2697 });
        }
        2667 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2668 } else { 2696 });
        }
        2668 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v732 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v732 == 0_i64) { 2669 } else { 2670 });
        }
        2669 => {
            l.v732 = 1_i64;
            return Some(2670);
        }
        2670 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2671 } else { 2672 });
        }
        2671 => {
            l.v732 = 1_i64;
            return Some(2672);
        }
        2672 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v732);
            return Some(if ((l.v6 as i64) == 1_i64) { 2673 } else { 2674 });
        }
        2673 => {
            l.v733 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2675);
        }
        2674 => {
            l.v733 = (0_i64 as u64);
            return Some(2675);
        }
        2675 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2676 } else { 2677 });
        }
        2676 => {
            l.v792 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2678);
        }
        2677 => {
            l.v792 = (0_i64 as u64);
            return Some(2678);
        }
        2678 => {
            l.v815 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v815 as i64)) { 2679 } else { 2681 });
        }
        2679 => {
            return Some(1529);
        }
        _ => None,
    }
}

// split-helper 68/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2680..2720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part67(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2680 => {
            return Some(2681);
        }
        2681 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v759 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v816 = (((l.v759 as i64).wrapping_add((l.v792 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v815 as i64)) { 2682 } else { 2683 });
        }
        2682 => {
            l.v819 = (0_i64 != 0_i64);
            l.v818 = 0_i64;
            return Some(2684);
        }
        2683 => {
            l.v817 = (3_i64.wrapping_mul((l.v815 as i64)));
            l.v818 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v815 as i64))).wrapping_add(1_i64))));
            l.v819 = ((if ((l.v816 as i64) > (l.v1201.wrapping_add((l.v817.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2684);
        }
        2684 => {
            l.v913 = (l.v818.wrapping_add((l.v792 as i64)));
            return Some(if ((l.v819 as i64) != 0_i64) { 2685 } else { 2686 });
        }
        2685 => {
            l.v913 = 0_i64;
            return Some(2686);
        }
        2686 => {
            return Some(if ((l.v816 as i64) < (l.v792 as i64)) { 2687 } else { 2688 });
        }
        2687 => {
            l.v913 = 0_i64;
            return Some(2688);
        }
        2688 => {
            return Some(if (l.v818 == 0_i64) { 2689 } else { 2690 });
        }
        2689 => {
            l.v913 = 0_i64;
            return Some(2690);
        }
        2690 => {
            return Some(if (l.v913 != 0_i64) { 2691 } else { 2695 });
        }
        2691 => {
            l.v914 = (((l.v733 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64)))) as u64);
            l.v760 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64));
            l.v1205 = l.v760;
            return Some(if (((l.v914 as i64) >= (l.v733 as i64)) && ((l.v914 as i64) <= (l.v759 as i64))) { 2692 } else { 2694 });
        }
        2692 => {
            l.v757 = ((l.v733 as i64).wrapping_add(l.v913));
            l.v756 = -1_i64;
            l.v758 = (2_i64 as i32);
            l.v761 = (0_i64 as i32);
            l.v762 = 0_i64;
            return Some(3120);
        }
        2693 => {
            return Some(2694);
        }
        2694 => {
            return Some(2695);
        }
        2695 => {
            return Some(2696);
        }
        2696 => {
            return Some(2776);
        }
        2697 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2698 } else { 2727 });
        }
        2698 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v765 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v765 == 0_i64) { 2699 } else { 2700 });
        }
        2699 => {
            l.v765 = 1_i64;
            return Some(2700);
        }
        2700 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2701 } else { 2702 });
        }
        2701 => {
            l.v765 = 1_i64;
            return Some(2702);
        }
        2702 => {
            l.v1197 = (l.v765 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2703 } else { 2704 });
        }
        2703 => {
            l.v766 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2705);
        }
        2704 => {
            l.v766 = (0_i64 as u64);
            return Some(2705);
        }
        2705 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2706 } else { 2707 });
        }
        2706 => {
            l.v801 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2708);
        }
        2707 => {
            l.v801 = (0_i64 as u64);
            return Some(2708);
        }
        2708 => {
            l.v861 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v861 as i64)) { 2709 } else { 2711 });
        }
        2709 => {
            return Some(1529);
        }
        2710 => {
            return Some(2711);
        }
        2711 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v862 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v863 = (((l.v862 as i64).wrapping_add((l.v801 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v861 as i64)) { 2712 } else { 2713 });
        }
        2712 => {
            l.v866 = (0_i64 != 0_i64);
            l.v865 = 0_i64;
            return Some(2714);
        }
        2713 => {
            l.v864 = (3_i64.wrapping_mul((l.v861 as i64)));
            l.v865 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v861 as i64))).wrapping_add(1_i64))));
            l.v866 = ((if ((l.v863 as i64) > (l.v1201.wrapping_add((l.v864.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2714);
        }
        2714 => {
            l.v949 = (l.v865.wrapping_add((l.v801 as i64)));
            return Some(if ((l.v866 as i64) != 0_i64) { 2715 } else { 2716 });
        }
        2715 => {
            l.v949 = 0_i64;
            return Some(2716);
        }
        2716 => {
            return Some(if ((l.v863 as i64) < (l.v801 as i64)) { 2717 } else { 2718 });
        }
        2717 => {
            l.v949 = 0_i64;
            return Some(2718);
        }
        2718 => {
            return Some(if (l.v865 == 0_i64) { 2719 } else { 2720 });
        }
        2719 => {
            l.v949 = 0_i64;
            return Some(2720);
        }
        _ => None,
    }
}

// split-helper 69/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2720..2760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part68(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2720 => {
            l.v1187 = l.v949;
            return Some(if (l.v949 == 0_i64) { 2721 } else { 2723 });
        }
        2721 => {
            return Some(2548);
        }
        2722 => {
            return Some(2723);
        }
        2723 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v766 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)))) < (l.v766 as i64)) || (((l.v766 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)))) > (l.v862 as i64))) { 2724 } else { 2726 });
        }
        2724 => {
            return Some(2548);
        }
        2725 => {
            return Some(2726);
        }
        2726 => {
            l.v1187 = ((l.v766 as i64).wrapping_add(l.v949));
            return Some(2728);
        }
        2727 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2728);
        }
        2728 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v950 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v951 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v951 == 0_i64) { 2729 } else { 2730 });
        }
        2729 => {
            l.v951 = l.v950;
            return Some(2730);
        }
        2730 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2731 } else { 2732 });
        }
        2731 => {
            l.v951 = l.v950;
            return Some(2732);
        }
        2732 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v951);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2733 } else { 2734 });
        }
        2733 => {
            l.v952 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2735);
        }
        2734 => {
            l.v952 = (0_i64 as u64);
            return Some(2735);
        }
        2735 => {
            l.v953 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v953 as i64)) { 2736 } else { 2738 });
        }
        2736 => {
            return Some(1529);
        }
        2737 => {
            return Some(2738);
        }
        2738 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v954 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v955 = (((l.v954 as i64).wrapping_add((l.v952 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v953 as i64)) { 2739 } else { 2740 });
        }
        2739 => {
            l.v958 = (0_i64 != 0_i64);
            l.v957 = 0_i64;
            return Some(2741);
        }
        2740 => {
            l.v956 = (3_i64.wrapping_mul((l.v953 as i64)));
            l.v957 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v953 as i64))).wrapping_add(1_i64))));
            l.v958 = ((if ((l.v955 as i64) > (l.v1201.wrapping_add((l.v956.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2741);
        }
        2741 => {
            l.v959 = (l.v957.wrapping_add((l.v952 as i64)));
            return Some(if ((l.v958 as i64) != 0_i64) { 2742 } else { 2743 });
        }
        2742 => {
            l.v959 = 0_i64;
            return Some(2743);
        }
        2743 => {
            return Some(if ((l.v955 as i64) < (l.v952 as i64)) { 2744 } else { 2745 });
        }
        2744 => {
            l.v959 = 0_i64;
            return Some(2745);
        }
        2745 => {
            return Some(if (l.v957 == 0_i64) { 2746 } else { 2747 });
        }
        2746 => {
            l.v959 = 0_i64;
            return Some(2747);
        }
        2747 => {
            return Some(if (l.v959 != 0_i64) { 2748 } else { 2775 });
        }
        2748 => {
            l.v960 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v961 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v960 as i64).wrapping_add(l.v950)))) as u64);
            l.v1211 = (l.v960 as i64);
            l.v1205 = ((l.v961 as i64).wrapping_sub((l.v960 as i64)));
            return Some(if (((l.v961 as i64) >= (l.v960 as i64)) && ((l.v961 as i64) <= (l.v954 as i64))) { 2749 } else { 2774 });
        }
        2749 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v733 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v733 as i64) == 0_i64) { 2750 } else { 2751 });
        }
        2750 => {
            l.v733 = (1_i64 as u64);
            return Some(2751);
        }
        2751 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2752 } else { 2753 });
        }
        2752 => {
            l.v733 = (1_i64 as u64);
            return Some(2753);
        }
        2753 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2754 } else { 2755 });
        }
        2754 => {
            l.v962 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2756);
        }
        2755 => {
            l.v962 = (0_i64 as u64);
            return Some(2756);
        }
        2756 => {
            l.v1067 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1067 as i64)) { 2757 } else { 2759 });
        }
        2757 => {
            return Some(1529);
        }
        2758 => {
            return Some(2759);
        }
        2759 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1068 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1069 = (((l.v1068 as i64).wrapping_add((l.v962 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1067 as i64)) { 2760 } else { 2761 });
        }
        _ => None,
    }
}

// split-helper 70/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2760..2800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part69(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2760 => {
            l.v1072 = (0_i64 != 0_i64);
            l.v1071 = 0_i64;
            return Some(2762);
        }
        2761 => {
            l.v1070 = (3_i64.wrapping_mul((l.v1067 as i64)));
            l.v1071 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1067 as i64))).wrapping_add(1_i64))));
            l.v1072 = ((if ((l.v1069 as i64) > (l.v1201.wrapping_add((l.v1070.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2762);
        }
        2762 => {
            l.v1117 = (l.v1071.wrapping_add((l.v962 as i64)));
            return Some(if ((l.v1072 as i64) != 0_i64) { 2763 } else { 2764 });
        }
        2763 => {
            l.v1117 = 0_i64;
            return Some(2764);
        }
        2764 => {
            return Some(if ((l.v1069 as i64) < (l.v962 as i64)) { 2765 } else { 2766 });
        }
        2765 => {
            l.v1117 = 0_i64;
            return Some(2766);
        }
        2766 => {
            return Some(if (l.v1071 == 0_i64) { 2767 } else { 2768 });
        }
        2767 => {
            l.v1117 = 0_i64;
            return Some(2768);
        }
        2768 => {
            return Some(if (l.v1117 != 0_i64) { 2769 } else { 2773 });
        }
        2769 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1118 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v760 = (((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64));
            return Some(if ((((l.v1118 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64)))) >= (l.v1118 as i64)) && (((l.v1118 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64)))) <= (l.v1068 as i64))) { 2770 } else { 2772 });
        }
        2770 => {
            l.v756 = (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64))));
            l.v757 = (l.v1211.wrapping_add(l.v959));
            l.v759 = (((l.v1118 as i64).wrapping_add(l.v1117)) as u64);
            l.v758 = (2_i64 as i32);
            l.v761 = (0_i64 as i32);
            l.v762 = 0_i64;
            return Some(3120);
        }
        2771 => {
            return Some(2772);
        }
        2772 => {
            return Some(2773);
        }
        2773 => {
            return Some(2774);
        }
        2774 => {
            return Some(2775);
        }
        2775 => {
            return Some(2776);
        }
        2776 => {
            return Some(2548);
        }
        2777 => {
            return Some(2778);
        }
        2778 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2779 } else { 2809 });
        }
        2779 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2780 } else { 2808 });
        }
        2780 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v753 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v753 == 0_i64) { 2781 } else { 2782 });
        }
        2781 => {
            l.v753 = 1_i64;
            return Some(2782);
        }
        2782 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2783 } else { 2784 });
        }
        2783 => {
            l.v753 = 1_i64;
            return Some(2784);
        }
        2784 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v753);
            return Some(if ((l.v6 as i64) == 1_i64) { 2785 } else { 2786 });
        }
        2785 => {
            l.v733 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2787);
        }
        2786 => {
            l.v733 = (0_i64 as u64);
            return Some(2787);
        }
        2787 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2788 } else { 2789 });
        }
        2788 => {
            l.v797 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2790);
        }
        2789 => {
            l.v797 = (0_i64 as u64);
            return Some(2790);
        }
        2790 => {
            l.v840 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v840 as i64)) { 2791 } else { 2793 });
        }
        2791 => {
            return Some(1529);
        }
        2792 => {
            return Some(2793);
        }
        2793 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v759 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v841 = (((l.v759 as i64).wrapping_add((l.v797 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v840 as i64)) { 2794 } else { 2795 });
        }
        2794 => {
            l.v844 = (0_i64 != 0_i64);
            l.v843 = 0_i64;
            return Some(2796);
        }
        2795 => {
            l.v842 = (3_i64.wrapping_mul((l.v840 as i64)));
            l.v843 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v840 as i64))).wrapping_add(1_i64))));
            l.v844 = ((if ((l.v841 as i64) > (l.v1201.wrapping_add((l.v842.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2796);
        }
        2796 => {
            l.v929 = (l.v843.wrapping_add((l.v797 as i64)));
            return Some(if ((l.v844 as i64) != 0_i64) { 2797 } else { 2798 });
        }
        2797 => {
            l.v929 = 0_i64;
            return Some(2798);
        }
        2798 => {
            return Some(if ((l.v841 as i64) < (l.v797 as i64)) { 2799 } else { 2800 });
        }
        2799 => {
            l.v929 = 0_i64;
            return Some(2800);
        }
        _ => None,
    }
}

// split-helper 71/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2800..2840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part70(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2800 => {
            return Some(if (l.v843 == 0_i64) { 2801 } else { 2802 });
        }
        2801 => {
            l.v929 = 0_i64;
            return Some(2802);
        }
        2802 => {
            return Some(if (l.v929 != 0_i64) { 2803 } else { 2807 });
        }
        2803 => {
            l.v930 = (((l.v733 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64)))) as u64);
            l.v760 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64));
            l.v1205 = l.v760;
            return Some(if (((l.v930 as i64) >= (l.v733 as i64)) && ((l.v930 as i64) <= (l.v759 as i64))) { 2804 } else { 2806 });
        }
        2804 => {
            l.v757 = ((l.v733 as i64).wrapping_add(l.v929));
            l.v762 = 1_i64;
            return Some(3035);
        }
        2805 => {
            return Some(2806);
        }
        2806 => {
            return Some(2807);
        }
        2807 => {
            return Some(2808);
        }
        2808 => {
            return Some(2888);
        }
        2809 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2810 } else { 2839 });
        }
        2810 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v775 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v775 == 0_i64) { 2811 } else { 2812 });
        }
        2811 => {
            l.v775 = 1_i64;
            return Some(2812);
        }
        2812 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2813 } else { 2814 });
        }
        2813 => {
            l.v775 = 1_i64;
            return Some(2814);
        }
        2814 => {
            l.v1197 = (l.v775 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2815 } else { 2816 });
        }
        2815 => {
            l.v776 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2817);
        }
        2816 => {
            l.v776 = (0_i64 as u64);
            return Some(2817);
        }
        2817 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2818 } else { 2819 });
        }
        2818 => {
            l.v806 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2820);
        }
        2819 => {
            l.v806 = (0_i64 as u64);
            return Some(2820);
        }
        2820 => {
            l.v891 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v891 as i64)) { 2821 } else { 2823 });
        }
        2821 => {
            return Some(1529);
        }
        2822 => {
            return Some(2823);
        }
        2823 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v892 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v893 = (((l.v892 as i64).wrapping_add((l.v806 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v891 as i64)) { 2824 } else { 2825 });
        }
        2824 => {
            l.v896 = (0_i64 != 0_i64);
            l.v895 = 0_i64;
            return Some(2826);
        }
        2825 => {
            l.v894 = (3_i64.wrapping_mul((l.v891 as i64)));
            l.v895 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v891 as i64))).wrapping_add(1_i64))));
            l.v896 = ((if ((l.v893 as i64) > (l.v1201.wrapping_add((l.v894.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2826);
        }
        2826 => {
            l.v1019 = (l.v895.wrapping_add((l.v806 as i64)));
            return Some(if ((l.v896 as i64) != 0_i64) { 2827 } else { 2828 });
        }
        2827 => {
            l.v1019 = 0_i64;
            return Some(2828);
        }
        2828 => {
            return Some(if ((l.v893 as i64) < (l.v806 as i64)) { 2829 } else { 2830 });
        }
        2829 => {
            l.v1019 = 0_i64;
            return Some(2830);
        }
        2830 => {
            return Some(if (l.v895 == 0_i64) { 2831 } else { 2832 });
        }
        2831 => {
            l.v1019 = 0_i64;
            return Some(2832);
        }
        2832 => {
            l.v1187 = l.v1019;
            return Some(if (l.v1019 == 0_i64) { 2833 } else { 2835 });
        }
        2833 => {
            return Some(2548);
        }
        2834 => {
            return Some(2835);
        }
        2835 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v776 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)))) < (l.v776 as i64)) || (((l.v776 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(1_i64)))) > (l.v892 as i64))) { 2836 } else { 2838 });
        }
        2836 => {
            return Some(2548);
        }
        2837 => {
            return Some(2838);
        }
        2838 => {
            l.v1187 = ((l.v776 as i64).wrapping_add(l.v1019));
            return Some(2840);
        }
        2839 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2840);
        }
        _ => None,
    }
}

// split-helper 72/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2840..2880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part71(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2840 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v1020 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v1021 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v1021 == 0_i64) { 2841 } else { 2842 });
        }
        2841 => {
            l.v1021 = l.v1020;
            return Some(2842);
        }
        2842 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2843 } else { 2844 });
        }
        2843 => {
            l.v1021 = l.v1020;
            return Some(2844);
        }
        2844 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v1021);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2845 } else { 2846 });
        }
        2845 => {
            l.v1022 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2847);
        }
        2846 => {
            l.v1022 = (0_i64 as u64);
            return Some(2847);
        }
        2847 => {
            l.v1023 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1023 as i64)) { 2848 } else { 2850 });
        }
        2848 => {
            return Some(1529);
        }
        2849 => {
            return Some(2850);
        }
        2850 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1024 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1025 = (((l.v1024 as i64).wrapping_add((l.v1022 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1023 as i64)) { 2851 } else { 2852 });
        }
        2851 => {
            l.v1028 = (0_i64 != 0_i64);
            l.v1027 = 0_i64;
            return Some(2853);
        }
        2852 => {
            l.v1026 = (3_i64.wrapping_mul((l.v1023 as i64)));
            l.v1027 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1023 as i64))).wrapping_add(1_i64))));
            l.v1028 = ((if ((l.v1025 as i64) > (l.v1201.wrapping_add((l.v1026.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2853);
        }
        2853 => {
            l.v1029 = (l.v1027.wrapping_add((l.v1022 as i64)));
            return Some(if ((l.v1028 as i64) != 0_i64) { 2854 } else { 2855 });
        }
        2854 => {
            l.v1029 = 0_i64;
            return Some(2855);
        }
        2855 => {
            return Some(if ((l.v1025 as i64) < (l.v1022 as i64)) { 2856 } else { 2857 });
        }
        2856 => {
            l.v1029 = 0_i64;
            return Some(2857);
        }
        2857 => {
            return Some(if (l.v1027 == 0_i64) { 2858 } else { 2859 });
        }
        2858 => {
            l.v1029 = 0_i64;
            return Some(2859);
        }
        2859 => {
            return Some(if (l.v1029 != 0_i64) { 2860 } else { 2887 });
        }
        2860 => {
            l.v1030 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v1031 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v1030 as i64).wrapping_add(l.v1020)))) as u64);
            l.v1211 = (l.v1030 as i64);
            l.v1205 = ((l.v1031 as i64).wrapping_sub((l.v1030 as i64)));
            return Some(if (((l.v1031 as i64) >= (l.v1030 as i64)) && ((l.v1031 as i64) <= (l.v1024 as i64))) { 2861 } else { 2886 });
        }
        2861 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v733 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v733 as i64) == 0_i64) { 2862 } else { 2863 });
        }
        2862 => {
            l.v733 = (1_i64 as u64);
            return Some(2863);
        }
        2863 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2864 } else { 2865 });
        }
        2864 => {
            l.v733 = (1_i64 as u64);
            return Some(2865);
        }
        2865 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2866 } else { 2867 });
        }
        2866 => {
            l.v1032 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2868);
        }
        2867 => {
            l.v1032 = (0_i64 as u64);
            return Some(2868);
        }
        2868 => {
            l.v1097 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1097 as i64)) { 2869 } else { 2871 });
        }
        2869 => {
            return Some(1529);
        }
        2870 => {
            return Some(2871);
        }
        2871 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1098 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1099 = (((l.v1098 as i64).wrapping_add((l.v1032 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1097 as i64)) { 2872 } else { 2873 });
        }
        2872 => {
            l.v1102 = (0_i64 != 0_i64);
            l.v1101 = 0_i64;
            return Some(2874);
        }
        2873 => {
            l.v1100 = (3_i64.wrapping_mul((l.v1097 as i64)));
            l.v1101 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1097 as i64))).wrapping_add(1_i64))));
            l.v1102 = ((if ((l.v1099 as i64) > (l.v1201.wrapping_add((l.v1100.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2874);
        }
        2874 => {
            l.v1127 = (l.v1101.wrapping_add((l.v1032 as i64)));
            return Some(if ((l.v1102 as i64) != 0_i64) { 2875 } else { 2876 });
        }
        2875 => {
            l.v1127 = 0_i64;
            return Some(2876);
        }
        2876 => {
            return Some(if ((l.v1099 as i64) < (l.v1032 as i64)) { 2877 } else { 2878 });
        }
        2877 => {
            l.v1127 = 0_i64;
            return Some(2878);
        }
        2878 => {
            return Some(if (l.v1101 == 0_i64) { 2879 } else { 2880 });
        }
        2879 => {
            l.v1127 = 0_i64;
            return Some(2880);
        }
        _ => None,
    }
}

// split-helper 73/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2880..2920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part72(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2880 => {
            return Some(if (l.v1127 != 0_i64) { 2881 } else { 2885 });
        }
        2881 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1128 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v760 = (((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64));
            return Some(if ((((l.v1128 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64)))) >= (l.v1128 as i64)) && (((l.v1128 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(1_i64)))) <= (l.v1098 as i64))) { 2882 } else { 2884 });
        }
        2882 => {
            l.v756 = (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64))));
            l.v757 = (l.v1211.wrapping_add(l.v1029));
            l.v759 = (((l.v1128 as i64).wrapping_add(l.v1127)) as u64);
            l.v762 = 1_i64;
            return Some(3118);
        }
        2883 => {
            return Some(2884);
        }
        2884 => {
            return Some(2885);
        }
        2885 => {
            return Some(2886);
        }
        2886 => {
            return Some(2887);
        }
        2887 => {
            return Some(2888);
        }
        2888 => {
            return Some(2548);
        }
        2889 => {
            return Some(2890);
        }
        2890 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 2891 } else { 2921 });
        }
        2891 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2892 } else { 2920 });
        }
        2892 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v754 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v754 == 0_i64) { 2893 } else { 2894 });
        }
        2893 => {
            l.v754 = 2_i64;
            return Some(2894);
        }
        2894 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2895 } else { 2896 });
        }
        2895 => {
            l.v754 = 2_i64;
            return Some(2896);
        }
        2896 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v754);
            return Some(if ((l.v6 as i64) == 1_i64) { 2897 } else { 2898 });
        }
        2897 => {
            l.v733 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2899);
        }
        2898 => {
            l.v733 = (0_i64 as u64);
            return Some(2899);
        }
        2899 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2900 } else { 2901 });
        }
        2900 => {
            l.v798 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2902);
        }
        2901 => {
            l.v798 = (0_i64 as u64);
            return Some(2902);
        }
        2902 => {
            l.v845 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v845 as i64)) { 2903 } else { 2905 });
        }
        2903 => {
            return Some(1529);
        }
        2904 => {
            return Some(2905);
        }
        2905 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v759 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v846 = (((l.v759 as i64).wrapping_add((l.v798 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v845 as i64)) { 2906 } else { 2907 });
        }
        2906 => {
            l.v849 = (0_i64 != 0_i64);
            l.v848 = 0_i64;
            return Some(2908);
        }
        2907 => {
            l.v847 = (3_i64.wrapping_mul((l.v845 as i64)));
            l.v848 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v845 as i64))).wrapping_add(1_i64))));
            l.v849 = ((if ((l.v846 as i64) > (l.v1201.wrapping_add((l.v847.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2908);
        }
        2908 => {
            l.v931 = (l.v848.wrapping_add((l.v798 as i64)));
            return Some(if ((l.v849 as i64) != 0_i64) { 2909 } else { 2910 });
        }
        2909 => {
            l.v931 = 0_i64;
            return Some(2910);
        }
        2910 => {
            return Some(if ((l.v846 as i64) < (l.v798 as i64)) { 2911 } else { 2912 });
        }
        2911 => {
            l.v931 = 0_i64;
            return Some(2912);
        }
        2912 => {
            return Some(if (l.v848 == 0_i64) { 2913 } else { 2914 });
        }
        2913 => {
            l.v931 = 0_i64;
            return Some(2914);
        }
        2914 => {
            return Some(if (l.v931 != 0_i64) { 2915 } else { 2919 });
        }
        2915 => {
            l.v932 = (((l.v733 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64)))) as u64);
            l.v760 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64));
            l.v1205 = l.v760;
            return Some(if (((l.v932 as i64) >= (l.v733 as i64)) && ((l.v932 as i64) <= (l.v759 as i64))) { 2916 } else { 2918 });
        }
        2916 => {
            l.v757 = ((l.v733 as i64).wrapping_add(l.v931));
            l.v762 = 2_i64;
            return Some(3035);
        }
        2917 => {
            return Some(2918);
        }
        2918 => {
            return Some(2919);
        }
        2919 => {
            return Some(2920);
        }
        _ => None,
    }
}

// split-helper 74/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2920..2960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part73(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2920 => {
            return Some(3000);
        }
        2921 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 2922 } else { 2951 });
        }
        2922 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v777 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v777 == 0_i64) { 2923 } else { 2924 });
        }
        2923 => {
            l.v777 = 2_i64;
            return Some(2924);
        }
        2924 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2925 } else { 2926 });
        }
        2925 => {
            l.v777 = 2_i64;
            return Some(2926);
        }
        2926 => {
            l.v1197 = (l.v777 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 2927 } else { 2928 });
        }
        2927 => {
            l.v778 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(2929);
        }
        2928 => {
            l.v778 = (0_i64 as u64);
            return Some(2929);
        }
        2929 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2930 } else { 2931 });
        }
        2930 => {
            l.v807 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2932);
        }
        2931 => {
            l.v807 = (0_i64 as u64);
            return Some(2932);
        }
        2932 => {
            l.v897 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v897 as i64)) { 2933 } else { 2935 });
        }
        2933 => {
            return Some(1529);
        }
        2934 => {
            return Some(2935);
        }
        2935 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v898 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v899 = (((l.v898 as i64).wrapping_add((l.v807 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v897 as i64)) { 2936 } else { 2937 });
        }
        2936 => {
            l.v902 = (0_i64 != 0_i64);
            l.v901 = 0_i64;
            return Some(2938);
        }
        2937 => {
            l.v900 = (3_i64.wrapping_mul((l.v897 as i64)));
            l.v901 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v897 as i64))).wrapping_add(1_i64))));
            l.v902 = ((if ((l.v899 as i64) > (l.v1201.wrapping_add((l.v900.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2938);
        }
        2938 => {
            l.v1033 = (l.v901.wrapping_add((l.v807 as i64)));
            return Some(if ((l.v902 as i64) != 0_i64) { 2939 } else { 2940 });
        }
        2939 => {
            l.v1033 = 0_i64;
            return Some(2940);
        }
        2940 => {
            return Some(if ((l.v899 as i64) < (l.v807 as i64)) { 2941 } else { 2942 });
        }
        2941 => {
            l.v1033 = 0_i64;
            return Some(2942);
        }
        2942 => {
            return Some(if (l.v901 == 0_i64) { 2943 } else { 2944 });
        }
        2943 => {
            l.v1033 = 0_i64;
            return Some(2944);
        }
        2944 => {
            l.v1187 = l.v1033;
            return Some(if (l.v1033 == 0_i64) { 2945 } else { 2947 });
        }
        2945 => {
            return Some(2548);
        }
        2946 => {
            return Some(2947);
        }
        2947 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)) as u64);
            return Some(if ((((l.v778 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)))) < (l.v778 as i64)) || (((l.v778 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)))) > (l.v898 as i64))) { 2948 } else { 2950 });
        }
        2948 => {
            return Some(2548);
        }
        2949 => {
            return Some(2950);
        }
        2950 => {
            l.v1187 = ((l.v778 as i64).wrapping_add(l.v1033));
            return Some(2952);
        }
        2951 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(2952);
        }
        2952 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v1034 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v1035 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v1035 == 0_i64) { 2953 } else { 2954 });
        }
        2953 => {
            l.v1035 = l.v1034;
            return Some(2954);
        }
        2954 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2955 } else { 2956 });
        }
        2955 => {
            l.v1035 = l.v1034;
            return Some(2956);
        }
        2956 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v1035);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2957 } else { 2958 });
        }
        2957 => {
            l.v1036 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2959);
        }
        2958 => {
            l.v1036 = (0_i64 as u64);
            return Some(2959);
        }
        2959 => {
            l.v1037 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1037 as i64)) { 2960 } else { 2962 });
        }
        _ => None,
    }
}

// split-helper 75/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=2960..3000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part74(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2960 => {
            return Some(1529);
        }
        2961 => {
            return Some(2962);
        }
        2962 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1038 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1039 = (((l.v1038 as i64).wrapping_add((l.v1036 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1037 as i64)) { 2963 } else { 2964 });
        }
        2963 => {
            l.v1042 = (0_i64 != 0_i64);
            l.v1041 = 0_i64;
            return Some(2965);
        }
        2964 => {
            l.v1040 = (3_i64.wrapping_mul((l.v1037 as i64)));
            l.v1041 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1037 as i64))).wrapping_add(1_i64))));
            l.v1042 = ((if ((l.v1039 as i64) > (l.v1201.wrapping_add((l.v1040.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2965);
        }
        2965 => {
            l.v1043 = (l.v1041.wrapping_add((l.v1036 as i64)));
            return Some(if ((l.v1042 as i64) != 0_i64) { 2966 } else { 2967 });
        }
        2966 => {
            l.v1043 = 0_i64;
            return Some(2967);
        }
        2967 => {
            return Some(if ((l.v1039 as i64) < (l.v1036 as i64)) { 2968 } else { 2969 });
        }
        2968 => {
            l.v1043 = 0_i64;
            return Some(2969);
        }
        2969 => {
            return Some(if (l.v1041 == 0_i64) { 2970 } else { 2971 });
        }
        2970 => {
            l.v1043 = 0_i64;
            return Some(2971);
        }
        2971 => {
            return Some(if (l.v1043 != 0_i64) { 2972 } else { 2999 });
        }
        2972 => {
            l.v1044 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v1045 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v1044 as i64).wrapping_add(l.v1034)))) as u64);
            l.v1211 = (l.v1044 as i64);
            l.v1205 = ((l.v1045 as i64).wrapping_sub((l.v1044 as i64)));
            return Some(if (((l.v1045 as i64) >= (l.v1044 as i64)) && ((l.v1045 as i64) <= (l.v1038 as i64))) { 2973 } else { 2998 });
        }
        2973 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v733 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v733 as i64) == 0_i64) { 2974 } else { 2975 });
        }
        2974 => {
            l.v733 = (2_i64 as u64);
            return Some(2975);
        }
        2975 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 2976 } else { 2977 });
        }
        2976 => {
            l.v733 = (2_i64 as u64);
            return Some(2977);
        }
        2977 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 2978 } else { 2979 });
        }
        2978 => {
            l.v1046 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(2980);
        }
        2979 => {
            l.v1046 = (0_i64 as u64);
            return Some(2980);
        }
        2980 => {
            l.v1103 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1103 as i64)) { 2981 } else { 2983 });
        }
        2981 => {
            return Some(1529);
        }
        2982 => {
            return Some(2983);
        }
        2983 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1104 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1105 = (((l.v1104 as i64).wrapping_add((l.v1046 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1103 as i64)) { 2984 } else { 2985 });
        }
        2984 => {
            l.v1108 = (0_i64 != 0_i64);
            l.v1107 = 0_i64;
            return Some(2986);
        }
        2985 => {
            l.v1106 = (3_i64.wrapping_mul((l.v1103 as i64)));
            l.v1107 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1103 as i64))).wrapping_add(1_i64))));
            l.v1108 = ((if ((l.v1105 as i64) > (l.v1201.wrapping_add((l.v1106.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2986);
        }
        2986 => {
            l.v1129 = (l.v1107.wrapping_add((l.v1046 as i64)));
            return Some(if ((l.v1108 as i64) != 0_i64) { 2987 } else { 2988 });
        }
        2987 => {
            l.v1129 = 0_i64;
            return Some(2988);
        }
        2988 => {
            return Some(if ((l.v1105 as i64) < (l.v1046 as i64)) { 2989 } else { 2990 });
        }
        2989 => {
            l.v1129 = 0_i64;
            return Some(2990);
        }
        2990 => {
            return Some(if (l.v1107 == 0_i64) { 2991 } else { 2992 });
        }
        2991 => {
            l.v1129 = 0_i64;
            return Some(2992);
        }
        2992 => {
            return Some(if (l.v1129 != 0_i64) { 2993 } else { 2997 });
        }
        2993 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1130 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v760 = (((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64));
            return Some(if ((((l.v1130 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64)))) >= (l.v1130 as i64)) && (((l.v1130 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64)))) <= (l.v1104 as i64))) { 2994 } else { 2996 });
        }
        2994 => {
            l.v756 = (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64))));
            l.v757 = (l.v1211.wrapping_add(l.v1043));
            l.v759 = (((l.v1130 as i64).wrapping_add(l.v1129)) as u64);
            l.v762 = 2_i64;
            return Some(3118);
        }
        2995 => {
            return Some(2996);
        }
        2996 => {
            return Some(2997);
        }
        2997 => {
            return Some(2998);
        }
        2998 => {
            return Some(2999);
        }
        2999 => {
            return Some(3000);
        }
        _ => None,
    }
}

// split-helper 76/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3000..3040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part75(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3000 => {
            return Some(2548);
        }
        3001 => {
            return Some(3002);
        }
        3002 => {
            return Some(if (((l.v6 as i64).wrapping_add(168_i64)) == 2_i64) { 3003 } else { 3036 });
        }
        3003 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 == 0_i64) { 3004 } else { 3006 });
        }
        3004 => {
            return Some(2548);
        }
        3005 => {
            return Some(3006);
        }
        3006 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v755 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v755 == 0_i64) { 3007 } else { 3008 });
        }
        3007 => {
            l.v755 = 2_i64;
            return Some(3008);
        }
        3008 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 3009 } else { 3010 });
        }
        3009 => {
            l.v755 = 2_i64;
            return Some(3010);
        }
        3010 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v755);
            return Some(if ((l.v6 as i64) == 1_i64) { 3011 } else { 3012 });
        }
        3011 => {
            l.v733 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(3013);
        }
        3012 => {
            l.v733 = (0_i64 as u64);
            return Some(3013);
        }
        3013 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 3014 } else { 3015 });
        }
        3014 => {
            l.v799 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(3016);
        }
        3015 => {
            l.v799 = (0_i64 as u64);
            return Some(3016);
        }
        3016 => {
            l.v850 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v850 as i64)) { 3017 } else { 3019 });
        }
        3017 => {
            return Some(1529);
        }
        3018 => {
            return Some(3019);
        }
        3019 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v759 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v851 = (((l.v759 as i64).wrapping_add((l.v799 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v850 as i64)) { 3020 } else { 3021 });
        }
        3020 => {
            l.v854 = (0_i64 != 0_i64);
            l.v853 = 0_i64;
            return Some(3022);
        }
        3021 => {
            l.v852 = (3_i64.wrapping_mul((l.v850 as i64)));
            l.v853 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v850 as i64))).wrapping_add(1_i64))));
            l.v854 = ((if ((l.v851 as i64) > (l.v1201.wrapping_add((l.v852.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3022);
        }
        3022 => {
            l.v933 = (l.v853.wrapping_add((l.v799 as i64)));
            return Some(if ((l.v854 as i64) != 0_i64) { 3023 } else { 3024 });
        }
        3023 => {
            l.v933 = 0_i64;
            return Some(3024);
        }
        3024 => {
            return Some(if ((l.v851 as i64) < (l.v799 as i64)) { 3025 } else { 3026 });
        }
        3025 => {
            l.v933 = 0_i64;
            return Some(3026);
        }
        3026 => {
            return Some(if (l.v853 == 0_i64) { 3027 } else { 3028 });
        }
        3027 => {
            l.v933 = 0_i64;
            return Some(3028);
        }
        3028 => {
            return Some(if (l.v933 == 0_i64) { 3029 } else { 3031 });
        }
        3029 => {
            return Some(2548);
        }
        3030 => {
            return Some(3031);
        }
        3031 => {
            l.v934 = (((l.v733 as i64).wrapping_add(((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64)))) as u64);
            l.v760 = ((((l.v1198 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v6 as i64).wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64));
            l.v1205 = l.v760;
            return Some(if (((l.v934 as i64) < (l.v733 as i64)) || ((l.v934 as i64) > (l.v759 as i64))) { 3032 } else { 3034 });
        }
        3032 => {
            return Some(2548);
        }
        3033 => {
            return Some(3034);
        }
        3034 => {
            l.v757 = ((l.v733 as i64).wrapping_add(l.v933));
            l.v762 = 3_i64;
            return Some(3035);
        }
        3035 => {
            l.v756 = -1_i64;
            l.v758 = (2_i64 as i32);
            l.v761 = (0_i64 as i32);
            return Some(3119);
        }
        3036 => {
            let _ = sub_44dd80(&[l.v1235, 0_i64, (l.v6 as i64)]);
            return Some(if (l.v1235 != 0_i64) { 3037 } else { 3066 });
        }
        3037 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v779 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v779 == 0_i64) { 3038 } else { 3039 });
        }
        3038 => {
            l.v779 = 2_i64;
            return Some(3039);
        }
        3039 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 3040 } else { 3041 });
        }
        _ => None,
    }
}

// split-helper 77/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3040..3080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part76(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3040 => {
            l.v779 = 2_i64;
            return Some(3041);
        }
        3041 => {
            l.v1197 = (l.v779 as u64);
            return Some(if ((l.v6 as i64) == 1_i64) { 3042 } else { 3043 });
        }
        3042 => {
            l.v780 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(3044);
        }
        3043 => {
            l.v780 = (0_i64 as u64);
            return Some(3044);
        }
        3044 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 3045 } else { 3046 });
        }
        3045 => {
            l.v808 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(3047);
        }
        3046 => {
            l.v808 = (0_i64 as u64);
            return Some(3047);
        }
        3047 => {
            l.v903 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v903 as i64)) { 3048 } else { 3050 });
        }
        3048 => {
            return Some(1529);
        }
        3049 => {
            return Some(3050);
        }
        3050 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v904 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v905 = (((l.v904 as i64).wrapping_add((l.v808 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v903 as i64)) { 3051 } else { 3052 });
        }
        3051 => {
            l.v908 = (0_i64 != 0_i64);
            l.v907 = 0_i64;
            return Some(3053);
        }
        3052 => {
            l.v906 = (3_i64.wrapping_mul((l.v903 as i64)));
            l.v907 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v903 as i64))).wrapping_add(1_i64))));
            l.v908 = ((if ((l.v905 as i64) > (l.v1201.wrapping_add((l.v906.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3053);
        }
        3053 => {
            l.v1047 = (l.v907.wrapping_add((l.v808 as i64)));
            return Some(if ((l.v908 as i64) != 0_i64) { 3054 } else { 3055 });
        }
        3054 => {
            l.v1047 = 0_i64;
            return Some(3055);
        }
        3055 => {
            return Some(if ((l.v905 as i64) < (l.v808 as i64)) { 3056 } else { 3057 });
        }
        3056 => {
            l.v1047 = 0_i64;
            return Some(3057);
        }
        3057 => {
            return Some(if (l.v907 == 0_i64) { 3058 } else { 3059 });
        }
        3058 => {
            l.v1047 = 0_i64;
            return Some(3059);
        }
        3059 => {
            l.v1187 = l.v1047;
            return Some(if (l.v1047 == 0_i64) { 3060 } else { 3062 });
        }
        3060 => {
            return Some(2548);
        }
        3061 => {
            return Some(3062);
        }
        3062 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1214 = ((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)) as u64);
            return Some(if ((((l.v780 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)))) < (l.v780 as i64)) || (((l.v780 as i64).wrapping_add((((l.v1197 as i64).wrapping_mul((l.v1199.wrapping_sub(1_i64)))).wrapping_add(2_i64)))) > (l.v904 as i64))) { 3063 } else { 3065 });
        }
        3063 => {
            return Some(2548);
        }
        3064 => {
            return Some(3065);
        }
        3065 => {
            l.v1187 = ((l.v780 as i64).wrapping_add(l.v1047));
            return Some(3067);
        }
        3066 => {
            l.v1199 = ((l.v6 as i64).wrapping_add(240_i64));
            l.v1187 = 0_i64;
            return Some(3067);
        }
        3067 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v98 = (((l.v6 as i64).wrapping_add(96_i64)) as u64);
            let _ = sub_44de50(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(160_i64))]);
            l.v1048 = (0_i64.wrapping_add((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v1049 = ((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64));
            return Some(if (l.v1049 == 0_i64) { 3068 } else { 3069 });
        }
        3068 => {
            l.v1049 = l.v1048;
            return Some(3069);
        }
        3069 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 3070 } else { 3071 });
        }
        3070 => {
            l.v1049 = l.v1048;
            return Some(3071);
        }
        3071 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), l.v1049);
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 3072 } else { 3073 });
        }
        3072 => {
            l.v1050 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(3074);
        }
        3073 => {
            l.v1050 = (0_i64 as u64);
            return Some(3074);
        }
        3074 => {
            l.v1051 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1051 as i64)) { 3075 } else { 3077 });
        }
        3075 => {
            return Some(1529);
        }
        3076 => {
            return Some(3077);
        }
        3077 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1052 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1053 = (((l.v1052 as i64).wrapping_add((l.v1050 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1051 as i64)) { 3078 } else { 3079 });
        }
        3078 => {
            l.v1056 = (0_i64 != 0_i64);
            l.v1055 = 0_i64;
            return Some(3080);
        }
        3079 => {
            l.v1054 = (3_i64.wrapping_mul((l.v1051 as i64)));
            l.v1055 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1051 as i64))).wrapping_add(1_i64))));
            l.v1056 = ((if ((l.v1053 as i64) > (l.v1201.wrapping_add((l.v1054.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3080);
        }
        _ => None,
    }
}

// split-helper 78/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3080..3120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part77(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3080 => {
            l.v1057 = (l.v1055.wrapping_add((l.v1050 as i64)));
            return Some(if ((l.v1056 as i64) != 0_i64) { 3081 } else { 3082 });
        }
        3081 => {
            l.v1057 = 0_i64;
            return Some(3082);
        }
        3082 => {
            return Some(if ((l.v1053 as i64) < (l.v1050 as i64)) { 3083 } else { 3084 });
        }
        3083 => {
            l.v1057 = 0_i64;
            return Some(3084);
        }
        3084 => {
            return Some(if (l.v1055 == 0_i64) { 3085 } else { 3086 });
        }
        3085 => {
            l.v1057 = 0_i64;
            return Some(3086);
        }
        3086 => {
            return Some(if (l.v1057 == 0_i64) { 3087 } else { 3089 });
        }
        3087 => {
            return Some(2548);
        }
        3088 => {
            return Some(3089);
        }
        3089 => {
            l.v1058 = (((l.v6 as i64).wrapping_add(152_i64)) as u64);
            l.v1203 = ((((l.v98 as i64).wrapping_neg()).wrapping_neg()) as u64);
            l.v1059 = ((((l.v98 as i64).wrapping_mul(((l.v1198 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v1058 as i64).wrapping_add(l.v1048)))) as u64);
            l.v1211 = (l.v1058 as i64);
            l.v1205 = ((l.v1059 as i64).wrapping_sub((l.v1058 as i64)));
            return Some(if (((l.v1059 as i64) < (l.v1058 as i64)) || ((l.v1059 as i64) > (l.v1052 as i64))) { 3090 } else { 3092 });
        }
        3090 => {
            return Some(2548);
        }
        3091 => {
            return Some(3092);
        }
        3092 => {
            l.v1210 = (((((l.v1210 as i64) >> 16) << 16) | ((sub_44ddf0(&[((l.v6 as i64).wrapping_add(164_i64))]) as u16) as i64)));
            let _ = sub_44deb0(&[l.v1235, 0_i64, ((l.v6 as i64).wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v733 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v733 as i64) == 0_i64) { 3093 } else { 3094 });
        }
        3093 => {
            l.v733 = (2_i64 as u64);
            return Some(3094);
        }
        3094 => {
            return Some(if (((l.v1235.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64) { 3095 } else { 3096 });
        }
        3095 => {
            l.v733 = (2_i64 as u64);
            return Some(3096);
        }
        3096 => {
            return Some(if ((l.v1235.wrapping_add(8_i64)) == 1_i64) { 3097 } else { 3098 });
        }
        3097 => {
            l.v1060 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(8_i64)) as u64);
            return Some(3099);
        }
        3098 => {
            l.v1060 = (0_i64 as u64);
            return Some(3099);
        }
        3099 => {
            l.v1109 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(112_i64)) as u64);
            return Some(if ((l.v1235.wrapping_add(216_i64)) <= (l.v1109 as i64)) { 3100 } else { 3102 });
        }
        3100 => {
            return Some(1529);
        }
        3101 => {
            return Some(3102);
        }
        3102 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v1110 = (((l.v1235.wrapping_add(8_i64)).wrapping_add(88_i64)) as u64);
            l.v1111 = (((l.v1110 as i64).wrapping_add((l.v1060 as i64))) as u64);
            return Some(if ((l.v1202 as i64) <= (l.v1109 as i64)) { 3103 } else { 3104 });
        }
        3103 => {
            l.v1114 = (0_i64 != 0_i64);
            l.v1113 = 0_i64;
            return Some(3105);
        }
        3104 => {
            l.v1112 = (3_i64.wrapping_mul((l.v1109 as i64)));
            l.v1113 = (l.v1201.wrapping_add(((3_i64.wrapping_mul((l.v1109 as i64))).wrapping_add(1_i64))));
            l.v1114 = ((if ((l.v1111 as i64) > (l.v1201.wrapping_add((l.v1112.wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3105);
        }
        3105 => {
            l.v1131 = (l.v1113.wrapping_add((l.v1060 as i64)));
            return Some(if ((l.v1114 as i64) != 0_i64) { 3106 } else { 3107 });
        }
        3106 => {
            l.v1131 = 0_i64;
            return Some(3107);
        }
        3107 => {
            return Some(if ((l.v1111 as i64) < (l.v1060 as i64)) { 3108 } else { 3109 });
        }
        3108 => {
            l.v1131 = 0_i64;
            return Some(3109);
        }
        3109 => {
            return Some(if (l.v1113 == 0_i64) { 3110 } else { 3111 });
        }
        3110 => {
            l.v1131 = 0_i64;
            return Some(3111);
        }
        3111 => {
            return Some(if (l.v1131 == 0_i64) { 3112 } else { 3114 });
        }
        3112 => {
            return Some(2548);
        }
        3113 => {
            return Some(3114);
        }
        3114 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v1132 = (((l.v6 as i64).wrapping_add(104_i64)) as u64);
            l.v760 = (((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64));
            return Some(if ((((l.v1132 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64)))) < (l.v1132 as i64)) || (((l.v1132 as i64).wrapping_add((((l.v733 as i64).wrapping_mul((l.v1203 as i64))).wrapping_add(2_i64)))) > (l.v1110 as i64))) { 3115 } else { 3117 });
        }
        3115 => {
            return Some(2548);
        }
        3116 => {
            return Some(3117);
        }
        3117 => {
            l.v756 = (0_i64.wrapping_add((l.v1210.wrapping_sub(5121_i64))));
            l.v757 = (l.v1211.wrapping_add(l.v1057));
            l.v759 = (((l.v1132 as i64).wrapping_add(l.v1131)) as u64);
            l.v762 = 3_i64;
            return Some(3118);
        }
        3118 => {
            l.v758 = (2_i64 as i32);
            l.v761 = (0_i64 as i32);
            return Some(3119);
        }
        3119 => {
            return Some(3120);
        }
        _ => None,
    }
}

// split-helper 79/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3120..3160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part78(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97dbd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97e390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3120 => {
            l.v1133 = (((l.v138 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v97.wrapping_add(9_i64)) <= (l.v1133 as i64)) { 3121 } else { 3123 });
        }
        3121 => {
            return Some(3122);
        }
        3122 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(3123);
        }
        3123 => {
            l.v1203 = ((((((l.v1203 as i64) >> 8) << 8) | ((((l.v97.wrapping_add(8_i64)).wrapping_add(((32_i64.wrapping_mul((l.v1133 as i64))).wrapping_add(24_i64)))) as u8) as i64))) as u64);
            return Some(if ((l.v1203 as i64) == 0_i64) { 3124 } else { 3126 });
        }
        3124 => {
            return Some(3125);
        }
        3125 => {
            let _ = sub_1724b0(&[0_i64, 71_i64, 0_i64]);
            return Some(3126);
        }
        3126 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v722 = (((l.v138 as i64).wrapping_add(32_i64)) as u64);
            return Some(if ((l.v1315 as i64) <= (l.v722 as i64)) { 3127 } else { 3129 });
        }
        3127 => {
            return Some(1833);
        }
        3128 => {
            return Some(3129);
        }
        3129 => {
            let _ = (l.v1255, l.v762);
            let _ = ((l.v1255.wrapping_add(8_i64)), l.v756);
            let _ = ((l.v1255.wrapping_add(16_i64)), l.v757);
            let _ = ((l.v1255.wrapping_add(24_i64)), l.v1205);
            let _ = ((l.v1255.wrapping_add(32_i64)), ((l.v1198 as i64).wrapping_add(0_i64)));
            let _ = ((l.v1255.wrapping_add(40_i64)), (l.v758 as i64));
            let _ = ((l.v1255.wrapping_add(44_i64)), (l.v1253 as i64));
            let _ = ((l.v1255.wrapping_add(48_i64)), (l.v759 as i64));
            let _ = ((l.v1255.wrapping_add(56_i64)), l.v760);
            let _ = (l.v1255, (l.v733 as i64));
            let _ = (l.v1255, l.v1187);
            let _ = (l.v1255, (l.v1214 as i64));
            let _ = (l.v1255, (l.v1197 as i64));
            let _ = (l.v1255, l.v1199);
            let _ = (l.v1255, __PAIR64__(&[l.v1285, (l.v761 as i64)]));
            let _ = ((l.v1134 as i64), sub_97dbd0(&[l.v1255]));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[(l.v1134 as i64)]));
            return Some(if (((l.v1135 as i64) & 1_i64) != 0_i64) { 3130 } else { 3153 });
        }
        3130 => {
            let _ = sub_97e390(&[l.v1235, l.v1255]);
            l.v1136 = ((l.v1235.wrapping_add(1_i64)) as u64);
            return Some(if (l.v1235 == -1_i64) { 3131 } else { 3132 });
        }
        3131 => {
            l.v1136 = (-1_i64 as u64);
            return Some(3132);
        }
        3132 => {
            l.v1137 = 4_i64;
            return Some(if ((l.v1136 as i64) >= 5_i64) { 3133 } else { 3134 });
        }
        3133 => {
            l.v1137 = (l.v1136 as i64);
            return Some(3134);
        }
        3134 => {
            l.v533 = ((4_i64.wrapping_mul(l.v1137)) as u64);
            return Some(if (((4_i64.wrapping_mul(l.v1137)) > 9223372036854775804_i64) || (((l.v1136 as i64).wrapping_shr((62_i64 as u32))) != 0_i64)) { 3135 } else { 3137 });
        }
        3135 => {
            return Some(3188);
        }
        3136 => {
            return Some(3137);
        }
        3137 => {
            l.v1138 = sub_308640(&[(4_i64.wrapping_mul(l.v1137)), 4_i64]);
            return Some(if (l.v1138 == 0_i64) { 3138 } else { 3141 });
        }
        3138 => {
            return Some(3139);
        }
        3139 => {
            let _ = sub_16c973(&[4_i64, (l.v533 as i64)]);
            return Some(3140);
        }
        3140 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(3141);
        }
        3141 => {
            l.v1139 = l.v1138;
            let _ = (l.v1138, ((l.v1198 as i64).wrapping_add(0_i64)));
            let _ = (l.v1222, l.v1137);
            let _ = ((l.v1222.wrapping_add(8_i64)), l.v1138);
            let _ = ((l.v1222.wrapping_add(16_i64)), 1_i64);
            let _ = (0_i64, l.v1255);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1255);
            l.v1140 = (_mm_loadu_si128(&[l.v1255]) as i128);
            l.v1141 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(16_i64))]) as i128);
            l.v1142 = (_mm_loadu_si128(&[(l.v1255.wrapping_add(32_i64))]) as i128);
            let _ = (0_i64, (l.v1255.wrapping_add(48_i64)));
            let _ = ((l.v1235.wrapping_add(32_i64)), (l.v1142 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v1141 as i64));
            let _ = (l.v1235, (l.v1140 as i64));
            l.i1 = 1_i64;
            return Some(3142);
        }
        3142 => {
            return Some(if true { 3143 } else { 3152 });
        }
        3143 => {
            let _ = ((l.v1143 as i64), sub_97dbd0(&[l.v1235]));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[(l.v1143 as i64)]));
            return Some(if ((l.v1144 as i64) != 1_i64) { 3145 } else { 3147 });
        }
        3144 => {
            let _ = ((l.v1222.wrapping_add(16_i64)), l.i1);
            return Some(3142);
        }
        3145 => {
            return Some(3152);
        }
        3146 => {
            return Some(3147);
        }
        3147 => {
            return Some(if (l.i1 == l.v1222) { 3148 } else { 3151 });
        }
        3148 => {
            let _ = sub_97e390(&[0_i64, l.v1235]);
            l.v1145 = ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3149 } else { 3150 });
        }
        3149 => {
            l.v1145 = -1_i64;
            return Some(3150);
        }
        3150 => {
            let _ = sub_1925a0(&[l.v1222, l.i1, l.v1145, 4_i64, 4_i64]);
            l.v1139 = (l.v1222.wrapping_add(8_i64));
            return Some(3151);
        }
        3151 => {
            let _ = ((l.v1139.wrapping_add(0_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[((l.v1198 as i64).wrapping_add(0_i64))])]));
            return Some(3142);
        }
        3152 => {
            l.v1187 = l.v1222;
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v1222.wrapping_add(8_i64)));
            return Some(3154);
        }
        3153 => {
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), 4_i64);
            l.v1187 = 0_i64;
            l.i1 = 0_i64;
            return Some(3154);
        }
        3154 => {
            l.v1286 = (((((l.v1286 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v6 = (3_i64 as u64);
            return Some(if ((l.v1270 as i64) > (l.v722 as i64)) { 3155 } else { 3160 });
        }
        3155 => {
            l.v726 = (208_i64.wrapping_mul((l.v722 as i64)));
            return Some(if ((l.v1269.wrapping_add(((208_i64.wrapping_mul((l.v722 as i64))).wrapping_add(56_i64)))) == 1_i64) { 3156 } else { 3159 });
        }
        3156 => {
            l.v1146 = ((l.v726.wrapping_add((l.v1269.wrapping_add(60_i64)))) as u64);
            l.v725 = (((((l.v725 as i64) >> 8) << 8) | (((if ((l.v1272 as i64) <= (l.v1146 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v726 = l.v1271;
            l.v727 = (((((l.v727 as i64) >> 8) << 8) | (((if (((l.v1272 as i64) <= (l.v1146 as i64)) || (l.v1271 == 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if (l.v727 == 0_i64) { 3157 } else { 3158 });
        }
        3157 => {
            l.v1286 = (((((l.v1286 as i64) >> 32) << 32) | ((((if ((l.v1271.wrapping_add(((368_i64.wrapping_mul((l.v1146 as i64))).wrapping_add(344_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v1271.wrapping_add(((368_i64.wrapping_mul((l.v1146 as i64))).wrapping_add(344_i64)))))) as u32) as i64)));
            return Some(3158);
        }
        3158 => {
            return Some(3159);
        }
        3159 => {
            return Some(3160);
        }
        _ => None,
    }
}

// split-helper 80/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3160..3200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part79(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97c440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97d240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3160 => {
            return Some(3168);
        }
        3161 => {
            return Some(3162);
        }
        3162 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(3163);
        }
        3163 => {
            let _ = sub_97c440(&[l.v1235, 0_i64, (l.v6 as i64), l.v1200]);
            l.v756 = l.v1235;
            return Some(if (l.v1235 == -2_i64) { 3164 } else { 3166 });
        }
        3164 => {
            return Some(2548);
        }
        3165 => {
            return Some(3166);
        }
        3166 => {
            l.v757 = (l.v1235.wrapping_add(8_i64));
            l.v1205 = (l.v1235.wrapping_add(16_i64));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), (l.v1235.wrapping_add(24_i64)));
            l.v758 = ((l.v1235.wrapping_add(32_i64)) as i32);
            l.v1253 = ((((((l.v1253 as i64) >> 32) << 32) | (((l.v1235.wrapping_add(36_i64)) as u32) as i64))) as u64);
            l.v759 = ((l.v1235.wrapping_add(40_i64)) as u64);
            l.v733 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v760 = (0_i64.wrapping_add(0_i64));
            l.v1214 = ((0_i64.wrapping_add(3_i64)) as u64);
            l.v1187 = (0_i64.wrapping_add(2_i64));
            l.v1199 = (0_i64.wrapping_add(1_i64));
            l.v1197 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v761 = ((0_i64.wrapping_add(4_i64)) as i32);
            l.v1285 = (((((l.v1285 as i64) >> 32) << 32) | (((0_i64.wrapping_add(5_i64)) as u32) as i64)));
            l.v762 = 4_i64;
            return Some(3120);
        }
        3167 => {
            return Some(3168);
        }
        3168 => {
            return Some(2640);
        }
        3169 => {
            return Some(3170);
        }
        3170 => {
            return Some(1967);
        }
        3171 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3172 } else { 3179 });
        }
        3172 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 3173 } else { 3175 });
        }
        3173 => {
            return Some(3206);
        }
        3174 => {
            return Some(3175);
        }
        3175 => {
            return Some(if ((((0_i64.wrapping_add(3_i64)) | (0_i64.wrapping_add(2_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 3176 } else { 3177 });
        }
        3176 => {
            l.v729 = (({ let _d = (0_i64.wrapping_add(3_i64)); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(2_i64)).wrapping_div(_d) } }) as u64);
            l.v157 = (({ let _d = (0_i64.wrapping_add(3_i64)); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(2_i64)).wrapping_rem(_d) } }) as u64);
            return Some(3178);
        }
        3177 => {
            l.v157 = (({ let _d = (0_i64.wrapping_add(6_i64)); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(4_i64)).wrapping_rem(_d) } }) as u64);
            l.v729 = (({ let _d = (0_i64.wrapping_add(6_i64)); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(4_i64)).wrapping_div(_d) } }) as u64);
            return Some(3178);
        }
        3178 => {
            l.v717 = ((l.v729 as i64).wrapping_sub(((if ((l.v157 as i64) < 4_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(3182);
        }
        3179 => {
            l.v717 = 0_i64;
            return Some(if ((0_i64.wrapping_add(1_i64)) >= (0_i64.wrapping_add(4_i64))) { 3180 } else { 3181 });
        }
        3180 => {
            l.v717 = ((0_i64.wrapping_add(1_i64)).wrapping_sub((0_i64.wrapping_add(4_i64))));
            return Some(3181);
        }
        3181 => {
            return Some(3182);
        }
        3182 => {
            l.v734 = ((l.v717.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v734 as i64) == 0_i64) { 3183 } else { 3184 });
        }
        3183 => {
            l.v734 = (-1_i64 as u64);
            return Some(3184);
        }
        3184 => {
            l.v735 = 4_i64;
            return Some(if ((l.v734 as i64) >= 5_i64) { 3185 } else { 3186 });
        }
        3185 => {
            l.v735 = (l.v734 as i64);
            return Some(3186);
        }
        3186 => {
            l.v718 = (l.v735 as u64);
            l.v533 = ((4_i64.wrapping_mul(l.v735)) as u64);
            return Some(if (((4_i64.wrapping_mul(l.v735)) > 9223372036854775804_i64) || (((l.v734 as i64).wrapping_shr((62_i64 as u32))) != 0_i64)) { 3187 } else { 3189 });
        }
        3187 => {
            return Some(3188);
        }
        3188 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, (l.v157 as i64)]);
            return Some(3189);
        }
        3189 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), sub_308640(&[(l.v533 as i64), 4_i64]));
            return Some(if ((l.v1216.wrapping_add(0_i64)) == 0_i64) { 3190 } else { 3192 });
        }
        3190 => {
            return Some(3139);
        }
        3191 => {
            return Some(3192);
        }
        3192 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), (l.v1196 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v1233 as i64));
            l.v736 = (_mm_load_si128(&[0_i64]) as i128);
            l.v737 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v738 = (_mm_load_si128(&[(l.v1231 as i64)]) as i128);
            let _ = (0_i64, (l.v1232 as i64));
            let _ = ((l.v1235.wrapping_add(32_i64)), (l.v738 as i64));
            let _ = ((l.v1235.wrapping_add(16_i64)), (l.v737 as i64));
            let _ = (l.v1235, (l.v736 as i64));
            l.v1195 = 1_i64;
            return Some(3193);
        }
        3193 => {
            return Some(if (2_i64 != 0_i64) { 3194 } else { 3203 });
        }
        3194 => {
            let _ = ((l.v740 as i64), sub_97d240(&[l.v1235]));
            let _ = (((l.v1198 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[(l.v740 as i64)]));
            return Some(if ((l.v741 as i64) != 1_i64) { 3195 } else { 3197 });
        }
        3195 => {
            return Some(2014);
        }
        3196 => {
            return Some(3197);
        }
        3197 => {
            return Some(if (l.v1195 != (l.v718 as i64)) { 3198 } else { 3201 });
        }
        3198 => {
            return Some(3199);
        }
        3199 => {
            let _ = (((l.v1216.wrapping_add(0_i64)).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[((l.v1198 as i64).wrapping_add(0_i64))])]));
            return Some(3193);
        }
        _ => None,
    }
}

// split-helper 81/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3200..3240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part80(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3200 => {
            return Some(3201);
        }
        3201 => {
            return Some(3203);
        }
        3202 => {
            return Some(3193);
        }
        3203 => {
            return Some(if (l.v1235 == -1_i64) { 3204 } else { 3211 });
        }
        3204 => {
            return Some(if ((l.v1235.wrapping_add(24_i64)) == 0_i64) { 3205 } else { 3207 });
        }
        3205 => {
            return Some(3206);
        }
        3206 => {
            let _ = sub_172870(&[0_i64]);
            return Some(3207);
        }
        3207 => {
            return Some(if ((((l.v1235.wrapping_add(24_i64)) | (l.v1235.wrapping_add(16_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 3208 } else { 3209 });
        }
        3208 => {
            l.v743 = ({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_div(_d) } });
            l.v744 = (({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            return Some(3210);
        }
        3209 => {
            l.v744 = (({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_rem(_d) } }) as u64);
            l.v743 = ({ let _d = (l.v1235.wrapping_add(24_i64)); if _d == 0 { 0_i64 } else { (l.v1235.wrapping_add(16_i64)).wrapping_div(_d) } });
            return Some(3210);
        }
        3210 => {
            l.v742 = (l.v743.wrapping_sub(((if ((l.v744 as i64) < 4_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(3214);
        }
        3211 => {
            l.v742 = 0_i64;
            return Some(if ((0_i64.wrapping_add(1_i64)) >= (0_i64.wrapping_add(4_i64))) { 3212 } else { 3213 });
        }
        3212 => {
            l.v742 = ((0_i64.wrapping_add(1_i64)).wrapping_sub((0_i64.wrapping_add(4_i64))));
            return Some(3213);
        }
        3213 => {
            return Some(3214);
        }
        3214 => {
            l.v745 = -1_i64;
            l.v746 = (l.v742.wrapping_add(1_i64));
            return Some(if (l.v746 != 0_i64) { 3215 } else { 3216 });
        }
        3215 => {
            l.v745 = l.v746;
            return Some(3216);
        }
        3216 => {
            l.v28 = ((if ((l.v718 as i64) as u64).overflowing_add(l.v745 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v747 = (((l.v718 as i64).wrapping_add(l.v745)) as u64);
            return Some(if ((l.v28 as i64) != 0_i64) { 3217 } else { 3221 });
        }
        3217 => {
            let _ = sub_16c973(&[0_i64, l.v739]);
            return Some(3218);
        }
        3218 => {
            let _ = sub_16c973(&[4_i64, 32_i64]);
            return Some(3219);
        }
        3219 => {
            let _ = (l.v1255, 4_i64);
            l.v1208 = 0_i64;
            return Some(3232);
        }
        3220 => {
            return Some(3221);
        }
        3221 => {
            l.v748 = ((2_i64.wrapping_mul((l.v718 as i64))) as u64);
            return Some(if ((l.v747 as i64) > (2_i64.wrapping_mul((l.v718 as i64)))) { 3222 } else { 3223 });
        }
        3222 => {
            l.v748 = ((l.v747 as i64) as u64);
            return Some(3223);
        }
        3223 => {
            l.v98 = ((l.v748 as i64) as u64);
            return Some(if ((l.v748 as i64) < 5_i64) { 3224 } else { 3225 });
        }
        3224 => {
            l.v98 = (4_i64 as u64);
            return Some(3225);
        }
        3225 => {
            l.v533 = ((4_i64.wrapping_mul((l.v98 as i64))) as u64);
            return Some(if (((l.v748 as i64) <= 4611686018427387903_i64) && ((4_i64.wrapping_mul((l.v98 as i64))) <= 9223372036854775804_i64)) { 3226 } else { 3231 });
        }
        3226 => {
            let _ = ((l.v1216.wrapping_add(0_i64)), sub_308690(&[(l.v1216.wrapping_add(0_i64))]));
            return Some(if ((l.v1216.wrapping_add(0_i64)) == 0_i64) { 3227 } else { 3229 });
        }
        3227 => {
            return Some(3219);
        }
        3228 => {
            return Some(3229);
        }
        3229 => {
            l.v718 = ((l.v98 as i64) as u64);
            return Some(3199);
        }
        3230 => {
            return Some(3231);
        }
        3231 => {
            l.v533 = (0_i64 as u64);
            return Some(3232);
        }
        3232 => {
            let _ = (l.v1208, (l.v533 as i64));
            let _ = sub_16c973(&[l.v1255, (0_i64.wrapping_add(0_i64))]);
            return Some(3233);
        }
        3233 => {
            let _ = sub_16c973(&[8_i64, (l.v138 as i64)]);
            return Some(3234);
        }
        3234 => {
            let _ = memcpy(&[l.v1288, l.v1267, 184_i64]);
            return Some(if ((l.v1206.wrapping_add(0_i64)) != 0_i64) { 3235 } else { 3236 });
        }
        3235 => {
            let _ = free(&[l.v1179]);
            return Some(3236);
        }
        3236 => {
            return Some(if ((l.v1204 as i64) != 0_i64) { 3237 } else { 3244 });
        }
        3237 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v1164 = ((l.v1209.wrapping_add(0_i64)).wrapping_add(96_i64));
            return Some(3238);
        }
        3238 => {
            return Some(if ((l.v1164.wrapping_sub(4_i64)) != 0_i64) { 3239 } else { 3240 });
        }
        3239 => {
            let _ = free(&[(l.v1164.wrapping_sub(3_i64))]);
            return Some(3240);
        }
        _ => None,
    }
}

// split-helper 82/82 | addr=0x91d800 | source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | blocks=3240..3278
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_91d800_part81(l: &mut Locals91D800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97abf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3240 => {
            return Some(if ((l.v1164.wrapping_sub(1_i64)) != 0_i64) { 3241 } else { 3242 });
        }
        3241 => {
            return Some(3242);
        }
        3242 => {
            l.v1164 = (l.v1164 as i64).wrapping_add(14_i64);
            l.v1204 = (l.v1204 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v1204 as i64) != 0_i64) { 3238 } else { 3243 });
        }
        3243 => {
            let _ = free(&[(l.v1209.wrapping_add(0_i64))]);
            return Some(3244);
        }
        3244 => {
            l.v1165 = l.v1265;
            l.v1186 = l.v1266;
            return Some(if (l.v1266 != 0_i64) { 3245 } else { 3260 });
        }
        3245 => {
            l.v1166 = 0_i64;
            return Some(3246);
        }
        3246 => {
            l.v1167 = (l.v1165.wrapping_add((80_i64.wrapping_mul(l.v1166))));
            return Some(if (l.v1167 != 0_i64) { 3247 } else { 3248 });
        }
        3247 => {
            let _ = free(&[(l.v1167.wrapping_add(1_i64))]);
            return Some(3248);
        }
        3248 => {
            l.v1168 = (l.v1167.wrapping_add(4_i64));
            l.v1169 = (l.v1167.wrapping_add(5_i64));
            return Some(if (l.v1169 != 0_i64) { 3249 } else { 3254 });
        }
        3249 => {
            l.v1170 = (l.v1168.wrapping_add(1_i64));
            return Some(3250);
        }
        3250 => {
            return Some(if ((l.v1170.wrapping_sub(1_i64)) != 0_i64) { 3251 } else { 3252 });
        }
        3251 => {
            return Some(3252);
        }
        3252 => {
            l.v1170 = (l.v1170 as i64).wrapping_add(3_i64);
            l.v1169 = (l.v1169 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v1169 != 0_i64) { 3250 } else { 3253 });
        }
        3253 => {
            return Some(3254);
        }
        3254 => {
            return Some(if ((l.v1167.wrapping_add(3_i64)) != 0_i64) { 3255 } else { 3256 });
        }
        3255 => {
            let _ = free(&[l.v1168]);
            return Some(3256);
        }
        3256 => {
            return Some(if ((l.v1167.wrapping_add(7_i64)) != 0_i64) { 3257 } else { 3258 });
        }
        3257 => {
            let _ = free(&[(l.v1167.wrapping_add(8_i64))]);
            return Some(3258);
        }
        3258 => {
            l.v1166 = (l.v1166.wrapping_add(1_i64));
            return Some(if (l.v1166 != l.v1186) { 3246 } else { 3259 });
        }
        3259 => {
            return Some(3260);
        }
        3260 => {
            return Some(if (l.v1264 != 0_i64) { 3261 } else { 3262 });
        }
        3261 => {
            let _ = free(&[l.v1165]);
            return Some(3262);
        }
        3262 => {
            return Some(if (((l.v1260.wrapping_add(1_i64)) != 0_i64) && ((17_i64.wrapping_mul((l.v1260.wrapping_add(1_i64)))) != -33_i64)) { 3263 } else { 3264 });
        }
        3263 => {
            let _ = free(&[((l.v1260.wrapping_add(0_i64)).wrapping_sub(((16_i64.wrapping_mul((l.v1260.wrapping_add(1_i64)))).wrapping_sub(16_i64))))]);
            return Some(3264);
        }
        3264 => {
            return Some(if (l.v1289 != 0_i64) { 3265 } else { 3266 });
        }
        3265 => {
            let _ = free(&[l.v1290]);
            return Some(3266);
        }
        3266 => {
            l.v1171 = l.v1201;
            l.v1172 = ((l.v1202 as i64) as u64);
            return Some(if ((l.v1202 as i64) != 0_i64) { 3267 } else { 3272 });
        }
        3267 => {
            l.v1173 = (l.v1201.wrapping_add(8_i64));
            return Some(3268);
        }
        3268 => {
            return Some(if ((l.v1173.wrapping_sub(1_i64)) != 0_i64) { 3269 } else { 3270 });
        }
        3269 => {
            return Some(3270);
        }
        3270 => {
            l.v1173 = (l.v1173 as i64).wrapping_add(3_i64);
            l.v1172 = (l.v1172 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v1172 as i64) != 0_i64) { 3268 } else { 3271 });
        }
        3271 => {
            return Some(3272);
        }
        3272 => {
            return Some(if (l.v1200 != 0_i64) { 3273 } else { 3274 });
        }
        3273 => {
            let _ = free(&[l.v1171]);
            return Some(3274);
        }
        3274 => {
            let _ = sub_97abf0(&[(l.v1163 as i64)]);
            return Some(if ((l.v1218.wrapping_sub(1_i64)) <= -3_i64) { 3275 } else { 3277 });
        }
        3275 => {
            return Some(3276);
        }
        3276 => {
            let _ = free(&[l.v1223]);
            return Some(3277);
        }
        3277 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x91d800 | size=49531B | source=crates/kr-assets/src/loaders/gltf_pre.rs:186
// attributed_module=kr_assets::loaders::gltf_pre | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/gltf_pre.rs:186 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_91d800(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64) {
    let mut l = Locals91D800 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        i1: 0_i64,
        ii: 0_i64,
        j: 0_u64,
        jj: 0_i64,
        k: 0_u64,
        kk: 0_u64,
        len: 0_u32,
        m: 0_i64,
        mm: 0_i64,
        n: 0_u64,
        nmemb: 0_u64,
        nn: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        skin_weights_ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v1000: false,
        v1001: 0_i64,
        v1002: 0_u64,
        v1003: 0_u64,
        v1004: 0_u64,
        v1005: 0_i64,
        v1006: 0_i64,
        v1007: 0_i64,
        v1008: 0_u64,
        v1009: 0_u64,
        v101: 0_i64,
        v1010: 0_u64,
        v1011: 0_u64,
        v1012: 0_i64,
        v1013: 0_i64,
        v1014: false,
        v1015: 0_i64,
        v1016: 0_u64,
        v1017: 0_u64,
        v1018: 0_u64,
        v1019: 0_i64,
        v102: 0_i64,
        v1020: 0_i64,
        v1021: 0_i64,
        v1022: 0_u64,
        v1023: 0_u64,
        v1024: 0_u64,
        v1025: 0_u64,
        v1026: 0_i64,
        v1027: 0_i64,
        v1028: false,
        v1029: 0_i64,
        v103: 0_i64,
        v1030: 0_u64,
        v1031: 0_u64,
        v1032: 0_u64,
        v1033: 0_i64,
        v1034: 0_i64,
        v1035: 0_i64,
        v1036: 0_u64,
        v1037: 0_u64,
        v1038: 0_u64,
        v1039: 0_u64,
        v104: 0_i64,
        v1040: 0_i64,
        v1041: 0_i64,
        v1042: false,
        v1043: 0_i64,
        v1044: 0_u64,
        v1045: 0_u64,
        v1046: 0_u64,
        v1047: 0_i64,
        v1048: 0_i64,
        v1049: 0_i64,
        v105: 0_i64,
        v1050: 0_u64,
        v1051: 0_u64,
        v1052: 0_u64,
        v1053: 0_u64,
        v1054: 0_i64,
        v1055: 0_i64,
        v1056: false,
        v1057: 0_i64,
        v1058: 0_u64,
        v1059: 0_u64,
        v106: 0_u64,
        v1060: 0_u64,
        v1061: 0_u64,
        v1062: 0_u64,
        v1063: 0_u64,
        v1064: 0_i64,
        v1065: 0_i64,
        v1066: false,
        v1067: 0_u64,
        v1068: 0_u64,
        v1069: 0_u64,
        v107: 0_i128,
        v1070: 0_i64,
        v1071: 0_i64,
        v1072: false,
        v1073: 0_u64,
        v1074: 0_u64,
        v1075: 0_u64,
        v1076: 0_i64,
        v1077: 0_i64,
        v1078: false,
        v1079: 0_u64,
        v108: 0_i128,
        v1080: 0_u64,
        v1081: 0_u64,
        v1082: 0_i64,
        v1083: 0_i64,
        v1084: false,
        v1085: 0_u64,
        v1086: 0_u64,
        v1087: 0_u64,
        v1088: 0_i64,
        v1089: 0_i64,
        v1090: false,
        v1091: 0_u64,
        v1092: 0_u64,
        v1093: 0_u64,
        v1094: 0_i64,
        v1095: 0_i64,
        v1096: false,
        v1097: 0_u64,
        v1098: 0_u64,
        v1099: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_i64,
        v1101: 0_i64,
        v1102: false,
        v1103: 0_u64,
        v1104: 0_u64,
        v1105: 0_u64,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: false,
        v1109: 0_u64,
        v1110: 0_u64,
        v1111: 0_u64,
        v1112: 0_i64,
        v1113: 0_i64,
        v1114: false,
        v1115: 0_i64,
        v1116: 0_u64,
        v1117: 0_i64,
        v1118: 0_u64,
        v1119: 0_i64,
        v112: 0_i128,
        v1120: 0_u64,
        v1121: 0_i64,
        v1122: 0_u64,
        v1123: 0_i64,
        v1124: 0_u64,
        v1125: 0_i64,
        v1126: 0_u64,
        v1127: 0_i64,
        v1128: 0_u64,
        v1129: 0_i64,
        v113: 0_i64,
        v1130: 0_u64,
        v1131: 0_i64,
        v1132: 0_u64,
        v1133: 0_u64,
        v1134: 0_i128,
        v1135: 0_i8,
        v1136: 0_u64,
        v1137: 0_i64,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i64,
        v1140: 0_i128,
        v1141: 0_i128,
        v1142: 0_i128,
        v1143: 0_i128,
        v1144: 0_i32,
        v1145: 0_i64,
        v1146: 0_u64,
        v1147: 0_u64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i64,
        v1150: 0_i128,
        v1151: 0_i128,
        v1152: 0_i64,
        v1154: 0_i128,
        v1155: 0_i64,
        v1156: 0.0_f64,
        v1157: 0_i64,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i64,
        v1160: 0_i128,
        v1161: 0_i128,
        v1162: 0_i64,
        v1163: 0.0_f64,
        v1164: 0_i64,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1168: 0_i64,
        v1169: 0_i64,
        v117: 0_i128,
        v1170: 0_i64,
        v1171: 0_i64,
        v1172: 0_u64,
        v1173: 0_i64,
        v1174: 0_u64,
        v1175: 0_i64,
        v1176: 0_i64,
        v1177: 0_i64,
        v1178: 0_i64,
        v1179: 0_i64,
        v118: 0_i64,
        v1180: 0_i64,
        v1181: 0_i64,
        v1182: 0_i64,
        v1183: 0_i64,
        v1184: 0_i64,
        v1185: 0_i64,
        v1186: 0_i64,
        v1187: 0_i64,
        v1188: 0_u64,
        v1189: 0_i64,
        v119: 0_i64,
        v1190: 0_i64,
        v1191: 0_i64,
        v1192: 0_u64,
        v1193: 0_i64,
        v1194: 0_i64,
        v1195: 0_i64,
        v1196: 0_i32,
        v1197: 0_u64,
        v1198: 0_i128,
        v1199: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v1200: 0_i64,
        v1201: 0_i64,
        v1202: 0_u64,
        v1203: 0_u64,
        v1204: 0_u64,
        v1205: 0_i64,
        v1206: 0_i64,
        v1207: 0_i128,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_u64,
        v1210: 0_i64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_u64,
        v1215: 0_i64,
        v1216: 0_i64,
        v1217: 0_i128,
        v1218: 0_i64,
        v1219: 0_i64,
        v122: 0_i64,
        v1220: 0_i64,
        v1221: 0_i64,
        v1222: 0_i64,
        v1223: 0_i64,
        v1224: 0_u64,
        v1226: 0_i128,
        v1227: 0_i128,
        v1228: 0_i128,
        v1229: 0_i8,
        v123: 0_i8,
        v1231: 0_i128,
        v1232: 0_i128,
        v1233: 0_i128,
        v1235: 0_i64,
        v1238: 0_i8,
        v1239: 0_i64,
        v124: 0_i64,
        v1240: 0_i64,
        v1241: 0_i64,
        v1242: 0_i64,
        v1243: 0_i32,
        v1244: 0_i128,
        v1245: 0_i64,
        v1246: 0_i32,
        v1247: 0_i128,
        v1248: 0_i32,
        v1249: 0_i8,
        v125: 0_i64,
        v1250: 0_i8,
        v1251: 0_i32,
        v1252: 0_i8,
        v1253: 0_u64,
        v1254: 0_i64,
        v1255: 0_i64,
        v1256: 0_i64,
        v1257: 0_i64,
        v1258: 0_i64,
        v1259: 0_u64,
        v126: 0_i64,
        v1260: 0_i64,
        v1261: 0_i128,
        v1262: 0_i64,
        v1263: 0_u64,
        v1264: 0_i64,
        v1265: 0_i64,
        v1266: 0_i64,
        v1267: 0_i64,
        v1268: 0_i64,
        v1269: 0_i64,
        v127: 0_i64,
        v1270: 0_i128,
        v1271: 0_i64,
        v1272: 0_i128,
        v1273: 0_i64,
        v1274: 0_u64,
        v1275: 0_u64,
        v1276: 0_i64,
        v1277: 0_i64,
        v1278: 0_i64,
        v1279: 0_i64,
        v128: 0_i64,
        v1280: 0_i128,
        v1281: 0_i64,
        v1282: 0_i64,
        v1283: 0_i32,
        v1284: 0_i8,
        v1285: 0_i64,
        v1286: 0_i64,
        v1287: 0_u64,
        v1288: 0_i64,
        v1289: 0_i64,
        v129: 0_i64,
        v1290: 0_i64,
        v1291: 0_u64,
        v1292: 0_i128,
        v1293: 0_i64,
        v1294: 0_i128,
        v1296: 0_u64,
        v1297: 0_i128,
        v1298: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v1300: 0_u64,
        v1301: 0_i128,
        v1302: 0_i8,
        v1303: 0_i64,
        v1304: 0_i64,
        v1305: 0_i64,
        v1306: 0_i64,
        v1307: 0_u64,
        v1308: 0_i64,
        v131: 0_i64,
        v1310: 0_i64,
        v1311: 0_u64,
        v1312: 0_i64,
        v1313: 0_u64,
        v1314: 0_i64,
        v1315: 0_u64,
        v1316: 0_i64,
        v1317: 0_u64,
        v1318: 0_i64,
        v1319: 0_u64,
        v132: 0_u64,
        v1320: 0_i64,
        v1321: 0_u64,
        v1322: 0_i32,
        v1323: 0_u32,
        v1324: 0_i64,
        v1325: 0_i64,
        v1327: 0_u64,
        v1328: 0_i64,
        v133: 0_u64,
        v134: 0_u64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_u64,
        v145: 0_i128,
        v146: 0_i64,
        v15: 0_i64,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0.0_f64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_u64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_u64,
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
        v189: 0_u64,
        v19: 0_i64,
        v190: 0_u64,
        v192: 0_i64,
        v194: 0_u64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_u64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_u64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_u64,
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
        v238: 0_i128,
        v239: 0_i128,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i128,
        v244: 0_u64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_i128,
        v249: 0_i32,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i32,
        v253: 0_i64,
        v254: 0_i128,
        v255: 0_i8,
        v256: 0_u64,
        v257: 0_i8,
        v258: 0_i32,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i32,
        v264: 0_u64,
        v265: 0_u64,
        v266: 0_i32,
        v267: 0_u64,
        v268: 0_u64,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0_u64,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_u64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_u32,
        v277: 0_i64,
        v278: 0_i32,
        v279: 0_u8,
        v28: false,
        v280: 0_i64,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_u64,
        v289: 0_u64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_u64,
        v299: 0_i64,
        v30: 0_u128,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i128,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_u64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_u64,
        v323: 0_u64,
        v324: 0_i64,
        v325: 0_u64,
        v326: 0_u64,
        v327: 0_u64,
        v328: 0_u64,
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
        v34: false,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_u64,
        v345: 0_i64,
        v347: 0_u64,
        v348: 0_i64,
        v349: 0_u64,
        v35: 0_i64,
        v350: 0_u64,
        v351: 0_i64,
        v352: 0_u64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_u64,
        v356: 0_u64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i128,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i128,
        v367: 0_u64,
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
        v379: 0_u64,
        v38: 0_i64,
        v380: 0_u64,
        v381: 0_i64,
        v382: 0_i128,
        v383: 0_u64,
        v384: 0_u64,
        v385: 0_i64,
        v386: 0_u64,
        v387: 0_i64,
        v388: 0_u64,
        v389: 0_u64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_u64,
        v392: 0_i64,
        v393: 0_u64,
        v394: 0_u64,
        v395: 0_u64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_u64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_u64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_u64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_u64,
        v408: 0_u64,
        v409: 0_i32,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_u32,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_u64,
        v417: 0_i64,
        v418: 0_u64,
        v419: 0_i64,
        v42: false,
        v420: 0_u64,
        v421: 0_i128,
        v422: 0_i128,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_u64,
        v427: 0_u64,
        v428: 0_i64,
        v429: 0_u64,
        v43: 0_i64,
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
        v44: 0_i64,
        v440: 0_i128,
        v441: 0_i128,
        v442: 0_i128,
        v443: 0_i128,
        v444: 0_i128,
        v445: 0_i128,
        v446: 0_i128,
        v447: 0_i128,
        v448: 0_i128,
        v449: 0_i64,
        v45: 0_u64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_u64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i128,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i8,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i128,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i32,
        v465: 0_i128,
        v466: 0_i128,
        v467: 0_i128,
        v468: 0_i64,
        v469: 0_i128,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_u64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_u64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_u64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i128,
        v509: 0_i128,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i128,
        v512: 0_i32,
        v513: 0_i128,
        v514: 0_i32,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i128,
        v527: 0_i128,
        v528: 0_i128,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_u64,
        v533: 0_u64,
        v534: 0_i64,
        v535: 0_u64,
        v536: 0_i64,
        v537: 0_u64,
        v538: 0_u64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i128,
        v547: 0_i128,
        v548: 0_u64,
        v549: 0_u64,
        v55: 0_i64,
        v550: 0_u64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i32,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_u64,
        v563: 0_i64,
        v564: 0_u64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_u64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_u64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_u64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_u64,
        v58: 0_i64,
        v580: 0_u64,
        v581: 0_i64,
        v582: 0_u64,
        v583: 0_u64,
        v584: 0_u64,
        v585: 0_u64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_u64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_u64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_u64,
        v595: 0_i64,
        v596: 0_u64,
        v597: 0_i64,
        v598: 0_u64,
        v599: 0_u64,
        v6: 0_u64,
        v60: 0_i64,
        v600: 0_i64,
        v601: false,
        v602: 0_u64,
        v603: 0_u64,
        v604: 0_i64,
        v605: false,
        v606: 0_u64,
        v607: 0_u64,
        v608: 0_u64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_u64,
        v611: 0_u64,
        v612: 0_i64,
        v613: false,
        v614: 0_u64,
        v615: 0_u64,
        v616: 0_u64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i128,
        v621: 0_i128,
        v622: 0_i128,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_u64,
        v629: 0_u64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: false,
        v633: 0_u64,
        v634: 0_i64,
        v635: 0_u64,
        v636: 0_i64,
        v637: 0_i128,
        v638: 0_i128,
        v639: 0_i128,
        v64: 0_u64,
        v640: 0_i128,
        v641: 0_i128,
        v642: 0_i128,
        v644: 0_i128,
        v645: 0_i128,
        v646: 0_i128,
        v647: 0_i64,
        v648: 0_u64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i128,
        v655: 0_i128,
        v656: 0_i128,
        v657: 0_i128,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_u64,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_u64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i32,
        v668: 0_i64,
        v669: 0_u64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_u64,
        v672: 0_i32,
        v673: 0_u64,
        v674: 0_u64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i128,
        v685: 0_i128,
        v686: 0_i128,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i128,
        v690: 0_i64,
        v692: 0_i32,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_u64,
        v697: 0_i64,
        v698: 0_u64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0.0_f32,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i32,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_u64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i128,
        v710: 0_u64,
        v711: 0_u64,
        v712: 0_i128,
        v713: 0_i128,
        v714: 0_i128,
        v715: 0_i128,
        v716: 0_i32,
        v717: 0_i64,
        v718: 0_u64,
        v719: 0_u64,
        v72: 0_i128,
        v720: 0_u64,
        v721: 0_u64,
        v722: 0_u64,
        v723: 0_i128,
        v724: 0_i128,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0_i64,
        v729: 0_u64,
        v73: 0_i32,
        v730: 0_i64,
        v731: 0_u64,
        v732: 0_i64,
        v733: 0_u64,
        v734: 0_u64,
        v735: 0_i64,
        v736: 0_i128,
        v737: 0_i128,
        v738: 0_i128,
        v739: 0_i64,
        v74: 0_i64,
        v740: 0_i128,
        v741: 0_i32,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_u64,
        v745: 0_i64,
        v746: 0_i64,
        v747: 0_u64,
        v748: 0_u64,
        v749: 0_i64,
        v75: 0_i128,
        v750: 0_i64,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i64,
        v754: 0_i64,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_i32,
        v759: 0_u64,
        v76: 0_i32,
        v760: 0_i64,
        v761: 0_i32,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_u64,
        v765: 0_i64,
        v766: 0_u64,
        v767: 0_i64,
        v768: 0_u64,
        v769: 0_i64,
        v77: 0_i64,
        v770: 0_u64,
        v771: 0_i64,
        v772: 0_u64,
        v773: 0_i64,
        v774: 0_u64,
        v775: 0_i64,
        v776: 0_u64,
        v777: 0_i64,
        v778: 0_u64,
        v779: 0_i64,
        v78: 0_i64,
        v780: 0_u64,
        v781: 0_u64,
        v782: 0_i128,
        v783: 0_i128,
        v784: 0_i128,
        v785: 0_i128,
        v786: 0_i128,
        v787: 0_i64,
        v788: 0_i8,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_u64,
        v792: 0_u64,
        v793: 0_u64,
        v794: 0_u64,
        v795: 0_u64,
        v796: 0_u64,
        v797: 0_u64,
        v798: 0_u64,
        v799: 0_u64,
        v8: 0_u64,
        v80: 0_i64,
        v800: 0_u64,
        v801: 0_u64,
        v802: 0_u64,
        v803: 0_u64,
        v804: 0_u64,
        v805: 0_u64,
        v806: 0_u64,
        v807: 0_u64,
        v808: 0_u64,
        v809: 0_u64,
        v81: 0_i64,
        v810: 0_u64,
        v811: 0_u64,
        v812: 0_i64,
        v813: 0_i64,
        v814: false,
        v815: 0_u64,
        v816: 0_u64,
        v817: 0_i64,
        v818: 0_i64,
        v819: false,
        v82: 0_i128,
        v820: 0_u64,
        v821: 0_u64,
        v822: 0_i64,
        v823: 0_i64,
        v824: false,
        v825: 0_u64,
        v826: 0_u64,
        v827: 0_i64,
        v828: 0_i64,
        v829: false,
        v83: 0_i64,
        v830: 0_u64,
        v831: 0_u64,
        v832: 0_i64,
        v833: 0_i64,
        v834: false,
        v835: 0_u64,
        v836: 0_u64,
        v837: 0_i64,
        v838: 0_i64,
        v839: false,
        v84: 0_i128,
        v840: 0_u64,
        v841: 0_u64,
        v842: 0_i64,
        v843: 0_i64,
        v844: false,
        v845: 0_u64,
        v846: 0_u64,
        v847: 0_i64,
        v848: 0_i64,
        v849: false,
        v85: 0_i64,
        v850: 0_u64,
        v851: 0_u64,
        v852: 0_i64,
        v853: 0_i64,
        v854: false,
        v855: 0_u64,
        v856: 0_u64,
        v857: 0_u64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: false,
        v861: 0_u64,
        v862: 0_u64,
        v863: 0_u64,
        v864: 0_i64,
        v865: 0_i64,
        v866: false,
        v867: 0_u64,
        v868: 0_u64,
        v869: 0_u64,
        v87: 0_i64,
        v870: 0_i64,
        v871: 0_i64,
        v872: false,
        v873: 0_u64,
        v874: 0_u64,
        v875: 0_u64,
        v876: 0_i64,
        v877: 0_i64,
        v878: false,
        v879: 0_u64,
        v88: 0_i64,
        v880: 0_u64,
        v881: 0_u64,
        v882: 0_i64,
        v883: 0_i64,
        v884: false,
        v885: 0_u64,
        v886: 0_u64,
        v887: 0_u64,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: false,
        v891: 0_u64,
        v892: 0_u64,
        v893: 0_u64,
        v894: 0_i64,
        v895: 0_i64,
        v896: false,
        v897: 0_u64,
        v898: 0_u64,
        v899: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i64,
        v901: 0_i64,
        v902: false,
        v903: 0_u64,
        v904: 0_u64,
        v905: 0_u64,
        v906: 0_i64,
        v907: 0_i64,
        v908: false,
        v909: 0_i64,
        v91: 0_i64,
        v910: 0_u64,
        v911: 0_i64,
        v912: 0_i128,
        v913: 0_i64,
        v914: 0_u64,
        v915: 0_i64,
        v916: 0_i64,
        v917: 0_i64,
        v918: 0_i64,
        v919: 0_u64,
        v92: 0_i64,
        v920: 0_u64,
        v921: 0_i64,
        v922: 0_i64,
        v923: 0_i64,
        v924: 0_i128,
        v925: 0_i128,
        v926: 0_i128,
        v928: 0_i64,
        v929: 0_i64,
        v93: 0_i64,
        v930: 0_u64,
        v931: 0_i64,
        v932: 0_u64,
        v933: 0_i64,
        v934: 0_u64,
        v935: 0_i64,
        v936: 0_i64,
        v937: 0_i64,
        v938: 0_u64,
        v939: 0_u64,
        v94: 0_i64,
        v940: 0_u64,
        v941: 0_u64,
        v942: 0_i64,
        v943: 0_i64,
        v944: false,
        v945: 0_i64,
        v946: 0_u64,
        v947: 0_u64,
        v948: 0_u64,
        v949: 0_i64,
        v95: 0_u64,
        v950: 0_i64,
        v951: 0_i64,
        v952: 0_u64,
        v953: 0_u64,
        v954: 0_u64,
        v955: 0_u64,
        v956: 0_i64,
        v957: 0_i64,
        v958: false,
        v959: 0_i64,
        v96: 0_i64,
        v960: 0_u64,
        v961: 0_u64,
        v962: 0_u64,
        v963: 0_i64,
        v964: 0_i64,
        v965: 0_i64,
        v966: 0_u64,
        v967: 0_u64,
        v968: 0_u64,
        v969: 0_u64,
        v97: 0_i64,
        v970: 0_i64,
        v971: 0_i64,
        v972: false,
        v973: 0_i64,
        v974: 0_u64,
        v975: 0_u64,
        v976: 0_u64,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_u64,
        v980: 0_u64,
        v981: 0_u64,
        v982: 0_u64,
        v983: 0_u64,
        v984: 0_i64,
        v985: 0_i64,
        v986: false,
        v987: 0_i64,
        v988: 0_u64,
        v989: 0_u64,
        v990: 0_u64,
        v991: 0_i64,
        v992: 0_i64,
        v993: 0_i64,
        v994: 0_u64,
        v995: 0_u64,
        v996: 0_u64,
        v997: 0_u64,
        v998: 0_i64,
        v999: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_91d800_part0(&mut l, _pc),
            1 => sub_91d800_part1(&mut l, _pc),
            2 => sub_91d800_part2(&mut l, _pc),
            3 => sub_91d800_part3(&mut l, _pc),
            4 => sub_91d800_part4(&mut l, _pc),
            5 => sub_91d800_part5(&mut l, _pc),
            6 => sub_91d800_part6(&mut l, _pc),
            7 => sub_91d800_part7(&mut l, _pc),
            8 => sub_91d800_part8(&mut l, _pc),
            9 => sub_91d800_part9(&mut l, _pc),
            10 => sub_91d800_part10(&mut l, _pc),
            11 => sub_91d800_part11(&mut l, _pc),
            12 => sub_91d800_part12(&mut l, _pc),
            13 => sub_91d800_part13(&mut l, _pc),
            14 => sub_91d800_part14(&mut l, _pc),
            15 => sub_91d800_part15(&mut l, _pc),
            16 => sub_91d800_part16(&mut l, _pc),
            17 => sub_91d800_part17(&mut l, _pc),
            18 => sub_91d800_part18(&mut l, _pc),
            19 => sub_91d800_part19(&mut l, _pc),
            20 => sub_91d800_part20(&mut l, _pc),
            21 => sub_91d800_part21(&mut l, _pc),
            22 => sub_91d800_part22(&mut l, _pc),
            23 => sub_91d800_part23(&mut l, _pc),
            24 => sub_91d800_part24(&mut l, _pc),
            25 => sub_91d800_part25(&mut l, _pc),
            26 => sub_91d800_part26(&mut l, _pc),
            27 => sub_91d800_part27(&mut l, _pc),
            28 => sub_91d800_part28(&mut l, _pc),
            29 => sub_91d800_part29(&mut l, _pc),
            30 => sub_91d800_part30(&mut l, _pc),
            31 => sub_91d800_part31(&mut l, _pc),
            32 => sub_91d800_part32(&mut l, _pc),
            33 => sub_91d800_part33(&mut l, _pc),
            34 => sub_91d800_part34(&mut l, _pc),
            35 => sub_91d800_part35(&mut l, _pc),
            36 => sub_91d800_part36(&mut l, _pc),
            37 => sub_91d800_part37(&mut l, _pc),
            38 => sub_91d800_part38(&mut l, _pc),
            39 => sub_91d800_part39(&mut l, _pc),
            40 => sub_91d800_part40(&mut l, _pc),
            41 => sub_91d800_part41(&mut l, _pc),
            42 => sub_91d800_part42(&mut l, _pc),
            43 => sub_91d800_part43(&mut l, _pc),
            44 => sub_91d800_part44(&mut l, _pc),
            45 => sub_91d800_part45(&mut l, _pc),
            46 => sub_91d800_part46(&mut l, _pc),
            47 => sub_91d800_part47(&mut l, _pc),
            48 => sub_91d800_part48(&mut l, _pc),
            49 => sub_91d800_part49(&mut l, _pc),
            50 => sub_91d800_part50(&mut l, _pc),
            51 => sub_91d800_part51(&mut l, _pc),
            52 => sub_91d800_part52(&mut l, _pc),
            53 => sub_91d800_part53(&mut l, _pc),
            54 => sub_91d800_part54(&mut l, _pc),
            55 => sub_91d800_part55(&mut l, _pc),
            56 => sub_91d800_part56(&mut l, _pc),
            57 => sub_91d800_part57(&mut l, _pc),
            58 => sub_91d800_part58(&mut l, _pc),
            59 => sub_91d800_part59(&mut l, _pc),
            60 => sub_91d800_part60(&mut l, _pc),
            61 => sub_91d800_part61(&mut l, _pc),
            62 => sub_91d800_part62(&mut l, _pc),
            63 => sub_91d800_part63(&mut l, _pc),
            64 => sub_91d800_part64(&mut l, _pc),
            65 => sub_91d800_part65(&mut l, _pc),
            66 => sub_91d800_part66(&mut l, _pc),
            67 => sub_91d800_part67(&mut l, _pc),
            68 => sub_91d800_part68(&mut l, _pc),
            69 => sub_91d800_part69(&mut l, _pc),
            70 => sub_91d800_part70(&mut l, _pc),
            71 => sub_91d800_part71(&mut l, _pc),
            72 => sub_91d800_part72(&mut l, _pc),
            73 => sub_91d800_part73(&mut l, _pc),
            74 => sub_91d800_part74(&mut l, _pc),
            75 => sub_91d800_part75(&mut l, _pc),
            76 => sub_91d800_part76(&mut l, _pc),
            77 => sub_91d800_part77(&mut l, _pc),
            78 => sub_91d800_part78(&mut l, _pc),
            79 => sub_91d800_part79(&mut l, _pc),
            80 => sub_91d800_part80(&mut l, _pc),
            81 => sub_91d800_part81(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
