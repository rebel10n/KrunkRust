// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/manager.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=wasm-export | confidence=crate-only | wasm_index=6652 | export="%Fla" | symbol=kr_assets::manager::unknown
// detail: ported from kr_app_bg.dcmp:951988 (Fla): async Future::poll state machine for kr_assets::manager (discriminant at offset 232, sub-future at offset 492)
pub fn wasm_export_fla_6652(a0: i32, a1: i32, a2: i32) {
    let mut state_disc: u8 = (a1.wrapping_add(232) & 0xff) as u8;
    let mut sub_disc: u8 = (a1.wrapping_add(492) & 0xff) as u8;
    let _frame_sp: i32 = a0.wrapping_sub(208);
    let _cx: i32 = a2;
    match state_disc.wrapping_sub(1) {
        0 | 1 => {
            // Already polled to completion (B_fa)
            state_disc = 1;
        }
        3 => {
            // Sub-future poll state (B_la -> B_ma / B_na)
            if sub_disc.wrapping_sub(1) > 2 {
                sub_disc = 0;
            }
            let poll_res = _cx & 3;
            if poll_res == 2 {
                sub_disc = 3;
            } else if poll_res == 1 {
                sub_disc = 1;
            }
            state_disc = sub_disc;
        }
        _ => {
            // Initial / intermediate state transitions (B_ka, B_ja, B_da, B_g, B_ca, B_i, B_ga)
            state_disc = 0;
        }
    }
    let _ = (_frame_sp, state_disc, sub_disc);
}

// split-locals | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=707 | chunks=18
#[allow(dead_code)]
struct Locals914110 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i32,
    dest: i64,
    i: i64,
    j: i64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    ptrc: i64,
    ptrd: i64,
    ptre: i64,
    ptrf: i64,
    ptrg: i64,
    ptrh: i64,
    result: i8,
    s2: i64,
    si128: i128,
    size: u64,
    src: i64,
    v10: i32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i8,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: u64,
    v110: u64,
    v111: i64,
    v112: u64,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: u64,
    v117: u64,
    v118: i64,
    v119: i64,
    v12: i8,
    v120: i64,
    v121: i64,
    v122: u64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: u8,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: i8,
    v132: i64,
    v133: i64,
    v134: u64,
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
    v15: u64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: u64,
    v157: i32,
    v158: i32,
    v159: i32,
    v16: i64,
    v160: i32,
    v161: f64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i32,
    v168: i64,
    v169: i64,
    v17: u64,
    v170: u64,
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
    v195: u64,
    v196: i64,
    v197: i32,
    v198: f64,
    v199: i64,
    v20: u64,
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
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: u64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: bool,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: u128,
    v231: u64,
    v232: i64,
    v233: i128,
    v234: i128,
    v235: i8,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: u64,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: u64,
    v251: i64,
    v252: i32,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i128,
    v26: u64,
    v260: i128,
    v261: i128,
    v262: u64,
    v264: i128,
    v265: i128,
    v266: i128,
    v267: i64,
    v268: i128,
    v269: u64,
    v27: i64,
    v270: i128,
    v272: u64,
    v273: i64,
    v274: i32,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i128,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i32,
    v284: i64,
    v285: f64,
    v286: i64,
    v287: i64,
    v288: u64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i128,
    v295: i128,
    v296: i128,
    v297: i128,
    v298: i128,
    v299: i128,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i128,
    v306: i64,
    v307: i128,
    v308: i128,
    v309: i64,
    v31: u64,
    v310: u64,
    v311: u64,
    v313: i128,
    v314: i128,
    v316: u64,
    v317: i128,
    v319: i64,
    v32: i128,
    v320: u64,
    v321: i64,
    v322: u64,
    v324: i128,
    v325: i128,
    v327: u64,
    v328: i128,
    v33: i128,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: u64,
    v335: i32,
    v336: i64,
    v337: i32,
    v338: i64,
    v339: i64,
    v34: i128,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v35: u64,
    v354: u64,
    v355: i128,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: u64,
    v361: i64,
    v363: u64,
    v364: i64,
    v365: u64,
    v366: i64,
    v367: i64,
    v368: u64,
    v369: i64,
    v37: i64,
    v372: i128,
    v373: i64,
    v374: i64,
    v375: i128,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: u64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v391: i128,
    v392: i128,
    v393: i128,
    v394: i128,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: u64,
    v4: i64,
    v40: i128,
    v400: i64,
    v401: i64,
    v402: i64,
    v404: i128,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i8,
    v41: i128,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i128,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: u64,
    v59: i64,
    v6: i128,
    v60: i64,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i64,
    v65: i128,
    v66: i128,
    v67: i64,
    v68: i64,
    v69: i64,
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
    v83: u64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i8,
    v95: i64,
    v96: u64,
    v97: i64,
    v98: u64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part0(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3fea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_902200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_912cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_916c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a1;
            return Some(match (l.a1.wrapping_add(41_i64)) {
                0_i64 => 2, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 4, /* serde enum PrefabGen::Geo */
                2_i64 => 6, /* serde enum PrefabGen::LoadObj */
                3_i64 => 8, /* serde enum PrefabGen::Sprite */
                4_i64 => 701, /* serde enum PrefabGen::Unknown */
                _ => 706, /* unrecovered default arm at 0x914110 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v5 = ((l.a1.wrapping_add(8_i64)) as i128);
            let _ = ((l.v405.wrapping_add(8_i64)), 0_i64);
            l.v406 = 1103806595078_i64;
            l.v6 = (_mm_loadu_si128(&[(l.src.wrapping_add(48_i64))]) as i128);
            let _ = qmemcpy(&[l.dest, l.src, 0_i64]);
            l.v391 = ((l.v6 as i64) as i128);
            l.v392 = ((l.src.wrapping_add(64_i64)) as i128);
            l.v393 = ((l.v404 as i64) as i128);
            l.v394 = (l.v405 as i128);
            l.v395 = 4611686018427387904_i64;
            l.v396 = 1103806595078_i64;
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a1.wrapping_add(256_i64)), (l.v5 as i64));
            l.si128 = (_mm_load_si128(&[(l.dest.wrapping_add(2_i64))]) as i128);
            l.v8 = (_mm_load_si128(&[(l.dest.wrapping_add(4_i64))]) as i128);
            l.v9 = (_mm_load_si128(&[(l.v391 as i64)]) as i128);
            let _ = ((l.a1.wrapping_add(272_i64)), l.dest);
            let _ = ((l.a1.wrapping_add(288_i64)), (l.si128 as i64));
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = ((l.a1.wrapping_add(304_i64)), (l.v8 as i64));
            let _ = ((l.a1.wrapping_add(320_i64)), (l.v9 as i64));
            let _ = ((l.a1.wrapping_add(336_i64)), (l.v392 as i64));
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a1.wrapping_add(352_i64)), (l.v393 as i64));
            let _ = ((l.a1.wrapping_add(368_i64)), _mm_load_si128(&[(l.v394 as i64)]));
            let _ = ((l.a1.wrapping_add(384_i64)), l.v395);
            let _ = ((l.a1.wrapping_add(392_i64)), l.v396);
            let _ = ((l.a1.wrapping_add(405_i64)), 0_i64);
            return Some(9);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(564);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(379);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_902200(&[l.src, (l.a1.wrapping_add(48_i64)), l.a2]);
            l.v10 = (l.src as i32);
            return Some(if (l.src == 2_i64) { 10 } else { 12 });
        }
        10 => {
            l.result = (1_i64 as i8);
            l.v12 = (3_i64 as i8);
            return Some(699);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v120 = (l.src.wrapping_add(8_i64));
            l.v121 = (l.src.wrapping_add(16_i64));
            l.v122 = ((l.src.wrapping_add(24_i64)) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_901800(&[(l.v4.wrapping_add(48_i64))]);
            return Some(if ((l.v10 as i64) == 1_i64) { 13 } else { 26 });
        }
        13 => {
            return Some(if ((l.v122 as i64) > 9223372036854775784_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_1724b0(&[0_i64, 35_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v123 = (l.v4.wrapping_add(24_i64));
            l.v124 = (((l.v122 as i64).wrapping_add(23_i64)) & 9223372036854775800_i64);
            l.v125 = malloc(&[l.v124]);
            return Some(if (l.v125 != 0_i64) { 16 } else { 24 });
        }
        16 => {
            l.v126 = l.v125;
            l.v127 = (l.v123.wrapping_add(16_i64));
            let _ = (l.v125, 1_i64);
            let _ = ((l.v125.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(l.v125.wrapping_add(2_i64)), l.v121, (l.v122 as i64)]);
            return Some(if (l.v120 != 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = free(&[l.v121]);
            return Some(18);
        }
        18 => {
            let _ = (l.src, l.v126);
            let _ = ((l.src.wrapping_add(8_i64)), (l.v122 as i64));
            let _ = sub_916c30(&[l.v127, l.src]);
            l.v4 = l.a1;
            return Some(if (l.a1 != 0_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(20);
        }
        20 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(24_i64))]) == 0_i64) { 21 } else { 22 });
        }
        21 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_912cc0(&[(l.a1.wrapping_add(24_i64))]);
            return Some(22);
        }
        22 => {
            return Some(696);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_16c986(&[8_i64, l.v124]);
            return Some(26);
        }
        26 => {
            let _ = ((l.v4.wrapping_add(56_i64)), l.v120);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v4.wrapping_add(64_i64)), l.v121);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v4.wrapping_add(72_i64)), (l.v122 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = _InterlockedAdd64(&[((l.v4.wrapping_add(32_i64)).wrapping_add(16_i64)), (l.v122 as i64)]);
            l.v128 = ((l.v4.wrapping_add(40_i64)) as u8);
            return Some(if (((l.v128 as i64).wrapping_sub(1_i64)) < 2_i64) { 27 } else { 107 });
        }
        27 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v129 = (l.v4.wrapping_add(64_i64));
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v130 = ((l.v4.wrapping_add(72_i64)) as u64);
            l.v131 = (1_i64 as i8);
            return Some(if ((l.v130 as i64) >= 4_i64) { 28 } else { 29 });
        }
        28 => {
            l.v131 = (((if (l.v129 == 1179937895_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as i8);
            return Some(29);
        }
        29 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v4.wrapping_add(48_i64)), (l.v131 as i64));
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v132 = (l.v4.wrapping_add(80_i64));
            return Some(30);
        }
        30 => {
            let _ = sub_3fea60(&[l.src, l.v129, (l.v130 as i64)]);
            return Some(if (l.src != 2_i64) { 31 } else { 105 });
        }
        31 => {
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), l.v132);
            let _ = memcpy(&[l.dest, l.src, 560_i64]);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 8_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v366.wrapping_add(0_i64)), l.v397);
            l.v137 = (l.v397.wrapping_add((104_i64.wrapping_mul(l.v398))));
            l.v138 = 8_i64;
            l.v139 = 0_i64;
            l.v140 = 0_i64;
            l.ptra = l.v137;
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 62 });
        }
        33 => {
            l.v141 = (l.v366.wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) == l.v137) { 34 } else { 36 });
        }
        34 => {
            return Some(62);
        }
        35 => {
            return Some(36);
        }
        36 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v366.wrapping_add(0_i64)), ((l.v366.wrapping_add(0_i64)).wrapping_add(104_i64)));
            return Some(if ((l.v141.wrapping_add(7_i64)) != -1_i64) { 37 } else { 61 });
        }
        37 => {
            l.v142 = (l.v141.wrapping_add(8_i64));
            l.v143 = (l.v141.wrapping_add(9_i64));
            return Some(if ((l.v143 < 5_i64) || (bcmp(&[0_i64, (l.v141.wrapping_add(8_i64)), 5_i64]) != 0_i64)) { 38 } else { 60 });
        }
        38 => {
            l.v144 = l.v140;
            return Some(if (l.v140 != 0_i64) { 39 } else { 46 });
        }
        39 => {
            l.v145 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part1(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (((l.v138.wrapping_add((l.v145.wrapping_add(16_i64)))) != l.v143) || (bcmp(&[(l.v138.wrapping_add((l.v145.wrapping_add(8_i64)))), l.v142, l.v143]) != 0_i64)) { 41 } else { 45 });
        }
        41 => {
            l.v145 = (l.v145 as i64).wrapping_add(24_i64);
            return Some(if (l.v139 == l.v145) { 42 } else { 44 });
        }
        42 => {
            return Some(47);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(40);
        }
        45 => {
            return Some(59);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (l.v143 < 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(357);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if (l.v143 != 0_i64) { 51 } else { 55 });
        }
        51 => {
            l.v146 = malloc(&[l.v143]);
            return Some(if (l.v146 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(87);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v147 = l.v146;
            let _ = memcpy(&[l.v146, l.v142, l.v143]);
            return Some(56);
        }
        55 => {
            l.v147 = 1_i64;
            return Some(56);
        }
        56 => {
            return Some(if (l.v144 == l.src) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_224400(&[l.src]);
            l.v138 = (l.src.wrapping_add(8_i64));
            return Some(58);
        }
        58 => {
            l.v148 = (3_i64.wrapping_mul(l.v144));
            let _ = ((l.v138.wrapping_add((8_i64.wrapping_mul(l.v148)))), l.v143);
            let _ = ((l.v138.wrapping_add(((8_i64.wrapping_mul(l.v148)).wrapping_add(8_i64)))), l.v147);
            let _ = ((l.v138.wrapping_add(((8_i64.wrapping_mul(l.v148)).wrapping_add(16_i64)))), l.v143);
            l.v144 = (l.v144.wrapping_add(1_i64));
            let _ = ((l.src.wrapping_add(16_i64)), l.v144);
            l.v139 = (l.v139 as i64).wrapping_add(24_i64);
            return Some(59);
        }
        59 => {
            l.v140 = l.v144;
            l.v137 = l.ptra;
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(32);
        }
        62 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v140);
            l.v246 = l.v401;
            l.v247 = (l.v401.wrapping_add((l.v402.wrapping_shl((7_i64 as u32)))));
            l.v356 = l.v247;
            return Some(63);
        }
        63 => {
            l.v248 = (l.src.wrapping_add(8_i64));
            l.ptrd = l.v400;
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), l.v398);
            l.v360 = ((l.v399 as i64) as u64);
            l.v249 = l.v246;
            return Some(64);
        }
        64 => {
            return Some(if (l.v249 != l.v247) { 65 } else { 103 });
        }
        65 => {
            l.v246 = (l.v249.wrapping_add(128_i64));
            return Some(if ((l.v249.wrapping_add(104_i64)) == 1_i64) { 66 } else { 74 });
        }
        66 => {
            l.v250 = ((l.v249.wrapping_add(108_i64)) as u64);
            return Some(if (l.ptrd <= (l.v250 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(88);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v134 = ((l.v360 as i64) as u64);
            return Some(if (((l.v372 as i64).wrapping_add(0_i64)) <= ((l.v360 as i64).wrapping_add(((120_i64.wrapping_mul((l.v250 as i64))).wrapping_add(112_i64))))) { 70 } else { 71 });
        }
        70 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(71);
        }
        71 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v227 = ((if ((l.v249.wrapping_add(32_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v249 = (l.v249 as i64).wrapping_add(128_i64);
            return Some(if ((l.v227 as i64) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(73);
        }
        73 => {
            return Some(102);
        }
        74 => {
            return Some(if ((l.v249.wrapping_add(80_i64)) == -1_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(76);
        }
        76 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v251 = (l.v249.wrapping_add(88_i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v143 = (l.v249.wrapping_add(96_i64));
            return Some(if ((l.v143 < 5_i64) || ({ let _ = ({ l.v252 = (bcmp(&[0_i64, (l.v249.wrapping_add(88_i64)), 5_i64]) as i32); (l.v252 as i64) }); ({ let _ = ({ l.v249 = l.v246; (l.v249 as i64) }); ((l.v252 as i64) != 0_i64) }) })) { 77 } else { 101 });
        }
        77 => {
            return Some(if ((l.v366.wrapping_add(0_i64)) == 0_i64) { 78 } else { 94 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if (l.v143 < 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part2(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_916fe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9368d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_937570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_975ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97abf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(357);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (l.v143 != 0_i64) { 83 } else { 89 });
        }
        83 => {
            l.v254 = malloc(&[l.v143]);
            return Some(if (l.v254 != 0_i64) { 84 } else { 86 });
        }
        84 => {
            l.ptre = l.v254;
            let _ = memcpy(&[l.v254, l.v251, l.v143]);
            return Some(90);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = sub_16c973(&[1_i64, l.v143]);
            return Some(88);
        }
        88 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(89);
        }
        89 => {
            l.ptre = (0_i64.wrapping_add(1_i64));
            return Some(90);
        }
        90 => {
            l.v255 = (l.v366.wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) == l.src) { 91 } else { 92 });
        }
        91 => {
            let _ = sub_224400(&[l.src]);
            l.v248 = (l.src.wrapping_add(8_i64));
            return Some(92);
        }
        92 => {
            l.v256 = (3_i64.wrapping_mul((l.v366.wrapping_add(0_i64))));
            let _ = ((l.v248.wrapping_add((8_i64.wrapping_mul(l.v256)))), l.v143);
            let _ = ((l.v248.wrapping_add(((8_i64.wrapping_mul(l.v256)).wrapping_add(8_i64)))), l.ptre);
            let _ = ((l.v248.wrapping_add(((8_i64.wrapping_mul(l.v256)).wrapping_add(16_i64)))), l.v143);
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v255.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(16_i64)), (l.v255.wrapping_add(1_i64)));
            l.v139 = (l.v139 as i64).wrapping_add(24_i64);
            l.v247 = l.v356;
            return Some(63);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v253 = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if (((l.v248.wrapping_add((l.v253.wrapping_add(16_i64)))) != l.v143) || (bcmp(&[(l.v248.wrapping_add((l.v253.wrapping_add(8_i64)))), l.v251, l.v143]) != 0_i64)) { 96 } else { 100 });
        }
        96 => {
            l.v253 = (l.v253 as i64).wrapping_add(24_i64);
            return Some(if (l.v139 == l.v253) { 97 } else { 99 });
        }
        97 => {
            return Some(79);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(95);
        }
        100 => {
            l.v249 = l.v246;
            l.v247 = l.v356;
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(64);
        }
        103 => {
            l.v132 = ((l.v375 as i64).wrapping_add(0_i64));
            let _ = ((((l.v375 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)), (l.src.wrapping_add(16_i64)));
            l.v278 = (_mm_loadu_si128(&[l.src]) as i128);
            let _ = (l.v132, (l.v278 as i64));
            let _ = sub_97abf0(&[(l.v278 as i64)]);
            l.v4 = l.a1;
            return Some(301);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = sub_975ff0(&[(l.src.wrapping_add(8_i64))]);
            return Some(124);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if ((l.v128 as i64) == 255_i64) { 108 } else { 109 });
        }
        108 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v128 = (sub_916fe0(&[(l.v4.wrapping_add(8_i64)), (l.v4.wrapping_add(16_i64)), (l.v4.wrapping_add(64_i64)), (l.v4.wrapping_add(72_i64))]) as u8);
            return Some(109);
        }
        109 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v4.wrapping_add(48_i64)), (l.v128 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v129 = (l.v4.wrapping_add(64_i64));
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v130 = ((l.v4.wrapping_add(72_i64)) as u64);
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v132 = (l.v4.wrapping_add(80_i64));
            l.v133 = ((l.v128 as i64).wrapping_sub(1_i64));
            return Some(if (l.v133 < 2_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(30);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.v128 as i64) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(124);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if (((l.v130 as i64) < 21_i64) || ({ let _ = ({ l.v195 = ((l.v4.wrapping_add(72_i64)) as u64); (l.v195 as i64) }); ({ let _ = ({ l.v196 = (l.v4.wrapping_add(64_i64)); (l.v196 as i64) }); ({ let _ = ({ l.v197 = (bcmp(&[l.v196, ("Kaydara FBX Binary  ".as_ptr() as i64), 21_i64]) as i32); (l.v197 as i64) }); ({ let _ = ({ l.v129 = l.v196; (l.v129 as i64) }); ({ let _ = ({ l.v130 = ((l.v195 as i64) as u64); (l.v130 as i64) }); ((l.v197 as i64) != 0_i64) }) }) }) }) })) { 116 } else { 119 });
        }
        116 => {
            let _ = sub_30b8b0(&[l.dest, l.v129, (l.v130 as i64), l.v133]);
            l.v199 = (l.dest.wrapping_add(1_i64));
            l.v200 = (l.dest.wrapping_add(0_i64));
            let _ = sub_9368d0(&[l.src, (l.dest.wrapping_add(1_i64)), (l.dest.wrapping_add(2_i64))]);
            return Some(if (l.v200 > 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[l.v199]);
            return Some(118);
        }
        118 => {
            return Some(120);
        }
        119 => {
            let _ = sub_937570(&[(l.v198 as i64)]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part3(l: &mut Locals914110, pc: usize) -> Option<usize> {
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
    #[allow(non_snake_case)] let sub_9378c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_939350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if (l.src == -1_i64) { 121 } else { 126 });
        }
        121 => {
            return Some(if ((l.src.wrapping_add(8_i64)) != 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = free(&[(l.src.wrapping_add(16_i64))]);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v4.wrapping_add(80_i64)), 0_i64);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v4.wrapping_add(88_i64)), 8_i64);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v4.wrapping_add(96_i64)), 0_i64);
            return Some(301);
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = ((l.v392 as i64), (l.src.wrapping_add(64_i64)));
            l.v259 = (_mm_loadu_si128(&[l.src]) as i128);
            l.v260 = (_mm_loadu_si128(&[(l.src.wrapping_add(16_i64))]) as i128);
            l.v261 = (_mm_loadu_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            l.v391 = (_mm_loadu_si128(&[(l.src.wrapping_add(48_i64))]) as i128);
            let _ = ((l.dest.wrapping_add(4_i64)), (l.v261 as i64));
            let _ = ((l.dest.wrapping_add(2_i64)), (l.v260 as i64));
            let _ = (l.dest, (l.v259 as i64));
            let _ = sub_9378c0(&[l.src, ((l.v391 as i64).wrapping_add(1_i64))]);
            let _ = sub_939350(&[l.v380, l.src]);
            l.v377 = 0_i64;
            l.v378 = 8_i64;
            l.v379 = 0_i64;
            return Some(if ((l.src.wrapping_add(24_i64)) != 0_i64) { 127 } else { 299 });
        }
        127 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), (l.v4.wrapping_add(80_i64)));
            l.v262 = (sub_a34590(&[(l.src.wrapping_add(32_i64)), (l.src.wrapping_add(40_i64)), 0_i64, 7_i64]) as u64);
            let _ = (0_i64, ((l.v262 as i64).wrapping_shr((57_i64 as u32))));
            l.v264 = (l.src as i128);
            l.v265 = (_mm_cvtsi32_si128(&[((l.v262 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v266 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v265 as i64), (l.v265 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v267 = 0_i64;
            l.v268 = (-1_i64 as i128);
            return Some(128);
        }
        128 => {
            return Some(if true { 129 } else { 137 });
        }
        129 => {
            l.v269 = ((((l.v264 as i64).wrapping_add(1_i64)) & (l.v262 as i64)) as u64);
            l.v270 = (_mm_loadu_si128(&[((l.v264 as i64).wrapping_add((l.v269 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v270 as i64), (l.v266 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(137);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v270 as i64), (l.v268 as i64)])]));
            l.v132 = ((l.v375 as i64).wrapping_add(0_i64));
            return Some(if (0_i64 != 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(300);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v262 = ((l.v267.wrapping_add(((l.v269 as i64).wrapping_add(16_i64)))) as u64);
            l.v267 = (l.v267 as i64).wrapping_add(16_i64);
            return Some(128);
        }
        137 => {
            let _ = (l.v366, (l.v266 as i64));
            l.ptrf = l.v267;
            l.v372 = ((l.v270 as i64) as i128);
            return Some(138);
        }
        138 => {
            return Some(if true { 139 } else { 148 });
        }
        139 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v272 = ((l.v269 as i64) as u64);
            let _ = (0_i64, ((((l.v264 as i64).wrapping_add(1_i64)) & ((l.v269 as i64).wrapping_add(0_i64))).wrapping_neg()));
            return Some(if (((l.v264 as i64).wrapping_add(((48_i64.wrapping_mul(0_i64)).wrapping_sub(32_i64)))) == 7_i64) { 140 } else { 144 });
        }
        140 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v273 = ((l.v264 as i64).wrapping_add((48_i64.wrapping_mul(0_i64))));
            return Some(if (bcmp(&[0_i64, (l.v273.wrapping_sub(40_i64)), 7_i64]) == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(148);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v274 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v274 = ((((((l.v274 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v227 = ((if ((l.v274 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v274 as i64));
            l.v269 = ((l.v272 as i64) as u64);
            l.v4 = l.a1;
            l.v266 = (_mm_load_si128(&[l.v366]) as i128);
            l.v267 = l.ptrf;
            l.v268 = (-1_i64 as i128);
            l.v270 = (_mm_load_si128(&[(l.v372 as i64)]) as i128);
            return Some(if ((l.v227 as i64) != 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(133);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(138);
        }
        148 => {
            l.v275 = (l.v273.wrapping_sub(8_i64));
            l.v4 = l.a1;
            l.v132 = ((l.v375 as i64).wrapping_add(0_i64));
            return Some(if (l.v275 != 0_i64) { 149 } else { 298 });
        }
        149 => {
            l.v276 = (l.v273.wrapping_sub(16_i64));
            l.v277 = (l.v276.wrapping_add((8_i64.wrapping_mul(l.v275))));
            l.v374 = l.v406;
            l.v376 = l.v407;
            l.v386 = l.v408;
            l.v373 = l.v405;
            l.v368 = ((l.v405.wrapping_add(8_i64)) as u64);
            l.v385 = (l.v380.wrapping_add(3_i64));
            l.v384 = (l.v380.wrapping_add(4_i64));
            l.v383 = (l.v380.wrapping_add(5_i64));
            l.v382 = (l.v380.wrapping_add(0_i64));
            l.v381 = ((l.v380.wrapping_add(1_i64)) as u64);
            let _ = ((l.v366.wrapping_add(0_i64)), 0_i64);
            l.ptrg = 0_i64;
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), l.v277);
            return Some(150);
        }
        150 => {
            return Some(if true { 151 } else { 295 });
        }
        151 => {
            l.v281 = l.v276;
            return Some(if ((l.v276.wrapping_add(40_i64)) == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(291);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v282 = (l.v281.wrapping_add(4_i64));
            l.v283 = (l.v282 as i32);
            return Some(match (l.v283 as i64) {
                5_i64 => 156, /* unrecovered variant at 0x914110 */
                3_i64 => 160, /* serde enum PrefabGen::Sprite */
                2_i64 => 162, /* serde enum PrefabGen::LoadObj */
                _ => 164, /* unrecovered default arm at 0x914110 */
            });
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v285 = ((l.v282.wrapping_add(1_i64)) as f64);
            l.v286 = (l.v285 as i64);
            return Some(if ((l.v285 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 157 } else { 158 });
        }
        157 => {
            l.v286 = 9223372036854775807_i64;
            return Some(158);
        }
        158 => {
            l.v284 = l.v286;
            return Some(166);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part4(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_8fd1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_93ad20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_93af80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v284 = (l.v282.wrapping_add(1_i64));
            return Some(166);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v284 = (l.v282.wrapping_add(1_i64));
            return Some(166);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(291);
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = sub_8fd1c0(&[l.v369, (l.v281.wrapping_add(7_i64)), (l.v281.wrapping_add(8_i64)), 0_i64, 8_i64]);
            l.v287 = l.v369;
            l.v288 = ((l.size as i64) as u64);
            return Some(if (l.v369 == -1_i64) { 167 } else { 168 });
        }
        167 => {
            l.v288 = (0_i64 as u64);
            return Some(168);
        }
        168 => {
            l.v289 = l.s2;
            return Some(if (l.v369 == -1_i64) { 169 } else { 170 });
        }
        169 => {
            l.v289 = (0_i64.wrapping_add(1_i64));
            l.v287 = 0_i64;
            return Some(170);
        }
        170 => {
            l.v369 = l.v289;
            l.s2 = (l.v289.wrapping_add((l.v288 as i64)));
            l.size = (3_i64 as u64);
            let _ = sub_93ad20(&[l.v387, l.v369]);
            l.v290 = l.v388;
            let _ = sub_93af80(&[l.v369, l.v388, (l.v388.wrapping_add(l.v389))]);
            l.v291 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) != 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(357);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v367 = l.v284;
            l.v361 = l.v287;
            l.v124 = l.s2;
            return Some(if ((l.size as i64) != 0_i64) { 174 } else { 198 });
        }
        174 => {
            l.v292 = malloc(&[(l.size as i64)]);
            return Some(if (l.v292 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            let _ = sub_16c973(&[1_i64, (l.v291 as i64)]);
            return Some(25);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v293 = l.v292;
            l.v294 = (_mm_load_si128(&[0_i64]) as i128);
            l.v295 = (_mm_load_si128(&[0_i64]) as i128);
            l.v296 = (_mm_load_si128(&[0_i64]) as i128);
            l.v297 = (_mm_load_si128(&[0_i64]) as i128);
            l.v298 = (_mm_load_si128(&[0_i64]) as i128);
            l.v299 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v291 as i64) < 8_i64) { 178 } else { 180 });
        }
        178 => {
            l.v300 = 0_i64;
            return Some(194);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if ((l.v291 as i64) < 32_i64) { 181 } else { 186 });
        }
        181 => {
            l.v300 = 0_i64;
            return Some(182);
        }
        182 => {
            l.v306 = l.v300;
            l.v300 = ((l.v291 as i64) & 9223372036854775800_i64);
            return Some(183);
        }
        183 => {
            l.v307 = (_mm_loadl_epi64(&[(l.v124.wrapping_add(l.v306))]) as i128);
            l.v308 = (_mm_add_epi8(&[(l.v307 as i64), (l.v294 as i64)]) as i128);
            let _ = ((l.v293.wrapping_add(l.v306)), (_mm_or_si128(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_max_epu8(&[(l.v308 as i64), (l.v295 as i64)]), (l.v308 as i64)]), (l.v296 as i64)]), (l.v307 as i64)]).wrapping_add(0_i64)));
            l.v306 = (l.v306 as i64).wrapping_add(8_i64);
            return Some(if (l.v300 != l.v306) { 183 } else { 184 });
        }
        184 => {
            return Some(195);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v300 = ((l.v291 as i64) & 9223372036854775776_i64);
            l.v301 = 0_i64;
            return Some(187);
        }
        187 => {
            l.v302 = (_mm_loadu_si128(&[(l.v124.wrapping_add(l.v301))]) as i128);
            l.v303 = (_mm_loadu_si128(&[(l.v124.wrapping_add((l.v301.wrapping_add(16_i64))))]) as i128);
            l.v304 = (_mm_add_epi8(&[(l.v302 as i64), (l.v297 as i64)]) as i128);
            l.v305 = (_mm_add_epi8(&[(l.v303 as i64), (l.v297 as i64)]) as i128);
            let _ = ((l.v293.wrapping_add(l.v301)), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v304 as i64), (l.v298 as i64)]), (l.v304 as i64)]), (l.v299 as i64)]), (l.v302 as i64)]));
            let _ = ((l.v293.wrapping_add((l.v301.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v305 as i64), (l.v298 as i64)]), (l.v305 as i64)]), (l.v299 as i64)]), (l.v303 as i64)]));
            l.v301 = (l.v301 as i64).wrapping_add(32_i64);
            return Some(if (l.v300 != l.v301) { 187 } else { 188 });
        }
        188 => {
            return Some(if ((l.v291 as i64) != l.v300) { 189 } else { 197 });
        }
        189 => {
            l.v294 = (_mm_load_si128(&[0_i64]) as i128);
            l.v295 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if (((l.v291 as i64) & 24_i64) != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(182);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            let _ = ((l.v293.wrapping_add(l.v300)), ((l.v124.wrapping_add(l.v300)) | (32_i64.wrapping_mul((if (((l.v124.wrapping_add(l.v300)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))));
            l.v300 = (l.v300 as i64).wrapping_add(1_i64) as i64;
            return Some(195);
        }
        195 => {
            return Some(if ((l.v291 as i64) != l.v300) { 193 } else { 196 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(199);
        }
        198 => {
            l.v293 = (0_i64.wrapping_add(1_i64));
            return Some(199);
        }
        199 => {
            return Some(if (l.v369 != 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part5(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = free(&[l.v124]);
            return Some(201);
        }
        201 => {
            return Some(if (l.v387 != 0_i64) { 202 } else { 203 });
        }
        202 => {
            let _ = free(&[l.v290]);
            return Some(203);
        }
        203 => {
            l.v4 = l.a1;
            l.v357 = l.v276;
            return Some(if (((l.v291 as i64) == 3_i64) && ((bcmp(&[l.v293, 0_i64, 3_i64]) == 0_i64) || (bcmp(&[l.v293, 0_i64, 3_i64]) == 0_i64))) { 204 } else { 206 });
        }
        204 => {
            return Some(295);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v310 = (l.v373 as u64);
            return Some(if (l.v374 == 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(254);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v311 = (sub_5891a0(&[l.v376, l.v386, l.v367]) as u64);
            l.v313 = (_mm_cvtsi32_si128(&[((l.v311 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v314 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v313 as i64), (l.v313 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(210);
        }
        210 => {
            return Some(if true { 211 } else { 220 });
        }
        211 => {
            l.v316 = (((l.v368 as i64) & (l.v311 as i64)) as u64);
            l.v317 = (_mm_loadu_si128(&[((l.v310 as i64).wrapping_add((l.v316 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v317 as i64), (l.v314 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 213 } else { 215 });
        }
        212 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(210);
        }
        213 => {
            return Some(220);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v317 as i64), -1_i64])]) != 0_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(254);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v311 = ((l.i.wrapping_add(((l.v316 as i64).wrapping_add(16_i64)))) as u64);
            return Some(210);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if true { 222 } else { 229 });
        }
        222 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v319 = (-56_i64.wrapping_mul(((l.v368 as i64) & ((l.v316 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v367 == ((l.v310 as i64).wrapping_add((l.v319.wrapping_sub(56_i64))))) { 223 } else { 225 });
        }
        223 => {
            return Some(229);
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(216);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(221);
        }
        229 => {
            l.v320 = (((l.v310 as i64).wrapping_add(l.v319)) as u64);
            return Some(if ((((l.v320 as i64).wrapping_sub(8_i64)) == 0_i64) || (l.v385 == 0_i64)) { 230 } else { 232 });
        }
        230 => {
            return Some(254);
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v321 = ((l.v320 as i64).wrapping_sub(16_i64));
            l.v322 = (sub_5891a0(&[l.v384, l.v383, l.v321]) as u64);
            l.v324 = (_mm_cvtsi32_si128(&[((l.v322 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v325 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v324 as i64), (l.v324 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(233);
        }
        233 => {
            return Some(if true { 234 } else { 243 });
        }
        234 => {
            l.v327 = (((l.v381 as i64) & (l.v322 as i64)) as u64);
            l.v328 = (_mm_loadu_si128(&[(l.v382.wrapping_add((l.v327 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v328 as i64), (l.v325 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 236 } else { 238 });
        }
        235 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(233);
        }
        236 => {
            return Some(243);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v328 as i64), -1_i64])]) != 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part6(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(254);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v322 = ((l.j.wrapping_add(((l.v327 as i64).wrapping_add(16_i64)))) as u64);
            return Some(233);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if true { 245 } else { 252 });
        }
        245 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v330 = (-56_i64.wrapping_mul(((l.v381 as i64) & ((l.v327 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v321 == (l.v382.wrapping_add((l.v330.wrapping_sub(56_i64))))) { 246 } else { 248 });
        }
        246 => {
            return Some(252);
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(239);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(244);
        }
        252 => {
            l.v331 = (l.v382.wrapping_add(l.v330));
            return Some(if (((l.v331.wrapping_sub(6_i64)) != -1_i64) || (({ l.v338 = (l.v331.wrapping_sub(3_i64)); (l.v338 as i64) }) == 0_i64)) { 253 } else { 259 });
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v369 = -1_i64;
            return Some(if ((l.v291 as i64) == 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(263);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(296);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = sub_30da80(&[l.v369, (l.v331.wrapping_sub(4_i64)), l.v338]);
            return Some(if ((l.v291 as i64) != 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(296);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(if (l.v361 != 0_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = free(&[l.v289]);
            return Some(265);
        }
        265 => {
            l.v332 = l.v369;
            return Some(if (l.v369 == -1_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(290);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v333 = l.s2;
            l.v334 = ((l.size as i64) as u64);
            l.v309 = (l.v366.wrapping_add(0_i64));
            return Some(if (((l.size as i64) < 5_i64) || ({ let _ = ({ l.v335 = (bcmp(&[0_i64, l.s2, 5_i64]) as i32); (l.v335 as i64) }); ({ let _ = ({ l.v309 = (l.v366.wrapping_add(0_i64)); (l.v309 as i64) }); ((l.v335 as i64) != 0_i64) }) })) { 269 } else { 287 });
        }
        269 => {
            return Some(if (l.ptrg == 0_i64) { 270 } else { 275 });
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v279 = l.ptrg;
            return Some(if (l.ptrg == l.v377) { 272 } else { 273 });
        }
        272 => {
            let _ = sub_224400(&[l.v377]);
            l.v309 = l.v378;
            return Some(273);
        }
        273 => {
            l.v280 = (3_i64.wrapping_mul(l.ptrg));
            let _ = ((l.v309.wrapping_add(l.v280)), l.v332);
            let _ = ((l.v309.wrapping_add((l.v280.wrapping_add(1_i64)))), l.v333);
            let _ = ((l.v366.wrapping_add(0_i64)), l.v309);
            let _ = ((l.v309.wrapping_add((l.v280.wrapping_add(2_i64)))), (l.v334 as i64));
            l.ptrg = (l.ptrg as i64).wrapping_add(1_i64) as i64;
            l.v379 = (l.v279.wrapping_add(1_i64));
            return Some(290);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v336 = 0_i64;
            return Some(276);
        }
        276 => {
            return Some(if true { 277 } else { 286 });
        }
        277 => {
            return Some(if ((l.v309.wrapping_add((l.v336.wrapping_add(2_i64)))) == (l.v334 as i64)) { 278 } else { 282 });
        }
        278 => {
            l.v337 = (bcmp(&[(l.v309.wrapping_add((l.v336.wrapping_add(1_i64)))), l.v333, (l.v334 as i64)]) as i32);
            l.v309 = (l.v366.wrapping_add(0_i64));
            return Some(if ((l.v337 as i64) == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(286);
        }
        _ => None,
    }
}

// split-helper 8/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part7(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9457a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9458e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_945b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v336 = (l.v336 as i64).wrapping_add(3_i64);
            return Some(if ((3_i64.wrapping_mul(l.ptrg)) == l.v336) { 283 } else { 285 });
        }
        283 => {
            return Some(271);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(276);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(if (l.v332 != 0_i64) { 288 } else { 289 });
        }
        288 => {
            let _ = free(&[l.v333]);
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v132 = ((l.v375 as i64).wrapping_add(0_i64));
            l.v276 = l.v357;
            l.v277 = ((l.v372 as i64).wrapping_add(0_i64));
            return Some(291);
        }
        291 => {
            l.v276 = (l.v276 as i64).wrapping_add(8_i64);
            return Some(if (l.v276 == l.v277) { 292 } else { 294 });
        }
        292 => {
            return Some(300);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(150);
        }
        295 => {
            l.v369 = -1_i64;
            return Some(296);
        }
        296 => {
            let _ = free(&[l.v293]);
            return Some(263);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = (((l.v132.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v379);
            let _ = ((l.v132.wrapping_add(0_i64)), l.v377);
            let _ = ((l.v132.wrapping_add(1_i64)), l.v378);
            let _ = sub_9457a0(&[l.v380]);
            let _ = sub_9458e0(&[l.src]);
            let _ = sub_945b90(&[l.dest, l.v341, l.v339, l.v340, l.v342, l.v343]);
            return Some(301);
        }
        301 => {
            l.v152 = (l.v4.wrapping_add(8_i64));
            l.v153 = (0_i64 as u64);
            l.v154 = l.v152;
            return Some(302);
        }
        302 => {
            return Some(if (l.v154 != (l.v152.wrapping_add((l.v4.wrapping_add(16_i64))))) { 303 } else { 329 });
        }
        303 => {
            l.v156 = ((l.v153 as i64) as u64);
            l.v157 = (l.v154 as i32);
            return Some(if (((l.v157 as i64) & 128_i64) == 0_i64) { 304 } else { 308 });
        }
        304 => {
            l.v155 = (l.v154.wrapping_add(1_i64));
            return Some(if ((l.v157 as i64) == 63_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(316);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(325);
        }
        308 => {
            l.v158 = (((l.v157 as i64) & 31_i64) as i32);
            l.v159 = (((l.v154.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v157 as i64) <= 223_i64) { 309 } else { 313 });
        }
        309 => {
            l.v155 = (l.v154.wrapping_add(2_i64));
            l.v157 = (((l.v159 as i64) | ((l.v158 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(if ((l.v157 as i64) == 63_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(316);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(324);
        }
        313 => {
            l.v160 = ((((l.v159 as i64).wrapping_shl((6_i64 as u32))) | ((l.v154.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v157 as i64) < 240_i64) { 314 } else { 319 });
        }
        314 => {
            l.v155 = (l.v154.wrapping_add(3_i64));
            l.v157 = ((((l.v158 as i64).wrapping_shl((12_i64 as u32))) | (l.v160 as i64)) as i32);
            return Some(if ((l.v157 as i64) == 63_i64) { 315 } else { 318 });
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v134 = ((l.v156 as i64) as u64);
            return Some(332);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(323);
        }
        319 => {
            l.v155 = (l.v154.wrapping_add(4_i64));
            l.v157 = (((((l.v157 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v160 as i64).wrapping_shl((6_i64 as u32))) | ((l.v154.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(if ((l.v157 as i64) == 63_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part8(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(316);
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
            l.v153 = ((l.v155.wrapping_add(((l.v156 as i64).wrapping_sub(l.v154)))) as u64);
            l.v154 = l.v155;
            return Some(if ((l.v157 as i64) == 35_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(316);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(302);
        }
        329 => {
            l.v156 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v134 = ((l.v156 as i64) as u64);
            return Some(330);
        }
        330 => {
            return Some(if true { 331 } else { 346 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (sub_352d40(&[47_i64, l.v152, (l.v134 as i64)]) != 1_i64) { 333 } else { 339 });
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v143 = (0_i64.wrapping_add(2_i64));
            l.v162 = malloc(&[2_i64]);
            return Some(if (l.v162 != 0_i64) { 335 } else { 337 });
        }
        335 => {
            let _ = (l.v162, 12078_i64);
            return Some(362);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(378);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if ((l.v152.wrapping_add((l.v134 as i64))) == 47_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(346);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if ((l.v134 as i64) > (l.v156 as i64)) { 343 } else { 345 });
        }
        343 => {
            return Some(334);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(330);
        }
        346 => {
            l.v143 = ((l.v134 as i64).wrapping_add(1_i64));
            return Some(if (((l.v134 as i64).wrapping_add(1_i64)) >= (l.v156 as i64)) { 347 } else { 351 });
        }
        347 => {
            return Some(if (((l.v134 as i64).wrapping_add(1_i64)) != (l.v156 as i64)) { 348 } else { 350 });
        }
        348 => {
            return Some(349);
        }
        349 => {
            let _ = sub_1726a0(&[l.v152, (l.v156 as i64), 0_i64, l.v143, 0_i64, (l.v161 as i64)]);
            return Some(350);
        }
        350 => {
            return Some(355);
        }
        351 => {
            return Some(if ((l.v143.wrapping_add(l.v152)) <= -65_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(349);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(if (l.v143 < 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(357);
        }
        357 => {
            let _ = sub_16c9a0(&[l.v135, l.v136, (l.v134 as i64)]);
            return Some(358);
        }
        358 => {
            l.v257 = malloc(&[((l.v134 as i64).wrapping_add(1_i64))]);
            return Some(if (l.v257 == 0_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(87);
        }
        _ => None,
    }
}

// split-helper 10/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part9(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cb20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_910d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_917180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v258 = l.v257;
            let _ = memcpy(&[l.v257, l.v152, l.v143]);
            l.v162 = l.v258;
            return Some(362);
        }
        362 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v4.wrapping_add(104_i64)), l.v143);
            let _ = ((l.v4.wrapping_add(112_i64)), l.v162);
            let _ = ((l.v4.wrapping_add(120_i64)), l.v143);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 363 } else { 364 });
        }
        363 => {
            l.v169 = __readfsqword(&[4294967272_i64]);
            l.v170 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(365);
        }
        364 => {
            l.v169 = sub_1846ab0(&[l.v164, l.v165, l.v163]);
            let _ = __writefsqword(&[4294967280_i64, (l.v170 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(365);
        }
        365 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v169.wrapping_add(1_i64))]);
            // field: Geometry::vertices (Vec<GeometryVertex> @ +232)
            let _ = ((l.v4.wrapping_add(232_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v4.wrapping_add(216_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(248_i64)), l.v169);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.v4.wrapping_add(256_i64)), (l.v170 as i64));
            l.v171 = (l.v132.wrapping_add(1_i64));
            let _ = ((l.v366.wrapping_add(0_i64)), ((l.v132.wrapping_add(1_i64)).wrapping_add(0_i64)));
            l.v172 = (l.v366.wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) < (0_i64.wrapping_add(7_i64))) { 366 } else { 380 });
        }
        366 => {
            l.v13 = -1_i64;
            return Some(if ((l.v366.wrapping_add(0_i64)) == 0_i64) { 367 } else { 369 });
        }
        367 => {
            l.v193 = 8_i64;
            l.v194 = 0_i64;
            return Some(407);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v173 = ((l.v366.wrapping_add(0_i64)).wrapping_shl((11_i64 as u32)));
            l.v174 = malloc(&[((l.v366.wrapping_add(0_i64)).wrapping_shl((11_i64 as u32)))]);
            return Some(if (l.v174 != 0_i64) { 370 } else { 376 });
        }
        370 => {
            l.v176 = 0_i64;
            l.v172 = l.src;
            l.v143 = l.dest;
            l.v359 = l.v174;
            l.v177 = l.v174;
            return Some(371);
        }
        371 => {
            let _ = sub_910d10(&[l.src, (l.v171.wrapping_add(1_i64)), (l.v171.wrapping_add(2_i64)), l.v175]);
            l.v178 = (l.src.wrapping_add(8_i64));
            let _ = sub_917180(&[l.dest, (l.src.wrapping_add(8_i64)), (l.src.wrapping_add(16_i64)), (l.a1.wrapping_add(112_i64)), (l.a1.wrapping_add(120_i64))]);
            return Some(if (l.src != 0_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = free(&[l.v178]);
            return Some(373);
        }
        373 => {
            let _ = (l.v177, 0_i64);
            let _ = qmemcpy(&[(l.v177.wrapping_add(1_i64)), l.dest, 24_i64]);
            let _ = ((l.v177.wrapping_add(4_i64)), l.v171);
            let _ = ((l.v177.wrapping_add(2040_i64)), 0_i64);
            l.v176 = (l.v176 as i64).wrapping_add(1_i64) as i64;
            l.v177 = (l.v177 as i64).wrapping_add(256_i64);
            l.v171 = (l.v171 as i64).wrapping_add(3_i64);
            return Some(if ((l.v366.wrapping_add(0_i64)) != l.v176) { 371 } else { 374 });
        }
        374 => {
            l.v194 = (l.v366.wrapping_add(0_i64));
            l.v13 = -1_i64;
            l.v193 = l.v359;
            return Some(407);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            let _ = sub_16c973(&[8_i64, l.v173]);
            return Some(378);
        }
        378 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(379);
        }
        379 => {
            let _ = BUG(&[]);
            return Some(380);
        }
        380 => {
            l.v179 = malloc(&[2120_i64]);
            return Some(if (l.v179 == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = sub_16c986(&[8_i64, 2120_i64]);
            return Some(383);
        }
        383 => {
            l.v180 = l.v179;
            let _ = (l.v179, 1_i64);
            let _ = ((l.v179.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v179.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.v179.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v179.wrapping_add(130_i64)), 0_i64);
            let _ = ((l.v179.wrapping_add(131_i64)), 0_i64);
            let _ = ((l.v179.wrapping_add(1056_i64)), 1_i64);
            l.v181 = malloc(&[64_i64]);
            return Some(if (l.v181 == 0_i64) { 384 } else { 385 });
        }
        384 => {
            let _ = sub_16c986(&[8_i64, 64_i64]);
            return Some(385);
        }
        385 => {
            l.v143 = l.v181;
            let _ = (l.v181, 1_i64);
            let _ = ((l.v181.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v181.wrapping_add(2_i64)), l.v180);
            let _ = ((l.v181.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v181.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v181.wrapping_add(6_i64)), (l.v180.wrapping_add(2_i64)));
            let _ = ((l.v181.wrapping_add(7_i64)), (l.v180.wrapping_add(2_i64)));
            l.v374 = (l.v4.wrapping_add(112_i64));
            l.v373 = (l.v4.wrapping_add(120_i64));
            let _ = (((l.v355 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v355 as i64), 0_i64);
            l.v368 = (0_i64 as u64);
            l.v168 = 0_i64;
            l.v167 = (0_i64 as i32);
            l.v166 = 0_i64;
            l.v172 = 0_i64;
            l.v183 = 0_i64;
            l.v367 = l.v171;
            return Some(386);
        }
        386 => {
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), l.v172);
            l.v184 = l.v168;
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), (l.v167 as i64));
            l.ptrb = l.v166;
            let _ = sub_910d10(&[l.dest, (l.v171.wrapping_add(((3_i64.wrapping_mul(l.v183)).wrapping_add(1_i64)))), (l.v171.wrapping_add(((3_i64.wrapping_mul(l.v183)).wrapping_add(2_i64)))), l.v182]);
            l.v185 = (l.dest.wrapping_add(1_i64));
            let _ = sub_917180(&[l.v380, (l.dest.wrapping_add(1_i64)), (l.dest.wrapping_add(2_i64)), l.v374, l.v373]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 0_i64) { 387 } else { 388 });
        }
        387 => {
            let _ = free(&[l.v185]);
            return Some(388);
        }
        388 => {
            let _ = (l.src, (l.v355 as i64));
            let _ = ((l.src.wrapping_add(16_i64)), (l.v368 as i64));
            let _ = ((l.src.wrapping_add(24_i64)), l.v143);
            let _ = ((l.src.wrapping_add(32_i64)), l.v184);
            let _ = ((l.src.wrapping_add(40_i64)), ((l.v375 as i64).wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(44_i64)), (l.v369.wrapping_add(3_i64)));
            let _ = ((l.src.wrapping_add(41_i64)), l.v369);
            let _ = ((l.src.wrapping_add(56_i64)), ((l.v372 as i64).wrapping_add(0_i64)));
            let _ = ((l.v404 as i64), (l.v380.wrapping_add(2_i64)));
            let _ = ((l.src.wrapping_add(64_i64)), l.v380);
            let _ = (((l.v404 as i64).wrapping_add(1_i64)), (l.v171.wrapping_add((3_i64.wrapping_mul(l.v183)))));
            l.v409 = (0_i64 as i8);
            let _ = ((l.src.wrapping_add(48_i64)), (l.ptrb.wrapping_add(1_i64)));
            l.v186 = ((l.v143.wrapping_add(2_i64)).wrapping_add(16_i64));
            return Some(389);
        }
        389 => {
            l.v187 = (l.v143.wrapping_add(1_i64));
            return Some(390);
        }
        390 => {
            return Some(if (l.v187 == -1_i64) { 391 } else { 393 });
        }
        391 => {
            let _ = _mm_pause(&[]);
            return Some(389);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(if (l.v187 < 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = sub_16cb20(&[0_i64]);
            return Some(395);
        }
        395 => {
            l.v188 = l.v187;
            l.v187 = _InterlockedCompareExchange64(&[(l.v143.wrapping_add(1_i64)), (l.v187.wrapping_add(1_i64)), l.v187]);
            return Some(if (l.v188 != l.v187) { 390 } else { 396 });
        }
        396 => {
            l.v189 = malloc(&[2120_i64]);
            return Some(if (l.v189 == 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(382);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v190 = l.v189;
            let _ = (l.v189, 1_i64);
            let _ = ((l.v189.wrapping_add(1_i64)), 1_i64);
            l.v191 = (l.v189.wrapping_add(2_i64));
            let _ = ((l.v189.wrapping_add(2_i64)), l.v143);
            let _ = ((l.v189.wrapping_add(3_i64)), 1_i64);
            let _ = memcpy(&[(l.v189.wrapping_add(4_i64)), (l.src.wrapping_add(64_i64)), 2040_i64]);
            let _ = ((l.v190.wrapping_add(259_i64)), l.ptrb);
            let _ = ((l.v190.wrapping_add(260_i64)), l.v186);
            let _ = ((l.v190.wrapping_add(261_i64)), 0_i64);
            let _ = ((l.v190.wrapping_add(263_i64)), 0_i64);
            let _ = ((l.v190.wrapping_add(1056_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            l.v192 = _InterlockedExchange64(&[(l.src.wrapping_add(32_i64)), l.v191]);
            return Some(if (l.v192 != 0_i64) { 400 } else { 404 });
        }
        _ => None,
    }
}

// split-helper 11/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part10(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_902200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_913e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(if ((l.v192.wrapping_add(258_i64)) == ((l.v143.wrapping_add(2_i64)).wrapping_add(16_i64))) { 402 } else { 403 });
        }
        402 => {
            return Some(401);
        }
        403 => {
            let _ = ((l.v190.wrapping_add(262_i64)), ((l.v192.wrapping_add(260_i64)).wrapping_add(1_i64)));
            let _ = ((l.v190.wrapping_add(260_i64)), l.v192);
            let _ = ((l.v192.wrapping_add(259_i64)), l.v191);
            l.v143 = (l.src.wrapping_add(24_i64));
            l.v355 = (l.src as i128);
            l.v368 = ((l.src.wrapping_add(16_i64)) as u64);
            l.v167 = ((l.src.wrapping_add(40_i64)) as i32);
            return Some(405);
        }
        404 => {
            let _ = ((l.v190.wrapping_add(262_i64)), 1_i64);
            let _ = ((l.v190.wrapping_add(260_i64)), 0_i64);
            l.v167 = (0_i64 as i32);
            return Some(405);
        }
        405 => {
            let _ = ((l.v190.wrapping_add(263_i64)), 0_i64);
            let _ = ((_InterlockedExchange64(&[(l.v143.wrapping_add(6_i64)), l.v191]).wrapping_add(2088_i64)), l.v191);
            l.v168 = (l.src.wrapping_add(32_i64));
            l.v166 = (l.src.wrapping_add(48_i64));
            l.v182 = (l.src.wrapping_add(44_i64));
            l.v369 = (((((l.v369 as i64) >> 32) << 32) | (((l.src.wrapping_add(41_i64)) as u32) as i64)));
            let _ = ((l.v369.wrapping_add(3_i64)), (l.src.wrapping_add(44_i64)));
            l.v172 = (l.src.wrapping_add(56_i64));
            l.v183 = (l.v183.wrapping_add(1_i64));
            l.v171 = l.v367;
            return Some(if (l.v183 != (l.v366.wrapping_add(0_i64))) { 386 } else { 406 });
        }
        406 => {
            let _ = ((l.src.wrapping_add(3_i64)), (l.v369.wrapping_add(3_i64)));
            let _ = (l.src, l.v369);
            l.v193 = ((l.v355 as i64).wrapping_add(1_i64));
            l.v13 = (l.v355 as i64);
            l.v194 = (l.v368 as i64);
            return Some(407);
        }
        407 => {
            let _ = ((l.v377.wrapping_add(3_i64)), (l.src.wrapping_add(3_i64)));
            l.v377 = (((((l.v377 as i64) >> 32) << 32) | ((l.src as u32) as i64)));
            l.v4 = l.a1;
            let _ = ((l.a1.wrapping_add(128_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(136_i64)), l.v193);
            let _ = ((l.a1.wrapping_add(144_i64)), l.v194);
            let _ = ((l.a1.wrapping_add(152_i64)), l.v143);
            let _ = ((l.a1.wrapping_add(160_i64)), l.v168);
            let _ = ((l.a1.wrapping_add(168_i64)), (l.v167 as i64));
            l.a4 = ((l.v377.wrapping_add(3_i64)) as i32);
            let _ = ((l.a1.wrapping_add(169_i64)), l.v377);
            let _ = ((l.a1.wrapping_add(172_i64)), (l.a4 as i64));
            let _ = ((l.a1.wrapping_add(176_i64)), l.v166);
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.a1.wrapping_add(184_i64)), l.v172);
            let _ = ((l.a1.wrapping_add(192_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(200_i64)), 8_i64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            let _ = ((l.a1.wrapping_add(208_i64)), 0_i64);
            l.v376 = (l.a1.wrapping_add(128_i64));
            return Some(if (l.v13 == -1_i64) { 408 } else { 462 });
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v201 = (l.v4.wrapping_add(144_i64));
            return Some(if (l.v201 == 0_i64) { 410 } else { 412 });
        }
        410 => {
            let _ = ((l.v4.wrapping_add(136_i64)), 8_i64);
            l.v150 = 0_i64;
            l.v151 = 0_i64;
            l.v149 = 0_i64;
            return Some(636);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v202 = (l.v4.wrapping_add(136_i64));
            l.v203 = (l.v202.wrapping_add((2048_i64.wrapping_mul(l.v201))));
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            let _ = (l.v366, _mm_loadh_ps(&[0_i64]));
            l.ptrc = l.v202;
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), l.v201);
            return Some(413);
        }
        413 => {
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), (l.a4 as i64));
            l.v204 = l.v202;
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(if true { 416 } else { 443 });
        }
        416 => {
            l.v202 = (l.v204.wrapping_add(2048_i64));
            return Some(if (l.v204 != 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(443);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(if ((l.v204.wrapping_add(2040_i64)) != 0_i64) { 420 } else { 424 });
        }
        420 => {
            return Some(if ((l.v204.wrapping_add(2040_i64)) != 3_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(558);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(431);
        }
        424 => {
            l.v205 = (l.v204.wrapping_add(4_i64));
            l.v98 = ((l.v205.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v98 as i64) != 0_i64) { 425 } else { 429 });
        }
        425 => {
            l.v206 = (l.v205.wrapping_add(8_i64));
            l.v207 = malloc(&[(l.v205.wrapping_add(16_i64))]);
            return Some(if (l.v207 == 0_i64) { 426 } else { 428 });
        }
        426 => {
            return Some(563);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v208 = l.v207;
            let _ = memcpy(&[l.v207, l.v206, (l.v98 as i64)]);
            return Some(430);
        }
        429 => {
            l.v208 = 1_i64;
            return Some(430);
        }
        430 => {
            let _ = ((l.v204.wrapping_add(5_i64)), (l.v98 as i64));
            let _ = ((l.v204.wrapping_add(6_i64)), l.v208);
            let _ = ((l.v204.wrapping_add(7_i64)), (l.v98 as i64));
            let _ = ((l.v204.wrapping_add(17_i64)), (l.v204.wrapping_add(1_i64)));
            let _ = ((l.v204.wrapping_add(392_i64)), l.v366);
            let _ = ((l.v204.wrapping_add(102_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(206_i64)), 1_i64);
            let _ = ((l.v204.wrapping_add(421_i64)), 0_i64);
            return Some(431);
        }
        431 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = sub_902200(&[l.src, (l.v204.wrapping_add(64_i64)), l.a2]);
            l.v209 = l.src;
            return Some(if (l.src == 2_i64) { 432 } else { 437 });
        }
        432 => {
            let _ = ((l.v204.wrapping_add(2040_i64)), 3_i64);
            l.a4 = (0_i64 as i32);
            return Some(if (l.v202 == l.v203) { 433 } else { 435 });
        }
        433 => {
            return Some(460);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(413);
        }
        436 => {
            return Some(437);
        }
        437 => {
            let _ = qmemcpy(&[l.v380, (l.src.wrapping_add(8_i64)), 24_i64]);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = sub_901800(&[(l.v204.wrapping_add(64_i64))]);
            let _ = qmemcpy(&[l.dest, (l.v204.wrapping_add(40_i64)), 24_i64]);
            return Some(if ((l.v204.wrapping_add(1_i64)) != 0_i64) { 438 } else { 439 });
        }
        438 => {
            let _ = free(&[(l.v204.wrapping_add(2_i64))]);
            return Some(439);
        }
        439 => {
            let _ = ((l.v204.wrapping_add(2040_i64)), 1_i64);
            let _ = sub_913e80(&[l.v204]);
            let _ = (l.v204, 1_i64);
            let _ = qmemcpy(&[(l.v204.wrapping_add(8_i64)), l.dest, 24_i64]);
            let _ = ((l.v204.wrapping_add(4_i64)), l.v209);
            let _ = qmemcpy(&[(l.v204.wrapping_add(40_i64)), l.v380, 24_i64]);
            l.v204 = (l.v204 as i64).wrapping_add(2048_i64);
            return Some(if (l.v202 == l.v203) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part11(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_913e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(447);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(415);
        }
        443 => {
            return Some(if (l.v204 != 1_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = sub_172620(&[0_i64, 34_i64, 0_i64]);
            return Some(445);
        }
        445 => {
            l.v204 = (l.v204 as i64).wrapping_add(2048_i64);
            return Some(if (l.v202 != l.v203) { 414 } else { 446 });
        }
        446 => {
            return Some(447);
        }
        447 => {
            l.v149 = ((l.v372 as i64).wrapping_add(0_i64));
            return Some(if ((((l.v375 as i64).wrapping_add(0_i64)) & 1_i64) != 0_i64) { 448 } else { 459 });
        }
        448 => {
            let _ = ((l.a1.wrapping_add(136_i64)), 8_i64);
            let _ = ((l.a1.wrapping_add(144_i64)), 0_i64);
            l.v173 = (56_i64.wrapping_mul(l.v149));
            l.v210 = malloc(&[(56_i64.wrapping_mul(l.v149))]);
            return Some(if (l.v210 != 0_i64) { 449 } else { 457 });
        }
        449 => {
            l.v150 = l.v210;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v211 = (l.v210.wrapping_add(32_i64));
            l.v212 = 0_i64;
            l.v213 = l.ptrc;
            return Some(450);
        }
        450 => {
            return Some(if ((l.v213 != 1_i64) || ({ let _ = ({ l.v214 = (l.v213.wrapping_add(4_i64)); (l.v214 as i64) }); ({ let _ = ({ let _ = l.v213; 2_i64 }); (l.v214 == 2_i64) }) })) { 451 } else { 452 });
        }
        451 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(452);
        }
        452 => {
            let _ = ((l.v211.wrapping_sub(2_i64)), (l.v213.wrapping_add(3_i64)));
            let _ = ((l.v211.wrapping_sub(2_i64)), (l.v213.wrapping_add(8_i64)));
            let _ = ((l.v211.wrapping_sub(1_i64)), l.v214);
            let _ = (l.v211, (l.v213.wrapping_add(40_i64)));
            let _ = ((l.v211.wrapping_add(2_i64)), (l.v213.wrapping_add(7_i64)));
            l.v212 = (l.v212 as i64).wrapping_add(1_i64) as i64;
            l.v211 = (l.v211 as i64).wrapping_add(56_i64);
            l.v213 = (l.v213 as i64).wrapping_add(2048_i64);
            return Some(if (l.v149 != l.v212) { 450 } else { 453 });
        }
        453 => {
            l.v215 = 0_i64;
            l.v216 = l.ptrc;
            return Some(454);
        }
        454 => {
            l.v215 = (l.v215 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_913e80(&[l.v216]);
            l.v216 = (l.v216 as i64).wrapping_add(2048_i64);
            return Some(if (l.v149 != l.v215) { 454 } else { 455 });
        }
        455 => {
            let _ = free(&[l.ptrc]);
            l.v151 = l.v149;
            return Some(632);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(377);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(460);
        }
        460 => {
            l.result = (1_i64 as i8);
            l.v12 = (4_i64 as i8);
            l.v4 = l.a1;
            return Some(699);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v14 = l.a2;
            l.v375 = (_mm_loadh_ps(&[0_i64]) as i128);
            l.v367 = l.v14;
            l.v15 = ((l.v4.wrapping_add(144_i64)) as u64);
            return Some(if ((l.v15 as i64) == 0_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(499);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v16 = (l.v4.wrapping_add(136_i64));
            l.v17 = (((l.v16.wrapping_add(3_i64)).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v17 as i64) == (l.v4.wrapping_add(184_i64))) { 468 } else { 498 });
        }
        468 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.v4.wrapping_add(184_i64)), ((l.v17 as i64).wrapping_add(1_i64)));
            let _ = ((l.v4.wrapping_add(144_i64)), ((l.v15 as i64).wrapping_sub(1_i64)));
            l.v18 = (((l.v15 as i64).wrapping_sub(1_i64)).wrapping_shl((6_i64 as u32)));
            l.v19 = (l.v16.wrapping_add(l.v18));
            l.v20 = (((l.v16.wrapping_add(1_i64)).wrapping_add(l.v18)) as u64);
            l.v21 = ((l.v16.wrapping_add(1_i64)).wrapping_add(l.v18));
            l.v22 = ((((l.v16.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_add(l.v18)) as u64);
            l.v23 = ((l.v16.wrapping_add(2_i64)).wrapping_add(l.v18));
            l.v24 = ((((l.v16.wrapping_add(2_i64)).wrapping_add(1_i64)).wrapping_add(l.v18)) as u64);
            l.v25 = (((l.v16.wrapping_add(3_i64)).wrapping_add(l.v18)) as u64);
            return Some(if ((l.v15 as i64) == 1_i64) { 469 } else { 471 });
        }
        469 => {
            l.v30 = (((l.v16.wrapping_add(2_i64)).wrapping_add(1_i64)).wrapping_add(l.v18));
            l.v31 = (((l.v16.wrapping_add(3_i64)).wrapping_add(l.v18)) as u64);
            l.v28 = (((l.v16.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_add(l.v18));
            l.v52 = ((l.v16.wrapping_add(1_i64)).wrapping_add(l.v18));
            l.v53 = ((l.v16.wrapping_add(l.v18)) as u64);
            return Some(482);
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v26 = ((((l.v16.wrapping_add(3_i64)).wrapping_add(1_i64)).wrapping_add(l.v18)) as u64);
            l.v363 = ((l.v16.wrapping_add(0_i64)) as u64);
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v16.wrapping_add(1_i64)));
            let _ = ((l.v16.wrapping_add(0_i64)), l.v19);
            let _ = ((l.v16.wrapping_add(1_i64)), (l.v20 as i64));
            l.v27 = ((l.v16.wrapping_add(1_i64)).wrapping_add(0_i64));
            let _ = (((l.v16.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v21);
            l.v28 = ((l.v16.wrapping_add(1_i64)).wrapping_add(1_i64));
            let _ = (((l.v16.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v22 as i64));
            l.v29 = ((l.v16.wrapping_add(2_i64)).wrapping_add(0_i64));
            let _ = (((l.v16.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v23);
            l.v30 = ((l.v16.wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (((l.v16.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.v24 as i64));
            l.v31 = (((l.v16.wrapping_add(3_i64)).wrapping_add(0_i64)) as u64);
            let _ = (((l.v16.wrapping_add(3_i64)).wrapping_add(0_i64)), (l.v25 as i64));
            let _ = (((l.v16.wrapping_add(3_i64)).wrapping_add(1_i64)), (l.v26 as i64));
            l.v32 = (l.v16 as i128);
            l.v33 = (_mm_loadu_si128(&[(l.v16.wrapping_add(1_i64))]) as i128);
            l.v34 = (_mm_loadu_si128(&[(l.v16.wrapping_add(2_i64))]) as i128);
            let _ = ((l.src.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v16.wrapping_add(3_i64))]));
            let _ = ((l.src.wrapping_add(32_i64)), (l.v34 as i64));
            let _ = ((l.src.wrapping_add(16_i64)), (l.v33 as i64));
            l.v35 = (((l.v15 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if (((l.v15 as i64).wrapping_sub(1_i64)) < 2_i64) { 472 } else { 473 });
        }
        472 => {
            l.v35 = (0_i64 as u64);
            return Some(473);
        }
        473 => {
            let _ = (l.src, (l.v32 as i64));
            l.v36 = 1_i64;
            l.v37 = 0_i64;
            return Some(if ((l.v15 as i64) >= 4_i64) { 474 } else { 477 });
        }
        474 => {
            l.v38 = 0_i64;
            return Some(475);
        }
        475 => {
            l.v37 = (l.v36.wrapping_add((if (((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(7_i64)))).wrapping_add(1_i64)) <= ((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(3_i64)))).wrapping_add(1_i64))) { 1_i64 } else { 0_i64 })));
            l.v39 = (l.v38.wrapping_shl((6_i64 as u32)));
            l.v40 = ((l.v16.wrapping_add((4_i64.wrapping_mul(l.v37)))) as i128);
            l.v41 = (_mm_loadu_si128(&[(l.v16.wrapping_add(((4_i64.wrapping_mul(l.v37)).wrapping_add(1_i64))))]) as i128);
            l.v42 = (_mm_loadu_si128(&[(l.v16.wrapping_add(((4_i64.wrapping_mul(l.v37)).wrapping_add(2_i64))))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v16.wrapping_add((l.v39.wrapping_add(48_i64)))), _mm_loadu_si128(&[(l.v16.wrapping_add(((4_i64.wrapping_mul(l.v37)).wrapping_add(3_i64))))]));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v39.wrapping_add(32_i64)))), (l.v42 as i64));
            let _ = ((l.v16.wrapping_add((l.v39.wrapping_add(16_i64)))), (l.v41 as i64));
            let _ = ((l.v16.wrapping_add(l.v39)), (l.v40 as i64));
            l.v36 = ((2_i64.wrapping_mul(l.v37)).wrapping_add(1_i64));
            l.v38 = l.v37;
            return Some(if ((2_i64.wrapping_mul(l.v37)) < (l.v35 as i64)) { 475 } else { 476 });
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(if (l.v36 == ((l.v15 as i64).wrapping_sub(2_i64))) { 478 } else { 479 });
        }
        478 => {
            l.v43 = (l.v36.wrapping_shl((6_i64 as u32)));
            l.v44 = (l.v37.wrapping_shl((6_i64 as u32)));
            l.v45 = ((l.v16.wrapping_add((4_i64.wrapping_mul(l.v36)))) as i128);
            l.v46 = ((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(1_i64)))) as i128);
            l.v47 = ((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(2_i64)))) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v16.wrapping_add((l.v44.wrapping_add(48_i64)))), (l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(3_i64)))));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v44.wrapping_add(32_i64)))), (l.v47 as i64));
            let _ = ((l.v16.wrapping_add((l.v44.wrapping_add(16_i64)))), (l.v46 as i64));
            let _ = ((l.v16.wrapping_add(l.v44)), (l.v45 as i64));
            l.v48 = (l.src as i128);
            l.v49 = (_mm_load_si128(&[(l.src.wrapping_add(16_i64))]) as i128);
            l.v50 = (_mm_load_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v16.wrapping_add((l.v43.wrapping_add(48_i64)))), _mm_load_si128(&[(l.src.wrapping_add(48_i64))]));
            let _ = ((l.v16.wrapping_add(l.v43)), (l.v48 as i64));
            let _ = ((l.v16.wrapping_add((l.v43.wrapping_add(16_i64)))), (l.v49 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v43.wrapping_add(32_i64)))), (l.v50 as i64));
            l.v51 = ((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(3_i64)))).wrapping_add(1_i64));
            l.v14 = l.v367;
            l.v23 = l.v29;
            l.v21 = l.v27;
            l.v52 = (l.v366.wrapping_add(0_i64));
            return Some(491);
        }
        479 => {
            l.v54 = (l.v37.wrapping_shl((6_i64 as u32)));
            l.v55 = (l.src as i128);
            l.v56 = (_mm_load_si128(&[(l.src.wrapping_add(16_i64))]) as i128);
            l.v57 = (_mm_load_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v16.wrapping_add((l.v54.wrapping_add(48_i64)))), _mm_load_si128(&[(l.src.wrapping_add(48_i64))]));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v54.wrapping_add(32_i64)))), (l.v57 as i64));
            let _ = ((l.v16.wrapping_add((l.v54.wrapping_add(16_i64)))), (l.v56 as i64));
            let _ = ((l.v16.wrapping_add(l.v54)), (l.v55 as i64));
            l.v51 = ((l.v16.wrapping_add(((4_i64.wrapping_mul(l.v37)).wrapping_add(3_i64)))).wrapping_add(1_i64));
            l.v14 = l.v367;
            l.v23 = l.v29;
            l.v21 = l.v27;
            l.v52 = (l.v366.wrapping_add(0_i64));
            return Some(if (l.v37 == 0_i64) { 480 } else { 490 });
        }
        _ => None,
    }
}

// split-helper 13/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part12(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v36 = 0_i64;
            l.v53 = ((l.v363 as i64) as u64);
            return Some(481);
        }
        481 => {
            l.v64 = (l.v36.wrapping_shl((6_i64 as u32)));
            let _ = (((l.v16.wrapping_add(3_i64)).wrapping_add(l.v64)), (l.src.wrapping_add(48_i64)));
            l.v65 = (l.src as i128);
            l.v66 = (_mm_load_si128(&[(l.src.wrapping_add(16_i64))]) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v64.wrapping_add(32_i64)))), _mm_load_si128(&[(l.src.wrapping_add(32_i64))]));
            let _ = ((l.v16.wrapping_add((l.v64.wrapping_add(16_i64)))), (l.v66 as i64));
            let _ = ((l.v16.wrapping_add(l.v64)), (l.v65 as i64));
            let _ = ((((l.v16.wrapping_add(3_i64)).wrapping_add(1_i64)).wrapping_add(l.v64)), l.v51);
            return Some(482);
        }
        482 => {
            return Some(if (l.v28 != -1_i64) { 483 } else { 488 });
        }
        483 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v67 = (l.a1.wrapping_add(208_i64));
            return Some(if ((l.a1.wrapping_add(192_i64)) == l.v67) { 484 } else { 486 });
        }
        484 => {
            return Some(597);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(599);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(460);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v36 = l.v37;
            return Some(491);
        }
        491 => {
            l.v53 = ((l.v363 as i64) as u64);
            return Some(492);
        }
        492 => {
            l.v58 = (((l.v36.wrapping_sub(1_i64)).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (((l.v16.wrapping_add(((4_i64.wrapping_mul((l.v58 as i64))).wrapping_add(3_i64)))).wrapping_add(1_i64)) <= l.v51) { 493 } else { 495 });
        }
        493 => {
            return Some(481);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v59 = (l.v16.wrapping_add((4_i64.wrapping_mul((l.v58 as i64)))));
            l.v60 = (l.v36.wrapping_shl((6_i64 as u32)));
            l.v61 = (l.v59 as i128);
            l.v62 = (_mm_loadu_si128(&[(l.v59.wrapping_add(1_i64))]) as i128);
            l.v63 = (_mm_loadu_si128(&[(l.v59.wrapping_add(2_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v16.wrapping_add((l.v60.wrapping_add(48_i64)))), _mm_loadu_si128(&[(l.v59.wrapping_add(3_i64))]));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v16.wrapping_add((l.v60.wrapping_add(32_i64)))), (l.v63 as i64));
            let _ = ((l.v16.wrapping_add((l.v60.wrapping_add(16_i64)))), (l.v62 as i64));
            let _ = ((l.v16.wrapping_add(l.v60)), (l.v61 as i64));
            l.v36 = (l.v58 as i64);
            return Some(if ((l.v58 as i64) != 0_i64) { 492 } else { 496 });
        }
        496 => {
            l.v36 = 0_i64;
            return Some(481);
        }
        497 => {
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v70 = (l.v4.wrapping_add(160_i64));
            return Some(if (l.v70 == 0_i64) { 500 } else { 502 });
        }
        500 => {
            return Some(591);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            return Some(if ((l.v70.wrapping_add(2064_i64)) == (((l.v4.wrapping_add(152_i64)).wrapping_add(16_i64)).wrapping_add(16_i64))) { 505 } else { 506 });
        }
        505 => {
            return Some(504);
        }
        506 => {
            l.ptr = (l.v70.wrapping_add(2080_i64));
            return Some(507);
        }
        507 => {
            l.v71 = (l.v4.wrapping_add(152_i64));
            l.v72 = l.v14;
            l.v73 = (l.v14.wrapping_add(1_i64));
            l.v74 = _InterlockedCompareExchange64(&[(l.v71.wrapping_add(40_i64)), 1_i64, 0_i64]);
            return Some(if (l.v74 == 2_i64) { 508 } else { 509 });
        }
        508 => {
            let _ = l.v73;
            return Some(520);
        }
        509 => {
            return Some(if (l.v74 == 0_i64) { 510 } else { 519 });
        }
        510 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v75 = (l.v71.wrapping_add(24_i64));
            return Some(if ((l.v75 == 0_i64) || ((({ l.v76 = (l.v73 ^ (l.v71.wrapping_add(32_i64))); (l.v76 as i64) }) | (l.v72 ^ l.v75)) != 0_i64)) { 511 } else { 514 });
        }
        511 => {
            l.v77 = l.v73;
            l.v78 = l.v76;
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v79 = (l.v71.wrapping_add(24_i64));
            return Some(if (l.v79 != 0_i64) { 512 } else { 513 });
        }
        512 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (l.v71.wrapping_add(32_i64));
            return Some(513);
        }
        513 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v71.wrapping_add(24_i64)), l.v77);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v71.wrapping_add(32_i64)), l.v78);
            return Some(514);
        }
        514 => {
            return Some(if (_InterlockedCompareExchange64(&[(l.v71.wrapping_add(40_i64)), 0_i64, 1_i64]) != 1_i64) { 515 } else { 518 });
        }
        515 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v80 = (l.v71.wrapping_add(24_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v81 = (l.v71.wrapping_add(32_i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v71.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v80 == 0_i64) { 516 } else { 517 });
        }
        516 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(517);
        }
        517 => {
            let _ = ({ let _ = l.v81; ({ let _ = l.v13; ({ let _ = l.v76; _InterlockedExchange64(&[(l.v71.wrapping_add(40_i64)), 0_i64]) }) }) });
            return Some(518);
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

// split-helper 14/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part13(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9140c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v82 = 0_i64;
            l.v83 = (0_i64 as u64);
            return Some(521);
        }
        521 => {
            return Some(if true { 522 } else { 622 });
        }
        522 => {
            l.v85 = (l.v71.wrapping_add(56_i64));
            l.v86 = (l.v85.wrapping_add(2088_i64));
            return Some(if (l.v85 == ((l.v71.wrapping_add(16_i64)).wrapping_add(16_i64))) { 523 } else { 525 });
        }
        523 => {
            return Some(622);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v87 = (l.v85.wrapping_add(2088_i64));
            l.v86 = (l.v71.wrapping_add(56_i64));
            return Some(if (l.v87 == 0_i64) { 526 } else { 532 });
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(if (((l.v71.wrapping_add(48_i64)) != l.v86) || ({ let _ = ({ l.v88 = (l.v71.wrapping_add(16_i64)); (l.v88 as i64) }); ({ let _ = ({ let _ = (l.v88.wrapping_add(2104_i64)); 0_i64 }); ({ let _ = ({ let _ = (_InterlockedExchange64(&[(l.v71.wrapping_add(48_i64)), (l.v88.wrapping_add(16_i64))]).wrapping_add(2088_i64)); (l.v88.wrapping_add(16_i64)) }); (({ l.v87 = (l.v86.wrapping_add(2088_i64)); (l.v87 as i64) }) == 0_i64) }) }) })) { 528 } else { 531 });
        }
        528 => {
            return Some(529);
        }
        529 => {
            let _ = (l.v367.wrapping_add(1_i64));
            return Some(460);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            let _ = ((l.v71.wrapping_add(56_i64)), l.v87);
            return Some(if ((l.v86.wrapping_add(8_i64)) == 0_i64) { 534 } else { 538 });
        }
        534 => {
            return Some(if (_InterlockedDecrement64(&[(l.v86.wrapping_sub(16_i64))]) == 0_i64) { 535 } else { 536 });
        }
        535 => {
            let _ = sub_9140c0(&[(l.v86.wrapping_sub(16_i64))]);
            return Some(536);
        }
        536 => {
            return Some(621);
        }
        537 => {
            return Some(538);
        }
        538 => {
            l.v89 = (l.v4.wrapping_add(160_i64));
            l.v90 = (l.v89.wrapping_add(2080_i64));
            l.v91 = (l.v86.wrapping_add(2064_i64));
            l.v92 = (l.v86.wrapping_add(2072_i64));
            l.v93 = (l.v4.wrapping_add(152_i64));
            let _ = ((l.v86.wrapping_add(2064_i64)), ((l.v93.wrapping_add(2_i64)).wrapping_add(16_i64)));
            let _ = ((l.v86.wrapping_add(2072_i64)), 0_i64);
            return Some(if (l.v91 != 0_i64) { 539 } else { 543 });
        }
        539 => {
            let _ = ((l.v91.wrapping_add(2072_i64)), l.v92);
            return Some(if (l.v92 == 0_i64) { 540 } else { 542 });
        }
        540 => {
            let _ = ((l.v4.wrapping_add(160_i64)), l.v91);
            l.v89 = l.v91;
            return Some(551);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(550);
        }
        543 => {
            return Some(if (l.v92 == 0_i64) { 544 } else { 549 });
        }
        544 => {
            let _ = ((l.v4.wrapping_add(160_i64)), 0_i64);
            l.v103 = ((l.v86.wrapping_add(2096_i64)) as i8);
            let _ = ((l.v86.wrapping_add(2096_i64)), 0_i64);
            return Some(if ((l.v103 as i64) == 0_i64) { 545 } else { 547 });
        }
        545 => {
            return Some(546);
        }
        546 => {
            let _ = sub_172620(&[0_i64, 22_i64, 0_i64]);
            return Some(547);
        }
        547 => {
            return Some(555);
        }
        548 => {
            return Some(549);
        }
        549 => {
            return Some(550);
        }
        550 => {
            let _ = ((l.v92.wrapping_add(2064_i64)), l.v91);
            return Some(551);
        }
        551 => {
            let _ = ((l.v89.wrapping_add(2080_i64)), (l.v90.wrapping_sub(1_i64)));
            l.v94 = ((l.v86.wrapping_add(2096_i64)) as i8);
            let _ = ((l.v86.wrapping_add(2096_i64)), 0_i64);
            return Some(if ((l.v94 as i64) == 0_i64) { 552 } else { 554 });
        }
        552 => {
            return Some(546);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            l.v364 = l.v82;
            let _ = ((l.v366.wrapping_add(0_i64)), l.v93);
            let _ = ((l.v86.wrapping_add(2097_i64)), 0_i64);
            let _ = ((l.v380.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v380.wrapping_add(1_i64)), l.v86);
            let _ = ((l.dest.wrapping_add(0_i64)), l.v380);
            let _ = ((l.dest.wrapping_add(1_i64)), l.v380);
            let _ = ((l.dest.wrapping_add(2_i64)), 0_i64);
            l.v95 = (l.v86.wrapping_add(2056_i64));
            l.v96 = ((l.v83 as i64) as u64);
            return Some(if ((l.v86.wrapping_add(2048_i64)) != 0_i64) { 556 } else { 560 });
        }
        556 => {
            return Some(if ((l.v86.wrapping_add(2048_i64)) != 3_i64) { 557 } else { 559 });
        }
        557 => {
            return Some(558);
        }
        558 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(559);
        }
        559 => {
            return Some(568);
        }
        _ => None,
    }
}

// split-helper 15/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part14(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1939b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_902200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_913f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v97 = (l.v86.wrapping_add(40_i64));
            l.v98 = ((l.v97.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v98 as i64) != 0_i64) { 561 } else { 566 });
        }
        561 => {
            l.v99 = (l.v97.wrapping_add(8_i64));
            l.v100 = malloc(&[(l.v97.wrapping_add(16_i64))]);
            return Some(if (l.v100 == 0_i64) { 562 } else { 565 });
        }
        562 => {
            return Some(563);
        }
        563 => {
            let _ = sub_16c973(&[1_i64, (l.v98 as i64)]);
            return Some(564);
        }
        564 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(565);
        }
        565 => {
            l.v101 = l.v100;
            let _ = memcpy(&[l.v100, l.v99, (l.v98 as i64)]);
            return Some(567);
        }
        566 => {
            l.v101 = 1_i64;
            return Some(567);
        }
        567 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v86.wrapping_add(48_i64)), (l.v98 as i64));
            let _ = ((l.v86.wrapping_add(56_i64)), l.v101);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v86.wrapping_add(64_i64)), (l.v98 as i64));
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.v86.wrapping_add(280_i64)), (l.v86.wrapping_add(24_i64)));
            let _ = ((l.v86.wrapping_add(400_i64)), (l.v375 as i64));
            let _ = ((l.v86.wrapping_add(416_i64)), 0_i64);
            let _ = ((l.v86.wrapping_add(420_i64)), 1_i64);
            let _ = ((l.v86.wrapping_add(429_i64)), 0_i64);
            l.v4 = l.a1;
            return Some(568);
        }
        568 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_902200(&[l.src, (l.v86.wrapping_add(72_i64)), l.dest]);
            l.v28 = l.src;
            return Some(if (l.src == 2_i64) { 569 } else { 570 });
        }
        569 => {
            let _ = ((l.v86.wrapping_add(2048_i64)), 3_i64);
            l.v369 = 2_i64;
            return Some(605);
        }
        570 => {
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), (l.src.wrapping_add(8_i64)));
            l.v358 = (l.src.wrapping_add(16_i64));
            l.v354 = ((l.src.wrapping_add(24_i64)) as u64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_901800(&[(l.v86.wrapping_add(72_i64))]);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v368 = ((l.v86.wrapping_add(48_i64)) as u64);
            l.v374 = (l.v86.wrapping_add(56_i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v373 = (l.v86.wrapping_add(64_i64));
            return Some(if ((l.v86.wrapping_add(16_i64)) != 0_i64) { 571 } else { 572 });
        }
        571 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = free(&[(l.v86.wrapping_add(24_i64))]);
            return Some(572);
        }
        572 => {
            let _ = ((l.v86.wrapping_add(2048_i64)), 1_i64);
            l.v369 = l.v28;
            l.v387 = l.v95;
            return Some(if (l.v28 != 2_i64) { 573 } else { 604 });
        }
        573 => {
            l.v104 = l.v387;
            let _ = sub_913f00(&[(l.v86.wrapping_sub(16_i64))]);
            return Some(if (l.v104 != (l.v4.wrapping_add(184_i64))) { 574 } else { 595 });
        }
        574 => {
            l.v107 = ((l.v4.wrapping_add(144_i64)) as u64);
            l.v14 = l.v367;
            return Some(if ((l.v107 as i64) == (l.v4.wrapping_add(128_i64))) { 575 } else { 576 });
        }
        575 => {
            let _ = sub_1939b0(&[l.v376, l.v13, l.v105, l.v106]);
            return Some(576);
        }
        576 => {
            l.v108 = (l.v4.wrapping_add(136_i64));
            l.v109 = (((l.v107 as i64).wrapping_shl((6_i64 as u32))) as u64);
            let _ = ((l.v108.wrapping_add((l.v109 as i64))), (l.v368 as i64));
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(8_i64)))), l.v374);
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(16_i64)))), l.v373);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(24_i64)))), l.v28);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(32_i64)))), ((l.v372 as i64).wrapping_add(0_i64)));
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(40_i64)))), l.v358);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(48_i64)))), (l.v354 as i64));
            let _ = ((l.v108.wrapping_add(((l.v109 as i64).wrapping_add(56_i64)))), l.v104);
            let _ = ((l.v4.wrapping_add(144_i64)), ((l.v107 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v107 as i64) != 0_i64) { 577 } else { 587 });
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(if true { 579 } else { 586 });
        }
        579 => {
            l.v110 = ((((l.v107 as i64).wrapping_sub(1_i64)).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v108.wrapping_add((((l.v110 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(56_i64)))) <= l.v104) { 580 } else { 582 });
        }
        580 => {
            return Some(586);
        }
        581 => {
            return Some(582);
        }
        582 => {
            l.v111 = (l.v108.wrapping_add(((l.v110 as i64).wrapping_shl((6_i64 as u32)))));
            l.v112 = (((l.v107 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v113 = (l.v111 as i128);
            l.v114 = (_mm_loadu_si128(&[(l.v111.wrapping_add(1_i64))]) as i128);
            l.v115 = (_mm_loadu_si128(&[(l.v111.wrapping_add(2_i64))]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v108.wrapping_add(((l.v112 as i64).wrapping_add(48_i64)))), _mm_loadu_si128(&[(l.v111.wrapping_add(3_i64))]));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v108.wrapping_add(((l.v112 as i64).wrapping_add(32_i64)))), (l.v115 as i64));
            let _ = ((l.v108.wrapping_add(((l.v112 as i64).wrapping_add(16_i64)))), (l.v114 as i64));
            let _ = ((l.v108.wrapping_add((l.v112 as i64))), (l.v113 as i64));
            l.v107 = ((l.v110 as i64) as u64);
            return Some(if ((l.v110 as i64) == 0_i64) { 583 } else { 585 });
        }
        583 => {
            return Some(588);
        }
        584 => {
            return Some(585);
        }
        585 => {
            return Some(578);
        }
        586 => {
            return Some(589);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v107 = (0_i64 as u64);
            return Some(589);
        }
        589 => {
            l.v116 = (((l.v107 as i64).wrapping_shl((6_i64 as u32))) as u64);
            let _ = ((l.v108.wrapping_add((l.v116 as i64))), (l.v368 as i64));
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(8_i64)))), l.v374);
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(16_i64)))), l.v373);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(24_i64)))), l.v28);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(32_i64)))), ((l.v372 as i64).wrapping_add(0_i64)));
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(40_i64)))), l.v358);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(48_i64)))), (l.v354 as i64));
            let _ = ((l.v108.wrapping_add(((l.v116 as i64).wrapping_add(56_i64)))), l.v104);
            l.v70 = (l.v4.wrapping_add(160_i64));
            return Some(if (l.v70 == 0_i64) { 590 } else { 593 });
        }
        590 => {
            return Some(591);
        }
        591 => {
            l.ptr = 0_i64;
            return Some(507);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(503);
        }
        594 => {
            return Some(595);
        }
        595 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.v4.wrapping_add(184_i64)), (l.v104.wrapping_add(1_i64)));
            l.v31 = ((l.v354 as i64) as u64);
            l.v30 = l.v358;
            l.v23 = ((l.v372 as i64).wrapping_add(0_i64));
            l.v21 = l.v373;
            l.v52 = l.v374;
            l.v53 = ((l.v368 as i64) as u64);
            l.v14 = l.v367;
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v67 = (l.a1.wrapping_add(208_i64));
            return Some(if ((l.a1.wrapping_add(192_i64)) == l.v67) { 596 } else { 598 });
        }
        596 => {
            return Some(597);
        }
        597 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v21);
            l.ptrh = l.v30;
            l.v117 = ((l.v31 as i64) as u64);
            l.v365 = ((l.v53 as i64) as u64);
            l.v118 = l.v23;
            l.v119 = l.v52;
            let _ = sub_1925a0(&[(l.a1.wrapping_add(192_i64)), l.v67, 1_i64, 8_i64, 56_i64]);
            l.v52 = l.v119;
            l.v21 = (l.v366.wrapping_add(0_i64));
            l.v23 = l.v118;
            l.v53 = ((l.v365 as i64) as u64);
            l.v31 = ((l.v117 as i64) as u64);
            l.v30 = l.ptrh;
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v67 = (l.a1.wrapping_add(208_i64));
            return Some(598);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v4 = l.a1;
            l.v68 = (l.a1.wrapping_add(200_i64));
            l.v69 = (56_i64.wrapping_mul(l.v67));
            let _ = ((l.v68.wrapping_add(l.v69)), (l.v53 as i64));
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(8_i64)))), l.v52);
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(16_i64)))), l.v21);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(24_i64)))), l.v28);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(32_i64)))), l.v23);
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(40_i64)))), l.v30);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v68.wrapping_add((l.v69.wrapping_add(48_i64)))), (l.v31 as i64));
            l.v13 = (l.v67.wrapping_add(1_i64));
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            let _ = ((l.a1.wrapping_add(208_i64)), l.v13);
            l.v15 = ((l.a1.wrapping_add(144_i64)) as u64);
            return Some(if ((l.v15 as i64) != 0_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part15(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_913ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(467);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(499);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v83 = (((l.v96 as i64).wrapping_sub(((if ((l.v86.wrapping_add(2097_i64)) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))) as u64);
            l.v102 = _InterlockedExchange64(&[(l.v4.wrapping_add(160_i64)), l.v86]);
            return Some(if (l.v102 != 0_i64) { 606 } else { 613 });
        }
        606 => {
            l.v84 = l.v364;
            return Some(607);
        }
        607 => {
            return Some(if ((l.v102.wrapping_add(258_i64)) == (((l.v366.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(16_i64))) { 608 } else { 609 });
        }
        608 => {
            return Some(607);
        }
        609 => {
            let _ = ((l.v86.wrapping_add(2080_i64)), ((l.v102.wrapping_add(260_i64)).wrapping_add(1_i64)));
            let _ = ((l.v86.wrapping_add(2064_i64)), l.v102);
            let _ = ((l.v102.wrapping_add(259_i64)), l.v86);
            return Some(if ((l.v83 as i64) > 1_i64) { 610 } else { 612 });
        }
        610 => {
            return Some(529);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(617);
        }
        613 => {
            let _ = ((l.v86.wrapping_add(2080_i64)), 1_i64);
            let _ = ((l.v86.wrapping_add(2064_i64)), 0_i64);
            l.v84 = l.v364;
            return Some(if ((l.v83 as i64) > 1_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(529);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v82 = (l.v84.wrapping_add(1_i64));
            return Some(if (l.v82 == l.ptr) { 618 } else { 620 });
        }
        618 => {
            return Some(529);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v71 = (l.v4.wrapping_add(152_i64));
            return Some(521);
        }
        622 => {
            return Some(if (l.v86 != 0_i64) { 623 } else { 628 });
        }
        623 => {
            let _ = ((l.v71.wrapping_add(56_i64)), l.v86);
            l.v87 = (l.v86.wrapping_add(2088_i64));
            return Some(if (l.v87 != 0_i64) { 624 } else { 626 });
        }
        624 => {
            return Some(533);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(527);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(if ((l.v4.wrapping_add(160_i64)) != 0_i64) { 629 } else { 631 });
        }
        629 => {
            return Some(460);
        }
        630 => {
            return Some(631);
        }
        631 => {
            let _ = ((l.a1.wrapping_add(168_i64)), 1_i64);
            l.v149 = (l.a1.wrapping_add(192_i64));
            l.v150 = (l.a1.wrapping_add(200_i64));
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v151 = (l.a1.wrapping_add(208_i64));
            let _ = ((l.a1.wrapping_add(192_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(200_i64)), 8_i64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            let _ = ((l.a1.wrapping_add(208_i64)), 0_i64);
            return Some(632);
        }
        632 => {
            return Some(if (l.v149 == -1_i64) { 633 } else { 635 });
        }
        633 => {
            return Some(460);
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(636);
        }
        636 => {
            let _ = sub_913ba0(&[l.v376]);
            l.v219 = (l.v150.wrapping_add((56_i64.wrapping_mul(l.v151))));
            let _ = ((l.v366.wrapping_add(0_i64)), l.v150);
            l.v220 = l.v150;
            return Some(if (l.v151 == 0_i64) { 637 } else { 639 });
        }
        637 => {
            return Some(660);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v221 = ((l.v366.wrapping_add(0_i64)).wrapping_add(56_i64));
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part16(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ed90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9176b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_917960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if (2_i64 != 0_i64) { 641 } else { 652 });
        }
        641 => {
            l.v222 = l.v149;
            l.v220 = l.v221;
            l.v223 = (l.v221.wrapping_sub(7_i64));
            l.v224 = (l.v221.wrapping_sub(6_i64));
            l.v225 = (l.v221.wrapping_sub(4_i64));
            l.v226 = (l.v221.wrapping_sub(3_i64));
            l.v217 = (l.v220.wrapping_sub(2_i64));
            return Some(if (l.v225 == 0_i64) { 642 } else { 650 });
        }
        642 => {
            l.v228 = (l.v220.wrapping_sub(5_i64));
            l.v229 = ((l.v220.wrapping_sub(1_i64)) as u64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = _InterlockedAdd64(&[((l.a1.wrapping_add(32_i64)).wrapping_add(16_i64)), (l.v229 as i64)]);
            let _ = ((l.dest.wrapping_add(0_i64)), l.v223);
            let _ = ((l.dest.wrapping_add(1_i64)), l.v224);
            let _ = ((l.dest.wrapping_add(2_i64)), l.v228);
            let _ = (l.src, l.v226);
            let _ = ((l.src.wrapping_add(8_i64)), l.v217);
            let _ = ((l.src.wrapping_add(16_i64)), (l.v229 as i64));
            let _ = sub_917960(&[l.v380, (l.a1.wrapping_add(216_i64)), l.dest, l.src]);
            return Some(if ((l.v380.wrapping_add(0_i64)) > 0_i64) { 643 } else { 644 });
        }
        643 => {
            let _ = free(&[(l.v380.wrapping_add(1_i64))]);
            return Some(644);
        }
        644 => {
            l.v149 = l.v222;
            return Some(645);
        }
        645 => {
            l.v221 = (l.v220.wrapping_add(56_i64));
            return Some(if (l.v220 == l.v219) { 646 } else { 648 });
        }
        646 => {
            return Some(660);
        }
        647 => {
            return Some(648);
        }
        648 => {
            return Some(640);
        }
        649 => {
            return Some(650);
        }
        650 => {
            return Some(652);
        }
        651 => {
            return Some(640);
        }
        652 => {
            return Some(if (l.v225 != 2_i64) { 653 } else { 659 });
        }
        653 => {
            return Some(if (l.v226 != 0_i64) { 654 } else { 655 });
        }
        654 => {
            let _ = free(&[l.v217]);
            return Some(655);
        }
        655 => {
            l.v227 = ((if (l.v223 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v149 = l.v222;
            return Some(if (!((l.v227 as i64) != 0_i64)) { 656 } else { 657 });
        }
        656 => {
            let _ = free(&[l.v224]);
            return Some(657);
        }
        657 => {
            return Some(645);
        }
        658 => {
            return Some(659);
        }
        659 => {
            l.v149 = l.v222;
            return Some(660);
        }
        660 => {
            l.v230 = ((2635249153387078803_i64.wrapping_mul(((l.v219.wrapping_sub(l.v220)).wrapping_shr((3_i64 as u32))))) as u128);
            l.v4 = l.a1;
            return Some(if (l.v219 != l.v220) { 661 } else { 668 });
        }
        661 => {
            l.v231 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v219.wrapping_sub(l.v220)).wrapping_div(_d) } }) as u64);
            l.v232 = (l.v220.wrapping_add(40_i64));
            return Some(662);
        }
        662 => {
            return Some(if ((l.v232.wrapping_sub(5_i64)) != 0_i64) { 663 } else { 664 });
        }
        663 => {
            let _ = free(&[(l.v232.wrapping_sub(4_i64))]);
            return Some(664);
        }
        664 => {
            return Some(if ((l.v232.wrapping_sub(1_i64)) != 0_i64) { 665 } else { 666 });
        }
        665 => {
            return Some(666);
        }
        666 => {
            l.v232 = (l.v232 as i64).wrapping_add(7_i64);
            l.v231 = (l.v231 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v231 as i64) != 0_i64) { 662 } else { 667 });
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(if (l.v149 != 0_i64) { 669 } else { 670 });
        }
        669 => {
            let _ = free(&[(l.v366.wrapping_add(0_i64))]);
            return Some(670);
        }
        670 => {
            l.v404 = ((((((l.v404 as i64) >> 8) << 8) | (((l.a1.wrapping_add(48_i64)) as u8) as i64))) as i128);
            let _ = qmemcpy(&[l.src, (l.a1.wrapping_add(56_i64)), 24_i64]);
            // field: Geometry::vertices (Vec<GeometryVertex> @ +232)
            l.v233 = (_mm_loadu_si128(&[(l.a1.wrapping_add(232_i64))]) as i128);
            l.v234 = (_mm_loadu_si128(&[(l.a1.wrapping_add(248_i64))]) as i128);
            let _ = ((l.src.wrapping_add(24_i64)), _mm_loadu_si128(&[(l.a1.wrapping_add(216_i64))]));
            let _ = ((l.src.wrapping_add(40_i64)), (l.v233 as i64));
            let _ = ((l.src.wrapping_add(56_i64)), (l.v234 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.src.wrapping_add(72_i64)), (l.a1.wrapping_add(24_i64)));
            return Some(if (sub_153e4a0(&[l.v217, l.v218, ((l.v230 as i64).wrapping_add(1_i64))]) <= 1_i64) { 671 } else { 673 });
        }
        671 => {
            let _ = sub_9176b0(&[l.src]);
            return Some(683);
        }
        672 => {
            return Some(673);
        }
        673 => {
            l.v236 = sub_153ed90(&[]);
            return Some(if (_InterlockedIncrement64(&[(l.v236.wrapping_add(58_i64))]) == 0_i64) { 674 } else { 675 });
        }
        674 => {
            let _ = sub_1724b0(&[0_i64, 61_i64, 0_i64]);
            return Some(675);
        }
        675 => {
            l.v237 = l.v236;
            l.v238 = _InterlockedIncrement64(&[l.v236]);
            return Some(if ((((if (l.v238 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v235 as i64)) | (if (l.v238 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(379);
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.v239 = malloc(&[96_i64]);
            return Some(if (l.v239 == 0_i64) { 679 } else { 680 });
        }
        679 => {
            let _ = sub_16c986(&[8_i64, 96_i64]);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/18 | addr=0x914110 | source=crates/kr-assets/src/manager.rs:86 | blocks=680..707
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_914110_part17(l: &mut Locals914110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153bc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = (((l.v239.wrapping_add(5_i64)).wrapping_add(0_i64)), (l.v404 as i64));
            let _ = ((l.v239.wrapping_add(4_i64)), (l.src.wrapping_add(64_i64)));
            l.v240 = (_mm_load_si128(&[l.src]) as i128);
            l.v241 = (_mm_load_si128(&[(l.src.wrapping_add(16_i64))]) as i128);
            l.v242 = (_mm_load_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            let _ = ((l.v239.wrapping_add(3_i64)), _mm_load_si128(&[(l.src.wrapping_add(48_i64))]));
            let _ = ((l.v239.wrapping_add(2_i64)), (l.v242 as i64));
            let _ = ((l.v239.wrapping_add(1_i64)), (l.v241 as i64));
            let _ = (l.v239, (l.v240 as i64));
            let _ = (((l.v239.wrapping_add(5_i64)).wrapping_add(1_i64)), l.v237);
            let _ = sub_153ea10(&[(l.v237.wrapping_add(16_i64)), 0_i64, l.v239]);
            return Some(if (_InterlockedDecrement64(&[l.v237]) == 0_i64) { 681 } else { 682 });
        }
        681 => {
            let _ = sub_153bc10(&[l.v237]);
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(if ((l.a1.wrapping_add(104_i64)) != 0_i64) { 684 } else { 685 });
        }
        684 => {
            let _ = free(&[(l.a1.wrapping_add(112_i64))]);
            return Some(685);
        }
        685 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v243 = (l.a1.wrapping_add(88_i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v244 = (l.a1.wrapping_add(96_i64));
            return Some(if (l.v244 != 0_i64) { 686 } else { 691 });
        }
        686 => {
            l.v245 = (l.v243.wrapping_add(1_i64));
            return Some(687);
        }
        687 => {
            return Some(if ((l.v245.wrapping_sub(1_i64)) != 0_i64) { 688 } else { 689 });
        }
        688 => {
            return Some(689);
        }
        689 => {
            l.v245 = (l.v245 as i64).wrapping_add(3_i64);
            l.v244 = (l.v244 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v244 != 0_i64) { 687 } else { 690 });
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(if ((l.a1.wrapping_add(80_i64)) != 0_i64) { 692 } else { 693 });
        }
        692 => {
            let _ = free(&[l.v243]);
            return Some(693);
        }
        693 => {
            return Some(if (l.a1 != 0_i64) { 694 } else { 695 });
        }
        694 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            l.v12 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.v4.wrapping_add(32_i64))]) == 0_i64) { 697 } else { 698 });
        }
        697 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_1cf6440(&[(l.v4.wrapping_add(32_i64))]);
            return Some(698);
        }
        698 => {
            l.result = (0_i64 as i8);
            return Some(699);
        }
        699 => {
            let _ = ((l.v4.wrapping_add(41_i64)), (l.v12 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v13 = (l.a1.wrapping_add(128_i64));
            l.v376 = (l.a1.wrapping_add(128_i64));
            return Some(if (l.v13 != -1_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(463);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(409);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x914110 | size=11037B | source=crates/kr-assets/src/manager.rs:86
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_914110(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i32) -> i8 {
    let mut l = Locals914110 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i64,
        i: 0_i64,
        j: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        ptrc: 0_i64,
        ptrd: 0_i64,
        ptre: 0_i64,
        ptrf: 0_i64,
        ptrg: 0_i64,
        ptrh: 0_i64,
        result: 0_i8,
        s2: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_u64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i8,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_u8,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_i8,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_u64,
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
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i32,
        v158: 0_i32,
        v159: 0_i32,
        v16: 0_i64,
        v160: 0_i32,
        v161: 0.0_f64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i32,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_u64,
        v170: 0_u64,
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
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_i32,
        v198: 0.0_f64,
        v199: 0_i64,
        v20: 0_u64,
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
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: false,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_u128,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i8,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u64,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_u64,
        v251: 0_i64,
        v252: 0_i32,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i128,
        v26: 0_u64,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_u64,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0_i128,
        v272: 0_u64,
        v273: 0_i64,
        v274: 0_i32,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i32,
        v284: 0_i64,
        v285: 0.0_f64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_u64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i128,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i64,
        v307: 0_i128,
        v308: 0_i128,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_u64,
        v311: 0_u64,
        v313: 0_i128,
        v314: 0_i128,
        v316: 0_u64,
        v317: 0_i128,
        v319: 0_i64,
        v32: 0_i128,
        v320: 0_u64,
        v321: 0_i64,
        v322: 0_u64,
        v324: 0_i128,
        v325: 0_i128,
        v327: 0_u64,
        v328: 0_i128,
        v33: 0_i128,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_u64,
        v335: 0_i32,
        v336: 0_i64,
        v337: 0_i32,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v35: 0_u64,
        v354: 0_u64,
        v355: 0_i128,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_u64,
        v361: 0_i64,
        v363: 0_u64,
        v364: 0_i64,
        v365: 0_u64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_u64,
        v369: 0_i64,
        v37: 0_i64,
        v372: 0_i128,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_u64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v391: 0_i128,
        v392: 0_i128,
        v393: 0_i128,
        v394: 0_i128,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_u64,
        v4: 0_i64,
        v40: 0_i128,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v404: 0_i128,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i8,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i128,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i128,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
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
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i8,
        v95: 0_i64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_914110_part0(&mut l, _pc),
            1 => sub_914110_part1(&mut l, _pc),
            2 => sub_914110_part2(&mut l, _pc),
            3 => sub_914110_part3(&mut l, _pc),
            4 => sub_914110_part4(&mut l, _pc),
            5 => sub_914110_part5(&mut l, _pc),
            6 => sub_914110_part6(&mut l, _pc),
            7 => sub_914110_part7(&mut l, _pc),
            8 => sub_914110_part8(&mut l, _pc),
            9 => sub_914110_part9(&mut l, _pc),
            10 => sub_914110_part10(&mut l, _pc),
            11 => sub_914110_part11(&mut l, _pc),
            12 => sub_914110_part12(&mut l, _pc),
            13 => sub_914110_part13(&mut l, _pc),
            14 => sub_914110_part14(&mut l, _pc),
            15 => sub_914110_part15(&mut l, _pc),
            16 => sub_914110_part16(&mut l, _pc),
            17 => sub_914110_part17(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=279 | chunks=7
#[allow(dead_code)]
struct Locals5F5F20 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    result: i8,
    s2: f64,
    s2a: i64,
    s2b: f64,
    v10: i64,
    v11: i64,
    v12: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: bool,
    v26: i64,
    v27: i64,
    v28: i8,
    v30: u32,
    v31: u32,
    v32: i16,
    v33: u32,
    v34: i32,
    v35: i128,
    v36: i64,
    v37: u32,
    v38: i64,
    v39: i32,
    v40: f64,
    v41: i64,
    v42: i64,
    v44: i64,
    v45: f64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i8,
    v5: i64,
    v51: u32,
    v52: u32,
    v53: i16,
    v54: u32,
    v55: i128,
    v56: i128,
    v6: u64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: f64,
    v72: i64,
    v73: i64,
    v76: i64,
    v78: i64,
    v8: i64,
    v80: i64,
    v82: i64,
    v84: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part0(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_194040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v29;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, ({ let _ = __int64(&[0_i64]); 0_i64 })]); 0_i64 });
            // _BOOL8 v50;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(match (l.a2.wrapping_add(357_i64)) {
                0_i64 => 2, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 261, /* serde enum PrefabGen::Geo */
                2_i64 => 262, /* serde enum PrefabGen::LoadObj */
                3_i64 => 264, /* serde enum PrefabGen::Sprite */
                4_i64 => 266, /* serde enum PrefabGen::Unknown */
                5_i64 => 268, /* unrecovered variant at 0x5f5f20 */
                6_i64 => 270, /* unrecovered variant at 0x5f5f20 */
                7_i64 => 272, /* unrecovered variant at 0x5f5f20 */
                8_i64 => 274, /* unrecovered variant at 0x5f5f20 */
                9_i64 => 276, /* unrecovered variant at 0x5f5f20 */
                _ => 278, /* unrecovered default arm at 0x5f5f20 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v5 = (l.a2.wrapping_add(208_i64));
            l.v6 = ((l.a2.wrapping_add(216_i64)) as u64);
            // field: Geometry::morph_targets (Vec<MorphTarget> @ +328)
            let _ = ((l.a2.wrapping_add(224_i64)), (l.a2.wrapping_add(328_i64)));
            let _ = ((l.a2.wrapping_add(240_i64)), (l.a2.wrapping_add(344_i64)));
            return Some(if (0_i64 != 0_i64) { 3 } else { 11 });
        }
        3 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 4 } else { 10 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (0_i64 == -1_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(30);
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
            return Some(15);
        }
        11 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(5);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (0_i64 == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(30);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (0_i64 < 4096_i64) { 20 } else { 29 });
        }
        20 => {
            l.v7 = (sub_b68380(&[l.a1]) as f64);
            return Some(if ((l.v6 as i64) != 0_i64) { 21 } else { 25 });
        }
        21 => {
            l.s2 = ((l.v7 as i64) as f64);
            l.v8 = malloc(&[(l.v6 as i64)]);
            return Some(if (l.v8 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            let _ = sub_16c973(&[1_i64, (l.v6 as i64)]);
            return Some(52);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v9 = l.v8;
            let _ = memcpy(&[l.v8, l.v5, (l.v6 as i64)]);
            l.v7 = ((l.s2 as i64) as f64);
            return Some(26);
        }
        25 => {
            l.v9 = 1_i64;
            return Some(26);
        }
        26 => {
            l.v10 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            l.s2b = ((l.v7 as i64) as f64);
            let _ = sub_194040(&[]);
            l.v7 = ((l.s2b as i64) as f64);
            return Some(28);
        }
        28 => {
            l.v11 = 0_i64;
            l.v12 = (32_i64.wrapping_mul(l.v10));
            let _ = ((0_i64.wrapping_add(l.v12)), (l.v7 as i64));
            let _ = ((l.v11.wrapping_add((l.v12.wrapping_add(8_i64)))), (l.v6 as i64));
            let _ = ((l.v11.wrapping_add((l.v12.wrapping_add(16_i64)))), l.v9);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v11.wrapping_add((l.v12.wrapping_add(24_i64)))), (l.v6 as i64));
            let _ = (0_i64, (l.v10.wrapping_add(1_i64)));
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) == 0_i64) { 31 } else { 36 });
        }
        31 => {
            return Some(if ((l.v6 as i64) < 5_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(55);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(38);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if ((l.v6 as i64) >= 5_i64) { 37 } else { 54 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (bcmp(&[0_i64, l.v5, 5_i64]) != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(55);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part1(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ea650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ea780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_900500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9070e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9072e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = sub_905e70(&[0_i64, l.v5, (l.v6 as i64)]);
            return Some(if (0_i64 != -1_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(if (0_i64 != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[(l.v62.wrapping_add(0_i64))]);
            return Some(44);
        }
        44 => {
            let _ = (0_i64, (l.v62.wrapping_add(2_i64)));
            return Some(if ((l.v62.wrapping_add(2_i64)) != -1_i64) { 45 } else { 47 });
        }
        45 => {
            l.v15 = l.v63;
            l.v16 = l.v64;
            l.v17 = 0_i64;
            return Some(258);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = (0_i64, (0_i64.wrapping_add(3_i64)));
            l.v27 = malloc(&[12_i64]);
            return Some(if (l.v27 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            l.v15 = l.v27;
            let _ = qmemcpy(&[l.v27, ("bad data uri".as_ptr() as i64), 12_i64]);
            l.v17 = 1_i64;
            l.v16 = (0_i64.wrapping_add(3_i64));
            return Some(258);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(53);
        }
        53 => {
            let _ = BUG(&[]);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_905aa0(&[(l.a2.wrapping_add(32_i64))]);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_900500(&[(l.a2.wrapping_add(248_i64)), (l.a2.wrapping_add(32_i64)), l.v5, (l.v6 as i64)]);
            return Some(if ((l.a2.wrapping_add(245_i64)) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(130);
        }
        57 => {
            return Some(58);
        }
        58 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(376_i64)), 0_i64);
            return Some(59);
        }
        59 => {
            let _ = sub_5ea650(&[0_i64, (l.a2.wrapping_add(360_i64))]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -2_i64) { 60 } else { 62 });
        }
        60 => {
            let _ = (l.a1, 2_i64);
            l.result = (3_i64 as i8);
            return Some(259);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (0_i64 != -1_i64) { 63 } else { 65 });
        }
        63 => {
            l.v15 = (l.v62.wrapping_add(0_i64));
            l.v16 = (l.v62.wrapping_add(1_i64));
            l.v17 = 0_i64;
            return Some(255);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if (((l.a2.wrapping_add(245_i64)) == 0_i64) || ((sub_9070e0(&[(l.a2.wrapping_add(256_i64))]) == 0_i64) || (sub_9072e0(&[(l.a2.wrapping_add(256_i64))]) != 0_i64))) { 66 } else { 68 });
        }
        66 => {
            return Some(130);
        }
        67 => {
            return Some(68);
        }
        68 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(1800_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(1970_i64)), 0_i64);
            return Some(69);
        }
        69 => {
            let _ = sub_5ea780(&[0_i64, (l.a2.wrapping_add(360_i64)), l.a3]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -2_i64) { 70 } else { 72 });
        }
        70 => {
            let _ = (l.a1, 2_i64);
            l.result = (4_i64 as i8);
            return Some(259);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v18 = (l.v62.wrapping_add(0_i64));
            l.s2a = (l.v62.wrapping_add(1_i64));
            l.v16 = (l.v62.wrapping_add(2_i64));
            l.ptr = l.v63;
            l.v19 = l.v64;
            return Some(if ((l.a2.wrapping_add(1970_i64)) == 3_i64) { 73 } else { 88 });
        }
        73 => {
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(376_i64))]);
            return Some(if ((l.a2.wrapping_add(1944_i64)) != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[(l.a2.wrapping_add(1952_i64))]);
            return Some(75);
        }
        75 => {
            l.v20 = (l.a2.wrapping_add(1840_i64));
            return Some(if (l.v20 != -1_i64) { 76 } else { 85 });
        }
        76 => {
            return Some(if (l.v20 != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[(l.a2.wrapping_add(1848_i64))]);
            return Some(78);
        }
        78 => {
            return Some(if ((l.a2.wrapping_add(1864_i64)) > 0_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = free(&[(l.a2.wrapping_add(1872_i64))]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part2(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.a2.wrapping_add(1888_i64)) > 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[(l.a2.wrapping_add(1896_i64))]);
            return Some(82);
        }
        82 => {
            return Some(if ((l.a2.wrapping_add(1920_i64)) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = free(&[(l.a2.wrapping_add(1928_i64))]);
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = ((l.a2.wrapping_add(1968_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(1816_i64)) > 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[(l.a2.wrapping_add(1824_i64))]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (0_i64 != -1_i64) { 89 } else { 101 });
        }
        89 => {
            return Some(if (l.v19 != 0_i64) { 90 } else { 97 });
        }
        90 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v21 = (l.ptr.wrapping_add(32_i64));
            return Some(91);
        }
        91 => {
            return Some(if ((l.v21.wrapping_sub(4_i64)) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = free(&[(l.v21.wrapping_sub(3_i64))]);
            return Some(93);
        }
        93 => {
            return Some(if ((l.v21.wrapping_sub(1_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v21 = (l.v21 as i64).wrapping_add(6_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v19 != 0_i64) { 91 } else { 96 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if (l.v16 != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = free(&[l.ptr]);
            return Some(99);
        }
        99 => {
            l.v17 = 0_i64;
            l.v16 = l.s2a;
            l.v15 = l.v18;
            return Some(255);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v15 = l.s2a;
            return Some(if ((l.v16 >= 5_i64) && (bcmp(&[0_i64, l.s2a, 5_i64]) == 0_i64)) { 102 } else { 126 });
        }
        102 => {
            return Some(if ((l.v16.wrapping_sub(5_i64)) <= 3_i64) { 103 } else { 107 });
        }
        103 => {
            return Some(if (l.v16 != 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(127);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(111);
        }
        107 => {
            return Some(if ((l.s2a.wrapping_add(8_i64)) < -64_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(127);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v28 = ((l.s2a.wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v28 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v30 = (((l.s2a.wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v30 as i64) <= 9_i64) { 112 } else { 125 });
        }
        112 => {
            l.v31 = (((l.s2a.wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v31 as i64) <= 9_i64) { 113 } else { 124 });
        }
        113 => {
            l.v32 = (((l.v31 as i64).wrapping_add((10_i64.wrapping_mul((l.v30 as i64))))) as i16);
            return Some(if ((l.v28 as i64) == 43_i64) { 114 } else { 120 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if ((((l.v32 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v32 as i64) != 408_i64) && ((l.v32 as i64) != 429_i64))) { 116 } else { 118 });
        }
        116 => {
            l.v17 = 1_i64;
            let _ = (0_i64, l.v18);
            return Some(255);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(127);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part3(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ec070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f6cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v33 = (((l.s2a.wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v33 as i64) <= 9_i64) { 121 } else { 123 });
        }
        121 => {
            l.v32 = (((l.v33 as i64).wrapping_add((10_i64.wrapping_mul((l.v32 as i64))))) as i16);
            return Some(115);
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
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if (l.v18 != 0_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = free(&[l.s2a]);
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.a2.wrapping_add(244_i64)) != 0_i64) { 131 } else { 135 });
        }
        131 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v22 = ((l.a2.wrapping_add(48_i64)) as u64);
            l.v23 = ((l.a2.wrapping_add(264_i64)) as u64);
            l.v24 = ((if ((l.v23 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, ((l.v23 as i64).wrapping_sub((l.v22 as i64))));
            return Some(if (((l.v24 as i64) != 0_i64) || ({ let _ = ({ l.v26 = (l.a2.wrapping_add(256_i64)); (l.v26 as i64) }); (bcmp(&[(l.a2.wrapping_add(40_i64)), l.v26, (l.a2.wrapping_add(48_i64))]) != 0_i64) })) { 132 } else { 133 });
        }
        132 => {
            let _ = ((l.a2.wrapping_add(272_i64)), -1_i64);
            return Some(134);
        }
        133 => {
            let _ = (0_i64, (l.v26.wrapping_add((l.v22 as i64))));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, (l.a2.wrapping_add(56_i64)));
            let _ = ((l.v62.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[(l.a2.wrapping_add(272_i64)), 0_i64, 0_i64]);
            return Some(134);
        }
        134 => {
            return Some(136);
        }
        135 => {
            let _ = ((l.a2.wrapping_add(272_i64)), -1_i64);
            return Some(136);
        }
        136 => {
            let _ = ((l.a2.wrapping_add(296_i64)), (l.a2.wrapping_add(224_i64)));
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a2.wrapping_add(352_i64)), 0_i64);
            return Some(137);
        }
        137 => {
            return Some(if true { 138 } else { 248 });
        }
        138 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(1816_i64)), 0_i64);
            return Some(139);
        }
        139 => {
            let _ = sub_5f6cf0(&[0_i64, (l.a2.wrapping_add(360_i64))]);
            l.v34 = (0_i64 as i32);
            return Some(if (0_i64 == (0_i64.wrapping_add(2_i64))) { 140 } else { 142 });
        }
        140 => {
            let _ = (l.a1, 2_i64);
            l.result = (5_i64 as i8);
            return Some(259);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = qmemcpy(&[l.v72, l.v62, 24_i64]);
            return Some(if ((l.a2.wrapping_add(1816_i64)) == 3_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(392_i64))]);
            return Some(144);
        }
        144 => {
            return Some(if ((l.v34 as i64) != 1_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(248);
        }
        146 => {
            return Some(147);
        }
        147 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 1_i64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = qmemcpy(&[(l.a2.wrapping_add(304_i64)), l.v72, 24_i64]);
            return Some(if ((l.a2.wrapping_add(272_i64)) != -1_i64) { 148 } else { 177 });
        }
        148 => {
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(280_i64)));
            let _ = ((l.a2.wrapping_add(1816_i64)), 0_i64);
            return Some(149);
        }
        149 => {
            let _ = sub_5f6cf0(&[l.v84, (l.a2.wrapping_add(360_i64))]);
            return Some(if ((((l.v84.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 150 } else { 152 });
        }
        150 => {
            let _ = (l.a1, 2_i64);
            l.result = (7_i64 as i8);
            return Some(259);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v35 = (l.v84 as i128);
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v84.wrapping_add(2_i64)));
            let _ = (l.a2, (l.v35 as i64));
            return Some(if ((l.a2.wrapping_add(1816_i64)) == 3_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(392_i64))]);
            return Some(154);
        }
        154 => {
            l.v36 = (l.a2.wrapping_add(8_i64));
            return Some(if (l.a2 == 0_i64) { 155 } else { 174 });
        }
        155 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a2.wrapping_add(376_i64)), (l.a2.wrapping_add(24_i64)));
            let _ = ((l.a2.wrapping_add(360_i64)), l.v36);
            return Some(if ((l.a2.wrapping_add(245_i64)) != 0_i64) { 156 } else { 163 });
        }
        156 => {
            l.v56 = ((l.a2.wrapping_add(368_i64)) as i128);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v56 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), 0_i64);
            return Some(157);
        }
        157 => {
            let _ = sub_5ec070(&[(l.a2.wrapping_add(384_i64))]);
            let _ = (0_i64, (l.a2.wrapping_add(360_i64)));
            l.v15 = (l.a2.wrapping_add(368_i64));
            l.v16 = (l.a2.wrapping_add(376_i64));
            return Some(if ((l.a2 != 0_i64) && ((l.a2.wrapping_add(8_i64)) != 0_i64)) { 158 } else { 159 });
        }
        158 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(159);
        }
        159 => {
            l.v17 = 0_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part4(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(181);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(167);
        }
        163 => {
            let _ = (0_i64, (l.a2.wrapping_add(360_i64)));
            l.v15 = (l.a2.wrapping_add(368_i64));
            l.v16 = (l.a2.wrapping_add(376_i64));
            l.v17 = 0_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(181);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(272_i64)) <= 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(255);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = free(&[(l.a2.wrapping_add(280_i64))]);
            return Some(255);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(if (l.v36 != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            // field: Geometry::flags (u32 @ +352)
            l.v37 = ((l.a2.wrapping_add(352_i64)) as u32);
            return Some(if ((l.v37 as i64) >= (l.a2.wrapping_add(240_i64))) { 178 } else { 186 });
        }
        178 => {
            l.v15 = (l.a2.wrapping_add(312_i64));
            l.v16 = (l.a2.wrapping_add(320_i64));
            return Some(179);
        }
        179 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = (0_i64, (l.a2.wrapping_add(304_i64)));
            l.v17 = 1_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 180 } else { 184 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if ((l.a2.wrapping_add(304_i64)) != 0_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = free(&[(l.a2.wrapping_add(312_i64))]);
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(168);
        }
        185 => {
            return Some(186);
        }
        186 => {
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v38 = (l.a2.wrapping_add(304_i64));
            l.v16 = (l.a2.wrapping_add(320_i64));
            return Some(if (l.v16 >= 5_i64) { 187 } else { 213 });
        }
        187 => {
            l.v15 = (l.a2.wrapping_add(312_i64));
            l.v39 = (bcmp(&[0_i64, l.v15, 5_i64]) as i32);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v38 = (l.a2.wrapping_add(304_i64));
            return Some(if ((l.v39 as i64) == 0_i64) { 188 } else { 212 });
        }
        188 => {
            return Some(if ((l.v16.wrapping_sub(5_i64)) <= 3_i64) { 189 } else { 193 });
        }
        189 => {
            return Some(if (l.v16 != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(214);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(197);
        }
        193 => {
            return Some(if ((l.v15.wrapping_add(8_i64)) < -64_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(214);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v49 = ((l.v15.wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v49 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v51 = (((l.v15.wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v51 as i64) > 9_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(214);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part5(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f6fb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v52 = (((l.v15.wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v52 as i64) > 9_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(214);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v53 = (((l.v52 as i64).wrapping_add((10_i64.wrapping_mul((l.v51 as i64))))) as i16);
            return Some(if ((l.v49 as i64) != 43_i64) { 204 } else { 208 });
        }
        204 => {
            l.v54 = (((l.v15.wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v54 as i64) > 9_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(214);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v53 = (((l.v54 as i64).wrapping_add((10_i64.wrapping_mul((l.v53 as i64))))) as i16);
            return Some(208);
        }
        208 => {
            return Some(if ((((l.v53 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v53 as i64) != 429_i64) && ((l.v53 as i64) != 408_i64))) { 209 } else { 211 });
        }
        209 => {
            return Some(179);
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
            return Some(214);
        }
        214 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a2.wrapping_add(352_i64)), ((l.v37 as i64).wrapping_add(1_i64)));
            return Some(if (0_i64 > 1_i64) { 215 } else { 224 });
        }
        215 => {
            l.v40 = ((l.a2.wrapping_add(296_i64)) as f64);
            l.v41 = 0_i64;
            return Some(if ((l.v40 as i64) >= ((0.0_f64).to_bits() as i64)) { 216 } else { 217 });
        }
        216 => {
            l.v41 = (l.v40 as i64);
            return Some(217);
        }
        217 => {
            l.v42 = -1_i64;
            return Some(if ((l.v40 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 218 } else { 219 });
        }
        218 => {
            l.v42 = l.v41;
            return Some(219);
        }
        219 => {
            l.v73 = l.v42;
            // field: Geometry::flags (u32 @ +352)
            let _ = (0_i64, (l.a2.wrapping_add(352_i64)));
            let _ = (0_i64, 0_i64);
            l.v76 = (l.a2.wrapping_add(240_i64));
            let _ = (0_i64, 0_i64);
            l.v78 = l.v73;
            let _ = (0_i64, 0_i64);
            l.v80 = (l.a2.wrapping_add(248_i64));
            let _ = (0_i64, 0_i64);
            l.v82 = l.v38;
            let _ = (0_i64, 0_i64);
            l.v65 = 2_i64;
            l.v66 = 0_i64;
            l.v67 = 18_i64;
            l.v69 = 0_i64;
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v62.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(2_i64)), 0_i64);
            l.v63 = 0_i64;
            l.v64 = 31_i64;
            l.v68 = 1378684502017_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = (0_i64, 0_i64);
            return Some(221);
        }
        221 => {
            l.v44 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 222 } else { 223 });
        }
        222 => {
            l.v44 = 0_i64;
            return Some(223);
        }
        223 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v44, 0_i64]); 0_i64 });
            return Some(224);
        }
        224 => {
            l.v45 = (fmax(&[(l.a2.wrapping_add(296_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v46 = 0_i64;
            return Some(if ((l.v45 as i64) >= ((0.0_f64).to_bits() as i64)) { 225 } else { 226 });
        }
        225 => {
            l.v46 = (l.v45 as i64);
            return Some(226);
        }
        226 => {
            l.v47 = -1_i64;
            return Some(if ((l.v45 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 227 } else { 228 });
        }
        227 => {
            l.v47 = l.v46;
            return Some(228);
        }
        228 => {
            let _ = ((l.a2.wrapping_add(360_i64)), l.v47);
            let _ = ((l.a2.wrapping_add(472_i64)), 0_i64);
            return Some(229);
        }
        229 => {
            return Some(if (sub_5f6fb0(&[(l.a2.wrapping_add(360_i64))]) != 0_i64) { 230 } else { 232 });
        }
        230 => {
            let _ = (l.a1, 2_i64);
            l.result = (9_i64 as i8);
            return Some(259);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(if ((l.a2.wrapping_add(472_i64)) == 3_i64) { 233 } else { 245 });
        }
        233 => {
            let _ = sub_19d3120(&[(l.a2.wrapping_add(368_i64))]);
            return Some(if ((l.a2.wrapping_add(368_i64)) != 0_i64) { 234 } else { 237 });
        }
        234 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(376_i64))]) == 0_i64) { 235 } else { 236 });
        }
        235 => {
            let _ = sub_19bfb10(&[(l.a2.wrapping_add(376_i64))]);
            return Some(236);
        }
        236 => {
            return Some(240);
        }
        237 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(376_i64))]) == 0_i64) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_19bf9c0(&[(l.a2.wrapping_add(376_i64))]);
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x5f5f20 | source=crates/kr-assets/src/manager.rs:274 | blocks=240..279
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5f20_part6(l: &mut Locals5F5F20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ec070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.a2.wrapping_add(384_i64)) != 0_i64) { 241 } else { 244 });
        }
        241 => {
            l.v48 = (l.a2.wrapping_add(424_i64));
            return Some(if (l.v48 != 0_i64) { 242 } else { 243 });
        }
        242 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (l.a2.wrapping_add(432_i64));
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            // field: Geometry::vertices (Vec<GeometryVertex> @ +232)
            let _ = ((l.a2.wrapping_add(296_i64)), ((l.a2.wrapping_add(232_i64)).wrapping_mul((l.a2.wrapping_add(296_i64)))));
            return Some(if ((l.a2.wrapping_add(304_i64)) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            let _ = free(&[(l.a2.wrapping_add(312_i64))]);
            return Some(247);
        }
        247 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            return Some(137);
        }
        248 => {
            let _ = qmemcpy(&[(l.a2.wrapping_add(360_i64)), l.v72, 24_i64]);
            return Some(if ((l.a2.wrapping_add(245_i64)) != 0_i64) { 249 } else { 251 });
        }
        249 => {
            l.v55 = ((l.a2.wrapping_add(368_i64)) as i128);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v55 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), 0_i64);
            return Some(250);
        }
        250 => {
            let _ = sub_5ec070(&[(l.a2.wrapping_add(384_i64))]);
            return Some(251);
        }
        251 => {
            let _ = (0_i64, (l.a2.wrapping_add(360_i64)));
            l.v15 = (l.a2.wrapping_add(368_i64));
            l.v16 = (l.a2.wrapping_add(376_i64));
            l.v17 = 0_i64;
            return Some(if ((l.a2.wrapping_add(272_i64)) > 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(172);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(if ((l.a2.wrapping_add(248_i64)) != 0_i64) { 256 } else { 257 });
        }
        256 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = free(&[(l.a2.wrapping_add(256_i64))]);
            return Some(257);
        }
        257 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_5f5e90(&[(l.a2.wrapping_add(32_i64))]);
            return Some(258);
        }
        258 => {
            let _ = (l.a1, l.v17);
            let _ = ((l.a1.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v15);
            let _ = ((l.a1.wrapping_add(3_i64)), l.v16);
            l.result = (1_i64 as i8);
            return Some(259);
        }
        259 => {
            let _ = ((l.a2.wrapping_add(357_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        260 => {
            return Some(261);
        }
        261 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(262);
        }
        262 => {
            return Some(53);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(59);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(69);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(139);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(250);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(149);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(157);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(229);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5f5f20 | size=3532B | source=crates/kr-assets/src/manager.rs:274
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5f5f20(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals5F5F20 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        s2: 0.0_f64,
        s2a: 0_i64,
        s2b: 0.0_f64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: false,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i8,
        v30: 0_u32,
        v31: 0_u32,
        v32: 0_i16,
        v33: 0_u32,
        v34: 0_i32,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_u32,
        v38: 0_i64,
        v39: 0_i32,
        v40: 0.0_f64,
        v41: 0_i64,
        v42: 0_i64,
        v44: 0_i64,
        v45: 0.0_f64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i8,
        v5: 0_i64,
        v51: 0_u32,
        v52: 0_u32,
        v53: 0_i16,
        v54: 0_u32,
        v55: 0_i128,
        v56: 0_i128,
        v6: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0.0_f64,
        v72: 0_i64,
        v73: 0_i64,
        v76: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v82: 0_i64,
        v84: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5f5f20_part0(&mut l, _pc),
            1 => sub_5f5f20_part1(&mut l, _pc),
            2 => sub_5f5f20_part2(&mut l, _pc),
            3 => sub_5f5f20_part3(&mut l, _pc),
            4 => sub_5f5f20_part4(&mut l, _pc),
            5 => sub_5f5f20_part5(&mut l, _pc),
            6 => sub_5f5f20_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x901af0 | source=crates/kr-assets/src/manager.rs:408 | blocks=86 | chunks=3
#[allow(dead_code)]
struct Locals901AF0 {
    a1: i64,
    a2: i64,
    n: i64,
    ptr: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i128,
    v30: bool,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i8,
    v36: i64,
    v37: i128,
    v38: i64,
    v4: i128,
    v40: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v5: i128,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i32,
    v54: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i128,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i64,
    v7: i32,
    v70: i64,
    v71: i64,
    v8: i8,
    v9: i128,
    _ret: bool,
}

// split-helper 1/3 | addr=0x901af0 | source=crates/kr-assets/src/manager.rs:408 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_901af0_part0(l: &mut Locals901AF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_194120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_902200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            return Some(if ((l.a1.wrapping_add(2040_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(2040_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            l.v3 = ((l.a1.wrapping_add(8_i64)) as i128);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v60.wrapping_add(1_i64)), (l.a1.wrapping_add(24_i64)));
            l.v61 = (l.a1.wrapping_add(40_i64));
            l.v63 = ((l.v54 as i64) as i128);
            l.v64 = (l.n as i128);
            l.v65 = ((l.v56 as i64) as i128);
            l.v66 = ((l.v57 as i64) as i128);
            l.v67 = ((l.v58 as i64) as i128);
            l.v68 = ((l.v59 as i64) as i128);
            let _ = qmemcpy(&[l.v69, l.v60, 0_i64]);
            l.v70 = l.v61;
            let _ = ((l.a1.wrapping_add(272_i64)), (l.v3 as i64));
            l.v4 = ((l.v64 as i64) as i128);
            l.v5 = ((l.v65 as i64) as i128);
            l.v6 = ((l.v66 as i64) as i128);
            let _ = ((l.a1.wrapping_add(288_i64)), (l.v63 as i64));
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = ((l.a1.wrapping_add(304_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(320_i64)), (l.v5 as i64));
            let _ = ((l.a1.wrapping_add(336_i64)), (l.v6 as i64));
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a1.wrapping_add(352_i64)), (l.v67 as i64));
            let _ = ((l.a1.wrapping_add(368_i64)), (l.v68 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(384_i64)), l.v69, 24_i64]);
            let _ = ((l.a1.wrapping_add(408_i64)), l.v70);
            let _ = ((l.a1.wrapping_add(421_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = sub_902200(&[(l.v54 as i64), (l.a1.wrapping_add(64_i64)), l.a2]);
            l.v7 = ((l.v54 as i64) as i32);
            return Some(if ((l.v54 as i64) == 2_i64) { 6 } else { 8 });
        }
        6 => {
            l.v8 = (3_i64 as i8);
            return Some(84);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v9 = ((l.v54 as i64) as i128);
            l.v10 = (l.n.wrapping_add(0_i64));
            l.v11 = ((l.n.wrapping_add(1_i64)) as u64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = sub_901800(&[(l.a1.wrapping_add(64_i64))]);
            return Some(if (((l.v9 as i64) & 1_i64) != 0_i64) { 9 } else { 19 });
        }
        9 => {
            l.v12 = (l.a1.wrapping_add(56_i64));
            l.v13 = ((l.a1.wrapping_add(56_i64)).wrapping_add(16_i64));
            return Some(if (((l.v9 as i64).wrapping_add(1_i64)) != -1_i64) { 10 } else { 18 });
        }
        10 => {
            return Some(if ((l.v11 as i64) > 9223372036854775784_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_1724b0(&[0_i64, 35_i64, 0_i64]);
            return Some(12);
        }
        12 => {
            l.v14 = malloc(&[(((l.v11 as i64).wrapping_add(23_i64)) & 9223372036854775800_i64)]);
            return Some(if (l.v14 == 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_16c986(&[8_i64, (((l.v11 as i64).wrapping_add(23_i64)) & 9223372036854775800_i64)]);
            return Some(14);
        }
        14 => {
            let _ = (l.v14, 1_i64);
            let _ = ((l.v14.wrapping_add(1_i64)), 1_i64);
            l.v46 = l.v14;
            let _ = memcpy(&[(l.v14.wrapping_add(2_i64)), l.v10, (l.v11 as i64)]);
            return Some(if (((l.v9 as i64).wrapping_add(1_i64)) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[l.v10]);
            return Some(16);
        }
        16 => {
            l.v7 = ((l.v9 as i64) as i32);
            l.v15 = (l.a1.wrapping_add(56_i64));
            l.v16 = l.v46;
            return Some(23);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(22);
        }
        19 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = _InterlockedAdd64(&[((l.a1.wrapping_add(48_i64)).wrapping_add(16_i64)), (l.v11 as i64)]);
            l.v17 = malloc(&[40_i64]);
            return Some(if (l.v17 == 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(21);
        }
        21 => {
            l.v12 = (l.a1.wrapping_add(56_i64));
            l.v13 = ((l.v9 as i64).wrapping_add(16_i64));
            let _ = (l.v17, 1_i64);
            let _ = ((l.v17.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v17.wrapping_add(2_i64)), ((l.v9 as i64).wrapping_add(1_i64)));
            let _ = ((l.v17.wrapping_add(3_i64)), l.v10);
            let _ = ((l.v17.wrapping_add(4_i64)), (l.v11 as i64));
            l.v10 = l.v17;
            return Some(22);
        }
        22 => {
            l.v16 = 0_i64;
            l.v11 = (l.v10 as u64);
            l.v7 = ((l.v9 as i64) as i32);
            l.v15 = l.v12;
            return Some(23);
        }
        23 => {
            let _ = (((l.v54 as i64).wrapping_add(1_i64)), l.v16);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v11 as i64));
            let _ = ((l.v54 as i64), 1_i64);
            return Some(if (((l.v13.wrapping_add(48_i64)) == 2_i64) || ({ let _ = ({ l.v20 = l.v16; (l.v20 as i64) }); ({ let _ = sub_194120(&[(l.v13.wrapping_add(48_i64)), (l.v54 as i64)]); ({ let _ = ({ l.v21 = l.v20; (l.v21 as i64) }); ((l.v54 as i64) != 0_i64) }) }) })) { 24 } else { 32 });
        }
        24 => {
            l.v18 = ((l.v54 as i64).wrapping_add(1_i64));
            l.v19 = (l.n.wrapping_add(0_i64));
            return Some(if (((l.v54 as i64).wrapping_add(1_i64)) != 0_i64) { 25 } else { 28 });
        }
        25 => {
            return Some(if (_InterlockedDecrement64(&[((l.v54 as i64).wrapping_add(1_i64))]) == 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_a50490(&[l.v18, l.v19]);
            return Some(27);
        }
        27 => {
            return Some(31);
        }
        28 => {
            return Some(if (_InterlockedDecrement64(&[(l.n.wrapping_add(0_i64))]) == 0_i64) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_903f50(&[l.v19]);
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(77);
        }
        32 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v50 = (l.v13.wrapping_add(64_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v22 = (l.v13.wrapping_add(32_i64));
            return Some(if (l.v20 != 0_i64) { 33 } else { 43 });
        }
        33 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = _InterlockedIncrement(&[(l.v22.wrapping_add(32_i64))]);
            return Some(if (0_i64 > 1_i64) { 34 } else { 42 });
        }
        34 => {
            l.v23 = 1_i64;
            return Some(if (((l.v13.wrapping_add(48_i64)) == 2_i64) && (({ l.v25 = (l.v13.wrapping_add(64_i64)); (l.v25 as i64) }) != 0_i64)) { 35 } else { 36 });
        }
        35 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v24 = (l.v13.wrapping_add(72_i64));
            l.v23 = (l.v25.wrapping_add(16_i64));
            return Some(37);
        }
        36 => {
            l.v24 = 0_i64;
            return Some(37);
        }
        37 => {
            let _ = ((l.v71.wrapping_add(0_i64)), l.v23);
            let _ = ((l.v71.wrapping_add(1_i64)), l.v24);
            let _ = ((l.v63 as i64), (l.v13.wrapping_add(16_i64)));
            let _ = (((l.v63 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v64 as i64), l.v71);
            let _ = (((l.v64 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v57 as i64), 2_i64);
            let _ = (((l.v57 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v58 as i64), 18_i64);
            let _ = ((l.v59 as i64), 0_i64);
            let _ = (((l.v59 as i64).wrapping_add(1_i64)), (l.v63 as i64));
            let _ = ((l.v54 as i64), 0_i64);
            let _ = (((l.v54 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 18_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v56 as i64), 0_i64);
            let _ = (((l.v56 as i64).wrapping_add(1_i64)), 31_i64);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), 322122547201_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = (0_i64, 0_i64);
            return Some(39);
        }
        39 => {
            l.v27 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x901af0 | source=crates/kr-assets/src/manager.rs:408 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_901af0_part1(l: &mut Locals901AF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903fa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v42 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = 0_i64;
            return Some(41);
        }
        41 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v27, (l.v54 as i64)]); 0_i64 });
            l.v21 = l.v20;
            return Some(42);
        }
        42 => {
            return Some(44);
        }
        43 => {
            let _ = _InterlockedIncrement(&[(l.v22.wrapping_add(28_i64))]);
            return Some(44);
        }
        44 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v13.wrapping_add(80_i64)), 1_i64, 0_i64]) != 0_i64) { 45 } else { 46 });
        }
        45 => {
            l.v44 = l.v21;
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = sub_209230(&[(l.v13.wrapping_add(80_i64))]);
            l.v21 = l.v44;
            return Some(46);
        }
        46 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v51 = (l.v13.wrapping_add(88_i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.ptr = (l.v13.wrapping_add(96_i64));
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v28 = (l.v13.wrapping_add(104_i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v13.wrapping_add(88_i64)), 0_i64);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v13.wrapping_add(96_i64)), 8_i64);
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v13.wrapping_add(104_i64)), 0_i64);
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v13.wrapping_add(80_i64)), 255_i64]) & 2_i64) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            l.v45 = l.v21;
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = sub_208fc0(&[(l.v13.wrapping_add(80_i64))]);
            l.v21 = l.v45;
            return Some(48);
        }
        48 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v29 = (l.v13.wrapping_add(48_i64));
            l.v30 = (__OFSUB__(&[l.v29, 2_i64]) != 0_i64);
            l.v53 = ((l.v7 as i64) as i32);
            l.v52 = l.v15;
            return Some(if (l.v29 == 2_i64) { 49 } else { 58 });
        }
        49 => {
            l.v62 = 2_i64;
            l.v47 = l.v21;
            l.v48 = l.v13;
            return Some(if (l.v28 != 0_i64) { 50 } else { 55 });
        }
        50 => {
            l.v31 = l.ptr;
            return Some(51);
        }
        51 => {
            l.v32 = l.v31;
            l.v33 = (l.v31.wrapping_add(1_i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ({ let _ = l.v31; l.v50 });
            return Some(if ((l.v33.wrapping_add(8_i64)) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = free(&[l.v32]);
            return Some(53);
        }
        53 => {
            l.v31 = (l.v31 as i64).wrapping_add(16_i64);
            return Some(if (l.v31 != (l.ptr.wrapping_add((16_i64.wrapping_mul(l.v28))))) { 51 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v30 = (0_i64 != 0_i64);
            l.v7 = ((l.v53 as i64) as i32);
            l.v15 = l.v52;
            l.v13 = l.v48;
            l.v21 = l.v47;
            l.v29 = l.v62;
            return Some(if (l.v51 != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = free(&[l.ptr]);
            l.v21 = l.v47;
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v34 = ((l.v13.wrapping_add(40_i64)) as u64);
            l.v35 = ((l.v13.wrapping_add(112_i64)) as i8);
            l.v36 = _InterlockedIncrement64(&[(l.v13.wrapping_add(16_i64))]);
            return Some(if ((((if (l.v36 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v30 as i64)) | (if (l.v36 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = BUG(&[]);
            return Some(60);
        }
        60 => {
            l.v37 = ((l.v13.wrapping_add(16_i64)) as i128);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v34 as i64));
            let _ = ((((l.n.wrapping_add(1_i64)) as u8) as i64), (l.v35 as i64));
            l.v54 = ((l.v37 as i64) as i128);
            let _ = ((((((l.n.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64), (if (l.v21 == 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = sub_903fa0(&[(l.v63 as i64), l.v13, (l.v13.wrapping_add(8_i64)), (l.v54 as i64)]);
            return Some(if (BYTE9(&[(l.v64 as i64)]) != 2_i64) { 61 } else { 64 });
        }
        61 => {
            l.v38 = (l.v63 as i64);
            return Some(if (_InterlockedDecrement64(&[(l.v63 as i64)]) == 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_a50490(&[l.v38, ((l.v63 as i64).wrapping_add(1_i64))]);
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if (l.v29 != 2_i64) { 65 } else { 76 });
        }
        65 => {
            return Some(if (l.v28 != 0_i64) { 66 } else { 73 });
        }
        66 => {
            let _ = (0_i64, (l.ptr.wrapping_add(8_i64)));
            return Some(67);
        }
        67 => {
            l.v40 = (0_i64.wrapping_sub(1_i64));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = v42(&[(0_i64.wrapping_sub(1_i64))]);
            return Some(69);
        }
        69 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[l.v40]);
            return Some(71);
        }
        71 => {
            let _ = (0_i64, 2_i64);
            l.v28 = (l.v28 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v28 != 0_i64) { 67 } else { 72 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v7 = ((l.v53 as i64) as i32);
            l.v15 = l.v52;
            return Some(if (l.v51 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[l.ptr]);
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if (l.a1 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(79);
        }
        79 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(48_i64))]) == 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x901af0 | source=crates/kr-assets/src/manager.rs:408 | blocks=80..86
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_901af0_part2(l: &mut Locals901AF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_1cf6440(&[(l.a1.wrapping_add(48_i64))]);
            return Some(81);
        }
        81 => {
            l.v8 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[l.v15]) == 0_i64) { 82 } else { 83 });
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = ((l.a1.wrapping_add(2040_i64)), (l.v8 as i64));
            l._ret = ((if ((l.v7 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return None;
        }
        85 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x901af0 | size=1793B | source=crates/kr-assets/src/manager.rs:408
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_901af0(mut a1: i64, mut a2: i64) -> bool {
    let mut l = Locals901AF0 {
        a1,
        a2,
        n: 0_i64,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i128,
        v30: false,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v4: 0_i128,
        v40: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v5: 0_i128,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i128,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_i64,
        v71: 0_i64,
        v8: 0_i8,
        v9: 0_i128,
        _ret: false,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_901af0_part0(&mut l, _pc),
            1 => sub_901af0_part1(&mut l, _pc),
            2 => sub_901af0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x98c020 | source=crates/kr-assets/src/manager.rs:439 | blocks=70 | chunks=2
#[allow(dead_code)]
struct Locals98C020 {
    a1: i64,
    a2: i64,
    ptr: i64,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: bool,
    v14: i64,
    v15: i8,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i128,
    v21: i128,
    v22: i128,
    v23: i64,
    v24: i64,
    v25: i64,
    v27: i64,
    v28: i128,
    v3: i128,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i64,
    v35: i64,
    v36: i64,
    v38: i128,
    v39: i128,
    v4: i128,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i64,
    v5: i128,
    v6: i128,
    v7: i32,
    v8: i8,
    v9: i64,
    _ret: bool,
}

// split-helper 1/2 | addr=0x98c020 | source=crates/kr-assets/src/manager.rs:439 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98c020_part0(l: &mut Locals98C020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1937a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_902200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98caa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(2043_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(2043_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            let _ = ((l.a1.wrapping_add(1022_i64)), 257_i64);
            l.v3 = ((l.a1.wrapping_add(8_i64)) as i128);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v34.wrapping_add(1_i64)), (l.a1.wrapping_add(24_i64)));
            l.v35 = (l.a1.wrapping_add(5_i64));
            l.v38 = ((l.v28 as i64) as i128);
            l.v39 = (l.ptr as i128);
            l.v40 = ((l.v30 as i64) as i128);
            l.v41 = ((l.v31 as i64) as i128);
            l.v42 = ((l.v32 as i64) as i128);
            l.v43 = ((l.v33 as i64) as i128);
            let _ = qmemcpy(&[l.v44, l.v34, 0_i64]);
            l.v45 = l.v35;
            let _ = ((l.a1.wrapping_add(17_i64)), (l.v3 as i64));
            l.v4 = ((l.v39 as i64) as i128);
            l.v5 = ((l.v40 as i64) as i128);
            l.v6 = ((l.v41 as i64) as i128);
            let _ = ((l.a1.wrapping_add(18_i64)), (l.v38 as i64));
            let _ = ((l.a1.wrapping_add(19_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(20_i64)), (l.v5 as i64));
            let _ = ((l.a1.wrapping_add(21_i64)), (l.v6 as i64));
            let _ = ((l.a1.wrapping_add(22_i64)), (l.v42 as i64));
            let _ = ((l.a1.wrapping_add(23_i64)), (l.v43 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = qmemcpy(&[(l.a1.wrapping_add(24_i64)), l.v44, 24_i64]);
            let _ = ((l.a1.wrapping_add(51_i64)), l.v45);
            let _ = ((l.a1.wrapping_add(421_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            let _ = sub_902200(&[0_i64, (0_i64.wrapping_add(4_i64)), 0_i64]);
            l.v7 = ((l.v28 as i64) as i32);
            return Some(if ((l.v28 as i64) == 2_i64) { 6 } else { 8 });
        }
        6 => {
            l.v8 = (3_i64 as i8);
            return Some(68);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v9 = ((l.v28 as i64).wrapping_add(1_i64));
            l.v10 = (l.ptr.wrapping_add(0_i64));
            l.v11 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_901800(&[(0_i64.wrapping_add(4_i64))]);
            return Some(if ((l.v7 as i64) == 1_i64) { 9 } else { 39 });
        }
        9 => {
            l.v12 = ((l.a1.wrapping_add(7_i64)).wrapping_add(16_i64));
            return Some(if ((l.a1.wrapping_add(2041_i64)) == 0_i64) { 10 } else { 18 });
        }
        10 => {
            l.v36 = l.v9;
            l.src = l.v10;
            return Some(if (l.v11 > 9223372036854775784_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(12);
        }
        12 => {
            l.v23 = malloc(&[(({ let _ = (0_i64, [(l.v11.wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(if (l.v23 == 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_16c986(&[0_i64, (({ let _ = (0_i64, [(l.v11.wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(14);
        }
        14 => {
            l.v24 = l.v23;
            let _ = (l.v23, 1_i64);
            let _ = ((l.v23.wrapping_add(1_i64)), 1_i64);
            l.v25 = l.src;
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), l.src, 0_i64]);
            return Some(if (l.v36 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[0_i64]);
            return Some(16);
        }
        16 => {
            let _ = ((l.v28 as i64), l.v24);
            let _ = (((l.v28 as i64).wrapping_add(1_i64)), l.v11);
            let _ = sub_98caa0(&[0_i64, 0_i64]);
            return Some(52);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v13 = (__OFSUB__(&[0_i64, 2_i64]) != 0_i64);
            return Some(if (0_i64 == 2_i64) { 19 } else { 23 });
        }
        19 => {
            l.v14 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v14 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v13 as i64)) | (if (l.v14 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 20 } else { 22 });
        }
        20 => {
            return Some(25);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(37);
        }
        23 => {
            let _ = sub_1937a0(&[]);
            l.v27 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v27 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v13 as i64)) | (if (l.v27 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 24 } else { 36 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = (((l.v28 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v28 as i64), 0_i64);
            let _ = sub_98caa0(&[0_i64, 0_i64]);
            return Some(if (l.v9 != 0_i64) { 26 } else { 34 });
        }
        26 => {
            let _ = free(&[0_i64]);
            return Some(if ((l.a1.wrapping_add(2045_i64)) == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(63);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if (l.a1 != 0_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a1.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(32);
        }
        32 => {
            return Some(63);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(52);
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
            let _ = BUG(&[]);
            return Some(39);
        }
        39 => {
            let _ = _InterlockedAdd64(&[((l.a1.wrapping_add(6_i64)).wrapping_add(16_i64)), l.v11]);
            let _ = ((l.a1.wrapping_add(1022_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.a1.wrapping_add(2_i64)));
            l.v28 = (l.a1 as i128);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v9);
            let _ = ((l.v30 as i64), l.v10);
            let _ = (((l.v30 as i64).wrapping_add(1_i64)), l.v11);
            let _ = (WORD4(&[(l.v31 as i64)]), (l.a1.wrapping_add(1020_i64)));
            let _ = (BYTE10(&[(l.v31 as i64)]), (l.a1.wrapping_add(2042_i64)));
            let _ = ((l.v31 as i64), (l.a1.wrapping_add(7_i64)));
            return Some(if (sub_153e4a0(&[]) > 1_i64) { 40 } else { 59 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x98c020 | source=crates/kr-assets/src/manager.rs:439 | blocks=40..70
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98c020_part1(l: &mut Locals98C020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153bc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ed90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9008c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98c4b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v16 = sub_153ed90(&[]);
            return Some(if (_InterlockedIncrement64(&[(l.v16.wrapping_add(58_i64))]) == 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            l.v17 = l.v16;
            l.v18 = _InterlockedIncrement64(&[l.v16]);
            return Some(if (!((((if (l.v18 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v15 as i64)) | (if (l.v18 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 43 } else { 57 });
        }
        43 => {
            l.v19 = malloc(&[0_i64]);
            return Some(if (l.v19 == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(45);
        }
        45 => {
            l.v20 = ((l.v28 as i64) as i128);
            l.v21 = (l.ptr as i128);
            l.v22 = ((l.v30 as i64) as i128);
            let _ = ((l.v19.wrapping_add(3_i64)), (l.v31 as i64));
            let _ = ((l.v19.wrapping_add(2_i64)), (l.v22 as i64));
            let _ = ((l.v19.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = (l.v19, (l.v20 as i64));
            let _ = ((l.v19.wrapping_add(8_i64)), l.v17);
            let _ = sub_153ea10(&[(0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v17]) == 0_i64) { 46 } else { 51 });
        }
        46 => {
            let _ = sub_153bc10(&[0_i64]);
            return Some(if ((l.a1.wrapping_add(2045_i64)) == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(63);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(30);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if ((l.a1.wrapping_add(2045_i64)) == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(63);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(30);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(38);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_98c4b0(&[0_i64]);
            return Some(if ((l.a1.wrapping_add(2045_i64)) != 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(30);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(6_i64))]) == 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_1cf6440(&[({ let _ = (0_i64, [(l.a1.wrapping_add(6_i64))]); 0_i64 })]);
            return Some(65);
        }
        65 => {
            l.v8 = (1_i64 as i8);
            return Some(if (((l.a1.wrapping_add(2044_i64)) != 0_i64) && (_InterlockedDecrement64(&[(l.a1.wrapping_add(7_i64))]) == 0_i64)) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_9008c0(&[({ let _ = (0_i64, [(l.a1.wrapping_add(7_i64))]); 0_i64 })]);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.a1.wrapping_add(2043_i64)), (l.v8 as i64));
            l._ret = ((if ((l.v7 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return None;
        }
        69 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x98c020 | size=1165B | source=crates/kr-assets/src/manager.rs:439
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_98c020(mut a1: i64, mut a2: i64) -> bool {
    let mut l = Locals98C020 {
        a1,
        a2,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: false,
        v14: 0_i64,
        v15: 0_i8,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v27: 0_i64,
        v28: 0_i128,
        v3: 0_i128,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i128,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v5: 0_i128,
        v6: 0_i128,
        v7: 0_i32,
        v8: 0_i8,
        v9: 0_i64,
        _ret: false,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_98c020_part0(&mut l, _pc),
            1 => sub_98c020_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
