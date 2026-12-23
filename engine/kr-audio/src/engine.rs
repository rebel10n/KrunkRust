// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/engine.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x9a5d50 | size=11963B | source=crates/kr-audio/src/engine.rs:173
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9a5d50(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
    let mut dest: i64 = 0_i64;
    let mut i: i64 = 0_i64;
    let mut memptr: i64 = 0_i64;
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut s1: i64 = 0_i64;
    let mut si128: i128 = 0_i128;
    let mut src: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v106: i64 = 0_i64;
    let mut v107: i64 = 0_i64;
    let mut v108: i128 = 0_i128;
    let mut v109: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v110: i128 = 0_i128;
    let mut v111: i128 = 0_i128;
    let mut v112: i128 = 0_i128;
    let mut v113: i128 = 0_i128;
    let mut v114: i64 = 0_i64;
    let mut v115: u32 = 0_u32;
    let mut v116: u32 = 0_u32;
    let mut v117: u32 = 0_u32;
    let mut v118: i32 = 0_i32;
    let mut v119: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v120: u32 = 0_u32;
    let mut v121: i64 = 0_i64;
    let mut v122: i8 = 0_i8;
    let mut v123: i128 = 0_i128;
    let mut v124: i128 = 0_i128;
    let mut v126: i64 = 0_i64;
    let mut v127: i64 = 0_i64;
    let mut v128: i64 = 0_i64;
    let mut v129: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v130: u64 = 0_u64;
    let mut v131: u64 = 0_u64;
    let mut v132: i64 = 0_i64;
    let mut v133: i64 = 0_i64;
    let mut v134: i128 = 0_i128;
    let mut v135: i128 = 0_i128;
    let mut v136: i64 = 0_i64;
    let mut v137: i128 = 0_i128;
    let mut v138: i64 = 0_i64;
    let mut v139: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v140: i128 = 0_i128;
    let mut v142: i64 = 0_i64;
    let mut v143: i64 = 0_i64;
    let mut v144: i32 = 0_i32;
    let mut v145: u32 = 0_u32;
    let mut v146: i64 = 0_i64;
    let mut v147: i64 = 0_i64;
    let mut v150: u64 = 0_u64;
    let mut v151: u64 = 0_u64;
    let mut v152: i64 = 0_i64;
    let mut v153: i64 = 0_i64;
    let mut v154: i64 = 0_i64;
    let mut v155: i64 = 0_i64;
    let mut v156: bool = false;
    let mut v157: i64 = 0_i64;
    let mut v158: u64 = 0_u64;
    let mut v159: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v160: i64 = 0_i64;
    let mut v161: i64 = 0_i64;
    let mut v162: i64 = 0_i64;
    let mut v163: i64 = 0_i64;
    let mut v164: i64 = 0_i64;
    let mut v165: i64 = 0_i64;
    let mut v166: i64 = 0_i64;
    let mut v167: i64 = 0_i64;
    let mut v168: i128 = 0_i128;
    let mut v169: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v170: u64 = 0_u64;
    let mut v171: i64 = 0_i64;
    let mut v172: i64 = 0_i64;
    let mut v173: i64 = 0_i64;
    let mut v174: i8 = 0_i8;
    let mut v175: i64 = 0_i64;
    let mut v176: i64 = 0_i64;
    let mut v177: i64 = 0_i64;
    let mut v178: i64 = 0_i64;
    let mut v179: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v180: i64 = 0_i64;
    let mut v181: i128 = 0_i128;
    let mut v182: i128 = 0_i128;
    let mut v183: u64 = 0_u64;
    let mut v184: i64 = 0_i64;
    let mut v185: i128 = 0_i128;
    let mut v186: i128 = 0_i128;
    let mut v187: u64 = 0_u64;
    let mut v188: i64 = 0_i64;
    let mut v189: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v190: i64 = 0_i64;
    let mut v191: i8 = 0_i8;
    let mut v192: i64 = 0_i64;
    let mut v193: i64 = 0_i64;
    let mut v194: i64 = 0_i64;
    let mut v195: i64 = 0_i64;
    let mut v196: i64 = 0_i64;
    let mut v197: i64 = 0_i64;
    let mut v198: u32 = 0_u32;
    let mut v199: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v200: i64 = 0_i64;
    let mut v201: i64 = 0_i64;
    let mut v202: i8 = 0_i8;
    let mut v203: u32 = 0_u32;
    let mut v204: u32 = 0_u32;
    let mut v205: i64 = 0_i64;
    let mut v206: i8 = 0_i8;
    let mut v207: u32 = 0_u32;
    let mut v208: u32 = 0_u32;
    let mut v209: u32 = 0_u32;
    let mut v21: i64 = 0_i64;
    let mut v210: u32 = 0_u32;
    let mut v211: i64 = 0_i64;
    let mut v212: i64 = 0_i64;
    let mut v213: i64 = 0_i64;
    let mut v214: i8 = 0_i8;
    let mut v215: i32 = 0_i32;
    let mut v216: i64 = 0_i64;
    let mut v217: u64 = 0_u64;
    let mut v218: i64 = 0_i64;
    let mut v219: u32 = 0_u32;
    let mut v22: i64 = 0_i64;
    let mut v220: i64 = 0_i64;
    let mut v221: u32 = 0_u32;
    let mut v222: u32 = 0_u32;
    let mut v223: i64 = 0_i64;
    let mut v224: u64 = 0_u64;
    let mut v225: u64 = 0_u64;
    let mut v226: i8 = 0_i8;
    let mut v227: u32 = 0_u32;
    let mut v228: u32 = 0_u32;
    let mut v229: u32 = 0_u32;
    let mut v23: i32 = 0_i32;
    let mut v230: u32 = 0_u32;
    let mut v231: i32 = 0_i32;
    let mut v232: i64 = 0_i64;
    let mut v233: u64 = 0_u64;
    let mut v234: i64 = 0_i64;
    let mut v235: i64 = 0_i64;
    let mut v236: i64 = 0_i64;
    let mut v237: i64 = 0_i64;
    let mut v238: i64 = 0_i64;
    let mut v239: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v240: i64 = 0_i64;
    let mut v241: i64 = 0_i64;
    let mut v242: i64 = 0_i64;
    let mut v243: i64 = 0_i64;
    let mut v244: i32 = 0_i32;
    let mut v245: i64 = 0_i64;
    let mut v246: i64 = 0_i64;
    let mut v247: i64 = 0_i64;
    let mut v248: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v250: i64 = 0_i64;
    let mut v251: i64 = 0_i64;
    let mut v252: u32 = 0_u32;
    let mut v253: u32 = 0_u32;
    let mut v254: u32 = 0_u32;
    let mut v255: i64 = 0_i64;
    let mut v256: i64 = 0_i64;
    let mut v257: i64 = 0_i64;
    let mut v258: i64 = 0_i64;
    let mut v259: u32 = 0_u32;
    let mut v26: i64 = 0_i64;
    let mut v260: i8 = 0_i8;
    let mut v261: u32 = 0_u32;
    let mut v262: u32 = 0_u32;
    let mut v263: u32 = 0_u32;
    let mut v264: u32 = 0_u32;
    let mut v265: u32 = 0_u32;
    let mut v266: u32 = 0_u32;
    let mut v267: i32 = 0_i32;
    let mut v268: u64 = 0_u64;
    let mut v269: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v270: i128 = 0_i128;
    let mut v271: i128 = 0_i128;
    let mut v272: u64 = 0_u64;
    let mut v273: i64 = 0_i64;
    let mut v274: i128 = 0_i128;
    let mut v275: i128 = 0_i128;
    let mut v276: u32 = 0_u32;
    let mut v277: u32 = 0_u32;
    let mut v278: i64 = 0_i64;
    let mut v279: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v280: i64 = 0_i64;
    let mut v281: i64 = 0_i64;
    let mut v282: u64 = 0_u64;
    let mut v283: i64 = 0_i64;
    let mut v284: i128 = 0_i128;
    let mut v285: i128 = 0_i128;
    let mut v286: u64 = 0_u64;
    let mut v287: i64 = 0_i64;
    let mut v288: i128 = 0_i128;
    let mut v289: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v290: u32 = 0_u32;
    let mut v291: i64 = 0_i64;
    let mut v292: i128 = 0_i128;
    let mut v293: i128 = 0_i128;
    let mut v294: u64 = 0_u64;
    let mut v295: i64 = 0_i64;
    let mut v296: i64 = 0_i64;
    let mut v297: i64 = 0_i64;
    let mut v298: i64 = 0_i64;
    let mut v299: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v300: u32 = 0_u32;
    let mut v301: i64 = 0_i64;
    let mut v302: u64 = 0_u64;
    let mut v304: i64 = 0_i64;
    let mut v305: i64 = 0_i64;
    let mut v306: i128 = 0_i128;
    let mut v307: i128 = 0_i128;
    let mut v309: u64 = 0_u64;
    let mut v31: i64 = 0_i64;
    let mut v310: i128 = 0_i128;
    let mut v312: i64 = 0_i64;
    let mut v313: u8 = 0_u8;
    let mut v314: i8 = 0_i8;
    let mut v315: f64 = 0.0_f64;
    let mut v316: u64 = 0_u64;
    let mut v317: i32 = 0_i32;
    let mut v318: i64 = 0_i64;
    let mut v319: f64 = 0.0_f64;
    let mut v32: i8 = 0_i8;
    let mut v320: u64 = 0_u64;
    let mut v321: i64 = 0_i64;
    let mut v322: u64 = 0_u64;
    let mut v323: i64 = 0_i64;
    let mut v324: u64 = 0_u64;
    let mut v325: i64 = 0_i64;
    let mut v326: i64 = 0_i64;
    let mut v328: i64 = 0_i64;
    let mut v329: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v331: i64 = 0_i64;
    let mut v332: i128 = 0_i128;
    let mut v334: i128 = 0_i128;
    let mut v335: i128 = 0_i128;
    let mut v338: i64 = 0_i64;
    let mut v339: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v340: i64 = 0_i64;
    let mut v341: i128 = 0_i128;
    let mut v342: i128 = 0_i128;
    let mut v343: u64 = 0_u64;
    let mut v344: i128 = 0_i128;
    let mut v345: i64 = 0_i64;
    let mut v346: i64 = 0_i64;
    let mut v349: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v350: i64 = 0_i64;
    let mut v351: i64 = 0_i64;
    let mut v352: i64 = 0_i64;
    let mut v353: i64 = 0_i64;
    let mut v354: i64 = 0_i64;
    let mut v355: i64 = 0_i64;
    let mut v356: i64 = 0_i64;
    let mut v357: u64 = 0_u64;
    let mut v358: i64 = 0_i64;
    let mut v359: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v360: i64 = 0_i64;
    let mut v362: i64 = 0_i64;
    let mut v364: i64 = 0_i64;
    let mut v365: i8 = 0_i8;
    let mut v366: i64 = 0_i64;
    let mut v367: i64 = 0_i64;
    let mut v368: i128 = 0_i128;
    let mut v369: i64 = 0_i64;
    let mut v37: u32 = 0_u32;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: bool = false;
    let mut v43: i64 = 0_i64;
    let mut v44: u32 = 0_u32;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i8 = 0_i8;
    let mut v5: bool = false;
    let mut v50: u32 = 0_u32;
    let mut v51: u32 = 0_u32;
    let mut v52: i64 = 0_i64;
    let mut v53: i8 = 0_i8;
    let mut v54: u32 = 0_u32;
    let mut v55: u32 = 0_u32;
    let mut v56: u32 = 0_u32;
    let mut v57: u32 = 0_u32;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i64 = 0_i64;
    let mut v64: u64 = 0_u64;
    let mut v65: i64 = 0_i64;
    let mut v66: u32 = 0_u32;
    let mut v67: i64 = 0_i64;
    let mut v68: u32 = 0_u32;
    let mut v69: u32 = 0_u32;
    let mut v7: u64 = 0_u64;
    let mut v70: i64 = 0_i64;
    let mut v71: u64 = 0_u64;
    let mut v72: u64 = 0_u64;
    let mut v73: i8 = 0_i8;
    let mut v74: u32 = 0_u32;
    let mut v75: u32 = 0_u32;
    let mut v76: u32 = 0_u32;
    let mut v77: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v80: u32 = 0_u32;
    let mut v81: u32 = 0_u32;
    let mut v82: u32 = 0_u32;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v88: i128 = 0_i128;
    let mut v89: i64 = 0_i64;
    let mut v9: i8 = 0_i8;
    let mut v90: u64 = 0_u64;
    let mut v91: u32 = 0_u32;
    let mut v92: u32 = 0_u32;
    let mut v93: u32 = 0_u32;
    let mut v94: i8 = 0_i8;
    let mut v95: i64 = 0_i64;
    let mut v96: u64 = 0_u64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
                // _BOOL8 v78;
                let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
                // _BOOL8 v249;
                // __m256i v348;
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                _pc = 1;
            }
            1 => {
                // case 0LL: /*0x9a6570*/ goto LABEL_99;
                // case 1LL: /*0x9a6570*/ LABEL_128:
                let _ = (0_i64, (0_i64.wrapping_shr((0_i64 as u32))));
                break 'cfg;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                break 'cfg;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = ((((v340.wrapping_add(1_i64)) as u8) as i64), ({ let _ = 0_i64; 0_i64 }));
                _pc = 6;
            }
            6 => {
                let _ = ((((v340.wrapping_add(1_i64)) as u8) as i64), 0_i64);
                v70 = ((if (((v64 as i64) ^ (v71 as i64)) >= 64_i64) { 1_i64 } else { 0_i64 }) | 0_i64);
                let _ = (0_i64, (0_i64.wrapping_shr((0_i64 as u32))));
                _pc = 7;
            }
            7 => {
                // sched_yield(); /*0x9a68d0*/ if ( v66 >= 0xB ) /*0x9a68d6*/ goto LABEL_130; /*0x9a68d6*/ goto LABEL_129; /*0x9a68d6*/ }
                _pc = 8;
            }
            8 => {
                let _ = (0_i64, (0_i64.wrapping_shr((0_i64 as u32))));
                break 'cfg;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                // sched_yield(); /*0x9a6970*/ if ( v80 >= 0xB ) /*0x9a6976*/ continue; /*0x9a6976*/ }
                // else
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=850 | chunks=22
#[allow(dead_code)]
struct Locals9A2FC0 {
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    dest: i64,
    i: i64,
    j: u64,
    k: i64,
    m: i64,
    m128i_i64: i64,
    s1: i32,
    s1a: u32,
    s1b: f32,
    s1c: u32,
    s1d: i64,
    s1e: f64,
    s1f: i64,
    s1g: u32,
    s1h: i64,
    s1i: u32,
    s1j: i32,
    si128: i128,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: u64,
    v105: i128,
    v107: i64,
    v108: i32,
    v109: f32,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i8,
    v116: u32,
    v117: u64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i128,
    v122: i128,
    v123: i64,
    v124: u64,
    v125: i128,
    v127: i32,
    v128: i64,
    v129: i32,
    v13: i64,
    v130: i64,
    v131: u64,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: i64,
    v137: u32,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i32,
    v147: i64,
    v148: u64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u32,
    v155: i8,
    v156: u64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: i128,
    v161: i128,
    v162: i64,
    v163: u64,
    v164: i128,
    v166: i64,
    v167: i32,
    v168: u32,
    v169: i64,
    v17: u32,
    v170: u64,
    v172: i64,
    v173: i64,
    v174: i128,
    v175: i128,
    v176: i64,
    v177: u64,
    v178: i128,
    v18: u64,
    v180: i64,
    v181: u32,
    v182: u64,
    v184: i64,
    v185: i64,
    v186: i128,
    v187: i128,
    v188: i64,
    v189: u64,
    v190: i128,
    v192: i32,
    v193: u32,
    v194: u32,
    v195: u64,
    v197: i64,
    v198: i64,
    v199: i128,
    v20: i64,
    v200: i128,
    v202: u64,
    v203: i128,
    v204: i128,
    v207: i64,
    v208: u32,
    v209: u64,
    v21: i64,
    v211: i64,
    v212: i64,
    v213: i128,
    v214: i128,
    v215: i64,
    v216: u64,
    v217: i128,
    v219: i64,
    v22: i128,
    v220: u32,
    v221: u64,
    v223: i64,
    v224: i64,
    v225: i128,
    v226: i128,
    v227: i64,
    v228: u64,
    v229: i128,
    v23: i128,
    v231: i32,
    v232: u64,
    v233: i64,
    v234: i64,
    v235: i32,
    v236: i64,
    v237: i8,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: u64,
    v242: i64,
    v243: i64,
    v244: i128,
    v245: i128,
    v246: i64,
    v247: i128,
    v248: i64,
    v249: u64,
    v25: u64,
    v250: i128,
    v252: i64,
    v253: u64,
    v254: i64,
    v255: i64,
    v256: i32,
    v257: i32,
    v258: bool,
    v259: u64,
    v26: i128,
    v260: u64,
    v261: i64,
    v262: u64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: u64,
    v267: i128,
    v268: i128,
    v269: i128,
    v270: u64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v276: u64,
    v277: i64,
    v278: u64,
    v279: i128,
    v28: i64,
    v280: i128,
    v281: i128,
    v282: u64,
    v283: i64,
    v284: u64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i32,
    v290: u64,
    v291: i128,
    v292: i128,
    v293: f64,
    v294: u64,
    v295: i128,
    v296: u64,
    v297: i128,
    v298: i128,
    v299: i128,
    v30: u32,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i8,
    v306: i8,
    v307: u64,
    v308: i128,
    v309: i128,
    v31: u64,
    v310: i128,
    v311: u64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: u64,
    v320: u64,
    v321: u64,
    v322: i64,
    v323: i64,
    v324: u64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i128,
    v331: i64,
    v333: u64,
    v334: i64,
    v335: i64,
    v336: i128,
    v337: i128,
    v338: bool,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i32,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i128,
    v350: i64,
    v351: i64,
    v352: i32,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: bool,
    v359: i64,
    v36: i128,
    v360: i64,
    v361: i64,
    v363: i8,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i128,
    v372: i64,
    v373: u64,
    v374: i32,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i32,
    v379: i8,
    v38: u64,
    v380: i8,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: u64,
    v387: i64,
    v388: i64,
    v389: u64,
    v39: i128,
    v390: i128,
    v391: i128,
    v392: i64,
    v394: u64,
    v395: i128,
    v397: i64,
    v398: i64,
    v399: u64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i8,
    v406: i64,
    v407: i32,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: bool,
    v412: i64,
    v414: i64,
    v415: u64,
    v416: i32,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i32,
    v420: bool,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: u64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: u32,
    v430: i64,
    v431: i64,
    v432: u64,
    v434: bool,
    v435: bool,
    v436: bool,
    v437: i64,
    v438: i32,
    v439: i64,
    v44: u64,
    v440: i64,
    v441: i64,
    v442: i32,
    v443: i64,
    v444: i32,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i128,
    v463: i128,
    v464: i64,
    v465: i32,
    v466: u32,
    v467: u32,
    v468: i128,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: u64,
    v472: i64,
    v474: i128,
    v475: i128,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i64,
    v51: u64,
    v52: i128,
    v54: i64,
    v55: i32,
    v56: u32,
    v57: u64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i128,
    v63: i64,
    v64: u64,
    v65: i128,
    v67: i32,
    v68: u32,
    v69: u64,
    v7: i32,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: u64,
    v77: i128,
    v79: i64,
    v8: i64,
    v80: u8,
    v81: i128,
    v82: u32,
    v83: i64,
    v84: u64,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i128,
    v90: i64,
    v91: u64,
    v92: i128,
    v94: i64,
    v95: i32,
    v96: u32,
    v97: u64,
    v99: i64,
}

// split-helper 1/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part0(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let log10f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_199813 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i desta;
            l.v7 = (l.a2 as i32);
            l.v8 = 10_i64;
            return Some(if (l.a2 >= 2_i64) { 1 } else { 2 });
        }
        1 => {
            l.v8 = (l.a2.wrapping_sub(2_i64));
            return Some(2);
        }
        2 => {
            return Some(match l.v8 {
                0_i64 => 4, /* unrecovered variant at 0x9a2fc0 */
                1_i64 => 6, /* unrecovered variant at 0x9a2fc0 */
                2_i64 => 14, /* unrecovered variant at 0x9a2fc0 */
                3_i64 => 43, /* unrecovered variant at 0x9a2fc0 */
                4_i64 => 45, /* unrecovered variant at 0x9a2fc0 */
                5_i64 => 47, /* unrecovered variant at 0x9a2fc0 */
                6_i64 => 325, /* unrecovered variant at 0x9a2fc0 */
                7_i64 => 346, /* unrecovered variant at 0x9a2fc0 */
                8_i64 => 379, /* unrecovered variant at 0x9a2fc0 */
                9_i64 => 417, /* unrecovered variant at 0x9a2fc0 */
                10_i64 => 436, /* unrecovered variant at 0x9a2fc0 */
                11_i64 => 524, /* unrecovered variant at 0x9a2fc0 */
                12_i64 => 548, /* unrecovered variant at 0x9a2fc0 */
                13_i64 => 572, /* unrecovered variant at 0x9a2fc0 */
                14_i64 => 599, /* unrecovered variant at 0x9a2fc0 */
                15_i64 => 625, /* unrecovered variant at 0x9a2fc0 */
                16_i64 => 652, /* unrecovered variant at 0x9a2fc0 */
                17_i64 => 676, /* unrecovered variant at 0x9a2fc0 */
                18_i64 => 700, /* unrecovered variant at 0x9a2fc0 */
                19_i64 => 726, /* unrecovered variant at 0x9a2fc0 */
                20_i64 => 750, /* unrecovered variant at 0x9a2fc0 */
                21_i64 => 770, /* unrecovered variant at 0x9a2fc0 */
                22_i64 => 803, /* unrecovered variant at 0x9a2fc0 */
                23_i64 => 818, /* unrecovered variant at 0x9a2fc0 */
                24_i64 => 841, /* unrecovered variant at 0x9a2fc0 */
                _ => 849, /* unrecovered default arm at 0x9a2fc0 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(844);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = ((l.dest.wrapping_add(365_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.a2.wrapping_add(4_i64))])]));
            l.v81 = (0_i64 as i128);
            return Some(if ((l.dest.wrapping_add(1537_i64)) != 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(21);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if (0_i64 != 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(19);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(37);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v80 = ((l.a2.wrapping_add(4_i64)) as u8);
            let _ = ((l.dest.wrapping_add(1537_i64)), (l.v80 as i64));
            l.v81 = (0_i64 as i128);
            return Some(if ((l.v80 as i64) != 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(21);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (0_i64 != 0_i64) { 18 } else { 36 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = sub_199813(&[0_i64]);
            l.v81 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 20 } else { 35 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v108 = (_mm_cvtsi128_si32(&[(l.v81 as i64)]) as i32);
            return Some(if ((((l.v108 as i64) < 0_i64) || ((((l.v108 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)) >= 2130706432_i64)) && (((l.v108 as i64).wrapping_sub(1_i64)) >= 8388607_i64)) { 22 } else { 26 });
        }
        22 => {
            l.v109 = (((-60.0_f64).to_bits() as i64) as f32);
            return Some(if (l.dest == 2_i64) { 23 } else { 25 });
        }
        23 => {
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(30);
        }
        26 => {
            l.v109 = (fmaxf(&[(log10f(&[0_i64]).wrapping_mul(((20.0_f64).to_bits() as i64))), ((-60.0_f64).to_bits() as i64)]) as f32);
            return Some(if (l.dest == 2_i64) { 27 } else { 29 });
        }
        27 => {
            return None;
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v16 = ((l.dest.wrapping_add(896_i64)) as u64);
            return Some(if ((l.v16 as i64) < 3_i64) { 31 } else { 33 });
        }
        31 => {
            l.v110 = (l.dest.wrapping_add(111_i64));
            l.v111 = ((l.v16 as i64).wrapping_shl((7_i64 as u32)));
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(192_i64)))), (l.dest.wrapping_add(134_i64)));
            l.v112 = (_mm_loadu_si128(&[(l.dest.wrapping_add(63_i64))]) as i128);
            l.v113 = (_mm_loadu_si128(&[(l.dest.wrapping_add(64_i64))]) as i128);
            l.v114 = (_mm_loadu_si128(&[(l.dest.wrapping_add(65_i64))]) as i128);
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(176_i64)))), (l.dest.wrapping_add(66_i64)));
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(160_i64)))), (l.v114 as i64));
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(144_i64)))), (l.v113 as i64));
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(128_i64)))), (l.v112 as i64));
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(200_i64)))), 7_i64);
            let _ = ((l.v110.wrapping_add((l.v111.wrapping_add(204_i64)))), (l.v109 as i64));
            l.v115 = ((l.v110.wrapping_add(512_i64)) as i8);
            let _ = ((l.v110.wrapping_add(512_i64)), ((l.v16 as i64).wrapping_add(4_i64)));
            let _ = ((l.dest.wrapping_add(896_i64)), ((l.v115 as i64) & 3_i64));
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(35);
        }
        35 => {
            return Some(41);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if (0_i64 != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(21);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part1(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af0d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v81 = (_mm_cvtsi32_si128(&[(l.dest.wrapping_add(365_i64))]) as i128);
            return Some(21);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.s1i = ((l.a2.wrapping_add(12_i64)) as u32);
            l.v440 = (l.a2.wrapping_add(4_i64));
            let _ = sub_9af0d0(&[0_i64]);
            let _ = ((l.dest.wrapping_add(1500_i64)), l.v440);
            let _ = ((l.dest.wrapping_add(377_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.s1i as i64)])]));
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = (l.s1h, (l.a2.wrapping_add(4_i64)));
            l.v439 = (l.a2.wrapping_add(20_i64));
            let _ = sub_9af0d0(&[0_i64]);
            let _ = ((l.dest.wrapping_add(1512_i64)), l.s1h);
            let _ = ((l.dest.wrapping_add(191_i64)), l.v439);
            return None;
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v137 = ((l.a2.wrapping_add(40_i64)) as u32);
            return Some(if ((l.a2.wrapping_add(8_i64)) != 1_i64) { 48 } else { 288 });
        }
        48 => {
            l.s1g = ((l.a2.wrapping_add(40_i64)) as u32);
            l.v238 = (l.a2.wrapping_add(24_i64));
            l.v5 = (l.a2.wrapping_add(32_i64));
            l.v239 = (l.a2.wrapping_add(16_i64));
            return Some(if ((l.dest.wrapping_add(171_i64)) != 0_i64) { 49 } else { 96 });
        }
        49 => {
            l.v460 = (l.a2.wrapping_add(24_i64));
            l.v240 = (sub_a15f70(&[({ let _ = (0_i64, [(l.dest.wrapping_add(172_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(173_i64))]); 0_i64 }), 0_i64, 0_i64]) as u64);
            let _ = (0_i64, ((l.v240 as i64).wrapping_shr((57_i64 as u32))));
            l.v242 = (l.dest.wrapping_add(168_i64));
            l.v243 = (l.dest.wrapping_add(169_i64));
            l.v244 = (_mm_cvtsi32_si128(&[((l.v240 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v245 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v244 as i64), (l.v244 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v246 = 0_i64;
            l.v247 = (-1_i64 as i128);
            l.v248 = 0_i64;
            return Some(50);
        }
        50 => {
            return Some(if true { 51 } else { 59 });
        }
        51 => {
            l.v249 = ((l.v243 & (l.v240 as i64)) as u64);
            l.v250 = (_mm_loadu_si128(&[(l.v242.wrapping_add((l.v249 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v250 as i64), (l.v245 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(59);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v250 as i64), (l.v247 as i64)])]));
            l.v238 = l.v460;
            return Some(if (0_i64 != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(97);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v240 = ((l.v246.wrapping_add(((l.v249 as i64).wrapping_add(16_i64)))) as u64);
            l.v246 = (l.v246 as i64).wrapping_add(16_i64);
            return Some(50);
        }
        59 => {
            l.v437 = (l.v249 as i64);
            l.v456 = l.v239;
            l.v463 = ((l.v245 as i64) as i128);
            let _ = (((l.v462 as i64).wrapping_add(0_i64)), l.v246);
            l.v464 = l.v243;
            l.v468 = ((l.v250 as i64) as i128);
            return Some(60);
        }
        60 => {
            return Some(if true { 61 } else { 70 });
        }
        61 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v243 & ((l.v249 as i64).wrapping_add(0_i64))).wrapping_neg()));
            return Some(if (l.v5 == (l.v242.wrapping_add(((416_i64.wrapping_mul(0_i64)).wrapping_sub(400_i64))))) { 62 } else { 66 });
        }
        62 => {
            l.v252 = (l.v242.wrapping_add((416_i64.wrapping_mul(0_i64))));
            l.v253 = (l.v5 as u64);
            l.v254 = l.v5;
            l.v255 = l.v248;
            l.v256 = (({ let _ = (0_i64, [0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v252.wrapping_sub(408_i64))]); 0_i64 }), 0_i64]); 0_i64 }) as i32);
            l.v248 = l.v255;
            l.v5 = l.v254;
            return Some(if ((l.v256 as i64) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(70);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v257 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v257 = ((((((l.v257 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v258 = ((if ((l.v257 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v257 as i64));
            l.v249 = (l.v437 as u64);
            l.v239 = l.v456;
            l.v245 = (_mm_load_si128(&[(l.v463 as i64)]) as i128);
            l.v246 = ((l.v462 as i64).wrapping_add(0_i64));
            l.v247 = (-1_i64 as i128);
            l.v243 = l.v464;
            l.v250 = (_mm_load_si128(&[(l.v468 as i64)]) as i128);
            return Some(if ((l.v258 as i64) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(55);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(60);
        }
        70 => {
            l.v319 = ((l.v252.wrapping_sub(392_i64)) as u64);
            l.v338 = ((if ((l.v319 as i64) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v320 = (((l.v319 as i64).wrapping_sub(2_i64)) as u64);
            l.v321 = (2_i64 as u64);
            return Some(if (!((l.v338 as i64) != 0_i64)) { 71 } else { 72 });
        }
        71 => {
            l.v321 = ((l.v320 as i64) as u64);
            return Some(72);
        }
        72 => {
            return Some(if ((l.v321 as i64) < 2_i64) { 73 } else { 78 });
        }
        73 => {
            l.v322 = (l.v252.wrapping_sub(368_i64));
            l.v137 = ((l.s1g as i64) as u32);
            return Some(if (l.v322 == (l.v252.wrapping_sub(384_i64))) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_44f42a(&[(0_i64.wrapping_sub(384_i64))]);
            return Some(75);
        }
        75 => {
            let _ = (((l.v252.wrapping_sub(376_i64)).wrapping_add((4_i64.wrapping_mul(l.v322)))), (l.s1g as i64));
            let _ = ((l.v252.wrapping_sub(368_i64)), (l.v322.wrapping_add(1_i64)));
            l.v141 = 2_i64;
            return Some(76);
        }
        76 => {
            l.v343 = l.v460;
            return Some(90);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v137 = ((l.s1g as i64) as u32);
            return Some(if ((l.v321 as i64) != 2_i64) { 79 } else { 83 });
        }
        79 => {
            l.v344 = (l.dest.wrapping_add(152_i64));
            return Some(if (l.v344 == (l.dest.wrapping_add(150_i64))) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part2(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_199720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1bc1030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9a8ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(1200_i64))]);
            return Some(81);
        }
        81 => {
            l.v345 = (l.dest.wrapping_add(151_i64));
            let _ = ((l.v345.wrapping_add((8_i64.wrapping_mul(l.v344)))), 1_i64);
            let _ = ((l.v345.wrapping_add(((8_i64.wrapping_mul(l.v344)).wrapping_add(4_i64)))), (l.s1g as i64));
            let _ = ((l.dest.wrapping_add(152_i64)), (l.v344.wrapping_add(1_i64)));
            l.v141 = 4_i64;
            return Some(76);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v339 = (l.dest.wrapping_add(152_i64));
            return Some(if (l.v339 == (l.dest.wrapping_add(150_i64))) { 84 } else { 85 });
        }
        84 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(1200_i64))]);
            return Some(85);
        }
        85 => {
            l.v340 = (l.dest.wrapping_add(151_i64));
            let _ = ((l.v340.wrapping_add((8_i64.wrapping_mul(l.v339)))), 0_i64);
            let _ = ((l.v340.wrapping_add(((8_i64.wrapping_mul(l.v339)).wrapping_add(4_i64)))), (l.s1g as i64));
            let _ = ((l.dest.wrapping_add(152_i64)), (l.v339.wrapping_add(1_i64)));
            l.v341 = ((l.v252.wrapping_sub(8_i64)) as i32);
            l.v342 = _InterlockedIncrement64(&[(l.v252.wrapping_sub(24_i64))]);
            return Some(if (!((((if (l.v342 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (if (1_i64).overflowing_add(l.v339).1 { 1_i64 } else { 0_i64 })) | (if (l.v342 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 86 } else { 94 });
        }
        86 => {
            l.v343 = l.v460;
            l.v437 = (((((l.v437 as i64) >> 32) << 32) | (((l.v341 as i64) as u32) as i64)));
            return Some(if ((l.v252.wrapping_sub(48_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = (((l.v468 as i64).wrapping_add(0_i64)), (l.v252.wrapping_sub(40_i64)));
            l.v5 = (l.v252.wrapping_sub(32_i64));
            let _ = (((l.v462 as i64).wrapping_add(0_i64)), 1_i64);
            return Some(89);
        }
        88 => {
            let _ = (((l.v462 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(89);
        }
        89 => {
            l.v141 = (l.v252.wrapping_sub(392_i64));
            l.v464 = (l.v252.wrapping_sub(24_i64));
            let _ = (((l.v463 as i64).wrapping_add(0_i64)), (l.v252.wrapping_sub(16_i64)));
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v252.wrapping_sub(384_i64))]); 0_i64 }), 0_i64]);
            return Some(90);
        }
        90 => {
            return Some(if (l.v456 != 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = free(&[0_i64]);
            return Some(92);
        }
        92 => {
            return Some(291);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = BUG(&[]);
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
            l.v313 = malloc(&[0_i64]);
            return Some(if (l.v313 == 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(99);
        }
        99 => {
            let _ = (l.v313, (l.s1g as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v313);
            let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = sub_9a8ed0(&[0_i64, (0_i64.wrapping_add(1344_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v477.wrapping_add(0_i64)) != -1_i64) { 100 } else { 110 });
        }
        100 => {
            l.v317 = ((l.v477.wrapping_add(0_i64)).wrapping_sub(2_i64));
            l.v318 = (0_i64.wrapping_add(2_i64));
            return Some(if ((l.v477.wrapping_add(0_i64)) >= (0_i64.wrapping_add(2_i64))) { 101 } else { 102 });
        }
        101 => {
            l.v318 = ((l.v477.wrapping_add(0_i64)).wrapping_sub(2_i64));
            return Some(102);
        }
        102 => {
            return Some(if (l.v318 == (0_i64.wrapping_add(2_i64))) { 103 } else { 106 });
        }
        103 => {
            l.v346 = l.v478;
            return Some(if (_InterlockedDecrement64(&[l.v478]) == 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = sub_1bc1030(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(105);
        }
        105 => {
            return Some(109);
        }
        106 => {
            return Some(if ((l.v318 <= 1_i64) && ((l.v477.wrapping_add(1_i64)) != 0_i64)) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v347 = (l.dest.wrapping_add(124_i64));
            l.v348 = (l.dest.wrapping_add(125_i64));
            l.v437 = l.v348;
            let _ = (((l.v463 as i64).wrapping_add(0_i64)), l.v347);
            return Some(if (l.v347 != 0_i64) { 111 } else { 121 });
        }
        111 => {
            return Some(if (l.v347 == 1_i64) { 112 } else { 117 });
        }
        112 => {
            return Some(if (_InterlockedIncrement64(&[(l.v348.wrapping_add(48_i64))]) > 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(126);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = sub_220520(&[]);
            return Some(117);
        }
        117 => {
            l.v356 = _InterlockedIncrement64(&[(l.v348.wrapping_add(14_i64))]);
            return Some(if ((((if (l.v356 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v347, 1_i64])) | (if (l.v356 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(116);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part3(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153bc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153ed90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(125);
        }
        121 => {
            return Some(if (_InterlockedIncrement64(&[(l.v348.wrapping_add(64_i64))]) <= 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(116);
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
            l.v6 = l.v5;
            l.v349 = l.v238;
            return Some(if (l.v5 < 7_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(137);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(if ((bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) && ((l.v5 == 0_i64) || (l.v238 != 3400000511170344040_i64))) { 130 } else { 154 });
        }
        130 => {
            l.v352 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v349 = (l.v238.wrapping_add(7_i64));
            return Some(if ((l.v352 as i64) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v349 = l.v238;
            return Some(132);
        }
        132 => {
            l.v6 = (l.v5.wrapping_sub(7_i64));
            return Some(if ((l.v352 as i64) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            l.v6 = l.v5;
            return Some(134);
        }
        134 => {
            return Some(if (l.v6 < 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v458 = l.v239;
            return Some(if (l.v6 != 0_i64) { 138 } else { 142 });
        }
        138 => {
            l.v350 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v350 == 0_i64) { 139 } else { 141 });
        }
        139 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(140);
        }
        140 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(141);
        }
        141 => {
            l.v351 = l.v350;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(143);
        }
        142 => {
            l.v351 = 1_i64;
            return Some(143);
        }
        143 => {
            l.v364 = sub_153ed90(&[]);
            return Some(if (_InterlockedIncrement64(&[(l.v364.wrapping_add(58_i64))]) == 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(145);
        }
        145 => {
            l.v365 = l.v364;
            l.v366 = _InterlockedIncrement64(&[l.v364]);
            return Some(if (!((((if (l.v366 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v363 as i64)) | (if (l.v366 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 146 } else { 152 });
        }
        146 => {
            l.v367 = malloc(&[0_i64]);
            return Some(if (l.v367 == 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(148);
        }
        148 => {
            let _ = (l.v367, ((l.v463 as i64).wrapping_add(0_i64)));
            let _ = ((l.v367.wrapping_add(1_i64)), l.v437);
            let _ = ((l.v367.wrapping_add(2_i64)), l.v6);
            let _ = ((l.v367.wrapping_add(3_i64)), l.v351);
            let _ = ((l.v367.wrapping_add(4_i64)), l.v6);
            let _ = ((l.v367.wrapping_add(5_i64)), l.v458);
            let _ = ((l.v367.wrapping_add(6_i64)), l.v238);
            let _ = ((l.v367.wrapping_add(7_i64)), l.v5);
            let _ = ((l.v367.wrapping_add(8_i64)), l.v365);
            let _ = sub_153ea10(&[(0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]);
            l.v141 = 2_i64;
            return Some(if (_InterlockedDecrement64(&[l.v365]) == 0_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = sub_153bc10(&[0_i64]);
            return Some(150);
        }
        150 => {
            l.v137 = ((l.s1g as i64) as u32);
            return Some(291);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(95);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(if (0_i64 != 2_i64) { 155 } else { 156 });
        }
        155 => {
            let _ = sub_1aa8c0(&[]);
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v357 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v357 == 0_i64) { 157 } else { 158 });
        }
        158 => {
            l.v358 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            l.v459 = l.v239;
            return Some(if (0_i64 == 1_i64) { 159 } else { 223 });
        }
        159 => {
            l.v359 = 0_i64;
            l.v360 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v360 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v358 as i64)) | (if (l.v360 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part4(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(95);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v361 = ((l.v359.wrapping_add(49_i64)).wrapping_add(0_i64));
            return Some(if (l.v361 != 0_i64) { 163 } else { 167 });
        }
        163 => {
            return Some(if (_InterlockedIncrement64(&[l.v361]) <= 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(95);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.si128 = (_mm_load_si128(&[(l.v359.wrapping_add(49_i64))]) as i128);
            return Some(168);
        }
        167 => {
            l.si128 = (0_i64 as i128);
            return Some(168);
        }
        168 => {
            l.v462 = ((l.si128 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v407 = (posix_memalign(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v408 = 0_i64;
            l.v409 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v407 as i64) == 0_i64) { 169 } else { 170 });
        }
        169 => {
            l.v408 = (0_i64.wrapping_add(0_i64));
            return Some(170);
        }
        170 => {
            return Some(if (l.v408 != 0_i64) { 171 } else { 221 });
        }
        171 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v409.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v408.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v409.wrapping_add(32_i64)), l.v359);
            let _ = ((l.v409.wrapping_add(40_i64)), l.v357);
            let _ = ((l.v409.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v409.wrapping_add(56_i64)), ((l.v463 as i64).wrapping_add(0_i64)));
            let _ = ((l.v409.wrapping_add(64_i64)), l.v437);
            let _ = ((l.v409.wrapping_add(72_i64)), l.v459);
            let _ = ((l.v409.wrapping_add(80_i64)), l.v238);
            let _ = ((l.v409.wrapping_add(88_i64)), l.v5);
            let _ = ((l.v409.wrapping_add(2072_i64)), 0_i64);
            let _ = ((l.v409.wrapping_add(2080_i64)), 0_i64);
            let _ = ((l.v409.wrapping_add(2096_i64)), 0_i64);
            let _ = ((l.v409.wrapping_add(2112_i64)), _mm_load_si128(&[(l.v462 as i64)]));
            let _ = ((l.v409.wrapping_add(24_i64)), ((l.v359.wrapping_add(33_i64)).wrapping_add(1_i64)));
            l.v410 = (((l.v359.wrapping_add(31_i64)).wrapping_add(0_i64)).wrapping_add((24_i64.wrapping_mul((l.v357 & ((l.v359.wrapping_add(33_i64)).wrapping_add(0_i64)))))));
            l.v5 = l.v408;
            return Some(if (_InterlockedCompareExchange(&[l.v410, 1_i64, 0_i64]) != 0_i64) { 172 } else { 176 });
        }
        172 => {
            let _ = sub_220730(&[0_i64]);
            l.v408 = l.v5;
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(178);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(181);
        }
        176 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 177 } else { 180 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v411 = (0_i64 != 0_i64);
            return Some(182);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v434 = (sub_220540(&[]) != 0_i64);
            l.v408 = l.v5;
            l.v411 = ((if (l.v434 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(182);
        }
        182 => {
            l.v412 = 9223372036854775807_i64;
            l.m128i_i64 = (l.v359.wrapping_add(32_i64));
            l.v414 = ((l.v359.wrapping_add(32_i64)).wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v410);
            l.v474 = ((((((l.v474 as i64) >> 8) << 8) | (((l.v411 as i64) as u8) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v359.wrapping_add(32_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v359.wrapping_add(32_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            return Some(if (((l.v359.wrapping_add(34_i64)).wrapping_add(0_i64)) != 0_i64) { 183 } else { 195 });
        }
        183 => {
            return Some(if ((!((l.v411 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 184 } else { 185 });
        }
        184 => {
            let _ = ((l.v410.wrapping_add(4_i64)), 1_i64);
            return Some(185);
        }
        185 => {
            return Some(if (_InterlockedExchange(&[l.v410, 0_i64]) == 2_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = syscall(&[0_i64, l.v410, 129_i64, 1_i64]);
            return Some(187);
        }
        187 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            l.v415 = ((_InterlockedExchangeAdd64(&[l.v5, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v415 as i64) == 1_i64) { 188 } else { 189 });
        }
        188 => {
            // (*(void (__fastcall **)(__int64))(*(_QWORD *)(v409 + 16) + 16LL))(a1: v409);
            return Some(193);
        }
        189 => {
            return Some(if ((l.v415 as i64) == 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v408 = l.v5;
            l.v427 = 0_i64;
            return Some(208);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v425 = (l.v408.wrapping_add(2_i64));
            let _ = ((l.v472.wrapping_add(0_i64)), (l.v409.wrapping_add((l.v425.wrapping_add(72_i64)))));
            return Some(if ((l.v472.wrapping_add(0_i64)) == l.v357) { 196 } else { 219 });
        }
        196 => {
            let _ = ((l.v477.wrapping_add(0_i64)), l.v408);
            l.v426 = (l.v410.wrapping_add(8_i64));
            return Some(if (l.v426 != l.v408) { 197 } else { 217 });
        }
        197 => {
            let _ = ((l.v409.wrapping_add(((l.v425.wrapping_add(56_i64)).wrapping_add(8_i64)))), l.v426);
            let _ = ((l.v409.wrapping_add(((l.v408.wrapping_add(2_i64)).wrapping_add(56_i64)))), 0_i64);
            return Some(if (l.v426 != 0_i64) { 198 } else { 199 });
        }
        198 => {
            let _ = ((l.v426.wrapping_add(((l.v426.wrapping_add(2_i64)).wrapping_add(56_i64)))), l.v408);
            return Some(199);
        }
        199 => {
            let _ = ((l.v410.wrapping_add(8_i64)), l.v408);
            return Some(if ((l.v410.wrapping_add(16_i64)) == 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part5(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724db = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2163d3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.v410.wrapping_add(16_i64)), l.v408);
            return Some(201);
        }
        201 => {
            let _ = _InterlockedIncrement64(&[l.m128i_i64]);
            let _ = _InterlockedIncrement64(&[l.v414]);
            return Some(if ((!((l.v411 as i64) != 0_i64)) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 202 } else { 205 });
        }
        202 => {
            l.v436 = (sub_220540(&[]) != 0_i64);
            l.v408 = l.v5;
            return Some(if (!((l.v436 as i64) != 0_i64)) { 203 } else { 204 });
        }
        203 => {
            let _ = ((l.v410.wrapping_add(4_i64)), 1_i64);
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if (_InterlockedExchange(&[l.v410, 0_i64]) == 2_i64) { 206 } else { 207 });
        }
        206 => {
            let _ = syscall(&[0_i64, l.v410, 129_i64, 1_i64]);
            l.v408 = l.v5;
            return Some(207);
        }
        207 => {
            l.v427 = l.v408;
            return Some(208);
        }
        208 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            l.v430 = ((l.v359.wrapping_add(48_i64)).wrapping_add(0_i64));
            return Some(if (l.v430 != 0_i64) { 209 } else { 210 });
        }
        209 => {
            let _ = ({ let _ = (0_i64.wrapping_add(((((((l.v359.wrapping_add(48_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            l.v408 = l.v5;
            return Some(210);
        }
        210 => {
            l.v137 = ((l.s1g as i64) as u32);
            return Some(if (l.v427 != 0_i64) { 211 } else { 213 });
        }
        211 => {
            let _ = sub_19d2530(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            return Some(212);
        }
        212 => {
            l.v408 = l.v5;
            return Some(213);
        }
        213 => {
            l.v141 = 2_i64;
            return Some(if (_InterlockedCompareExchange64(&[l.v408, 132_i64, 204_i64]) != 204_i64) { 214 } else { 215 });
        }
        214 => {
            // (*(void (**)(void))(*((_QWORD *)v408 + 2) + 32LL))();
            return Some(215);
        }
        215 => {
            return Some(291);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_2163d3(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            let _ = sub_1724db(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(223);
        }
        223 => {
            l.v368 = 0_i64;
            l.v369 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v369 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v358 as i64)) | (if (l.v369 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(95);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v370 = ((l.v368.wrapping_add(33_i64)).wrapping_add(0_i64));
            return Some(if (l.v370 != 0_i64) { 227 } else { 231 });
        }
        227 => {
            return Some(if (_InterlockedIncrement64(&[l.v370]) <= 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(95);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v371 = (_mm_load_si128(&[(l.v368.wrapping_add(33_i64))]) as i128);
            return Some(232);
        }
        231 => {
            l.v371 = (0_i64 as i128);
            return Some(232);
        }
        232 => {
            l.v462 = ((l.v371 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v416 = (posix_memalign(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v418 = 0_i64;
            l.v419 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v416 as i64) == 0_i64) { 233 } else { 234 });
        }
        233 => {
            l.v418 = (0_i64.wrapping_add(0_i64));
            return Some(234);
        }
        234 => {
            return Some(if (l.v418 == 0_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(222);
        }
        236 => {
            return Some(237);
        }
        237 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v419.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v418.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(32_i64)), l.v368);
            let _ = ((l.v419.wrapping_add(40_i64)), l.v357);
            let _ = ((l.v419.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(56_i64)), ((l.v463 as i64).wrapping_add(0_i64)));
            let _ = ((l.v419.wrapping_add(64_i64)), l.v437);
            let _ = ((l.v419.wrapping_add(72_i64)), l.v459);
            let _ = ((l.v419.wrapping_add(80_i64)), l.v238);
            let _ = ((l.v419.wrapping_add(88_i64)), l.v5);
            let _ = ((l.v419.wrapping_add(2072_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(2080_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(2096_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(2112_i64)), _mm_load_si128(&[(l.v462 as i64)]));
            let _ = ((l.v419.wrapping_add(24_i64)), ((l.v368.wrapping_add(22_i64)).wrapping_add(0_i64)));
            l.v410 = (((l.v368.wrapping_add(19_i64)).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul((l.v357 & ((l.v368.wrapping_add(21_i64)).wrapping_add(1_i64)))))));
            l.v5 = l.v418;
            return Some(if (_InterlockedCompareExchange(&[l.v410, 1_i64, 0_i64]) != 0_i64) { 238 } else { 242 });
        }
        238 => {
            let _ = sub_220730(&[0_i64]);
            l.v418 = l.v5;
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(244);
        }
        _ => None,
    }
}

// split-helper 7/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part6(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(247);
        }
        242 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 243 } else { 246 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v420 = (0_i64 != 0_i64);
            return Some(248);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v435 = (sub_220540(&[]) != 0_i64);
            l.v418 = l.v5;
            l.v420 = ((if (l.v435 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(248);
        }
        248 => {
            l.v421 = 9223372036854775807_i64;
            l.v422 = ((l.v368.wrapping_add(20_i64)).wrapping_add(1_i64));
            l.v423 = (l.v368.wrapping_add(21_i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v410);
            l.v474 = ((((((l.v474 as i64) >> 8) << 8) | (((l.v420 as i64) as u8) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v368.wrapping_add(20_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v368.wrapping_add(21_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            return Some(if (((l.v368.wrapping_add(22_i64)).wrapping_add(8_i64)) != 0_i64) { 249 } else { 263 });
        }
        249 => {
            return Some(if ((!((l.v420 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 250 } else { 251 });
        }
        250 => {
            let _ = ((l.v410.wrapping_add(4_i64)), 1_i64);
            return Some(251);
        }
        251 => {
            return Some(if (_InterlockedExchange(&[l.v410, 0_i64]) == 2_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = syscall(&[0_i64, l.v410, 129_i64, 1_i64, l.v417, l.v418]);
            return Some(253);
        }
        253 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            l.v424 = ((_InterlockedExchangeAdd64(&[l.v5, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v424 as i64) == 1_i64) { 254 } else { 255 });
        }
        254 => {
            // (*(void (__fastcall **)(__int64))(*(_QWORD *)(v419 + 16) + 16LL))(a1: v419);
            return Some(259);
        }
        255 => {
            return Some(if ((l.v424 as i64) == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(191);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            l.v431 = ((l.v368.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v431 != 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = ({ let _ = (0_i64.wrapping_add(((((((l.v368.wrapping_add(32_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(261);
        }
        261 => {
            return Some(283);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v425 = (l.v418.wrapping_add(2_i64));
            let _ = ((l.v472.wrapping_add(0_i64)), (l.v419.wrapping_add((l.v425.wrapping_add(72_i64)))));
            return Some(if ((l.v472.wrapping_add(0_i64)) != l.v357) { 264 } else { 266 });
        }
        264 => {
            return Some(220);
        }
        265 => {
            return Some(266);
        }
        266 => {
            let _ = ((l.v477.wrapping_add(0_i64)), l.v418);
            l.v428 = (l.v410.wrapping_add(8_i64));
            return Some(if (l.v428 == l.v418) { 267 } else { 269 });
        }
        267 => {
            return Some(218);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = ((l.v419.wrapping_add(((l.v425.wrapping_add(56_i64)).wrapping_add(8_i64)))), l.v428);
            let _ = ((l.v419.wrapping_add(((l.v418.wrapping_add(2_i64)).wrapping_add(56_i64)))), 0_i64);
            return Some(if (l.v428 != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = ((l.v428.wrapping_add(((l.v428.wrapping_add(2_i64)).wrapping_add(56_i64)))), l.v418);
            return Some(271);
        }
        271 => {
            let _ = ((l.v410.wrapping_add(8_i64)), l.v418);
            return Some(if ((l.v410.wrapping_add(16_i64)) == 0_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = ((l.v410.wrapping_add(16_i64)), l.v418);
            return Some(273);
        }
        273 => {
            let _ = _InterlockedIncrement64(&[l.v422]);
            let _ = _InterlockedIncrement64(&[l.v423]);
            return Some(if ((!((l.v420 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 274 } else { 275 });
        }
        274 => {
            let _ = ((l.v410.wrapping_add(4_i64)), 1_i64);
            return Some(275);
        }
        275 => {
            return Some(if (_InterlockedExchange(&[l.v410, 0_i64]) == 2_i64) { 276 } else { 280 });
        }
        276 => {
            let _ = syscall(&[0_i64, l.v410, 129_i64, 1_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            l.v429 = ((l.v368.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v429 == 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(282);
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

// split-helper 8/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part7(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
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
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1966a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1996b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v357);
            l.v429 = ((l.v368.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v429 == 0_i64) { 281 } else { 285 });
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(283);
        }
        283 => {
            l.v137 = ((l.s1g as i64) as u32);
            return Some(212);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = ({ let _ = (0_i64.wrapping_add(((((((l.v368.wrapping_add(32_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(282);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v138 = (l.dest.wrapping_add(149_i64));
            return Some(if (l.v138 == (l.dest.wrapping_add(147_i64))) { 289 } else { 290 });
        }
        289 => {
            l.v372 = l.a2;
            let _ = sub_1996b0(&[(0_i64.wrapping_add(1176_i64)), l.a2, l.a3, 0_i64, l.a5]);
            l.a2 = l.v372;
            return Some(290);
        }
        290 => {
            l.v139 = (l.dest.wrapping_add(148_i64));
            l.v140 = (56_i64.wrapping_mul(l.v138));
            let _ = ((l.v139.wrapping_add((l.v140.wrapping_add(16_i64)))), (l.a2.wrapping_add(32_i64)));
            let _ = ((l.v139.wrapping_add(l.v140)), _mm_loadu_si128(&[(l.a2.wrapping_add(16_i64))]));
            let _ = ((l.v139.wrapping_add((l.v140.wrapping_add(24_i64)))), -1_i64);
            let _ = ((l.v139.wrapping_add((l.v140.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v139.wrapping_add((l.v140.wrapping_add(52_i64)))), (l.v137 as i64));
            let _ = ((l.dest.wrapping_add(149_i64)), (l.v138.wrapping_add(1_i64)));
            l.v141 = 2_i64;
            return Some(291);
        }
        291 => {
            l.v384 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(161_i64))]); 0_i64 }), 0_i64]) as u64);
            return Some(if ((l.dest.wrapping_add(158_i64)) == 0_i64) { 292 } else { 293 });
        }
        292 => {
            l.v432 = ((l.v384 as i64) as u64);
            let _ = sub_1966a0(&[(0_i64.wrapping_add(1248_i64)), (0_i64.wrapping_add(1280_i64))]);
            l.v384 = ((l.v432 as i64) as u64);
            return Some(293);
        }
        293 => {
            l.v387 = (l.dest.wrapping_add(156_i64));
            l.v388 = (l.dest.wrapping_add(157_i64));
            l.v389 = (((l.v384 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v390 = (_mm_cvtsi32_si128(&[((l.v384 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v391 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v390 as i64), (l.v390 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v392 = 0_i64;
            l.i = 0_i64;
            return Some(294);
        }
        294 => {
            return Some(if true { 295 } else { 312 });
        }
        295 => {
            l.v394 = ((l.v388 & (l.v384 as i64)) as u64);
            l.v395 = (_mm_loadu_si128(&[(l.v387.wrapping_add((l.v394 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v395 as i64), (l.v391 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 297 } else { 299 });
        }
        296 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(294);
        }
        297 => {
            return Some(312);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(if (l.v392 != 1_i64) { 301 } else { 305 });
        }
        301 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v395 as i64)]));
            return Some(if (0_i64 == 0_i64) { 302 } else { 304 });
        }
        302 => {
            l.v392 = 0_i64;
            return Some(311);
        }
        303 => {
            return Some(304);
        }
        304 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v388 & ((l.v394 as i64).wrapping_add(0_i64))));
            return Some(305);
        }
        305 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v395 as i64), -1_i64])]) != 0_i64) { 306 } else { 310 });
        }
        306 => {
            l.v405 = ((l.v387.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v405 as i64) >= 0_i64) { 307 } else { 308 });
        }
        307 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v387])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v405 = ((l.v387.wrapping_add(0_i64)) as i8);
            return Some(308);
        }
        308 => {
            let _ = ((l.v387.wrapping_add(0_i64)), (l.v389 as i64));
            let _ = (((l.v387.wrapping_add(1_i64)).wrapping_add((l.v388 & (0_i64.wrapping_sub(16_i64))))), (l.v389 as i64));
            let _ = ((l.dest.wrapping_add(79_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.dest.wrapping_add(79_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v405 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v406 = (1152921504606846950_i64.wrapping_mul(0_i64));
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(26_i64)))).wrapping_add(0_i64)), (l.v137 as i64));
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(25_i64)))).wrapping_sub(1_i64)), l.v141);
            let _ = memcpy(&[(0_i64.wrapping_add(((-26_i64.wrapping_mul(0_i64)).wrapping_sub(25_i64)))), 0_i64, 0_i64]);
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(4_i64)))).wrapping_add(0_i64)), ((l.v462 as i64).wrapping_add(0_i64)));
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(3_i64)))).wrapping_sub(1_i64)), ((l.v468 as i64).wrapping_add(0_i64)));
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(3_i64)))).wrapping_add(0_i64)), l.v5);
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(2_i64)))).wrapping_sub(1_i64)), l.v464);
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(2_i64)))).wrapping_add(0_i64)), ((l.v463 as i64).wrapping_add(0_i64)));
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(1_i64)))).wrapping_sub(2_i64)), l.v437);
            let _ = (((l.v387.wrapping_add((l.v406.wrapping_sub(1_i64)))).wrapping_add(0_i64)), 1065353216_i64);
            let _ = ((((l.v387.wrapping_add((l.v406.wrapping_sub(1_i64)))).wrapping_add(1_i64)).wrapping_add(3_i64)), 0_i64);
            return None;
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v392 = 1_i64;
            return Some(311);
        }
        311 => {
            l.v384 = ((l.i.wrapping_add(((l.v394 as i64).wrapping_add(16_i64)))) as u64);
            return Some(294);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if true { 314 } else { 321 });
        }
        314 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v397 = (1152921504606846950_i64.wrapping_mul((l.v388 & ((l.v394 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v137 as i64) == ((l.v387.wrapping_add((l.v397.wrapping_sub(26_i64)))).wrapping_add(0_i64))) { 315 } else { 317 });
        }
        315 => {
            return Some(321);
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(300);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part8(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1bc1030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b0860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ba8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(313);
        }
        321 => {
            l.v398 = (l.v387.wrapping_add(l.v397));
            l.v399 = (((l.v398.wrapping_add(-26_i64)).wrapping_add(1_i64)) as u64);
            l.v400 = ((l.v398.wrapping_add(-3_i64)).wrapping_add(1_i64));
            l.v401 = ((l.v398.wrapping_add(-2_i64)).wrapping_add(0_i64));
            let _ = (((l.v398.wrapping_add(-26_i64)).wrapping_add(1_i64)), l.v141);
            let _ = memcpy(&[(0_i64.wrapping_add(-25_i64)), 0_i64, 0_i64]);
            let _ = (((l.v398.wrapping_add(-4_i64)).wrapping_add(0_i64)), ((l.v462 as i64).wrapping_add(0_i64)));
            let _ = (((l.v398.wrapping_add(-4_i64)).wrapping_add(1_i64)), ((l.v468 as i64).wrapping_add(0_i64)));
            let _ = (((l.v398.wrapping_add(-3_i64)).wrapping_add(0_i64)), l.v5);
            let _ = (((l.v398.wrapping_add(-3_i64)).wrapping_add(1_i64)), l.v464);
            let _ = (((l.v398.wrapping_add(-2_i64)).wrapping_add(0_i64)), ((l.v463 as i64).wrapping_add(0_i64)));
            let _ = (((l.v398.wrapping_add(-2_i64)).wrapping_add(2_i64)), l.v437);
            let _ = (((l.v398.wrapping_add(-1_i64)).wrapping_add(0_i64)), 1065353216_i64);
            let _ = ((((l.v398.wrapping_add(-1_i64)).wrapping_add(1_i64)).wrapping_add(3_i64)), 0_i64);
            return Some(if (((l.v399 as i64) <= 1_i64) && (_InterlockedDecrement64(&[l.v400]) == 0_i64)) { 322 } else { 323 });
        }
        322 => {
            let _ = sub_1bc1030(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(323);
        }
        323 => {
            return None;
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(if ((l.dest.wrapping_add(159_i64)) == 0_i64) { 326 } else { 328 });
        }
        326 => {
            return None;
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v168 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v169 = (l.dest.wrapping_add(1248_i64));
            l.v170 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(161_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v172 = (l.dest.wrapping_add(156_i64));
            l.v173 = (l.dest.wrapping_add(157_i64));
            l.v174 = (_mm_cvtsi32_si128(&[((l.v170 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v175 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v174 as i64), (l.v174 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v176 = 0_i64;
            return Some(329);
        }
        329 => {
            return Some(if (2_i64 != 0_i64) { 330 } else { 344 });
        }
        330 => {
            l.v177 = ((l.v173 & (l.v170 as i64)) as u64);
            l.v178 = (_mm_loadu_si128(&[(l.v172.wrapping_add((l.v177 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v178 as i64), (l.v175 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 331 } else { 339 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v180 = (-416_i64.wrapping_mul((l.v173 & ((l.v177 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v168 as i64) == (l.v172.wrapping_add((l.v180.wrapping_sub(416_i64))))) { 333 } else { 337 });
        }
        333 => {
            l.v289 = (l.v180.wrapping_add(l.v172));
            let _ = ((l.v289.wrapping_sub(6_i64)), 1_i64);
            return Some(if ((l.v289.wrapping_sub(12_i64)) == 0_i64) { 334 } else { 335 });
        }
        334 => {
            let _ = sub_9b0860(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_9ba8a0(&[0_i64]);
            return Some(335);
        }
        335 => {
            return None;
        }
        336 => {
            return Some(337);
        }
        337 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 332 } else { 338 });
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v178 as i64), -1_i64])]) == 0_i64) { 340 } else { 342 });
        }
        340 => {
            l.v170 = ((l.v176.wrapping_add(((l.v177 as i64).wrapping_add(16_i64)))) as u64);
            l.v176 = (l.v176 as i64).wrapping_add(16_i64);
            return Some(329);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(344);
        }
        343 => {
            return Some(329);
        }
        344 => {
            return None;
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v96 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.s1c = (_mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.a2.wrapping_add(8_i64))])]) as u32);
            return Some(if ((l.dest.wrapping_add(159_i64)) == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(367);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v97 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(161_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v99 = (l.dest.wrapping_add(156_i64));
            l.v100 = (l.dest.wrapping_add(157_i64));
            l.v101 = (_mm_cvtsi32_si128(&[((l.v97 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v102 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v101 as i64), (l.v101 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v103 = 0_i64;
            return Some(350);
        }
        350 => {
            l.v104 = ((l.v100 & (l.v97 as i64)) as u64);
            l.v105 = (_mm_loadu_si128(&[(l.v99.wrapping_add((l.v104 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v105 as i64), (l.v102 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(360);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(if true { 355 } else { 366 });
        }
        355 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v107 = (-416_i64.wrapping_mul((l.v100 & ((l.v104 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v96 as i64) == (l.v99.wrapping_add((l.v107.wrapping_sub(416_i64))))) { 356 } else { 358 });
        }
        356 => {
            return Some(366);
        }
        357 => {
            return Some(358);
        }
        358 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 359 } else { 365 });
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part9(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9af9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v105 as i64), -1_i64])]) == 0_i64) { 361 } else { 363 });
        }
        361 => {
            l.v97 = ((l.v103.wrapping_add(((l.v104 as i64).wrapping_add(16_i64)))) as u64);
            l.v103 = (l.v103 as i64).wrapping_add(16_i64);
            return Some(350);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(367);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(354);
        }
        366 => {
            let _ = ((l.v107.wrapping_add((l.v99.wrapping_sub(16_i64)))), (l.s1c as i64));
            return Some(367);
        }
        367 => {
            l.v273 = (l.dest.wrapping_add(146_i64));
            return Some(if (l.v273 != 0_i64) { 368 } else { 377 });
        }
        368 => {
            l.v274 = 228_i64;
            l.j = (0_i64 as u64);
            return Some(369);
        }
        369 => {
            return Some(if ((l.j as i64) != l.v273) { 370 } else { 376 });
        }
        370 => {
            l.v276 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.j as i64) >= (l.v276 as i64)) { 372 } else { 373 });
        }
        371 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as u64;
            return Some(369);
        }
        372 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(373);
        }
        373 => {
            l.v277 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v277.wrapping_add((l.v274.wrapping_sub(4_i64)))) == (l.v96 as i64)) { 374 } else { 375 });
        }
        374 => {
            let _ = ((l.v277.wrapping_add(l.v274)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.s1c as i64)])]));
            let _ = sub_9af9f0(&[0_i64, 0_i64, 0_i64]);
            return Some(375);
        }
        375 => {
            l.v274 = (l.v274 as i64).wrapping_add(248_i64);
            return Some(369);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return None;
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v208 = ((l.a2.wrapping_add(4_i64)) as u32);
            return Some(if ((l.dest.wrapping_add(159_i64)) == 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(397);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v209 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(161_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v211 = (l.dest.wrapping_add(156_i64));
            l.v212 = (l.dest.wrapping_add(157_i64));
            l.v213 = (_mm_cvtsi32_si128(&[((l.v209 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v214 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v213 as i64), (l.v213 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v215 = 0_i64;
            return Some(383);
        }
        383 => {
            return Some(if (2_i64 != 0_i64) { 384 } else { 396 });
        }
        384 => {
            l.v216 = ((l.v212 & (l.v209 as i64)) as u64);
            l.v217 = (_mm_loadu_si128(&[(l.v211.wrapping_add((l.v216 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v217 as i64), (l.v214 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 385 } else { 391 });
        }
        385 => {
            return Some(386);
        }
        386 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v219 = (-416_i64.wrapping_mul((l.v212 & ((l.v216 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v208 as i64) == (l.v211.wrapping_add((l.v219.wrapping_sub(416_i64))))) { 387 } else { 389 });
        }
        387 => {
            let _ = ((l.v219.wrapping_add((l.v211.wrapping_sub(8_i64)))), 1_i64);
            return Some(397);
        }
        388 => {
            return Some(389);
        }
        389 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 386 } else { 390 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v217 as i64), -1_i64])]) == 0_i64) { 392 } else { 394 });
        }
        392 => {
            l.v209 = ((l.v215.wrapping_add(((l.v216 as i64).wrapping_add(16_i64)))) as u64);
            l.v215 = (l.v215 as i64).wrapping_add(16_i64);
            return Some(383);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(396);
        }
        395 => {
            return Some(383);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v300 = (l.dest.wrapping_add(145_i64));
            l.v301 = (248_i64.wrapping_mul((l.dest.wrapping_add(146_i64))));
            l.v302 = 0_i64;
            return Some(if (l.v301 == 0_i64) { 398 } else { 400 });
        }
        398 => {
            return None;
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part10(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(if true { 402 } else { 415 });
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(if (((l.v300.wrapping_add((l.v302.wrapping_add(224_i64)))) != (l.v208 as i64)) || ((l.v300.wrapping_add(l.v302)) == 0_i64)) { 404 } else { 408 });
        }
        404 => {
            l.v302 = (l.v302 as i64).wrapping_add(248_i64);
            return Some(if (l.v301 == l.v302) { 405 } else { 407 });
        }
        405 => {
            return None;
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(403);
        }
        408 => {
            l.v16 = ((l.v300.wrapping_add((l.v302.wrapping_add(56_i64)))) as u64);
            return Some(if ((l.v16 as i64) >= 3_i64) { 409 } else { 411 });
        }
        409 => {
            return Some(415);
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.v303 = (l.v300.wrapping_add((l.v302.wrapping_add(48_i64))));
            l.v304 = ((l.v16 as i64).wrapping_shl((7_i64 as u32)));
            let _ = ((l.v303.wrapping_add((l.v304.wrapping_add(128_i64)))), 1_i64);
            let _ = ((l.v303.wrapping_add((l.v304.wrapping_add(136_i64)))), 0_i64);
            let _ = ((l.v303.wrapping_add((l.v304.wrapping_add(144_i64)))), 2_i64);
            l.v306 = (((l.v16 as i64).wrapping_add(4_i64)) as i8);
            l.v305 = ((l.v303.wrapping_add(512_i64)) as i8);
            let _ = ((l.v303.wrapping_add(512_i64)), (l.v306 as i64));
            let _ = ((l.v300.wrapping_add((l.v302.wrapping_add(56_i64)))), ((l.v305 as i64) & 3_i64));
            l.v302 = (l.v302 as i64).wrapping_add(248_i64);
            return Some(if (l.v301 == l.v302) { 412 } else { 414 });
        }
        412 => {
            return None;
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(401);
        }
        415 => {
            return Some(34);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(if ((l.dest.wrapping_add(159_i64)) == 0_i64) { 418 } else { 420 });
        }
        418 => {
            return None;
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v68 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v69 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(161_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v71 = (l.dest.wrapping_add(156_i64));
            l.v72 = (l.dest.wrapping_add(157_i64));
            l.v73 = (_mm_cvtsi32_si128(&[((l.v69 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v74 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v73 as i64), (l.v73 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v75 = 0_i64;
            return Some(421);
        }
        421 => {
            return Some(if (2_i64 != 0_i64) { 422 } else { 434 });
        }
        422 => {
            l.v76 = ((l.v72 & (l.v69 as i64)) as u64);
            l.v77 = (_mm_loadu_si128(&[(l.v71.wrapping_add((l.v76 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v77 as i64), (l.v74 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 423 } else { 429 });
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v79 = (-416_i64.wrapping_mul((l.v72 & ((l.v76 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v68 as i64) == (l.v71.wrapping_add((l.v79.wrapping_sub(416_i64))))) { 425 } else { 427 });
        }
        425 => {
            let _ = ((l.v79.wrapping_add((l.v71.wrapping_sub(7_i64)))), 1_i64);
            return None;
        }
        426 => {
            return Some(427);
        }
        427 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 424 } else { 428 });
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v77 as i64), -1_i64])]) == 0_i64) { 430 } else { 432 });
        }
        430 => {
            l.v69 = ((l.v75.wrapping_add(((l.v76 as i64).wrapping_add(16_i64)))) as u64);
            l.v75 = (l.v75 as i64).wrapping_add(16_i64);
            return Some(421);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(434);
        }
        433 => {
            return Some(421);
        }
        434 => {
            return None;
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v193 = ((l.a2.wrapping_add(48_i64)) as u32);
            l.v194 = ((l.a2.wrapping_add(52_i64)) as u32);
            return Some(if (((l.dest == 2_i64) && ((l.dest.wrapping_add(1536_i64)) != 0_i64)) || ((l.dest.wrapping_add(159_i64)) == 0_i64)) { 437 } else { 439 });
        }
        437 => {
            return None;
        }
        438 => {
            return Some(439);
        }
        439 => {
            let _ = (((l.v462 as i64).wrapping_add(0_i64)), l.a2);
            l.s1f = (l.dest.wrapping_add(160_i64));
            l.v443 = (l.dest.wrapping_add(161_i64));
            l.v195 = (sub_109d660(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v197 = (l.dest.wrapping_add(156_i64));
            l.v198 = (l.dest.wrapping_add(157_i64));
            l.v199 = (_mm_cvtsi32_si128(&[((l.v195 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v200 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v199 as i64), (l.v199 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part11(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v202 = ((l.v198 & (l.v195 as i64)) as u64);
            l.v203 = (_mm_loadu_si128(&[(l.v197.wrapping_add((l.v202 as i64)))]) as i128);
            l.v204 = (_mm_cmpeq_epi8(&[(l.v203 as i64), (l.v200 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v204 as i64)]));
            l.k = ((l.v462 as i64).wrapping_add(0_i64));
            return Some(if (0_i64 == 0_i64) { 441 } else { 443 });
        }
        441 => {
            return Some(450);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(if true { 445 } else { 456 });
        }
        445 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v207 = (-416_i64.wrapping_mul((l.v198 & ((l.v202 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v193 as i64) == (l.v197.wrapping_add((l.v207.wrapping_sub(416_i64))))) { 446 } else { 448 });
        }
        446 => {
            return Some(456);
        }
        447 => {
            return Some(448);
        }
        448 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 449 } else { 455 });
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v203 as i64), -1_i64])]) == 0_i64) { 451 } else { 453 });
        }
        451 => {
            l.v195 = ((0_i64.wrapping_add(((l.v202 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (0_i64, 16_i64);
            return Some(440);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return None;
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(444);
        }
        456 => {
            l.v323 = (l.v197.wrapping_add(l.v207));
            return Some(if ((l.v323.wrapping_sub(408_i64)) == 4_i64) { 457 } else { 459 });
        }
        457 => {
            return None;
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v467 = ((l.v193 as i64) as u32);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v323.wrapping_sub(12_i64))]); 0_i64 });
            l.v465 = (_mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.v323.wrapping_sub(16_i64))])]) as i32);
            l.v324 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if (((l.v324 as i64) < (l.dest.wrapping_add(140_i64))) || ((l.v324 as i64) == 0_i64)) { 460 } else { 462 });
        }
        460 => {
            return Some(511);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v466 = ((l.v194 as i64) as u32);
            l.v325 = (l.dest.wrapping_add(145_i64));
            l.v471 = ((l.v324 as i64) as u64);
            l.v326 = (l.v325.wrapping_add((248_i64.wrapping_mul((l.v324 as i64)))));
            l.v327 = 0_i64;
            l.v470 = l.v325;
            l.v328 = 0_i64;
            l.v464 = l.v197;
            let _ = (((l.v468 as i64).wrapping_add(0_i64)), l.v198);
            l.v457 = l.v326;
            return Some(463);
        }
        463 => {
            l.v469 = l.v327;
            l.v461 = l.v6;
            l.v334 = l.v325;
            l.v335 = l.v328;
            return Some(464);
        }
        464 => {
            return Some(if true { 465 } else { 496 });
        }
        465 => {
            l.v325 = (l.v334.wrapping_add(248_i64));
            l.v328 = (l.v335.wrapping_add(1_i64));
            return Some(if ((l.v334.wrapping_add(244_i64)) == 0_i64) { 466 } else { 490 });
        }
        466 => {
            let _ = (((l.v463 as i64).wrapping_add(0_i64)), (l.v334.wrapping_add(224_i64)));
            l.v333 = (sub_109d660(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]) as u64);
            l.v336 = (_mm_cvtsi32_si128(&[((l.v333 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v337 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v336 as i64), (l.v336 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = 0_i64;
            return Some(467);
        }
        467 => {
            return Some(if true { 468 } else { 477 });
        }
        468 => {
            l.v329 = (((l.v468 as i64).wrapping_add(0_i64)) & (l.v333 as i64));
            l.v330 = (_mm_loadu_si128(&[(l.v464.wrapping_add(l.v329))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v330 as i64), (l.v337 as i64)])]));
            l.v326 = l.v457;
            l.v328 = (l.v335.wrapping_add(1_i64));
            return Some(if (0_i64 != 0_i64) { 470 } else { 472 });
        }
        469 => {
            l.k = (l.k as i64).wrapping_add(16_i64);
            return Some(467);
        }
        470 => {
            return Some(477);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v330 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(497);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v333 = ((l.k.wrapping_add((l.v329.wrapping_add(16_i64)))) as u64);
            return Some(467);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(if true { 479 } else { 486 });
        }
        479 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v331 = (-416_i64.wrapping_mul((((l.v468 as i64).wrapping_add(0_i64)) & (l.v329.wrapping_add(0_i64)))));
            return Some(if (((l.v463 as i64).wrapping_add(0_i64)) == (l.v464.wrapping_add((l.v331.wrapping_sub(416_i64))))) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part12(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_199720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1998e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(486);
        }
        481 => {
            return Some(482);
        }
        482 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 483 } else { 485 });
        }
        483 => {
            return Some(473);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(478);
        }
        486 => {
            return Some(if ((l.v464.wrapping_add((l.v331.wrapping_sub(8_i64)))) == 0_i64) { 487 } else { 489 });
        }
        487 => {
            return Some(496);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v334 = (l.v334 as i64).wrapping_add(248_i64);
            l.v335 = l.v328;
            return Some(if (l.v325 == l.v326) { 491 } else { 495 });
        }
        491 => {
            l.v6 = l.v461;
            return Some(if ((l.v469 & 1_i64) == 0_i64) { 492 } else { 493 });
        }
        492 => {
            l.v6 = 0_i64;
            return Some(493);
        }
        493 => {
            return Some(505);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(464);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v327 = (l.v334.wrapping_add(184_i64));
            l.v338 = ((if (l.v327 < l.v5) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v327 < l.v5) { 498 } else { 499 });
        }
        498 => {
            l.v5 = (l.v334.wrapping_add(184_i64));
            return Some(499);
        }
        499 => {
            l.v6 = l.v461;
            return Some(if ((l.v338 as i64) != 0_i64) { 500 } else { 501 });
        }
        500 => {
            l.v6 = l.v335;
            return Some(501);
        }
        501 => {
            return Some(if ((l.v469 & 1_i64) == 0_i64) { 502 } else { 503 });
        }
        502 => {
            l.v6 = l.v335;
            l.v5 = l.v327;
            return Some(503);
        }
        503 => {
            l.v327 = (((((l.v327 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v325 != l.v457) { 463 } else { 504 });
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v373 = ((l.v471 as i64) as u64);
            return Some(if (l.v6 < (l.v471 as i64)) { 506 } else { 522 });
        }
        506 => {
            l.v374 = ((l.v470.wrapping_add(((248_i64.wrapping_mul(l.v6)).wrapping_add(220_i64)))) as i32);
            return Some(if ((l.v470.wrapping_add((248_i64.wrapping_mul(l.v6)))) != 0_i64) { 507 } else { 508 });
        }
        507 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v475 as i64).wrapping_add(1_i64)), 0_i64);
            l.v476 = (((((l.v476 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (DWORD2(&[(l.v474 as i64)]), 0_i64);
            let _ = ({ let _ = ((0_i64.wrapping_mul(l.v6)).wrapping_add(l.v470)); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(508);
        }
        508 => {
            let _ = sub_9af6c0(&[0_i64, 0_i64]);
            l.v375 = (l.dest.wrapping_add(152_i64));
            l.v194 = ((l.v466 as i64) as u32);
            return Some(if (l.v375 == (l.dest.wrapping_add(150_i64))) { 509 } else { 510 });
        }
        509 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(1200_i64))]);
            return Some(510);
        }
        510 => {
            l.v376 = (l.dest.wrapping_add(151_i64));
            let _ = ((l.v376.wrapping_add((8_i64.wrapping_mul(l.v375)))), 3_i64);
            let _ = ((l.v376.wrapping_add(((8_i64.wrapping_mul(l.v375)).wrapping_add(4_i64)))), (l.v374 as i64));
            let _ = ((l.dest.wrapping_add(152_i64)), (l.v375.wrapping_add(1_i64)));
            l.k = ((l.v462 as i64).wrapping_add(0_i64));
            return Some(511);
        }
        511 => {
            l.v377 = ((l.dest.wrapping_add(175_i64)).wrapping_add(1_i64));
            let _ = ((l.dest.wrapping_add(175_i64)), l.v377);
            return Some(if (((l.v7 as i64) & 1_i64) != 0_i64) { 512 } else { 513 });
        }
        512 => {
            l.v465 = (_mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.k.wrapping_add(4_i64))])]) as i32);
            return Some(513);
        }
        513 => {
            return Some(if ((l.k.wrapping_add(8_i64)) != 0_i64) { 514 } else { 515 });
        }
        514 => {
            l.v378 = ((l.k.wrapping_add(12_i64)) as i32);
            return Some(516);
        }
        515 => {
            l.v378 = (1065353216_i64 as i32);
            return Some(516);
        }
        516 => {
            l.v379 = ((l.k.wrapping_add(40_i64)) as i8);
            return Some(if ((l.v379 as i64) != -1_i64) { 517 } else { 518 });
        }
        517 => {
            let _ = (((l.v203 as i64).wrapping_add(0_i64)), (l.k.wrapping_add(24_i64)));
            l.v204 = ((l.k.wrapping_add(16_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.k.wrapping_add(36_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.k.wrapping_add(28_i64)));
            let _ = ((((l.v477.wrapping_add(0_i64)) as u16) as i64), (l.k.wrapping_add(41_i64)));
            let _ = ((((((l.v477.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64), (l.k.wrapping_add(43_i64)));
            return Some(518);
        }
        518 => {
            l.v380 = ((l.k.wrapping_add(44_i64)) as i8);
            l.v381 = (l.dest.wrapping_add(146_i64));
            return Some(if (l.v381 == (l.dest.wrapping_add(144_i64))) { 519 } else { 520 });
        }
        519 => {
            l.s1j = ((l.v378 as i64) as i32);
            l.v444 = (((l.v203 as i64).wrapping_add(0_i64)) as i32);
            l.v463 = ((l.v204 as i64) as i128);
            let _ = sub_1998e0(&[(0_i64.wrapping_add(1152_i64)), 0_i64, 0_i64]);
            l.v204 = ((l.v463 as i64) as i128);
            let _ = (((l.v203 as i64).wrapping_add(0_i64)), (l.v444 as i64));
            l.v378 = ((l.s1j as i64) as i32);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part13(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9b05a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b1b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v382 = (l.dest.wrapping_add(145_i64));
            l.v383 = (248_i64.wrapping_mul(l.v381));
            let _ = ((l.v382.wrapping_add(l.v383)), 0_i64);
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(152_i64)))), 0_i64);
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(168_i64)))), 0_i64);
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(184_i64)))), l.v377);
            let _ = _mm_storel_ps(&[(l.v382.wrapping_add(((248_i64.wrapping_mul(l.v381)).wrapping_add(192_i64)))), (l.v204 as i64)]);
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(200_i64)))), ((l.v203 as i64).wrapping_add(0_i64)));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(204_i64)))), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(212_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(216_i64)))), (l.v379 as i64));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(217_i64)))), (l.v477.wrapping_add(0_i64)));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(219_i64)))), (((((l.v477.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(220_i64)))), (l.v194 as i64));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(224_i64)))), (l.v467 as i64));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(228_i64)))), (l.v465 as i64));
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(232_i64)))), (l.v378 as i64));
            let _ = _mm_storel_ps(&[(l.v382.wrapping_add(((248_i64.wrapping_mul(l.v381)).wrapping_add(236_i64)))), 3212836864_i64]);
            let _ = ((l.v382.wrapping_add((l.v383.wrapping_add(244_i64)))), (l.v380 as i64));
            let _ = ((l.dest.wrapping_add(146_i64)), (l.v381.wrapping_add(1_i64)));
            let _ = sub_9b05a0(&[(0_i64.wrapping_add(1296_i64)), 0_i64, 0_i64]);
            let _ = sub_9b1b30(&[0_i64, 0_i64]);
            return None;
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(140);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 525 } else { 527 });
        }
        525 => {
            return None;
        }
        526 => {
            return Some(527);
        }
        527 => {
            l.v43 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.s1a = ((l.a2.wrapping_add(8_i64)) as u32);
            l.v44 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v46 = (l.dest.wrapping_add(162_i64));
            l.v47 = (l.dest.wrapping_add(163_i64));
            l.v48 = (_mm_cvtsi32_si128(&[((l.v44 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v49 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v48 as i64), (l.v48 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v50 = 0_i64;
            return Some(528);
        }
        528 => {
            l.v51 = ((l.v47 & (l.v44 as i64)) as u64);
            l.v52 = (_mm_loadu_si128(&[(l.v46.wrapping_add((l.v51 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v52 as i64), (l.v49 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 529 } else { 531 });
        }
        529 => {
            return Some(538);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(if true { 533 } else { 544 });
        }
        533 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v47 & ((l.v51 as i64).wrapping_add(0_i64))))));
            l.v54 = (l.v46.wrapping_sub(0_i64));
            return Some(if ((l.v43 as i64) == (l.v46.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 534 } else { 536 });
        }
        534 => {
            return Some(544);
        }
        535 => {
            return Some(536);
        }
        536 => {
            l.v55 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v55 = ((((((l.v55 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v55 as i64));
            return Some(if ((l.v55 as i64) == 0_i64) { 537 } else { 543 });
        }
        537 => {
            return Some(538);
        }
        538 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v52 as i64), -1_i64])]) == 0_i64) { 539 } else { 541 });
        }
        539 => {
            l.v44 = ((l.v50.wrapping_add(((l.v51 as i64).wrapping_add(16_i64)))) as u64);
            l.v50 = (l.v50 as i64).wrapping_add(16_i64);
            return Some(528);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return None;
        }
        542 => {
            return Some(543);
        }
        543 => {
            return Some(532);
        }
        544 => {
            l.v262 = ((l.v54.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v262 as i64) >= (l.dest.wrapping_add(146_i64))) { 545 } else { 546 });
        }
        545 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v54.wrapping_sub(8_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(146_i64))]); 0_i64 }), 0_i64]);
            return Some(546);
        }
        546 => {
            let _ = (((l.dest.wrapping_add(145_i64)).wrapping_add(((248_i64.wrapping_mul((l.v262 as i64))).wrapping_add(228_i64)))), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.s1a as i64)])]));
            return Some(641);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 549 } else { 551 });
        }
        549 => {
            return None;
        }
        550 => {
            return Some(551);
        }
        551 => {
            l.v56 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.s1b = ((l.a2.wrapping_add(8_i64)) as f32);
            l.v57 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v59 = (l.dest.wrapping_add(162_i64));
            l.v60 = (l.dest.wrapping_add(163_i64));
            l.v61 = (_mm_cvtsi32_si128(&[((l.v57 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v62 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v61 as i64), (l.v61 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v63 = 0_i64;
            return Some(552);
        }
        552 => {
            return Some(if (2_i64 != 0_i64) { 553 } else { 571 });
        }
        553 => {
            l.v64 = ((l.v60 & (l.v57 as i64)) as u64);
            l.v65 = (_mm_loadu_si128(&[(l.v59.wrapping_add((l.v64 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v65 as i64), (l.v62 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 554 } else { 556 });
        }
        554 => {
            return Some(566);
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(557);
        }
        557 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v60 & ((l.v64 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v56 as i64) == (l.v59.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 558 } else { 564 });
        }
        558 => {
            l.v266 = ((l.v59.wrapping_sub((0_i64.wrapping_sub(8_i64)))) as u64);
            l.v476 = (l.dest.wrapping_add(134_i64));
            l.v267 = ((l.dest.wrapping_add(63_i64)) as i128);
            l.v268 = ((l.dest.wrapping_add(64_i64)) as i128);
            l.v269 = ((l.dest.wrapping_add(65_i64)) as i128);
            l.v475 = ((l.dest.wrapping_add(66_i64)) as i128);
            l.v474 = ((l.v269 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v268 as i64));
            let _ = (0_i64, (l.v267 as i64));
            l.v270 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v266 as i64) >= (l.v270 as i64)) { 559 } else { 560 });
        }
        559 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part14(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9ba8d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ba960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v271 = (l.dest.wrapping_add(145_i64));
            let _ = ((l.v271.wrapping_add(((248_i64.wrapping_mul((l.v266 as i64))).wrapping_add(232_i64)))), (l.s1b as i64));
            return Some(if ((l.v271.wrapping_add((248_i64.wrapping_mul((l.v266 as i64))))) != 0_i64) { 561 } else { 562 });
        }
        561 => {
            let _ = sub_9ba8d0(&[((0_i64.wrapping_mul((l.v266 as i64))).wrapping_add(l.v271)), 0_i64, 0_i64]);
            return Some(562);
        }
        562 => {
            return None;
        }
        563 => {
            return Some(564);
        }
        564 => {
            l.v67 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v67 = ((((((l.v67 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v67 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 557 } else { 565 });
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v65 as i64), -1_i64])]) == 0_i64) { 567 } else { 569 });
        }
        567 => {
            l.v57 = ((l.v63.wrapping_add(((l.v64 as i64).wrapping_add(16_i64)))) as u64);
            l.v63 = (l.v63 as i64).wrapping_add(16_i64);
            return Some(552);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return None;
        }
        570 => {
            return Some(552);
        }
        571 => {
            return Some(572);
        }
        572 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 573 } else { 575 });
        }
        573 => {
            return None;
        }
        574 => {
            return Some(575);
        }
        575 => {
            l.v154 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v155 = ((l.a2.wrapping_add(8_i64)) as i8);
            l.v156 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v158 = (l.dest.wrapping_add(162_i64));
            l.v159 = (l.dest.wrapping_add(163_i64));
            l.v160 = (_mm_cvtsi32_si128(&[((l.v156 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v161 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v160 as i64), (l.v160 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v162 = 0_i64;
            return Some(576);
        }
        576 => {
            return Some(if (2_i64 != 0_i64) { 577 } else { 598 });
        }
        577 => {
            l.v163 = ((l.v159 & (l.v156 as i64)) as u64);
            l.v164 = (_mm_loadu_si128(&[(l.v158.wrapping_add((l.v163 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v164 as i64), (l.v161 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 578 } else { 580 });
        }
        578 => {
            return Some(593);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(581);
        }
        581 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v159 & ((l.v163 as i64).wrapping_add(0_i64))))));
            l.v166 = (l.v158.wrapping_sub(0_i64));
            return Some(if ((l.v154 as i64) == (l.v158.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 582 } else { 591 });
        }
        582 => {
            l.v284 = ((l.v166.wrapping_sub(8_i64)) as u64);
            l.v285 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v284 as i64) >= (l.v285 as i64)) { 583 } else { 584 });
        }
        583 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v166.wrapping_sub(8_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(584);
        }
        584 => {
            l.v286 = (l.dest.wrapping_add(145_i64));
            l.v287 = (248_i64.wrapping_mul((l.v284 as i64)));
            let _ = ((l.v286.wrapping_add((l.v287.wrapping_add(244_i64)))), (l.v155 as i64));
            return Some(if ((l.v286.wrapping_add(l.v287)) != 0_i64) { 585 } else { 589 });
        }
        585 => {
            l.v288 = (l.v287.wrapping_add((l.v286.wrapping_add(48_i64))));
            return Some(if ((l.v155 as i64) != 0_i64) { 586 } else { 587 });
        }
        586 => {
            let _ = (0_i64, 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 2_i64);
            return Some(588);
        }
        587 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            return Some(588);
        }
        588 => {
            let _ = sub_9ba960(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(589);
        }
        589 => {
            return None;
        }
        590 => {
            return Some(591);
        }
        591 => {
            l.v167 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v167 = ((((((l.v167 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v167 as i64));
            return Some(if ((l.v167 as i64) != 0_i64) { 581 } else { 592 });
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v164 as i64), -1_i64])]) == 0_i64) { 594 } else { 596 });
        }
        594 => {
            l.v156 = ((l.v162.wrapping_add(((l.v163 as i64).wrapping_add(16_i64)))) as u64);
            l.v162 = (l.v162 as i64).wrapping_add(16_i64);
            return Some(576);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return None;
        }
        597 => {
            return Some(576);
        }
        598 => {
            return Some(599);
        }
        599 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part15(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        600 => {
            return None;
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v30 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v438 = ((l.a2.wrapping_add(8_i64)) as i32);
            l.s1 = ((l.a2.wrapping_add(12_i64)) as i32);
            let _ = (((l.v463 as i64).wrapping_add(0_i64)), (l.a2.wrapping_add(16_i64)));
            l.v31 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v33 = (l.dest.wrapping_add(162_i64));
            l.v34 = (l.dest.wrapping_add(163_i64));
            l.v35 = (_mm_cvtsi32_si128(&[((l.v31 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v36 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v35 as i64), (l.v35 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v37 = 0_i64;
            return Some(603);
        }
        603 => {
            l.v38 = ((l.v34 & (l.v31 as i64)) as u64);
            l.v39 = (_mm_loadu_si128(&[(l.v33.wrapping_add((l.v38 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v39 as i64), (l.v36 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 604 } else { 606 });
        }
        604 => {
            return Some(613);
        }
        605 => {
            return Some(606);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(if true { 608 } else { 619 });
        }
        608 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v34 & ((l.v38 as i64).wrapping_add(0_i64))))));
            l.v41 = (l.v33.wrapping_sub(0_i64));
            return Some(if ((l.v30 as i64) == (l.v33.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 609 } else { 611 });
        }
        609 => {
            return Some(619);
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v42 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v42 = ((((((l.v42 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v42 as i64));
            return Some(if ((l.v42 as i64) == 0_i64) { 612 } else { 618 });
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v39 as i64), -1_i64])]) == 0_i64) { 614 } else { 616 });
        }
        614 => {
            l.v31 = ((l.v37.wrapping_add(((l.v38 as i64).wrapping_add(16_i64)))) as u64);
            l.v37 = (l.v37 as i64).wrapping_add(16_i64);
            return Some(603);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return None;
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(607);
        }
        619 => {
            l.v262 = ((l.v41.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v262 as i64) >= (l.dest.wrapping_add(146_i64))) { 620 } else { 621 });
        }
        620 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v41.wrapping_sub(8_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(146_i64))]); 0_i64 }), 0_i64]);
            return Some(621);
        }
        621 => {
            l.v263 = ((l.dest.wrapping_add(145_i64)).wrapping_add((248_i64.wrapping_mul((l.v262 as i64)))));
            l.v258 = ((if ((l.v263.wrapping_add(216_i64)) == 255_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v263.wrapping_add(192_i64)), (l.v438 as i64));
            let _ = ((l.v263.wrapping_add(200_i64)), ((l.v463 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v258 as i64) != 0_i64) { 622 } else { 623 });
        }
        622 => {
            let _ = ((l.v263.wrapping_add(204_i64)), 4575657222473777152_i64);
            let _ = ((l.v263.wrapping_add(212_i64)), 1176256512_i64);
            return Some(623);
        }
        623 => {
            let _ = ((l.v263.wrapping_add(196_i64)), (l.s1 as i64));
            l.v264 = l.dest;
            l.v265 = 1_i64;
            return Some(642);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 626 } else { 628 });
        }
        626 => {
            return None;
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v82 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v83 = (l.a2.wrapping_add(8_i64));
            l.v84 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v86 = (l.dest.wrapping_add(162_i64));
            l.v87 = (l.dest.wrapping_add(163_i64));
            l.v88 = (_mm_cvtsi32_si128(&[((l.v84 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v89 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v88 as i64), (l.v88 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v90 = 0_i64;
            return Some(629);
        }
        629 => {
            return Some(if (2_i64 != 0_i64) { 630 } else { 651 });
        }
        630 => {
            l.v91 = ((l.v87 & (l.v84 as i64)) as u64);
            l.v92 = (_mm_loadu_si128(&[(l.v86.wrapping_add((l.v91 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v92 as i64), (l.v89 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(646);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v87 & ((l.v91 as i64).wrapping_add(0_i64))))));
            l.v94 = (l.v86.wrapping_sub(0_i64));
            return Some(if ((l.v82 as i64) == (l.v86.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 635 } else { 644 });
        }
        635 => {
            l.v262 = ((l.v94.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v262 as i64) >= (l.dest.wrapping_add(146_i64))) { 636 } else { 637 });
        }
        636 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v94.wrapping_sub(8_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(146_i64))]); 0_i64 }), 0_i64]);
            return Some(637);
        }
        637 => {
            l.v272 = ((l.dest.wrapping_add(145_i64)).wrapping_add((248_i64.wrapping_mul((l.v262 as i64)))));
            return Some(if ((l.v272.wrapping_add(216_i64)) == 255_i64) { 638 } else { 639 });
        }
        638 => {
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v83);
            let _ = ((l.v272.wrapping_add(204_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((l.v272.wrapping_add(192_i64)), 0_i64);
            return Some(640);
        }
        639 => {
            let _ = ((l.v272.wrapping_add(204_i64)), l.v83);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part16(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v264 = l.dest;
            l.v265 = 0_i64;
            return Some(642);
        }
        642 => {
            let _ = sub_9af9f0(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v95 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v95 = ((((((l.v95 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v95 as i64));
            return Some(if ((l.v95 as i64) != 0_i64) { 634 } else { 645 });
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v92 as i64), -1_i64])]) == 0_i64) { 647 } else { 649 });
        }
        647 => {
            l.v84 = ((l.v90.wrapping_add(((l.v91 as i64).wrapping_add(16_i64)))) as u64);
            l.v90 = (l.v90 as i64).wrapping_add(16_i64);
            return Some(629);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return None;
        }
        650 => {
            return Some(629);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 653 } else { 655 });
        }
        653 => {
            return None;
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v17 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v18 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v20 = (l.dest.wrapping_add(162_i64));
            l.v21 = (l.dest.wrapping_add(163_i64));
            l.v22 = (_mm_cvtsi32_si128(&[((l.v18 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v23 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v22 as i64), (l.v22 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v24 = 0_i64;
            return Some(656);
        }
        656 => {
            return Some(if (2_i64 != 0_i64) { 657 } else { 675 });
        }
        657 => {
            l.v25 = ((l.v21 & (l.v18 as i64)) as u64);
            l.v26 = (_mm_loadu_si128(&[(l.v20.wrapping_add((l.v25 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v26 as i64), (l.v23 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 658 } else { 660 });
        }
        658 => {
            return Some(670);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(661);
        }
        661 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v21 & ((l.v25 as i64).wrapping_add(0_i64))))));
            l.v28 = (l.v20.wrapping_sub(0_i64));
            return Some(if ((l.v17 as i64) == (l.v20.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 662 } else { 668 });
        }
        662 => {
            l.v259 = ((l.v28.wrapping_sub(8_i64)) as u64);
            l.v260 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v259 as i64) >= (l.v260 as i64)) { 663 } else { 664 });
        }
        663 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v28.wrapping_sub(8_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(664);
        }
        664 => {
            l.v261 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v261.wrapping_add((248_i64.wrapping_mul((l.v259 as i64))))) != 0_i64) { 665 } else { 666 });
        }
        665 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v475 as i64).wrapping_add(1_i64)), 0_i64);
            l.v476 = (((((l.v476 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (DWORD2(&[(l.v474 as i64)]), 0_i64);
            let _ = ({ let _ = ((0_i64.wrapping_mul((l.v259 as i64))).wrapping_add(l.v261)); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(666);
        }
        666 => {
            let _ = sub_9af6c0(&[0_i64, 0_i64]);
            return None;
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v29 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v29 = ((((((l.v29 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v29 as i64));
            return Some(if ((l.v29 as i64) != 0_i64) { 661 } else { 669 });
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v26 as i64), -1_i64])]) == 0_i64) { 671 } else { 673 });
        }
        671 => {
            l.v18 = ((l.v24.wrapping_add(((l.v25 as i64).wrapping_add(16_i64)))) as u64);
            l.v24 = (l.v24 as i64).wrapping_add(16_i64);
            return Some(656);
        }
        672 => {
            return Some(673);
        }
        673 => {
            return None;
        }
        674 => {
            return Some(656);
        }
        675 => {
            return Some(676);
        }
        676 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 677 } else { 679 });
        }
        677 => {
            return None;
        }
        678 => {
            return Some(679);
        }
        679 => {
            l.v116 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v117 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v119 = (l.dest.wrapping_add(162_i64));
            l.v120 = (l.dest.wrapping_add(163_i64));
            l.v121 = (_mm_cvtsi32_si128(&[((l.v117 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v122 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v121 as i64), (l.v121 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v123 = 0_i64;
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part17(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5720f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(if (2_i64 != 0_i64) { 681 } else { 699 });
        }
        681 => {
            l.v124 = ((l.v120 & (l.v117 as i64)) as u64);
            l.v125 = (_mm_loadu_si128(&[(l.v119.wrapping_add((l.v124 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v125 as i64), (l.v122 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(694);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v120 & ((l.v124 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v116 as i64) == (l.v119.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 686 } else { 692 });
        }
        686 => {
            l.v278 = ((l.v119.wrapping_sub((0_i64.wrapping_sub(8_i64)))) as u64);
            l.v476 = (l.dest.wrapping_add(134_i64));
            l.v279 = ((l.dest.wrapping_add(63_i64)) as i128);
            l.v280 = ((l.dest.wrapping_add(64_i64)) as i128);
            l.v281 = ((l.dest.wrapping_add(65_i64)) as i128);
            l.v475 = ((l.dest.wrapping_add(66_i64)) as i128);
            l.v474 = ((l.v281 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v280 as i64));
            let _ = (0_i64, (l.v279 as i64));
            l.v282 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v278 as i64) >= (l.v282 as i64)) { 687 } else { 688 });
        }
        687 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(688);
        }
        688 => {
            l.v283 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v283.wrapping_add((248_i64.wrapping_mul((l.v278 as i64))))) != 0_i64) { 689 } else { 690 });
        }
        689 => {
            let _ = sub_5720f0(&[((0_i64.wrapping_mul((l.v278 as i64))).wrapping_add(l.v283)), 0_i64]);
            return Some(690);
        }
        690 => {
            return None;
        }
        691 => {
            return Some(692);
        }
        692 => {
            l.v127 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v127 = ((((((l.v127 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v127 as i64));
            return Some(if ((l.v127 as i64) != 0_i64) { 685 } else { 693 });
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v125 as i64), -1_i64])]) == 0_i64) { 695 } else { 697 });
        }
        695 => {
            l.v117 = ((l.v123.wrapping_add(((l.v124 as i64).wrapping_add(16_i64)))) as u64);
            l.v123 = (l.v123 as i64).wrapping_add(16_i64);
            return Some(680);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return None;
        }
        698 => {
            return Some(680);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 701 } else { 703 });
        }
        701 => {
            return None;
        }
        702 => {
            return Some(703);
        }
        703 => {
            l.v181 = ((l.a2.wrapping_add(16_i64)) as u32);
            l.v442 = ((l.a2.wrapping_add(20_i64)) as i32);
            l.s1e = ((l.a2.wrapping_add(8_i64)) as f64);
            l.v182 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v184 = (l.dest.wrapping_add(162_i64));
            l.v185 = (l.dest.wrapping_add(163_i64));
            l.v186 = (_mm_cvtsi32_si128(&[((l.v182 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v187 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v186 as i64), (l.v186 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v188 = 0_i64;
            return Some(704);
        }
        704 => {
            return Some(if (2_i64 != 0_i64) { 705 } else { 725 });
        }
        705 => {
            l.v189 = ((l.v185 & (l.v182 as i64)) as u64);
            l.v190 = (_mm_loadu_si128(&[(l.v184.wrapping_add((l.v189 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v190 as i64), (l.v187 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(720);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(709);
        }
        709 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v185 & ((l.v189 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v181 as i64) == (l.v184.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 710 } else { 718 });
        }
        710 => {
            l.v290 = ((l.v184.wrapping_sub((0_i64.wrapping_sub(8_i64)))) as u64);
            l.v476 = (l.dest.wrapping_add(134_i64));
            l.v291 = ((l.dest.wrapping_add(63_i64)) as i128);
            l.v292 = ((l.dest.wrapping_add(64_i64)) as i128);
            l.v293 = (fmax(&[(l.s1e as i64), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v294 = (0_i64 as u64);
            l.v295 = ((l.dest.wrapping_add(65_i64)) as i128);
            return Some(if ((l.v293 as i64) >= ((0.0_f64).to_bits() as i64)) { 711 } else { 712 });
        }
        711 => {
            l.v294 = ((l.v293 as i64) as u64);
            return Some(712);
        }
        712 => {
            l.v475 = ((l.dest.wrapping_add(66_i64)) as i128);
            l.v296 = (-1_i64 as u64);
            return Some(if ((l.v293 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 713 } else { 714 });
        }
        713 => {
            l.v296 = ((l.v294 as i64) as u64);
            return Some(714);
        }
        714 => {
            l.v474 = ((l.v295 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v292 as i64));
            let _ = (0_i64, (l.v291 as i64));
            let _ = ((l.dest.wrapping_add(126_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(262_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(133_i64)), ({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v296 as i64).wrapping_div(_d) } }));
            let _ = ((l.dest.wrapping_add(268_i64)), (1000000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v296 as i64).wrapping_rem(_d) } }))));
            return Some(if ((l.v290 as i64) >= (l.dest.wrapping_add(146_i64))) { 715 } else { 716 });
        }
        715 => {
            let _ = sub_172658(&[0_i64, ({ let _ = (0_i64, [(l.dest.wrapping_add(146_i64))]); 0_i64 }), 0_i64]);
            return Some(716);
        }
        716 => {
            let _ = (((l.dest.wrapping_add(145_i64)).wrapping_add(((248_i64.wrapping_mul((l.v290 as i64))).wrapping_add(228_i64)))), (l.v442 as i64));
            let _ = sub_9af9f0(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.dest.wrapping_add(134_i64)), l.v476);
            l.v297 = (0_i64 as i128);
            l.v298 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v299 = ((l.v474 as i64) as i128);
            let _ = ((l.dest.wrapping_add(66_i64)), (l.v475 as i64));
            let _ = ((l.dest.wrapping_add(65_i64)), (l.v299 as i64));
            let _ = ((l.dest.wrapping_add(64_i64)), (l.v298 as i64));
            let _ = ((l.dest.wrapping_add(63_i64)), (l.v297 as i64));
            return None;
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v192 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v192 = ((((((l.v192 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v192 as i64));
            return Some(if ((l.v192 as i64) != 0_i64) { 709 } else { 719 });
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part18(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_572170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v190 as i64), -1_i64])]) == 0_i64) { 721 } else { 723 });
        }
        721 => {
            l.v182 = ((l.v188.wrapping_add(((l.v189 as i64).wrapping_add(16_i64)))) as u64);
            l.v188 = (l.v188 as i64).wrapping_add(16_i64);
            return Some(704);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return None;
        }
        724 => {
            return Some(704);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(if ((l.dest.wrapping_add(165_i64)) == 0_i64) { 727 } else { 729 });
        }
        727 => {
            return None;
        }
        728 => {
            return Some(729);
        }
        729 => {
            l.v220 = ((l.a2.wrapping_add(4_i64)) as u32);
            l.v221 = (sub_109d660(&[({ let _ = (0_i64, [(l.dest.wrapping_add(166_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.dest.wrapping_add(167_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v223 = (l.dest.wrapping_add(162_i64));
            l.v224 = (l.dest.wrapping_add(163_i64));
            l.v225 = (_mm_cvtsi32_si128(&[((l.v221 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v226 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v225 as i64), (l.v225 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v227 = 0_i64;
            return Some(730);
        }
        730 => {
            return Some(if (2_i64 != 0_i64) { 731 } else { 749 });
        }
        731 => {
            l.v228 = ((l.v224 & (l.v221 as i64)) as u64);
            l.v229 = (_mm_loadu_si128(&[(l.v223.wrapping_add((l.v228 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v229 as i64), (l.v226 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(744);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(735);
        }
        735 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v224 & ((l.v228 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v220 as i64) == (l.v223.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 736 } else { 742 });
        }
        736 => {
            l.v307 = ((l.v223.wrapping_sub((0_i64.wrapping_sub(8_i64)))) as u64);
            l.v476 = (l.dest.wrapping_add(134_i64));
            l.v308 = ((l.dest.wrapping_add(63_i64)) as i128);
            l.v309 = ((l.dest.wrapping_add(64_i64)) as i128);
            l.v310 = ((l.dest.wrapping_add(65_i64)) as i128);
            l.v475 = ((l.dest.wrapping_add(66_i64)) as i128);
            l.v474 = ((l.v310 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v309 as i64));
            let _ = (0_i64, (l.v308 as i64));
            l.v311 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v307 as i64) >= (l.v311 as i64)) { 737 } else { 738 });
        }
        737 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(738);
        }
        738 => {
            l.v312 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v312.wrapping_add((248_i64.wrapping_mul((l.v307 as i64))))) != 0_i64) { 739 } else { 740 });
        }
        739 => {
            let _ = sub_572170(&[((0_i64.wrapping_mul((l.v307 as i64))).wrapping_add(l.v312)), 0_i64]);
            return Some(740);
        }
        740 => {
            return None;
        }
        741 => {
            return Some(742);
        }
        742 => {
            l.v231 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v231 = ((((((l.v231 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v231 as i64));
            return Some(if ((l.v231 as i64) != 0_i64) { 735 } else { 743 });
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v229 as i64), -1_i64])]) == 0_i64) { 745 } else { 747 });
        }
        745 => {
            l.v221 = ((l.v227.wrapping_add(((l.v228 as i64).wrapping_add(16_i64)))) as u64);
            l.v227 = (l.v227 as i64).wrapping_add(16_i64);
            return Some(730);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return None;
        }
        748 => {
            return Some(730);
        }
        749 => {
            return Some(750);
        }
        750 => {
            l.v128 = (l.dest.wrapping_add(146_i64));
            return Some(if (l.v128 == 0_i64) { 751 } else { 753 });
        }
        751 => {
            return None;
        }
        752 => {
            return Some(753);
        }
        753 => {
            l.v129 = ((l.a2.wrapping_add(4_i64)) as i32);
            l.v130 = (248_i64.wrapping_mul(l.v128));
            l.v131 = ((l.v128.wrapping_sub(1_i64)) as u64);
            l.m = (l.v130.wrapping_sub(24_i64));
            return Some(754);
        }
        754 => {
            return Some(if true { 755 } else { 769 });
        }
        755 => {
            l.v135 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v131 as i64) >= (l.v135 as i64)) { 757 } else { 758 });
        }
        756 => {
            l.m = (l.m as i64).wrapping_sub(248_i64);
            return Some(754);
        }
        757 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(758);
        }
        758 => {
            l.v136 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v136.wrapping_add(l.m)) == (l.v129 as i64)) { 759 } else { 765 });
        }
        759 => {
            return Some(if ((l.v136.wrapping_add((l.m.wrapping_sub(224_i64)))) != 0_i64) { 760 } else { 764 });
        }
        _ => None,
    }
}

// split-helper 20/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part19(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v16 = ((l.v136.wrapping_add((l.m.wrapping_sub(120_i64)))) as u64);
            return Some(if ((l.v16 as i64) >= 3_i64) { 761 } else { 763 });
        }
        761 => {
            return Some(34);
        }
        762 => {
            return Some(763);
        }
        763 => {
            l.v133 = (l.v136.wrapping_add((l.m.wrapping_sub(128_i64))));
            l.v134 = ((l.v16 as i64).wrapping_shl((7_i64 as u32)));
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(168_i64)))), 0_i64);
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(192_i64)))), 0_i64);
            l.v134 = (((((l.v134 as i64) >> 8) << 8) | (((l.v133.wrapping_add(512_i64)) as u8) as i64)));
            let _ = ((l.v133.wrapping_add(512_i64)), ((l.v16 as i64).wrapping_add(4_i64)));
            let _ = ((l.v136.wrapping_add((l.m.wrapping_sub(120_i64)))), (l.v134 & 3_i64));
            return Some(764);
        }
        764 => {
            let _ = sub_9af6c0(&[0_i64, 0_i64]);
            return Some(765);
        }
        765 => {
            l.v338 = ((if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v338 as i64) != 0_i64)) { 766 } else { 768 });
        }
        766 => {
            return None;
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(754);
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v441 = (l.a2.wrapping_add(8_i64));
            l.s1d = (l.a2.wrapping_add(16_i64));
            l.v142 = (l.a2.wrapping_add(24_i64));
            return Some(if (l.v142 == 0_i64) { 771 } else { 773 });
        }
        771 => {
            return Some(781);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v143 = (l.a2.wrapping_add(16_i64));
            l.v144 = (l.s1d.wrapping_add((4_i64.wrapping_mul(l.v142))));
            return Some(774);
        }
        774 => {
            return Some(if true { 775 } else { 787 });
        }
        775 => {
            l.v145 = (l.dest.wrapping_add(146_i64));
            return Some(if (l.v145 != 0_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(787);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(779);
        }
        779 => {
            return Some(if (0_i64 == l.v144) { 780 } else { 786 });
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(if (l.v441 != 0_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(783);
        }
        783 => {
            let _ = free(&[0_i64]);
            return Some(784);
        }
        784 => {
            return None;
        }
        785 => {
            return Some(786);
        }
        786 => {
            return Some(774);
        }
        787 => {
            l.v146 = (l.v143 as i32);
            l.v147 = (248_i64.wrapping_mul(l.v145));
            l.v148 = ((l.v145.wrapping_sub(1_i64)) as u64);
            l.v149 = (l.v147.wrapping_sub(24_i64));
            return Some(788);
        }
        788 => {
            return Some(if true { 789 } else { 802 });
        }
        789 => {
            l.v150 = ((l.dest.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v148 as i64) >= (l.v150 as i64)) { 790 } else { 791 });
        }
        790 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(791);
        }
        791 => {
            l.v151 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v151.wrapping_add(l.v149)) == (l.v146 as i64)) { 792 } else { 798 });
        }
        792 => {
            return Some(if ((l.v151.wrapping_add((l.v149.wrapping_sub(224_i64)))) != 0_i64) { 793 } else { 797 });
        }
        793 => {
            l.v16 = ((l.v151.wrapping_add((l.v149.wrapping_sub(120_i64)))) as u64);
            return Some(if ((l.v16 as i64) >= 3_i64) { 794 } else { 796 });
        }
        794 => {
            return Some(34);
        }
        795 => {
            return Some(796);
        }
        796 => {
            l.v152 = (l.v151.wrapping_add((l.v149.wrapping_sub(128_i64))));
            l.v153 = ((l.v16 as i64).wrapping_shl((7_i64 as u32)));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(168_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(192_i64)))), 0_i64);
            l.v153 = (((((l.v153 as i64) >> 8) << 8) | (((l.v152.wrapping_add(512_i64)) as u8) as i64)));
            let _ = ((l.v152.wrapping_add(512_i64)), ((l.v16 as i64).wrapping_add(4_i64)));
            let _ = ((l.v151.wrapping_add((l.v149.wrapping_sub(120_i64)))), (l.v153 & 3_i64));
            return Some(797);
        }
        797 => {
            let _ = sub_9af6c0(&[0_i64, 0_i64]);
            return Some(798);
        }
        798 => {
            l.v149 = (l.v149 as i64).wrapping_sub(248_i64);
            l.v338 = ((if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v338 as i64) != 0_i64)) { 799 } else { 801 });
        }
        799 => {
            return Some(779);
        }
        _ => None,
    }
}

// split-helper 21/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part20(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ba3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(788);
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(if (2_i64 != 0_i64) { 805 } else { 817 });
        }
        805 => {
            l.v12 = (l.dest.wrapping_add(146_i64));
            return Some(if (l.v12 == 0_i64) { 806 } else { 808 });
        }
        806 => {
            return None;
        }
        807 => {
            return Some(808);
        }
        808 => {
            l.v13 = (l.v12.wrapping_sub(1_i64));
            l.v14 = (l.dest.wrapping_add(145_i64));
            return Some(if ((l.v14.wrapping_add((248_i64.wrapping_mul(l.v13)))) == 0_i64) { 809 } else { 811 });
        }
        809 => {
            return Some(813);
        }
        810 => {
            return Some(811);
        }
        811 => {
            l.v15 = ((248_i64.wrapping_mul(l.v13)).wrapping_add(l.v14));
            l.v16 = ((l.v15.wrapping_add(104_i64)) as u64);
            return Some(if ((l.v16 as i64) < 3_i64) { 812 } else { 815 });
        }
        812 => {
            l.v10 = (l.v15.wrapping_add(96_i64));
            l.v11 = ((l.v16 as i64).wrapping_shl((7_i64 as u32)));
            let _ = ((l.v10.wrapping_add((l.v11.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v10.wrapping_add((l.v11.wrapping_add(168_i64)))), 0_i64);
            let _ = ((l.v10.wrapping_add((l.v11.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v10.wrapping_add((l.v11.wrapping_add(192_i64)))), 0_i64);
            l.v11 = (((((l.v11 as i64) >> 8) << 8) | (((l.v10.wrapping_add(512_i64)) as u8) as i64)));
            let _ = ((l.v10.wrapping_add(512_i64)), ((l.v16 as i64).wrapping_add(4_i64)));
            let _ = ((l.v15.wrapping_add(104_i64)), (l.v11 & 3_i64));
            return Some(813);
        }
        813 => {
            let _ = sub_9af6c0(&[0_i64, 0_i64]);
            return Some(804);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(34);
        }
        816 => {
            return Some(804);
        }
        817 => {
            return Some(818);
        }
        818 => {
            l.s1d = (l.a2.wrapping_add(16_i64));
            l.v232 = ((l.a2.wrapping_add(24_i64)) as u64);
            l.v233 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v232 as i64) != 0_i64) { 819 } else { 823 });
        }
        819 => {
            return Some(if (((l.v232 as i64) == 7_i64) && ({ let _ = ({ l.v234 = l.a2; (l.v234 as i64) }); ({ let _ = ({ l.v235 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32); (l.v235 as i64) }); ({ let _ = ({ l.a2 = l.v234; (l.a2 as i64) }); ((l.v235 as i64) == 0_i64) }) }) })) { 820 } else { 821 });
        }
        820 => {
            l.v232 = (0_i64 as u64);
            l.v236 = 0_i64;
            l.v237 = (0_i64 as i8);
            return Some(822);
        }
        821 => {
            l.v234 = l.a2;
            l.v236 = (l.a2.wrapping_add(8_i64));
            l.v237 = (1_i64 as i8);
            l.v233 = l.s1d;
            return Some(822);
        }
        822 => {
            return Some(824);
        }
        823 => {
            l.v234 = l.a2;
            l.v237 = (0_i64 as i8);
            l.v236 = 0_i64;
            return Some(824);
        }
        824 => {
            return Some(if (((l.v232 as i64) == (l.dest.wrapping_add(139_i64))) && (bcmp(&[0_i64, ({ let _ = (0_i64, [(l.dest.wrapping_add(138_i64))]); 0_i64 }), 0_i64]) == 0_i64)) { 825 } else { 828 });
        }
        825 => {
            return Some(if (l.v236 != 0_i64) { 826 } else { 827 });
        }
        826 => {
            let _ = free(&[0_i64]);
            return Some(827);
        }
        827 => {
            return Some(836);
        }
        828 => {
            return Some(if ((l.dest.wrapping_add(137_i64)) != 0_i64) { 829 } else { 830 });
        }
        829 => {
            let _ = free(&[({ let _ = (0_i64, [(l.dest.wrapping_add(138_i64))]); 0_i64 })]);
            return Some(830);
        }
        830 => {
            let _ = ((l.dest.wrapping_add(137_i64)), l.v236);
            let _ = ((l.dest.wrapping_add(138_i64)), l.v233);
            let _ = ((l.dest.wrapping_add(139_i64)), (l.v232 as i64));
            return Some(if (l.dest == 2_i64) { 831 } else { 834 });
        }
        831 => {
            return Some(if ((l.dest.wrapping_add(1536_i64)) != 0_i64) { 832 } else { 833 });
        }
        832 => {
            let _ = ((l.dest.wrapping_add(1536_i64)), 0_i64);
            let _ = sub_9ba3c0(&[l.dest]);
            return Some(833);
        }
        833 => {
            return Some(835);
        }
        834 => {
            let _ = sub_9a8c10(&[l.dest]);
            return Some(835);
        }
        835 => {
            return Some(836);
        }
        836 => {
            return Some(if (((if ((l.v234.wrapping_add(8_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) | (l.v237 as i64)) == 0_i64) { 837 } else { 839 });
        }
        837 => {
            return Some(783);
        }
        838 => {
            return Some(839);
        }
        839 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 22/22 | addr=0x9a2fc0 | source=crates/kr-audio/src/engine.rs:586 | blocks=840..850
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9a2fc0_part21(l: &mut Locals9A2FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ba3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(if (l.dest == 2_i64) { 842 } else { 846 });
        }
        842 => {
            return Some(if ((l.dest.wrapping_add(1536_i64)) != 0_i64) { 843 } else { 845 });
        }
        843 => {
            let _ = ((l.dest.wrapping_add(1536_i64)), 0_i64);
            return Some(844);
        }
        844 => {
            let _ = sub_9ba3c0(&[l.dest]);
            return Some(845);
        }
        845 => {
            return Some(847);
        }
        846 => {
            let _ = sub_9a8c10(&[l.dest]);
            return Some(847);
        }
        847 => {
            return None;
        }
        848 => {
            return Some(849);
        }
        849 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9a2fc0 | size=11657B | source=crates/kr-audio/src/engine.rs:586
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9a2fc0(mut dest: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = Locals9A2FC0 {
        a2,
        a3,
        a4,
        a5,
        dest,
        i: 0_i64,
        j: 0_u64,
        k: 0_i64,
        m: 0_i64,
        m128i_i64: 0_i64,
        s1: 0_i32,
        s1a: 0_u32,
        s1b: 0.0_f32,
        s1c: 0_u32,
        s1d: 0_i64,
        s1e: 0.0_f64,
        s1f: 0_i64,
        s1g: 0_u32,
        s1h: 0_i64,
        s1i: 0_u32,
        s1j: 0_i32,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i128,
        v107: 0_i64,
        v108: 0_i32,
        v109: 0.0_f32,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i8,
        v116: 0_u32,
        v117: 0_u64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_i128,
        v127: 0_i32,
        v128: 0_i64,
        v129: 0_i32,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_u32,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i32,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u32,
        v155: 0_i8,
        v156: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i128,
        v166: 0_i64,
        v167: 0_i32,
        v168: 0_u32,
        v169: 0_i64,
        v17: 0_u32,
        v170: 0_u64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_i128,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_u32,
        v182: 0_u64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_u64,
        v190: 0_i128,
        v192: 0_i32,
        v193: 0_u32,
        v194: 0_u32,
        v195: 0_u64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_i128,
        v202: 0_u64,
        v203: 0_i128,
        v204: 0_i128,
        v207: 0_i64,
        v208: 0_u32,
        v209: 0_u64,
        v21: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_i128,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_u32,
        v221: 0_u64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_i128,
        v23: 0_i128,
        v231: 0_i32,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i32,
        v236: 0_i64,
        v237: 0_i8,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i64,
        v247: 0_i128,
        v248: 0_i64,
        v249: 0_u64,
        v25: 0_u64,
        v250: 0_i128,
        v252: 0_i64,
        v253: 0_u64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i32,
        v257: 0_i32,
        v258: false,
        v259: 0_u64,
        v26: 0_i128,
        v260: 0_u64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_u64,
        v267: 0_i128,
        v268: 0_i128,
        v269: 0_i128,
        v270: 0_u64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v276: 0_u64,
        v277: 0_i64,
        v278: 0_u64,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_u64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i32,
        v290: 0_u64,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0.0_f64,
        v294: 0_u64,
        v295: 0_i128,
        v296: 0_u64,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i128,
        v30: 0_u32,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i8,
        v306: 0_i8,
        v307: 0_u64,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0_u64,
        v310: 0_i128,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_u64,
        v320: 0_u64,
        v321: 0_u64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_u64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i128,
        v331: 0_i64,
        v333: 0_u64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i128,
        v337: 0_i128,
        v338: false,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i32,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i32,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: false,
        v359: 0_i64,
        v36: 0_i128,
        v360: 0_i64,
        v361: 0_i64,
        v363: 0_i8,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i128,
        v372: 0_i64,
        v373: 0_u64,
        v374: 0_i32,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i32,
        v379: 0_i8,
        v38: 0_u64,
        v380: 0_i8,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_u64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_u64,
        v39: 0_i128,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i64,
        v394: 0_u64,
        v395: 0_i128,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_u64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i8,
        v406: 0_i64,
        v407: 0_i32,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: false,
        v412: 0_i64,
        v414: 0_i64,
        v415: 0_u64,
        v416: 0_i32,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i32,
        v420: false,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_u64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_u32,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_u64,
        v434: false,
        v435: false,
        v436: false,
        v437: 0_i64,
        v438: 0_i32,
        v439: 0_i64,
        v44: 0_u64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i32,
        v443: 0_i64,
        v444: 0_i32,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i64,
        v465: 0_i32,
        v466: 0_u32,
        v467: 0_u32,
        v468: 0_i128,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_u64,
        v472: 0_i64,
        v474: 0_i128,
        v475: 0_i128,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i128,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_u32,
        v57: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i128,
        v67: 0_i32,
        v68: 0_u32,
        v69: 0_u64,
        v7: 0_i32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_i128,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u8,
        v81: 0_i128,
        v82: 0_u32,
        v83: 0_i64,
        v84: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i128,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_i128,
        v94: 0_i64,
        v95: 0_i32,
        v96: 0_u32,
        v97: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9a2fc0_part0(&mut l, _pc),
            1 => sub_9a2fc0_part1(&mut l, _pc),
            2 => sub_9a2fc0_part2(&mut l, _pc),
            3 => sub_9a2fc0_part3(&mut l, _pc),
            4 => sub_9a2fc0_part4(&mut l, _pc),
            5 => sub_9a2fc0_part5(&mut l, _pc),
            6 => sub_9a2fc0_part6(&mut l, _pc),
            7 => sub_9a2fc0_part7(&mut l, _pc),
            8 => sub_9a2fc0_part8(&mut l, _pc),
            9 => sub_9a2fc0_part9(&mut l, _pc),
            10 => sub_9a2fc0_part10(&mut l, _pc),
            11 => sub_9a2fc0_part11(&mut l, _pc),
            12 => sub_9a2fc0_part12(&mut l, _pc),
            13 => sub_9a2fc0_part13(&mut l, _pc),
            14 => sub_9a2fc0_part14(&mut l, _pc),
            15 => sub_9a2fc0_part15(&mut l, _pc),
            16 => sub_9a2fc0_part16(&mut l, _pc),
            17 => sub_9a2fc0_part17(&mut l, _pc),
            18 => sub_9a2fc0_part18(&mut l, _pc),
            19 => sub_9a2fc0_part19(&mut l, _pc),
            20 => sub_9a2fc0_part20(&mut l, _pc),
            21 => sub_9a2fc0_part21(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=162 | chunks=5
#[allow(dead_code)]
struct Locals9B1B30 {
    a1: i64,
    a2: u64,
    dest: i64,
    m128i_i64: i64,
    si128: i128,
    src: i64,
    v10: u32,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i32,
    v105: i64,
    v106: i64,
    v107: i32,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: f64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u8,
    v117: f64,
    v118: i128,
    v119: i64,
    v120: i64,
    v121: i128,
    v123: i64,
    v124: i128,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i128,
    v132: i64,
    v133: u64,
    v134: i64,
    v135: i64,
    v136: i8,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i32,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i32,
    v147: i32,
    v148: i32,
    v149: f64,
    v15: i128,
    v150: i32,
    v151: u32,
    v152: i8,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i32,
    v159: i64,
    v16: i128,
    v160: i8,
    v162: i64,
    v163: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v17: i64,
    v18: i64,
    v19: u64,
    v20: i128,
    v22: i64,
    v23: i64,
    v24: u8,
    v25: i64,
    v26: bool,
    v27: u64,
    v28: u64,
    v29: i64,
    v3: u64,
    v30: u64,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: u64,
    v43: i64,
    v44: i32,
    v45: f64,
    v46: f32,
    v47: i8,
    v48: f64,
    v49: i32,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: f64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: i8,
    v69: i64,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i128,
    v73: i64,
    v74: i32,
    v75: i64,
    v76: f64,
    v77: i64,
    v78: i64,
    v79: i8,
    v8: i128,
    v80: i64,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: u64,
    v87: i64,
    v88: u64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: u64,
    v99: i64,
    x: i128,
}

// split-helper 1/5 | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b1b30_part0(l: &mut Locals9B1B30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9af390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9affd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v145 = 0_i64;
            l.v3 = (((l.a1.wrapping_add(73_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v3 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v5 = ((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64));
            l.v6 = (248_i64.wrapping_mul((l.a2 as i64)));
            return Some(if ((l.v5.wrapping_add((248_i64.wrapping_mul((l.a2 as i64))))) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (((l.a1.wrapping_add(96_i64)).wrapping_add(2_i64)) == 1_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_9af390(&[0_i64, ((0_i64.wrapping_add(91_i64)).wrapping_add(1_i64))]);
            l.v6 = (248_i64.wrapping_mul((l.a2 as i64)));
            let _ = (((l.a1.wrapping_add(91_i64)).wrapping_add(0_i64)), (l.v140 as i64));
            l.v7 = (_mm_loadu_si128(&[(l.x as i64)]) as i128);
            l.v8 = (_mm_loadu_si128(&[(l.v138 as i64)]) as i128);
            let _ = ((l.a1.wrapping_add(90_i64)), _mm_loadu_si128(&[(l.v139 as i64)]));
            let _ = ((l.a1.wrapping_add(89_i64)), (l.v8 as i64));
            let _ = ((l.a1.wrapping_add(88_i64)), (l.v7 as i64));
            return Some(7);
        }
        7 => {
            return Some(if (((l.a1.wrapping_add(79_i64)).wrapping_add(1_i64)) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return None;
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v108 = l.v6;
            l.v9 = (l.v6.wrapping_add(l.v5));
            l.v10 = ((l.v9.wrapping_add(224_i64)) as u32);
            l.v11 = (sub_109d660(&[((0_i64.wrapping_add(80_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(80_i64)).wrapping_add(1_i64)), 0_i64]) as u64);
            l.v13 = ((l.a1.wrapping_add(78_i64)).wrapping_add(0_i64));
            l.v14 = ((l.a1.wrapping_add(78_i64)).wrapping_add(1_i64));
            l.v15 = (_mm_cvtsi32_si128(&[((l.v11 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v16 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v15 as i64), (l.v15 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v17 = 0_i64;
            l.v18 = l.v108;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 20 });
        }
        12 => {
            l.v19 = ((l.v14 & (l.v11 as i64)) as u64);
            l.v20 = (_mm_loadu_si128(&[(l.v13.wrapping_add((l.v19 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v20 as i64), (l.v16 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(20);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v20 as i64), -1_i64])]) != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v11 = ((l.v17.wrapping_add(((l.v19 as i64).wrapping_add(16_i64)))) as u64);
            l.v17 = (l.v17 as i64).wrapping_add(16_i64);
            return Some(11);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(if true { 22 } else { 29 });
        }
        22 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v22 = (-416_i64.wrapping_mul((l.v14 & ((l.v19 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v10 as i64) == (l.v13.wrapping_add((l.v22.wrapping_sub(416_i64))))) { 23 } else { 25 });
        }
        23 => {
            return Some(29);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(16);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(21);
        }
        29 => {
            l.v23 = (l.v22.wrapping_add(l.v13));
            return Some(if ((l.v23.wrapping_sub(408_i64)) > 1_i64) { 30 } else { 32 });
        }
        30 => {
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v24 = ((l.v23.wrapping_sub(8_i64)) as u8);
            l.v116 = ((l.v24 as i64) as u8);
            return Some(if ((l.v9.wrapping_add(216_i64)) != 255_i64) { 33 } else { 53 });
        }
        33 => {
            l.v163 = (((((l.v163 as i64) >> 32) << 32) | (((l.v9.wrapping_add(200_i64)) as u32) as i64)));
            l.v162 = (l.v9.wrapping_add(192_i64));
            let _ = sub_9affd0(&[0_i64, (0_i64.wrapping_add(88_i64)), 0_i64, (0_i64.wrapping_add(204_i64)), 0_i64, 0_i64, 0_i64]);
            l.v3 = (((l.a1.wrapping_add(73_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.x as i64) <= ((0.02_f64).to_bits() as i64)) { 34 } else { 36 });
        }
        34 => {
            l.v26 = (0_i64 != 0_i64);
            l.v18 = l.v108;
            return Some(54);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v18 = l.v108;
            return Some(if ((l.a2 as i64) >= (l.v3 as i64)) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_172658(&[0_i64, ((0_i64.wrapping_add(73_i64)).wrapping_add(0_i64)), 0_i64]);
            return Some(38);
        }
        38 => {
            l.v25 = ((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64));
            return Some(if (((l.v24 as i64) | (l.v25.wrapping_add((l.v108.wrapping_add(244_i64))))) == 0_i64) { 39 } else { 52 });
        }
        39 => {
            return Some(if ((l.v3 as i64) >= 4_i64) { 40 } else { 46 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b1b30_part1(l: &mut Locals9B1B30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let log10f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1800e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_573f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9afd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b0710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b2a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b2d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (((l.v3 as i64) & -4_i64) as u64);
            l.v29 = (l.v25.wrapping_add(904_i64));
            l.v30 = (((l.v3 as i64) & -4_i64) as u64);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            return Some(41);
        }
        41 => {
            l.v33 = (_mm_cmpeq_epi32(&[_mm_unpacklo_epi64(&[_mm_loadl_epi64(&[(l.v29.wrapping_sub(744_i64))]), _mm_loadl_epi64(&[(l.v29.wrapping_sub(31_i64))])]), 0_i64]) as i128);
            l.v31 = (_mm_sub_epi64(&[(l.v31 as i64), _mm_xor_si128(&[_mm_and_si128(&[_mm_shuffle_epi32(&[(l.v33 as i64), 177_i64]), (l.v33 as i64)]), -1_i64])]) as i128);
            l.v34 = (_mm_cmpeq_epi32(&[_mm_unpacklo_epi64(&[_mm_loadl_epi64(&[(l.v29.wrapping_sub(248_i64))]), _mm_loadl_epi64(&[l.v29])]), 0_i64]) as i128);
            l.v32 = (_mm_sub_epi64(&[(l.v32 as i64), _mm_xor_si128(&[_mm_and_si128(&[_mm_shuffle_epi32(&[(l.v34 as i64), 177_i64]), (l.v34 as i64)]), -1_i64])]) as i128);
            l.v29 = (l.v29 as i64).wrapping_add(62_i64);
            l.v30 = ((l.v30 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v30 as i64) != 0_i64) { 41 } else { 42 });
        }
        42 => {
            l.v35 = (_mm_add_epi64(&[(l.v32 as i64), (l.v31 as i64)]) as i128);
            l.v28 = ((_mm_add_epi64(&[_mm_shuffle_epi32(&[(l.v35 as i64), 238_i64]), (l.v35 as i64)]).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v3 as i64) == (l.v27 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(50);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(47);
        }
        46 => {
            l.v27 = (0_i64 as u64);
            l.v28 = (0_i64 as u64);
            return Some(47);
        }
        47 => {
            l.v36 = (((l.v3 as i64).wrapping_sub((l.v27 as i64))) as u64);
            l.v37 = ((248_i64.wrapping_mul((l.v27 as i64))).wrapping_add((l.v25.wrapping_add(160_i64))));
            return Some(48);
        }
        48 => {
            l.v28 = ((l.v28 as i64).wrapping_sub(((if (l.v37 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))) as u64);
            l.v37 = (l.v37 as i64).wrapping_add(31_i64);
            l.v36 = (l.v36 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v36 as i64) != 0_i64) { 48 } else { 49 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v26 = ((if ((l.v28 as i64) < 16_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(54);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v26 = (0_i64 != 0_i64);
            return Some(54);
        }
        54 => {
            return Some(if ((l.a2 as i64) >= (l.v3 as i64)) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(56);
        }
        56 => {
            l.v38 = l.v18;
            let _ = sub_9afd60(&[0_i64, 0_i64, (0_i64.wrapping_add(((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64)))), 0_i64]);
            l.v41 = (((l.a1.wrapping_add(73_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v41 as i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(58);
        }
        58 => {
            l.si128 = (_mm_loadl_epi64(&[(l.x as i64)]) as i128);
            l.v124 = (((l.x as i64).wrapping_add(1_i64)) as i128);
            l.v43 = (l.v38.wrapping_add(((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64))));
            l.v44 = (_mm_cvtsi128_si32(&[(l.si128 as i64)]) as i32);
            l.v118 = ((l.si128 as i64) as i128);
            return Some(if ((((l.v44 as i64) >= 0_i64) && ((((l.v44 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)) < 2130706432_i64)) || (((l.v44 as i64).wrapping_sub(1_i64)) < 8388607_i64)) { 59 } else { 60 });
        }
        59 => {
            let _ = ((l.v45 as i64), log10f(&[0_i64]));
            l.si128 = (_mm_load_si128(&[(l.v118 as i64)]) as i128);
            let _ = ((l.v45 as i64), fmaxf(&[((l.v45 as i64).wrapping_mul(((20.0_f64).to_bits() as i64))), ((-60.0_f64).to_bits() as i64)]));
            return Some(61);
        }
        60 => {
            let _ = ((l.v45 as i64), 3262119936_i64);
            return Some(61);
        }
        61 => {
            l.v46 = ((l.v43.wrapping_add(232_i64)) as f32);
            l.v47 = ((l.v43.wrapping_add(244_i64)) as i8);
            l.v39 = (((((l.v39 as i64) >> 8) << 8) | (((if ((l.v47 as i64) != (l.v116 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v48 = ((l.v43.wrapping_add(176_i64)) as f64);
            l.v49 = ((l.v23.wrapping_sub(24_i64)) as i32);
            l.v50 = (l.v23.wrapping_sub(40_i64));
            l.v51 = _InterlockedIncrement64(&[l.v50]);
            return Some(if ((((if (l.v51 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v47 as i64), (l.v116 as i64)])) | (if (l.v51 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(153);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if ((l.v23.wrapping_sub(64_i64)) != 0_i64) { 65 } else { 155 });
        }
        65 => {
            l.v40 = (l.v23.wrapping_sub(56_i64));
            l.v50 = (l.v23.wrapping_sub(48_i64));
            l.v52 = 1_i64;
            l.v53 = (l.v23.wrapping_sub(40_i64));
            l.v54 = (l.v23.wrapping_sub(32_i64));
            return Some(if ((l.a1.wrapping_add(0_i64)) != 2_i64) { 66 } else { 154 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v55 = ((l.v47 as i64) | l.v39);
            l.v56 = (fmax(&[(l.v48 as i64), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v117 = ((l.v48 as i64) as f64);
            return Some(if (!((l.v26 as i64) != 0_i64)) { 68 } else { 76 });
        }
        68 => {
            let _ = (((l.x as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.x as i64).wrapping_add(1_i64)), (l.v56 as i64));
            let _ = (((l.v138 as i64).wrapping_add(0_i64)), 0_i64);
            l.v141 = (2_i64.wrapping_sub(l.v55));
            l.v142 = 0_i64;
            l.v143 = 2_i64;
            l.v144 = -1_i64;
            l.v146 = (7_i64 as i32);
            l.v147 = ((((l.v45 as i64) as u32) as i64) as i32);
            l.v148 = (7_i64 as i32);
            l.v149 = ((l.v46 as i64) as f64);
            l.v150 = (7_i64 as i32);
            l.v151 = ((_mm_shuffle_ps(&[(l.si128 as i64), (l.si128 as i64), 85_i64]).wrapping_add(0_i64)) as u32);
            l.v152 = (0_i64 as i8);
            l.v153 = l.v52;
            l.v154 = l.v40;
            l.v155 = l.v50;
            l.v156 = l.v53;
            l.v157 = l.v54;
            l.v158 = ((l.v49 as i64) as i32);
            let _ = sub_573f00(&[0_i64, 0_i64]);
            l.v57 = l.v162;
            return Some(if (l.v162 != 0_i64) { 69 } else { 73 });
        }
        69 => {
            l.v58 = l.v163;
            let _ = memcpy(&[l.dest, l.src, ({ let _ = (0_i64, [l.dest]); 0_i64 })]);
            let _ = sub_9b2a80(&[0_i64, ((0_i64.wrapping_add(56_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(if (l.v162 == 1_i64) { 70 } else { 71 });
        }
        70 => {
            l.v160 = (0_i64 as i8);
            l.v159 = 0_i64;
            let _ = sub_9b0710(&[0_i64]);
            return Some(72);
        }
        71 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(72);
        }
        72 => {
            return Some(74);
        }
        73 => {
            l.v160 = (1_i64 as i8);
            l.v159 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(140);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v120 = l.v50;
            l.v112 = l.v53;
            l.v115 = l.v54;
            l.v114 = l.v40;
            l.v107 = ((((l.v45 as i64) as u32) as i64) as i32);
            l.v113 = l.v52;
            l.v110 = ((l.v46 as i64) as f64);
            l.v119 = (2_i64.wrapping_sub(l.v55));
            l.v109 = (l.v56 as i64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 77 } else { 78 });
        }
        77 => {
            l.v64 = __readfsqword(&[4294967272_i64]);
            l.v65 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(79);
        }
        78 => {
            l.v64 = sub_1846ab0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_sub(l.v55)), 0_i64, 0_i64]);
            let _ = __writefsqword(&[4294967280_i64, (l.v65 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(79);
        }
        79 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v64.wrapping_add(1_i64))]);
            l.v129 = 7_i64;
            l.v126 = 0_i64;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v134 = 128_i64;
            l.v135 = 128_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v132 = l.v64;
            l.v133 = ((l.v65 as i64) as u64);
            l.v136 = (1_i64 as i8);
            let _ = sub_9b2d90(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v124 as i64), (l.v124 as i64), 85_i64]); 0_i64 })]);
            l.v111 = ((l.v138 as i64).wrapping_add(0_i64));
            l.v121 = ((l.x as i64) as i128);
            let _ = sub_1800e0(&[0_i64]);
            let _ = (l.v127, (l.v121 as i64));
            l.v128 = 1_i64;
            l.v66 = ((l.a1.wrapping_add(61_i64)).wrapping_add(0_i64));
            l.v67 = _InterlockedIncrement64(&[l.v66]);
            return Some(if (!((((if (l.v67 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v68 as i64)) | (if (l.v67 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 80 } else { 152 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b1b30_part2(l: &mut Locals9B1B30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_32de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5721f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_572f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b2f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b3300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_5721f0(&[0_i64, 0_i64, 0_i64, ((0_i64.wrapping_add(61_i64)).wrapping_add(1_i64))]);
            l.v69 = l.v165;
            let _ = sub_572f70(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v66.wrapping_add(16_i64))]); 0_i64 })]);
            let _ = sub_32de50(&[0_i64, ((0_i64.wrapping_add(33_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.x as i64).wrapping_add(0_i64)) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_9b2f40(&[0_i64]);
            let _ = sub_9b3300(&[0_i64]);
            l.v70 = l.v115;
            l.v71 = l.v112;
            l.v72 = ((l.v118 as i64) as i128);
            l.v73 = l.v114;
            l.v74 = ((l.v107 as i64) as i32);
            l.v75 = l.v113;
            l.v76 = ((l.v110 as i64) as f64);
            l.v77 = l.v109;
            l.v78 = l.v111;
            return Some(137);
        }
        82 => {
            l.v123 = l.v69;
            let _ = (((l.v121 as i64).wrapping_add(0_i64)), (l.v49 as i64));
            l.v125 = (_mm_loadu_si128(&[((l.x as i64).wrapping_add(1_i64))]) as i128);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v79 = (((l.a1.wrapping_add(35_i64)).wrapping_add(12_i64)) as i8);
            l.m128i_i64 = (l.a1.wrapping_add(36_i64));
            return Some(if ((l.v79 as i64) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = (((l.x as i64).wrapping_add(0_i64)), l.m128i_i64);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(84);
        }
        84 => {
            l.v80 = ((l.a1.wrapping_add(36_i64)).wrapping_add(0_i64));
            l.v81 = (((l.a1.wrapping_add(36_i64)).wrapping_add(1_i64)) as u64);
            l.v82 = ((l.a1.wrapping_add(37_i64)).wrapping_add(0_i64));
            return Some(if ((l.v81 as i64) != l.v82) { 85 } else { 87 });
        }
        85 => {
            return Some(102);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v83 = (l.v80.wrapping_add(16_i64));
            let _ = (((l.a1.wrapping_add(37_i64)).wrapping_add(0_i64)), l.v83);
            return Some(if (l.v82 != l.v83) { 89 } else { 104 });
        }
        89 => {
            l.v80 = ((l.a1.wrapping_add(36_i64)).wrapping_add(0_i64));
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 103 });
        }
        91 => {
            l.v84 = ((l.v80.wrapping_add(33_i64)) as u64);
            l.v85 = (0_i64 as u64);
            return Some(if ((l.v81 as i64) >= (l.v84 as i64)) { 92 } else { 93 });
        }
        92 => {
            l.v85 = ((l.v80.wrapping_add(33_i64)) as u64);
            return Some(93);
        }
        93 => {
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v80.wrapping_add(32_i64)).wrapping_add((1200_i64.wrapping_mul(((l.v81 as i64).wrapping_sub((l.v85 as i64)))))))]); 0_i64 }), 0_i64]);
            return Some(if (0_i64 >= ((2_i64.wrapping_mul((l.v84 as i64))).wrapping_sub(1_i64))) { 94 } else { 95 });
        }
        94 => {
            l.v81 = (0_i64 as u64);
            return Some(95);
        }
        95 => {
            let _ = (l.v80, (l.v81 as i64));
            let _ = (((l.a1.wrapping_add(36_i64)).wrapping_add(1_i64)), (l.v81 as i64));
            return Some(if (((l.x as i64).wrapping_add(0_i64)) == 2_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(103);
        }
        97 => {
            return Some(98);
        }
        98 => {
            let _ = sub_9b2f40(&[0_i64]);
            l.v82 = l.v83;
            return Some(if ((l.v81 as i64) == l.v83) { 99 } else { 101 });
        }
        99 => {
            return Some(88);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v83 = l.v82;
            return Some(90);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v87 = (l.a1.wrapping_add(34_i64));
            return Some(if (((l.a1.wrapping_add(33_i64)).wrapping_add(12_i64)) != 0_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = (((l.x as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(34_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(106);
        }
        106 => {
            l.v88 = (((l.a1.wrapping_add(34_i64)).wrapping_add(1_i64)) as u64);
            l.v89 = (((l.a1.wrapping_add(35_i64)).wrapping_add(0_i64)) as u64);
            l.v90 = ((l.v89 as i64).wrapping_sub((l.v88 as i64)));
            l.v91 = l.v123;
            l.v92 = (l.v87.wrapping_add(0_i64));
            l.v93 = ((l.v87.wrapping_add(0_i64)).wrapping_add(264_i64));
            return Some(if ((l.v89 as i64) < (l.v88 as i64)) { 107 } else { 108 });
        }
        107 => {
            l.v90 = (((l.v89 as i64).wrapping_sub((l.v88 as i64))).wrapping_add((2_i64.wrapping_mul(l.v93))));
            return Some(108);
        }
        108 => {
            return Some(if (l.v90 != l.v93) { 109 } else { 111 });
        }
        109 => {
            return Some(118);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v94 = (l.v92 as u64);
            let _ = (((l.a1.wrapping_add(34_i64)).wrapping_add(1_i64)), l.v92);
            l.v95 = ((l.v89 as i64).wrapping_sub((l.v94 as i64)));
            l.v92 = (l.v87.wrapping_add(0_i64));
            l.v96 = ((l.v87.wrapping_add(0_i64)).wrapping_add(264_i64));
            return Some(if ((l.v89 as i64) < (l.v94 as i64)) { 112 } else { 113 });
        }
        112 => {
            l.v95 = (((l.v89 as i64).wrapping_sub((l.v94 as i64))).wrapping_add((2_i64.wrapping_mul(l.v96))));
            return Some(113);
        }
        113 => {
            return Some(if (l.v95 == l.v96) { 114 } else { 117 });
        }
        114 => {
            l.v70 = l.v115;
            l.v71 = l.v112;
            l.v72 = ((l.v118 as i64) as i128);
            l.v49 = (((l.v121 as i64).wrapping_add(0_i64)) as i32);
            l.v78 = l.v111;
            l.v73 = l.v114;
            l.v74 = ((l.v107 as i64) as i32);
            l.v75 = l.v113;
            l.v76 = ((l.v110 as i64) as f64);
            l.v77 = l.v109;
            return Some(if (l.v91 != 2_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(116);
        }
        116 => {
            return Some(123);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v97 = ((l.v92.wrapping_add(32_i64)) as u64);
            l.v98 = ((l.v92.wrapping_add(33_i64)) as u64);
            return Some(if ((l.v89 as i64) < (l.v98 as i64)) { 119 } else { 120 });
        }
        119 => {
            l.v98 = (0_i64 as u64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b1b30_part3(l: &mut Locals9B1B30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_199720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b0710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b3300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b35f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b36b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v99 = (1216_i64.wrapping_mul(((l.v89 as i64).wrapping_sub((l.v98 as i64)))));
            let _ = (((l.v97 as i64).wrapping_add(l.v99)), (l.v125 as i64));
            let _ = (((l.v97 as i64).wrapping_add((l.v99.wrapping_add(16_i64)))), l.v91);
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v97 as i64).wrapping_add((l.v99.wrapping_add(24_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            l.v100 = (((l.v89 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v89 as i64) >= ((2_i64.wrapping_mul((l.v92.wrapping_add(33_i64)))).wrapping_sub(1_i64))) { 121 } else { 122 });
        }
        121 => {
            l.v100 = (0_i64 as u64);
            return Some(122);
        }
        122 => {
            let _ = ((l.v92.wrapping_add(16_i64)), (l.v100 as i64));
            let _ = (((l.a1.wrapping_add(35_i64)).wrapping_add(0_i64)), (l.v100 as i64));
            l.v70 = l.v115;
            l.v71 = l.v112;
            l.v72 = ((l.v118 as i64) as i128);
            l.v49 = (((l.v121 as i64).wrapping_add(0_i64)) as i32);
            l.v78 = l.v111;
            l.v73 = l.v114;
            l.v74 = ((l.v107 as i64) as i32);
            l.v75 = l.v113;
            l.v76 = ((l.v110 as i64) as f64);
            l.v77 = l.v109;
            return Some(123);
        }
        123 => {
            return Some(if (l.v167 != 0_i64) { 124 } else { 136 });
        }
        124 => {
            l.v162 = l.v167;
            l.v101 = l.v70;
            l.v102 = l.v73;
            l.v103 = l.v75;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.x as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.x as i64).wrapping_add(1_i64)), l.v109);
            let _ = (((l.v138 as i64).wrapping_add(0_i64)), 0_i64);
            l.v141 = l.v119;
            l.v142 = 0_i64;
            l.v143 = 2_i64;
            l.v144 = -1_i64;
            l.v146 = (7_i64 as i32);
            l.v147 = ((l.v107 as i64) as i32);
            l.v148 = (7_i64 as i32);
            l.v149 = ((l.v110 as i64) as f64);
            l.v150 = (7_i64 as i32);
            l.v151 = ((_mm_shuffle_ps(&[(l.v118 as i64), (l.v118 as i64), 85_i64]).wrapping_add(0_i64)) as u32);
            l.v152 = (0_i64 as i8);
            l.v153 = l.v103;
            l.v154 = l.v102;
            l.v155 = l.v120;
            l.v156 = l.v112;
            l.v157 = l.v101;
            l.v158 = ((l.v49 as i64) as i32);
            let _ = sub_9b36b0(&[0_i64]);
            l.v59 = l.v111;
            let _ = sub_9b3300(&[0_i64]);
            l.v60 = l.v108;
            l.v61 = (((l.a1.wrapping_add(73_i64)).wrapping_add(0_i64)) as u64);
            return Some(if (l.v159 != 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(142);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((l.a2 as i64) >= (l.v61 as i64)) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(130);
        }
        130 => {
            l.v104 = ((((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64)).wrapping_add((l.v60.wrapping_add(220_i64)))) as i32);
            let _ = sub_9af6c0(&[l.a1, (l.a2 as i64)]);
            l.v105 = ((l.a1.wrapping_add(76_i64)).wrapping_add(0_i64));
            return Some(if (l.v105 == ((l.a1.wrapping_add(75_i64)).wrapping_add(0_i64))) { 131 } else { 132 });
        }
        131 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(75_i64))]);
            return Some(132);
        }
        132 => {
            l.v106 = ((l.a1.wrapping_add(75_i64)).wrapping_add(1_i64));
            let _ = ((l.v106.wrapping_add((8_i64.wrapping_mul(l.v105)))), 3_i64);
            let _ = ((l.v106.wrapping_add(((8_i64.wrapping_mul(l.v105)).wrapping_add(4_i64)))), (l.v104 as i64));
            let _ = (((l.a1.wrapping_add(76_i64)).wrapping_add(0_i64)), (l.v105.wrapping_add(1_i64)));
            return Some(if ((l.v59 != 0_i64) && (_InterlockedDecrement64(&[l.v59]) == 0_i64)) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_1cf6440(&[0_i64]);
            return Some(134);
        }
        134 => {
            return None;
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = (((l.x as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.x as i64).wrapping_add(1_i64)), l.v77);
            let _ = (((l.v138 as i64).wrapping_add(0_i64)), 0_i64);
            l.v141 = l.v119;
            l.v142 = 0_i64;
            l.v143 = 2_i64;
            l.v144 = -1_i64;
            l.v146 = (7_i64 as i32);
            l.v147 = ((l.v74 as i64) as i32);
            l.v148 = (7_i64 as i32);
            l.v149 = ((l.v76 as i64) as f64);
            l.v150 = (7_i64 as i32);
            l.v151 = ((_mm_shuffle_ps(&[(l.v72 as i64), (l.v72 as i64), 85_i64]).wrapping_add(0_i64)) as u32);
            l.v152 = (0_i64 as i8);
            l.v153 = l.v75;
            l.v154 = l.v73;
            l.v155 = l.v120;
            l.v156 = l.v71;
            l.v157 = l.v70;
            l.v158 = ((l.v49 as i64) as i32);
            let _ = sub_9b35f0(&[0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v78]) == 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_1cf6440(&[0_i64]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v59 = 0_i64;
            l.v60 = l.v108;
            l.v61 = (((l.a1.wrapping_add(73_i64)).wrapping_add(0_i64)) as u64);
            return Some(if (l.v159 != 0_i64) { 141 } else { 150 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if ((l.a2 as i64) >= (l.v61 as i64)) { 143 } else { 144 });
        }
        143 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(144);
        }
        144 => {
            l.v62 = (((l.a1.wrapping_add(72_i64)).wrapping_add(1_i64)).wrapping_add(l.v60));
            l.v63 = (l.v62.wrapping_add(160_i64));
            return Some(if ((l.v63 != 0_i64) && (_InterlockedDecrement64(&[l.v63]) == 0_i64)) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_1cf6440(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v62.wrapping_add(160_i64))]); 0_i64 })]);
            return Some(146);
        }
        146 => {
            let _ = ((l.v62.wrapping_add(160_i64)), l.v59);
            let _ = _mm_storel_ps(&[(l.v62.wrapping_add(168_i64)), (l.v124 as i64)]);
            return Some(if (l.v62 != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_9b0710(&[0_i64]);
            return Some(148);
        }
        148 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = _mm_storel_ps(&[(l.v62.wrapping_add(236_i64)), (l.v118 as i64)]);
            let _ = ((l.v62.wrapping_add(152_i64)), (l.v117 as i64));
            let _ = ((l.v62.wrapping_add(176_i64)), 0_i64);
            return None;
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(128);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            let _ = BUG(&[]);
            return Some(154);
        }
        154 => {
            return Some(159);
        }
        155 => {
            l.v52 = 0_i64;
            l.v53 = (l.v23.wrapping_sub(40_i64));
            l.v54 = (l.v23.wrapping_sub(32_i64));
            return Some(if ((l.a1.wrapping_add(0_i64)) != 2_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(67);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if (_InterlockedDecrement64(&[l.v53]) == 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x9b1b30 | source=crates/kr-audio/src/engine.rs:738 | blocks=160..162
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b1b30_part4(l: &mut Locals9B1B30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1bc1030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_1bc1030(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(161);
        }
        161 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9b1b30 | size=3906B | source=crates/kr-audio/src/engine.rs:738
// attributed_module=kr_audio::engine | attr_crate=kr-audio | attr_source=crates/kr-audio/src/engine.rs:738 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9b1b30(mut a1: i64, mut a2: u64) {
    let mut l = Locals9B1B30 {
        a1,
        a2,
        dest: 0_i64,
        m128i_i64: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_u32,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i32,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0.0_f64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u8,
        v117: 0.0_f64,
        v118: 0_i128,
        v119: 0_i64,
        v120: 0_i64,
        v121: 0_i128,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i8,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i32,
        v147: 0_i32,
        v148: 0_i32,
        v149: 0.0_f64,
        v15: 0_i128,
        v150: 0_i32,
        v151: 0_u32,
        v152: 0_i8,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i32,
        v159: 0_i64,
        v16: 0_i128,
        v160: 0_i8,
        v162: 0_i64,
        v163: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u8,
        v25: 0_i64,
        v26: false,
        v27: 0_u64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_u64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0.0_f64,
        v46: 0.0_f32,
        v47: 0_i8,
        v48: 0.0_f64,
        v49: 0_i32,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0.0_f64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i64,
        v76: 0.0_f64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_u64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v98: 0_u64,
        v99: 0_i64,
        x: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9b1b30_part0(&mut l, _pc),
            1 => sub_9b1b30_part1(&mut l, _pc),
            2 => sub_9b1b30_part2(&mut l, _pc),
            3 => sub_9b1b30_part3(&mut l, _pc),
            4 => sub_9b1b30_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x9af9f0 | size=873B | source=crates/kr-audio/src/engine.rs:818
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9af9f0(mut a1: i64, mut a2: u64, mut a3: i8) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: f32 = 0.0_f32;
    let mut v15: i128 = 0_i128;
    let mut v16: i32 = 0_i32;
    let mut v17: f32 = 0.0_f32;
    let mut v18: f32 = 0.0_f32;
    let mut v19: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: f32 = 0.0_f32;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: f32 = 0.0_f32;
    let mut v28: f32 = 0.0_f32;
    let mut v29: i64 = 0_i64;
    let mut v3: i32 = 0_i32;
    let mut v31: f32 = 0.0_f32;
    let mut v32: u64 = 0_u64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v4: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut x: f32 = 0.0_f32;
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let log10f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9afd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a1.wrapping_add(1168_i64)) as u64);
                _pc = if ((a2 as i64) >= (v4 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v7 = ((a1.wrapping_add(1160_i64)).wrapping_add((248_i64.wrapping_mul((a2 as i64)))));
                result = sub_9afd60(&[0_i64, 0_i64, 0_i64, (if (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v7.wrapping_add(160_i64))]); 0_i64 }) != 0_i64) { 1_i64 } else { 0_i64 })]);
                _pc = if ((a3 as i64) != 0_i64) { 3 } else { 7 };
            }
            3 => {
                v9 = (a1.wrapping_add(1008_i64));
                v34 = ((a1.wrapping_add(1032_i64)) as i128);
                v33 = ((a1.wrapping_add(1016_i64)) as i128);
                v10 = ((a1.wrapping_add(1048_i64)) as i32);
                v26 = ((a1.wrapping_add(1060_i64)) as i32);
                result = (a1.wrapping_add(1052_i64));
                v25 = result;
                v11 = (a1.wrapping_add(1064_i64));
                v12 = ((a1.wrapping_add(1072_i64)) as i32);
                v3 = ((a1.wrapping_add(1076_i64)) as i32);
                v13 = v7;
                _pc = if (v7 == 0_i64) { 4 } else { 6 };
            }
            4 => {
                return result;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 11;
            }
            7 => {
                v12 = (0_i64 as i32);
                v11 = 0_i64;
                v10 = (0_i64 as i32);
                v9 = 0_i64;
                v13 = v7;
                _pc = if (v7 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                return result;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v14 = ((v31 as i64) as f32);
                v15 = ((v32 as i64) as i128);
                _pc = if (fabs(&[((x as i64).wrapping_sub((v7.wrapping_add(236_i64))))]) > ((0.000099999997_f64).to_bits() as i64)) { 12 } else { 19 };
            }
            12 => {
                v16 = (_mm_cvtsi128_si32(&[(((x as i64) as u32) as i64)]) as i32);
                v28 = ((x as i64) as f32);
                _pc = if ((((v16 as i64) >= 0_i64) && ((((v16 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)) < 2130706432_i64)) || (((v16 as i64).wrapping_sub(1_i64)) < 8388607_i64)) { 13 } else { 14 };
            }
            13 => {
                v29 = v9;
                v27 = ((v31 as i64) as f32);
                v35 = ((v32 as i64) as i128);
                v17 = (log10f(&[(x as i64)]) as f32);
                v15 = ((v35 as i64) as i128);
                v14 = ((v27 as i64) as f32);
                v9 = v29;
                v18 = (fmaxf(&[((v17 as i64).wrapping_mul(((20.0_f64).to_bits() as i64))), ((-60.0_f64).to_bits() as i64)]) as f32);
                _pc = 15;
            }
            14 => {
                v18 = (((-60.0_f64).to_bits() as i64) as f32);
                _pc = 15;
            }
            15 => {
                v19 = ((v7.wrapping_add(8_i64)) as u64);
                _pc = if ((v19 as i64) >= 3_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 28;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v20 = ((v19 as i64).wrapping_shl((7_i64 as u32)));
                let _ = ((v13.wrapping_add((v20.wrapping_add(128_i64)))), v9);
                v21 = ((v34 as i64) as i128);
                let _ = ((v13.wrapping_add((v20.wrapping_add(136_i64)))), (v33 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(152_i64)))), (v21 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(168_i64)))), (v10 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(172_i64)))), v25);
                let _ = ((v13.wrapping_add((v20.wrapping_add(180_i64)))), (v26 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(184_i64)))), v11);
                let _ = ((v13.wrapping_add((v20.wrapping_add(192_i64)))), (v12 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(196_i64)))), (v3 as i64));
                let _ = ((v13.wrapping_add((v20.wrapping_add(200_i64)))), 7_i64);
                let _ = ((v13.wrapping_add((v20.wrapping_add(204_i64)))), (v18 as i64));
                v20 = (((((v20 as i64) >> 8) << 8) | (((v13.wrapping_add(512_i64)) as u8) as i64)));
                let _ = ((v13.wrapping_add(512_i64)), ((v19 as i64).wrapping_add(4_i64)));
                let _ = ((v7.wrapping_add(8_i64)), (v20 & 3_i64));
                let _ = ((v7.wrapping_add(236_i64)), (v28 as i64));
                _pc = 19;
            }
            19 => {
                result = (v7.wrapping_add(160_i64));
                _pc = if (result != 0_i64) { 20 } else { 23 };
            }
            20 => {
                v22 = ((_mm_shuffle_ps(&[(v15 as i64), (v15 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
                _pc = if ((fabs(&[(((v15 as i64).wrapping_add(0_i64)).wrapping_sub((v7.wrapping_add(168_i64))))]) > ((0.050000001_f64).to_bits() as i64)) || (fabs(&[((v22 as i64).wrapping_sub((v7.wrapping_add(172_i64))))]) > ((0.050000001_f64).to_bits() as i64))) { 21 } else { 22 };
            }
            21 => {
                let _ = ((result.wrapping_add(16_i64)), ((v15 as i64).wrapping_add(0_i64)));
                let _ = ((result.wrapping_add(20_i64)), (v22 as i64));
                let _ = _InterlockedIncrement(&[(result.wrapping_add(24_i64))]);
                let _ = _mm_storel_ps(&[(v7.wrapping_add(168_i64)), (v15 as i64)]);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = if (fabs(&[((v14 as i64).wrapping_sub((v7.wrapping_add(240_i64))))]) > ((0.000099999997_f64).to_bits() as i64)) { 24 } else { 29 };
            }
            24 => {
                v19 = ((v7.wrapping_add(40_i64)) as u64);
                _pc = if ((v19 as i64) < 3_i64) { 25 } else { 27 };
            }
            25 => {
                result = (v7.wrapping_add(32_i64));
                v23 = ((v19 as i64).wrapping_shl((7_i64 as u32)));
                let _ = ((result.wrapping_add((v23.wrapping_add(128_i64)))), v9);
                v24 = ((v34 as i64) as i128);
                let _ = ((result.wrapping_add((v23.wrapping_add(136_i64)))), (v33 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(152_i64)))), (v24 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(168_i64)))), (v10 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(172_i64)))), v25);
                let _ = ((result.wrapping_add((v23.wrapping_add(180_i64)))), (v26 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(184_i64)))), v11);
                let _ = ((result.wrapping_add((v23.wrapping_add(192_i64)))), (v12 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(196_i64)))), (v3 as i64));
                let _ = ((result.wrapping_add((v23.wrapping_add(200_i64)))), 7_i64);
                let _ = ((result.wrapping_add((v23.wrapping_add(204_i64)))), (v14 as i64));
                v23 = (((((v23 as i64) >> 8) << 8) | (((result.wrapping_add(512_i64)) as u8) as i64)));
                let _ = ((result.wrapping_add(512_i64)), ((v19 as i64).wrapping_add(4_i64)));
                let _ = ((v7.wrapping_add(40_i64)), (v23 & 3_i64));
                let _ = ((v7.wrapping_add(240_i64)), (v14 as i64));
                return result;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 29;
            }
            29 => {
                return result;
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x9b17d0 | source=crates/kr-audio/src/engine.rs:853 | blocks=64 | chunks=2
#[allow(dead_code)]
struct Locals9B17D0 {
    a1: i64,
    a2: u32,
    a4: i128,
    a5: i64,
    a6: i64,
    dest: i64,
    i: i64,
    v10: u64,
    v12: i64,
    v13: i128,
    v14: u64,
    v15: i128,
    v17: i64,
    v18: i8,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: u64,
    v24: i64,
    v25: i64,
    v27: u64,
    v28: i64,
    v29: i32,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: u64,
    v38: i64,
    v39: i64,
    v41: i8,
    v42: i64,
    v43: i64,
    v8: i64,
    v9: bool,
    _ret: f64,
}

// split-helper 1/2 | addr=0x9b17d0 | source=crates/kr-audio/src/engine.rs:853 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b17d0_part0(l: &mut Locals9B17D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_199720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1bc1030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9b1b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v43 = l.i;
            l.v8 = l.i;
            l.v42 = l.i;
            l.v9 = ((if (l.i == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.a1.wrapping_add(159_i64)) != 0_i64) { 1 } else { 29 });
        }
        1 => {
            l.v10 = (sub_109d660(&[(0_i64.wrapping_add(160_i64)), (0_i64.wrapping_add(161_i64)), 0_i64]) as u64);
            l.v12 = (l.a1.wrapping_add(156_i64));
            l.v8 = (l.a1.wrapping_add(157_i64));
            l.v13 = (_mm_cvtsi32_si128(&[((l.v10 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.a4 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v13 as i64), (l.v13 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            l.v14 = ((l.v8 & (l.v10 as i64)) as u64);
            l.v15 = (_mm_loadu_si128(&[(l.v12.wrapping_add((l.v14 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v15 as i64), (l.a4 as i64)])]));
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
            return Some(30);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v10 = ((l.i.wrapping_add(((l.v14 as i64).wrapping_add(16_i64)))) as u64);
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
            l.v17 = (-416_i64.wrapping_mul((l.v8 & ((l.v14 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.a2 as i64) == (l.v12.wrapping_add((l.v17.wrapping_sub(416_i64))))) { 15 } else { 17 });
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
            l.v31 = (l.v17.wrapping_add(l.v12));
            l.v32 = 4_i64;
            return Some(if (l.v42 != 2_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = memcpy(&[l.dest, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v32 = l.v42;
            return Some(23);
        }
        23 => {
            return Some(if (((l.v31.wrapping_sub(408_i64)) <= 1_i64) && (_InterlockedDecrement64(&[(l.v31.wrapping_sub(40_i64))]) == 0_i64)) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_1bc1030(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v31.wrapping_sub(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v31.wrapping_sub(32_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            let _ = ((l.v31.wrapping_sub(408_i64)), l.v32);
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v31.wrapping_sub(400_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v18 = ((l.v9 as i64) as i8);
            return Some(if (l.v42 != 2_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(32);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(45);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v18 = (1_i64 as i8);
            return Some(if (l.v42 != 2_i64) { 31 } else { 44 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v41 = ((l.v18 as i64) as i8);
            l.v33 = (l.a1.wrapping_add(152_i64));
            return Some(if (l.v33 == (l.a1.wrapping_add(150_i64))) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(150_i64))]);
            return Some(34);
        }
        34 => {
            l.v34 = (l.a1.wrapping_add(151_i64));
            let _ = ((l.v34.wrapping_add((8_i64.wrapping_mul(l.v33)))), 0_i64);
            let _ = ((l.v34.wrapping_add(((8_i64.wrapping_mul(l.v33)).wrapping_add(4_i64)))), (l.a2 as i64));
            let _ = ((l.a1.wrapping_add(152_i64)), (l.v33.wrapping_add(1_i64)));
            l.v35 = ((l.a1.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v35 as i64) != 0_i64) { 35 } else { 42 });
        }
        35 => {
            l.v36 = (0_i64 as u64);
            l.v37 = ((l.a1.wrapping_add(146_i64)) as u64);
            return Some(36);
        }
        36 => {
            l.v38 = (l.a1.wrapping_add(145_i64));
            l.i = (248_i64.wrapping_mul((l.v36 as i64)));
            return Some(if ((l.v38.wrapping_add((248_i64.wrapping_mul((l.v36 as i64))))) == 0_i64) { 37 } else { 40 });
        }
        37 => {
            l.v37 = ((l.v35 as i64) as u64);
            return Some(if ((l.a2 as i64) == (l.i.wrapping_add((l.v38.wrapping_add(224_i64))))) { 38 } else { 39 });
        }
        38 => {
            let _ = sub_9b1b30(&[l.a1, 0_i64]);
            l.v37 = ((l.a1.wrapping_add(146_i64)) as u64);
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x9b17d0 | source=crates/kr-audio/src/engine.rs:853 | blocks=40..64
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9b17d0_part1(l: &mut Locals9B17D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_199720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1bc1030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9af6c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v8 = (if ((l.v37 as i64) == (l.v35 as i64)) { 1_i64 } else { 0_i64 });
            l.v36 = ((l.v36 as i64).wrapping_add(l.v8) as u64);
            l.v35 = ((l.v37 as i64) as u64);
            return Some(if ((l.v36 as i64) < (l.v37 as i64)) { 36 } else { 41 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(57);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v19 = (l.a1.wrapping_add(152_i64));
            return Some(if (l.v19 == (l.a1.wrapping_add(150_i64))) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(150_i64))]);
            return Some(47);
        }
        47 => {
            l.v20 = (l.a1.wrapping_add(151_i64));
            let _ = ((l.v20.wrapping_add((8_i64.wrapping_mul(l.v19)))), 1_i64);
            let _ = ((l.v20.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(4_i64)))), (l.a2 as i64));
            let _ = ((l.a1.wrapping_add(152_i64)), (l.v19.wrapping_add(1_i64)));
            l.v21 = (l.a1.wrapping_add(146_i64));
            return Some(if (l.v21 != 0_i64) { 48 } else { 62 });
        }
        48 => {
            l.v41 = ((l.v18 as i64) as i8);
            l.v22 = (248_i64.wrapping_mul(l.v21));
            l.v23 = ((l.v21.wrapping_sub(1_i64)) as u64);
            l.v24 = (l.v22.wrapping_sub(24_i64));
            return Some(49);
        }
        49 => {
            l.v27 = ((l.a1.wrapping_add(146_i64)) as u64);
            return Some(if ((l.v23 as i64) >= (l.v27 as i64)) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(51);
        }
        51 => {
            l.v28 = (l.a1.wrapping_add(145_i64));
            return Some(if ((l.v28.wrapping_add(l.v24)) == (l.a2 as i64)) { 52 } else { 55 });
        }
        52 => {
            l.v29 = ((l.v28.wrapping_add((l.v24.wrapping_sub(4_i64)))) as i32);
            let _ = sub_9af6c0(&[l.a1, 0_i64]);
            l.v30 = (l.a1.wrapping_add(152_i64));
            return Some(if (l.v30 == (l.a1.wrapping_add(150_i64))) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_199720(&[(0_i64.wrapping_add(150_i64))]);
            return Some(54);
        }
        54 => {
            l.v25 = (l.a1.wrapping_add(151_i64));
            let _ = ((l.v25.wrapping_add((8_i64.wrapping_mul(l.v30)))), 3_i64);
            let _ = ((l.v25.wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(4_i64)))), (l.v29 as i64));
            let _ = ((l.a1.wrapping_add(152_i64)), (l.v30.wrapping_add(1_i64)));
            return Some(55);
        }
        55 => {
            l.v24 = (l.v24 as i64).wrapping_sub(248_i64);
            return Some(if (0_i64 != 0_i64) { 49 } else { 56 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (((if (l.v42 != 2_i64) { 1_i64 } else { 0_i64 }) & (l.v41 as i64)) != 0_i64) { 58 } else { 61 });
        }
        58 => {
            l.v39 = (l.v43.wrapping_add(46_i64));
            return Some(if (_InterlockedDecrement64(&[l.v39]) == 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = ((l.a4 as i64), sub_1bc1030(&[0_i64, (0_i64.wrapping_add(47_i64)), 0_i64, 0_i64, 0_i64]));
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l._ret = ((l.a4 as i64) as f64);
            return None;
        }
        63 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9b17d0 | size=863B | source=crates/kr-audio/src/engine.rs:853
// attributed_module=kr_audio::engine | attr_crate=kr-audio | attr_source=crates/kr-audio/src/engine.rs:853 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9b17d0(mut a1: i64, mut a2: u32, mut i: i64, mut a4: i128, mut a5: i64, mut a6: i64) -> f64 {
    let mut l = Locals9B17D0 {
        a1,
        a2,
        a4,
        a5,
        a6,
        dest: 0_i64,
        i,
        v10: 0_u64,
        v12: 0_i64,
        v13: 0_i128,
        v14: 0_u64,
        v15: 0_i128,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i32,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i8,
        v42: 0_i64,
        v43: 0_i64,
        v8: 0_i64,
        v9: false,
        _ret: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9b17d0_part0(&mut l, _pc),
            1 => sub_9b17d0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
