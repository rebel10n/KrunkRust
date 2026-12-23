// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/luau_vm.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod v8math;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xe871f0 | size=221B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e871f0(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
    let mut v11: i32 = 0_i32;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v4: u32 = 0_u32;
    let mut v6: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    v4 = (a2 as u32);
    v11 = (a2 as i32);
    v6 = (sub_1e472d0(&[a1, a2]) as i32);
    if (((v6 as i64) != 6_i64) && ((v6 as i64) != 3_i64)) {
        v13 = (v11 as i64);
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
        let _ = sub_e85060(&[a1, 0_i64]);
    }
    v12 = (0_i64 as u64);
    v7 = sub_1e478b0(&[a1, 0_i64, 0_i64]);
    v8 = ((v12 as i64) as u64);
    if ((a3 as i64) < (v12 as i64)) {
        v8 = ((a3 as i64) as u64);
    }
    v9 = v7;
    let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
    if (v13 != 1_i64) {
        return 0_i64;
    }
    if (0_i64 > (v8 as i64)) {
        let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
    }
    return v9;
    0_i64
}

// split-locals | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=725 | chunks=19
#[allow(dead_code)]
struct LocalsE87AE0 {
    a1: i64,
    i: i64,
    ii: i64,
    j: i64,
    jj: i64,
    k: i64,
    kk: i64,
    m: i64,
    n: u64,
    ptr: i64,
    src: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i32,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i32,
    v110: i32,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i16,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: u64,
    v122: u64,
    v123: u32,
    v124: i64,
    v125: i32,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i32,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: u64,
    v135: u64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: u64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i8,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: u32,
    v161: u64,
    v162: u64,
    v163: i64,
    v164: f64,
    v165: u16,
    v166: i64,
    v167: u32,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v173: u64,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: bool,
    v178: bool,
    v179: i64,
    v18: u16,
    v180: i32,
    v181: u16,
    v182: i64,
    v183: i64,
    v184: u16,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i8,
    v189: i64,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: u64,
    v199: i64,
    v2: i32,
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
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v220: i32,
    v221: bool,
    v222: bool,
    v223: i64,
    v224: i128,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: u64,
    v232: i64,
    v233: u64,
    v234: u16,
    v235: i64,
    v236: u64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: u64,
    v240: i64,
    v241: u64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: u64,
    v246: i8,
    v247: u64,
    v248: i64,
    v249: i16,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: u64,
    v255: u64,
    v256: u32,
    v257: i32,
    v258: u64,
    v259: i64,
    v26: u64,
    v260: i32,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: u64,
    v269: u64,
    v27: i8,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: u16,
    v275: i64,
    v276: u64,
    v277: u64,
    v278: i8,
    v279: u32,
    v28: i64,
    v280: i32,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: u64,
    v291: i16,
    v292: i64,
    v293: u64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: i64,
    v298: u64,
    v299: i64,
    v3: i32,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: u64,
    v303: u64,
    v304: u64,
    v305: i64,
    v306: i64,
    v307: i32,
    v308: i64,
    v309: u64,
    v31: i64,
    v310: i64,
    v311: u64,
    v312: i32,
    v313: i64,
    v314: i64,
    v315: i8,
    v316: i64,
    v317: i64,
    v318: i16,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: u64,
    v324: u64,
    v325: u64,
    v326: i64,
    v327: i64,
    v328: u32,
    v329: u64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i32,
    v334: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: u64,
    v346: i64,
    v347: u64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: u16,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: u64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: f64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u32,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: f64,
    v374: i64,
    v375: f64,
    v376: f64,
    v377: i8,
    v378: f64,
    v379: f64,
    v38: i32,
    v380: f64,
    v381: i64,
    v382: u32,
    v383: i64,
    v384: u64,
    v385: u16,
    v386: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v394: u64,
    v395: i64,
    v396: i64,
    v397: i32,
    v399: i64,
    v4: f64,
    v40: u32,
    v402: i64,
    v403: u64,
    v404: i64,
    v405: u64,
    v406: i64,
    v407: i64,
    v408: u64,
    v409: i64,
    v41: i64,
    v410: i128,
    v412: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: u64,
    v423: i32,
    v424: i16,
    v425: i64,
    v426: u64,
    v427: i64,
    v428: i64,
    v429: u64,
    v43: u64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v44: u64,
    v46: i64,
    v47: u64,
    v48: i64,
    v49: u64,
    v5: u64,
    v50: i8,
    v51: i64,
    v52: u64,
    v53: u64,
    v54: i32,
    v55: i64,
    v56: f64,
    v57: i32,
    v58: f64,
    v59: f64,
    v6: u64,
    v60: i32,
    v61: f64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i32,
    v67: f64,
    v68: f64,
    v69: i64,
    v7: u8,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: i64,
    v77: u32,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: u8,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: u64,
    v94: i16,
    v95: i64,
    v96: i16,
    v97: i64,
    v98: i64,
    v99: u64,
    _ret: i64,
}

// split-helper 1/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part0(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v398;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i size;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v1 = l.a1;
            l.v4 = (sub_1e47590(&[l.a1, 0_i64, 0_i64]) as f64);
            l.v5 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) >= ((0.0_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            l.v5 = ((l.v4 as i64) as u64);
            return Some(2);
        }
        2 => {
            l.v6 = (-1_i64 as u64);
            return Some(if ((l.v4 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v6 = ((l.v5 as i64) as u64);
            return Some(4);
        }
        4 => {
            return Some(if ((l.v6 as i64) > 206_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            l.v7 = (__readfsbyte(&[4294964257_i64]) as u8);
            return Some(if ((l.v7 as i64) == 2_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_1e4ac70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            return Some(if ((l.v7 as i64) == 255_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_225610(&[0_i64]);
            return Some(10);
        }
        10 => {
            l.v8 = (0_i64.wrapping_add((96_i64.wrapping_mul((l.v6 as i64)))));
            l.v422 = (__readfsqword(&[4294964216_i64]) as u64);
            l.v9 = (__readfsqword(&[4294964224_i64]) as u64);
            l.v10 = __readfsqword(&[4294964240_i64]);
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | (((l.v8.wrapping_add(91_i64)) as u8) as i64))) as i32);
            return Some(if ((__readfsbyte(&[4294964256_i64]) == 1_i64) && (((l.v11 as i64) & 4_i64) == 0_i64)) { 11 } else { 12 });
        }
        11 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v8.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e85060(&[0_i64, 0_i64]);
            return Some(12);
        }
        12 => {
            l.v11 = ((l.v11 as i64) as i32);
            return Some(if (!(_bittest(&[(l.v11 as i64), (l.v7 as i64)]) != 0_i64)) { 13 } else { 168 });
        }
        13 => {
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | (((l.v7 as i64) as u32) as i64)));
            l.v18 = ((l.v8.wrapping_add(44_i64)) as u16);
            l.v19 = ((l.v10.wrapping_add(18_i64)) as u64);
            l.v396 = (0_i64.wrapping_add((96_i64.wrapping_mul((l.v6 as i64)))));
            return Some(if ((l.v19 as i64) != 0_i64) { 14 } else { 163 });
        }
        14 => {
            l.v390 = l.v10;
            l.v20 = ((l.v10.wrapping_add(19_i64)) as u64);
            l.v21 = ((l.v20 as i64) as u64);
            l.i = (l.v19 as i64);
            return Some(15);
        }
        15 => {
            return Some(if true { 16 } else { 30 });
        }
        16 => {
            l.v23 = (l.i.wrapping_add(6_i64));
            l.v24 = ((l.i.wrapping_add(5_i64)) as u64);
            l.v25 = (2_i64.wrapping_mul((l.i.wrapping_add(5_i64))));
            l.v26 = (-1_i64 as u64);
            return Some(18);
        }
        17 => {
            l.i = (l.i.wrapping_add(((4_i64.wrapping_mul((l.v26 as i64))).wrapping_add(20_i64))));
            return Some(15);
        }
        18 => {
            return Some(if (l.v25 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            l.v26 = ((l.i.wrapping_add(5_i64)) as u64);
            return Some(26);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v27 = (((if ((l.v18 as i64) > (l.v23.wrapping_add(((l.v26 as i64).wrapping_add(1_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v18 as i64) < (l.v23.wrapping_add(((l.v26 as i64).wrapping_add(1_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as u64;
            l.v25 = (l.v25 as i64).wrapping_sub(2_i64);
            return Some(if ((l.v27 as i64) == 1_i64) { 18 } else { 22 });
        }
        22 => {
            return Some(if ((l.v27 as i64) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(78);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v177 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v177 as i64) != 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(30);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(15);
        }
        30 => {
            return Some(if ((l.v24 as i64) < 11_i64) { 31 } else { 35 });
        }
        31 => {
            return Some(if ((l.v24 as i64) > (l.v26 as i64)) { 32 } else { 33 });
        }
        32 => {
            l.v155 = (l.v23.wrapping_add((l.v26 as i64)));
            l.v156 = (l.v23.wrapping_add(((l.v26 as i64).wrapping_add(1_i64))));
            l.v157 = l.i;
            let _ = memmove(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(2_i64.wrapping_mul(((l.v24 as i64).wrapping_sub((l.v26 as i64)))))]); 0_i64 })]);
            l.i = l.v157;
            return Some(33);
        }
        33 => {
            let _ = ((l.i.wrapping_add(((l.v26 as i64).wrapping_add(6_i64)))), (l.v18 as i64));
            let _ = ((l.i.wrapping_add(5_i64)), ((l.v24 as i64).wrapping_add(1_i64)));
            l.v10 = l.v390;
            return Some(64);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v395 = l.v1;
            l.v368 = l.i;
            l.n = ((l.v19 as i64) as u64);
            l.v394 = ((l.v20 as i64) as u64);
            return Some(if ((l.v26 as i64) >= 5_i64) { 36 } else { 43 });
        }
        36 => {
            return Some(if ((l.v26 as i64) == 5_i64) { 37 } else { 38 });
        }
        37 => {
            l.v377 = (0_i64 as i8);
            l.v158 = 5_i64;
            return Some(42);
        }
        38 => {
            return Some(if ((l.v26 as i64) == 6_i64) { 39 } else { 40 });
        }
        39 => {
            l.v158 = 5_i64;
            l.v377 = (1_i64 as i8);
            l.v26 = (0_i64 as u64);
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part1(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v26 = ((l.v26 as i64).wrapping_sub(7_i64) as u64);
            l.v158 = 6_i64;
            l.v377 = (1_i64 as i8);
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(44);
        }
        43 => {
            l.v158 = 4_i64;
            l.v377 = (0_i64 as i8);
            return Some(44);
        }
        44 => {
            l.v227 = malloc(&[0_i64]);
            return Some(if (l.v227 != 0_i64) { 45 } else { 162 });
        }
        45 => {
            l.v228 = l.v227;
            let _ = (l.v227, 0_i64);
            l.v93 = (((l.v368.wrapping_add(5_i64)).wrapping_add((!l.v158))) as u64);
            let _ = ((l.v227.wrapping_add(5_i64)), (l.v93 as i64));
            return Some(if ((l.v93 as i64) >= 12_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(456);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v384 = ((((((l.v384 as i64) >> 16) << 16) | (((l.v368.wrapping_add((l.v158.wrapping_add(6_i64)))) as u16) as i64))) as u64);
            let _ = memcpy(&[(0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add((l.v158.wrapping_add(1_i64)))), (0_i64.wrapping_mul((l.v93 as i64)))]);
            l.v229 = l.v368;
            let _ = ((l.v368.wrapping_add(5_i64)), l.v158);
            l.v230 = l.v228;
            return Some(if ((l.v377 as i64) == 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v230 = l.v368;
            return Some(50);
        }
        50 => {
            l.v231 = ((l.v230.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v231 as i64) > (l.v26 as i64)) { 51 } else { 52 });
        }
        51 => {
            let _ = memmove(&[(0_i64.wrapping_add(((l.v26 as i64).wrapping_add(7_i64)))), (0_i64.wrapping_add(((l.v26 as i64).wrapping_add(6_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(2_i64.wrapping_mul(((l.v231 as i64).wrapping_sub((l.v26 as i64)))))]); 0_i64 })]);
            l.v229 = l.v368;
            return Some(52);
        }
        52 => {
            let _ = ((l.v230.wrapping_add(((l.v26 as i64).wrapping_add(6_i64)))), (l.v18 as i64));
            let _ = ((l.v230.wrapping_add(5_i64)), ((l.v231 as i64).wrapping_add(1_i64)));
            l.v232 = l.v229;
            l.v233 = (0_i64 as u64);
            return Some(if (l.v229 == 0_i64) { 53 } else { 93 });
        }
        53 => {
            l.v1 = l.v395;
            return Some(54);
        }
        54 => {
            l.v267 = malloc(&[0_i64]);
            return Some(if (l.v267 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(57);
        }
        57 => {
            let _ = (l.v267, 0_i64);
            let _ = ((l.v267.wrapping_add(5_i64)), 0_i64);
            l.v268 = ((l.n as i64) as u64);
            let _ = ((l.v267.wrapping_add(5_i64)), (l.n as i64));
            l.v269 = ((l.v394 as i64) as u64);
            l.v270 = ((l.v394 as i64).wrapping_add(1_i64));
            return Some(if ((l.v394 as i64) == -1_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(378);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = ((l.v268 as i64), l.v267);
            let _ = (((l.v268 as i64).wrapping_add(8_i64)), 0_i64);
            l.v271 = l.v390;
            let _ = ((l.v390.wrapping_add(18_i64)), l.v267);
            let _ = ((l.v271.wrapping_add(19_i64)), l.v270);
            return Some(if ((l.v233 as i64) != (l.v269 as i64)) { 61 } else { 63 });
        }
        61 => {
            return Some(376);
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = ((l.v267.wrapping_add(5_i64)), 1_i64);
            let _ = ((l.v267.wrapping_add(6_i64)), (l.v384 as i64));
            let _ = ((l.v267.wrapping_add(6_i64)), l.v228);
            let _ = (l.v228, l.v267);
            let _ = ((l.v228.wrapping_add(4_i64)), 1_i64);
            l.v10 = l.v390;
            return Some(64);
        }
        64 => {
            let _ = (0_i64.wrapping_add(20_i64));
            return Some(if (0_i64 >= 3_i64) { 65 } else { 77 });
        }
        65 => {
            l.v32 = (l.v10.wrapping_add(9_i64));
            return Some(if ((l.v6 as i64) >= 3_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v396.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v396.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v33 = 0_i64;
            return Some(68);
        }
        67 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v396.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v33 = 0_i64;
            return Some(68);
        }
        68 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v148 = 0_i64;
            return Some(if ((l.v388 & 1_i64) != 0_i64) { 69 } else { 70 });
        }
        69 => {
            l.v148 = 0_i64;
            return Some(70);
        }
        70 => {
            l.v409 = l.v148;
            let _ = ((l.v410 as i64), 6_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v32);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v399 = l.v409;
            let _ = (0_i64, 0_i64);
            l.v414 = 3_i64;
            l.v415 = 0_i64;
            l.v416 = 18_i64;
            l.v418 = 0_i64;
            l.v419 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 18_i64);
            l.v412 = 0_i64;
            let _ = (0_i64, (0_i64.wrapping_add(7_i64)));
            l.v417 = 7271379632129_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = (0_i64, 0_i64);
            return Some(72);
        }
        72 => {
            l.v150 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 73 } else { 74 });
        }
        73 => {
            l.v150 = 0_i64;
            return Some(74);
        }
        74 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v151 = (l.v396.wrapping_add(5_i64));
            l.v152 = (48_i64.wrapping_mul((l.v396.wrapping_add(6_i64))));
            return Some(79);
        }
        79 => {
            return Some(if (l.v152 != 0_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part2(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v153 = ((l.v151.wrapping_add(16_i64)) as i8);
            l.v151 = (l.v151 as i64).wrapping_add(48_i64);
            l.v152 = (l.v152 as i64).wrapping_sub(48_i64);
            return Some(if (((l.v153 as i64).wrapping_sub(13_i64)) < 2_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(91);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(79);
        }
        84 => {
            return Some(if ((l.v396.wrapping_add(90_i64)) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(723);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (((l.v396.wrapping_add(8_i64)) != 7_i64) || (bcmp(&[({ let _ = (0_i64, [(l.v396.wrapping_add(7_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)) { 88 } else { 90 });
        }
        88 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e490f0(&[0_i64]);
            l._ret = l.v154;
            return None;
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e49860(&[0_i64, 0_i64]);
            l._ret = l.v154;
            return None;
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v1 = l.v395;
            return Some(94);
        }
        94 => {
            return Some(if true { 95 } else { 161 });
        }
        95 => {
            l.v234 = ((l.v384 as i64) as u16);
            l.v235 = (l.v229.wrapping_add(4_i64));
            l.v236 = ((l.v232.wrapping_add(5_i64)) as u64);
            l.v371 = l.v232;
            l.v404 = l.v228;
            l.v422 = ((((((l.v422 as i64) >> 16) << 16) | (((l.v384 as i64) as u16) as i64))) as u64);
            l.v391 = (l.v236 as i64);
            return Some(if ((l.v236 as i64) < 11_i64) { 96 } else { 112 });
        }
        96 => {
            l.v272 = l.v228;
            l.v273 = l.v232;
            l.v274 = (((l.v236 as i64).wrapping_add(1_i64)) as u16);
            l.v275 = (l.v235.wrapping_add(1_i64));
            return Some(if (l.v235 < (l.v236 as i64)) { 97 } else { 98 });
        }
        97 => {
            l.v276 = (((l.v236 as i64).wrapping_sub(l.v235)) as u64);
            let _ = memmove(&[(0_i64.wrapping_add((l.v275.wrapping_add(6_i64)))), (0_i64.wrapping_add((l.v235.wrapping_add(6_i64)))), (0_i64.wrapping_mul(((l.v236 as i64).wrapping_sub(l.v235))))]);
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul(l.v235)).wrapping_add(28_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul(l.v275)).wrapping_add(20_i64)))), (0_i64.wrapping_mul((l.v276 as i64)))]);
            l.v236 = (l.v391 as u64);
            l.v234 = ((l.v422 as i64) as u16);
            l.v272 = l.v404;
            l.v273 = l.v371;
            return Some(98);
        }
        98 => {
            let _ = ((l.v273.wrapping_add((l.v235.wrapping_add(6_i64)))), (l.v234 as i64));
            l.v277 = (((l.v236 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v273.wrapping_add(((4_i64.wrapping_mul(l.v235)).wrapping_add(24_i64)))), l.v272);
            let _ = ((l.v273.wrapping_add(5_i64)), (l.v274 as i64));
            l.v10 = l.v390;
            return Some(if (l.v275 < ((l.v236 as i64).wrapping_add(2_i64))) { 99 } else { 110 });
        }
        99 => {
            l.v278 = ((((l.v236 as i64).wrapping_sub(l.v235)).wrapping_add(1_i64)) as i8);
            l.v279 = (((l.v236 as i64).wrapping_sub(l.v235)) as u32);
            l.v280 = (((l.v278 as i64) & 3_i64) as i32);
            return Some(if ((l.v280 as i64) != 0_i64) { 100 } else { 105 });
        }
        100 => {
            l.j = 0_i64;
            return Some(101);
        }
        101 => {
            return Some(if (l.j != (l.v280 as i64)) { 102 } else { 104 });
        }
        102 => {
            l.v282 = (l.v273.wrapping_add(((4_i64.wrapping_mul(l.v235)).wrapping_add((24_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = (l.v282, l.v273);
            return Some(101);
        }
        103 => {
            let _ = ((l.v282.wrapping_add(8_i64)), (l.v275.wrapping_add(0_i64)));
            return Some(101);
        }
        104 => {
            l.v275 = (l.v275 as i64).wrapping_add(l.j);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v279 as i64) >= 3_i64) { 106 } else { 109 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v283 = (l.v273.wrapping_add(((4_i64.wrapping_mul(l.v275)).wrapping_add(20_i64))));
            let _ = (l.v283, l.v273);
            let _ = ((l.v283.wrapping_add(8_i64)), l.v275);
            l.v284 = (l.v273.wrapping_add(((4_i64.wrapping_mul(l.v275)).wrapping_add(24_i64))));
            let _ = (l.v284, l.v273);
            let _ = ((l.v284.wrapping_add(8_i64)), (l.v275.wrapping_add(1_i64)));
            l.v285 = (l.v273.wrapping_add(((4_i64.wrapping_mul(l.v275)).wrapping_add(28_i64))));
            let _ = (l.v285, l.v273);
            let _ = ((l.v285.wrapping_add(8_i64)), (l.v275.wrapping_add(2_i64)));
            l.v286 = (l.v273.wrapping_add(((4_i64.wrapping_mul(l.v275)).wrapping_add(32_i64))));
            let _ = (l.v286, l.v273);
            let _ = ((l.v286.wrapping_add(8_i64)), (l.v275.wrapping_add(3_i64)));
            l.v275 = (l.v275 as i64).wrapping_add(4_i64);
            return Some(if (l.v275 != (l.v277 as i64)) { 107 } else { 108 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(64);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v403 = ((l.v233 as i64) as u64);
            return Some(if (l.v235 >= 5_i64) { 113 } else { 120 });
        }
        113 => {
            return Some(if (l.v235 == 5_i64) { 114 } else { 115 });
        }
        114 => {
            l.v383 = (((((l.v383 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v381 = 5_i64;
            l.v237 = 5_i64;
            return Some(119);
        }
        115 => {
            return Some(if (l.v235 == 6_i64) { 116 } else { 117 });
        }
        116 => {
            l.v232 = (((((l.v232 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v383 = (((((l.v383 as i64) >> 32) << 32) | ((l.v232 as u32) as i64)));
            l.v237 = 5_i64;
            l.v381 = 0_i64;
            return Some(118);
        }
        117 => {
            l.v381 = (l.v235.wrapping_sub(7_i64));
            l.v232 = (((((l.v232 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v383 = (((((l.v383 as i64) >> 32) << 32) | ((l.v232 as u32) as i64)));
            l.v237 = 6_i64;
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part3(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v381 = l.v235;
            l.v237 = 4_i64;
            l.v383 = (((((l.v383 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(121);
        }
        121 => {
            l.v238 = malloc(&[0_i64]);
            return Some(if (l.v238 == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(56);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v239 = l.v238;
            let _ = (l.v238, 0_i64);
            l.v240 = (l.v371.wrapping_add(5_i64));
            l.v241 = ((l.v240.wrapping_add((!l.v237))) as u64);
            let _ = ((l.v238.wrapping_add(5_i64)), (l.v241 as i64));
            return Some(if ((l.v241 as i64) >= 12_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(127);
        }
        127 => {
            l.v228 = l.v238;
            l.v384 = ((((((l.v384 as i64) >> 16) << 16) | (((l.v371.wrapping_add((l.v237.wrapping_add(6_i64)))) as u16) as i64))) as u64);
            let _ = memcpy(&[(0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add((l.v237.wrapping_add(7_i64)))), (0_i64.wrapping_mul((l.v241 as i64)))]);
            let _ = ((l.v371.wrapping_add(5_i64)), l.v237);
            return Some(if (l.v391 != l.v240) { 128 } else { 130 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(130);
        }
        130 => {
            l.v242 = (l.v240.wrapping_sub(l.v237));
            let _ = memcpy(&[(0_i64.wrapping_add(20_i64)), (0_i64.wrapping_add(((4_i64.wrapping_mul(l.v237)).wrapping_add(24_i64)))), (0_i64.wrapping_mul(l.v242))]);
            l.v243 = (l.v242 & 3_i64);
            return Some(if ((l.v241 as i64) >= 3_i64) { 131 } else { 137 });
        }
        131 => {
            l.v247 = ((l.v242 & -4_i64) as u64);
            l.v244 = 0_i64;
            l.v1 = l.v395;
            l.v245 = (l.v381 as u64);
            l.v246 = (l.v383 as i8);
            return Some(132);
        }
        132 => {
            l.v248 = (l.v239.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(20_i64))));
            let _ = (l.v248, l.v239);
            l.v249 = (l.v244 as i16);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v244);
            l.v250 = (l.v239.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(24_i64))));
            let _ = (l.v250, l.v239);
            let _ = ((l.v250.wrapping_add(8_i64)), (l.v244.wrapping_add(1_i64)));
            l.v251 = (l.v239.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(28_i64))));
            let _ = (l.v251, l.v239);
            let _ = ((l.v251.wrapping_add(8_i64)), (l.v244.wrapping_add(2_i64)));
            l.v252 = (l.v239.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(32_i64))));
            l.v244 = (l.v244 as i64).wrapping_add(4_i64);
            let _ = (l.v252, l.v239);
            let _ = ((l.v252.wrapping_add(8_i64)), ((l.v249 as i64).wrapping_add(3_i64)));
            return Some(if (l.v244 != (l.v247 as i64)) { 132 } else { 133 });
        }
        133 => {
            l.v229 = l.v371;
            return Some(if (l.v243 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(141);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(138);
        }
        137 => {
            l.v244 = 0_i64;
            l.v1 = l.v395;
            l.v229 = l.v371;
            l.v245 = (l.v381 as u64);
            l.v246 = (l.v383 as i8);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v253 = (l.v239.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(20_i64))));
            let _ = (l.v253, l.v239);
            let _ = ((l.v253.wrapping_add(8_i64)), 0_i64);
            l.v243 = (l.v243 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v243 != 0_i64) { 139 } else { 140 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if ((l.v246 as i64) == 0_i64) { 142 } else { 143 });
        }
        142 => {
            l.v239 = l.v229;
            return Some(143);
        }
        143 => {
            l.v254 = ((l.v239.wrapping_add(5_i64)) as u64);
            l.v255 = (((l.v245 as i64).wrapping_add(1_i64)) as u64);
            l.v256 = (((l.v254 as i64).wrapping_sub((l.v245 as i64))) as u32);
            return Some(if ((l.v254 as i64) > (l.v245 as i64)) { 144 } else { 145 });
        }
        144 => {
            l.v257 = (((l.v254 as i64).wrapping_sub((l.v245 as i64))) as i32);
            l.v391 = ((l.v254 as i64).wrapping_sub((l.v245 as i64)));
            let _ = memmove(&[(0_i64.wrapping_add(((l.v255 as i64).wrapping_add(6_i64)))), (0_i64.wrapping_add(((l.v245 as i64).wrapping_add(6_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(2_i64.wrapping_mul(((l.v254 as i64).wrapping_sub((l.v245 as i64)))))]); 0_i64 })]);
            l.v258 = ((8_i64.wrapping_mul((l.v257 as i64))) as u64);
            l.v1 = l.v395;
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul(l.v381)).wrapping_add(28_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v255 as i64))).wrapping_add(20_i64)))), 0_i64]);
            l.v256 = (l.v391 as u32);
            l.v245 = (l.v381 as u64);
            l.v229 = l.v371;
            return Some(145);
        }
        145 => {
            let _ = ((l.v239.wrapping_add(((l.v245 as i64).wrapping_add(6_i64)))), (l.v422 as i64));
            l.v259 = ((l.v254 as i64).wrapping_add(2_i64));
            let _ = ((l.v239.wrapping_add(((4_i64.wrapping_mul((l.v245 as i64))).wrapping_add(24_i64)))), l.v404);
            let _ = ((l.v239.wrapping_add(5_i64)), ((l.v254 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v255 as i64) < ((l.v254 as i64).wrapping_add(2_i64))) { 146 } else { 157 });
        }
        146 => {
            l.v260 = (((((l.v254 as i64).wrapping_sub((l.v245 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v260 as i64) != 0_i64) { 147 } else { 152 });
        }
        147 => {
            l.k = 0_i64;
            return Some(148);
        }
        148 => {
            return Some(if (l.k != (l.v260 as i64)) { 149 } else { 151 });
        }
        149 => {
            l.v262 = (l.v239.wrapping_add(((4_i64.wrapping_mul((l.v245 as i64))).wrapping_add((24_i64.wrapping_add((4_i64.wrapping_mul(l.k))))))));
            let _ = (l.v262, l.v239);
            return Some(148);
        }
        150 => {
            let _ = ((l.v262.wrapping_add(8_i64)), (0_i64.wrapping_add((l.v255 as i64))));
            return Some(148);
        }
        151 => {
            l.v255 = ((l.v255 as i64).wrapping_add(l.k) as u64);
            return Some(152);
        }
        152 => {
            return Some(if ((l.v256 as i64) >= 3_i64) { 153 } else { 156 });
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v263 = (l.v239.wrapping_add(((4_i64.wrapping_mul((l.v255 as i64))).wrapping_add(20_i64))));
            let _ = (l.v263, l.v239);
            let _ = ((l.v263.wrapping_add(8_i64)), (l.v255 as i64));
            l.v264 = (l.v239.wrapping_add(((4_i64.wrapping_mul((l.v255 as i64))).wrapping_add(24_i64))));
            let _ = (l.v264, l.v239);
            let _ = ((l.v264.wrapping_add(8_i64)), ((l.v255 as i64).wrapping_add(1_i64)));
            l.v265 = (l.v239.wrapping_add(((4_i64.wrapping_mul((l.v255 as i64))).wrapping_add(28_i64))));
            let _ = (l.v265, l.v239);
            let _ = ((l.v265.wrapping_add(8_i64)), ((l.v255 as i64).wrapping_add(2_i64)));
            l.v266 = (l.v239.wrapping_add(((4_i64.wrapping_mul((l.v255 as i64))).wrapping_add(32_i64))));
            let _ = (l.v266, l.v239);
            let _ = ((l.v266.wrapping_add(8_i64)), ((l.v255 as i64).wrapping_add(3_i64)));
            l.v255 = ((l.v255 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v255 as i64) != l.v259) { 154 } else { 155 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v233 = (((l.v403 as i64).wrapping_add(1_i64)) as u64);
            l.v232 = l.v229;
            return Some(if (l.v229 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(54);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part4(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(94);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(167);
        }
        163 => {
            l.v31 = malloc(&[0_i64]);
            return Some(if (l.v31 != 0_i64) { 164 } else { 166 });
        }
        164 => {
            let _ = (l.v31, 0_i64);
            let _ = ((l.v10.wrapping_add(18_i64)), l.v31);
            let _ = ((l.v10.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(5_i64)), 1_i64);
            let _ = ((l.v31.wrapping_add(6_i64)), (l.v18 as i64));
            return Some(64);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(168);
        }
        168 => {
            let _ = sub_1e49a90(&[0_i64, 0_i64, 0_i64]);
            l.v403 = ((((((l.v403 as i64) >> 32) << 32) | ((sub_1e47030(&[0_i64]) as u32) as i64))) as u64);
            l.v404 = (l.v8.wrapping_add(5_i64));
            l.v12 = ((l.v8.wrapping_add(6_i64)) as u64);
            l.v389 = l.v1;
            l.v13 = (sub_1e47030(&[0_i64]) as i32);
            l.v17 = 9223372036854775801_i64;
            return Some(if ((32_i64.wrapping_mul((l.v12 as i64))) >= 9223372036854775801_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(312);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v397 = ((l.v13 as i64) as i32);
            l.v429 = ((l.v9 as i64) as u64);
            l.v395 = l.v1;
            l.v390 = l.v10;
            return Some(if ((32_i64.wrapping_mul((l.v12 as i64))) != 0_i64) { 172 } else { 176 });
        }
        172 => {
            l.v28 = malloc(&[(0_i64.wrapping_mul((l.v12 as i64)))]);
            return Some(if (l.v28 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v12 as i64)))]);
            return Some(514);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v17 = l.v28;
            l.v29 = (l.v12 as i64);
            l.v30 = l.v17;
            return Some(177);
        }
        176 => {
            l.v30 = 0_i64;
            l.v29 = 0_i64;
            return Some(177);
        }
        177 => {
            l.v409 = l.v29;
            l.v410 = (l.v30 as i128);
            l.v394 = ((l.v12 as i64) as u64);
            return Some(if ((l.v12 as i64) != 0_i64) { 178 } else { 505 });
        }
        178 => {
            l.v34 = l.v404;
            l.v391 = (l.v404.wrapping_add((24_i64.wrapping_mul((l.v394 as i64)))));
            l.v35 = 0_i64;
            l.v36 = 0_i64;
            l.v37 = (0_i64 as u32);
            l.v396 = l.v8;
            return Some(179);
        }
        179 => {
            return Some(if (2_i64 != 0_i64) { 180 } else { 504 });
        }
        180 => {
            l.v388 = l.v35;
            l.v382 = (0_i64 as u32);
            l.v38 = (sub_1e472d0(&[0_i64, 0_i64]) as i32);
            l.v17 = (l.v34.wrapping_add(16_i64));
            l.v14 = l.v17;
            return Some(match l.v17 {
                0_i64 => 182, /* unrecovered variant at 0xe87ae0 */
                1_i64 => 187, /* unrecovered variant at 0xe87ae0 */
                2_i64 => 193, /* unrecovered variant at 0xe87ae0 */
                3_i64 => 198, /* unrecovered variant at 0xe87ae0 */
                4_i64 => 205, /* unrecovered variant at 0xe87ae0 */
                5_i64 => 234, /* unrecovered variant at 0xe87ae0 */
                6_i64 => 240, /* unrecovered variant at 0xe87ae0 */
                7_i64 => 245, /* unrecovered variant at 0xe87ae0 */
                8_i64 => 260, /* unrecovered variant at 0xe87ae0 */
                9_i64 => 265, /* unrecovered variant at 0xe87ae0 */
                10_i64 => 267, /* unrecovered variant at 0xe87ae0 */
                11_i64 => 273, /* unrecovered variant at 0xe87ae0 */
                12_i64 => 315, /* unrecovered variant at 0xe87ae0 */
                13_i64 => 320, /* unrecovered variant at 0xe87ae0 */
                14_i64 => 321, /* unrecovered variant at 0xe87ae0 */
                15_i64 => 476, /* unrecovered variant at 0xe87ae0 */
                16_i64 => 482, /* unrecovered variant at 0xe87ae0 */
                _ => 502, /* unrecovered default arm at 0xe87ae0 */
            });
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if ((sub_e84e90(&[0_i64, 0_i64]) & 1_i64) != 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(189);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v383 = l.v30;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ("player id expected".as_ptr() as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 19_i64);
            return Some(229);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if ((((l.v38 as i64).wrapping_sub(1_i64)) < 4294967294_i64) && (sub_e84e90(&[0_i64, 0_i64]) == 1_i64)) { 188 } else { 191 });
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v66 = (l.v14 as i32);
            return Some(400);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v14 = 0_i64;
            return Some(402);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v383 = l.v30;
            l.v57 = ((l.v38 as i64) as i32);
            l.v58 = (sub_1e47590(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v373 = ((l.v58 as i64) as f64);
            l.v16 = l.v365;
            return Some(if (((l.v57 as i64) == 3_i64) && ((((l.v58 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64)) { 194 } else { 196 });
        }
        194 => {
            return Some(478);
        }
        195 => {
            return Some(196);
        }
        196 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ("finite number expected".as_ptr() as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 23_i64);
            return Some(229);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v59 = ((l.v34.wrapping_add(3_i64)) as f64);
            return Some(if ((l.v38 as i64) == 3_i64) { 199 } else { 202 });
        }
        199 => {
            l.v375 = ((l.v34.wrapping_add(3_i64)) as f64);
            l.v59 = (sub_1e47590(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v16 = l.v365;
            return Some(if ((((l.v59 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part5(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v59 = ((l.v375 as i64) as f64);
            return Some(201);
        }
        201 => {
            return Some(203);
        }
        202 => {
            l.v16 = l.v365;
            return Some(203);
        }
        203 => {
            l.v373 = ((l.v59 as i64) as f64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(219);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v383 = l.v30;
            l.v54 = ((l.v38 as i64) as i32);
            l.v56 = (sub_1e47590(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | (((if ((l.v54 as i64) == 3_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v14 = (((l.v56 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | (((if ((((l.v56 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if ((l.v14 & (if ((l.v54 as i64) == 3_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 206 } else { 208 });
        }
        206 => {
            l.v373 = (sub_1fa2550(&[0_i64, 0_i64]) as f64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l.v30 = l.v383;
            return Some(402);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(if ((l.v54 as i64) == 6_i64) { 209 } else { 227 });
        }
        209 => {
            l.n = (l.v10 as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v70 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
            l.v71 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 0_i64) { 210 } else { 211 });
        }
        210 => {
            l.v71 = (32_i64 as u64);
            return Some(211);
        }
        211 => {
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 212 } else { 215 });
        }
        212 => {
            l.v72 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) > (l.v71 as i64)) { 213 } else { 214 });
        }
        213 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(214);
        }
        214 => {
            return Some(216);
        }
        215 => {
            l.v72 = (0_i64.wrapping_add(2_i64));
            l.v70 = (0_i64.wrapping_add(1_i64));
            return Some(216);
        }
        216 => {
            l.v83 = sub_a05910(&[0_i64, 0_i64]);
            let _ = sub_35b2c0(&[0_i64, 0_i64, 0_i64]);
            l.v30 = l.v383;
            return Some(if (((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 0_i64) && ((((l.ptr.wrapping_add(1_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64)) { 217 } else { 226 });
        }
        217 => {
            l.v373 = (sub_1fa2550(&[0_i64, (0_i64.wrapping_add(1_i64))]) as f64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(218);
        }
        218 => {
            l.v16 = l.v365;
            l.v10 = (l.n as i64);
            return Some(219);
        }
        219 => {
            return Some(if (l.v36 == l.v409) { 220 } else { 221 });
        }
        220 => {
            l.v77 = (l.v14 as u32);
            l.n = (l.v10 as u64);
            l.v78 = l.v8;
            l.v79 = l.v16;
            let _ = sub_1c2030(&[0_i64]);
            l.v16 = l.v79;
            l.v8 = l.v78;
            l.v10 = (l.n as i64);
            l.v14 = (l.v77 as i64);
            l.v30 = (l.v410 as i64);
            return Some(221);
        }
        221 => {
            l.v34 = (l.v34 as i64).wrapping_add(6_i64);
            l.v76 = (32_i64.wrapping_mul(l.v36));
            let _ = ((l.v30.wrapping_add(l.v76)), l.v14);
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(1_i64)))), (l.v384 as i64));
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(2_i64)))), (l.v423 as i64));
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(6_i64)))), (l.v424 as i64));
            l.v17 = (l.v373 as i64);
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(8_i64)))), (l.v373 as i64));
            l.v365 = l.v16;
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(16_i64)))), l.v16);
            let _ = ((l.v30.wrapping_add((l.v76.wrapping_add(24_i64)))), l.v10);
            let _ = (((l.v410 as i64).wrapping_add(1_i64)), 0_i64);
            l.v35 = (l.v388.wrapping_add(32_i64));
            return Some(if (l.v34 == l.v391) { 222 } else { 224 });
        }
        222 => {
            return Some(506);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(179);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            l.v159 = ("number expected".as_ptr() as i64);
            return Some(228);
        }
        228 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v159);
            let _ = ((0_i64.wrapping_add(2_i64)), 16_i64);
            return Some(229);
        }
        229 => {
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v161 = ((l.v394 as i64) as u64);
            l.v162 = ((l.v429 as i64) as u64);
            return Some(if (l.v36 != 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(468);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(472);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v67 = ((l.v34.wrapping_add(3_i64)) as f64);
            return Some(if ((l.v38 as i64) == 3_i64) { 235 } else { 238 });
        }
        235 => {
            l.v376 = ((l.v34.wrapping_add(3_i64)) as f64);
            l.v67 = (sub_1e47590(&[0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((((l.v67 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 236 } else { 237 });
        }
        236 => {
            l.v67 = ((l.v376 as i64) as f64);
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v68 = (sub_1fa2550(&[0_i64, 0_i64]) as f64);
            return Some(401);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part6(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e47790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v34.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v389);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            l.v17 = l.ptr;
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            return Some(if (((l.v38 as i64) == 3_i64) || ((l.v38 as i64) == 6_i64)) { 241 } else { 243 });
        }
        241 => {
            return Some(247);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v383 = l.v30;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            l.v159 = ("string expected".as_ptr() as i64);
            return Some(228);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v62 = (l.v34.wrapping_add(4_i64));
            l.v15 = (l.v34.wrapping_add(5_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v34.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v389);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            return Some(if (((l.v38 as i64) == 3_i64) || ((l.v38 as i64) == 6_i64)) { 246 } else { 249 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            let _ = sub_e8b3f0(&[0_i64, 0_i64]);
            l.v16 = (0_i64.wrapping_add(1_i64));
            l.v373 = (0_i64 as f64);
            l.v10 = (0_i64.wrapping_add(2_i64));
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(219);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(if (l.v15 < 0_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(312);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(if (l.v15 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            l.v16 = 1_i64;
            l.v10 = 0_i64;
            l.v373 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(219);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.n = (l.v15 as u64);
            l.v63 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v63 == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(310);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v64 = l.v63;
            l.v366 = l.v63;
            l.v65 = l.v62;
            l.v10 = (l.n as i64);
            return Some(295);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v34.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v389);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            return Some(if (((l.v38 as i64) == 3_i64) || ((l.v38 as i64) == 6_i64)) { 261 } else { 262 });
        }
        261 => {
            let _ = sub_e8b3f0(&[0_i64, 0_i64]);
            l.v69 = (0_i64.wrapping_add(1_i64));
            l.v373 = (0_i64 as f64);
            l.v10 = (0_i64.wrapping_add(2_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_e8b330(&[0_i64]);
            l.v16 = l.v69;
            l.v8 = l.v396;
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(263);
        }
        262 => {
            l.v14 = 0_i64;
            return Some(263);
        }
        263 => {
            return Some(219);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(270);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (((l.v38 as i64).wrapping_sub(1_i64)) >= 4294967294_i64) { 268 } else { 269 });
        }
        268 => {
            l.v384 = ((((((l.v384 as i64) >> 8) << 8) | (((l.v34.wrapping_add(17_i64)) as u8) as i64))) as u64);
            return Some(271);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v384 = ((((((l.v384 as i64) >> 8) << 8) | (((if (sub_1e47790(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(271);
        }
        271 => {
            return Some(402);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.n = (l.v10 as u64);
            l.src = (l.v34.wrapping_add(3_i64));
            l.v10 = (l.v34.wrapping_add(4_i64));
            return Some(if ((l.v38 as i64) != 6_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(303);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v383 = l.v30;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v51 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
            l.v52 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 0_i64) { 277 } else { 278 });
        }
        277 => {
            l.v52 = (16_i64 as u64);
            return Some(278);
        }
        278 => {
            l.v386 = l.v51;
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 279 } else { 282 });
        }
        279 => {
            l.v53 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(1_i64)) > (l.v52 as i64)) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part7(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(281);
        }
        281 => {
            l.v15 = l.v386;
            return Some(283);
        }
        282 => {
            l.v53 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v15 = (0_i64.wrapping_add(1_i64));
            return Some(283);
        }
        283 => {
            l.v30 = l.v383;
            return Some(if (((l.v53 as i64) != 7_i64) && ((l.v53 as i64) != 4_i64)) { 284 } else { 286 });
        }
        284 => {
            return Some(303);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(if (l.v15 != 35_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(303);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v80 = 1_i64;
            return Some(290);
        }
        290 => {
            return Some(if ((l.v53 as i64) == l.v80) { 291 } else { 297 });
        }
        291 => {
            l.v386 = l.v15;
            l.v10 = (l.v53 as i64);
            l.v86 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v86 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(309);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v64 = l.v86;
            l.v366 = l.v86;
            l.v65 = l.v386;
            return Some(295);
        }
        295 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v16 = l.v366;
            l.v373 = (l.v10 as f64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(219);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v81 = ((l.v15.wrapping_add(l.v80)) as u8);
            l.v16 = (if (((l.v81 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 });
            return Some(if ((l.v81 as i64) >= 65_i64) { 298 } else { 299 });
        }
        298 => {
            l.v16 = (if ((l.v81 as i64) < 71_i64) { 1_i64 } else { 0_i64 });
            return Some(299);
        }
        299 => {
            l.v14 = (if ((l.v81 as i64) < 103_i64) { 1_i64 } else { 0_i64 });
            return Some(if ((l.v81 as i64) < 97_i64) { 300 } else { 301 });
        }
        300 => {
            l.v14 = l.v16;
            return Some(301);
        }
        301 => {
            l.v80 = (l.v80 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v14 != 0_i64) { 290 } else { 302 });
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(if (l.v10 != 0_i64) { 304 } else { 313 });
        }
        304 => {
            return Some(if (l.v10 >= 0_i64) { 305 } else { 311 });
        }
        305 => {
            l.v82 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v82 != 0_i64) { 306 } else { 308 });
        }
        306 => {
            l.v367 = l.v82;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v16 = l.v367;
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            l.v373 = (l.v10 as f64);
            return Some(219);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(310);
        }
        310 => {
            l.v364 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(313);
        }
        313 => {
            l.v14 = 0_i64;
            return Some(218);
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), 4096_i64);
            let _ = sub_e8b090(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v14 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 316 } else { 318 });
        }
        316 => {
            l.v384 = ((((((l.v384 as i64) >> 8) << 8) | (((0_i64.wrapping_add(1_i64)) as u8) as i64))) as u64);
            l.v423 = ((0_i64.wrapping_add(2_i64)) as i32);
            l.v424 = ((0_i64.wrapping_add(3_i64)) as i16);
            l.v16 = (0_i64.wrapping_add(2_i64));
            l.v373 = ((0_i64.wrapping_add(1_i64)) as f64);
            l.v10 = (0_i64.wrapping_add(3_i64));
            return Some(219);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v383 = l.v30;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(229);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part8(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(if ((l.v38 as i64) == 8_i64) { 322 } else { 463 });
        }
        322 => {
            l.n = (l.v10 as u64);
            l.v39 = l.v390;
            l.v178 = ((if (((l.v390.wrapping_add(17_i64)) & 4294967040_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v383 = l.v30;
            return Some(if (!((l.v178 as i64) != 0_i64)) { 323 } else { 328 });
        }
        323 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[(0_i64.wrapping_add(4_i64)), l.ptr, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v161 = ((l.v394 as i64) as u64);
            l.v162 = ((l.v429 as i64) as u64);
            return Some(if (l.v36 != 0_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(468);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(472);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v40 = (__readfsdword(&[4294965400_i64]) as u32);
            l.v41 = ((if ((l.v40 as i64) == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(((l.v40 as i64).wrapping_add(1_i64))));
            let _ = __writefsdword(&[4294965400_i64, l.v41]);
            l.v42 = (l.v390.wrapping_add(15_i64));
            l.v374 = l.v41;
            return Some(if (l.v42 != 0_i64) { 329 } else { 458 });
        }
        329 => {
            l.v43 = ((l.v390.wrapping_add(16_i64)) as u64);
            l.v44 = ((l.v43 as i64) as u64);
            l.m = (l.v390.wrapping_add(15_i64));
            return Some(330);
        }
        330 => {
            return Some(if true { 331 } else { 345 });
        }
        331 => {
            l.v46 = (l.m.wrapping_add(4_i64));
            l.v47 = ((l.m.wrapping_add(27_i64)) as u64);
            l.v48 = (4_i64.wrapping_mul((l.m.wrapping_add(27_i64))));
            l.v49 = (-1_i64 as u64);
            return Some(333);
        }
        332 => {
            l.m = (l.m.wrapping_add(((4_i64.wrapping_mul((l.v49 as i64))).wrapping_add(28_i64))));
            return Some(330);
        }
        333 => {
            return Some(if (l.v48 == 0_i64) { 334 } else { 336 });
        }
        334 => {
            l.v49 = ((l.m.wrapping_add(27_i64)) as u64);
            return Some(341);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v50 = (((if (l.v41 > (l.v46.wrapping_add(((2_i64.wrapping_mul((l.v49 as i64))).wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v41 < (l.v46.wrapping_add(((2_i64.wrapping_mul((l.v49 as i64))).wrapping_add(2_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v49 = (l.v49 as i64).wrapping_add(1_i64) as u64;
            l.v48 = (l.v48 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v50 as i64) == 1_i64) { 333 } else { 337 });
        }
        337 => {
            return Some(if ((l.v50 as i64) == 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(394);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v177 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v177 as i64) != 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(345);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(330);
        }
        345 => {
            return Some(if ((l.v47 as i64) < 11_i64) { 346 } else { 350 });
        }
        346 => {
            return Some(if ((l.v47 as i64) > (l.v49 as i64)) { 347 } else { 348 });
        }
        347 => {
            l.v87 = (l.v46.wrapping_add((2_i64.wrapping_mul((l.v49 as i64)))));
            l.v88 = l.m;
            let _ = memmove(&[(0_i64.wrapping_add(2_i64)), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(4_i64.wrapping_mul(((l.v47 as i64).wrapping_sub((l.v49 as i64)))))]); 0_i64 })]);
            l.m = l.v88;
            l.v41 = (((((l.v41 as i64) >> 32) << 32) | ((l.v374 as u32) as i64)));
            return Some(348);
        }
        348 => {
            let _ = ((l.m.wrapping_add(((2_i64.wrapping_mul((l.v49 as i64))).wrapping_add(4_i64)))), l.v41);
            let _ = ((l.m.wrapping_add(27_i64)), ((l.v47 as i64).wrapping_add(1_i64)));
            l.v74 = l.v390;
            return Some(393);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v386 = l.m;
            l.v427 = l.v42;
            l.v426 = ((l.v43 as i64) as u64);
            return Some(if ((l.v49 as i64) >= 5_i64) { 351 } else { 358 });
        }
        351 => {
            return Some(if ((l.v49 as i64) == 5_i64) { 352 } else { 353 });
        }
        352 => {
            l.v392 = (((((l.v392 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.src = 0_i64;
            return Some(357);
        }
        353 => {
            return Some(if ((l.v49 as i64) == 6_i64) { 354 } else { 355 });
        }
        354 => {
            l.src = 0_i64;
            l.v392 = (((((l.v392 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v49 = (0_i64 as u64);
            return Some(356);
        }
        355 => {
            l.v49 = ((l.v49 as i64).wrapping_sub(7_i64) as u64);
            l.src = 0_i64;
            l.v392 = (((((l.v392 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(359);
        }
        358 => {
            l.src = 0_i64;
            l.v392 = (((((l.v392 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(359);
        }
        359 => {
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 != 0_i64) { 360 } else { 457 });
        }
        _ => None,
    }
}

// split-helper 10/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part9(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v90 = l.v89;
            let _ = (l.v89, 0_i64);
            l.v91 = l.v386;
            l.v92 = l.src;
            l.v93 = (((l.v386.wrapping_add(27_i64)).wrapping_add((!l.src))) as u64);
            let _ = ((l.v89.wrapping_add(27_i64)), (l.v93 as i64));
            return Some(if ((l.v93 as i64) < 12_i64) { 361 } else { 455 });
        }
        361 => {
            l.v408 = ((((((l.v408 as i64) >> 32) << 32) | (((l.v91.wrapping_add((l.v92.wrapping_add(2_i64)))) as u32) as i64))) as u64);
            l.v94 = (l.v92 as i16);
            l.v95 = (l.v46.wrapping_add(((2_i64.wrapping_mul(l.v92)).wrapping_add(2_i64))));
            l.v96 = ((l.v94 as i64) as i16);
            let _ = memcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, (0_i64.wrapping_mul((l.v93 as i64)))]);
            l.v97 = l.v386;
            let _ = ((l.v386.wrapping_add(27_i64)), (l.v96 as i64));
            l.v98 = l.v90;
            return Some(if (l.v392 == 0_i64) { 362 } else { 363 });
        }
        362 => {
            l.v98 = l.v97;
            return Some(363);
        }
        363 => {
            l.v99 = ((l.v98.wrapping_add(27_i64)) as u64);
            return Some(if ((l.v99 as i64) > (l.v49 as i64)) { 364 } else { 365 });
        }
        364 => {
            l.src = (l.v98.wrapping_add(27_i64));
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul((l.v49 as i64))).wrapping_add(12_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v49 as i64))).wrapping_add(8_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(4_i64.wrapping_mul(((l.v99 as i64).wrapping_sub((l.v49 as i64)))))]); 0_i64 })]);
            l.v99 = ((((((l.v99 as i64) >> 16) << 16) | ((l.src as u16) as i64))) as u64);
            l.v97 = l.v386;
            return Some(365);
        }
        365 => {
            let _ = ((l.v98.wrapping_add(((l.v49 as i64).wrapping_add(2_i64)))), l.v374);
            let _ = ((l.v98.wrapping_add(27_i64)), ((l.v99 as i64).wrapping_add(1_i64)));
            l.v100 = l.v97;
            l.v101 = 0_i64;
            return Some(366);
        }
        366 => {
            return Some(if true { 367 } else { 450 });
        }
        367 => {
            return Some(if (l.v100 == 0_i64) { 368 } else { 379 });
        }
        368 => {
            l.v132 = malloc(&[0_i64]);
            return Some(if (l.v132 == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(370);
        }
        370 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(371);
        }
        371 => {
            let _ = (l.v132, 0_i64);
            let _ = ((l.v132.wrapping_add(27_i64)), 0_i64);
            l.v133 = l.v427;
            let _ = ((l.v132.wrapping_add(7_i64)), l.v427);
            l.v134 = ((l.v426 as i64) as u64);
            l.v135 = (((l.v426 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v426 as i64) != -1_i64) { 372 } else { 377 });
        }
        372 => {
            let _ = (l.v133, l.v132);
            let _ = ((l.v133.wrapping_add(26_i64)), 0_i64);
            l.v136 = l.v390;
            let _ = ((l.v390.wrapping_add(15_i64)), l.v132);
            let _ = ((l.v136.wrapping_add(16_i64)), (l.v135 as i64));
            return Some(if (l.v101 == (l.v134 as i64)) { 373 } else { 375 });
        }
        373 => {
            let _ = ((l.v132.wrapping_add(27_i64)), 1_i64);
            let _ = ((l.v132.wrapping_add(2_i64)), (l.v408 as i64));
            let _ = ((l.v132.wrapping_add(8_i64)), l.v90);
            let _ = (l.v90, l.v132);
            let _ = ((l.v90.wrapping_add(26_i64)), 1_i64);
            l.v74 = l.v390;
            return Some(393);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(379);
        }
        379 => {
            l.v102 = ((l.v408 as i64) as i32);
            l.v103 = (l.v97.wrapping_add(26_i64));
            l.v104 = ((l.v100.wrapping_add(27_i64)) as u64);
            l.v386 = l.v100;
            l.v420 = l.v90;
            l.v425 = (((((l.v425 as i64) >> 32) << 32) | (((l.v408 as i64) as u32) as i64)));
            l.v405 = ((l.v104 as i64) as u64);
            return Some(if ((l.v104 as i64) < 11_i64) { 380 } else { 404 });
        }
        380 => {
            l.v137 = l.v90;
            l.v138 = l.v100;
            l.v139 = (l.v103.wrapping_add(1_i64));
            return Some(if (l.v103 < (l.v104 as i64)) { 381 } else { 382 });
        }
        381 => {
            l.v140 = (((l.v104 as i64).wrapping_sub(l.v103)) as u64);
            l.v141 = l.v103;
            let _ = memmove(&[(0_i64.wrapping_add(((2_i64.wrapping_mul(l.v139)).wrapping_add(4_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v103)).wrapping_add(4_i64)))), (0_i64.wrapping_mul(((l.v104 as i64).wrapping_sub(l.v103))))]);
            let _ = memmove(&[(0_i64.wrapping_add(((8_i64.wrapping_mul(l.v141)).wrapping_add(72_i64)))), (0_i64.wrapping_add(((8_i64.wrapping_mul(l.v139)).wrapping_add(56_i64)))), (0_i64.wrapping_mul((l.v140 as i64)))]);
            l.v104 = ((l.v405 as i64) as u64);
            l.v102 = (l.v425 as i32);
            l.v137 = l.v420;
            l.v103 = l.v141;
            l.v138 = l.v386;
            return Some(382);
        }
        382 => {
            let _ = ((l.v138.wrapping_add((l.v103.wrapping_add(2_i64)))), (l.v102 as i64));
            let _ = ((l.v138.wrapping_add(((2_i64.wrapping_mul(l.v103)).wrapping_add(16_i64)))), l.v137);
            let _ = ((l.v138.wrapping_add(27_i64)), ((l.v104 as i64).wrapping_add(1_i64)));
            l.v74 = l.v390;
            return Some(if (l.v139 < ((l.v104 as i64).wrapping_add(2_i64))) { 383 } else { 392 });
        }
        383 => {
            return Some(if (((((l.v104 as i64).wrapping_sub(l.v103)).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 384 } else { 387 });
        }
        384 => {
            l.v142 = 0_i64;
            return Some(385);
        }
        385 => {
            l.v143 = (l.v138.wrapping_add(((2_i64.wrapping_mul(l.v103)).wrapping_add((16_i64.wrapping_add((2_i64.wrapping_mul(l.v142))))))));
            let _ = (l.v143, l.v138);
            let _ = ((l.v143.wrapping_add(52_i64)), (l.v139.wrapping_add(0_i64)));
            return Some(if (((((l.v104 as i64).wrapping_sub(l.v103)).wrapping_add(1_i64)) & 3_i64) != l.v142) { 385 } else { 386 });
        }
        386 => {
            l.v139 = (l.v139 as i64).wrapping_add(l.v142);
            return Some(387);
        }
        387 => {
            l.v74 = l.v390;
            return Some(if (((l.v104 as i64).wrapping_sub(l.v103)) >= 3_i64) { 388 } else { 391 });
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v144 = (l.v138.wrapping_add(((2_i64.wrapping_mul(l.v139)).wrapping_add(14_i64))));
            let _ = (l.v144, l.v138);
            let _ = ((l.v144.wrapping_add(52_i64)), l.v139);
            l.v145 = (l.v138.wrapping_add(((2_i64.wrapping_mul(l.v139)).wrapping_add(16_i64))));
            let _ = (l.v145, l.v138);
            let _ = ((l.v145.wrapping_add(52_i64)), (l.v139.wrapping_add(1_i64)));
            l.v146 = (l.v138.wrapping_add(((2_i64.wrapping_mul(l.v139)).wrapping_add(18_i64))));
            let _ = (l.v146, l.v138);
            let _ = ((l.v146.wrapping_add(52_i64)), (l.v139.wrapping_add(2_i64)));
            l.v147 = (l.v138.wrapping_add(((2_i64.wrapping_mul(l.v139)).wrapping_add(20_i64))));
            let _ = (l.v147, l.v138);
            let _ = ((l.v147.wrapping_add(52_i64)), (l.v139.wrapping_add(3_i64)));
            l.v139 = (l.v139 as i64).wrapping_add(4_i64);
            return Some(if (l.v139 != ((l.v104 as i64).wrapping_add(2_i64))) { 389 } else { 390 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(393);
        }
        393 => {
            let _ = (0_i64.wrapping_add(17_i64));
            return Some(394);
        }
        394 => {
            let _ = sub_1e49350(&[0_i64, 0_i64]);
            l.v8 = l.v396;
            l.v30 = l.v383;
            l.v10 = (l.n as i64);
            l.v75 = ((l.v374.wrapping_shl((32_i64 as u32))) as u64);
            return Some(if (l.v374 < 0_i64) { 395 } else { 396 });
        }
        395 => {
            l.v75 = (513_i64 as u64);
            return Some(396);
        }
        396 => {
            return Some(if ((l.v75 as i64) == 1_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(398);
        }
        398 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (((((l.v75 as i64) as u64) >> 8) as u8) as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(399);
        }
        399 => {
            let _ = sub_1e48510(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v75 as i64)]); 0_i64 })]);
            l.v66 = (l.v374 as i32);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part10(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v68 = ((l.v66 as i64) as f64);
            return Some(401);
        }
        401 => {
            l.v373 = ((l.v68 as i64) as f64);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(402);
        }
        402 => {
            l.v16 = l.v365;
            return Some(219);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if (l.v103 >= 5_i64) { 405 } else { 412 });
        }
        405 => {
            return Some(if (l.v103 == 5_i64) { 406 } else { 407 });
        }
        406 => {
            l.v402 = (((((l.v402 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v392 = 5_i64;
            l.v105 = 5_i64;
            return Some(411);
        }
        407 => {
            return Some(if (l.v103 == 6_i64) { 408 } else { 409 });
        }
        408 => {
            l.v100 = (((((l.v100 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v402 = (((((l.v402 as i64) >> 32) << 32) | ((l.v100 as u32) as i64)));
            l.v105 = 5_i64;
            l.v392 = 0_i64;
            return Some(410);
        }
        409 => {
            l.v392 = (l.v103.wrapping_sub(7_i64));
            l.v100 = (((((l.v100 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v402 = (((((l.v402 as i64) >> 32) << 32) | ((l.v100 as u32) as i64)));
            l.v105 = 6_i64;
            return Some(410);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(413);
        }
        412 => {
            l.v392 = l.v103;
            l.v105 = 4_i64;
            l.v402 = (((((l.v402 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(413);
        }
        413 => {
            l.v106 = malloc(&[0_i64]);
            return Some(if (l.v106 == 0_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(370);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v428 = l.v101;
            let _ = (l.v106, 0_i64);
            l.v107 = l.v386;
            l.v93 = (((l.v386.wrapping_add(27_i64)).wrapping_add((!l.v105))) as u64);
            let _ = ((l.v106.wrapping_add(27_i64)), (l.v93 as i64));
            return Some(if ((l.v93 as i64) >= 12_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(456);
        }
        418 => {
            return Some(419);
        }
        419 => {
            l.v90 = l.v106;
            l.v408 = ((((((l.v408 as i64) >> 32) << 32) | (((l.v107.wrapping_add((l.v105.wrapping_add(2_i64)))) as u32) as i64))) as u64);
            l.src = l.v106;
            let _ = memcpy(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add((l.v105.wrapping_add(3_i64)))), (0_i64.wrapping_mul((l.v93 as i64)))]);
            l.v108 = l.v386;
            let _ = ((l.v386.wrapping_add(27_i64)), l.v105);
            l.v109 = ((l.v90.wrapping_add(27_i64)) as u64);
            l.v110 = (((l.v109 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v109 as i64) > 11_i64) { 420 } else { 421 });
        }
        420 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(421);
        }
        421 => {
            return Some(if (((l.v405 as i64).wrapping_sub(l.v105)) != (l.v110 as i64)) { 422 } else { 424 });
        }
        422 => {
            return Some(129);
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = memcpy(&[(0_i64.wrapping_add(56_i64)), (0_i64.wrapping_add(((8_i64.wrapping_mul(l.v105)).wrapping_add(64_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul((l.v110 as i64)))]); 0_i64 })]);
            l.v111 = (((l.v109 as i64).wrapping_add(1_i64)) & 3_i64);
            return Some(if ((l.v109 as i64) < 3_i64) { 425 } else { 427 });
        }
        425 => {
            return Some(450);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v112 = 0_i64;
            l.v113 = (l.v392 as u64);
            return Some(428);
        }
        428 => {
            l.v115 = (l.v90.wrapping_add((l.v112.wrapping_add(7_i64))));
            let _ = (l.v115, l.v90);
            l.v116 = (l.v112 as i16);
            let _ = ((l.v115.wrapping_add(26_i64)), l.v112);
            l.v117 = (l.v90.wrapping_add((l.v112.wrapping_add(8_i64))));
            let _ = (l.v117, l.v90);
            let _ = ((l.v117.wrapping_add(26_i64)), (l.v112.wrapping_add(1_i64)));
            l.v118 = (l.v90.wrapping_add((l.v112.wrapping_add(9_i64))));
            let _ = (l.v118, l.v90);
            let _ = ((l.v118.wrapping_add(26_i64)), (l.v112.wrapping_add(2_i64)));
            l.v119 = (l.v90.wrapping_add((l.v112.wrapping_add(10_i64))));
            l.v112 = (l.v112 as i64).wrapping_add(4_i64);
            let _ = (l.v119, l.v90);
            let _ = ((l.v119.wrapping_add(26_i64)), ((l.v116 as i64).wrapping_add(3_i64)));
            return Some(if (l.v112 != (((l.v109 as i64).wrapping_add(1_i64)) & 28_i64)) { 428 } else { 429 });
        }
        429 => {
            l.v97 = l.v386;
            l.v114 = l.src;
            return Some(if ((((l.v109 as i64).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(452);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(if (l.v402 == 0_i64) { 434 } else { 435 });
        }
        434 => {
            l.v114 = l.v97;
            return Some(435);
        }
        435 => {
            l.v121 = ((l.v114.wrapping_add(27_i64)) as u64);
            l.v122 = (((l.v113 as i64).wrapping_add(1_i64)) as u64);
            l.v123 = (((l.v121 as i64).wrapping_sub((l.v113 as i64))) as u32);
            return Some(if ((l.v121 as i64) > (l.v113 as i64)) { 436 } else { 437 });
        }
        436 => {
            l.v402 = ((l.v121 as i64).wrapping_sub((l.v113 as i64)));
            l.src = l.v114;
            l.v405 = (((l.v121 as i64).wrapping_sub((l.v113 as i64))) as u64);
            let _ = memmove(&[(0_i64.wrapping_add(((2_i64.wrapping_mul((l.v122 as i64))).wrapping_add(4_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul((l.v113 as i64))).wrapping_add(4_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(4_i64.wrapping_mul(l.v402))]); 0_i64 })]);
            let _ = memmove(&[(0_i64.wrapping_add(((8_i64.wrapping_mul(l.v392)).wrapping_add(72_i64)))), (0_i64.wrapping_add(((8_i64.wrapping_mul((l.v122 as i64))).wrapping_add(56_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul(l.v402))]); 0_i64 })]);
            l.v123 = ((l.v405 as i64) as u32);
            l.v114 = l.src;
            l.v113 = (l.v392 as u64);
            l.v97 = l.v386;
            return Some(437);
        }
        437 => {
            let _ = ((l.v114.wrapping_add(((2_i64.wrapping_mul((l.v113 as i64))).wrapping_add(4_i64)))), l.v425);
            l.v124 = ((l.v121 as i64).wrapping_add(2_i64));
            let _ = ((l.v114.wrapping_add(((4_i64.wrapping_mul((l.v113 as i64))).wrapping_add(32_i64)))), l.v420);
            let _ = ((l.v114.wrapping_add(27_i64)), ((l.v121 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v122 as i64) < ((l.v121 as i64).wrapping_add(2_i64))) { 438 } else { 449 });
        }
        438 => {
            l.v125 = (((((l.v121 as i64).wrapping_sub((l.v113 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v125 as i64) != 0_i64) { 439 } else { 444 });
        }
        439 => {
            l.ii = 0_i64;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part11(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if (l.ii != (l.v125 as i64)) { 441 } else { 443 });
        }
        441 => {
            l.v127 = (l.v114.wrapping_add(((4_i64.wrapping_mul((l.v113 as i64))).wrapping_add((32_i64.wrapping_add((4_i64.wrapping_mul(l.ii))))))));
            let _ = (l.v127, l.v114);
            return Some(440);
        }
        442 => {
            let _ = ((l.v127.wrapping_add(52_i64)), ((l.v122 as i64).wrapping_add(0_i64)));
            return Some(440);
        }
        443 => {
            l.v122 = ((l.v122 as i64).wrapping_add(l.ii) as u64);
            return Some(444);
        }
        444 => {
            return Some(if ((l.v123 as i64) >= 3_i64) { 445 } else { 448 });
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v128 = (l.v114.wrapping_add(((4_i64.wrapping_mul((l.v122 as i64))).wrapping_add(28_i64))));
            let _ = (l.v128, l.v114);
            let _ = ((l.v128.wrapping_add(52_i64)), (l.v122 as i64));
            l.v129 = (l.v114.wrapping_add(((4_i64.wrapping_mul((l.v122 as i64))).wrapping_add(32_i64))));
            let _ = (l.v129, l.v114);
            let _ = ((l.v129.wrapping_add(52_i64)), ((l.v122 as i64).wrapping_add(1_i64)));
            l.v130 = (l.v114.wrapping_add(((4_i64.wrapping_mul((l.v122 as i64))).wrapping_add(36_i64))));
            let _ = (l.v130, l.v114);
            let _ = ((l.v130.wrapping_add(52_i64)), ((l.v122 as i64).wrapping_add(2_i64)));
            l.v131 = (l.v114.wrapping_add(((4_i64.wrapping_mul((l.v122 as i64))).wrapping_add(40_i64))));
            let _ = (l.v131, l.v114);
            let _ = ((l.v131.wrapping_add(52_i64)), ((l.v122 as i64).wrapping_add(3_i64)));
            l.v122 = ((l.v122 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v122 as i64) != l.v124) { 446 } else { 447 });
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            l.v101 = (l.v428.wrapping_add(1_i64));
            l.v100 = l.v97;
            return Some(366);
        }
        450 => {
            l.v112 = 0_i64;
            l.v97 = l.v386;
            l.v113 = (l.v392 as u64);
            l.v114 = l.src;
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v120 = (l.v90.wrapping_add((l.v112.wrapping_add(7_i64))));
            let _ = (l.v120, l.v90);
            let _ = ((l.v120.wrapping_add(26_i64)), 0_i64);
            l.v111 = (l.v111 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v111 != 0_i64) { 451 } else { 453 });
        }
        453 => {
            return Some(433);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(456);
        }
        456 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(457);
        }
        457 => {
            return Some(462);
        }
        458 => {
            l.v73 = malloc(&[0_i64]);
            return Some(if (l.v73 != 0_i64) { 459 } else { 461 });
        }
        459 => {
            let _ = (l.v73, 0_i64);
            let _ = ((l.v39.wrapping_add(15_i64)), l.v73);
            let _ = ((l.v39.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v73.wrapping_add(27_i64)), 1_i64);
            let _ = ((l.v73.wrapping_add(2_i64)), l.v374);
            l.v74 = l.v39;
            return Some(393);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(463);
        }
        463 => {
            l.v14 = 0_i64;
            l.v16 = l.v365;
            return Some(if (l.v17 != 13_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(219);
        }
        465 => {
            return Some(466);
        }
        466 => {
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v383 = l.v30;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ("function expected".as_ptr() as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 18_i64);
            l.v161 = ((l.v394 as i64) as u64);
            l.v162 = ((l.v429 as i64) as u64);
            return Some(if (l.v36 != 0_i64) { 467 } else { 471 });
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v226 = l.v383;
            return Some(469);
        }
        469 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v226 = (l.v226 as i64).wrapping_add(32_i64);
            l.v36 = (l.v36 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v36 != 0_i64) { 469 } else { 470 });
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(if (l.v409 != 0_i64) { 473 } else { 474 });
        }
        473 => {
            let _ = free(&[0_i64]);
            return Some(474);
        }
        474 => {
            l.v10 = l.v395;
            return Some(502);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v383 = l.v30;
            l.v60 = ((l.v38 as i64) as i32);
            l.v61 = (sub_1e47590(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v373 = ((l.v61 as i64) as f64);
            l.v16 = l.v365;
            return Some(if (((l.v60 as i64) == 3_i64) && ((((l.v61 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64)) { 477 } else { 480 });
        }
        477 => {
            return Some(478);
        }
        478 => {
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l.v30 = l.v383;
            return Some(219);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part12(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d028 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e87380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v382 as i64));
            l.v159 = ("handle expected".as_ptr() as i64);
            return Some(228);
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v383 = l.v30;
            l.v160 = ((l.v382 as i64) as u32);
            return Some(if ((l.v382 as i64) > (l.v397 as i64)) { 483 } else { 485 });
        }
        483 => {
            return Some(494);
        }
        484 => {
            return Some(485);
        }
        485 => {
            l.v220 = ((l.v382 as i64) as i32);
            return Some(486);
        }
        486 => {
            return Some(if true { 487 } else { 497 });
        }
        487 => {
            l.v221 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v222 = ((l.v221 as i64) != 0_i64);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), 4096_i64);
            let _ = sub_e8b090(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(497);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v223 = l.v383;
            return Some(if (l.v36 == l.v409) { 491 } else { 492 });
        }
        491 => {
            let _ = sub_1c2030(&[0_i64]);
            l.v223 = (l.v410 as i64);
            return Some(492);
        }
        492 => {
            l.v224 = (0_i64 as i128);
            l.v225 = l.v388;
            let _ = ((l.v223.wrapping_add((l.v388.wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            l.v383 = l.v223;
            let _ = ((l.v223.wrapping_add(l.v225)), (l.v224 as i64));
            let _ = (((l.v410 as i64).wrapping_add(1_i64)), 0_i64);
            l.v17 = (l.v225.wrapping_add(32_i64));
            l.v388 = l.v17;
            l.v160 = ((l.v220 as i64) as u32);
            return Some(if (((l.v220 as i64) > (l.v397 as i64)) || ((l.v222 as i64) != 0_i64)) { 493 } else { 496 });
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v8 = l.v396;
            return Some(506);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(486);
        }
        497 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v160 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v8 = l.v396;
            l.v161 = ((l.v394 as i64) as u64);
            l.v162 = ((l.v429 as i64) as u64);
            return Some(if (l.v36 == 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(472);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(468);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(504);
        }
        503 => {
            return Some(179);
        }
        504 => {
            return Some(507);
        }
        505 => {
            return Some(506);
        }
        506 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v409);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v410 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            l.v388 = (((((l.v388 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v10 = l.v395;
            l.v161 = ((l.v394 as i64) as u64);
            l.v162 = ((l.v429 as i64) as u64);
            return Some(507);
        }
        507 => {
            let _ = sub_1e492a0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v403 as i64).wrapping_sub(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (l.v388 != 2_i64) { 508 } else { 516 });
        }
        508 => {
            return Some(if (l.v388 != 0_i64) { 509 } else { 510 });
        }
        509 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = sub_e85060(&[0_i64, 0_i64]);
            return Some(510);
        }
        510 => {
            l.v358 = (0_i64.wrapping_add(2_i64));
            l.v359 = (0_i64.wrapping_add(1_i64));
            l.v360 = (((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v360 as i64) < (l.v394 as i64)) { 511 } else { 513 });
        }
        511 => {
            l.v361 = (24_i64.wrapping_mul((l.v360 as i64)));
            l.v362 = (l.v404.wrapping_add(l.v361));
            l.v363 = (l.v404.wrapping_add((l.v361.wrapping_add(4_i64))));
            return Some(515);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v363 = 1_i64;
            l.v362 = 0_i64;
            return Some(515);
        }
        515 => {
            l.v409 = l.v362;
            let _ = ((l.v410 as i64), l.v363);
            let _ = sub_30d028(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v409);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v8.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v412 = l.ptr;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e87380(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_e85060(&[0_i64, 0_i64]);
            return Some(516);
        }
        516 => {
            let _ = qmemcpy(&[l.ptr, (0_i64.wrapping_add(1_i64)), 24_i64]);
            // (*(void (__fastcall **)(unsigned __int64))(v162 + 192))(a1: v422);
            return Some(if (l.v8 == 0_i64) { 517 } else { 536 });
        }
        517 => {
            l.v179 = l.v8;
            l.v167 = ((l.v8.wrapping_add(44_i64)) as u32);
            return Some(518);
        }
        518 => {
            l.v200 = (l.ptr.wrapping_add(1_i64));
            l.v201 = (l.ptr.wrapping_add(2_i64));
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(1_i64)); (0_i64.wrapping_add(2_i64)) }) }) }) });
            l.v202 = (l.ptr.wrapping_add(0_i64));
            return Some(if (l.v201 != 0_i64) { 519 } else { 522 });
        }
        519 => {
            l.v203 = l.v200;
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part13(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b4e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v203 = (l.v203 as i64).wrapping_add(32_i64);
            l.v201 = (l.v201 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v201 != 0_i64) { 520 } else { 521 });
        }
        521 => {
            return Some(522);
        }
        522 => {
            l.v178 = ((if (l.v202 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v204 = l.v395;
            return Some(if (!((l.v178 as i64) != 0_i64)) { 523 } else { 524 });
        }
        523 => {
            let _ = free(&[0_i64]);
            return Some(524);
        }
        524 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | (((l.v179.wrapping_add(90_i64)) as u32) as i64)));
            return Some(if ((l.v179.wrapping_add(90_i64)) != 0_i64) { 525 } else { 534 });
        }
        525 => {
            return Some(if (l.v154 == 1_i64) { 526 } else { 527 });
        }
        526 => {
            let _ = sub_e8b4e0(&[0_i64, 0_i64, 0_i64]);
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(533);
        }
        527 => {
            return Some(if (((l.v431.wrapping_add(0_i64)) == 4_i64) && ({ let _ = ({ l.v154 = l.v433; (l.v154 as i64) }); (l.v433 != 0_i64) })) { 528 } else { 531 });
        }
        528 => {
            let _ = sub_1e46ef0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v433.wrapping_add(2_i64))]); 0_i64 })]);
            l.v205 = l.v432;
            l.v206 = (32_i64.wrapping_mul(l.v154));
            return Some(529);
        }
        529 => {
            l.v207 = (l.v205.wrapping_add(32_i64));
            let _ = sub_e8b4e0(&[0_i64, 0_i64, 0_i64]);
            l.v205 = l.v207;
            l.v206 = (l.v206 as i64).wrapping_sub(32_i64);
            return Some(if (l.v206 != 0_i64) { 529 } else { 530 });
        }
        530 => {
            return Some(532);
        }
        531 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e490f0(&[0_i64]);
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            let _ = sub_e8b330(&[0_i64]);
            l._ret = l.v154;
            return None;
        }
        535 => {
            return Some(536);
        }
        536 => {
            l.v165 = ((l.v8.wrapping_add(1_i64)) as u16);
            l.v166 = (l.v8.wrapping_add(1_i64));
            l.v167 = ((l.v8.wrapping_add(44_i64)) as u32);
            l.v168 = l.v390;
            l.v169 = (l.v390.wrapping_add(12_i64));
            return Some(if (l.v169 == 0_i64) { 537 } else { 543 });
        }
        537 => {
            l.v180 = ((l.v8.wrapping_add(1_i64)) as i32);
            l.v378 = ((l.v164 as i64) as f64);
            l.v181 = ((l.v8.wrapping_add(1_i64)) as u16);
            l.jj = malloc(&[0_i64]);
            return Some(if (l.jj != 0_i64) { 538 } else { 541 });
        }
        538 => {
            let _ = ((l.jj.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v168.wrapping_add(12_i64)), l.jj);
            let _ = ((l.v168.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.jj.wrapping_add(181_i64)), 1_i64);
            let _ = (l.jj, (l.v167 as i64));
            let _ = ((l.jj.wrapping_add(1_i64)), 0_i64);
            l.v164 = ((l.v378 as i64) as f64);
            let _ = ((l.jj.wrapping_add(22_i64)), (l.v378 as i64));
            let _ = ((l.jj.wrapping_add(92_i64)), 0_i64);
            l.v170 = 0_i64;
            l.v175 = (0_i64 as u64);
            l.v165 = ((l.v181 as i64) as u16);
            l.v166 = (((((l.v166 as i64) >> 32) << 32) | (((l.v180 as i64) as u32) as i64)));
            return Some(539);
        }
        539 => {
            l.v161 = ((l.v394 as i64) as u64);
            return Some(669);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(543);
        }
        543 => {
            l.v170 = (l.v390.wrapping_add(13_i64));
            l.v171 = l.v170;
            l.jj = (l.v390.wrapping_add(12_i64));
            return Some(544);
        }
        544 => {
            return Some(if true { 545 } else { 561 });
        }
        545 => {
            l.v173 = ((l.jj.wrapping_add(181_i64)) as u64);
            l.v174 = (16_i64.wrapping_mul((l.jj.wrapping_add(181_i64))));
            l.v175 = (-1_i64 as u64);
            l.v176 = l.jj;
            return Some(547);
        }
        546 => {
            l.jj = (l.jj.wrapping_add(((l.v175 as i64).wrapping_add(46_i64))));
            return Some(544);
        }
        547 => {
            return Some(if (l.v174 == 0_i64) { 548 } else { 550 });
        }
        548 => {
            l.v175 = ((l.jj.wrapping_add(181_i64)) as u64);
            return Some(557);
        }
        549 => {
            return Some(550);
        }
        550 => {
            l.v177 = ((if ((l.v167 as i64) < l.v176) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v178 = ((if ((l.v167 as i64) == l.v176) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v167 as i64) == l.v176) { 551 } else { 552 });
        }
        551 => {
            l.v163 = ((l.v176.wrapping_add(1_i64)).wrapping_neg());
            l.v177 = ((if ((l.v176.wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v178 = ((if ((l.v176.wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(552);
        }
        552 => {
            l.v163 = (((((l.v163 as i64) >> 8) << 8) | ((((if ((!((l.v177 as i64) != 0_i64)) && (!((l.v178 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }).wrapping_sub((l.v177 as i64))) as u8) as i64)));
            l.v176 = (l.v176 as i64).wrapping_add(2_i64);
            l.v175 = (l.v175 as i64).wrapping_add(1_i64) as u64;
            l.v174 = (l.v174 as i64).wrapping_sub(16_i64);
            return Some(if (l.v163 == 1_i64) { 547 } else { 553 });
        }
        553 => {
            return Some(if (l.v163 == 0_i64) { 554 } else { 556 });
        }
        554 => {
            return Some(670);
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v177 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v177 as i64) != 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(561);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part14(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(544);
        }
        561 => {
            l.v370 = l.jj;
            return Some(if ((l.v173 as i64) < 11_i64) { 562 } else { 566 });
        }
        562 => {
            l.v217 = (2_i64.wrapping_mul((l.v175 as i64)));
            l.v218 = (l.jj.wrapping_add((2_i64.wrapping_mul((l.v175 as i64)))));
            return Some(if ((l.v173 as i64) > (l.v175 as i64)) { 563 } else { 564 });
        }
        563 => {
            l.v385 = ((l.v8.wrapping_add(1_i64)) as u16);
            l.v396 = l.v8;
            l.v379 = ((l.v164 as i64) as f64);
            l.v421 = l.v166;
            l.v406 = l.v170;
            let _ = memmove(&[(0_i64.wrapping_add((l.v217.wrapping_add(2_i64)))), (0_i64.wrapping_add((2_i64.wrapping_mul((l.v175 as i64))))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(16_i64.wrapping_mul(((l.v173 as i64).wrapping_sub((l.v175 as i64)))))]); 0_i64 })]);
            l.v8 = l.v396;
            let _ = memmove(&[(0_i64.wrapping_add(((l.v217.wrapping_mul(8_i64)).wrapping_add(192_i64)))), (0_i64.wrapping_add(((l.v217.wrapping_mul(8_i64)).wrapping_add(176_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(16_i64.wrapping_mul(((l.v173 as i64).wrapping_sub((l.v175 as i64)))))]); 0_i64 })]);
            l.jj = l.v370;
            l.v170 = l.v406;
            l.v166 = (((((l.v166 as i64) >> 32) << 32) | ((l.v421 as u32) as i64)));
            l.v164 = ((l.v379 as i64) as f64);
            l.v165 = ((l.v385 as i64) as u16);
            return Some(564);
        }
        564 => {
            let _ = (l.v218, (l.v167 as i64));
            let _ = ((l.v218.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.jj.wrapping_add((l.v217.wrapping_add(22_i64)))), (l.v164 as i64));
            let _ = ((((l.jj.wrapping_add((l.v217.wrapping_add(23_i64)))) as u16) as i64), 0_i64);
            let _ = ((l.jj.wrapping_add(181_i64)), ((l.v173 as i64).wrapping_add(1_i64)));
            l.v168 = l.v390;
            return Some(539);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v396 = l.v8;
            l.v385 = ((l.v165 as i64) as u16);
            l.v380 = ((l.v164 as i64) as f64);
            l.v421 = l.v166;
            l.v406 = l.v170;
            l.v430 = l.v169;
            return Some(if ((l.v175 as i64) >= 5_i64) { 567 } else { 574 });
        }
        567 => {
            return Some(if ((l.v175 as i64) == 5_i64) { 568 } else { 569 });
        }
        568 => {
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v219 = 5_i64;
            return Some(573);
        }
        569 => {
            return Some(if ((l.v175 as i64) == 6_i64) { 570 } else { 571 });
        }
        570 => {
            l.v219 = 5_i64;
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v175 = (0_i64 as u64);
            return Some(572);
        }
        571 => {
            l.v175 = ((l.v175 as i64).wrapping_sub(7_i64) as u64);
            l.v219 = 6_i64;
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(572);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(575);
        }
        574 => {
            l.v219 = 4_i64;
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(575);
        }
        575 => {
            l.v287 = malloc(&[0_i64]);
            return Some(if (l.v287 == 0_i64) { 576 } else { 578 });
        }
        576 => {
            return Some(542);
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v288 = l.v287;
            l.v384 = ((((((l.v384 as i64) >> 32) << 32) | (((l.v161 as i64) as u32) as i64))) as u64);
            let _ = ((l.v287.wrapping_add(44_i64)), 0_i64);
            l.v289 = (l.v370.wrapping_add(181_i64));
            l.v290 = ((l.v289.wrapping_add((!l.v219))) as u64);
            let _ = ((l.v288.wrapping_add(181_i64)), (l.v290 as i64));
            return Some(if ((l.v290 as i64) >= 12_i64) { 579 } else { 580 });
        }
        579 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add((!l.v219))), 0_i64, 0_i64]);
            return Some(580);
        }
        580 => {
            l.v291 = (l.v219 as i16);
            l.v292 = (16_i64.wrapping_mul(l.v219));
            l.v383 = (((((l.v383 as i64) >> 16) << 16) | (((l.v370.wrapping_add((l.v292.wrapping_add(184_i64)))) as u16) as i64)));
            l.v403 = ((l.v370.wrapping_add((l.v292.wrapping_add(176_i64)))) as u64);
            l.n = ((l.v370.wrapping_add((l.v292.wrapping_add(8_i64)))) as u64);
            l.v397 = ((((((l.v397 as i64) >> 16) << 16) | (((l.v370.wrapping_add(l.v292)) as u16) as i64))) as i32);
            l.v293 = ((16_i64.wrapping_mul((l.v290 as i64))) as u64);
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add((l.v292.wrapping_add(16_i64)))), 0_i64]);
            let _ = memcpy(&[(0_i64.wrapping_add(88_i64)), (0_i64.wrapping_add((l.v292.wrapping_add(192_i64)))), 0_i64]);
            l.v294 = l.v370;
            let _ = ((l.v370.wrapping_add(181_i64)), (l.v291 as i64));
            l.v295 = l.v288;
            return Some(if ((l.v384 as i64) == 0_i64) { 581 } else { 582 });
        }
        581 => {
            l.v295 = l.v370;
            return Some(582);
        }
        582 => {
            l.v296 = ((l.v295.wrapping_add(181_i64)) as u64);
            l.v297 = (16_i64.wrapping_mul((l.v175 as i64)));
            l.v298 = ((l.v295.wrapping_add((16_i64.wrapping_mul((l.v175 as i64))))) as u64);
            l.v407 = l.v295;
            return Some(if ((l.v296 as i64) > (l.v175 as i64)) { 583 } else { 584 });
        }
        583 => {
            l.v384 = ((l.v295.wrapping_add((16_i64.wrapping_mul((l.v175 as i64))))) as u64);
            let _ = memmove(&[(0_i64.wrapping_add((l.v297.wrapping_add(16_i64)))), (0_i64.wrapping_add(l.v297)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(16_i64.wrapping_mul(((l.v296 as i64).wrapping_sub((l.v175 as i64)))))]); 0_i64 })]);
            let _ = memmove(&[(0_i64.wrapping_add((l.v297.wrapping_add(192_i64)))), (0_i64.wrapping_add((l.v297.wrapping_add(176_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(16_i64.wrapping_mul(((l.v296 as i64).wrapping_sub((l.v175 as i64)))))]); 0_i64 })]);
            l.v298 = ((l.v384 as i64) as u64);
            l.v295 = l.v407;
            l.v294 = l.v370;
            return Some(584);
        }
        584 => {
            let _ = ((l.v298 as i64), (l.v167 as i64));
            let _ = (((l.v298 as i64).wrapping_add(8_i64)), 0_i64);
            l.v164 = ((l.v380 as i64) as f64);
            let _ = ((l.v295.wrapping_add((l.v297.wrapping_add(176_i64)))), (l.v380 as i64));
            let _ = ((l.v295.wrapping_add((l.v297.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v295.wrapping_add(181_i64)), ((l.v296 as i64).wrapping_add(1_i64)));
            l.v299 = (l.v294.wrapping_add(44_i64));
            l.v300 = 0_i64;
            return Some(if (l.v299 == 0_i64) { 585 } else { 597 });
        }
        585 => {
            l.v168 = l.v390;
            l.v161 = ((l.v394 as i64) as u64);
            return Some(586);
        }
        586 => {
            l.v341 = malloc(&[0_i64]);
            return Some(if (l.v341 == 0_i64) { 587 } else { 589 });
        }
        587 => {
            return Some(588);
        }
        588 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(589);
        }
        589 => {
            let _ = ((l.v341.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v341.wrapping_add(181_i64)), 0_i64);
            l.v163 = l.v430;
            let _ = ((l.v341.wrapping_add(46_i64)), l.v430);
            l.v342 = l.v406;
            l.v343 = (l.v406.wrapping_add(1_i64));
            l.v165 = ((l.v385 as i64) as u16);
            l.v166 = (((((l.v166 as i64) >> 32) << 32) | ((l.v421 as u32) as i64)));
            return Some(if (l.v406 != -1_i64) { 590 } else { 595 });
        }
        590 => {
            let _ = ((l.v163.wrapping_add(352_i64)), l.v341);
            let _ = ((l.v163.wrapping_add(360_i64)), 0_i64);
            let _ = ((l.v168.wrapping_add(12_i64)), l.v341);
            let _ = ((l.v168.wrapping_add(13_i64)), l.v343);
            l.v164 = ((l.v380 as i64) as f64);
            return Some(if (l.v300 == l.v342) { 591 } else { 593 });
        }
        591 => {
            let _ = ((l.v341.wrapping_add(181_i64)), 1_i64);
            let _ = (l.v341, (l.v397 as i64));
            let _ = ((l.v341.wrapping_add(1_i64)), (l.n as i64));
            let _ = ((l.v341.wrapping_add(22_i64)), (l.v403 as i64));
            let _ = ((l.v341.wrapping_add(92_i64)), l.v383);
            let _ = ((l.v341.wrapping_add(47_i64)), l.v288);
            let _ = ((l.v288.wrapping_add(44_i64)), l.v341);
            let _ = ((l.v288.wrapping_add(180_i64)), 1_i64);
            l.v170 = l.v343;
            l.jj = l.v407;
            l.v8 = l.v396;
            return Some(669);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(376);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(378);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v161 = ((l.v394 as i64) as u64);
            return Some(598);
        }
        598 => {
            return Some(if true { 599 } else { 654 });
        }
        599 => {
            l.v163 = l.v383;
            l.v301 = ((l.v403 as i64) as u64);
            l.v302 = ((l.n as i64) as u64);
            l.v303 = ((l.v294.wrapping_add(180_i64)) as u64);
            l.v304 = ((l.v299.wrapping_add(181_i64)) as u64);
            l.v372 = l.v299;
            l.src = l.v288;
            l.v392 = (((((l.v392 as i64) >> 16) << 16) | ((l.v383 as u16) as i64)));
            l.v408 = ((l.v403 as i64) as u64);
            l.v405 = ((l.n as i64) as u64);
            l.v420 = (((((l.v420 as i64) >> 16) << 16) | (((l.v397 as i64) as u16) as i64)));
            l.v386 = (l.v304 as i64);
            return Some(if ((l.v304 as i64) < 11_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part15(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(654);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(if ((l.v303 as i64) >= 5_i64) { 603 } else { 610 });
        }
        603 => {
            return Some(if ((l.v303 as i64) == 5_i64) { 604 } else { 605 });
        }
        604 => {
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v384 = (5_i64 as u64);
            l.v391 = 5_i64;
            return Some(609);
        }
        605 => {
            return Some(if ((l.v303 as i64) == 6_i64) { 606 } else { 607 });
        }
        606 => {
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v391 = 5_i64;
            l.v384 = (0_i64 as u64);
            return Some(608);
        }
        607 => {
            l.v384 = (((l.v303 as i64).wrapping_sub(7_i64)) as u64);
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v391 = 6_i64;
            return Some(608);
        }
        608 => {
            return Some(609);
        }
        609 => {
            return Some(611);
        }
        610 => {
            l.v384 = ((l.v303 as i64) as u64);
            l.v391 = 4_i64;
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(611);
        }
        611 => {
            l.v425 = l.v300;
            l.v305 = malloc(&[0_i64]);
            return Some(if (l.v305 == 0_i64) { 612 } else { 614 });
        }
        612 => {
            return Some(588);
        }
        613 => {
            return Some(614);
        }
        614 => {
            l.v306 = l.v305;
            l.v402 = (((((l.v402 as i64) >> 32) << 32) | (((l.v161 as i64) as u32) as i64)));
            let _ = ((l.v305.wrapping_add(44_i64)), 0_i64);
            l.v307 = (l.v391 as i32);
            l.v241 = (((l.v372.wrapping_add(181_i64)).wrapping_add((!l.v391))) as u64);
            let _ = ((l.v305.wrapping_add(181_i64)), (l.v241 as i64));
            return Some(if ((l.v241 as i64) >= 12_i64) { 615 } else { 617 });
        }
        615 => {
            return Some(126);
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v288 = l.v305;
            l.v308 = (16_i64.wrapping_mul((l.v307 as i64)));
            l.v383 = (((((l.v383 as i64) >> 16) << 16) | (((l.v372.wrapping_add((l.v308.wrapping_add(184_i64)))) as u16) as i64)));
            l.v403 = ((l.v372.wrapping_add((l.v308.wrapping_add(176_i64)))) as u64);
            l.n = ((l.v372.wrapping_add((l.v308.wrapping_add(8_i64)))) as u64);
            l.v397 = ((((((l.v397 as i64) >> 16) << 16) | (((l.v372.wrapping_add(l.v308)) as u16) as i64))) as i32);
            l.v309 = ((16_i64.wrapping_mul((l.v241 as i64))) as u64);
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add((l.v308.wrapping_add(16_i64)))), 0_i64]);
            let _ = memcpy(&[(0_i64.wrapping_add(88_i64)), (0_i64.wrapping_add((l.v308.wrapping_add(192_i64)))), 0_i64]);
            l.v310 = l.v391;
            let _ = ((l.v372.wrapping_add(181_i64)), l.v391);
            l.v311 = ((l.v306.wrapping_add(181_i64)) as u64);
            l.v312 = (((l.v311 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v311 as i64) > 11_i64) { 618 } else { 619 });
        }
        618 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(619);
        }
        619 => {
            return Some(if ((l.v386.wrapping_sub(l.v310)) != (l.v312 as i64)) { 620 } else { 622 });
        }
        620 => {
            return Some(129);
        }
        621 => {
            return Some(622);
        }
        622 => {
            let _ = memcpy(&[(0_i64.wrapping_add(184_i64)), (0_i64.wrapping_add(((4_i64.wrapping_mul(l.v310)).wrapping_add(188_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul((l.v312 as i64)))]); 0_i64 })]);
            l.v313 = ((l.v312 as i64) & 3_i64);
            return Some(if ((l.v311 as i64) >= 3_i64) { 623 } else { 629 });
        }
        623 => {
            l.v316 = ((l.v312 as i64) & 28_i64);
            l.v314 = 0_i64;
            l.v315 = (l.v402 as i8);
            return Some(624);
        }
        624 => {
            l.v317 = (l.v306.wrapping_add(((4_i64.wrapping_mul(l.v314)).wrapping_add(184_i64))));
            let _ = ((l.v317.wrapping_add(352_i64)), l.v306);
            l.v318 = (l.v314 as i16);
            let _ = ((l.v317.wrapping_add(360_i64)), l.v314);
            l.v319 = (l.v306.wrapping_add(((4_i64.wrapping_mul(l.v314)).wrapping_add(188_i64))));
            let _ = ((l.v319.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v319.wrapping_add(360_i64)), (l.v314.wrapping_add(1_i64)));
            l.v320 = (l.v306.wrapping_add(((4_i64.wrapping_mul(l.v314)).wrapping_add(192_i64))));
            let _ = ((l.v320.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v320.wrapping_add(360_i64)), (l.v314.wrapping_add(2_i64)));
            l.v321 = (l.v306.wrapping_add(((4_i64.wrapping_mul(l.v314)).wrapping_add(196_i64))));
            l.v314 = (l.v314 as i64).wrapping_add(4_i64);
            let _ = ((l.v321.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v321.wrapping_add(360_i64)), ((l.v318 as i64).wrapping_add(3_i64)));
            return Some(if (l.v314 != l.v316) { 624 } else { 625 });
        }
        625 => {
            l.v294 = l.v372;
            return Some(if (l.v313 == 0_i64) { 626 } else { 628 });
        }
        626 => {
            return Some(633);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(630);
        }
        629 => {
            l.v314 = 0_i64;
            l.v294 = l.v372;
            l.v315 = (l.v402 as i8);
            return Some(630);
        }
        630 => {
            return Some(631);
        }
        631 => {
            l.v322 = (l.v306.wrapping_add(((4_i64.wrapping_mul(l.v314)).wrapping_add(184_i64))));
            let _ = ((l.v322.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v322.wrapping_add(360_i64)), 0_i64);
            l.v313 = (l.v313 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v313 != 0_i64) { 631 } else { 632 });
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(if ((l.v315 as i64) == 0_i64) { 634 } else { 635 });
        }
        634 => {
            l.v306 = l.v294;
            return Some(635);
        }
        635 => {
            l.v323 = ((l.v306.wrapping_add(181_i64)) as u64);
            l.v324 = ((l.v384 as i64) as u64);
            l.v325 = (((l.v384 as i64).wrapping_add(1_i64)) as u64);
            l.v326 = (8_i64.wrapping_mul((l.v384 as i64)));
            l.v327 = (l.v306.wrapping_add((8_i64.wrapping_mul((l.v384 as i64)))));
            l.v328 = (((l.v323 as i64).wrapping_sub((l.v384 as i64))) as u32);
            return Some(if ((l.v323 as i64) <= (l.v384 as i64)) { 636 } else { 637 });
        }
        636 => {
            let _ = (l.v327, l.v420);
            let _ = ((l.v327.wrapping_add(1_i64)), (l.v405 as i64));
            let _ = ((l.v306.wrapping_add((l.v326.wrapping_add(88_i64)))), (l.v408 as i64));
            let _ = ((l.v306.wrapping_add((l.v326.wrapping_add(92_i64)))), l.v392);
            return Some(638);
        }
        637 => {
            l.v428 = (16_i64.wrapping_mul((l.v325 as i64)));
            l.v402 = ((l.v323 as i64).wrapping_sub((l.v384 as i64)));
            l.v329 = ((16_i64.wrapping_mul(((l.v323 as i64).wrapping_sub((l.v384 as i64))))) as u64);
            l.v426 = ((l.v329 as i64) as u64);
            l.v427 = (l.v306.wrapping_add((8_i64.wrapping_mul((l.v384 as i64)))));
            l.v386 = ((l.v323 as i64).wrapping_sub((l.v384 as i64)));
            l.v391 = (16_i64.wrapping_mul((l.v384 as i64)));
            let _ = memmove(&[(0_i64.wrapping_add((8_i64.wrapping_mul((l.v325 as i64))))), 0_i64, 0_i64]);
            let _ = memmove(&[(0_i64.wrapping_add((l.v428.wrapping_add(176_i64)))), (0_i64.wrapping_add((l.v391.wrapping_add(176_i64)))), 0_i64]);
            l.v330 = l.v427;
            let _ = (l.v427, l.v420);
            let _ = ((l.v330.wrapping_add(1_i64)), (l.v405 as i64));
            l.v331 = l.v391;
            let _ = ((l.v306.wrapping_add((l.v391.wrapping_add(176_i64)))), (l.v408 as i64));
            let _ = ((l.v306.wrapping_add((l.v331.wrapping_add(184_i64)))), l.v392);
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul((l.v384 as i64))).wrapping_add(192_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v325 as i64))).wrapping_add(184_i64)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul(l.v402))]); 0_i64 })]);
            l.v328 = (l.v386 as u32);
            l.v324 = ((l.v384 as i64) as u64);
            l.v294 = l.v372;
            return Some(638);
        }
        638 => {
            l.v164 = ((l.v380 as i64) as f64);
            l.v332 = ((l.v323 as i64).wrapping_add(2_i64));
            let _ = ((l.v306.wrapping_add(((4_i64.wrapping_mul((l.v324 as i64))).wrapping_add(188_i64)))), l.src);
            let _ = ((l.v306.wrapping_add(181_i64)), ((l.v323 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v325 as i64) < ((l.v323 as i64).wrapping_add(2_i64))) { 639 } else { 650 });
        }
        639 => {
            l.v333 = (((((l.v323 as i64).wrapping_sub((l.v324 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v333 as i64) != 0_i64) { 640 } else { 645 });
        }
        _ => None,
    }
}

// split-helper 17/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part16(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v334 = (l.v306.wrapping_add(((4_i64.wrapping_mul((l.v324 as i64))).wrapping_add(188_i64))));
            l.kk = 0_i64;
            return Some(641);
        }
        641 => {
            return Some(if (l.kk != (l.v333 as i64)) { 642 } else { 644 });
        }
        642 => {
            l.v336 = (l.v334.wrapping_add((8_i64.wrapping_mul(l.kk))));
            let _ = ((l.v336.wrapping_add(352_i64)), l.v306);
            return Some(641);
        }
        643 => {
            let _ = ((l.v336.wrapping_add(360_i64)), (0_i64.wrapping_add((l.v325 as i64))));
            return Some(641);
        }
        644 => {
            l.v325 = ((l.v325 as i64).wrapping_add(l.kk) as u64);
            return Some(645);
        }
        645 => {
            return Some(if ((l.v328 as i64) >= 3_i64) { 646 } else { 649 });
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v337 = (l.v306.wrapping_add(((4_i64.wrapping_mul((l.v325 as i64))).wrapping_add(184_i64))));
            let _ = ((l.v337.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v337.wrapping_add(360_i64)), (l.v325 as i64));
            l.v338 = (l.v306.wrapping_add(((4_i64.wrapping_mul((l.v325 as i64))).wrapping_add(188_i64))));
            let _ = ((l.v338.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v338.wrapping_add(360_i64)), ((l.v325 as i64).wrapping_add(1_i64)));
            l.v339 = (l.v306.wrapping_add(((4_i64.wrapping_mul((l.v325 as i64))).wrapping_add(192_i64))));
            let _ = ((l.v339.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v339.wrapping_add(360_i64)), ((l.v325 as i64).wrapping_add(2_i64)));
            l.v340 = (l.v306.wrapping_add(((4_i64.wrapping_mul((l.v325 as i64))).wrapping_add(196_i64))));
            let _ = ((l.v340.wrapping_add(352_i64)), l.v306);
            let _ = ((l.v340.wrapping_add(360_i64)), ((l.v325 as i64).wrapping_add(3_i64)));
            l.v325 = ((l.v325 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v325 as i64) != l.v332) { 647 } else { 648 });
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(650);
        }
        650 => {
            l.v300 = (l.v425.wrapping_add(1_i64));
            l.v299 = (l.v294.wrapping_add(44_i64));
            l.v168 = l.v390;
            l.v161 = ((l.v394 as i64) as u64);
            return Some(if (l.v299 == 0_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(586);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(598);
        }
        654 => {
            l.v344 = l.v299;
            l.v391 = (((((l.v391 as i64) >> 32) << 32) | ((((l.v304 as i64).wrapping_add(1_i64)) as u32) as i64)));
            l.v345 = (((l.v303 as i64).wrapping_add(1_i64)) as u64);
            l.v346 = (l.v299.wrapping_add((16_i64.wrapping_mul((l.v303 as i64)))));
            return Some(if ((l.v303 as i64) >= (l.v304 as i64)) { 655 } else { 656 });
        }
        655 => {
            let _ = (l.v346, (l.v397 as i64));
            let _ = ((l.v346.wrapping_add(1_i64)), (l.v302 as i64));
            l.v350 = (16_i64.wrapping_mul((l.v303 as i64)));
            let _ = ((l.v344.wrapping_add((l.v350.wrapping_add(176_i64)))), (l.v301 as i64));
            let _ = ((l.v344.wrapping_add((l.v350.wrapping_add(184_i64)))), l.v163);
            l.v8 = l.v396;
            l.v165 = ((l.v385 as i64) as u16);
            l.v166 = (((((l.v166 as i64) >> 32) << 32) | ((l.v421 as u32) as i64)));
            l.v170 = l.v406;
            l.v349 = l.src;
            return Some(657);
        }
        656 => {
            l.v383 = (16_i64.wrapping_mul((l.v345 as i64)));
            l.v347 = (((l.v304 as i64).wrapping_sub((l.v303 as i64))) as u64);
            l.v403 = ((16_i64.wrapping_mul(((l.v304 as i64).wrapping_sub((l.v303 as i64))))) as u64);
            l.v384 = ((l.v303 as i64) as u64);
            let _ = memmove(&[(0_i64.wrapping_add(l.v299)), (0_i64.wrapping_add((16_i64.wrapping_mul((l.v303 as i64))))), 0_i64]);
            l.v348 = (16_i64.wrapping_mul((l.v384 as i64)));
            let _ = memmove(&[(0_i64.wrapping_add((l.v372.wrapping_add(176_i64)))), (0_i64.wrapping_add((l.v348.wrapping_add(176_i64)))), 0_i64]);
            let _ = (l.v346, l.v420);
            let _ = ((l.v346.wrapping_add(1_i64)), (l.v405 as i64));
            let _ = ((l.v372.wrapping_add((l.v348.wrapping_add(176_i64)))), (l.v408 as i64));
            let _ = ((l.v372.wrapping_add((l.v348.wrapping_add(184_i64)))), l.v392);
            l.v161 = ((l.v394 as i64) as u64);
            l.v349 = l.src;
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul((l.v384 as i64))).wrapping_add(192_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v345 as i64))).wrapping_add(184_i64)))), (0_i64.wrapping_mul((l.v347 as i64)))]);
            l.v304 = (l.v386 as u64);
            l.v303 = ((l.v384 as i64) as u64);
            l.v344 = l.v372;
            l.v164 = ((l.v380 as i64) as f64);
            l.v8 = l.v396;
            l.v165 = ((l.v385 as i64) as u16);
            l.v166 = (((((l.v166 as i64) >> 32) << 32) | ((l.v421 as u32) as i64)));
            l.v170 = l.v406;
            return Some(657);
        }
        657 => {
            let _ = ((l.v344.wrapping_add(((4_i64.wrapping_mul((l.v303 as i64))).wrapping_add(188_i64)))), l.v349);
            let _ = ((l.v344.wrapping_add(181_i64)), l.v391);
            l.v168 = l.v390;
            return Some(if ((l.v345 as i64) >= ((l.v304 as i64).wrapping_add(2_i64))) { 658 } else { 659 });
        }
        658 => {
            l.jj = l.v407;
            return Some(668);
        }
        659 => {
            l.v351 = ((l.v165 as i64) as u16);
            return Some(if (((((l.v304 as i64).wrapping_sub((l.v303 as i64))).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 660 } else { 663 });
        }
        660 => {
            l.v163 = (l.v372.wrapping_add(((4_i64.wrapping_mul((l.v303 as i64))).wrapping_add(188_i64))));
            l.v352 = 0_i64;
            return Some(661);
        }
        661 => {
            l.v353 = (l.v163.wrapping_add((8_i64.wrapping_mul(l.v352))));
            let _ = ((l.v353.wrapping_add(352_i64)), l.v372);
            let _ = ((l.v353.wrapping_add(360_i64)), (0_i64.wrapping_add((l.v345 as i64))));
            return Some(if (((((l.v304 as i64).wrapping_sub((l.v303 as i64))).wrapping_add(1_i64)) & 3_i64) != l.v352) { 661 } else { 662 });
        }
        662 => {
            l.v345 = ((l.v345 as i64).wrapping_add(l.v352) as u64);
            return Some(663);
        }
        663 => {
            return Some(if (((l.v304 as i64).wrapping_sub((l.v303 as i64))) >= 3_i64) { 664 } else { 667 });
        }
        664 => {
            l.v163 = l.v372;
            return Some(665);
        }
        665 => {
            l.v354 = (l.v372.wrapping_add(((4_i64.wrapping_mul((l.v345 as i64))).wrapping_add(184_i64))));
            let _ = ((l.v354.wrapping_add(352_i64)), l.v372);
            let _ = ((l.v354.wrapping_add(360_i64)), (l.v345 as i64));
            l.v355 = (l.v372.wrapping_add(((4_i64.wrapping_mul((l.v345 as i64))).wrapping_add(188_i64))));
            let _ = ((l.v355.wrapping_add(352_i64)), l.v372);
            let _ = ((l.v355.wrapping_add(360_i64)), ((l.v345 as i64).wrapping_add(1_i64)));
            l.v356 = (l.v372.wrapping_add(((4_i64.wrapping_mul((l.v345 as i64))).wrapping_add(192_i64))));
            let _ = ((l.v356.wrapping_add(352_i64)), l.v372);
            let _ = ((l.v356.wrapping_add(360_i64)), ((l.v345 as i64).wrapping_add(2_i64)));
            l.v357 = (l.v372.wrapping_add(((4_i64.wrapping_mul((l.v345 as i64))).wrapping_add(196_i64))));
            let _ = ((l.v357.wrapping_add(352_i64)), l.v372);
            let _ = ((l.v357.wrapping_add(360_i64)), ((l.v345 as i64).wrapping_add(3_i64)));
            l.v345 = ((l.v345 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v345 as i64) != ((l.v304 as i64).wrapping_add(2_i64))) { 665 } else { 666 });
        }
        666 => {
            return Some(667);
        }
        667 => {
            l.jj = l.v407;
            l.v168 = l.v390;
            l.v161 = ((l.v394 as i64) as u64);
            l.v165 = ((l.v351 as i64) as u16);
            l.v170 = l.v406;
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            let _ = (0_i64.wrapping_add(14_i64));
            return Some(670);
        }
        670 => {
            l.v182 = (2_i64.wrapping_mul((l.v175 as i64)));
            l.v183 = (l.jj.wrapping_add((l.v182.wrapping_add(22_i64))));
            return Some(if ((l.v183 > (l.v164 as i64)) || (((l.v164 as i64).wrapping_sub(l.v183)) >= l.v166)) { 671 } else { 676 });
        }
        671 => {
            let _ = (l.v183, (l.v164 as i64));
            let _ = ((((l.jj.wrapping_add((l.v182.wrapping_add(23_i64)))) as u16) as i64), 0_i64);
            l.v184 = (0_i64 as u16);
            return Some(if ((l.v165 as i64) == 0_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(683);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(678);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v184 = ((l.jj.wrapping_add((l.v182.wrapping_add(23_i64)))) as u16);
            return Some(if ((l.v184 as i64) < (l.v165 as i64)) { 677 } else { 682 });
        }
        677 => {
            return Some(678);
        }
        678 => {
            let _ = ((((l.jj.wrapping_add((l.v182.wrapping_add(23_i64)))) as u16) as i64), ((l.v184 as i64).wrapping_add(1_i64)));
            l.v198 = ((l.v168.wrapping_add(14_i64)) as u64);
            l.v179 = l.v8;
            return Some(if ((l.v198 as i64) >= 4097_i64) { 679 } else { 680 });
        }
        679 => {
            l.v199 = (l.v168.wrapping_add(12_i64));
            let _ = ((l.v168.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v168.wrapping_add(14_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v199);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v170);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v198 as i64));
            let _ = sub_e78d10(&[0_i64, 0_i64, 0_i64]);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part17(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(518);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            l.v185 = (48_i64.wrapping_mul((l.v161 as i64)));
            l.v186 = l.v404;
            l.v187 = l.v395;
            return Some(684);
        }
        684 => {
            return Some(if (l.v185 != 0_i64) { 685 } else { 710 });
        }
        685 => {
            l.v188 = ((l.v186.wrapping_add(16_i64)) as i8);
            l.v186 = (l.v186 as i64).wrapping_add(24_i64);
            l.v185 = (l.v185 as i64).wrapping_sub(48_i64);
            return Some(if (((l.v188 as i64).wrapping_sub(13_i64)) < 2_i64) { 686 } else { 709 });
        }
        686 => {
            l.v189 = l.v168;
            let _ = sub_1e49a90(&[0_i64, 0_i64, 0_i64]);
            l.v369 = (l.ptr.wrapping_add(1_i64));
            l.v192 = (l.ptr.wrapping_add(2_i64));
            l.v193 = (l.v394 as i64);
            return Some(if ((l.ptr.wrapping_add(2_i64)) < (l.v394 as i64)) { 687 } else { 688 });
        }
        687 => {
            l.v193 = (l.ptr.wrapping_add(2_i64));
            return Some(688);
        }
        688 => {
            return Some(if (l.v193 != 0_i64) { 689 } else { 701 });
        }
        689 => {
            l.v194 = l.v193;
            l.v195 = (l.v189.wrapping_add(15_i64));
            l.v404 = (l.v404 as i64).wrapping_add(8_i64);
            l.v196 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(690);
        }
        690 => {
            return Some(if (((l.v196.wrapping_sub(8_i64)) == 2_i64) && ((l.v404.wrapping_sub(13_i64)) < 2_i64)) { 691 } else { 699 });
        }
        691 => {
            let _ = sub_e8b750(&[0_i64, ({ let _ = (0_i64, [((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), l.v196])]); 0_i64 })]);
            let _ = sub_1e490f0(&[0_i64]);
            l.v197 = l.v196;
            return Some(if (l.v196 > ((9.223372036854775e18_f64).to_bits() as i64)) { 692 } else { 693 });
        }
        692 => {
            l.v197 = 9223372036854775807_i64;
            return Some(693);
        }
        693 => {
            l.v75 = ((l.v197.wrapping_shl((32_i64 as u32))) as u64);
            return Some(if (l.v197 > 2147483647_i64) { 694 } else { 695 });
        }
        694 => {
            l.v75 = (513_i64 as u64);
            return Some(695);
        }
        695 => {
            return Some(if ((l.v75 as i64) == 1_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(398);
        }
        697 => {
            return Some(698);
        }
        698 => {
            let _ = sub_1e48510(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v75 as i64)]); 0_i64 })]);
            return Some(699);
        }
        699 => {
            l.v404 = (l.v404 as i64).wrapping_add(24_i64);
            l.v196 = (l.v196 as i64).wrapping_add(4_i64);
            l.v194 = (l.v194 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v194 != 0_i64) { 690 } else { 700 });
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v214 = l.v395;
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v215 = (l.ptr.wrapping_add(0_i64));
            return Some(if (l.v192 != 0_i64) { 702 } else { 705 });
        }
        702 => {
            l.v216 = l.v369;
            return Some(703);
        }
        703 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v216 = (l.v216 as i64).wrapping_add(32_i64);
            l.v192 = (l.v192 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v192 != 0_i64) { 703 } else { 704 });
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(if (l.v215 != 0_i64) { 706 } else { 707 });
        }
        706 => {
            let _ = free(&[0_i64]);
            return Some(707);
        }
        707 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e49860(&[0_i64, 0_i64]);
            l._ret = l.v154;
            return None;
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(684);
        }
        710 => {
            l.v208 = l.v8;
            l.v209 = (l.ptr.wrapping_add(0_i64));
            l.v210 = (l.ptr.wrapping_add(1_i64));
            l.v211 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 711 } else { 714 });
        }
        711 => {
            l.v212 = (l.ptr.wrapping_add(1_i64));
            return Some(712);
        }
        712 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v212 = (l.v212 as i64).wrapping_add(32_i64);
            l.v211 = (l.v211 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v211 != 0_i64) { 712 } else { 713 });
        }
        713 => {
            return Some(714);
        }
        714 => {
            return Some(if (l.v209 != 0_i64) { 715 } else { 716 });
        }
        715 => {
            let _ = free(&[0_i64]);
            return Some(716);
        }
        716 => {
            return Some(if ((l.v208.wrapping_add(90_i64)) != 0_i64) { 717 } else { 722 });
        }
        717 => {
            return Some(if (((l.v208.wrapping_add(8_i64)) == 7_i64) && (bcmp(&[({ let _ = (0_i64, [(l.v208.wrapping_add(7_i64))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64)) { 718 } else { 719 });
        }
        718 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e49860(&[0_i64, 0_i64]);
            return Some(720);
        }
        719 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = sub_1e490f0(&[0_i64]);
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/19 | addr=0xe87ae0 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=720..725
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e87ae0_part18(l: &mut LocalsE87AE0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l._ret = l.v154;
            return None;
        }
        721 => {
            return Some(722);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l.v154 = (((((l.v154 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l._ret = l.v154;
            return None;
        }
        724 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe87ae0 | size=13642B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e87ae0(mut a1: i64) -> i64 {
    let mut l = LocalsE87AE0 {
        a1,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_i64,
        m: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        src: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i32,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i32,
        v110: 0_i32,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i16,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_u64,
        v123: 0_u32,
        v124: 0_i64,
        v125: 0_i32,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i32,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_u64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i8,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_u32,
        v161: 0_u64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0.0_f64,
        v165: 0_u16,
        v166: 0_i64,
        v167: 0_u32,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: false,
        v178: false,
        v179: 0_i64,
        v18: 0_u16,
        v180: 0_i32,
        v181: 0_u16,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_u16,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i8,
        v189: 0_i64,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0_i64,
        v2: 0_i32,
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
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v220: 0_i32,
        v221: false,
        v222: false,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_u16,
        v235: 0_i64,
        v236: 0_u64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u64,
        v240: 0_i64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_u64,
        v246: 0_i8,
        v247: 0_u64,
        v248: 0_i64,
        v249: 0_i16,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_u64,
        v256: 0_u32,
        v257: 0_i32,
        v258: 0_u64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i32,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_u64,
        v269: 0_u64,
        v27: 0_i8,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_u16,
        v275: 0_i64,
        v276: 0_u64,
        v277: 0_u64,
        v278: 0_i8,
        v279: 0_u32,
        v28: 0_i64,
        v280: 0_i32,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_u64,
        v291: 0_i16,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0_u64,
        v299: 0_i64,
        v3: 0_i32,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_u64,
        v303: 0_u64,
        v304: 0_u64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i32,
        v308: 0_i64,
        v309: 0_u64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_u64,
        v312: 0_i32,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i8,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i16,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_u64,
        v324: 0_u64,
        v325: 0_u64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_u32,
        v329: 0_u64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i32,
        v334: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_u64,
        v346: 0_i64,
        v347: 0_u64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_u16,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0.0_f64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u32,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0.0_f64,
        v374: 0_i64,
        v375: 0.0_f64,
        v376: 0.0_f64,
        v377: 0_i8,
        v378: 0.0_f64,
        v379: 0.0_f64,
        v38: 0_i32,
        v380: 0.0_f64,
        v381: 0_i64,
        v382: 0_u32,
        v383: 0_i64,
        v384: 0_u64,
        v385: 0_u16,
        v386: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v394: 0_u64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i32,
        v399: 0_i64,
        v4: 0.0_f64,
        v40: 0_u32,
        v402: 0_i64,
        v403: 0_u64,
        v404: 0_i64,
        v405: 0_u64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_u64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i128,
        v412: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_u64,
        v423: 0_i32,
        v424: 0_i16,
        v425: 0_i64,
        v426: 0_u64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_u64,
        v43: 0_u64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v44: 0_u64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_i8,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i32,
        v55: 0_i64,
        v56: 0.0_f64,
        v57: 0_i32,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v6: 0_u64,
        v60: 0_i32,
        v61: 0.0_f64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i32,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0_i64,
        v7: 0_u8,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_u32,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_u8,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_i16,
        v95: 0_i64,
        v96: 0_i16,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e87ae0_part0(&mut l, _pc),
            1 => sub_e87ae0_part1(&mut l, _pc),
            2 => sub_e87ae0_part2(&mut l, _pc),
            3 => sub_e87ae0_part3(&mut l, _pc),
            4 => sub_e87ae0_part4(&mut l, _pc),
            5 => sub_e87ae0_part5(&mut l, _pc),
            6 => sub_e87ae0_part6(&mut l, _pc),
            7 => sub_e87ae0_part7(&mut l, _pc),
            8 => sub_e87ae0_part8(&mut l, _pc),
            9 => sub_e87ae0_part9(&mut l, _pc),
            10 => sub_e87ae0_part10(&mut l, _pc),
            11 => sub_e87ae0_part11(&mut l, _pc),
            12 => sub_e87ae0_part12(&mut l, _pc),
            13 => sub_e87ae0_part13(&mut l, _pc),
            14 => sub_e87ae0_part14(&mut l, _pc),
            15 => sub_e87ae0_part15(&mut l, _pc),
            16 => sub_e87ae0_part16(&mut l, _pc),
            17 => sub_e87ae0_part17(&mut l, _pc),
            18 => sub_e87ae0_part18(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xe8b3f0 | size=231B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b3f0(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut size: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: bool = false;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: u64 = 0_u64;
    let mut v19: i32 = 0_i32;
    let mut v21: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u32 = 0_u32;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a2;
                v4 = ((a2.wrapping_add(1_i64)) as u32);
                v5 = ((a2.wrapping_add(2_i64)) as u64);
                v18 = (0_i64 as u64);
                v6 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
                v7 = v6;
                v8 = ((v18 as i64) as u64);
                _pc = if ((v5 as i64) < (v18 as i64)) { 1 } else { 2 };
            }
            1 => {
                v8 = ((v5 as i64) as u64);
                _pc = 2;
            }
            2 => {
                result = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v19 as i64) == 1_i64) { 3 } else { 9 };
            }
            3 => {
                v13 = ((size as i64) as u64);
                _pc = if ((size as i64) > (v8 as i64)) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                v14 = ((if ((size as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (((size as i64) & -9223372036854775808_i64) != 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                _pc = 13;
            }
            9 => {
                v7 = (size as i64);
                v13 = (v21 as u64);
                v14 = ((if (v21 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (v21 < 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 7;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((v14 as i64) != 0_i64) { 14 } else { 15 };
            }
            14 => {
                v16 = 1_i64;
                _pc = 18;
            }
            15 => {
                v15 = malloc(&[0_i64]);
                _pc = if (v15 == 0_i64) { 16 } else { 17 };
            }
            16 => {
                v17 = (sub_16c973(&[0_i64, 0_i64]) as f64);
                let _ = sub_172823(&[0_i64]);
                _pc = 17;
            }
            17 => {
                v16 = v15;
                result = memcpy(&[0_i64, 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = (a1, (v13 as i64));
                let _ = ((a1.wrapping_add(1_i64)), v16);
                let _ = ((a1.wrapping_add(2_i64)), (v13 as i64));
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

// evidence=ida-playable | addr=0xe8bb40 | size=378B | source=crates/kr-script/src/luau_vm.rs:253
// attributed_module=kr_script::luau_vm | attr_crate=kr-script | attr_source=crates/kr-script/src/luau_vm.rs:253 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8bb40(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut size: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i32 = 0_i32;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i32 = 0_i32;
    let mut v20: f64 = 0.0_f64;
    let mut v21: i64 = 0_i64;
    let mut v22: i32 = 0_i32;
    let mut v24: u64 = 0_u64;
    let mut v8: i32 = 0_i32;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v8 = (sub_1e472d0(&[0_i64, 0_i64]) as i32);
    match (v8 as i64) {
        6_i64 => { /* unrecovered variant at 0xe8bb40 */
            v21 = 0_i64;
            v11 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
            v12 = 0_i64;
            if (v21 < 0_i64) {
                v12 = v21;
            }
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            if ((v22 as i64) == 1_i64) {
                v15 = (size as i64);
                if ((size as i64) > v12) {
                    let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
                }
                v16 = ((a4.wrapping_sub(((size as i64).wrapping_shr((6_i64 as u32))))) as i32);
                if (a4 < ((size as i64).wrapping_shr((6_i64 as u32)))) {
                    v16 = (0_i64 as i32);
                }
                let _ = (a4, (v16 as i64));
            } else {
                v11 = (size as i64);
                v15 = (v24 as i64);
                v19 = ((a4.wrapping_sub(((v24 as i64).wrapping_shr((6_i64 as u32))))) as i32);
                if (a4 < ((v24 as i64).wrapping_shr((6_i64 as u32)))) {
                    v19 = (0_i64 as i32);
                }
                let _ = (a4, (v19 as i64));
                if (v15 < 0_i64) {
                    let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
                }
            }
            if (v15 != 0_i64) {
                v17 = malloc(&[0_i64]);
                if (v17 == 0_i64) {
                    v20 = (sub_16c973(&[0_i64, 0_i64]) as f64);
                    let _ = sub_172823(&[0_i64]);
                }
                v18 = v17;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            } else {
                v18 = 1_i64;
            }
            let _ = ((a1.wrapping_add(8_i64)), v15);
            let _ = ((a1.wrapping_add(16_i64)), v18);
            let _ = ((a1.wrapping_add(24_i64)), v15);
            result = (3_i64 as i8);
        }
        3_i64 => { /* unrecovered variant at 0xe8bb40 */
            let _ = ((a1.wrapping_add(8_i64)), sub_1e47590(&[0_i64, 0_i64, 0_i64]));
            result = (2_i64 as i8);
        }
        1_i64 => { /* unrecovered variant at 0xe8bb40 */
            let _ = ((a1.wrapping_add(1_i64)), (if (sub_1e47790(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 1_i64 } else { 0_i64 }));
            result = (1_i64 as i8);
        }
        _ => { /* unrecovered default arm at 0xe8bb40 */
            result = (0_i64 as i8);
        }
        _ => { /* unrecovered default arm at 0xe8bb40 */ }
    }
    let _ = (a1, (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// split-locals | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=202 | chunks=6
#[allow(dead_code)]
struct LocalsE8BD70 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: u32,
    ptr: i64,
    size: i64,
    src: i64,
    srca: i64,
    v10: i128,
    v100: i64,
    v101: i64,
    v103: i128,
    v104: i64,
    v105: u64,
    v106: i64,
    v108: u64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: i64,
    v118: i64,
    v12: i64,
    v13: i64,
    v14: i32,
    v15: i64,
    v16: u64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i128,
    v25: i128,
    v26: i128,
    v27: i128,
    v28: i128,
    v29: i128,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i8,
    v40: u64,
    v41: u128,
    v42: bool,
    v43: u64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: u64,
    v48: i64,
    v49: u64,
    v5: u64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: u64,
    v61: i8,
    v62: i8,
    v63: i64,
    v64: u64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: u64,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i128,
    v87: i64,
    v88: u64,
    v89: i128,
    v9: u64,
    v90: i64,
    v91: i128,
    v92: i64,
    v93: bool,
    v94: i8,
    v95: i8,
    v96: i8,
    v99: u64,
}

// split-helper 1/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part0(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = ((l.a3 as i64) as u64);
            l.v6 = l.a1;
            l.v99 = ((l.a2.wrapping_add(6_i64)) as u64);
            l.v110 = l.a2;
            l.v7 = (l.a2.wrapping_add(1_i64));
            l.v8 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v105 = ((l.a2.wrapping_add(5_i64)) as u64);
            let _ = (l.v104, _mm_loadu_si128(&[(l.a2.wrapping_add(3_i64))]));
            l.v94 = ((l.a2.wrapping_add(56_i64)) as i8);
            l.v11 = (-2_i64 as u64);
            l.v109 = l.a1;
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(67);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (sub_1e49a90(&[0_i64, 0_i64, 0_i64]) != 7_i64) { 4 } else { 6 });
        }
        4 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(67);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = sub_1e49350(&[0_i64, 0_i64]);
            l.v14 = (sub_1e48040(&[0_i64, 0_i64]) as i32);
            return Some(if ((l.v14 as i64) == 7_i64) { 7 } else { 62 });
        }
        7 => {
            l.v17 = (sub_1e47ab0(&[0_i64, 0_i64]) as u64);
            return Some(if (((l.v17 as i64) & 2147483648_i64) != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            return Some(if ((l.v17 as i64) != 0_i64) { 11 } else { 15 });
        }
        11 => {
            l.v57 = malloc(&[(0_i64.wrapping_mul((l.v17 as i64)))]);
            return Some(if (l.v57 == 0_i64) { 12 } else { 14 });
        }
        12 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v17 as i64)))]);
            return Some(118);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(16);
        }
        15 => {
            l.v57 = 0_i64;
            return Some(16);
        }
        16 => {
            l.v111 = (l.v17 as i64);
            l.v115 = l.v57;
            l.v112 = l.v57;
            l.v113 = 0_i64;
            l.v70 = 1_i64;
            l.v106 = 0_i64;
            l.v71 = 4294967296_i64;
            l.v16 = (0_i64 as u64);
            l.ptr = l.v7;
            l.v116 = ((l.v17 as i64) as u64);
            return Some(17);
        }
        17 => {
            return Some(if true { 18 } else { 30 });
        }
        18 => {
            return Some(if ((((l.v16 as i64) & 1_i64) != 0_i64) || (l.v70 > (l.v17 as i64))) { 19 } else { 21 });
        }
        19 => {
            l.v11 = (l.v111 as u64);
            l.src = l.v112;
            return Some(66);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v76 = (l.v70.wrapping_add(1_i64));
            l.v16 = ((((((l.v16 as i64) >> 8) << 8) | (((if (l.v70 == -1_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            l.v108 = ((l.v16 as i64) as u64);
            l.v77 = (l.v71 as u64);
            return Some(if (l.v70 > 2147483647_i64) { 22 } else { 23 });
        }
        22 => {
            l.v77 = (513_i64 as u64);
            return Some(23);
        }
        23 => {
            return Some(if (((l.v77 as i64) & 1_i64) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = ((((l.size.wrapping_add(0_i64)) as u8) as i64), (((((l.v77 as i64) as u64) >> 8) as u8) as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            return Some(if (sub_1e49ba0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v77 as i64)]); 0_i64 })]) == 6_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(30);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v71 = (l.v71 as i64).wrapping_add(4294967296_i64);
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v70 = l.v76;
            l.v7 = l.ptr;
            l.v16 = ((l.v108 as i64) as u64);
            return Some(17);
        }
        30 => {
            l.v101 = 0_i64;
            l.v78 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
            l.v37 = l.v101;
            return Some(if (l.v101 >= 256_i64) { 31 } else { 32 });
        }
        31 => {
            l.v37 = 0_i64;
            return Some(32);
        }
        32 => {
            l.srca = l.v78;
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.size.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 33 } else { 39 });
        }
        33 => {
            l.v43 = ((l.size.wrapping_add(1_i64)) as u64);
            return Some(if ((l.size.wrapping_add(1_i64)) > l.v37) { 34 } else { 35 });
        }
        34 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(35);
        }
        35 => {
            return Some(if ((l.size.wrapping_add(1_i64)) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(44);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(55);
        }
        39 => {
            l.v43 = (((l.v103 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v103 as i64).wrapping_add(0_i64)) < 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part1(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e643d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e68970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(9);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.srca = (l.size.wrapping_add(1_i64));
            return Some(if (((l.v103 as i64).wrapping_add(0_i64)) != 0_i64) { 43 } else { 54 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v79 = malloc(&[0_i64]);
            return Some(if (l.v79 == 0_i64) { 45 } else { 49 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ((l.v10 as i64), sub_16c973(&[0_i64, 0_i64]));
            return Some(47);
        }
        47 => {
            let _ = sub_e643d0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v41 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(201);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v114 = l.v79;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v72 = l.v106;
            return Some(if (l.v106 != l.v111) { 50 } else { 52 });
        }
        50 => {
            return Some(57);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v114 = 1_i64;
            l.v72 = l.v106;
            return Some(if (l.v106 != l.v111) { 56 } else { 59 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v73 = (3_i64.wrapping_mul(l.v72));
            l.v74 = l.v115;
            let _ = ((l.v115.wrapping_add(l.v73)), (l.v43 as i64));
            l.v75 = l.v114;
            let _ = ((l.v74.wrapping_add((l.v73.wrapping_add(1_i64)))), l.v114);
            let _ = ((l.v74.wrapping_add((l.v73.wrapping_add(2_i64)))), (l.v43 as i64));
            l.v106 = (l.v72.wrapping_add(1_i64));
            l.v113 = (l.v72.wrapping_add(1_i64));
            l.v17 = ((l.v116 as i64) as u64);
            return Some(29);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = sub_224400(&[0_i64]);
            l.v115 = l.v112;
            return Some(57);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if ((l.v14 as i64) == 1_i64) { 63 } else { 64 });
        }
        63 => {
            l.v11 = (-1_i64 as u64);
            return Some(65);
        }
        64 => {
            l.v11 = (-2_i64 as u64);
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            return Some(if (((l.v94 as i64) != 0_i64) && ((l.v8 as i64) == (l.v99 as i64))) { 68 } else { 140 });
        }
        68 => {
            return Some(if ((l.v99 as i64) != 0_i64) { 69 } else { 133 });
        }
        69 => {
            return Some(if ((l.v99 as i64) == 1_i64) { 70 } else { 71 });
        }
        70 => {
            l.v20 = ((l.v7.wrapping_add(2_i64)).wrapping_add(8_i64));
            l.v21 = (0_i64 as u64);
            l.v22 = 1_i64;
            return Some(126);
        }
        71 => {
            return Some(if ((l.v99 as i64) >= 21_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_e68970(&[0_i64, 0_i64]);
            return Some(84);
        }
        73 => {
            l.v82 = ((l.v7.wrapping_add(2_i64)).wrapping_add(8_i64));
            l.v83 = 40_i64;
            l.v84 = l.v7;
            return Some(74);
        }
        74 => {
            l.v87 = l.v82;
            l.v88 = (((l.v84.wrapping_add(2_i64)).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v88 as i64) < (l.v84.wrapping_add(0_i64))) { 75 } else { 82 });
        }
        75 => {
            l.v89 = ((l.v84.wrapping_add(3_i64)) as i128);
            l.v103 = ((l.v84.wrapping_add(4_i64)) as i128);
            let _ = (l.size, (l.v89 as i64));
            l.v90 = l.v83;
            return Some(76);
        }
        76 => {
            let _ = (((l.v7.wrapping_add(2_i64)).wrapping_add(l.v90)), ((l.v7.wrapping_add(-1_i64)).wrapping_add(l.v90)));
            l.v91 = (_mm_loadu_si128(&[(l.v7.wrapping_add((l.v90.wrapping_sub(40_i64))))]) as i128);
            let _ = ((l.v7.wrapping_add((l.v90.wrapping_add(16_i64)))), (l.v7.wrapping_add((l.v90.wrapping_sub(24_i64)))));
            let _ = ((l.v7.wrapping_add(l.v90)), (l.v91 as i64));
            return Some(if (l.v90 == 40_i64) { 77 } else { 79 });
        }
        77 => {
            l.v85 = l.v7;
            return Some(81);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v92 = (l.v90.wrapping_sub(40_i64));
            l.v93 = ((if ((l.v88 as i64) < ((l.v7.wrapping_add(-5_i64)).wrapping_add(l.v90))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v90 = (l.v90 as i64).wrapping_sub(40_i64);
            return Some(if ((l.v93 as i64) != 0_i64) { 76 } else { 80 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part2(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let realloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v85 = (l.v7.wrapping_add(l.v92));
            return Some(81);
        }
        81 => {
            let _ = (l.v85, (l.v88 as i64));
            l.v86 = ((l.v103 as i64) as i128);
            let _ = ((l.v85.wrapping_add(8_i64)), _mm_load_si128(&[l.size]));
            let _ = ((l.v85.wrapping_add(24_i64)), (l.v86 as i64));
            return Some(82);
        }
        82 => {
            l.v82 = (l.v87.wrapping_add(40_i64));
            l.v83 = (l.v83 as i64).wrapping_add(40_i64);
            l.v84 = l.v87;
            return Some(if ((l.v87.wrapping_add(40_i64)) != (l.v7.wrapping_add((40_i64.wrapping_mul((l.v99 as i64)))))) { 74 } else { 83 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v20 = (l.v7.wrapping_add((40_i64.wrapping_mul((l.v99 as i64)))));
            l.v21 = (((40_i64.wrapping_mul((l.v99 as i64))).wrapping_sub(40_i64)) as u64);
            l.v22 = (((((-3689348814741910323_i64.wrapping_mul((l.v21 as i64))).wrapping_shr((64_i64 as u32))).wrapping_shr((5_i64 as u32))).wrapping_add(1_i64)) & 7_i64);
            return Some(if ((((((-3689348814741910323_i64.wrapping_mul((l.v21 as i64))).wrapping_shr((64_i64 as u32))).wrapping_shr((5_i64 as u32))).wrapping_add(1_i64)) & 7_i64) == 0_i64) { 85 } else { 125 });
        }
        85 => {
            l.v6 = l.v7;
            l.v23 = l.v7;
            return Some(if ((l.v21 as i64) < 280_i64) { 86 } else { 120 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v5 = ((l.v11 as i64) as u64);
            l.v8 = ((40_i64.wrapping_mul(l.v110)) as u64);
            l.v35 = l.v7;
            return Some(if (((40_i64.wrapping_mul(l.v110)) & 24_i64) == 0_i64) { 88 } else { 112 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v58 = (((l.v8 as i64).wrapping_shr((5_i64 as u32))) as u64);
            l.v59 = l.v7;
            l.v60 = (((l.v6.wrapping_sub(l.v7)).wrapping_shr((5_i64 as u32))) as u64);
            l.v61 = (4_i64 as i8);
            l.v62 = (1_i64 as i8);
            l.v11 = ((l.v5 as i64) as u64);
            return Some(90);
        }
        90 => {
            l.v63 = l.v109;
            let _ = ((l.v109.wrapping_add(1_i64)), (l.v58 as i64));
            let _ = (((l.v63.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v35);
            let _ = (((l.v63.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v60 as i64));
            let _ = ((l.v63.wrapping_add(0_i64)), (l.v61 as i64));
            return Some(if ((l.v11 as i64) < -2_i64) { 91 } else { 100 });
        }
        91 => {
            l.v64 = ((l.v11 as i64) as u64);
            l.v65 = l.v106;
            return Some(if (l.v106 != 0_i64) { 92 } else { 97 });
        }
        92 => {
            l.v66 = (l.src.wrapping_add(1_i64));
            return Some(93);
        }
        93 => {
            return Some(if ((l.v66.wrapping_sub(1_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = free(&[0_i64]);
            return Some(95);
        }
        95 => {
            l.v66 = (l.v66 as i64).wrapping_add(3_i64);
            l.v65 = (l.v65.wrapping_sub(1_i64));
            return Some(if (l.v65 != 0_i64) { 93 } else { 96 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if ((l.v64 as i64) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = free(&[0_i64]);
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v67 = (l.v104.wrapping_add(1_i64));
            l.v68 = ((l.v105 as i64) as u64);
            return Some(if ((l.v105 as i64) != 0_i64) { 101 } else { 106 });
        }
        101 => {
            l.v69 = ((l.v104.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(102);
        }
        102 => {
            return Some(if ((l.v69.wrapping_sub(3_i64)) != 0_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v69.wrapping_sub(2_i64))]); 0_i64 })]);
            return Some(104);
        }
        104 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v69 = (l.v69 as i64).wrapping_add(7_i64);
            l.v68 = (l.v68 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v68 as i64) != 0_i64) { 102 } else { 105 });
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(if ((l.v104.wrapping_add(0_i64)) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[0_i64]);
            return Some(108);
        }
        108 => {
            return Some(if (((if (l.v110 == 0_i64) { 1_i64 } else { 0_i64 }) | (l.v62 as i64)) == 0_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = free(&[0_i64]);
            return Some(110);
        }
        110 => {
            return None;
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v36 = l.v7;
            return Some(if (((l.v8 as i64) & -32_i64) != 0_i64) { 113 } else { 117 });
        }
        113 => {
            l.v35 = realloc(&[0_i64, (0_i64 & -32_i64)]);
            return Some(if (l.v35 == 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_16c986(&[0_i64, (0_i64 & -32_i64)]);
            return Some(115);
        }
        115 => {
            return Some(89);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = free(&[0_i64]);
            l.v35 = 0_i64;
            return Some(89);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part3(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v26 = ((l.v23.wrapping_add(8_i64)) as i128);
            let _ = ((l.v6.wrapping_add(1_i64)), (l.v23.wrapping_add(24_i64)));
            let _ = (l.v6, (l.v26 as i64));
            l.v27 = ((l.v23.wrapping_add(3_i64)) as i128);
            let _ = ((l.v6.wrapping_add(3_i64)), (l.v23.wrapping_add(4_i64)));
            let _ = ((l.v6.wrapping_add(2_i64)), (l.v27 as i64));
            l.v28 = ((l.v23.wrapping_add(88_i64)) as i128);
            let _ = ((l.v6.wrapping_add(5_i64)), (l.v23.wrapping_add(104_i64)));
            let _ = ((l.v6.wrapping_add(4_i64)), (l.v28 as i64));
            l.v29 = ((l.v23.wrapping_add(8_i64)) as i128);
            let _ = ((l.v6.wrapping_add(7_i64)), (l.v23.wrapping_add(9_i64)));
            let _ = ((l.v6.wrapping_add(6_i64)), (l.v29 as i64));
            l.v30 = ((l.v23.wrapping_add(168_i64)) as i128);
            let _ = ((l.v6.wrapping_add(9_i64)), (l.v23.wrapping_add(184_i64)));
            let _ = ((l.v6.wrapping_add(8_i64)), (l.v30 as i64));
            l.v31 = ((l.v23.wrapping_add(13_i64)) as i128);
            let _ = ((l.v6.wrapping_add(11_i64)), (l.v23.wrapping_add(14_i64)));
            let _ = ((l.v6.wrapping_add(10_i64)), (l.v31 as i64));
            l.v32 = ((l.v23.wrapping_add(248_i64)) as i128);
            let _ = ((l.v6.wrapping_add(13_i64)), (l.v23.wrapping_add(264_i64)));
            let _ = ((l.v6.wrapping_add(12_i64)), (l.v32 as i64));
            l.v33 = (_mm_loadu_si128(&[(l.v23.wrapping_add(18_i64))]) as i128);
            l.v34 = ((l.v23.wrapping_add(19_i64)) as i128);
            l.v23 = (l.v23 as i64).wrapping_add(20_i64);
            let _ = ((l.v6.wrapping_add(15_i64)), (l.v34 as i64));
            let _ = ((l.v6.wrapping_add(14_i64)), (l.v33 as i64));
            l.v6 = (l.v6 as i64).wrapping_add(16_i64);
            return Some(if (l.v23 != l.v20) { 121 } else { 123 });
        }
        123 => {
            return Some(87);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v6 = l.v7;
            l.v23 = l.v7;
            return Some(127);
        }
        127 => {
            l.v24 = (_mm_loadu_si128(&[(l.v23.wrapping_add(1_i64))]) as i128);
            l.v25 = ((l.v23.wrapping_add(24_i64)) as i128);
            l.v23 = (l.v23.wrapping_add(40_i64));
            let _ = ((l.v6.wrapping_add(1_i64)), (l.v25 as i64));
            let _ = (l.v6, (l.v24 as i64));
            l.v6 = (l.v6 as i64).wrapping_add(2_i64);
            l.v22 = (l.v22 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v22 != 0_i64) { 127 } else { 128 });
        }
        128 => {
            return Some(if ((l.v21 as i64) < 280_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(87);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(122);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if ((l.v105 as i64) == 0_i64) { 134 } else { 139 });
        }
        134 => {
            l.v6 = l.v7;
            return Some(if ((l.v11 as i64) != -1_i64) { 135 } else { 137 });
        }
        135 => {
            l.v59 = l.v7;
            l.v61 = (5_i64 as i8);
            l.v35 = 0_i64;
            l.v58 = (0_i64 as u64);
            l.v60 = (0_i64 as u64);
            l.v62 = (0_i64 as i8);
            return Some(90);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(87);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v108 = ((l.v11 as i64) as u64);
            l.v100 = (l.v7.wrapping_add((40_i64.wrapping_mul((l.v8 as i64)))));
            l.ptr = l.v7;
            return Some(if ((l.v8 as i64) != 0_i64) { 141 } else { 169 });
        }
        141 => {
            l.v37 = 0_i64;
            l.v38 = l.ptr;
            return Some(142);
        }
        142 => {
            return Some(if true { 143 } else { 167 });
        }
        143 => {
            l.v7 = (l.v38.wrapping_add(40_i64));
            l.v39 = ((l.v38.wrapping_add(8_i64)) as i8);
            return Some(if ((l.v39 as i64) == -1_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(170);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v40 = (l.v38 as u64);
            let _ = ((l.v118.wrapping_add(15_i64)), (l.v38.wrapping_add(24_i64)));
            let _ = (l.v118, _mm_loadu_si128(&[(l.v38.wrapping_add(9_i64))]));
            let _ = ((l.v41 as i64), 20_i64);
            let _ = (((l.v41 as i64).wrapping_add(1_i64)), (l.v40 as i64));
            return Some(if ((l.v40 as i64) >= 1000_i64) { 147 } else { 150 });
        }
        147 => {
            l.v9 = ((l.v40 as i64) as u64);
            return Some(148);
        }
        148 => {
            let _ = (((l.v41 as i64).wrapping_add(1_i64)), ({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v9 as i64).wrapping_div(_d) } }));
            let _ = ((l.v101.wrapping_add(((l.v41 as i64).wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add((2_i64.wrapping_mul(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v9 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))))]); ({ let _ = (0_i64.wrapping_add((2_i64.wrapping_mul((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v9 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v9 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))))); 1_i64 }) })])]));
            let _ = ((l.v41 as i64), ((l.v41 as i64).wrapping_sub(4_i64)));
            l.v42 = ((if ((l.v9 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v9 /= 0x2710u;
            return Some(if (!((l.v42 as i64) != 0_i64)) { 148 } else { 149 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (((l.v41 as i64).wrapping_add(1_i64)) >= 10_i64) { 151 } else { 152 });
        }
        151 => {
            l.v9 = (((5243_i64.wrapping_mul((DWORD2(&[(l.v41 as i64)]).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u64);
            let _ = ((l.v101.wrapping_add(((l.v41 as i64).wrapping_add(6_i64)))), (0_i64.wrapping_add((2_i64.wrapping_mul((WORD4(&[(l.v41 as i64)]).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul((DWORD2(&[(l.v41 as i64)]).wrapping_shr((2_i64 as u32))))).wrapping_shr((16_i64 as u32))).wrapping_shr((1_i64 as u32))))))))))));
            let _ = ((l.v41 as i64), ((l.v41 as i64).wrapping_sub(2_i64)));
            let _ = (((l.v41 as i64).wrapping_add(1_i64)), (l.v9 as i64));
            return Some(152);
        }
        152 => {
            return Some(if (((l.v40 as i64) == 0_i64) || (((l.v41 as i64).wrapping_add(1_i64)) != 0_i64)) { 153 } else { 155 });
        }
        153 => {
            return Some(167);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v43 = ((20_i64.wrapping_sub((l.v41 as i64))) as u64);
            l.v44 = 1_i64;
            return Some(if ((l.v41 as i64) != 20_i64) { 156 } else { 161 });
        }
        156 => {
            l.v95 = ((l.v39 as i64) as i8);
            l.v45 = (l.size.wrapping_add((l.v41 as i64)));
            return Some(157);
        }
        157 => {
            l.v46 = malloc(&[0_i64]);
            return Some(if (l.v46 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(46);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part4(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c23d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e611e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e63ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8cbe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v44 = l.v46;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v39 = ((l.v95 as i64) as i8);
            return Some(161);
        }
        161 => {
            l.v47 = ((l.v105 as i64) as u64);
            return Some(if ((l.v105 as i64) == (l.v104.wrapping_add(0_i64))) { 162 } else { 163 });
        }
        162 => {
            l.v96 = ((l.v39 as i64) as i8);
            let _ = sub_1c23d0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v41 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            l.v39 = ((l.v96 as i64) as i8);
            return Some(163);
        }
        163 => {
            l.v48 = (l.v104.wrapping_add(1_i64));
            l.v9 = ((56_i64.wrapping_mul((l.v47 as i64))) as u64);
            let _ = (((l.v104.wrapping_add(1_i64)).wrapping_add((l.v9 as i64))), (l.v43 as i64));
            let _ = ((l.v48.wrapping_add(((l.v9 as i64).wrapping_add(8_i64)))), l.v44);
            let _ = ((l.v48.wrapping_add(((l.v9 as i64).wrapping_add(16_i64)))), (l.v43 as i64));
            let _ = ((l.v48.wrapping_add(((l.v9 as i64).wrapping_add(24_i64)))), (l.v39 as i64));
            let _ = ((l.v48.wrapping_add(((l.v9 as i64).wrapping_add(25_i64)))), l.v118);
            l.v10 = (_mm_loadu_si128(&[(l.v118.wrapping_add(15_i64))]) as i128);
            let _ = ((l.v48.wrapping_add(((l.v9 as i64).wrapping_add(40_i64)))), (l.v10 as i64));
            l.v105 = (((l.v47 as i64).wrapping_add(1_i64)) as u64);
            l.v38 = l.v7;
            return Some(if (l.v7 == l.v100) { 164 } else { 166 });
        }
        164 => {
            return Some(175);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(142);
        }
        167 => {
            l.v95 = ((l.v39 as i64) as i8);
            l.v45 = (l.v101.wrapping_add(((l.v41 as i64).wrapping_add(7_i64))));
            let _ = ((l.v101.wrapping_add(((l.v41 as i64).wrapping_add(7_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul((BYTE8(&[(l.v41 as i64)]) & 15_i64))).wrapping_add(1_i64)))));
            l.v43 = ((21_i64.wrapping_sub((l.v41 as i64))) as u64);
            return Some(157);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v41 = ((-3689348814741910323_i64.wrapping_mul((l.v100.wrapping_sub(l.v7)))) as u128);
            return Some(if (l.v100 != l.v7) { 171 } else { 174 });
        }
        171 => {
            l.v49 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v100.wrapping_sub(l.v7)).wrapping_div(_d) } }) as u64);
            l.v50 = (l.v7.wrapping_add(8_i64));
            return Some(172);
        }
        172 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v50 = (l.v50 as i64).wrapping_add(40_i64);
            l.v49 = (l.v49 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v49 as i64) != 0_i64) { 172 } else { 173 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if (l.v110 != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[l.ptr]);
            return Some(177);
        }
        177 => {
            return Some(if ((l.v108 as i64) < -2_i64) { 178 } else { 194 });
        }
        178 => {
            let _ = ((l.size.wrapping_add(0_i64)), (l.v108 as i64));
            let _ = ((l.size.wrapping_add(1_i64)), l.src);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), l.v106);
            l.v117 = l.size;
            l.v53 = (l.v104.wrapping_add(1_i64));
            l.v101 = l.v117;
            l.v111 = l.v101;
            return Some(if ((l.v105 as i64) >= 2_i64) { 179 } else { 185 });
        }
        179 => {
            return Some(if ((l.v105 as i64) >= 21_i64) { 180 } else { 181 });
        }
        180 => {
            let _ = sub_e611e0(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(184);
        }
        181 => {
            l.v80 = (56_i64.wrapping_mul((l.v105 as i64)));
            l.v81 = 56_i64;
            return Some(182);
        }
        182 => {
            let _ = sub_e63ce0(&[0_i64, (0_i64.wrapping_add(l.v81)), 0_i64]);
            l.v81 = (l.v81 as i64).wrapping_add(56_i64);
            return Some(if (l.v80 != l.v81) { 182 } else { 183 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v54 = (l.size.wrapping_add(1_i64));
            l.v55 = ((l.v103 as i64).wrapping_add(0_i64));
            return Some(if (((l.v103 as i64).wrapping_add(0_i64)) != 0_i64) { 186 } else { 191 });
        }
        186 => {
            l.v56 = ((l.size.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(187);
        }
        187 => {
            return Some(if ((l.v56.wrapping_sub(1_i64)) != 0_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[0_i64]);
            return Some(189);
        }
        189 => {
            l.v56 = (l.v56 as i64).wrapping_add(3_i64);
            l.v55 = (l.v55 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v55 != 0_i64) { 187 } else { 190 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(if ((l.size.wrapping_add(0_i64)) != 0_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[0_i64]);
            return Some(193);
        }
        193 => {
            l.v37 = l.v109;
            return Some(200);
        }
        194 => {
            l.v51 = ((l.v105 as i64) as u64);
            l.v37 = l.v109;
            return Some(if ((l.v105 as i64) >= 2_i64) { 195 } else { 199 });
        }
        195 => {
            l.v52 = (l.v104.wrapping_add(1_i64));
            return Some(if ((l.v105 as i64) >= 21_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(47);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = sub_e8cbe0(&[(0_i64.wrapping_add(1_i64)), 0_i64, ({ let _ = (0_i64, [((l.v41 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xe8bd70 | source=crates/kr-script/src/luau_vm.rs:253 | blocks=200..202
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8bd70_part5(l: &mut LocalsE8BD70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            let _ = ((l.v37.wrapping_add(3_i64)), (l.v105 as i64));
            let _ = ((l.v37.wrapping_add(8_i64)), _mm_load_si128(&[l.v104]));
            let _ = (l.v37, 5_i64);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe8bd70 | size=2941B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8bd70(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u32) {
    let mut l = LocalsE8BD70 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        size: 0_i64,
        src: 0_i64,
        srca: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i32,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i128,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i8,
        v40: 0_u64,
        v41: 0_u128,
        v42: false,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i8,
        v62: 0_i8,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_i128,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i64,
        v93: false,
        v94: 0_i8,
        v95: 0_i8,
        v96: 0_i8,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e8bd70_part0(&mut l, _pc),
            1 => sub_e8bd70_part1(&mut l, _pc),
            2 => sub_e8bd70_part2(&mut l, _pc),
            3 => sub_e8bd70_part3(&mut l, _pc),
            4 => sub_e8bd70_part4(&mut l, _pc),
            5 => sub_e8bd70_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8c8f0 | size=739B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8c8f0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut size: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: u64 = 0_u64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: u64 = 0_u64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v6: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c23d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6b320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = (sub_1e472d0(&[0_i64, 0_i64]) as i32);
                _pc = if ((v6 as i64) == 3_i64) { 1 } else { 20 };
            }
            1 => {
                let _ = ((v21 as i64), sub_1e47590(&[0_i64, 0_i64, 0_i64]));
                v22 = ((v21 as i64) as f64);
                _pc = if ((v21 as i64) < ((1.0_f64).to_bits() as i64)) { 2 } else { 4 };
            }
            2 => {
                _pc = 16;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = (v40, (v21 as i64));
                v23 = (sub_1fa2550(&[0_i64, 0_i64]) as f64);
                v22 = ((v40.wrapping_add(0_i64)) as f64);
                _pc = if (((v40.wrapping_add(0_i64)).wrapping_sub((v23 as i64))) != ((0.0_f64).to_bits() as i64)) { 5 } else { 7 };
            }
            5 => {
                _pc = 16;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v24 = (0_i64 as u64);
                _pc = if ((v40.wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 8 } else { 9 };
            }
            8 => {
                v24 = ((v40.wrapping_add(0_i64)) as u64);
                _pc = 9;
            }
            9 => {
                v25 = (-1_i64 as u64);
                _pc = if ((v40.wrapping_add(0_i64)) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 10 } else { 11 };
            }
            10 => {
                v25 = ((v24 as i64) as u64);
                _pc = 11;
            }
            11 => {
                _pc = if ((v25 as i64) <= (a1.wrapping_add(48_i64))) { 12 } else { 15 };
            }
            12 => {
                v34 = (a1.wrapping_add(16_i64));
                _pc = if (v34 == a1) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_1c25c0(&[a1]);
                _pc = 14;
            }
            14 => {
                result = (a1.wrapping_add(8_i64));
                v35 = (5_i64.wrapping_mul(v34));
                let _ = ((result.wrapping_add((8_i64.wrapping_mul(v35)))), (v25 as i64));
                v36 = ((a3.wrapping_add(1_i64)) as i128);
                let _ = ((result.wrapping_add(((8_i64.wrapping_mul(v35)).wrapping_add(8_i64)))), a3);
                let _ = ((result.wrapping_add(((8_i64.wrapping_mul(v35)).wrapping_add(24_i64)))), (v36 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v34.wrapping_add(1_i64)));
                _pc = 19;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = ((a1.wrapping_add(56_i64)), 0_i64);
                let _ = sub_e6b320(&[0_i64, 0_i64]);
                v29 = (a3 as i128);
                let _ = ((v39.wrapping_add(24_i64)), (a3.wrapping_add(1_i64)));
                let _ = ((v39.wrapping_add(8_i64)), (v29 as i64));
                v30 = (a1.wrapping_add(40_i64));
                _pc = if (v30 == (a1.wrapping_add(24_i64))) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_1c23d0(&[(0_i64.wrapping_add(24_i64)), 0_i64, 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                result = (a1.wrapping_add(32_i64));
                v31 = (56_i64.wrapping_mul(v30));
                let _ = ((result.wrapping_add((v31.wrapping_add(48_i64)))), (v39.wrapping_add(32_i64)));
                v32 = (size as i128);
                v33 = (v39 as i128);
                let _ = ((result.wrapping_add((v31.wrapping_add(32_i64)))), (v39.wrapping_add(16_i64)));
                let _ = ((result.wrapping_add((v31.wrapping_add(16_i64)))), (v33 as i64));
                let _ = ((result.wrapping_add(v31)), (v32 as i64));
                let _ = ((a1.wrapping_add(40_i64)), (v30.wrapping_add(1_i64)));
                _pc = 19;
            }
            19 => {
                _pc = 55;
            }
            20 => {
                _pc = if ((v6 as i64) == 6_i64) { 21 } else { 53 };
            }
            21 => {
                let _ = ((a1.wrapping_add(56_i64)), 0_i64);
                v37 = (0_i64 as u64);
                v7 = sub_1e478b0(&[0_i64, 0_i64, 0_i64]);
                v8 = (256_i64 as u64);
                _pc = if ((v37 as i64) < 256_i64) { 22 } else { 23 };
            }
            22 => {
                v8 = ((v37 as i64) as u64);
                _pc = 23;
            }
            23 => {
                let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((size.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 24 } else { 28 };
            }
            24 => {
                v13 = (v39 as u64);
                _pc = if (v39 < 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = 37;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v13 = ((size.wrapping_add(1_i64)) as u64);
                _pc = if ((size.wrapping_add(1_i64)) > (v8 as i64)) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                _pc = 30;
            }
            30 => {
                _pc = if ((size.wrapping_add(1_i64)) != 0_i64) { 31 } else { 45 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if true { 33 } else { 41 };
            }
            33 => {
                v14 = malloc(&[0_i64]);
                _pc = if (v14 != 0_i64) { 34 } else { 36 };
            }
            34 => {
                _pc = 41;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 37;
            }
            37 => {
                v7 = (size.wrapping_add(1_i64));
                _pc = if ((v13 as i64) == 0_i64) { 38 } else { 40 };
            }
            38 => {
                _pc = 46;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 32;
            }
            41 => {
                v15 = v14;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                v16 = (a1.wrapping_add(40_i64));
                _pc = if (v16 != (a1.wrapping_add(24_i64))) { 42 } else { 44 };
            }
            42 => {
                _pc = 48;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 51;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                v15 = 1_i64;
                v16 = (a1.wrapping_add(40_i64));
                _pc = if (v16 != (a1.wrapping_add(24_i64))) { 47 } else { 50 };
            }
            47 => {
                _pc = 48;
            }
            48 => {
                result = (a1.wrapping_add(32_i64));
                v18 = (56_i64.wrapping_mul(v16));
                let _ = ((result.wrapping_add(v18)), (v13 as i64));
                let _ = ((result.wrapping_add((v18.wrapping_add(8_i64)))), v15);
                let _ = ((result.wrapping_add((v18.wrapping_add(16_i64)))), (v13 as i64));
                v19 = ((a3.wrapping_add(1_i64)) as i128);
                let _ = ((result.wrapping_add((v18.wrapping_add(24_i64)))), a3);
                let _ = ((result.wrapping_add((v18.wrapping_add(40_i64)))), (v19 as i64));
                let _ = ((a1.wrapping_add(40_i64)), (v16.wrapping_add(1_i64)));
                return result;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                let _ = sub_1c23d0(&[(0_i64.wrapping_add(24_i64)), 0_i64, 0_i64, 0_i64]);
                _pc = 48;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                return sub_e8b330(&[0_i64]);
            }
            54 => {
                _pc = 55;
            }
            55 => {
                return result;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe8e980 | size=267B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8e980(mut a1: i64, mut a2: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: u8 = 0_u8;
    let mut v11: bool = false;
    let mut v12: bool = false;
    let mut v13: u64 = 0_u64;
    let mut v14: i32 = 0_i32;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v2: u32 = 0_u32;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a2 as u32);
                _pc = if (sub_1e472d0(&[a1, a2]) != 6_i64) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v13 = (0_i64 as u64);
                v4 = sub_1e478b0(&[a1, 0_i64, 0_i64]);
                v5 = (16_i64 as u64);
                _pc = if ((v13 as i64) < 16_i64) { 4 } else { 5 };
            }
            4 => {
                v5 = ((v13 as i64) as u64);
                _pc = 5;
            }
            5 => {
                v6 = v4;
                let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v14 as i64) == 1_i64) { 6 } else { 12 };
            }
            6 => {
                v7 = v15;
                _pc = if (v15 > (v5 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                result = v6;
                _pc = if (v15 == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 20;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 16;
            }
            12 => {
                result = v15;
                v7 = v16;
                _pc = if (v16 == 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 20;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (v7 != 0_i64) { 17 } else { 19 };
            }
            17 => {
                return 0_i64;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = if (result != 35_i64) { 21 } else { 23 };
            }
            21 => {
                return 0_i64;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                i = 1_i64;
                _pc = 24;
            }
            24 => {
                _pc = if (v7 != i) { 25 } else { 34 };
            }
            25 => {
                v10 = ((result.wrapping_add(i)) as u8);
                v11 = ((if (((v10 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v10 as i64) >= 65_i64) { 27 } else { 28 };
            }
            26 => {
                i = (i as i64).wrapping_add(1_i64) as i64;
                _pc = 24;
            }
            27 => {
                v11 = ((if ((v10 as i64) < 71_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 28;
            }
            28 => {
                v12 = ((if ((v10 as i64) < 103_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v10 as i64) < 97_i64) { 29 } else { 30 };
            }
            29 => {
                v12 = ((v11 as i64) != 0_i64);
                _pc = 30;
            }
            30 => {
                _pc = if (!((v12 as i64) != 0_i64)) { 31 } else { 33 };
            }
            31 => {
                return 0_i64;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 24;
            }
            34 => {
                return result;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe90380 | size=453B | source=crates/kr-script/src/luau_vm.rs:253
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e90380(mut a1: i64) -> i64 {
    let mut size: u64 = 0_u64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i32 = 0_i32;
    let mut v14: i32 = 0_i32;
    let mut v16: u64 = 0_u64;
    let mut v17: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i32 = 0_i32;
    let mut v9: i32 = 0_i32;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (sub_1e472d0(&[a1, 0_i64]) != 6_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_1e490f0(&[a1]);
                return 1_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v16 = (0_i64 as u64);
                v2 = sub_1e478b0(&[a1, 0_i64, 0_i64]);
                v3 = (256_i64 as u64);
                _pc = if ((v16 as i64) < 256_i64) { 4 } else { 5 };
            }
            4 => {
                v3 = ((v16 as i64) as u64);
                _pc = 5;
            }
            5 => {
                let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v17 as i64) != 1_i64) { 6 } else { 10 };
            }
            6 => {
                v10 = (v19 as u64);
                _pc = if (v19 < 0_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                _pc = 19;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v10 = ((size as i64) as u64);
                _pc = if ((size as i64) > (v3 as i64)) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 12;
            }
            12 => {
                _pc = if ((size as i64) != 0_i64) { 13 } else { 28 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if true { 15 } else { 23 };
            }
            15 => {
                v11 = malloc(&[0_i64]);
                _pc = if (v11 != 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 23;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 19;
            }
            19 => {
                v2 = (size as i64);
                _pc = if ((v10 as i64) == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 29;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 14;
            }
            23 => {
                v12 = v11;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                v13 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v13 as i64) != 2_i64) { 24 } else { 26 };
            }
            24 => {
                _pc = 33;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = sub_1e4ac70(&[a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v12 = (0_i64.wrapping_add(1_i64));
                v13 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v13 as i64) == 2_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 27;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = if ((v13 as i64) == 255_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 35;
            }
            35 => {
                _pc = if ((({ let _ = ({ let _ = (0_i64, [4294964216_i64]); 0_i64 }); ({ let _ = 0_i64; 0_i64 }) }) & 1_i64) != 0_i64) { 36 } else { 37 };
            }
            36 => {
                let _ = sub_1e49430(&[a1, 0_i64]);
                _pc = 38;
            }
            37 => {
                let _ = sub_1e490f0(&[a1]);
                _pc = 38;
            }
            38 => {
                _pc = if ((v10 as i64) != 0_i64) { 39 } else { 40 };
            }
            39 => {
                let _ = free(&[0_i64]);
                _pc = 40;
            }
            40 => {
                return 1_i64;
            }
            41 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xe83140 | source=crates/kr-script/src/luau_vm.rs:276 | blocks=71 | chunks=2
#[allow(dead_code)]
struct LocalsE83140 {
    a1: i64,
    i: u64,
    ptr: i64,
    v1: i64,
    v10: u64,
    v11: i32,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: u8,
    v18: u128,
    v19: u64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: u8,
    v25: u64,
    v26: i64,
    v28: u64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: f64,
    v33: i8,
    v34: i64,
    v35: u64,
    v37: i64,
    v4: i32,
    v5: i32,
    v6: i32,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xe83140 | source=crates/kr-script/src/luau_vm.rs:276 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e83140_part0(l: &mut LocalsE83140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e871f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (sub_1e472d0(&[l.a1, 0_i64]) <= 0_i64) { 1 } else { 6 });
        }
        1 => {
            l.v10 = (-1_i64 as u64);
            l.v11 = (__readfsbyte(&[4294964257_i64]) as i32);
            return Some(if ((l.v11 as i64) != 2_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(20);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(13);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v7 = sub_e871f0(&[l.a1, 0_i64, 0_i64]);
            return Some(if (l.v3 < 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            return Some(if (l.v3 == 0_i64) { 9 } else { 14 });
        }
        9 => {
            l.v1 = (0_i64.wrapping_add(1_i64));
            l.v10 = (0_i64 as u64);
            l.v11 = (__readfsbyte(&[4294964257_i64]) as i32);
            return Some(if ((l.v11 as i64) != 2_i64) { 10 } else { 12 });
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
            let _ = sub_1e4ac70(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(14);
        }
        14 => {
            l.v10 = (l.v3 as u64);
            l.v12 = l.v7;
            l.v13 = malloc(&[0_i64]);
            return Some(if (l.v13 == 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v32 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(16);
        }
        16 => {
            l.v1 = l.v13;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v11 = (__readfsbyte(&[4294964257_i64]) as i32);
            return Some(if ((l.v11 as i64) == 2_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(13);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v11 as i64) == 255_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(51);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v14 = (__readfsqword(&[4294964216_i64]) as u64);
            l.v15 = (__readfsqword(&[4294964224_i64]) as u64);
            l.v16 = ((__readfsqword(&[0_i64]).wrapping_sub(3032_i64)) as u64);
            l.v17 = (__readfsbyte(&[4294964296_i64]) as u8);
            return Some(if ((l.v17 as i64) != 0_i64) { 24 } else { 32 });
        }
        24 => {
            return Some(if ((l.v17 as i64) != 1_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(51);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v30 = l.v1;
            l.v31 = ((l.v14 as i64) as u64);
            let _ = sub_182f040(&[0_i64, 0_i64]);
            l.v14 = ((l.v31 as i64) as u64);
            l.v1 = l.v30;
            let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964264_i64]) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(36);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(32);
        }
        32 => {
            return Some(if (__readfsqword(&[4294964264_i64]) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(31);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v18 = (({ let _ = (__readfs(&[0_i64]), [4294964272_i64]); 0_i64 }) as u128);
            l.v19 = (__readfsqword(&[4294964272_i64]) as u64);
            let _ = __writefsqword(&[4294964272_i64, 0_i64]);
            let _ = __writefsqword(&[4294964280_i64, 4_i64]);
            let _ = __writefsqword(&[4294964288_i64, 0_i64]);
            return Some(if ((l.v19 as i64) == -1_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(51);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = (l.v34, (l.v18 as i64));
            l.v35 = (0_i64 as u64);
            l.v20 = 0_i64;
            return Some(if ((l.v10 as i64) != -1_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xe83140 | source=crates/kr-script/src/luau_vm.rs:276 | blocks=40..71
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e83140_part1(l: &mut LocalsE83140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v20 = l.v1;
            return Some(41);
        }
        41 => {
            l.v37 = (l.v10 as i64);
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            l.v21 = ((l.v35 as i64) as u64);
            l.v22 = (l.v34.wrapping_add(0_i64));
            l.v23 = (l.v34.wrapping_add(1_i64));
            l.v24 = (__readfsbyte(&[4294964296_i64]) as u8);
            return Some(if ((l.v24 as i64) != 0_i64) { 42 } else { 52 });
        }
        42 => {
            return Some(if ((l.v24 as i64) != 2_i64) { 43 } else { 48 });
        }
        43 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964264_i64]) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(56);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(48);
        }
        48 => {
            return Some(if ((l.v34.wrapping_add(0_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            let _ = sub_225610(&[0_i64]);
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = sub_225610(&[0_i64]);
            return Some(52);
        }
        52 => {
            return Some(if (__readfsqword(&[4294964264_i64]) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(47);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = __writefsqword(&[4294964264_i64, -1_i64]);
            return Some(if (__readfsqword(&[4294964272_i64]) != 0_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = free(&[({ let _ = (0_i64, [4294964280_i64]); 0_i64 })]);
            l.v25 = ((__readfsqword(&[4294964264_i64]).wrapping_add(1_i64)) as u64);
            return Some(59);
        }
        58 => {
            l.v25 = (0_i64 as u64);
            return Some(59);
        }
        59 => {
            l.ptr = l.v1;
            let _ = __writefsqword(&[4294964272_i64, l.v22]);
            let _ = __writefsqword(&[4294964280_i64, l.v23]);
            let _ = __writefsqword(&[4294964288_i64, (l.v21 as i64)]);
            let _ = __writefsqword(&[4294964264_i64, (l.v25 as i64)]);
            let _ = sub_1e49d90(&[l.a1, 0_i64, 0_i64]);
            l.v26 = 4294967296_i64;
            l.i = (0_i64 as u64);
            return Some(60);
        }
        60 => {
            return Some(if ((l.v21 as i64) != (l.i as i64)) { 61 } else { 67 });
        }
        61 => {
            let _ = sub_1e49430(&[l.a1, (0_i64.wrapping_add((l.i as i64)))]);
            l.v28 = (l.v26 as u64);
            return Some(if ((l.i as i64) >= 2147483647_i64) { 63 } else { 64 });
        }
        62 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as u64;
            return Some(60);
        }
        63 => {
            l.v28 = (513_i64 as u64);
            return Some(64);
        }
        64 => {
            return Some(if (((l.v28 as i64) & 1_i64) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v33 = ((((((l.v28 as i64) as u64) >> 8) as u8) as i64) as i8);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(66);
        }
        66 => {
            l.v26 = (l.v26 as i64).wrapping_add(4294967296_i64);
            let _ = sub_1e48510(&[l.a1, 0_i64, ({ let _ = (0_i64, [(l.v28 as i64)]); 0_i64 })]);
            return Some(60);
        }
        67 => {
            return Some(if (l.v37 > 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[l.ptr]);
            return Some(69);
        }
        69 => {
            l._ret = 1_i64;
            return None;
        }
        70 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe83140 | size=932B | source=crates/kr-script/src/luau_vm.rs:276
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e83140(mut a1: i64) -> i64 {
    let mut l = LocalsE83140 {
        a1,
        i: 0_u64,
        ptr: 0_i64,
        v1: 0_i64,
        v10: 0_u64,
        v11: 0_i32,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u8,
        v18: 0_u128,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u8,
        v25: 0_u64,
        v26: 0_i64,
        v28: 0_u64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0.0_f64,
        v33: 0_i8,
        v34: 0_i64,
        v35: 0_u64,
        v37: 0_i64,
        v4: 0_i32,
        v5: 0_i32,
        v6: 0_i32,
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
            0 => sub_e83140_part0(&mut l, _pc),
            1 => sub_e83140_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xe8ea90 | size=804B | source=crates/kr-script/src/luau_vm.rs:276
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8ea90(mut a1: i64) -> i64 {
    let mut i: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: u8 = 0_u8;
    let mut v13: u128 = 0_u128;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u8 = 0_u8;
    let mut v19: u64 = 0_u64;
    let mut v2: i32 = 0_i32;
    let mut v20: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v24: u64 = 0_u64;
    let mut v25: i64 = 0_i64;
    let mut v26: i8 = 0_i8;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i32 = 0_i32;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e872d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (sub_1e472d0(&[a1, 0_i64]) > 0_i64) { 1 } else { 6 };
            }
            1 => {
                let _ = sub_e872d0(&[a1, 0_i64]);
                v7 = 1_i64;
                v8 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v8 as i64) != 2_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 10;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = sub_1e4ac70(&[a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v7 = 0_i64;
                v8 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v8 as i64) == 2_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 5;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if ((v8 as i64) == 255_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 39;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v9 = (__readfsqword(&[4294964216_i64]) as u64);
                v10 = (__readfsqword(&[4294964224_i64]) as u64);
                v11 = ((__readfsqword(&[0_i64]).wrapping_sub(3032_i64)) as u64);
                v12 = (__readfsbyte(&[4294964296_i64]) as u8);
                _pc = if ((v12 as i64) != 0_i64) { 14 } else { 22 };
            }
            14 => {
                _pc = if ((v12 as i64) != 1_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 39;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v24 = ((v9 as i64) as u64);
                v25 = v7;
                v29 = v6;
                let _ = sub_182f040(&[0_i64, 0_i64]);
                v9 = ((v24 as i64) as u64);
                v7 = v25;
                let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
                _pc = if (__readfsqword(&[4294964264_i64]) == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 26;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 22;
            }
            22 => {
                _pc = if (__readfsqword(&[4294964264_i64]) != 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 21;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v13 = (({ let _ = (__readfs(&[0_i64]), [4294964272_i64]); 0_i64 }) as u128);
                v14 = (__readfsqword(&[4294964272_i64]) as u64);
                let _ = __writefsqword(&[4294964272_i64, 0_i64]);
                let _ = __writefsqword(&[4294964280_i64, 4_i64]);
                let _ = __writefsqword(&[4294964288_i64, 0_i64]);
                _pc = if ((v14 as i64) == -1_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 39;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = (ptr, (v13 as i64));
                v28 = (0_i64 as u64);
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
                v15 = ((v28 as i64) as u64);
                v16 = (ptr.wrapping_add(0_i64));
                v17 = (ptr.wrapping_add(1_i64));
                v18 = (__readfsbyte(&[4294964296_i64]) as u8);
                _pc = if ((v18 as i64) != 0_i64) { 30 } else { 40 };
            }
            30 => {
                _pc = if ((v18 as i64) != 2_i64) { 31 } else { 36 };
            }
            31 => {
                let _ = sub_182f040(&[0_i64, 0_i64]);
                let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
                _pc = if (__readfsqword(&[4294964264_i64]) == 0_i64) { 32 } else { 34 };
            }
            32 => {
                _pc = 44;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 36;
            }
            36 => {
                _pc = if ((ptr.wrapping_add(0_i64)) != 0_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = free(&[(0_i64.wrapping_add(1_i64))]);
                let _ = sub_225610(&[0_i64]);
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 40;
            }
            40 => {
                _pc = if (__readfsqword(&[4294964264_i64]) != 0_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 35;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                let _ = __writefsqword(&[4294964264_i64, -1_i64]);
                _pc = if (__readfsqword(&[4294964272_i64]) != 0_i64) { 45 } else { 46 };
            }
            45 => {
                let _ = free(&[({ let _ = (0_i64, [4294964280_i64]); 0_i64 })]);
                v19 = ((__readfsqword(&[4294964264_i64]).wrapping_add(1_i64)) as u64);
                _pc = 47;
            }
            46 => {
                v19 = (0_i64 as u64);
                _pc = 47;
            }
            47 => {
                let _ = __writefsqword(&[4294964272_i64, v16]);
                let _ = __writefsqword(&[4294964280_i64, v17]);
                let _ = __writefsqword(&[4294964288_i64, (v15 as i64)]);
                let _ = __writefsqword(&[4294964264_i64, (v19 as i64)]);
                let _ = sub_1e49d90(&[a1, 0_i64, 0_i64]);
                v20 = 4294967296_i64;
                i = (0_i64 as u64);
                _pc = 48;
            }
            48 => {
                _pc = if ((v15 as i64) != (i as i64)) { 49 } else { 55 };
            }
            49 => {
                let _ = sub_1e49430(&[a1, (0_i64.wrapping_add((i as i64)))]);
                v22 = (v20 as u64);
                _pc = if ((i as i64) >= 2147483647_i64) { 51 } else { 52 };
            }
            50 => {
                i = (i as i64).wrapping_add(1_i64) as u64;
                _pc = 48;
            }
            51 => {
                v22 = (513_i64 as u64);
                _pc = 52;
            }
            52 => {
                _pc = if (((v22 as i64) & 1_i64) != 0_i64) { 53 } else { 54 };
            }
            53 => {
                v26 = ((((((v22 as i64) as u64) >> 8) as u8) as i64) as i8);
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 54;
            }
            54 => {
                v20 = (v20 as i64).wrapping_add(4294967296_i64);
                let _ = sub_1e48510(&[a1, 0_i64, ({ let _ = (0_i64, [(v22 as i64)]); 0_i64 })]);
                _pc = 48;
            }
            55 => {
                return 1_i64;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe8f390 | size=714B | source=crates/kr-script/src/luau_vm.rs:276
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8f390(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: i32, mut a5: i32, mut a6: i32) -> i64 {
    let mut i: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: u8 = 0_u8;
    let mut v12: u128 = 0_u128;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u8 = 0_u8;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v23: u64 = 0_u64;
    let mut v24: i8 = 0_i8;
    let mut v26: u64 = 0_u64;
    let mut v7: u8 = 0_u8;
    let mut v8: u64 = 0_u64;
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
                v7 = (__readfsbyte(&[4294964257_i64]) as u8);
                _pc = if ((v7 as i64) == 2_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1e4ac70(&[a1, 0_i64, (a3 as i64), (a4 as i64), (a5 as i64), (a6 as i64)]);
                _pc = 2;
            }
            2 => {
                _pc = if ((v7 as i64) == 255_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 31;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v8 = (__readfsqword(&[4294964216_i64]) as u64);
                let _ = (0_i64, (__readfsqword(&[4294964224_i64]).wrapping_add(32_i64)));
                v10 = ((__readfsqword(&[0_i64]).wrapping_sub(3032_i64)) as u64);
                v11 = (__readfsbyte(&[4294964296_i64]) as u8);
                _pc = if ((v11 as i64) == 0_i64) { 6 } else { 11 };
            }
            6 => {
                _pc = if (__readfsqword(&[4294964264_i64]) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = if ((v11 as i64) != 1_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 31;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v23 = ((v8 as i64) as u64);
                let _ = sub_182f040(&[0_i64, 0_i64]);
                v8 = ((v23 as i64) as u64);
                let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
                _pc = if (__readfsqword(&[4294964264_i64]) != 0_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 10;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v12 = (({ let _ = (__readfs(&[0_i64]), [4294964272_i64]); 0_i64 }) as u128);
                v13 = (__readfsqword(&[4294964272_i64]) as u64);
                let _ = __writefsqword(&[4294964272_i64, 0_i64]);
                let _ = __writefsqword(&[4294964280_i64, 4_i64]);
                let _ = __writefsqword(&[4294964288_i64, 0_i64]);
                _pc = if ((v13 as i64) == -1_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 31;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = (ptr, (v12 as i64));
                v26 = (0_i64 as u64);
                let _ = v9(&[0_i64, 0_i64]);
                v14 = ((v26 as i64) as u64);
                v15 = (ptr.wrapping_add(0_i64));
                v16 = (ptr.wrapping_add(1_i64));
                v17 = (__readfsbyte(&[4294964296_i64]) as u8);
                _pc = if ((v17 as i64) != 0_i64) { 22 } else { 32 };
            }
            22 => {
                _pc = if ((v17 as i64) != 2_i64) { 23 } else { 28 };
            }
            23 => {
                let _ = sub_182f040(&[0_i64, 0_i64]);
                let _ = __writefsbyte(&[4294964296_i64, 0_i64]);
                _pc = if (__readfsqword(&[4294964264_i64]) == 0_i64) { 24 } else { 26 };
            }
            24 => {
                _pc = 36;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 28;
            }
            28 => {
                _pc = if ((ptr.wrapping_add(0_i64)) != 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = free(&[(0_i64.wrapping_add(1_i64))]);
                let _ = sub_225610(&[0_i64]);
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 32;
            }
            32 => {
                _pc = if (__readfsqword(&[4294964264_i64]) != 0_i64) { 33 } else { 35 };
            }
            33 => {
                _pc = 27;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = __writefsqword(&[4294964264_i64, -1_i64]);
                _pc = if (__readfsqword(&[4294964272_i64]) != 0_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = free(&[({ let _ = (0_i64, [4294964280_i64]); 0_i64 })]);
                v18 = ((__readfsqword(&[4294964264_i64]).wrapping_add(1_i64)) as u64);
                _pc = 39;
            }
            38 => {
                v18 = (0_i64 as u64);
                _pc = 39;
            }
            39 => {
                let _ = __writefsqword(&[4294964272_i64, v15]);
                let _ = __writefsqword(&[4294964280_i64, v16]);
                let _ = __writefsqword(&[4294964288_i64, (v14 as i64)]);
                let _ = __writefsqword(&[4294964264_i64, (v18 as i64)]);
                let _ = sub_1e49d90(&[a1, 0_i64, 0_i64]);
                v19 = 4294967296_i64;
                i = (0_i64 as u64);
                _pc = 40;
            }
            40 => {
                _pc = if ((v14 as i64) != (i as i64)) { 41 } else { 47 };
            }
            41 => {
                let _ = sub_1e49430(&[a1, (0_i64.wrapping_add((i as i64)))]);
                v21 = (v19 as u64);
                _pc = if ((i as i64) >= 2147483647_i64) { 43 } else { 44 };
            }
            42 => {
                i = (i as i64).wrapping_add(1_i64) as u64;
                _pc = 40;
            }
            43 => {
                v21 = (513_i64 as u64);
                _pc = 44;
            }
            44 => {
                _pc = if (((v21 as i64) & 1_i64) != 0_i64) { 45 } else { 46 };
            }
            45 => {
                v24 = ((((((v21 as i64) as u64) >> 8) as u8) as i64) as i8);
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 46;
            }
            46 => {
                v19 = (v19 as i64).wrapping_add(4294967296_i64);
                let _ = sub_1e48510(&[a1, 0_i64, ({ let _ = (0_i64, [(v21 as i64)]); 0_i64 })]);
                _pc = 40;
            }
            47 => {
                return 1_i64;
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=318 | chunks=8
#[allow(dead_code)]
struct LocalsE7B9A0 {
    a1: i64,
    i: i64,
    j: i64,
    ptr: i64,
    result: i64,
    src: i64,
    v1: i64,
    v10: i32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: u8,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v121: i64,
    v122: f64,
    v123: bool,
    v125: i64,
    v126: i64,
    v128: i128,
    v129: i32,
    v13: i64,
    v130: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i32,
    v141: i32,
    v143: i128,
    v144: i64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i64,
    v19: i64,
    v2: i32,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i128,
    v25: i128,
    v26: i128,
    v27: i8,
    v28: i64,
    v29: i64,
    v3: i32,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i8,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v5: u64,
    v50: i128,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: bool,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i32,
    v68: u64,
    v69: i64,
    v7: u32,
    v70: u64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i32,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v9: bool,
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
    _ret: i64,
}

// split-helper 1/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part0(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4a200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8bd70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8c8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e90b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v124;
            // __m256i v135;
            // __m256i v142;
            l.v1 = l.a1;
            l.v2 = (sub_1e47030(&[l.a1]) as i32);
            l.v3 = ((l.v2 as i64) as i32);
            return Some(if ((l.v2 as i64) <= 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v132 = 0_i64;
            l.v133 = 0_i64;
            l.v134 = 0_i64;
            return Some(293);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v4 = (l.v2 as i64);
            l.v5 = ((24_i64.wrapping_mul((l.v2 as i64))) as u64);
            l.v6 = malloc(&[0_i64]);
            return Some(if (l.v6 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(168);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v132 = l.v4;
            l.v133 = l.v6;
            l.v134 = 0_i64;
            l.v7 = (1_i64 as u32);
            l.v8 = (1_i64 as i32);
            l.v130 = l.v1;
            l.v140 = ((l.v3 as i64) as i32);
            return Some(7);
        }
        7 => {
            return Some(if (2_i64 != 0_i64) { 8 } else { 315 });
        }
        8 => {
            l.v9 = ((if (1_i64).overflowing_add((l.v8 as i64)).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v10 = (((l.v8 as i64).wrapping_add(1_i64)) as i32);
            l.v123 = ((l.v9 as i64) != 0_i64);
            return Some(if (sub_1e472d0(&[0_i64, 0_i64]) != 8_i64) { 9 } else { 313 });
        }
        9 => {
            l.v141 = ((l.v10 as i64) as i32);
            l.v129 = (0_i64 as i32);
            l.v136 = (((((l.v136 as i64) >> 32) << 32) | ((sub_1e47030(&[0_i64]) as u32) as i64)));
            let _ = sub_e90b50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v13 = l.ptr;
            l.v5 = ((l.ptr.wrapping_add(8_i64)) as u64);
            l.v14 = (l.ptr.wrapping_add(16_i64));
            return Some(if (l.ptr == -2_i64) { 10 } else { 12 });
        }
        10 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.ptr.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(74);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v143 = ((l.ptr.wrapping_add(56_i64)) as i128);
            let _ = (0_i64, (l.ptr.wrapping_add(24_i64)));
            return Some(if (l.ptr == -1_i64) { 13 } else { 15 });
        }
        13 => {
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = (0_i64, (l.ptr.wrapping_add(8_i64)));
            return Some(74);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 == 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(17);
        }
        17 => {
            l.v16 = l.v15;
            let _ = (l.v15, l.v13);
            let _ = ((l.v15.wrapping_add(1_i64)), (l.v5 as i64));
            let _ = ((l.v15.wrapping_add(2_i64)), l.v14);
            l.v17 = ((l.v143 as i64) as i128);
            let _ = ((l.v15.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(56_i64)), (l.v17 as i64));
            l.v137 = 1_i64;
            l.v138 = l.v15;
            l.v139 = 1_i64;
            l.v5 = (1_i64 as u64);
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 50 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if (sub_1e4a200(&[0_i64, ({ let _ = (0_i64, [(l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_sub(1_i64))))]); 0_i64 })]) != 0_i64) { 21 } else { 37 });
        }
        21 => {
            let _ = sub_e90b50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = l.ptr;
            l.v19 = (l.ptr.wrapping_add(8_i64));
            l.v20 = (l.ptr.wrapping_add(16_i64));
            return Some(if (l.ptr == -2_i64) { 22 } else { 28 });
        }
        22 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.ptr.wrapping_add(8_i64)));
            return Some(23);
        }
        23 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            l.v125 = l.v139;
            return Some(if (l.v139 == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(71);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(54);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v128 = ((l.ptr.wrapping_add(56_i64)) as i128);
            let _ = (l.src, (l.ptr.wrapping_add(40_i64)));
            let _ = (l.v126, (l.ptr.wrapping_add(24_i64)));
            return Some(if (l.ptr == -1_i64) { 29 } else { 31 });
        }
        29 => {
            let _ = (l.ptr, (l.ptr.wrapping_add(8_i64)));
            let _ = ((l.ptr.wrapping_add(8_i64)), (l.ptr.wrapping_add(16_i64)));
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v126);
            l.v1 = l.v130;
            let _ = sub_e8c8f0(&[(0_i64.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_sub(9_i64)))), 0_i64, 0_i64]);
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(43);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v128 as i64));
            let _ = ((l.ptr.wrapping_add(16_i64)), l.src);
            let _ = (l.ptr, l.v126);
            return Some(if ((l.v5 as i64) == l.v137) { 32 } else { 33 });
        }
        32 => {
            let _ = sub_1c2440(&[0_i64]);
            l.v16 = l.v138;
            return Some(33);
        }
        33 => {
            let _ = ((l.v16.wrapping_add((9_i64.wrapping_mul((l.v5 as i64))))), l.v18);
            let _ = ((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(1_i64)))), l.v19);
            let _ = ((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(2_i64)))), l.v20);
            let _ = qmemcpy(&[(l.v16.wrapping_add(((9_i64.wrapping_mul(0_i64)).wrapping_add(3_i64)))), l.ptr, 48_i64]);
            l.v139 = (l.v5 as i64);
            l.v1 = l.v130;
            return Some(if ((l.v5 as i64) == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            return Some(20);
        }
        37 => {
            l.v139 = (((l.v5 as i64).wrapping_neg()).wrapping_neg());
            l.v23 = (((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u32) as i64);
            l.v24 = ((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(2_i64)))) as i128);
            l.v25 = ((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(4_i64)))) as i128);
            l.v26 = ((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(6_i64)))) as i128);
            l.v27 = ((((((l.v16.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u64) >> 32) as u8) as i64) as i8);
            let _ = (l.ptr, (l.v16.wrapping_add((9_i64.wrapping_mul((l.v5 as i64))))));
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v24 as i64));
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v25 as i64));
            let _ = ((l.ptr.wrapping_add(48_i64)), (l.v26 as i64));
            let _ = sub_e8bd70(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v1 = l.v130;
            return Some(if (((l.v27 as i64) & 1_i64) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(39);
        }
        39 => {
            return Some(if ((l.v5 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part1(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8c8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(50);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = sub_e8c8f0(&[(0_i64.wrapping_add(((9_i64.wrapping_mul((l.v5 as i64))).wrapping_sub(9_i64)))), 0_i64, 0_i64]);
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(43);
        }
        43 => {
            return Some(if ((l.v129 as i64) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ("value too large".as_ptr() as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 16_i64);
            return Some(23);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v5 = (l.v139 as u64);
            return Some(if (l.v139 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(35);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(18);
        }
        50 => {
            let _ = (0_i64, 0_i64);
            l.v125 = l.v139;
            return Some(if (l.v139 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(71);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v30 = 0_i64;
            return Some(55);
        }
        55 => {
            l.v31 = (l.v16.wrapping_add(((9_i64.wrapping_mul(l.v30)).wrapping_add(1_i64))));
            l.v32 = (l.v16.wrapping_add(((9_i64.wrapping_mul(l.v30)).wrapping_add(2_i64))));
            return Some(if (l.v32 != 0_i64) { 56 } else { 59 });
        }
        56 => {
            l.v33 = (l.v31.wrapping_add(8_i64));
            return Some(57);
        }
        57 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v33 = (l.v33 as i64).wrapping_add(40_i64);
            l.v32 = (l.v32 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v32 != 0_i64) { 57 } else { 58 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v34 = (l.v16.wrapping_add((9_i64.wrapping_mul(l.v30))));
            return Some(if (l.v34 != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = free(&[0_i64]);
            return Some(61);
        }
        61 => {
            l.v5 = ((l.v34.wrapping_add(4_i64)) as u64);
            l.v35 = (l.v34.wrapping_add(5_i64));
            return Some(if (l.v35 != 0_i64) { 62 } else { 67 });
        }
        62 => {
            l.v36 = (((l.v5 as i64).wrapping_add(24_i64)) as u64);
            return Some(63);
        }
        63 => {
            return Some(if (((l.v36 as i64).wrapping_sub(24_i64)) != 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v36 as i64).wrapping_sub(16_i64))]); 0_i64 })]);
            return Some(65);
        }
        65 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v36 = ((l.v36 as i64).wrapping_add(56_i64) as u64);
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v35 != 0_i64) { 63 } else { 66 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if ((l.v34.wrapping_add(3_i64)) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[0_i64]);
            return Some(69);
        }
        69 => {
            l.v30 = (l.v30.wrapping_add(1_i64));
            return Some(if (l.v30 != l.v125) { 55 } else { 70 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v1 = l.v130;
            return Some(if (l.v137 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = free(&[0_i64]);
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v144.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v144.wrapping_add(15_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 75 } else { 312 });
        }
        75 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v144.wrapping_add(15_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v144.wrapping_add(0_i64)));
            return Some(match (0_i64.wrapping_add(0_i64)) {
                0_i64 => 77, /* unrecovered variant at 0xe7b9a0 */
                1_i64 => 85, /* unrecovered variant at 0xe7b9a0 */
                2_i64 => 92, /* unrecovered variant at 0xe7b9a0 */
                3_i64 => 97, /* unrecovered variant at 0xe7b9a0 */
                _ => 109, /* unrecovered default arm at 0xe7b9a0 */
            });
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v37 = malloc(&[0_i64]);
            return Some(if (l.v37 == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(167);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part2(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e6b320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e90e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (l.v37, 7308895133777555061_i64);
            let _ = ((l.v37.wrapping_add(8_i64)), 100_i64);
            let _ = (l.ptr, 9_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v37);
            let _ = ((l.ptr.wrapping_add(16_i64)), 9_i64);
            l.v38 = l.v134;
            return Some(if (l.v134 == l.v132) { 81 } else { 83 });
        }
        81 => {
            return Some(222);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(224);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v44 = ((0_i64.wrapping_add(1_i64)) as i8);
            l.v5 = (((0_i64.wrapping_add(1_i64)) ^ 5_i64) as u64);
            l.v45 = malloc(&[0_i64]);
            return Some(if (l.v45 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(166);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v41 = l.v45;
            l.v43 = 0_i64;
            return Some(if ((l.v44 as i64) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v43 = 0_i64;
            return Some(90);
        }
        90 => {
            l.v42 = l.v45;
            return Some(102);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = sub_e6b320(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            l.v38 = l.v134;
            return Some(if (l.v134 == l.v132) { 93 } else { 95 });
        }
        93 => {
            return Some(222);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(224);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v5 = ((0_i64.wrapping_add(3_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 98 } else { 103 });
        }
        98 => {
            l.v39 = (0_i64.wrapping_add(2_i64));
            l.v40 = malloc(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if (l.v40 == 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(166);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v41 = l.v40;
            l.v42 = l.v40;
            l.v43 = l.v39;
            return Some(102);
        }
        102 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(104);
        }
        103 => {
            l.v41 = 1_i64;
            return Some(104);
        }
        104 => {
            let _ = (l.ptr, (l.v5 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v41);
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v5 as i64));
            l.v38 = l.v134;
            return Some(if (l.v134 != l.v132) { 105 } else { 107 });
        }
        105 => {
            return Some(224);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(222);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            l.v59 = malloc(&[0_i64]);
            return Some(if (l.v59 == 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(111);
        }
        111 => {
            l._ret = l.result;
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = (l.v59, 0_i64);
            let _ = ((l.v59.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v126.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v126.wrapping_add(1_i64)), l.v59);
            l.v60 = 1_i64;
            l.v61 = 0_i64;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v62 = (0_i64.wrapping_add(1_i64));
            l.v63 = l.v59;
            l.v64 = l.v59;
            l.v65 = (l.v59.wrapping_add(1_i64));
            l.v66 = ((l.v59.wrapping_add(2_i64)) as u64);
            return Some(match l.v59 {
                0_i64 => 115, /* unrecovered variant at 0xe7b9a0 */
                1_i64 => 228, /* unrecovered variant at 0xe7b9a0 */
                2_i64 => 233, /* unrecovered variant at 0xe7b9a0 */
                3_i64 => 243, /* unrecovered variant at 0xe7b9a0 */
                _ => 252, /* unrecovered default arm at 0xe7b9a0 */
            });
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (2_i64 != 0_i64) { 117 } else { 218 });
        }
        117 => {
            l.v67 = ((l.v66 as i64) as i32);
            return Some(if ((l.v67 as i64) == 3_i64) { 118 } else { 120 });
        }
        118 => {
            let _ = sub_e90e20(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v66 as i64).wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v66 as i64).wrapping_add(24_i64))]); 0_i64 })]);
            return Some(174);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part3(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c24b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5f540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e912c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v67 as i64) != 4_i64) { 121 } else { 179 });
        }
        121 => {
            return Some(if ((l.v67 as i64) == 5_i64) { 122 } else { 176 });
        }
        122 => {
            l.v68 = (((l.v66 as i64).wrapping_add(16_i64)) as u64);
            l.v69 = (56_i64.wrapping_mul(((l.v66 as i64).wrapping_add(24_i64))));
            l.v70 = (((l.v68 as i64).wrapping_add(l.v69)) as u64);
            return Some(123);
        }
        123 => {
            return Some(if (l.v69 != 0_i64) { 124 } else { 170 });
        }
        124 => {
            l.v5 = ((l.v68 as i64) as u64);
            l.v68 = ((l.v68 as i64).wrapping_add(56_i64) as u64);
            l.v69 = (l.v69 as i64).wrapping_sub(56_i64);
            return Some(if (((l.v5 as i64).wrapping_add(24_i64)) != 0_i64) { 125 } else { 169 });
        }
        125 => {
            l.v71 = malloc(&[0_i64]);
            return Some(if (l.v71 != 0_i64) { 126 } else { 165 });
        }
        126 => {
            let _ = (l.v71, (l.v5 as i64));
            let _ = (l.ptr, 4_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v71);
            let _ = ((l.ptr.wrapping_add(16_i64)), 1_i64);
            l.v72 = (1_i64 as u64);
            l.v73 = 0_i64;
            return Some(127);
        }
        127 => {
            return Some(if ((l.v68 as i64) != (l.v70 as i64)) { 128 } else { 133 });
        }
        128 => {
            l.v74 = ((l.v68 as i64) as u64);
            l.v68 = ((l.v68 as i64).wrapping_add(56_i64) as u64);
            return Some(if (((l.v74 as i64).wrapping_add(24_i64)) != 0_i64) { 129 } else { 132 });
        }
        129 => {
            return Some(if ((l.v72 as i64) == l.ptr) { 130 } else { 131 });
        }
        130 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v71 = (l.ptr.wrapping_add(8_i64));
            return Some(131);
        }
        131 => {
            let _ = ((l.v71.wrapping_add(0_i64)), (l.v74 as i64));
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v72 as i64));
            l.v73 = (l.v73 as i64).wrapping_add(8_i64);
            return Some(132);
        }
        132 => {
            return Some(127);
        }
        133 => {
            l.v136 = l.ptr;
            l.v92 = (l.ptr.wrapping_add(8_i64));
            l.v125 = (l.ptr.wrapping_add(8_i64));
            return Some(if ((l.v72 as i64) != 1_i64) { 134 } else { 138 });
        }
        134 => {
            return Some(if ((l.v72 as i64) >= 21_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_e5f540(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            return Some(137);
        }
        136 => {
            let _ = sub_e912c0(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            return Some(137);
        }
        137 => {
            l.v92 = l.v125;
            return Some(138);
        }
        138 => {
            l.v93 = (0_i64.wrapping_add(2_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64)))) <= 0_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v93 = (0_i64.wrapping_add(2_i64));
            return Some(140);
        }
        140 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v93)), 2683_i64);
            l.v94 = (l.v93.wrapping_add(2_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v94);
            l.v95 = (l.v126.wrapping_add(0_i64));
            l.v96 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.src.wrapping_add(0_i64)) == (l.v126.wrapping_add(0_i64))) { 141 } else { 142 });
        }
        141 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v95 = (l.v126.wrapping_add(0_i64));
            return Some(142);
        }
        142 => {
            l.v97 = (l.v126.wrapping_add(1_i64));
            l.v98 = (3_i64.wrapping_mul(l.v96));
            let _ = (((l.v126.wrapping_add(1_i64)).wrapping_add(l.v98)), 2_i64);
            l.v99 = 0_i64;
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1_i64)))), 0_i64);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(2_i64)))), 1_i64);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v96.wrapping_add(1_i64)));
            return Some(if ((l.v96.wrapping_add(1_i64)) == l.v95) { 143 } else { 144 });
        }
        143 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v95 = (l.v126.wrapping_add(0_i64));
            l.v97 = (l.v126.wrapping_add(1_i64));
            return Some(144);
        }
        144 => {
            l.v100 = (3_i64.wrapping_mul((l.v96.wrapping_add(1_i64))));
            let _ = ((l.v97.wrapping_add(l.v100)), 3_i64);
            let _ = ((l.v97.wrapping_add((l.v100.wrapping_add(1_i64)))), l.v65);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v96.wrapping_add(2_i64)));
            return Some(if ((l.v96.wrapping_add(2_i64)) == l.v95) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v97 = (l.v126.wrapping_add(1_i64));
            return Some(146);
        }
        146 => {
            l.v101 = (3_i64.wrapping_mul((l.v96.wrapping_add(2_i64))));
            let _ = ((l.v97.wrapping_add(l.v101)), 2_i64);
            let _ = ((l.v97.wrapping_add((l.v101.wrapping_add(1_i64)))), 0_i64);
            let _ = ((l.v97.wrapping_add((l.v101.wrapping_add(2_i64)))), 1_i64);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v96.wrapping_add(3_i64)));
            l.v102 = (l.v65.wrapping_add(2_i64));
            l.v103 = (l.v126.wrapping_add(0_i64));
            l.v104 = (l.v96.wrapping_add(7_i64));
            l.i = (24_i64.wrapping_mul(l.v96));
            return Some(147);
        }
        147 => {
            return Some(if true { 148 } else { 161 });
        }
        148 => {
            l.v107 = (l.v92.wrapping_add(l.v73));
            return Some(if ((l.v104.wrapping_sub(4_i64)) == l.v103) { 150 } else { 151 });
        }
        149 => {
            l.i = (l.i as i64).wrapping_add(96_i64);
            return Some(147);
        }
        150 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v103 = (l.v126.wrapping_add(0_i64));
            return Some(151);
        }
        151 => {
            l.v108 = (l.v126.wrapping_add(1_i64));
            let _ = (((l.v126.wrapping_add(1_i64)).wrapping_add((l.i.wrapping_add(72_i64)))), 0_i64);
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(80_i64)))), l.v102);
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(88_i64)))), (l.v107.wrapping_add(24_i64)));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v104.wrapping_sub(3_i64)));
            l.v109 = (l.v107.wrapping_add(8_i64));
            l.v110 = (l.v107.wrapping_add(16_i64));
            return Some(if ((l.v104.wrapping_sub(3_i64)) == l.v103) { 152 } else { 153 });
        }
        152 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v103 = (l.v126.wrapping_add(0_i64));
            l.v108 = (l.v126.wrapping_add(1_i64));
            return Some(153);
        }
        153 => {
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(96_i64)))), 1_i64);
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(104_i64)))), l.v109);
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(112_i64)))), l.v110);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v104.wrapping_sub(2_i64)));
            return Some(if ((l.v104.wrapping_sub(2_i64)) == l.v103) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v108 = (l.v126.wrapping_add(1_i64));
            return Some(155);
        }
        155 => {
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(120_i64)))), 3_i64);
            let _ = ((l.v108.wrapping_add((l.i.wrapping_add(128_i64)))), l.v102);
            l.v60 = (l.v104.wrapping_sub(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v104.wrapping_sub(1_i64)));
            return Some(if (l.v73 == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(161);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v103 = (l.v126.wrapping_add(0_i64));
            return Some(if (l.v60 == (l.v126.wrapping_add(0_i64))) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v92 = l.v125;
            l.v103 = (l.v126.wrapping_add(0_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part4(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c24b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6aaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v106 = (l.v126.wrapping_add(1_i64));
            let _ = (((l.v126.wrapping_add(1_i64)).wrapping_add((l.i.wrapping_add(144_i64)))), 2_i64);
            let _ = ((l.v106.wrapping_add((l.i.wrapping_add(152_i64)))), 0_i64);
            let _ = ((l.v106.wrapping_add((l.i.wrapping_add(160_i64)))), 2_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v104);
            l.v104 = (l.v104 as i64).wrapping_add(4_i64);
            l.v73 = (l.v73 as i64).wrapping_sub(8_i64);
            return Some(147);
        }
        161 => {
            return Some(if (l.v136 != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = free(&[0_i64]);
            return Some(163);
        }
        163 => {
            return Some(204);
        }
        164 => {
            return Some(165);
        }
        165 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(166);
        }
        166 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(167);
        }
        167 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(168);
        }
        168 => {
            l.v122 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(169);
        }
        169 => {
            return Some(123);
        }
        170 => {
            l.v77 = (0_i64.wrapping_add(2_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64)))) <= 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v77 = (0_i64.wrapping_add(2_i64));
            return Some(172);
        }
        172 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v77)), 32123_i64);
            return Some(173);
        }
        173 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v77.wrapping_add(2_i64)));
            return Some(174);
        }
        174 => {
            l.v60 = l.v61;
            return Some(204);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = sub_e6aaa0(&[0_i64, 0_i64]);
            return Some(174);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if (((l.v66 as i64).wrapping_add(24_i64)) == 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(177);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v79 = l.v60;
            l.v80 = (0_i64.wrapping_add(2_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64)))) <= 0_i64) { 183 } else { 184 });
        }
        183 => {
            l.v113 = l.v62;
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v62 = l.v113;
            l.v79 = l.v60;
            l.v80 = (0_i64.wrapping_add(2_i64));
            return Some(184);
        }
        184 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v80)), 2651_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v80.wrapping_add(2_i64)));
            let _ = (l.v64, 2_i64);
            let _ = ((l.v64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v64.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v79);
            return Some(if (l.v79 == l.v62) { 185 } else { 186 });
        }
        185 => {
            l.v111 = l.v79;
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v79 = l.v111;
            l.v62 = (l.v126.wrapping_add(0_i64));
            l.v63 = (l.v126.wrapping_add(1_i64));
            return Some(186);
        }
        186 => {
            l.v81 = (3_i64.wrapping_mul(l.v79));
            let _ = ((l.v63.wrapping_add(l.v81)), 3_i64);
            let _ = ((l.v63.wrapping_add((l.v81.wrapping_add(1_i64)))), l.v65);
            l.v82 = (l.v79.wrapping_add(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v79.wrapping_add(1_i64)));
            return Some(if ((l.v79.wrapping_add(1_i64)) == l.v62) { 187 } else { 188 });
        }
        187 => {
            l.v112 = l.v79;
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v79 = l.v112;
            l.v63 = (l.v126.wrapping_add(1_i64));
            return Some(188);
        }
        188 => {
            l.v83 = (3_i64.wrapping_mul(l.v82));
            let _ = ((l.v63.wrapping_add(l.v83)), 2_i64);
            let _ = ((l.v63.wrapping_add((l.v83.wrapping_add(1_i64)))), 0_i64);
            let _ = ((l.v63.wrapping_add((l.v83.wrapping_add(2_i64)))), 1_i64);
            l.v60 = (l.v79.wrapping_add(2_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v79.wrapping_add(2_i64)));
            l.v84 = ((l.v66 as i64).wrapping_add(24_i64));
            return Some(if (l.v84 != 0_i64) { 189 } else { 203 });
        }
        189 => {
            l.v85 = ((l.v66 as i64).wrapping_add(16_i64));
            l.v86 = (32_i64.wrapping_mul(l.v84));
            l.v87 = (l.v65.wrapping_add(2_i64));
            l.v88 = (l.v79.wrapping_add(5_i64));
            l.j = (24_i64.wrapping_mul(l.v79));
            return Some(190);
        }
        190 => {
            return Some(if true { 191 } else { 202 });
        }
        191 => {
            l.v86 = (l.v86 as i64).wrapping_sub(32_i64);
            l.v90 = (l.v126.wrapping_add(0_i64));
            return Some(if ((l.v88.wrapping_sub(3_i64)) == (l.v126.wrapping_add(0_i64))) { 193 } else { 194 });
        }
        192 => {
            l.j = (l.j as i64).wrapping_add(72_i64);
            return Some(190);
        }
        193 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v90 = (l.v126.wrapping_add(0_i64));
            return Some(194);
        }
        194 => {
            l.v91 = (l.v126.wrapping_add(1_i64));
            let _ = (((l.v126.wrapping_add(1_i64)).wrapping_add((l.j.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(56_i64)))), l.v87);
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(64_i64)))), (l.v85.wrapping_add(l.v86)));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v88.wrapping_sub(2_i64)));
            return Some(if ((l.v88.wrapping_sub(2_i64)) == l.v90) { 195 } else { 196 });
        }
        195 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v91 = (l.v126.wrapping_add(1_i64));
            return Some(196);
        }
        196 => {
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(72_i64)))), 3_i64);
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(80_i64)))), l.v87);
            l.v60 = (l.v88.wrapping_sub(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v88.wrapping_sub(1_i64)));
            return Some(if (l.v86 == 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(202);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (l.v60 == (l.v126.wrapping_add(0_i64))) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part5(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c24b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e90e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_1c24b0(&[0_i64, 0_i64]);
            l.v91 = (l.v126.wrapping_add(1_i64));
            return Some(201);
        }
        201 => {
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(96_i64)))), 2_i64);
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(104_i64)))), 0_i64);
            let _ = ((l.v91.wrapping_add((l.j.wrapping_add(112_i64)))), 2_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v88);
            l.v88 = (l.v88 as i64).wrapping_add(3_i64);
            return Some(190);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(if (l.v60 != 0_i64) { 205 } else { 216 });
        }
        205 => {
            l.v61 = (l.v60.wrapping_sub(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v60.wrapping_sub(1_i64)));
            l.v62 = (l.v126.wrapping_add(0_i64));
            l.v63 = (l.v126.wrapping_add(1_i64));
            l.v64 = ((l.v126.wrapping_add(1_i64)).wrapping_add(((24_i64.wrapping_mul(l.v60)).wrapping_sub(24_i64))));
            l.v65 = (l.v64.wrapping_add(1_i64));
            l.v66 = ((l.v64.wrapping_add(2_i64)) as u64);
            return Some(match l.v64 {
                0_i64 => 207, /* unrecovered variant at 0xe7b9a0 */
                1_i64 => 209, /* unrecovered variant at 0xe7b9a0 */
                2_i64 => 211, /* unrecovered variant at 0xe7b9a0 */
                3_i64 => 213, /* unrecovered variant at 0xe7b9a0 */
                _ => 215, /* unrecovered default arm at 0xe7b9a0 */
            });
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(116);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(229);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(234);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(244);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(218);
        }
        217 => {
            return Some(116);
        }
        218 => {
            return Some(if ((l.v126.wrapping_add(0_i64)) != 0_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(220);
        }
        220 => {
            let _ = qmemcpy(&[l.ptr, 0_i64, 24_i64]);
            l.v38 = l.v134;
            return Some(if (l.v134 == l.v132) { 221 } else { 223 });
        }
        221 => {
            return Some(222);
        }
        222 => {
            let _ = sub_224400(&[0_i64]);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = qmemcpy(&[(l.v133.wrapping_add((24_i64.wrapping_mul(l.v38)))), l.ptr, 24_i64]);
            l.v134 = (l.v38.wrapping_add(1_i64));
            l.v46 = malloc(&[0_i64]);
            return Some(if (l.v46 == 0_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(226);
        }
        226 => {
            l.v47 = l.v46;
            l.v48 = (0_i64 as i128);
            let _ = ((l.v46.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v46, (l.v48 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v46);
            l.v49 = 1_i64;
            return Some(252);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            let _ = sub_e90e20(&[0_i64, 0_i64, 0_i64]);
            l.v77 = (0_i64.wrapping_add(2_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64)))) <= 0_i64) { 230 } else { 231 });
        }
        230 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v77 = (0_i64.wrapping_add(2_i64));
            return Some(231);
        }
        231 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v77)), 8250_i64);
            return Some(173);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v78 = (0_i64.wrapping_add(2_i64));
            return Some(if ((l.v66 as i64) > ((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64))))) { 235 } else { 236 });
        }
        235 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v78 = (0_i64.wrapping_add(2_i64));
            return Some(240);
        }
        236 => {
            return Some(if (l.v65 == (l.v65.wrapping_add((l.v66 as i64)))) { 237 } else { 239 });
        }
        237 => {
            return Some(241);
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

// split-helper 7/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part6(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v78.wrapping_add((0_i64.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(241);
        }
        241 => {
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v66 as i64).wrapping_add(l.v78)));
            return Some(174);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if (l.v65 != 0_i64) { 245 } else { 250 });
        }
        245 => {
            l.v75 = (0_i64.wrapping_add(0_i64));
            l.v76 = (0_i64.wrapping_add(2_i64));
            return Some(246);
        }
        246 => {
            return Some(if (l.v76 == l.v75) { 247 } else { 248 });
        }
        247 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v75 = (0_i64.wrapping_add(0_i64));
            return Some(248);
        }
        248 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64)), 32_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v76);
            l.v65 = (l.v65 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v65 != 0_i64) { 246 } else { 249 });
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(174);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(if (2_i64 != 0_i64) { 254 } else { 287 });
        }
        254 => {
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v49.wrapping_neg()).wrapping_neg()));
            l.v50 = ((l.v47.wrapping_add(((2_i64.wrapping_mul(l.v49)).wrapping_add(1_i64)))) as i128);
            let _ = (l.v126, (l.v47.wrapping_add((2_i64.wrapping_mul(l.v49)))));
            let _ = (l.src, (l.v50 as i64));
            l.v51 = (l.v126.wrapping_add(1_i64));
            l.v52 = ((l.v50 as i64) as i128);
            return Some(if ((((l.v126.wrapping_add(0_i64)) as u8) as i64) == 4_i64) { 255 } else { 266 });
        }
        255 => {
            return Some(if (((l.v50 as i64).wrapping_add(1_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v49))) { 256 } else { 257 });
        }
        256 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v50 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v49 = (0_i64.wrapping_add(2_i64));
            l.v47 = (0_i64.wrapping_add(1_i64));
            return Some(261);
        }
        257 => {
            return Some(if (((l.v50 as i64).wrapping_add(1_i64)) == 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(262);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            let _ = memcpy(&[(0_i64.wrapping_add((2_i64.wrapping_mul(l.v49)))), 0_i64, (0_i64.wrapping_mul(((l.v52 as i64).wrapping_add(1_i64))))]);
            return Some(262);
        }
        262 => {
            l.v49 = (l.v49 as i64).wrapping_add(((l.v52 as i64).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v49);
            return Some(if (l.v51 != 0_i64) { 263 } else { 264 });
        }
        263 => {
            let _ = free(&[0_i64]);
            return Some(264);
        }
        264 => {
            return Some(282);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(if ((((l.v126.wrapping_add(0_i64)) as u8) as i64) == 5_i64) { 267 } else { 280 });
        }
        267 => {
            return Some(if (((l.v50 as i64).wrapping_add(1_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v49))) { 268 } else { 270 });
        }
        268 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v50 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v49 = (0_i64.wrapping_add(2_i64));
            l.v47 = (0_i64.wrapping_add(1_i64));
            return Some(272);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if (((l.v50 as i64).wrapping_add(1_i64)) != 0_i64) { 271 } else { 277 });
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v125 = l.v51;
            l.v53 = (l.v47.wrapping_add((2_i64.wrapping_mul(l.v49))));
            l.v49 = (l.v49 as i64).wrapping_add((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((56_i64.wrapping_mul(((l.v52 as i64).wrapping_add(1_i64)))).wrapping_sub(56_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)));
            l.v54 = (l.v52 as i64);
            return Some(273);
        }
        273 => {
            l.v56 = (l.v54.wrapping_add(8_i64));
            l.v57 = ((if (l.v54 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v54.wrapping_add(48_i64)));
            l.v58 = ((l.v54.wrapping_add(16_i64)) as i128);
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v54.wrapping_add(32_i64)));
            let _ = (l.ptr, (l.v58 as i64));
            return Some(if (!((l.v57 as i64) != 0_i64)) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[0_i64]);
            return Some(275);
        }
        275 => {
            l.v55 = ((l.ptr.wrapping_add(8_i64)) as i128);
            let _ = ((l.v53.wrapping_add(1_i64)), (l.ptr.wrapping_add(24_i64)));
            let _ = (l.v53, (l.v55 as i64));
            l.v53 = (l.v53 as i64).wrapping_add(2_i64);
            l.v54 = (l.v54 as i64).wrapping_add(56_i64);
            return Some(if (l.v54 != ((l.v52 as i64).wrapping_add((56_i64.wrapping_mul(((l.v52 as i64).wrapping_add(1_i64))))))) { 273 } else { 276 });
        }
        276 => {
            l.v51 = l.v125;
            return Some(277);
        }
        277 => {
            return Some(if (l.v51 != 0_i64) { 278 } else { 279 });
        }
        278 => {
            let _ = free(&[0_i64]);
            return Some(279);
        }
        279 => {
            let _ = ((0_i64.wrapping_add(2_i64)), l.v49);
            return Some(281);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xe7b9a0 | source=crates/kr-script/src/luau_vm.rs:540 | blocks=280..318
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e7b9a0_part7(l: &mut LocalsE7B9A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1f2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e909b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_e8b330(&[0_i64]);
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if (l.v49 != 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(253);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(287);
        }
        286 => {
            return Some(253);
        }
        287 => {
            l.v8 = ((l.v141 as i64) as i32);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 288 } else { 289 });
        }
        288 => {
            let _ = free(&[0_i64]);
            return Some(289);
        }
        289 => {
            l.v7 = ((l.v8 as i64) as u32);
            l.v1 = l.v130;
            return Some(if (((l.v8 as i64) <= (l.v140 as i64)) && (!((l.v123 as i64) != 0_i64))) { 290 } else { 292 });
        }
        290 => {
            return Some(7);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v114 = (__readfsbyte(&[4294964257_i64]) as u8);
            return Some(if ((l.v114 as i64) == 255_i64) { 294 } else { 295 });
        }
        294 => {
            let _ = sub_225610(&[0_i64]);
            return Some(295);
        }
        295 => {
            return Some(if ((l.v114 as i64) == 2_i64) { 296 } else { 305 });
        }
        296 => {
            l.v115 = l.v133;
            l.v116 = l.v134;
            return Some(if (l.v134 != 0_i64) { 297 } else { 302 });
        }
        297 => {
            l.v117 = (l.v133.wrapping_add(8_i64));
            return Some(298);
        }
        298 => {
            return Some(if ((l.v117.wrapping_sub(1_i64)) != 0_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = free(&[0_i64]);
            return Some(300);
        }
        300 => {
            l.v117 = (l.v117 as i64).wrapping_add(3_i64);
            l.v116 = (l.v116 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v116 != 0_i64) { 298 } else { 301 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if (l.v132 != 0_i64) { 303 } else { 304 });
        }
        303 => {
            let _ = free(&[0_i64]);
            return Some(304);
        }
        304 => {
            return Some(310);
        }
        305 => {
            l.v118 = __readfsqword(&[4294964240_i64]);
            return Some(if ((l.v118.wrapping_add(5_i64)) < 200_i64) { 306 } else { 309 });
        }
        306 => {
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v119 = (l.v118.wrapping_add(5_i64));
            return Some(if (l.v119 == (l.v118.wrapping_add(3_i64))) { 307 } else { 308 });
        }
        307 => {
            let _ = sub_224400(&[(0_i64.wrapping_add(3_i64))]);
            return Some(308);
        }
        308 => {
            let _ = qmemcpy(&[((l.v118.wrapping_add(4_i64)).wrapping_add((24_i64.wrapping_mul(l.v119)))), l.ptr, 24_i64]);
            let _ = ((l.v118.wrapping_add(5_i64)), (l.v119.wrapping_add(1_i64)));
            return Some(309);
        }
        309 => {
            let _ = sub_e909b0(&[0_i64, 0_i64, 0_i64]);
            return Some(310);
        }
        310 => {
            l._ret = 0_i64;
            return None;
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(315);
        }
        314 => {
            return Some(7);
        }
        315 => {
            let _ = sub_a1f2b0(&[0_i64]);
            l.v121 = malloc(&[0_i64]);
            return Some(if (l.v121 == 0_i64) { 316 } else { 317 });
        }
        316 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(317);
        }
        317 => {
            let _ = qmemcpy(&[l.v121, ("Internal Error \"log\"".as_ptr() as i64), 20_i64]);
            let _ = (l.ptr, 20_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v121);
            let _ = ((l.ptr.wrapping_add(16_i64)), 20_i64);
            let _ = sub_e85060(&[0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe7b9a0 | size=5548B | source=crates/kr-script/src/luau_vm.rs:540
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e7b9a0(mut a1: i64) -> i64 {
    let mut l = LocalsE7B9A0 {
        a1,
        i: 0_i64,
        j: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        src: 0_i64,
        v1: 0_i64,
        v10: 0_i32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_u8,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: false,
        v125: 0_i64,
        v126: 0_i64,
        v128: 0_i128,
        v129: 0_i32,
        v13: 0_i64,
        v130: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i32,
        v143: 0_i128,
        v144: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i32,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i8,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i32,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i8,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: false,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i32,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_u32,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v9: false,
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
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e7b9a0_part0(&mut l, _pc),
            1 => sub_e7b9a0_part1(&mut l, _pc),
            2 => sub_e7b9a0_part2(&mut l, _pc),
            3 => sub_e7b9a0_part3(&mut l, _pc),
            4 => sub_e7b9a0_part4(&mut l, _pc),
            5 => sub_e7b9a0_part5(&mut l, _pc),
            6 => sub_e7b9a0_part6(&mut l, _pc),
            7 => sub_e7b9a0_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=399 | chunks=10
#[allow(dead_code)]
struct LocalsE95A80 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    i: i64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u64,
    v107: i64,
    v108: i64,
    v109: i32,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: f64,
    v120: i64,
    v122: i128,
    v123: i64,
    v124: i64,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i8,
    v130: u64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i8,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v15: i64,
    v16: bool,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: f64,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i128,
    v30: i128,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i32,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: bool,
    v46: i8,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i128,
    v51: i128,
    v52: i128,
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
    v62: i128,
    v63: i128,
    v64: i128,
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
    v78: u32,
    v79: i64,
    v8: i64,
    v80: i8,
    v81: i64,
    v82: i8,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i8,
}

// split-helper 1/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part0(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ce70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e79300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e97e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ((l.v134.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v134.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v134.wrapping_add(2_i64)), 0_i64);
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            l.v130 = (0_i64 as u64);
            l.v6 = l.a2;
            return Some(if ((l.a2 == -1_i64) || ({ let _ = ({ l.a4 = l.v6; (l.a4 as i64) }); (l.v6 == 0_i64) })) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, l.a4, l.a5, l.a6]);
            return Some(2);
        }
        2 => {
            l.v7 = (l.a4.wrapping_add(1_i64));
            let _ = (l.v6, l.v7);
            return Some(if (l.v7 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(248);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (((l.v6.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(7);
        }
        7 => {
            l.v117 = l.a1;
            let _ = ((((l.v124.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = ((l.v124.wrapping_add(5_i64)), l.v6);
            l.v115 = l.a2;
            let _ = ((l.v125 as i64), l.a2);
            let _ = (DWORD2(&[(l.v125 as i64)]), 0_i64);
            l.v8 = 0_i64;
            l.v9 = (0_i64 as u64);
            l.v10 = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(if (2_i64 != 0_i64) { 9 } else { 204 });
        }
        9 => {
            let _ = sub_e79300(&[0_i64, 0_i64]);
            l.v13 = ((l.v143.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v143.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 10 } else { 12 });
        }
        10 => {
            l.v28 = l.v117;
            let _ = ((l.v117.wrapping_add(64_i64)), (l.v144.wrapping_add(4_i64)));
            l.v29 = ((l.v143.wrapping_add(1_i64)) as i128);
            l.v30 = ((l.v143.wrapping_add(3_i64)) as i128);
            l.v31 = (l.v144 as i128);
            let _ = ((l.v28.wrapping_add(3_i64)), (l.v144.wrapping_add(2_i64)));
            let _ = ((l.v28.wrapping_add(2_i64)), (l.v31 as i64));
            let _ = ((l.v28.wrapping_add(1_i64)), (l.v30 as i64));
            let _ = (l.v28, (l.v29 as i64));
            return Some(73);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((((l.v143.wrapping_add(0_i64)) as u8) as i64) != 254_i64) { 13 } else { 202 });
        }
        13 => {
            let _ = qmemcpy(&[l.v136, l.v143, 0_i64]);
            let _ = qmemcpy(&[l.v133, l.v144, 0_i64]);
            return Some(if ((l.v9 as i64) == 64_i64) { 14 } else { 21 });
        }
        14 => {
            l.v43 = malloc(&[0_i64]);
            return Some(if (l.v43 != 0_i64) { 15 } else { 20 });
        }
        15 => {
            let _ = qmemcpy(&[l.v43, ("state has too many keys".as_ptr() as i64), 23_i64]);
            l.v44 = l.v117;
            let _ = (l.v117, 1_i64);
            let _ = ((l.v44.wrapping_add(1_i64)), 23_i64);
            let _ = ((l.v44.wrapping_add(2_i64)), l.v43);
            let _ = ((l.v44.wrapping_add(3_i64)), 23_i64);
            l.v45 = ((if ((l.v13 as i64) == 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v46 = (1_i64 as i8);
            l.v9 = (64_i64 as u64);
            return Some(if ((((l.v133.wrapping_add(0_i64)) as u8) as i64) == 6_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(164);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(176);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(200);
        }
        21 => {
            return Some(if ((((l.v143.wrapping_add(0_i64)) as u8) as i64) == 6_i64) { 22 } else { 193 });
        }
        22 => {
            let _ = qmemcpy(&[l.v135, (l.v143.wrapping_add(1_i64)), 24_i64]);
            let _ = sub_e97e70(&[0_i64, 0_i64]);
            l.v14 = ((l.v139.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v139.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 23 } else { 25 });
        }
        23 => {
            l.v49 = l.v140;
            l.v50 = ((l.v139.wrapping_add(1_i64)) as i128);
            l.v51 = (((l.v139.wrapping_add(2_i64)).wrapping_add(1_i64)) as i128);
            l.v52 = (((l.v139.wrapping_add(4_i64)).wrapping_add(1_i64)) as i128);
            l.v53 = l.v117;
            let _ = ((l.v117.wrapping_add(48_i64)), (l.v139.wrapping_add(6_i64)));
            let _ = ((l.v53.wrapping_add(33_i64)), (l.v52 as i64));
            let _ = ((l.v53.wrapping_add(17_i64)), (l.v51 as i64));
            let _ = ((l.v53.wrapping_add(1_i64)), (l.v50 as i64));
            let _ = (l.v53, (l.v14 as i64));
            let _ = ((l.v53.wrapping_add(64_i64)), l.v49);
            return Some(158);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = qmemcpy(&[l.v131, (l.v139.wrapping_add(1_i64)), 0_i64]);
            let _ = (l.v119, 0_i64);
            let _ = ((l.v119.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.v119.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v119);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_34ce70(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(102);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = qmemcpy(&[l.v120, l.v119, 24_i64]);
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(16_i64))]);
            l.v15 = (l.v131.wrapping_add(16_i64));
            return Some(if (((l.v131.wrapping_add(16_i64)) != -1_i64) && ({ let _ = ({ l.v16 = ((if (((l.v131.wrapping_add(16_i64)).wrapping_add(8_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v16 as i64) }); ({ let _ = ((((l.v131.wrapping_add(16_i64)).wrapping_add(8_i64)).wrapping_neg()).wrapping_neg()); ((l.v16 as i64) != 0_i64) }) })) { 29 } else { 33 });
        }
        29 => {
            let _ = free(&[0_i64]);
            l.v17 = (l.v131.wrapping_add(40_i64));
            return Some(if ((l.v131.wrapping_add(48_i64)) != 1_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(49);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(37);
        }
        33 => {
            l.v17 = (l.v131.wrapping_add(40_i64));
            return Some(if ((l.v131.wrapping_add(48_i64)) != 1_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(49);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if (((l.v17.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(114);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part1(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e97e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v18 = (l.v17.wrapping_add(4_i64));
            return Some(if (l.v18 == 0_i64) { 41 } else { 42 });
        }
        41 => {
            l.v18 = (l.v17.wrapping_add(3_i64));
            return Some(42);
        }
        42 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 43 } else { 47 });
        }
        43 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(49);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(48);
        }
        47 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            return Some(48);
        }
        48 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(49);
        }
        49 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(40_i64))]);
            return Some(51);
        }
        51 => {
            return Some(match (((l.v133.wrapping_add(0_i64)) as u8) as i64) {
                1_i64 => 53, /* unrecovered variant at 0xe95a80 */
                3_i64 => 55, /* unrecovered variant at 0xe95a80 */
                4_i64 => 57, /* unrecovered variant at 0xe95a80 */
                6_i64 => 60, /* unrecovered variant at 0xe95a80 */
                _ => 146, /* unrecovered default arm at 0xe95a80 */
            });
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v19 = l.v114;
            l.v19 = (((((l.v19 as i64) >> 8) << 8) | (((((((l.v133.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64) as u8) as i64)));
            l.v114 = l.v19;
            l.v20 = (-9223372036854775807_i64 as u64);
            return Some(131);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v21 = ((((l.v133.wrapping_add(1_i64)) as i32) as i64) as f64);
            return Some(58);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v21 = ((l.v133.wrapping_add(1_i64)) as f64);
            return Some(58);
        }
        58 => {
            l.v114 = (l.v21 as i64);
            l.v20 = (-9223372036854775808_i64 as u64);
            return Some(131);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = qmemcpy(&[l.v127, (l.v144.wrapping_add(1_i64)), 0_i64]);
            let _ = sub_e97e70(&[0_i64, 0_i64]);
            l.v22 = ((l.v141.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v141.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 61 } else { 100 });
        }
        61 => {
            l.v61 = l.v142;
            l.v62 = ((l.v141.wrapping_add(1_i64)) as i128);
            l.v63 = (((l.v141.wrapping_add(2_i64)).wrapping_add(1_i64)) as i128);
            l.v64 = (((l.v141.wrapping_add(4_i64)).wrapping_add(1_i64)) as i128);
            l.v65 = l.v117;
            let _ = ((l.v117.wrapping_add(48_i64)), (l.v141.wrapping_add(6_i64)));
            let _ = ((l.v65.wrapping_add(33_i64)), (l.v64 as i64));
            let _ = ((l.v65.wrapping_add(17_i64)), (l.v63 as i64));
            let _ = ((l.v65.wrapping_add(1_i64)), (l.v62 as i64));
            let _ = (l.v65, (l.v22 as i64));
            let _ = ((l.v65.wrapping_add(64_i64)), l.v61);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v66 = (l.v127.wrapping_add(0_i64));
            return Some(if ((l.v127.wrapping_add(0_i64)) != -1_i64) { 62 } else { 65 });
        }
        62 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[0_i64]);
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.v120.wrapping_add(0_i64)) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(67);
        }
        67 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v56 = (l.v135.wrapping_add(0_i64));
            return Some(if ((l.v135.wrapping_add(0_i64)) != -1_i64) { 68 } else { 72 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[0_i64]);
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(5_i64))]);
            return Some(75);
        }
        75 => {
            return Some(if ((((l.v124.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(77);
        }
        77 => {
            l.v67 = l.v129;
            return Some(if ((l.v9 as i64) != 0_i64) { 78 } else { 85 });
        }
        78 => {
            l.v68 = (l.v129.wrapping_add(32_i64));
            return Some(79);
        }
        79 => {
            return Some(if ((l.v68.wrapping_sub(4_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part2(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ce70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v68.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v68.wrapping_sub(1_i64)) > 0_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = free(&[0_i64]);
            return Some(83);
        }
        83 => {
            l.v68 = (l.v68 as i64).wrapping_add(6_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v9 as i64) != 0_i64) { 79 } else { 84 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(if (l.v128 != 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[0_i64]);
            return Some(87);
        }
        87 => {
            l.v69 = (l.v134.wrapping_add(1_i64));
            l.v70 = (l.v134.wrapping_add(2_i64));
            return Some(if ((l.v134.wrapping_add(2_i64)) != 0_i64) { 88 } else { 95 });
        }
        88 => {
            l.v71 = ((l.v134.wrapping_add(1_i64)).wrapping_add(32_i64));
            return Some(89);
        }
        89 => {
            return Some(if ((l.v71.wrapping_sub(4_i64)) != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v71.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(91);
        }
        91 => {
            return Some(if ((l.v71.wrapping_sub(1_i64)) > 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = free(&[0_i64]);
            return Some(93);
        }
        93 => {
            l.v71 = (l.v71 as i64).wrapping_add(6_i64);
            l.v70 = (l.v70 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v70 != 0_i64) { 89 } else { 94 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(if ((l.v134.wrapping_add(0_i64)) != 0_i64) { 96 } else { 98 });
        }
        96 => {
            l.v72 = l.v69;
            return Some(397);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return None;
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = qmemcpy(&[l.v131, (l.v141.wrapping_add(1_i64)), 0_i64]);
            let _ = (l.v119, 0_i64);
            let _ = ((l.v119.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.v119.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v119);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_34ce70(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) != 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(103);
        }
        103 => {
            l.v114 = (l.v119.wrapping_add(2_i64));
            l.v20 = (l.v119 as u64);
            l.v116 = (l.v119.wrapping_add(4_i64));
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(16_i64))]);
            l.v23 = (l.v131.wrapping_add(16_i64));
            return Some(if (((l.v131.wrapping_add(16_i64)) != -1_i64) && ({ let _ = ({ l.v16 = ((if (((l.v131.wrapping_add(16_i64)).wrapping_add(8_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v16 as i64) }); ({ let _ = ((((l.v131.wrapping_add(16_i64)).wrapping_add(8_i64)).wrapping_neg()).wrapping_neg()); ((l.v16 as i64) != 0_i64) }) })) { 104 } else { 108 });
        }
        104 => {
            let _ = free(&[0_i64]);
            l.v24 = (l.v131.wrapping_add(40_i64));
            return Some(if ((l.v131.wrapping_add(48_i64)) != 1_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(124);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(112);
        }
        108 => {
            l.v24 = (l.v131.wrapping_add(40_i64));
            return Some(if ((l.v131.wrapping_add(48_i64)) != 1_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(124);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (((l.v24.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(115);
        }
        115 => {
            l.v25 = (l.v24.wrapping_add(4_i64));
            return Some(if (l.v25 == 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v25 = (l.v24.wrapping_add(3_i64));
            return Some(117);
        }
        117 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 118 } else { 122 });
        }
        118 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(124);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part3(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(123);
        }
        122 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            return Some(123);
        }
        123 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(124);
        }
        124 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(40_i64))]);
            return Some(126);
        }
        126 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v27 = (l.v127.wrapping_add(0_i64));
            return Some(if ((l.v127.wrapping_add(0_i64)) != -1_i64) { 127 } else { 130 });
        }
        127 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = free(&[0_i64]);
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            let _ = qmemcpy(&[l.src, l.v120, 24_i64]);
            return Some(if ((l.v9 as i64) == l.v128) { 132 } else { 133 });
        }
        132 => {
            let _ = sub_1a3f20(&[0_i64]);
            l.v8 = l.v129;
            return Some(133);
        }
        133 => {
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as u64;
            let _ = qmemcpy(&[(l.v8.wrapping_add(l.v10)), l.src, 24_i64]);
            let _ = ((l.v8.wrapping_add((l.v10.wrapping_add(24_i64)))), (l.v20 as i64));
            let _ = ((l.v8.wrapping_add((l.v10.wrapping_add(32_i64)))), l.v114);
            let _ = ((l.v8.wrapping_add((l.v10.wrapping_add(40_i64)))), l.v116);
            l.v130 = ((l.v9 as i64) as u64);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v26 = (l.v135.wrapping_add(0_i64));
            return Some(if (((l.v135.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ l.v16 = ((if (((l.v135.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v16 as i64) }); ({ let _ = ((((l.v135.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg()); (!((l.v16 as i64) != 0_i64)) }) })) { 134 } else { 140 });
        }
        134 => {
            return Some(if ((((l.v133.wrapping_add(0_i64)) as u8) as i64) == 6_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(144);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(144);
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = free(&[0_i64]);
            return Some(if ((((l.v133.wrapping_add(0_i64)) as u8) as i64) != 6_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(138);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v10 = (l.v10 as i64).wrapping_add(48_i64);
            return Some(8);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = (l.v131, l.v120);
            let _ = ((l.v131.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v60 = (l.src.wrapping_add(2_i64));
            return Some(if ((l.src.wrapping_add(2_i64)) < 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(148);
        }
        148 => {
            l.v32 = (l.src.wrapping_add(0_i64));
            l.v73 = (l.src.wrapping_add(1_i64));
            return Some(if ((l.src.wrapping_add(2_i64)) == 0_i64) { 149 } else { 151 });
        }
        149 => {
            l.v75 = 1_i64;
            return Some(153);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v74 = sub_308640(&[(0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(if (l.v74 != 0_i64) { 152 } else { 188 });
        }
        152 => {
            l.v75 = l.v74;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(153);
        }
        153 => {
            return Some(if (l.v32 != 0_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = free(&[0_i64]);
            return Some(155);
        }
        155 => {
            l.v81 = l.v117;
            let _ = (l.v117, 1_i64);
            let _ = ((l.v81.wrapping_add(1_i64)), l.v60);
            let _ = ((l.v81.wrapping_add(2_i64)), l.v75);
            let _ = ((l.v81.wrapping_add(3_i64)), l.v60);
            return Some(if ((l.v120.wrapping_add(0_i64)) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v54 = (l.v135.wrapping_add(0_i64));
            return Some(if ((l.v135.wrapping_add(0_i64)) != -1_i64) { 159 } else { 162 });
        }
        159 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part4(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[0_i64]);
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v45 = (1_i64 != 0_i64);
            l.v46 = (0_i64 as i8);
            return Some(if ((((l.v133.wrapping_add(0_i64)) as u8) as i64) == 6_i64) { 163 } else { 175 });
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            l.v55 = (l.v133.wrapping_add(1_i64));
            return Some(if (((l.v133.wrapping_add(1_i64)) != -1_i64) && ({ let _ = ({ l.v16 = ((if (((l.v133.wrapping_add(1_i64)).wrapping_add(1_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v16 as i64) }); ({ let _ = ((((l.v133.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg()); ((l.v16 as i64) != 0_i64) }) })) { 165 } else { 169 });
        }
        165 => {
            let _ = free(&[0_i64]);
            return Some(if ((l.v45 as i64) != 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(178);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(173);
        }
        169 => {
            return Some(if ((l.v45 as i64) != 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(178);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(186);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((l.v45 as i64) != 0_i64) { 177 } else { 185 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if ((l.v46 as i64) != 0_i64) { 179 } else { 183 });
        }
        179 => {
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            l.v56 = (l.v136.wrapping_add(1_i64));
            return Some(if ((l.v136.wrapping_add(1_i64)) != -1_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(69);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(73);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(73);
        }
        187 => {
            return Some(188);
        }
        188 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(190);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(192);
        }
        192 => {
            let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
            return Some(193);
        }
        193 => {
            l.v47 = malloc(&[0_i64]);
            return Some(if (l.v47 != 0_i64) { 194 } else { 199 });
        }
        194 => {
            let _ = qmemcpy(&[l.v47, ("state keys must be strings".as_ptr() as i64), 26_i64]);
            l.v48 = l.v117;
            let _ = (l.v117, 1_i64);
            let _ = ((l.v48.wrapping_add(1_i64)), 26_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), l.v47);
            let _ = ((l.v48.wrapping_add(3_i64)), 26_i64);
            l.v46 = (1_i64 as i8);
            l.v45 = (0_i64 != 0_i64);
            return Some(if ((((l.v133.wrapping_add(0_i64)) as u8) as i64) == 6_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(164);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(176);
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

// split-helper 6/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part5(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7dcb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(201);
        }
        201 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            return Some(8);
        }
        204 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 205 } else { 206 });
        }
        205 => {
            l.v12 = (sub_13ccd50(&[(0_i64.wrapping_add(5_i64))]) as f64);
            return Some(206);
        }
        206 => {
            l.v32 = 0_i64;
            l.v33 = l.v115;
            return Some(if ((((l.v124.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(208);
        }
        208 => {
            l.v34 = l.v115;
            return Some(if ((l.v115 == -1_i64) || (l.v34 == 0_i64)) { 209 } else { 211 });
        }
        209 => {
            return Some(226);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v35 = (l.v34.wrapping_add(1_i64));
            let _ = (l.v34, l.v35);
            return Some(if (l.v35 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(248);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = ((l.v124.wrapping_add(0_i64)), l.v34);
            let _ = ((((l.v124.wrapping_add(1_i64)) as u8) as i64), 0_i64);
            let _ = sub_e7dcb0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 215 } else { 220 });
        }
        215 => {
            let _ = sub_e71e80(&[0_i64]);
            l.v38 = 0_i64;
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v16 as i64) != 0_i64)) { 216 } else { 218 });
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
            l.v38 = (l.src.wrapping_add(1_i64));
            l.v12 = ((l.src.wrapping_add(2_i64)) as f64);
            let _ = (l.v127, (l.src.wrapping_add(2_i64)));
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v12 = (sub_13ccd50(&[0_i64]) as f64);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(if (l.v38 == 0_i64) { 225 } else { 228 });
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v132 = 8_i64;
            l.v11 = (((((l.v11 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v118 = 0_i64;
            return Some(324);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = ((l.v119.wrapping_add(2_i64)), l.v127);
            let _ = (l.v119, l.v38);
            l.v39 = l.v33;
            return Some(if (l.v39 != -1_i64) { 229 } else { 233 });
        }
        229 => {
            l.v16 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(248);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v40 = ((l.v115.wrapping_add(4_i64)) as i32);
            l.v41 = (l.v115.wrapping_add(1_i64));
            return Some(if (l.v41 != 0_i64) { 234 } else { 243 });
        }
        234 => {
            return Some(if (l.v41 == (0_i64.wrapping_add(1_i64))) { 235 } else { 238 });
        }
        235 => {
            l.v42 = malloc(&[0_i64]);
            return Some(if (l.v42 == 0_i64) { 236 } else { 237 });
        }
        236 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(237);
        }
        237 => {
            l.v11 = l.v42;
            let _ = ((l.v42.wrapping_add(1_i64)), 1_i64);
            l.v41 = (l.v42.wrapping_add(2_i64));
            let _ = ((l.v115.wrapping_add(1_i64)), l.v41);
            let _ = (l.v11, 2_i64);
            return Some(242);
        }
        238 => {
            l.v16 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(248);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part6(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            let _ = ((l.v136.wrapping_add(0_i64)), l.v39);
            let _ = ((l.v136.wrapping_add(1_i64)), l.v41);
            let _ = ((((l.v136.wrapping_add(2_i64)) as u32) as i64), (l.v40 as i64));
            return Some(if ((l.v38 == -1_i64) || (l.v38 == 0_i64)) { 244 } else { 246 });
        }
        244 => {
            return Some(201);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v76 = (l.v38.wrapping_add(1_i64));
            let _ = (l.v38, l.v76);
            return Some(if (l.v76 == 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = BUG(&[]);
            return Some(249);
        }
        249 => {
            return Some(if (((l.v38.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(251);
        }
        251 => {
            let _ = ((l.v120.wrapping_add(0_i64)), l.v38);
            l.v77 = (l.v38.wrapping_add(3_i64));
            l.v78 = (sub_1e47030(&[0_i64]) as u32);
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) == 0_i64) { 252 } else { 264 });
        }
        252 => {
            let _ = ((((l.v124.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 253 } else { 254 });
        }
        253 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(254);
        }
        254 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v39 != -1_i64) { 255 } else { 258 });
        }
        255 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 256 } else { 257 });
        }
        256 => {
            let _ = free(&[0_i64]);
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = sub_e71e80(&[0_i64]);
            l.v82 = (-1_i64 as i8);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v16 as i64) != 0_i64)) { 260 } else { 262 });
        }
        260 => {
            return Some(283);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(281);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v79 = (l.v38.wrapping_add(2_i64));
            return Some(if ((l.v79.wrapping_add(464_i64)) != l.v38) { 265 } else { 266 });
        }
        265 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(266);
        }
        266 => {
            let _ = sub_1e48f20(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v79.wrapping_add(552_i64))]); 0_i64 }), (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64))]);
            let _ = qmemcpy(&[(l.v131.wrapping_add(7_i64)), l.v136, 24_i64]);
            let _ = ((((l.v124.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            let _ = qmemcpy(&[(l.v124.wrapping_add(1_i64)), l.v131, 31_i64]);
            let _ = sub_13d1770(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 267 } else { 273 });
        }
        267 => {
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | (((l.v78 as i64) as u32) as i64)));
            let _ = sub_1e48040(&[0_i64, 0_i64]);
            l.v32 = 0_i64;
            let _ = sub_13d0f20(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            l.v80 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 268 } else { 269 });
        }
        268 => {
            let _ = ((l.v124.wrapping_add(5_i64)), (l.src.wrapping_add(5_i64)));
            let _ = ((l.v124.wrapping_add(3_i64)), (l.src.wrapping_add(3_i64)));
            let _ = ((l.v124.wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            return Some(270);
        }
        269 => {
            l.v126 = l.v123;
            l.v125 = ((l.v122 as i64) as i128);
            let _ = ((l.v124.wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            let _ = (((l.v124.wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = ((l.v124.wrapping_add(4_i64)), (l.src.wrapping_add(4_i64)));
            return Some(270);
        }
        270 => {
            let _ = ((((l.v124.wrapping_add(0_i64)) as u8) as i64), (l.src.wrapping_add(0_i64)));
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 271 } else { 272 });
        }
        271 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(272);
        }
        272 => {
            return Some(276);
        }
        273 => {
            l.v126 = l.v123;
            l.v125 = ((l.v122 as i64) as i128);
            let _ = qmemcpy(&[l.v124, l.src, 0_i64]);
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v32 = 0_i64;
            return Some(if ((l.v16 as i64) != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(275);
        }
        275 => {
            l.v80 = ((l.v124.wrapping_add(0_i64)) as i8);
            return Some(276);
        }
        276 => {
            return Some(if ((l.v80 as i64) != -1_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(259);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v82 = ((l.v124.wrapping_add(1_i64)) as i8);
            let _ = qmemcpy(&[l.v133, ((l.v124.wrapping_add(1_i64)).wrapping_add(1_i64)), 39_i64]);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part7(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e97260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            let _ = free(&[0_i64]);
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(if ((l.v82 as i64) == -1_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(226);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = qmemcpy(&[(l.v131.wrapping_add(1_i64)), l.v133, 39_i64]);
            let _ = ((l.v131.wrapping_add(0_i64)), (l.v82 as i64));
            return Some(if ((l.v82 as i64) != 7_i64) { 287 } else { 289 });
        }
        287 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(226);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = qmemcpy(&[l.v120, (l.v133.wrapping_add(7_i64)), 24_i64]);
            l.v85 = (l.v133.wrapping_add(7_i64));
            return Some(if (((l.v133.wrapping_add(7_i64)) == -1_i64) || ({ let _ = ({ l.v11 = (l.v133.wrapping_add(7_i64)); (l.v11 as i64) }); ((l.v133.wrapping_add(7_i64)) == 0_i64) })) { 290 } else { 291 });
        }
        290 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(291);
        }
        291 => {
            l.v86 = (l.v11.wrapping_add(1_i64));
            let _ = ((l.v133.wrapping_add(7_i64)), l.v86);
            return Some(if (l.v86 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(248);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if (((l.v85.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 295 } else { 296 });
        }
        295 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(296);
        }
        296 => {
            let _ = ((l.v124.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v124.wrapping_add(2_i64)), l.v85);
            let _ = ((l.v124.wrapping_add(3_i64)), l.v120);
            let _ = ((l.v124.wrapping_add(4_i64)), 1_i64);
            let _ = sub_e97260(&[0_i64, 0_i64]);
            return Some(if (l.v119 == -1_i64) { 297 } else { 300 });
        }
        297 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v103 = 0_i64;
            return Some(if ((l.v16 as i64) != 0_i64) { 298 } else { 299 });
        }
        298 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(2_i64))]);
            return Some(299);
        }
        299 => {
            l.v89 = 0_i64;
            l.v118 = 0_i64;
            return Some(315);
        }
        300 => {
            l.v87 = malloc(&[0_i64]);
            return Some(if (l.v87 == 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(191);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v88 = l.v87;
            let _ = qmemcpy(&[l.v87, l.v119, 24_i64]);
            let _ = ((l.v127.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v127.wrapping_add(1_i64)), l.v87);
            let _ = ((l.v127.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = qmemcpy(&[l.src, l.v124, 40_i64]);
            l.v89 = 1_i64;
            l.i = 0_i64;
            return Some(304);
        }
        304 => {
            return Some(if true { 305 } else { 312 });
        }
        305 => {
            let _ = sub_e97260(&[0_i64, 0_i64]);
            return Some(if ((l.v136.wrapping_add(0_i64)) == -1_i64) { 307 } else { 309 });
        }
        306 => {
            l.i = (l.i as i64).wrapping_add(24_i64);
            return Some(304);
        }
        307 => {
            return Some(312);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(if (l.v89 == (l.v127.wrapping_add(0_i64))) { 310 } else { 311 });
        }
        310 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v88 = (l.v127.wrapping_add(1_i64));
            return Some(311);
        }
        311 => {
            let _ = qmemcpy(&[(l.v88.wrapping_add((l.i.wrapping_add(24_i64)))), l.v136, 24_i64]);
            let _ = ((l.v127.wrapping_add(2_i64)), 0_i64);
            return Some(304);
        }
        312 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 313 } else { 314 });
        }
        313 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(2_i64))]);
            return Some(314);
        }
        314 => {
            l.v118 = (l.v127.wrapping_add(0_i64));
            l.v103 = (l.v127.wrapping_add(1_i64));
            return Some(315);
        }
        315 => {
            l.v132 = l.v103;
            let _ = sub_13cdfd0(&[0_i64]);
            l.v104 = (l.v120.wrapping_add(0_i64));
            return Some(if ((l.v120.wrapping_add(0_i64)) != -1_i64) { 316 } else { 319 });
        }
        316 => {
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 317 } else { 318 });
        }
        317 => {
            let _ = free(&[0_i64]);
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v11 = (((((l.v11 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v9 = ((l.v130 as i64) as u64);
            return Some(if (l.v118 == -1_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part8(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7b1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e67120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e97d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v118 = 0_i64;
            l.v132 = 8_i64;
            return Some(324);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if (l.v89 == 0_i64) { 323 } else { 326 });
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v89 = 0_i64;
            return Some(350);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v114 = l.v129;
            return Some(if ((l.v130 as i64) != 0_i64) { 327 } else { 385 });
        }
        327 => {
            l.v138 = (l.v132.wrapping_add((24_i64.wrapping_mul(l.v89))));
            l.v116 = l.v132;
            l.v115 = l.v89;
            return Some(328);
        }
        328 => {
            return Some(if ((l.v9 as i64) != 0_i64) { 329 } else { 346 });
        }
        329 => {
            l.v105 = (48_i64.wrapping_mul((l.v9 as i64)));
            l.v106 = ((l.v116.wrapping_add(16_i64)) as u64);
            l.v107 = 0_i64;
            l.v32 = 0_i64;
            return Some(330);
        }
        330 => {
            return Some(if true { 331 } else { 340 });
        }
        331 => {
            return Some(if ((l.v114.wrapping_add((l.v107.wrapping_add(16_i64)))) == (l.v106 as i64)) { 332 } else { 336 });
        }
        332 => {
            l.v108 = l.v105;
            l.v109 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v114.wrapping_add((l.v107.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v116.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v105 = l.v108;
            l.v89 = l.v115;
            return Some(if ((l.v109 as i64) == 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(340);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v32 = (l.v32.wrapping_add(1_i64));
            l.v107 = (l.v107 as i64).wrapping_add(48_i64);
            return Some(if (l.v105 == l.v107) { 337 } else { 339 });
        }
        337 => {
            return Some(348);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(330);
        }
        340 => {
            l.v110 = (l.v114.wrapping_add((48_i64.wrapping_mul(l.v32))));
            l.v111 = l.v110;
            l.v112 = (l.v110.wrapping_add(1_i64));
            l.v137 = (l.v110.wrapping_add(2_i64));
            let _ = qmemcpy(&[l.src, (l.v110.wrapping_add(3_i64)), 24_i64]);
            let _ = memmove(&[0_i64, (0_i64.wrapping_add(6_i64)), (0_i64.wrapping_mul(((l.v9 as i64).wrapping_add((!l.v32)))))]);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as u64;
            return Some(if (l.v111 == -1_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(192);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = qmemcpy(&[l.v124, l.src, 24_i64]);
            let _ = sub_a7b1f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v111 != 0_i64) { 344 } else { 345 });
        }
        344 => {
            let _ = free(&[0_i64]);
            return Some(345);
        }
        345 => {
            return Some(347);
        }
        346 => {
            l.v9 = (0_i64 as u64);
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v116 = (l.v116 as i64).wrapping_add(24_i64);
            return Some(if (l.v116 != l.v138) { 328 } else { 349 });
        }
        349 => {
            l.v130 = ((l.v9 as i64) as u64);
            l.v11 = (((((l.v11 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(350);
        }
        350 => {
            l.v116 = (((((l.v116 as i64) >> 32) << 32) | ((l.v11 as u32) as i64)));
            l.v91 = l.v129;
            l.v114 = l.v129;
            return Some(if ((l.v9 as i64) >= 2_i64) { 351 } else { 355 });
        }
        351 => {
            return Some(if ((l.v9 as i64) >= 21_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = sub_e67120(&[0_i64, 0_i64, 0_i64]);
            return Some(354);
        }
        353 => {
            let _ = sub_e97d20(&[0_i64, 0_i64, 0_i64]);
            return Some(354);
        }
        354 => {
            l.v115 = l.v128;
            l.v92 = (l.v91.wrapping_add((48_i64.wrapping_mul((l.v9 as i64)))));
            return Some(373);
        }
        355 => {
            l.v115 = l.v128;
            l.v92 = (l.v129.wrapping_add((48_i64.wrapping_mul((l.v9 as i64)))));
            return Some(if ((l.v9 as i64) == 0_i64) { 356 } else { 372 });
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(if (l.v92 == l.v91) { 358 } else { 360 });
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v99 = (l.v116 as i8);
            return Some(367);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xe95a80 | source=crates/kr-script/src/luau_vm.rs:1473 | blocks=360..399
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e95a80_part9(l: &mut LocalsE95A80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7b1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v97 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v92.wrapping_sub(l.v91)).wrapping_div(_d) } }) as u64);
            l.v98 = (l.v91.wrapping_add(32_i64));
            l.v99 = (l.v116 as i8);
            return Some(361);
        }
        361 => {
            return Some(if ((l.v98.wrapping_sub(4_i64)) != 0_i64) { 362 } else { 363 });
        }
        362 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v98.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(363);
        }
        363 => {
            return Some(if ((l.v98.wrapping_sub(1_i64)) > 0_i64) { 364 } else { 365 });
        }
        364 => {
            let _ = free(&[0_i64]);
            return Some(365);
        }
        365 => {
            l.v98 = (l.v98 as i64).wrapping_add(6_i64);
            l.v97 = (l.v97 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v97 as i64) != 0_i64) { 361 } else { 366 });
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v100 = l.v117;
            l.v101 = l.v132;
            return Some(if (l.v115 != 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(387);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(389);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v91 = (l.v114.wrapping_add(48_i64));
            return Some(374);
        }
        374 => {
            return Some(if true { 375 } else { 384 });
        }
        375 => {
            l.v93 = (l.v91.wrapping_sub(6_i64));
            return Some(if (l.v93 == -1_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(357);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v94 = (l.v91.wrapping_sub(48_i64));
            l.v95 = (l.v91.wrapping_sub(5_i64));
            l.v96 = (l.v91.wrapping_sub(4_i64));
            let _ = qmemcpy(&[l.src, (l.v91.wrapping_sub(24_i64)), 24_i64]);
            let _ = sub_a7b1f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v93 != 0_i64) { 379 } else { 380 });
        }
        379 => {
            let _ = free(&[0_i64]);
            return Some(380);
        }
        380 => {
            l.v91 = (l.v91 as i64).wrapping_add(48_i64);
            return Some(if ((l.v94.wrapping_add(48_i64)) == l.v92) { 381 } else { 383 });
        }
        381 => {
            return Some(359);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(374);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v99 = (0_i64 as i8);
            l.v100 = l.v117;
            l.v101 = l.v132;
            return Some(if (l.v128 != 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(387);
        }
        387 => {
            let _ = free(&[0_i64]);
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            let _ = qmemcpy(&[(l.v100.wrapping_add(8_i64)), l.v134, 24_i64]);
            let _ = (l.v100, -1_i64);
            return Some(if ((l.v99 as i64) == 0_i64) { 390 } else { 395 });
        }
        390 => {
            l.v102 = (l.v101.wrapping_add(1_i64));
            return Some(391);
        }
        391 => {
            return Some(if ((l.v102.wrapping_sub(1_i64)) != 0_i64) { 392 } else { 393 });
        }
        392 => {
            let _ = free(&[0_i64]);
            return Some(393);
        }
        393 => {
            l.v102 = (l.v102 as i64).wrapping_add(3_i64);
            l.v89 = (l.v89 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v89 != 0_i64) { 391 } else { 394 });
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(if (l.v118 != 0_i64) { 396 } else { 398 });
        }
        396 => {
            l.v72 = l.v101;
            return Some(397);
        }
        397 => {
            let _ = free(&[0_i64]);
            return Some(398);
        }
        398 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe95a80 | size=6101B | source=crates/kr-script/src/luau_vm.rs:1473
// attributed_module=kr_script::luau_vm | attr_crate=kr-script | attr_source=crates/kr-script/src/luau_vm.rs:1473 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e95a80(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut l = LocalsE95A80 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0.0_f64,
        v120: 0_i64,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i8,
        v130: 0_u64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i8,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v15: 0_i64,
        v16: false,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0.0_f64,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: false,
        v46: 0_i8,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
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
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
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
        v78: 0_u32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i8,
        v81: 0_i64,
        v82: 0_i8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e95a80_part0(&mut l, _pc),
            1 => sub_e95a80_part1(&mut l, _pc),
            2 => sub_e95a80_part2(&mut l, _pc),
            3 => sub_e95a80_part3(&mut l, _pc),
            4 => sub_e95a80_part4(&mut l, _pc),
            5 => sub_e95a80_part5(&mut l, _pc),
            6 => sub_e95a80_part6(&mut l, _pc),
            7 => sub_e95a80_part7(&mut l, _pc),
            8 => sub_e95a80_part8(&mut l, _pc),
            9 => sub_e95a80_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=877 | chunks=22
#[allow(dead_code)]
struct LocalsE98F50 {
    a1: i64,
    a2: u64,
    a3: u64,
    a4: u64,
    a5: i64,
    p_src: i64,
    ptr: i64,
    v10: u64,
    v100: i64,
    v101: i8,
    v102: u8,
    v103: u8,
    v104: i64,
    v105: i64,
    v106: i128,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: bool,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: u64,
    v118: u64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: u64,
    v123: i64,
    v124: i64,
    v125: u64,
    v126: i64,
    v127: i64,
    v128: u64,
    v129: u64,
    v13: i64,
    v130: u64,
    v131: u64,
    v132: i64,
    v133: i64,
    v134: u64,
    v135: f64,
    v136: u64,
    v137: i64,
    v138: u64,
    v139: u64,
    v14: i32,
    v140: u64,
    v141: u64,
    v142: i64,
    v143: u64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: u128,
    v148: i64,
    v149: i64,
    v15: u8,
    v150: i64,
    v151: u64,
    v152: u64,
    v153: u128,
    v154: u64,
    v155: i64,
    v156: u64,
    v157: u128,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: u128,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: u32,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: u128,
    v174: u64,
    v175: u64,
    v176: i64,
    v177: u64,
    v178: u128,
    v179: u64,
    v18: i64,
    v180: u64,
    v181: u64,
    v182: u64,
    v183: u64,
    v184: u64,
    v185: i64,
    v186: i64,
    v187: i8,
    v188: u64,
    v189: u64,
    v19: i64,
    v190: u64,
    v191: u64,
    v192: bool,
    v193: bool,
    v194: u64,
    v195: u64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i32,
    v201: f64,
    v202: u64,
    v203: i64,
    v204: i64,
    v205: u64,
    v206: u64,
    v207: i64,
    v208: u64,
    v209: u64,
    v21: i64,
    v210: u64,
    v211: u64,
    v212: u64,
    v213: u64,
    v214: i64,
    v215: i64,
    v216: u64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: u32,
    v220: u64,
    v221: u64,
    v222: i64,
    v223: u64,
    v224: u64,
    v225: u64,
    v226: u64,
    v227: u64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: u64,
    v234: i64,
    v235: i64,
    v236: i128,
    v237: i128,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i128,
    v246: i128,
    v247: i64,
    v248: u64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: u64,
    v253: u64,
    v254: i8,
    v255: i8,
    v256: u64,
    v257: f64,
    v258: u8,
    v259: u8,
    v26: i64,
    v260: i32,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: u32,
    v265: i8,
    v266: i8,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: u64,
    v273: u64,
    v274: u64,
    v275: u128,
    v277: i128,
    v278: i64,
    v28: i64,
    v280: f64,
    v281: i64,
    v282: i64,
    v283: i32,
    v284: u64,
    v285: u64,
    v286: i64,
    v287: u64,
    v288: u64,
    v289: u64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v294: i128,
    v295: i64,
    v297: i64,
    v298: i32,
    v299: i16,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: i64,
    v305: i128,
    v306: u64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: u32,
    v311: u64,
    v312: i64,
    v313: i128,
    v314: i32,
    v315: u64,
    v316: u64,
    v317: u64,
    v318: i64,
    v319: u64,
    v32: i32,
    v33: i64,
    v34: i64,
    v35: i32,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: u8,
    v40: u8,
    v41: u64,
    v42: u8,
    v43: u64,
    v44: u64,
    v45: u8,
    v46: i8,
    v47: u8,
    v48: i64,
    v49: i128,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: u64,
    v6: u64,
    v60: u64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: i32,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: u64,
    v70: bool,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: i32,
    v75: i32,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: f64,
    v8: i64,
    v80: i128,
    v81: i64,
    v82: u8,
    v83: i64,
    v84: u64,
    v85: u32,
    v86: i64,
    v87: i64,
    v88: i32,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: u8,
    v94: u8,
    v95: u64,
    v96: u8,
    v97: u64,
    v98: i64,
    v99: i64,
}

// split-helper 1/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part0(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // __m256i v276;
            // __m256i src;
            // __m256i v303;
            // __m256i v304;
            return Some(if (((l.a2 as i64).wrapping_add(3104_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, 4_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v6 = ((l.a2 as i64) as u64);
            l.v7 = (l.a5 as u64);
            l.v292 = (l.a5.wrapping_add(40_i64));
            l.v8 = ((l.v7 as i64).wrapping_sub(2_i64));
            return Some(if ((l.v7 as i64) < 2_i64) { 4 } else { 5 });
        }
        4 => {
            l.v8 = 9_i64;
            return Some(5);
        }
        5 => {
            l.v9 = (l.v8 as u64);
            return Some(match l.v8 {
                0_i64 => 7, /* unrecovered variant at 0xe98f50 */
                1_i64 => 8, /* unrecovered variant at 0xe98f50 */
                2_i64 => 9, /* unrecovered variant at 0xe98f50 */
                3_i64 => 10, /* unrecovered variant at 0xe98f50 */
                4_i64 => 11, /* unrecovered variant at 0xe98f50 */
                5_i64 => 12, /* unrecovered variant at 0xe98f50 */
                6_i64 => 13, /* unrecovered variant at 0xe98f50 */
                7_i64 => 14, /* unrecovered variant at 0xe98f50 */
                8_i64 => 16, /* unrecovered variant at 0xe98f50 */
                9_i64 => 17, /* unrecovered variant at 0xe98f50 */
                10_i64 => 19, /* unrecovered variant at 0xe98f50 */
                11_i64 => 21, /* unrecovered variant at 0xe98f50 */
                12_i64 => 23, /* unrecovered variant at 0xe98f50 */
                13_i64 => 25, /* unrecovered variant at 0xe98f50 */
                14_i64 => 27, /* unrecovered variant at 0xe98f50 */
                15_i64 => 29, /* unrecovered variant at 0xe98f50 */
                16_i64 => 31, /* unrecovered variant at 0xe98f50 */
                17_i64 => 33, /* unrecovered variant at 0xe98f50 */
                18_i64 => 42, /* unrecovered variant at 0xe98f50 */
                19_i64 => 44, /* unrecovered variant at 0xe98f50 */
                20_i64 => 46, /* unrecovered variant at 0xe98f50 */
                21_i64 => 48, /* unrecovered variant at 0xe98f50 */
                22_i64 => 50, /* unrecovered variant at 0xe98f50 */
                23_i64 => 52, /* unrecovered variant at 0xe98f50 */
                24_i64 => 54, /* unrecovered variant at 0xe98f50 */
                25_i64 => 56, /* unrecovered variant at 0xe98f50 */
                26_i64 => 58, /* unrecovered variant at 0xe98f50 */
                27_i64 => 60, /* unrecovered variant at 0xe98f50 */
                28_i64 => 62, /* unrecovered variant at 0xe98f50 */
                29_i64 => 64, /* unrecovered variant at 0xe98f50 */
                30_i64 => 66, /* unrecovered variant at 0xe98f50 */
                31_i64 => 68, /* unrecovered variant at 0xe98f50 */
                32_i64 => 70, /* unrecovered variant at 0xe98f50 */
                33_i64 => 72, /* unrecovered variant at 0xe98f50 */
                34_i64 => 74, /* unrecovered variant at 0xe98f50 */
                35_i64 => 76, /* unrecovered variant at 0xe98f50 */
                36_i64 => 78, /* unrecovered variant at 0xe98f50 */
                37_i64 => 80, /* unrecovered variant at 0xe98f50 */
                _ => 876, /* unrecovered default arm at 0xe98f50 */
            });
        }
        6 => {
            return Some(7);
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
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(81);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v9 = (8_i64 as u64);
            return Some(81);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v9 = (9_i64 as u64);
            return Some(81);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v9 = (10_i64 as u64);
            return Some(81);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v9 = (11_i64 as u64);
            return Some(81);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v9 = (12_i64 as u64);
            return Some(81);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v9 = (13_i64 as u64);
            return Some(81);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v9 = (14_i64 as u64);
            return Some(81);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v46 = (15_i64 as i8);
            return Some(34);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v46 = (18_i64 as i8);
            return Some(34);
        }
        34 => {
            l.v47 = ((l.v292.wrapping_add((l.v46 as i64))) as u8);
            l.v10 = (((l.a2 as i64).wrapping_add(56_i64)) as u64);
            l.v9 = (33_i64 as u64);
            return Some(if ((l.v47 as i64) == 33_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(89);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v9 = ((l.v47 as i64) as u64);
            return Some(if ((l.v47 as i64) > 40_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(84);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part1(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(82);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v9 = (21_i64 as u64);
            return Some(81);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v9 = (22_i64 as u64);
            return Some(81);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v9 = (23_i64 as u64);
            return Some(81);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v9 = (24_i64 as u64);
            return Some(81);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v9 = (25_i64 as u64);
            return Some(81);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v9 = (26_i64 as u64);
            return Some(81);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v9 = (27_i64 as u64);
            return Some(81);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v9 = (28_i64 as u64);
            return Some(81);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v9 = (29_i64 as u64);
            return Some(81);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v9 = (30_i64 as u64);
            return Some(81);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v9 = (31_i64 as u64);
            return Some(81);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v9 = (32_i64 as u64);
            return Some(81);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v10 = (((l.a2 as i64).wrapping_add(56_i64)) as u64);
            l.v9 = (33_i64 as u64);
            return Some(89);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v9 = (34_i64 as u64);
            return Some(81);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v9 = (35_i64 as u64);
            return Some(81);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v9 = (36_i64 as u64);
            return Some(81);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v9 = (37_i64 as u64);
            return Some(81);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v9 = (38_i64 as u64);
            return Some(81);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v9 = (39_i64 as u64);
            return Some(81);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part2(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v9 = (40_i64 as u64);
            return Some(81);
        }
        81 => {
            l.v10 = (((l.a2 as i64).wrapping_add(56_i64)) as u64);
            return Some(82);
        }
        82 => {
            return Some(if (((l.a2 as i64).wrapping_add(((24_i64.wrapping_mul((l.v9 as i64))).wrapping_add(176_i64)))) == 0_i64) { 83 } else { 88 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v48 = ((l.v10 as i64).wrapping_add(1280_i64));
            return Some(if (((l.v9 as i64) >= (l.v48.wrapping_add(16_i64))) || (((l.v48.wrapping_add(8_i64)).wrapping_add((4_i64.wrapping_mul((l.v9 as i64))))) <= 0_i64)) { 85 } else { 87 });
        }
        85 => {
            let _ = (l.a1, -1_i64);
            return None;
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
            l.v11 = ((if (((l.a2 as i64).wrapping_add(3106_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v319 = ((l.v9 as i64) as u64);
            l.v282 = (l.a4 as i64);
            l.v288 = ((l.a3 as i64) as u64);
            return Some(if (!((l.v11 as i64) != 0_i64)) { 90 } else { 271 });
        }
        90 => {
            l.v12 = l.a1;
            l.v13 = sub_18308d0(&[0_i64]);
            l.a1 = l.v12;
            l.v318 = l.v13;
            return Some(if ((l.v7 as i64) != 32_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(275);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v267 = l.v8;
            l.v16 = ((l.v10 as i64) as u64);
            l.v17 = ((l.a5.wrapping_add(32_i64)) as u32);
            l.v18 = (l.a5.wrapping_add(16_i64));
            l.v19 = (l.a5.wrapping_add(24_i64));
            l.v20 = (l.v16 as i64);
            l.v21 = ((l.v16 as i64).wrapping_add(96_i64));
            return Some(if (l.v21 != -1_i64) { 95 } else { 105 });
        }
        95 => {
            return Some(if (l.v21 == 0_i64) { 96 } else { 101 });
        }
        96 => {
            let _ = (0_i64, -1_i64);
            l.v8 = l.v267;
            return Some(if ((l.v14 as i64) == -1_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(680);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(676);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(666);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v22 = (((l.v16 as i64).wrapping_add(112_i64)) as u32);
            l.v23 = ((l.v16 as i64).wrapping_add(104_i64));
            l.v281 = l.a1;
            l.v283 = ((l.v14 as i64) as i32);
            l.v270 = l.v19;
            return Some(if (l.v23 != 0_i64) { 106 } else { 116 });
        }
        106 => {
            return Some(if (l.v23 == (0_i64.wrapping_add(1_i64))) { 107 } else { 111 });
        }
        107 => {
            l.v24 = malloc(&[0_i64]);
            return Some(if (l.v24 == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(663);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v25 = l.v24;
            let _ = ((l.v24.wrapping_add(1_i64)), 1_i64);
            l.v23 = (l.v24.wrapping_add(2_i64));
            let _ = ((l.v20.wrapping_add(13_i64)), l.v23);
            let _ = (l.v25, 2_i64);
            return Some(115);
        }
        111 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(666);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v308 = l.v21;
            l.v309 = l.v23;
            l.v310 = ((l.v22 as i64) as u32);
            l.ptr = (l.v20.wrapping_add(160_i64));
            return Some(if (sub_e8b750(&[(0_i64.wrapping_add(120_i64)), 0_i64]) == 0_i64) { 117 } else { 125 });
        }
        117 => {
            let _ = (0_i64, -1_i64);
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v21 == -1_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(241);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part3(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e82440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9b570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9b970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v11 as i64) != 0_i64)) { 121 } else { 123 });
        }
        121 => {
            return Some(241);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(244);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if ((l.v21 == -1_i64) || (l.v21 == 0_i64)) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(127);
        }
        127 => {
            l.v29 = (l.v21.wrapping_add(1_i64));
            let _ = (l.v21, l.v29);
            return Some(if (l.v29 == 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(666);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v302 = l.v18;
            return Some(if (((l.v21.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(132);
        }
        132 => {
            let _ = ((l.v312.wrapping_add(0_i64)), l.v21);
            l.v30 = (l.v21.wrapping_add(3_i64));
            l.v260 = (sub_1e47030(&[0_i64]) as i32);
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 133 } else { 141 });
        }
        133 => {
            l.v31 = (l.v21.wrapping_add(2_i64));
            return Some(if ((l.v31.wrapping_add(464_i64)) != l.v21) { 134 } else { 135 });
        }
        134 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(135);
        }
        135 => {
            let _ = sub_1e48f20(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v31.wrapping_add(552_i64))]); 0_i64 }), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_1e49430(&[(0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_1e48040(&[0_i64, 0_i64]);
            let _ = sub_e82440(&[0_i64, (0_i64.wrapping_add(2_i64))]);
            l.v32 = (sub_1e47030(&[0_i64]) as i32);
            l.v34 = ((l.v260 as i64).wrapping_sub((l.v32 as i64)));
            return Some(if ((l.v260 as i64) <= (l.v32 as i64)) { 136 } else { 140 });
        }
        136 => {
            return Some(if ((l.v260 as i64) < (l.v32 as i64)) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(138);
        }
        138 => {
            return Some(145);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(270);
        }
        141 => {
            l.v275 = ((((((l.v275 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as u128);
            l.v35 = (sub_1e47030(&[0_i64]) as i32);
            l.v34 = ((l.v260 as i64).wrapping_sub((l.v35 as i64)));
            return Some(if ((l.v260 as i64) <= (l.v35 as i64)) { 142 } else { 269 });
        }
        142 => {
            return Some(if ((l.v260 as i64) < (l.v35 as i64)) { 143 } else { 144 });
        }
        143 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(147);
        }
        147 => {
            return Some(if ((l.v275 as i64) != 255_i64) { 148 } else { 153 });
        }
        148 => {
            let _ = sub_e71e80(&[0_i64]);
            let _ = ((l.v286.wrapping_add(0_i64)), 0_i64);
            let _ = sub_e9b570(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v275 as i64) != 255_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = (0_i64, -1_i64);
            return Some(239);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v37 = ((l.v275 as i64).wrapping_add(1_i64));
            l.v313 = (0_i64 as i128);
            let _ = ((l.v286.wrapping_add(0_i64)), 0_i64);
            let _ = sub_e9b570(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v275 as i64) != 255_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(155);
        }
        155 => {
            return Some(if (l.v37 == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(151);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v261 = l.v37;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v37);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v313 as i64));
            let _ = sub_e9b970(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v17 as i64));
            let _ = ((l.v275 as i64), 32_i64);
            l.v38 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v39 = ((l.v20.wrapping_add(1304_i64)) as u8);
            l.v40 = ((l.v20.wrapping_add(1305_i64)) as u8);
            l.v41 = (__readfsqword(&[0_i64]) as u64);
            let _ = ((l.v286.wrapping_add(25_i64)), ({ let _ = (__readfs(&[0_i64]), [4294964241_i64]); 0_i64 }));
            let _ = ((l.v286.wrapping_add(16_i64)), ({ let _ = (__readfs(&[0_i64]), [4294964232_i64]); 0_i64 }));
            let _ = (l.v286, ({ let _ = (__readfs(&[0_i64]), [4294964216_i64]); 0_i64 }));
            l.v42 = (__readfsbyte(&[4294964257_i64]) as u8);
            let _ = __writefsqword(&[4294964216_i64, (l.v288 as i64)]);
            let _ = __writefsqword(&[4294964224_i64, l.v282]);
            let _ = __writefsqword(&[4294964232_i64, (l.v20.wrapping_add(5_i64))]);
            let _ = __writefsqword(&[4294964240_i64, l.ptr]);
            let _ = __writefsqword(&[4294964248_i64, (l.v38 as i64)]);
            let _ = __writefsbyte(&[4294964256_i64, (l.v39 as i64)]);
            let _ = __writefsbyte(&[4294964257_i64, (l.v40 as i64)]);
            l.v288 = ((((((l.v288 as i64) >> 8) << 8) | (((l.v42 as i64) as u8) as i64))) as u64);
            return Some(if ((l.v42 as i64) == 255_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(646);
        }
        _ => None,
    }
}

// split-helper 5/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part4(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ab70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e80c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9c020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9e290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v43 = (((l.v41 as i64).wrapping_sub(3080_i64)) as u64);
            let _ = (((l.v295.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v286.wrapping_add(25_i64)));
            let _ = (l.v295, (l.v286.wrapping_add(16_i64)));
            l.v294 = (l.v286 as i128);
            l.p_src = (((((l.p_src as i64) >> 32) << 32) | (((((l.v41 as i64).wrapping_sub(3080_i64)).wrapping_add(42_i64)) as u32) as i64)));
            let _ = (((((l.p_src as u64) >> 32) as u16) as i64), (((l.v41 as i64).wrapping_sub(3080_i64)).wrapping_add(46_i64)));
            l.v44 = (9223372036854775807_i64 as u64);
            return Some(if (l.v20 < 0_i64) { 162 } else { 163 });
        }
        162 => {
            l.v44 = (l.v20 as u64);
            return Some(163);
        }
        163 => {
            l.v282 = __readfsqword(&[4294964304_i64]);
            let _ = __writefsqword(&[4294964304_i64, (l.v44 as i64)]);
            l.v45 = (__readfsbyte(&[4294965404_i64]) as u8);
            let _ = __writefsbyte(&[4294965404_i64, (l.v20.wrapping_add(1306_i64))]);
            l.v271 = (l.v20.wrapping_add(161_i64));
            let _ = sub_e9c020(&[0_i64, (0_i64.wrapping_add(161_i64)), 0_i64]);
            return Some(if ((l.v286.wrapping_add(0_i64)) == 255_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = sub_e9e290(&[0_i64, 0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(8_i64))]);
            return Some(166);
        }
        165 => {
            let _ = qmemcpy(&[l.v312, l.v286, 72_i64]);
            return Some(166);
        }
        166 => {
            let _ = __writefsbyte(&[4294965404_i64, (l.v45 as i64)]);
            l.ptr = __readfsqword(&[4294964304_i64]);
            let _ = __writefsqword(&[4294964304_i64, l.v282]);
            let _ = (((l.v43 as i64).wrapping_add(25_i64)), ((l.v295.wrapping_add(1_i64)).wrapping_add(1_i64)));
            l.v49 = ((l.v294 as i64) as i128);
            let _ = (((l.v43 as i64).wrapping_add(16_i64)), l.v295);
            let _ = ((l.v43 as i64), (l.v49 as i64));
            let _ = __writefsbyte(&[4294964257_i64, (l.v288 as i64)]);
            let _ = (((l.v43 as i64).wrapping_add(46_i64)), ((((l.p_src as u64) >> 32) as u16) as i64));
            let _ = (((l.v43 as i64).wrapping_add(42_i64)), l.p_src);
            l.v50 = ((l.v20.wrapping_add(138_i64)).wrapping_add(1_i64));
            let _ = ((l.v20.wrapping_add(138_i64)), l.v50);
            l.v51 = l.v261;
            return Some(if (l.v50 != 0_i64) { 167 } else { 250 });
        }
        167 => {
            l.v52 = l.v271;
            return Some(if (((l.v271.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(452);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v53 = (l.v52.wrapping_add(32_i64));
            return Some(if (l.v53 == 0_i64) { 171 } else { 172 });
        }
        171 => {
            l.v53 = (l.v52.wrapping_add(24_i64));
            return Some(172);
        }
        172 => {
            let _ = (l.v286, 0_i64);
            let _ = sub_1e4ab70(&[0_i64, 0_i64]);
            return Some(if (l.v286 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(458);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if (l.v286 <= ((l.v20.wrapping_add(1_i64)).wrapping_shr((1_i64 as u32)))) { 176 } else { 249 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if ((((l.v312.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 178 } else { 183 });
        }
        178 => {
            l.v163 = l.ptr;
            return Some(if (l.ptr <= 0_i64) { 179 } else { 180 });
        }
        179 => {
            l.v163 = 0_i64;
            return Some(180);
        }
        180 => {
            l.v164 = ((l.v44 as i64).wrapping_sub(l.v163));
            return Some(if (l.v164 <= 0_i64) { 181 } else { 182 });
        }
        181 => {
            l.v164 = 0_i64;
            return Some(182);
        }
        182 => {
            return Some(247);
        }
        183 => {
            let _ = qmemcpy(&[l.v286, l.v312, 72_i64]);
            let _ = __writefsqword(&[4294964304_i64, l.ptr]);
            let _ = sub_e80c00(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = __writefsqword(&[4294964304_i64, l.v282]);
            let _ = sub_e71e80(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 184 } else { 246 });
        }
        184 => {
            let _ = (0_i64, 0_i64);
            return Some(185);
        }
        185 => {
            l.v165 = 9_i64;
            return Some(if ((l.v275 as i64) >= 2_i64) { 186 } else { 187 });
        }
        186 => {
            l.v165 = ((l.v275 as i64).wrapping_sub(2_i64));
            return Some(187);
        }
        187 => {
            return Some(match l.v165 {
                0_i64 => 189, /* unrecovered variant at 0xe98f50 */
                1_i64 => 190, /* unrecovered variant at 0xe98f50 */
                2_i64 => 191, /* unrecovered variant at 0xe98f50 */
                3_i64 => 192, /* unrecovered variant at 0xe98f50 */
                4_i64 => 193, /* unrecovered variant at 0xe98f50 */
                5_i64 => 194, /* unrecovered variant at 0xe98f50 */
                6_i64 => 195, /* unrecovered variant at 0xe98f50 */
                8_i64 => 196, /* unrecovered variant at 0xe98f50 */
                9_i64 => 197, /* unrecovered variant at 0xe98f50 */
                10_i64 => 198, /* unrecovered variant at 0xe98f50 */
                11_i64 => 199, /* unrecovered variant at 0xe98f50 */
                14_i64 => 200, /* unrecovered variant at 0xe98f50 */
                15_i64 => 201, /* unrecovered variant at 0xe98f50 */
                18_i64 => 202, /* unrecovered variant at 0xe98f50 */
                19_i64 => 203, /* unrecovered variant at 0xe98f50 */
                20_i64 => 204, /* unrecovered variant at 0xe98f50 */
                22_i64 => 205, /* unrecovered variant at 0xe98f50 */
                23_i64 => 206, /* unrecovered variant at 0xe98f50 */
                24_i64 => 207, /* unrecovered variant at 0xe98f50 */
                25_i64 => 208, /* unrecovered variant at 0xe98f50 */
                26_i64 => 209, /* unrecovered variant at 0xe98f50 */
                32_i64 => 210, /* unrecovered variant at 0xe98f50 */
                33_i64 => 211, /* unrecovered variant at 0xe98f50 */
                34_i64 => 212, /* unrecovered variant at 0xe98f50 */
                35_i64 => 213, /* unrecovered variant at 0xe98f50 */
                36_i64 => 214, /* unrecovered variant at 0xe98f50 */
                13_i64 => 216, /* unrecovered variant at 0xe98f50 */
                30_i64 => 220, /* unrecovered variant at 0xe98f50 */
                _ => 229, /* unrecovered default arm at 0xe98f50 */
            });
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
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
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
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

// split-helper 6/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part5(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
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
            return Some(209);
        }
        209 => {
            return Some(210);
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
            return Some(234);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(if (((l.v275 as i64).wrapping_add(1_i64)) != 0_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(218);
        }
        218 => {
            let _ = sub_e8b330(&[(0_i64.wrapping_add(3_i64))]);
            return Some(234);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v248 = ((l.v6 as i64) as u64);
            l.v250 = (0_i64.wrapping_add(1_i64));
            l.v249 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 221 } else { 224 });
        }
        221 => {
            l.v251 = (0_i64.wrapping_add(0_i64));
            return Some(222);
        }
        222 => {
            let _ = sub_e8b330(&[0_i64]);
            l.v251 = (l.v251 as i64).wrapping_add(32_i64);
            l.v250 = (l.v250 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v250 != 0_i64) { 222 } else { 223 });
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v6 = ((l.v248 as i64) as u64);
            l.v51 = l.v261;
            return Some(if (((l.v275 as i64).wrapping_add(1_i64)) != 0_i64) { 225 } else { 227 });
        }
        225 => {
            l.v166 = l.v249;
            return Some(231);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(234);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if (((l.v275 as i64).wrapping_add(1_i64)) != 0_i64) { 230 } else { 232 });
        }
        230 => {
            l.v166 = (0_i64.wrapping_add(0_i64));
            return Some(231);
        }
        231 => {
            let _ = free(&[0_i64]);
            return Some(232);
        }
        232 => {
            return Some(234);
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v51 != -1_i64) { 235 } else { 238 });
        }
        235 => {
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 236 } else { 237 });
        }
        236 => {
            let _ = free(&[0_i64]);
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v11 as i64) != 0_i64)) { 240 } else { 243 });
        }
        _ => None,
    }
}

// split-helper 7/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part6(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v8 = l.v267;
            return Some(435);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            let _ = free(&[0_i64]);
            return Some(241);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v164 = (0_i64.wrapping_add(1_i64));
            return Some(247);
        }
        247 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v164);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(185);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v54 = l.v271;
            return Some(if (((l.v271.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(452);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v55 = (l.v54.wrapping_add(32_i64));
            return Some(if (l.v55 == 0_i64) { 254 } else { 255 });
        }
        254 => {
            l.v55 = (l.v54.wrapping_add(24_i64));
            return Some(255);
        }
        255 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 256 } else { 260 });
        }
        256 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v51 = l.v261;
            return Some(if ((l.v286.wrapping_add(0_i64)) == 255_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(262);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(261);
        }
        260 => {
            let _ = ((l.v286.wrapping_add(0_i64)), 7_i64);
            l.v51 = l.v261;
            return Some(261);
        }
        261 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(262);
        }
        262 => {
            l.v161 = l.v271;
            return Some(if (((l.v271.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(452);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v162 = (l.v161.wrapping_add(32_i64));
            return Some(if (l.v162 == 0_i64) { 266 } else { 267 });
        }
        266 => {
            l.v162 = (l.v161.wrapping_add(24_i64));
            return Some(267);
        }
        267 => {
            let _ = sub_1e48bd0(&[0_i64, 0_i64, 0_i64]);
            return Some(177);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v294 = ((((((l.v294 as i64) >> 32) << 32) | ((l.v34 as u32) as i64))) as i128);
            let _ = (l.v286, (l.v294 as i64));
            let _ = ((l.v286.wrapping_add(8_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(271);
        }
        271 => {
            l.v14 = (-1_i64 as i32);
            return Some(if ((l.v7 as i64) == 32_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(94);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(match l.v8 {
                0_i64 => 277, /* unrecovered variant at 0xe98f50 */
                1_i64 => 279, /* unrecovered variant at 0xe98f50 */
                2_i64 => 281, /* unrecovered variant at 0xe98f50 */
                3_i64 => 283, /* unrecovered variant at 0xe98f50 */
                4_i64 => 285, /* unrecovered variant at 0xe98f50 */
                5_i64 => 287, /* unrecovered variant at 0xe98f50 */
                6_i64 => 289, /* unrecovered variant at 0xe98f50 */
                7_i64 => 291, /* unrecovered variant at 0xe98f50 */
                8_i64 => 293, /* unrecovered variant at 0xe98f50 */
                9_i64 => 294, /* unrecovered variant at 0xe98f50 */
                10_i64 => 296, /* unrecovered variant at 0xe98f50 */
                11_i64 => 298, /* unrecovered variant at 0xe98f50 */
                12_i64 => 300, /* unrecovered variant at 0xe98f50 */
                13_i64 => 302, /* unrecovered variant at 0xe98f50 */
                14_i64 => 304, /* unrecovered variant at 0xe98f50 */
                15_i64 => 306, /* unrecovered variant at 0xe98f50 */
                16_i64 => 308, /* unrecovered variant at 0xe98f50 */
                17_i64 => 310, /* unrecovered variant at 0xe98f50 */
                18_i64 => 312, /* unrecovered variant at 0xe98f50 */
                19_i64 => 314, /* unrecovered variant at 0xe98f50 */
                20_i64 => 316, /* unrecovered variant at 0xe98f50 */
                21_i64 => 318, /* unrecovered variant at 0xe98f50 */
                22_i64 => 320, /* unrecovered variant at 0xe98f50 */
                23_i64 => 322, /* unrecovered variant at 0xe98f50 */
                24_i64 => 324, /* unrecovered variant at 0xe98f50 */
                25_i64 => 326, /* unrecovered variant at 0xe98f50 */
                26_i64 => 328, /* unrecovered variant at 0xe98f50 */
                27_i64 => 330, /* unrecovered variant at 0xe98f50 */
                28_i64 => 332, /* unrecovered variant at 0xe98f50 */
                29_i64 => 334, /* unrecovered variant at 0xe98f50 */
                30_i64 => 336, /* unrecovered variant at 0xe98f50 */
                31_i64 => 338, /* unrecovered variant at 0xe98f50 */
                32_i64 => 340, /* unrecovered variant at 0xe98f50 */
                33_i64 => 342, /* unrecovered variant at 0xe98f50 */
                34_i64 => 344, /* unrecovered variant at 0xe98f50 */
                35_i64 => 346, /* unrecovered variant at 0xe98f50 */
                36_i64 => 348, /* unrecovered variant at 0xe98f50 */
                37_i64 => 350, /* unrecovered variant at 0xe98f50 */
                _ => 352, /* unrecovered default arm at 0xe98f50 */
            });
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v15 = (0_i64 as u8);
            return Some(352);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v15 = (1_i64 as u8);
            return Some(352);
        }
        _ => None,
    }
}

// split-helper 8/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part7(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v15 = (2_i64 as u8);
            return Some(352);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v15 = (3_i64 as u8);
            return Some(352);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v15 = (4_i64 as u8);
            return Some(352);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v15 = (5_i64 as u8);
            return Some(352);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v15 = (6_i64 as u8);
            return Some(352);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v15 = (7_i64 as u8);
            return Some(352);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v15 = (8_i64 as u8);
            return Some(352);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v15 = (9_i64 as u8);
            return Some(352);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v15 = (10_i64 as u8);
            return Some(352);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v15 = (11_i64 as u8);
            return Some(352);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v15 = (12_i64 as u8);
            return Some(352);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v15 = (13_i64 as u8);
            return Some(352);
        }
        305 => {
            return Some(306);
        }
        306 => {
            l.v15 = (14_i64 as u8);
            return Some(352);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v15 = ((l.v292.wrapping_add(15_i64)) as u8);
            return Some(352);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v15 = ((l.v292.wrapping_add(18_i64)) as u8);
            return Some(352);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v15 = (21_i64 as u8);
            return Some(352);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v15 = (22_i64 as u8);
            return Some(352);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v15 = (23_i64 as u8);
            return Some(352);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v15 = (24_i64 as u8);
            return Some(352);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part8(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.v15 = (25_i64 as u8);
            return Some(352);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v15 = (26_i64 as u8);
            return Some(352);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v15 = (27_i64 as u8);
            return Some(352);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v15 = (28_i64 as u8);
            return Some(352);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v15 = (29_i64 as u8);
            return Some(352);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v15 = (30_i64 as u8);
            return Some(352);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v15 = (31_i64 as u8);
            return Some(352);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v15 = (32_i64 as u8);
            return Some(352);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v15 = (33_i64 as u8);
            return Some(352);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v15 = (34_i64 as u8);
            return Some(352);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v15 = (35_i64 as u8);
            return Some(352);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v15 = (36_i64 as u8);
            return Some(352);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v15 = (37_i64 as u8);
            return Some(352);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v15 = (38_i64 as u8);
            return Some(352);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v15 = (39_i64 as u8);
            return Some(352);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v15 = (40_i64 as u8);
            return Some(352);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v56 = ((l.v15 as i64) as u64);
            l.v57 = (3_i64.wrapping_mul((l.v15 as i64)));
            l.v58 = ((l.v10 as i64).wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(120_i64))));
            return Some(if (l.v58 != -1_i64) { 353 } else { 360 });
        }
        353 => {
            return Some(if (l.v58 == 0_i64) { 354 } else { 356 });
        }
        354 => {
            let _ = ((l.v313 as i64), 0_i64);
            l.v58 = 0_i64;
            return Some(372);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(666);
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

// split-helper 10/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part9(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1e4ab70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9c020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v59 = ((l.v6 as i64) as u64);
            l.v60 = (((l.v10 as i64).wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(120_i64)))) as u64);
            l.v61 = (((l.v60 as i64).wrapping_add(16_i64)) as i32);
            l.v62 = ((l.v60 as i64).wrapping_add(8_i64));
            l.v264 = ((l.v61 as i64) as u32);
            return Some(if (l.v62 != 0_i64) { 361 } else { 371 });
        }
        361 => {
            return Some(if (l.v62 == (0_i64.wrapping_add(1_i64))) { 362 } else { 366 });
        }
        362 => {
            l.v272 = ((l.v56 as i64) as u64);
            l.v262 = l.v58;
            l.v307 = (l.v10 as i64);
            l.v63 = l.a1;
            l.v64 = ((l.v14 as i64) as i32);
            l.v65 = malloc(&[0_i64]);
            return Some(if (l.v65 == 0_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(663);
        }
        364 => {
            return Some(365);
        }
        365 => {
            l.v66 = l.v65;
            let _ = ((l.v65.wrapping_add(1_i64)), 1_i64);
            l.v62 = (l.v65.wrapping_add(2_i64));
            let _ = (((l.v60 as i64).wrapping_add(8_i64)), l.v62);
            let _ = (l.v66, 2_i64);
            l.v14 = ((l.v64 as i64) as i32);
            l.a1 = l.v63;
            l.v10 = (l.v307 as u64);
            l.v58 = l.v262;
            l.v56 = ((l.v272 as i64) as u64);
            l.v61 = ((l.v264 as i64) as i32);
            return Some(370);
        }
        366 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(666);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(371);
        }
        371 => {
            let _ = ((l.v313 as i64), l.v58);
            let _ = (((l.v313 as i64).wrapping_add(1_i64)), l.v62);
            l.v314 = ((l.v61 as i64) as i32);
            l.v6 = ((l.v59 as i64) as u64);
            return Some(372);
        }
        372 => {
            l.v67 = ((l.v10 as i64).wrapping_add(1280_i64));
            l.v68 = ((l.v67.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v68 as i64) <= (l.v56 as i64)) { 373 } else { 374 });
        }
        373 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(374);
        }
        374 => {
            l.v263 = l.v58;
            return Some(if (((l.v67.wrapping_add(8_i64)).wrapping_add((4_i64.wrapping_mul((l.v56 as i64))))) <= 0_i64) { 375 } else { 647 });
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v308 = 0_i64;
            l.v70 = (1_i64 != 0_i64);
            l.v69 = 0_i64;
            return Some(if (l.v58 == 0_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(672);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v302 = (((((l.v302 as i64) >> 8) << 8) | (((l.v70 as i64) as u8) as i64)));
            l.v91 = (((l.v10 as i64).wrapping_add(1280_i64)) as u64);
            l.v281 = l.a1;
            l.v283 = ((l.v14 as i64) as i32);
            return Some(if ((l.v56 as i64) == 32_i64) { 381 } else { 382 });
        }
        381 => {
            let _ = (((l.v91 as i64).wrapping_add(169_i64)), 2_i64);
            l.v91 = (((l.v10 as i64).wrapping_add(1280_i64)) as u64);
            return Some(382);
        }
        382 => {
            l.v274 = ((l.v56 as i64) as u64);
            l.v92 = (((l.v10 as i64).wrapping_add(16_i64)) as u64);
            l.v93 = (((l.v10 as i64).wrapping_add(1304_i64)) as u8);
            l.v94 = (((l.v10 as i64).wrapping_add(1305_i64)) as u8);
            l.v95 = (__readfsqword(&[0_i64]) as u64);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)), ({ let _ = (__readfs(&[0_i64]), [4294964241_i64]); 0_i64 }));
            let _ = (0_i64, ({ let _ = (__readfs(&[0_i64]), [4294964232_i64]); 0_i64 }));
            l.v275 = (({ let _ = (__readfs(&[0_i64]), [4294964216_i64]); 0_i64 }) as u128);
            l.v96 = (__readfsbyte(&[4294964257_i64]) as u8);
            let _ = __writefsqword(&[4294964216_i64, (l.v288 as i64)]);
            let _ = __writefsqword(&[4294964224_i64, l.v282]);
            let _ = __writefsqword(&[4294964232_i64, ((l.v10 as i64).wrapping_add(40_i64))]);
            let _ = __writefsqword(&[4294964240_i64, (l.v91 as i64)]);
            let _ = __writefsqword(&[4294964248_i64, (l.v92 as i64)]);
            let _ = __writefsbyte(&[4294964256_i64, (l.v93 as i64)]);
            let _ = __writefsbyte(&[4294964257_i64, (l.v94 as i64)]);
            l.v259 = ((l.v96 as i64) as u8);
            return Some(if ((l.v96 as i64) != 255_i64) { 383 } else { 645 });
        }
        383 => {
            l.v317 = ((l.v95 as i64) as u64);
            let _ = (((l.v312.wrapping_add(3_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v312.wrapping_add(2_i64)), 0_i64);
            let _ = (l.v312, (l.v275 as i64));
            l.v298 = (((l.v95 as i64).wrapping_sub(3038_i64)) as i32);
            l.v316 = (((l.v95 as i64).wrapping_sub(3038_i64)) as u64);
            l.v299 = ((((l.v95 as i64).wrapping_sub(3038_i64)).wrapping_add(4_i64)) as i16);
            l.v97 = (9223372036854775807_i64 as u64);
            return Some(if ((l.v10 as i64) < 0_i64) { 384 } else { 385 });
        }
        384 => {
            l.v97 = ((l.v10 as i64) as u64);
            return Some(385);
        }
        385 => {
            l.v288 = (__readfsqword(&[4294964304_i64]) as u64);
            l.v315 = ((l.v97 as i64) as u64);
            let _ = __writefsqword(&[4294964304_i64, (l.v97 as i64)]);
            l.v258 = (__readfsbyte(&[4294965404_i64]) as u8);
            let _ = __writefsbyte(&[4294965404_i64, ((l.v10 as i64).wrapping_add(1306_i64))]);
            l.v282 = ((l.v10 as i64).wrapping_add(1288_i64));
            let _ = sub_e9c020(&[0_i64, (0_i64.wrapping_add(1288_i64)), 0_i64]);
            l.v101 = ((l.v275 as i64) as i8);
            l.ptr = l.v69;
            l.v307 = (l.v10 as i64);
            return Some(if ((l.v275 as i64) != 255_i64) { 386 } else { 459 });
        }
        386 => {
            l.v268 = l.v8;
            let _ = ((0_i64.wrapping_add(3_i64)), DWORD1(&[(l.v275 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v275 as i64).wrapping_add(1_i64)));
            l.v280 = (((l.v275 as i64).wrapping_add(1_i64)) as f64);
            l.v10 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v305 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v290 = (0_i64.wrapping_add(3_i64));
            l.v294 = ((l.v277 as i64) as i128);
            let _ = ((l.v295.wrapping_add(0_i64)), l.v278);
            l.v265 = (2_i64 as i8);
            return Some(387);
        }
        387 => {
            l.v102 = ((l.v259 as i64) as u8);
            l.v103 = ((l.v258 as i64) as u8);
            return Some(388);
        }
        388 => {
            l.v104 = ((l.v317 as i64).wrapping_sub(3080_i64));
            let _ = __writefsbyte(&[4294965404_i64, (l.v103 as i64)]);
            l.v105 = __readfsqword(&[4294964304_i64]);
            let _ = __writefsqword(&[4294964304_i64, (l.v288 as i64)]);
            let _ = ((l.v104.wrapping_add(25_i64)), ((l.v312.wrapping_add(3_i64)).wrapping_add(1_i64)));
            l.v106 = (l.v312 as i128);
            let _ = ((l.v104.wrapping_add(1_i64)), (l.v312.wrapping_add(2_i64)));
            let _ = (l.v104, (l.v106 as i64));
            let _ = __writefsbyte(&[4294964257_i64, (l.v102 as i64)]);
            l.v107 = (l.v316 as i64);
            let _ = (((l.v316 as i64).wrapping_add(4_i64)), (l.v299 as i64));
            let _ = (l.v107, (l.v298 as i64));
            l.v108 = ((l.v307.wrapping_add(138_i64)).wrapping_add(1_i64));
            l.v109 = l.v307;
            let _ = ((l.v307.wrapping_add(138_i64)), l.v108);
            return Some(if (l.v108 == 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(401);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v110 = l.v282;
            return Some(if (((l.v282.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 392 } else { 394 });
        }
        392 => {
            return Some(452);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v111 = (l.v110.wrapping_add(32_i64));
            return Some(if (l.v111 == 0_i64) { 395 } else { 396 });
        }
        395 => {
            l.v111 = (l.v110.wrapping_add(24_i64));
            return Some(396);
        }
        396 => {
            let _ = ((l.v275 as i64), 0_i64);
            let _ = sub_1e4ab70(&[0_i64, 0_i64]);
            return Some(if ((l.v275 as i64) != 0_i64) { 397 } else { 457 });
        }
        397 => {
            return Some(if ((l.v275 as i64) <= ((l.v109.wrapping_add(1_i64)).wrapping_shr((1_i64 as u32)))) { 398 } else { 400 });
        }
        398 => {
            return Some(413);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part10(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e80220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e80c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v114 = l.v282;
            return Some(if (((l.v282.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(452);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v115 = (l.v114.wrapping_add(32_i64));
            return Some(if (l.v115 == 0_i64) { 405 } else { 406 });
        }
        405 => {
            l.v115 = (l.v114.wrapping_add(24_i64));
            return Some(406);
        }
        406 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 407 } else { 454 });
        }
        407 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v275 as i64) == 255_i64) { 408 } else { 453 });
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v123 = l.v282;
            return Some(if (((l.v282.wrapping_add(16_i64)).wrapping_add(635_i64)) == 0_i64) { 410 } else { 451 });
        }
        410 => {
            l.v124 = (l.v123.wrapping_add(32_i64));
            return Some(if (l.v124 == 0_i64) { 411 } else { 412 });
        }
        411 => {
            l.v124 = (l.v123.wrapping_add(24_i64));
            return Some(412);
        }
        412 => {
            let _ = sub_1e48bd0(&[0_i64, 0_i64, 0_i64]);
            return Some(413);
        }
        413 => {
            return Some(if ((l.v101 as i64) == -1_i64) { 414 } else { 419 });
        }
        414 => {
            return Some(if (l.v105 <= 0_i64) { 415 } else { 416 });
        }
        415 => {
            l.v105 = 0_i64;
            return Some(416);
        }
        416 => {
            l.v125 = (((l.v315 as i64).wrapping_sub(l.v105)) as u64);
            return Some(if (((l.v315 as i64).wrapping_sub(l.v105)) <= 0_i64) { 417 } else { 418 });
        }
        417 => {
            l.v125 = (0_i64 as u64);
            return Some(418);
        }
        418 => {
            let _ = ((l.v286.wrapping_add(8_i64)), (l.v125 as i64));
            let _ = (l.v286, -1_i64);
            return Some(420);
        }
        419 => {
            l.v275 = ((((((l.v275 as i64) >> 8) << 8) | (((l.v101 as i64) as u8) as i64))) as u128);
            let _ = (((l.v275 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = (DWORD1(&[(l.v275 as i64)]), (0_i64.wrapping_add(3_i64)));
            let _ = (((l.v275 as i64).wrapping_add(1_i64)), (l.v280 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v10 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v305 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v290);
            l.v277 = ((l.v294 as i64) as i128);
            l.v278 = (l.v295.wrapping_add(0_i64));
            let _ = __writefsqword(&[4294964304_i64, l.v105]);
            let _ = sub_e80c00(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = __writefsqword(&[4294964304_i64, (l.v288 as i64)]);
            let _ = sub_e71e80(&[0_i64]);
            return Some(420);
        }
        420 => {
            l.v126 = l.v263;
            l.v8 = l.v268;
            return Some(if ((l.v274 as i64) == 32_i64) { 421 } else { 422 });
        }
        421 => {
            let _ = (((l.v109.wrapping_add(160_i64)).wrapping_add(169_i64)), (l.v265 as i64));
            return Some(425);
        }
        422 => {
            return Some(if ((l.v274 as i64) == 0_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = sub_e80220(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v126 = l.v263;
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(if (l.v286 == -1_i64) { 426 } else { 441 });
        }
        426 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v286.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            l.v127 = l.ptr;
            return Some(if (l.v302 != 0_i64) { 427 } else { 440 });
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(if (l.v126 != 0_i64) { 429 } else { 434 });
        }
        429 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v263 != -1_i64) { 430 } else { 433 });
        }
        430 => {
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 431 } else { 432 });
        }
        431 => {
            let _ = free(&[0_i64]);
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v14 = ((l.v283 as i64) as i32);
            l.a1 = l.v281;
            return Some(if ((l.v283 as i64) == -1_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(680);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(676);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part11(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(445);
        }
        441 => {
            let _ = (0_i64, l.v286);
            l.v127 = l.ptr;
            return Some(if (l.v302 != 0_i64) { 442 } else { 444 });
        }
        442 => {
            return Some(428);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v126 = l.v263;
            return Some(if (l.v127 != -1_i64) { 446 } else { 449 });
        }
        446 => {
            l.v11 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 447 } else { 448 });
        }
        447 => {
            let _ = free(&[0_i64]);
            l.v126 = l.v263;
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(428);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(453);
        }
        453 => {
            return Some(455);
        }
        454 => {
            l.v275 = ((((((l.v275 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as u128);
            return Some(455);
        }
        455 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(409);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(459);
        }
        459 => {
            l.v116 = (((l.v275 as i64).wrapping_add(1_i64)) as u64);
            l.v117 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v269 = (0_i64.wrapping_add(0_i64));
            l.v118 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v285 = (((l.v275 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (l.v263 == 0_i64) { 460 } else { 462 });
        }
        460 => {
            l.v265 = (2_i64 as i8);
            return Some(544);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) > 0_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(567);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v119 = (40_i64.wrapping_mul((0_i64.wrapping_add(2_i64))));
            return Some(if ((40_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))) != 0_i64) { 466 } else { 470 });
        }
        466 => {
            l.v120 = (0_i64.wrapping_add(1_i64));
            l.v121 = sub_308640(&[(0_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))), 0_i64]);
            l.v117 = (l.v120 as u64);
            l.v116 = ((l.v285 as i64) as u64);
            l.v122 = ((l.v118 as i64) as u64);
            return Some(if (l.v121 == 0_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v257 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(469);
        }
        469 => {
            return Some(471);
        }
        470 => {
            l.v121 = 8_i64;
            l.v122 = (0_i64 as u64);
            return Some(471);
        }
        471 => {
            l.v268 = l.v8;
            let _ = ((l.v286.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v286, (l.v122 as i64));
            let _ = ((l.v286.wrapping_add(8_i64)), l.v121);
            l.v287 = ((l.v6 as i64) as u64);
            return Some(if ((l.v118 as i64) != 0_i64) { 472 } else { 642 });
        }
        472 => {
            l.v128 = (0_i64 as u64);
            return Some(if ((l.v117 as i64) >= (l.v116 as i64)) { 473 } else { 474 });
        }
        473 => {
            l.v128 = ((l.v116 as i64) as u64);
            return Some(474);
        }
        474 => {
            l.v129 = (((l.v117 as i64).wrapping_sub((l.v128 as i64))) as u64);
            l.v130 = (((l.v116 as i64).wrapping_sub(((l.v117 as i64).wrapping_sub((l.v128 as i64))))) as u64);
            l.v131 = (((l.v118 as i64).wrapping_sub((l.v130 as i64))) as u64);
            return Some(if ((l.v118 as i64) > (l.v130 as i64)) { 475 } else { 641 });
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v132 = (40_i64.wrapping_mul((l.v129 as i64)));
            l.v300 = (l.v116 as i64);
            l.v133 = (40_i64.wrapping_mul((l.v116 as i64)));
            let _ = ((l.v280 as i64), ((40_i64.wrapping_mul((l.v116 as i64))).wrapping_sub((40_i64.wrapping_mul((l.v129 as i64))))));
            l.v134 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v280 as i64).wrapping_div(_d) } }) as u64);
            let _ = ((l.v135 as i64), (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v280 as i64).wrapping_div(_d) } }).wrapping_add((l.v131 as i64))));
            l.v301 = ((l.v117 as i64) as u64);
            return Some(if ((l.v135 as i64) > (l.v122 as i64)) { 477 } else { 484 });
        }
        477 => {
            l.v306 = ((l.v129 as i64) as u64);
            l.v291 = (40_i64.wrapping_mul((l.v116 as i64)));
            l.v223 = ((l.v122 as i64) as u64);
            let _ = sub_1c1e70(&[0_i64, 0_i64, (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } }).wrapping_add((l.v131 as i64))), 0_i64, 0_i64]);
            l.v224 = ((l.v223 as i64) as u64);
            l.v225 = (l.v286 as u64);
            l.v136 = ((l.v286.wrapping_add(16_i64)) as u64);
            l.v137 = (l.v286.wrapping_add(24_i64));
            return Some(if ((l.v286.wrapping_add(16_i64)) <= ((l.v224 as i64).wrapping_sub((l.v286.wrapping_add(24_i64))))) { 478 } else { 479 });
        }
        478 => {
            l.v122 = (l.v286 as u64);
            return Some(483);
        }
        479 => {
            l.v226 = (((l.v224 as i64).wrapping_sub((l.v286.wrapping_add(16_i64)))) as u64);
            let _ = ((l.v305 as i64), (l.v286.wrapping_add(24_i64)));
            l.v227 = (((l.v286.wrapping_add(24_i64)).wrapping_sub(((l.v224 as i64).wrapping_sub((l.v286.wrapping_add(16_i64)))))) as u64);
            return Some(if ((((l.v224 as i64).wrapping_sub((l.v286.wrapping_add(16_i64)))) <= (l.v227 as i64)) || ((l.v286.wrapping_sub((l.v224 as i64))) < (l.v227 as i64))) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part12(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v228 = ((l.v286.wrapping_sub((l.v226 as i64))) as u64);
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v286.wrapping_sub((l.v226 as i64)))))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v286.wrapping_add(16_i64))))))]); 0_i64 }), (0_i64.wrapping_mul((l.v226 as i64)))]);
            let _ = ((l.v286.wrapping_add(16_i64)), (l.v228 as i64));
            l.v122 = ((l.v225 as i64) as u64);
            l.v136 = ((l.v228 as i64) as u64);
            let _ = ((l.v135 as i64), ((l.v134 as i64).wrapping_add((l.v131 as i64))));
            return Some(482);
        }
        481 => {
            l.v284 = ((l.v286.wrapping_add(16_i64)) as u64);
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v224 as i64)))))]); 0_i64 }), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_mul((l.v227 as i64)))]);
            l.v136 = ((l.v284 as i64) as u64);
            l.v122 = ((l.v225 as i64) as u64);
            return Some(482);
        }
        482 => {
            l.v137 = (l.v305 as i64);
            return Some(483);
        }
        483 => {
            l.v133 = l.v291;
            l.v129 = ((l.v306 as i64) as u64);
            return Some(485);
        }
        484 => {
            l.v136 = (0_i64 as u64);
            l.v137 = 0_i64;
            return Some(485);
        }
        485 => {
            l.v10 = ((l.v269.wrapping_add(l.v132)) as u64);
            l.v138 = ((l.v137.wrapping_add((l.v136 as i64))) as u64);
            l.v139 = (0_i64 as u64);
            return Some(if ((l.v138 as i64) >= (l.v122 as i64)) { 486 } else { 487 });
        }
        486 => {
            l.v139 = ((l.v122 as i64) as u64);
            return Some(487);
        }
        487 => {
            l.v140 = (((l.v138 as i64).wrapping_sub((l.v139 as i64))) as u64);
            l.v141 = (((l.v122 as i64).wrapping_sub((l.v140 as i64))) as u64);
            l.v289 = ((l.v118 as i64) as u64);
            let _ = ((l.v305 as i64), l.v137);
            return Some(if (((l.v122 as i64).wrapping_sub((l.v140 as i64))) >= (l.v135 as i64)) { 488 } else { 497 });
        }
        488 => {
            l.v280 = ((l.v135 as i64) as f64);
            l.v284 = ((l.v140 as i64) as u64);
            return Some(if ((l.v129 as i64) != l.v300) { 489 } else { 492 });
        }
        489 => {
            l.v155 = ((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v284 as i64)))));
            l.v156 = ((l.v134 as i64) as u64);
            return Some(490);
        }
        490 => {
            let _ = sub_63f3d0(&[0_i64, 0_i64]);
            let _ = ((l.v155.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            l.v157 = ((l.v275 as i64) as u128);
            let _ = ((l.v155.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v155, (l.v157 as i64));
            l.v155 = (l.v155 as i64).wrapping_add(40_i64);
            l.v10 = ((l.v10 as i64).wrapping_add(40_i64) as u64);
            l.v156 = (l.v156 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v156 as i64) != 0_i64) { 490 } else { 491 });
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(if ((l.v131 as i64) != 0_i64) { 493 } else { 496 });
        }
        493 => {
            l.v158 = ((l.v286.wrapping_add(8_i64)).wrapping_add(((40_i64.wrapping_mul((l.v284 as i64))).wrapping_add((40_i64.wrapping_mul((l.v134 as i64)))))));
            l.v159 = l.v269;
            return Some(494);
        }
        494 => {
            let _ = sub_63f3d0(&[0_i64, 0_i64]);
            let _ = ((l.v158.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            l.v160 = ((l.v275 as i64) as u128);
            let _ = ((l.v158.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v158, (l.v160 as i64));
            l.v158 = (l.v158 as i64).wrapping_add(40_i64);
            l.v159 = (l.v159 as i64).wrapping_add(40_i64);
            l.v131 = (l.v131 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v131 as i64) != 0_i64) { 494 } else { 495 });
        }
        495 => {
            l.v134 = ((l.v280 as i64) as u64);
            return Some(496);
        }
        496 => {
            return Some(639);
        }
        497 => {
            l.v300 = (40_i64.wrapping_mul((l.v131 as i64)));
            l.v284 = (((l.v122 as i64).wrapping_sub((l.v140 as i64))) as u64);
            return Some(if ((l.v141 as i64) != 0_i64) { 498 } else { 511 });
        }
        498 => {
            l.v291 = l.v133;
            l.v142 = ((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v140 as i64)))));
            l.v143 = (((l.v140 as i64).wrapping_sub((l.v122 as i64))) as u64);
            l.v144 = 0_i64;
            l.v145 = 0_i64;
            return Some(499);
        }
        499 => {
            return Some(if ((l.v280 as i64) != l.v145) { 500 } else { 504 });
        }
        500 => {
            l.v146 = ((l.v143 as i64) as u64);
            let _ = sub_63f3d0(&[0_i64, (0_i64.wrapping_add((l.v10 as i64)))]);
            l.v143 = ((l.v146 as i64) as u64);
            let _ = ((l.v142.wrapping_add((l.v145.wrapping_add(32_i64)))), (0_i64.wrapping_add(2_i64)));
            l.v147 = ((l.v275 as i64) as u128);
            let _ = ((l.v142.wrapping_add((l.v145.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v142.wrapping_add(l.v145)), (l.v147 as i64));
            l.v144 = (l.v144 as i64).wrapping_add(1_i64) as i64;
            l.v145 = (l.v145 as i64).wrapping_add(40_i64);
            return Some(if ((l.v144.wrapping_add((l.v146 as i64))) == 0_i64) { 501 } else { 503 });
        }
        501 => {
            l.v10 = ((l.v10 as i64).wrapping_add(l.v145) as u64);
            l.v141 = ((l.v284 as i64) as u64);
            l.v133 = l.v291;
            return Some(512);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(499);
        }
        504 => {
            l.v167 = (l.v144.wrapping_add((l.v143 as i64)));
            l.v168 = (l.v145.wrapping_add(l.v142));
            l.v169 = 0_i64;
            l.v170 = l.v300;
            l.v171 = l.v269;
            return Some(505);
        }
        505 => {
            return Some(if (l.v170 != 0_i64) { 506 } else { 510 });
        }
        506 => {
            l.v10 = ((l.v171.wrapping_add(40_i64)) as u64);
            l.v172 = l.v167;
            let _ = sub_63f3d0(&[0_i64, 0_i64]);
            l.v167 = l.v172;
            let _ = ((l.v168.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            l.v173 = ((l.v275 as i64) as u128);
            let _ = ((l.v168.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v168, (l.v173 as i64));
            l.v170 = (l.v170 as i64).wrapping_sub(40_i64);
            l.v169 = (l.v169 as i64).wrapping_sub(1_i64) as i64;
            l.v168 = (l.v168 as i64).wrapping_add(40_i64);
            l.v171 = (l.v10 as i64);
            return Some(if (l.v172 == l.v169) { 507 } else { 509 });
        }
        507 => {
            l.v8 = l.v268;
            l.v141 = ((l.v284 as i64) as u64);
            l.v148 = l.v269;
            l.v154 = (0_i64 as u64);
            return Some(518);
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(505);
        }
        510 => {
            l.v134 = ((l.v144.wrapping_sub(l.v169)) as u64);
            return Some(638);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v148 = l.v269;
            l.v149 = (l.v269.wrapping_add(l.v133));
            l.v8 = l.v268;
            return Some(if ((l.v10 as i64) == l.v149) { 513 } else { 514 });
        }
        513 => {
            l.v154 = (0_i64 as u64);
            l.v10 = (l.v269 as u64);
            return Some(517);
        }
        514 => {
            l.v150 = (l.v286.wrapping_add(8_i64));
            l.v151 = (({ let _d = 40_i64; if _d == 0 { 0_i64 } else { (l.v149.wrapping_add(((l.v10 as i64).wrapping_neg()))).wrapping_div(_d) } }) as u64);
            l.v152 = ((l.v151 as i64) as u64);
            return Some(515);
        }
        515 => {
            let _ = sub_63f3d0(&[0_i64, 0_i64]);
            let _ = ((l.v150.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            l.v153 = ((l.v275 as i64) as u128);
            let _ = ((l.v150.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v150, (l.v153 as i64));
            l.v150 = (l.v150 as i64).wrapping_add(40_i64);
            l.v10 = ((l.v10 as i64).wrapping_add(40_i64) as u64);
            l.v152 = (l.v152 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v152 as i64) != 0_i64) { 515 } else { 516 });
        }
        516 => {
            l.v154 = ((l.v151 as i64) as u64);
            l.v141 = (((l.v151 as i64).wrapping_add((l.v284 as i64))) as u64);
            l.v148 = l.v269;
            l.v10 = (l.v269 as u64);
            return Some(517);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(if ((l.v10 as i64) == (l.v148.wrapping_add(l.v300))) { 519 } else { 635 });
        }
        519 => {
            l.v134 = ((l.v141 as i64) as u64);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part13(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9e630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = ((l.v286.wrapping_add(24_i64)), ((l.v305 as i64).wrapping_add((l.v134 as i64))));
            l.v275 = (l.v286 as u128);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v286.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v305 as i64).wrapping_add((l.v134 as i64))));
            let _ = sub_e9e630(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v101 = ((l.v286.wrapping_add(0_i64)) as i8);
            l.v118 = ((l.v289 as i64) as u64);
            return Some(if ((l.v286.wrapping_add(0_i64)) != 255_i64) { 521 } else { 541 });
        }
        521 => {
            let _ = ((l.v295.wrapping_add(0_i64)), (l.v286.wrapping_add(64_i64)));
            l.v294 = ((l.v286.wrapping_add(48_i64)) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v286.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v286.wrapping_add(4_i64)));
            l.v280 = ((l.v286.wrapping_add(8_i64)) as f64);
            l.v10 = ((l.v286.wrapping_add(16_i64)) as u64);
            l.v305 = ((l.v286.wrapping_add(24_i64)) as i128);
            l.v290 = (l.v286.wrapping_add(40_i64));
            return Some(if ((l.v289 as i64) != 0_i64) { 522 } else { 537 });
        }
        522 => {
            l.v266 = ((l.v286.wrapping_add(0_i64)) as i8);
            l.v179 = ((l.v285 as i64) as u64);
            return Some(if ((l.v301 as i64) < (l.v285 as i64)) { 523 } else { 524 });
        }
        523 => {
            l.v179 = (0_i64 as u64);
            return Some(524);
        }
        524 => {
            l.v180 = (((l.v301 as i64).wrapping_sub((l.v179 as i64))) as u64);
            l.v181 = ((((l.v301 as i64).wrapping_sub((l.v179 as i64))).wrapping_add((l.v289 as i64))) as u64);
            l.v182 = (((l.v285 as i64).wrapping_sub(((l.v301 as i64).wrapping_sub((l.v179 as i64))))) as u64);
            l.v183 = (((l.v289 as i64).wrapping_sub((l.v182 as i64))) as u64);
            return Some(if ((l.v289 as i64) < (l.v182 as i64)) { 525 } else { 526 });
        }
        525 => {
            l.v183 = (0_i64 as u64);
            return Some(526);
        }
        526 => {
            return Some(if ((l.v289 as i64) > ((l.v285 as i64).wrapping_sub((l.v180 as i64)))) { 527 } else { 528 });
        }
        527 => {
            l.v181 = ((l.v285 as i64) as u64);
            return Some(528);
        }
        528 => {
            l.v184 = (((l.v181 as i64).wrapping_sub((l.v180 as i64))) as u64);
            return Some(if ((l.v184 as i64) != 0_i64) { 529 } else { 532 });
        }
        529 => {
            l.v185 = (l.v269.wrapping_add((40_i64.wrapping_mul((l.v180 as i64)))));
            return Some(530);
        }
        530 => {
            let _ = sub_e78350(&[0_i64]);
            l.v185 = (l.v185 as i64).wrapping_add(40_i64);
            l.v184 = (l.v184 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v184 as i64) != 0_i64) { 530 } else { 531 });
        }
        531 => {
            return Some(532);
        }
        532 => {
            l.v101 = ((l.v266 as i64) as i8);
            return Some(if ((l.v182 as i64) < (l.v118 as i64)) { 533 } else { 536 });
        }
        533 => {
            l.v186 = l.v269;
            return Some(534);
        }
        534 => {
            let _ = sub_e78350(&[0_i64]);
            l.v186 = (l.v186 as i64).wrapping_add(40_i64);
            l.v183 = (l.v183 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v183 as i64) != 0_i64) { 534 } else { 535 });
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v265 = (2_i64 as i8);
            return Some(if ((l.v285 as i64) != 0_i64) { 538 } else { 539 });
        }
        538 => {
            let _ = free(&[0_i64]);
            return Some(539);
        }
        539 => {
            l.v6 = ((l.v287 as i64) as u64);
            return Some(387);
        }
        540 => {
            return Some(541);
        }
        541 => {
            l.v187 = (2_i64 as i8);
            return Some(if ((((l.v274 as i64) ^ 32_i64) | ((l.v286.wrapping_add(8_i64)) ^ 1_i64)) == 0_i64) { 542 } else { 543 });
        }
        542 => {
            l.v187 = ((l.v286.wrapping_add(9_i64)) as i8);
            return Some(543);
        }
        543 => {
            l.v265 = ((l.v187 as i64) as i8);
            let _ = sub_e78350(&[(0_i64.wrapping_add(8_i64))]);
            l.v6 = ((l.v287 as i64) as u64);
            l.v116 = ((l.v285 as i64) as u64);
            l.v117 = ((l.v301 as i64) as u64);
            return Some(544);
        }
        544 => {
            return Some(if (l.v302 != 0_i64) { 545 } else { 565 });
        }
        545 => {
            l.v268 = l.v8;
            return Some(if ((l.v118 as i64) != 0_i64) { 546 } else { 561 });
        }
        546 => {
            l.v287 = ((l.v6 as i64) as u64);
            l.v188 = ((l.v285 as i64) as u64);
            return Some(if ((l.v117 as i64) < (l.v285 as i64)) { 547 } else { 548 });
        }
        547 => {
            l.v188 = (0_i64 as u64);
            return Some(548);
        }
        548 => {
            l.v189 = (((l.v117 as i64).wrapping_sub((l.v188 as i64))) as u64);
            l.v190 = (((l.v285 as i64).wrapping_sub((l.v189 as i64))) as u64);
            l.v191 = (((l.v189 as i64).wrapping_add((l.v118 as i64))) as u64);
            l.v10 = ((l.v118 as i64) as u64);
            l.v192 = ((if ((l.v118 as i64) < ((l.v285 as i64).wrapping_sub((l.v189 as i64)))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v194 = (((l.v118 as i64).wrapping_sub(((l.v285 as i64).wrapping_sub((l.v189 as i64))))) as u64);
            l.v193 = ((if (((l.v192 as i64) != 0_i64) || ((l.v194 as i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v192 as i64) != 0_i64) { 549 } else { 550 });
        }
        549 => {
            l.v194 = (0_i64 as u64);
            return Some(550);
        }
        550 => {
            return Some(if (!((l.v193 as i64) != 0_i64)) { 551 } else { 552 });
        }
        551 => {
            l.v191 = ((l.v285 as i64) as u64);
            return Some(552);
        }
        552 => {
            l.v195 = (((l.v191 as i64).wrapping_sub((l.v189 as i64))) as u64);
            return Some(if ((l.v195 as i64) != 0_i64) { 553 } else { 556 });
        }
        553 => {
            l.v196 = (l.v269.wrapping_add((40_i64.wrapping_mul((l.v189 as i64)))));
            return Some(554);
        }
        554 => {
            let _ = sub_e78350(&[0_i64]);
            l.v196 = (l.v196 as i64).wrapping_add(40_i64);
            l.v195 = (l.v195 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v195 as i64) != 0_i64) { 554 } else { 555 });
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v6 = ((l.v287 as i64) as u64);
            return Some(if ((l.v190 as i64) < (l.v10 as i64)) { 557 } else { 560 });
        }
        557 => {
            l.v197 = l.v269;
            return Some(558);
        }
        558 => {
            let _ = sub_e78350(&[0_i64]);
            l.v197 = (l.v197 as i64).wrapping_add(40_i64);
            l.v194 = (l.v194 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v194 as i64) != 0_i64) { 558 } else { 559 });
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part14(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9ea70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v101 = (-1_i64 as i8);
            return Some(if ((l.v285 as i64) != 0_i64) { 562 } else { 563 });
        }
        562 => {
            let _ = free(&[0_i64]);
            return Some(563);
        }
        563 => {
            return Some(387);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v10 = (((l.v118 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v118 as i64).wrapping_add(1_i64)) > 230584300921369395_i64) { 566 } else { 568 });
        }
        566 => {
            return Some(567);
        }
        567 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(568);
        }
        568 => {
            l.v198 = ((8_i64.wrapping_mul((l.v118 as i64))).wrapping_add(8_i64));
            l.v119 = (5_i64.wrapping_mul(l.v198));
            return Some(if ((5_i64.wrapping_mul(l.v198)) != 0_i64) { 569 } else { 573 });
        }
        569 => {
            l.v301 = ((l.v117 as i64) as u64);
            l.v199 = malloc(&[(0_i64.wrapping_mul(l.v198))]);
            return Some(if (l.v199 == 0_i64) { 570 } else { 572 });
        }
        570 => {
            return Some(468);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v200 = ((l.v274 as i64) as i32);
            l.v116 = ((l.v285 as i64) as u64);
            l.v117 = ((l.v301 as i64) as u64);
            return Some(574);
        }
        573 => {
            l.v199 = 0_i64;
            l.v10 = (0_i64 as u64);
            l.v200 = ((l.v274 as i64) as i32);
            return Some(574);
        }
        574 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v10 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v199);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v201 = ((l.v200 as i64) as f64);
            l.v289 = ((l.v118 as i64) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 575 } else { 576 });
        }
        575 => {
            l.v202 = (0_i64 as u64);
            l.v203 = 0_i64;
            return Some(577);
        }
        576 => {
            l.v256 = ((l.v117 as i64) as u64);
            l.v280 = ((l.v200 as i64) as f64);
            let _ = sub_1c2520(&[0_i64, 0_i64]);
            l.v201 = ((l.v280 as i64) as f64);
            l.v117 = ((l.v256 as i64) as u64);
            l.v116 = ((l.v285 as i64) as u64);
            l.v203 = (0_i64.wrapping_add(3_i64));
            l.v199 = (0_i64.wrapping_add(1_i64));
            l.v10 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v202 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(577);
        }
        577 => {
            l.v204 = (l.v203.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v203.wrapping_add(1_i64)));
            l.v205 = (((l.v202 as i64).wrapping_add(l.v203)) as u64);
            l.v206 = (0_i64 as u64);
            return Some(if ((l.v205 as i64) >= (l.v10 as i64)) { 578 } else { 579 });
        }
        578 => {
            l.v206 = ((l.v10 as i64) as u64);
            return Some(579);
        }
        579 => {
            l.v207 = (5_i64.wrapping_mul(((l.v205 as i64).wrapping_sub((l.v206 as i64)))));
            let _ = ((l.v199.wrapping_add((8_i64.wrapping_mul(l.v207)))), 4_i64);
            let _ = ((l.v199.wrapping_add(((8_i64.wrapping_mul(l.v207)).wrapping_add(8_i64)))), (l.v201 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v116 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v269);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v117 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v289 as i64));
            return Some(if ((if ((l.v289 as i64) as u64).overflowing_add(l.v204 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) { 580 } else { 581 });
        }
        580 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(581);
        }
        581 => {
            l.v268 = l.v8;
            return Some(if (((l.v289 as i64).wrapping_add(l.v204)) <= (l.v10 as i64)) { 582 } else { 583 });
        }
        582 => {
            l.v208 = ((l.v10 as i64) as u64);
            return Some(596);
        }
        583 => {
            return Some(if ((l.v289 as i64) > ((l.v10 as i64).wrapping_sub(l.v204))) { 584 } else { 588 });
        }
        584 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v208 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v204 = (0_i64.wrapping_add(3_i64));
            l.v202 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((l.v10 as i64).wrapping_sub((0_i64.wrapping_add(3_i64))))) { 585 } else { 587 });
        }
        585 => {
            return Some(590);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(595);
        }
        588 => {
            l.v208 = ((l.v10 as i64) as u64);
            return Some(if ((l.v202 as i64) > ((l.v10 as i64).wrapping_sub(l.v204))) { 589 } else { 594 });
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v209 = (((l.v10 as i64).wrapping_sub((l.v202 as i64))) as u64);
            l.v210 = ((l.v204.wrapping_sub(((l.v10 as i64).wrapping_sub((l.v202 as i64))))) as u64);
            return Some(if ((((l.v10 as i64).wrapping_sub((l.v202 as i64))) <= (l.v210 as i64)) || (((l.v208 as i64).wrapping_sub((l.v10 as i64))) < (l.v210 as i64))) { 591 } else { 592 });
        }
        591 => {
            l.v10 = ((l.v6 as i64) as u64);
            l.v229 = ((l.v208 as i64).wrapping_sub((l.v209 as i64)));
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(((l.v208 as i64).wrapping_sub((l.v209 as i64)))))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v202 as i64)))))]); 0_i64 }), (0_i64.wrapping_mul((l.v209 as i64)))]);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v229);
            l.v202 = (l.v229 as u64);
            l.v6 = ((l.v10 as i64) as u64);
            return Some(593);
        }
        592 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v10 as i64)))))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_mul((l.v210 as i64)))]);
            return Some(593);
        }
        593 => {
            return Some(594);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(596);
        }
        596 => {
            l.v211 = ((l.v204.wrapping_add((l.v202 as i64))) as u64);
            l.v212 = (0_i64 as u64);
            return Some(if ((l.v211 as i64) >= (l.v208 as i64)) { 597 } else { 598 });
        }
        597 => {
            l.v212 = ((l.v208 as i64) as u64);
            return Some(598);
        }
        598 => {
            l.v213 = (((l.v211 as i64).wrapping_sub((l.v212 as i64))) as u64);
            let _ = (l.v295, (0_i64.wrapping_add(2_i64)));
            l.v294 = (0_i64 as i128);
            l.p_src = 0_i64;
            l.v297 = 0_i64;
            return Some(if (((l.v208 as i64).wrapping_sub((l.v213 as i64))) >= (l.v289 as i64)) { 599 } else { 600 });
        }
        599 => {
            l.v311 = ((l.v213 as i64) as u64);
            let _ = ((l.v275 as i64), 0_i64);
            let _ = (((l.v275 as i64).wrapping_add(1_i64)), (l.v311 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v297);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_e9ea70(&[0_i64, 0_i64]);
            l.v214 = l.ptr;
            return Some(626);
        }
        _ => None,
    }
}

// split-helper 16/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part15(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9e630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9ea70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v214 = l.ptr;
            return Some(if ((l.v208 as i64) != (l.v213 as i64)) { 601 } else { 625 });
        }
        601 => {
            l.v215 = (l.v295.wrapping_add(1_i64));
            l.v216 = ((l.v294 as i64) as u64);
            l.v217 = (l.v295.wrapping_add(0_i64));
            l.v287 = ((l.v6 as i64) as u64);
            return Some(if ((l.v295.wrapping_add(1_i64)) != 0_i64) { 602 } else { 608 });
        }
        602 => {
            l.v218 = 0_i64;
            return Some(if ((l.v295.wrapping_add(0_i64)) >= (l.v294 as i64)) { 603 } else { 604 });
        }
        603 => {
            l.v218 = (l.v294 as i64);
            return Some(604);
        }
        604 => {
            l.v219 = ((l.v295.wrapping_add(0_i64)).wrapping_sub(l.v218));
            l.v220 = (((l.v294 as i64).wrapping_sub(((l.v295.wrapping_add(0_i64)).wrapping_sub(l.v218)))) as u64);
            l.v221 = (((l.v295.wrapping_add(1_i64)).wrapping_sub((l.v220 as i64))) as u64);
            return Some(if ((l.v295.wrapping_add(1_i64)) <= (l.v220 as i64)) { 605 } else { 606 });
        }
        605 => {
            l.v222 = (l.v219.wrapping_add((l.v295.wrapping_add(1_i64))));
            l.v221 = (0_i64 as u64);
            return Some(607);
        }
        606 => {
            l.v222 = (l.v294 as i64);
            return Some(607);
        }
        607 => {
            return Some(609);
        }
        608 => {
            l.v221 = (0_i64 as u64);
            l.v222 = 0_i64;
            l.v219 = 0_i64;
            return Some(609);
        }
        609 => {
            l.v230 = ((l.v294 as i64).wrapping_add(1_i64));
            l.v10 = ((((l.v294 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(l.v219)))) as u64);
            l.v231 = ((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v213 as i64)))));
            l.v232 = ((40_i64.wrapping_mul(l.v222)).wrapping_sub((40_i64.wrapping_mul(l.v219))));
            l.v233 = (((l.v213 as i64).wrapping_sub((l.v208 as i64))) as u64);
            l.v234 = 0_i64;
            l.v235 = 0_i64;
            return Some(610);
        }
        610 => {
            return Some(if (l.v232 != l.v235) { 611 } else { 615 });
        }
        611 => {
            l.v234 = (l.v234 as i64).wrapping_add(1_i64) as i64;
            l.v236 = ((l.v235.wrapping_add((l.v10 as i64))) as i128);
            l.v237 = ((l.v235.wrapping_add(((l.v10 as i64).wrapping_add(16_i64)))) as i128);
            let _ = ((l.v231.wrapping_add((l.v235.wrapping_add(32_i64)))), (l.v235.wrapping_add(((l.v10 as i64).wrapping_add(32_i64)))));
            let _ = ((l.v231.wrapping_add((l.v235.wrapping_add(16_i64)))), (l.v237 as i64));
            let _ = ((l.v231.wrapping_add(l.v235)), (l.v236 as i64));
            l.v235 = (l.v235 as i64).wrapping_add(40_i64);
            l.v238 = l.v234;
            l.v214 = l.ptr;
            return Some(if ((l.v234.wrapping_add((l.v233 as i64))) == 0_i64) { 612 } else { 614 });
        }
        612 => {
            return Some(622);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(610);
        }
        615 => {
            l.v239 = (l.v234.wrapping_add(((l.v221 as i64) & 2305843009213693951_i64)));
            l.v240 = (40_i64.wrapping_mul((l.v221 as i64)));
            l.v241 = (l.v234.wrapping_add((l.v233 as i64)));
            l.v242 = (l.v235.wrapping_add(l.v231));
            l.v243 = 0_i64;
            l.v244 = 0_i64;
            return Some(616);
        }
        616 => {
            return Some(if (l.v240 != l.v243) { 617 } else { 621 });
        }
        617 => {
            l.v245 = ((l.v230.wrapping_add(l.v243)) as i128);
            l.v246 = ((l.v230.wrapping_add((l.v243.wrapping_add(16_i64)))) as i128);
            let _ = ((l.v242.wrapping_add(32_i64)), (l.v230.wrapping_add((l.v243.wrapping_add(32_i64)))));
            let _ = ((l.v242.wrapping_add(16_i64)), (l.v246 as i64));
            let _ = (l.v242, (l.v245 as i64));
            l.v242 = (l.v242 as i64).wrapping_add(40_i64);
            l.v247 = (l.v241.wrapping_add(0_i64));
            l.v243 = (l.v243 as i64).wrapping_add(40_i64);
            return Some(if (l.v247 == -1_i64) { 618 } else { 620 });
        }
        618 => {
            l.v234 = (l.v234 as i64).wrapping_add(l.v244);
            l.v238 = l.v234;
            return Some(622);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(616);
        }
        621 => {
            l.v234 = (l.v234 as i64).wrapping_add(l.v244);
            l.v238 = l.v239;
            return Some(622);
        }
        622 => {
            l.v297 = l.v234;
            let _ = ((l.v295.wrapping_add(1_i64)), (l.v215.wrapping_sub(l.v238)));
            l.v252 = ((l.v238.wrapping_add(l.v217)) as u64);
            l.v253 = (0_i64 as u64);
            return Some(if ((l.v252 as i64) >= (l.v216 as i64)) { 623 } else { 624 });
        }
        623 => {
            l.v253 = ((l.v216 as i64) as u64);
            return Some(624);
        }
        624 => {
            let _ = ((l.v295.wrapping_add(0_i64)), ((l.v252 as i64).wrapping_sub((l.v253 as i64))));
            l.v6 = ((l.v287 as i64) as u64);
            return Some(625);
        }
        625 => {
            l.v311 = (0_i64 as u64);
            let _ = ((l.v275 as i64), 0_i64);
            let _ = (((l.v275 as i64).wrapping_add(1_i64)), (l.v311 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v297);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_e9ea70(&[0_i64, 0_i64]);
            return Some(626);
        }
        626 => {
            let _ = ((l.p_src.wrapping_add(3_i64)), l.v297);
            let _ = (l.v295, (0_i64.wrapping_add(2_i64)));
            l.v294 = (0_i64 as i128);
            let _ = sub_e9e630(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v101 = ((l.v275 as i64) as i8);
            l.v102 = ((l.v259 as i64) as u8);
            l.v103 = ((l.v258 as i64) as u8);
            return Some(if ((l.v275 as i64) == 255_i64) { 627 } else { 632 });
        }
        627 => {
            l.v254 = (BYTE9(&[(l.v275 as i64)]) as i8);
            return Some(if ((l.v265 as i64) == 0_i64) { 628 } else { 629 });
        }
        628 => {
            l.v254 = (0_i64 as i8);
            return Some(629);
        }
        629 => {
            l.v255 = ((l.v265 as i64) as i8);
            return Some(if ((((l.v274 as i64) ^ 32_i64) | (BYTE8(&[(l.v275 as i64)]) ^ 1_i64)) == 0_i64) { 630 } else { 631 });
        }
        630 => {
            l.v255 = ((l.v254 as i64) as i8);
            return Some(631);
        }
        631 => {
            l.v265 = ((l.v255 as i64) as i8);
            let _ = sub_e78350(&[(0_i64.wrapping_add(8_i64))]);
            l.v101 = (-1_i64 as i8);
            return Some(633);
        }
        632 => {
            let _ = ((l.v295.wrapping_add(0_i64)), l.v278);
            l.v294 = ((l.v277 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v275 as i64).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), DWORD1(&[(l.v275 as i64)]));
            l.v280 = (((l.v275 as i64).wrapping_add(1_i64)) as f64);
            l.v10 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v305 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v290 = (0_i64.wrapping_add(3_i64));
            return Some(633);
        }
        633 => {
            return Some(388);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v174 = ((l.v141 as i64) as u64);
            l.v175 = (({ let _d = 40_i64; if _d == 0 { 0_i64 } else { (l.v148.wrapping_add((l.v300.wrapping_sub((l.v10 as i64))))).wrapping_div(_d) } }) as u64);
            l.v176 = ((l.v286.wrapping_add(8_i64)).wrapping_add((40_i64.wrapping_mul((l.v154 as i64)))));
            l.v177 = ((l.v175 as i64) as u64);
            return Some(636);
        }
        636 => {
            let _ = sub_63f3d0(&[0_i64, 0_i64]);
            let _ = ((l.v176.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            l.v178 = ((l.v275 as i64) as u128);
            let _ = ((l.v176.wrapping_add(16_i64)), 0_i64);
            let _ = (l.v176, (l.v178 as i64));
            l.v176 = (l.v176 as i64).wrapping_add(40_i64);
            l.v10 = ((l.v10 as i64).wrapping_add(40_i64) as u64);
            l.v177 = (l.v177 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v177 as i64) != 0_i64) { 636 } else { 637 });
        }
        637 => {
            l.v134 = (((l.v174 as i64).wrapping_add((l.v175 as i64))) as u64);
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v8 = l.v268;
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 17/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part16(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v116 = (((l.v129 as i64).wrapping_add((l.v118 as i64))) as u64);
            return Some(643);
        }
        642 => {
            l.v129 = (0_i64 as u64);
            l.v116 = (0_i64 as u64);
            return Some(643);
        }
        643 => {
            l.v131 = (0_i64 as u64);
            return Some(476);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            let _ = sub_225610(&[0_i64]);
            return Some(647);
        }
        647 => {
            l.v69 = ((l.v10 as i64).wrapping_add(72_i64));
            return Some(if (l.v69 != -1_i64) { 648 } else { 655 });
        }
        648 => {
            return Some(if (l.v69 == 0_i64) { 649 } else { 651 });
        }
        649 => {
            return Some(376);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 652 } else { 654 });
        }
        652 => {
            return Some(666);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v85 = (((l.v10 as i64).wrapping_add(88_i64)) as u32);
            l.v86 = ((l.v10 as i64).wrapping_add(80_i64));
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | (((l.v85 as i64) as u32) as i64)));
            return Some(if (l.v86 == 0_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(668);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(if (l.v86 == (0_i64.wrapping_add(1_i64))) { 659 } else { 664 });
        }
        659 => {
            l.ptr = l.v69;
            l.v273 = ((l.v56 as i64) as u64);
            l.v87 = l.a1;
            l.v88 = ((l.v14 as i64) as i32);
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 != 0_i64) { 660 } else { 662 });
        }
        660 => {
            l.v90 = l.v89;
            let _ = ((l.v89.wrapping_add(1_i64)), 1_i64);
            l.v86 = (l.v89.wrapping_add(2_i64));
            let _ = (((l.v10 as i64).wrapping_add(80_i64)), l.v86);
            let _ = (l.v90, 2_i64);
            l.v14 = ((l.v88 as i64) as i32);
            l.a1 = l.v87;
            l.v58 = l.v263;
            l.v56 = ((l.v273 as i64) as u64);
            l.v69 = l.ptr;
            l.v85 = (l.v290 as u32);
            return Some(668);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(664);
        }
        664 => {
            l.v11 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(666);
        }
        666 => {
            let _ = BUG(&[]);
            return Some(667);
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v308 = l.v69;
            l.v309 = l.v86;
            l.v310 = ((l.v85 as i64) as u32);
            l.v70 = ((if (l.v69 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v69 != 0_i64) || (l.v58 != 0_i64)) { 669 } else { 671 });
        }
        669 => {
            return Some(380);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(672);
        }
        672 => {
            let _ = (0_i64, -1_i64);
            return Some(if ((l.v14 as i64) == -1_i64) { 673 } else { 675 });
        }
        673 => {
            return Some(680);
        }
        674 => {
            return Some(675);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v71 = l.a1;
            l.v72 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v73 = (0_i64.wrapping_add(0_i64));
            l.v74 = ((l.v14 as i64) as i32);
            let _ = ((l.v312.wrapping_add(0_i64)), sub_18308d0(&[0_i64]));
            let _ = ((((l.v312.wrapping_add(1_i64)) as u32) as i64), (l.v75 as i64));
            let _ = (l.v286, l.v318);
            let _ = ((l.v286.wrapping_add(8_i64)), (l.v74 as i64));
            let _ = sub_18307c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v79 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v275 as i64) == 0_i64) { 677 } else { 678 });
        }
        677 => {
            l.v80 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[((l.v275 as i64).wrapping_add(1_i64)), 0_i64]), 0_i64]) as i128);
            l.v79 = ((((_mm_unpackhi_pd(&[(l.v80 as i64), (l.v80 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v80 as i64).wrapping_add(0_i64)).wrapping_add(({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(0_i64)).wrapping_div(_d) } }))))).wrapping_mul(((1000000.0_f64).to_bits() as i64))) as f64);
            return Some(678);
        }
        678 => {
            l.v81 = (5_i64.wrapping_mul((l.v319 as i64)));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1416_i64))))]); 0_i64 });
            let _ = (((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1424_i64)))), (((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1424_i64)))).wrapping_add((l.v79 as i64))));
            let _ = (((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1432_i64)))), fmax(&[((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1432_i64)))), (l.v79 as i64)]));
            l.a1 = l.v71;
            return Some(if (l.v73 != -1_i64) { 679 } else { 758 });
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part17(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(match l.v8 {
                0_i64 => 682, /* unrecovered variant at 0xe98f50 */
                1_i64 => 684, /* unrecovered variant at 0xe98f50 */
                2_i64 => 686, /* unrecovered variant at 0xe98f50 */
                3_i64 => 688, /* unrecovered variant at 0xe98f50 */
                4_i64 => 690, /* unrecovered variant at 0xe98f50 */
                5_i64 => 692, /* unrecovered variant at 0xe98f50 */
                6_i64 => 694, /* unrecovered variant at 0xe98f50 */
                7_i64 => 696, /* unrecovered variant at 0xe98f50 */
                8_i64 => 698, /* unrecovered variant at 0xe98f50 */
                9_i64 => 699, /* unrecovered variant at 0xe98f50 */
                10_i64 => 701, /* unrecovered variant at 0xe98f50 */
                11_i64 => 703, /* unrecovered variant at 0xe98f50 */
                12_i64 => 705, /* unrecovered variant at 0xe98f50 */
                13_i64 => 707, /* unrecovered variant at 0xe98f50 */
                14_i64 => 709, /* unrecovered variant at 0xe98f50 */
                15_i64 => 711, /* unrecovered variant at 0xe98f50 */
                16_i64 => 713, /* unrecovered variant at 0xe98f50 */
                17_i64 => 715, /* unrecovered variant at 0xe98f50 */
                18_i64 => 717, /* unrecovered variant at 0xe98f50 */
                19_i64 => 719, /* unrecovered variant at 0xe98f50 */
                20_i64 => 721, /* unrecovered variant at 0xe98f50 */
                21_i64 => 723, /* unrecovered variant at 0xe98f50 */
                22_i64 => 725, /* unrecovered variant at 0xe98f50 */
                23_i64 => 727, /* unrecovered variant at 0xe98f50 */
                24_i64 => 729, /* unrecovered variant at 0xe98f50 */
                25_i64 => 731, /* unrecovered variant at 0xe98f50 */
                26_i64 => 733, /* unrecovered variant at 0xe98f50 */
                27_i64 => 735, /* unrecovered variant at 0xe98f50 */
                28_i64 => 737, /* unrecovered variant at 0xe98f50 */
                29_i64 => 739, /* unrecovered variant at 0xe98f50 */
                30_i64 => 741, /* unrecovered variant at 0xe98f50 */
                31_i64 => 743, /* unrecovered variant at 0xe98f50 */
                32_i64 => 745, /* unrecovered variant at 0xe98f50 */
                33_i64 => 747, /* unrecovered variant at 0xe98f50 */
                34_i64 => 749, /* unrecovered variant at 0xe98f50 */
                35_i64 => 751, /* unrecovered variant at 0xe98f50 */
                36_i64 => 753, /* unrecovered variant at 0xe98f50 */
                37_i64 => 755, /* unrecovered variant at 0xe98f50 */
                _ => 757, /* unrecovered default arm at 0xe98f50 */
            });
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(763);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(766);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(769);
        }
        687 => {
            return Some(688);
        }
        688 => {
            return Some(772);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(775);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(778);
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(781);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(784);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(788);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(791);
        }
        702 => {
            return Some(703);
        }
        703 => {
            return Some(794);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(797);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(800);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(803);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(806);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(809);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(812);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(815);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(818);
        }
        _ => None,
    }
}

// split-helper 19/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part18(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            return Some(821);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(824);
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(827);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(830);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(833);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(836);
        }
        732 => {
            return Some(733);
        }
        733 => {
            return Some(839);
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(842);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(845);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(848);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(851);
        }
        742 => {
            return Some(743);
        }
        743 => {
            return Some(854);
        }
        744 => {
            return Some(745);
        }
        745 => {
            return Some(857);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(860);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(863);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(866);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(869);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(872);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(758);
        }
        758 => {
            l.v83 = ((l.v6 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(1416_i64))));
            let _ = ((l.v83.wrapping_add(24_i64)), (l.v72 as i64));
            l.v84 = ((l.v83.wrapping_add(32_i64)) as u64);
            return Some(if ((l.v72 as i64) > (l.v84 as i64)) { 759 } else { 760 });
        }
        759 => {
            l.v84 = ((l.v72 as i64) as u64);
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part19(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            let _ = ((l.v83.wrapping_add(32_i64)), (l.v84 as i64));
            return Some(match l.v8 {
                0_i64 => 762, /* unrecovered variant at 0xe98f50 */
                1_i64 => 765, /* unrecovered variant at 0xe98f50 */
                2_i64 => 768, /* unrecovered variant at 0xe98f50 */
                3_i64 => 771, /* unrecovered variant at 0xe98f50 */
                4_i64 => 774, /* unrecovered variant at 0xe98f50 */
                5_i64 => 777, /* unrecovered variant at 0xe98f50 */
                6_i64 => 780, /* unrecovered variant at 0xe98f50 */
                7_i64 => 783, /* unrecovered variant at 0xe98f50 */
                8_i64 => 786, /* unrecovered variant at 0xe98f50 */
                9_i64 => 787, /* unrecovered variant at 0xe98f50 */
                10_i64 => 790, /* unrecovered variant at 0xe98f50 */
                11_i64 => 793, /* unrecovered variant at 0xe98f50 */
                12_i64 => 796, /* unrecovered variant at 0xe98f50 */
                13_i64 => 799, /* unrecovered variant at 0xe98f50 */
                14_i64 => 802, /* unrecovered variant at 0xe98f50 */
                15_i64 => 805, /* unrecovered variant at 0xe98f50 */
                16_i64 => 808, /* unrecovered variant at 0xe98f50 */
                17_i64 => 811, /* unrecovered variant at 0xe98f50 */
                18_i64 => 814, /* unrecovered variant at 0xe98f50 */
                19_i64 => 817, /* unrecovered variant at 0xe98f50 */
                20_i64 => 820, /* unrecovered variant at 0xe98f50 */
                21_i64 => 823, /* unrecovered variant at 0xe98f50 */
                22_i64 => 826, /* unrecovered variant at 0xe98f50 */
                23_i64 => 829, /* unrecovered variant at 0xe98f50 */
                24_i64 => 832, /* unrecovered variant at 0xe98f50 */
                25_i64 => 835, /* unrecovered variant at 0xe98f50 */
                26_i64 => 838, /* unrecovered variant at 0xe98f50 */
                27_i64 => 841, /* unrecovered variant at 0xe98f50 */
                28_i64 => 844, /* unrecovered variant at 0xe98f50 */
                29_i64 => 847, /* unrecovered variant at 0xe98f50 */
                30_i64 => 850, /* unrecovered variant at 0xe98f50 */
                31_i64 => 853, /* unrecovered variant at 0xe98f50 */
                32_i64 => 856, /* unrecovered variant at 0xe98f50 */
                33_i64 => 859, /* unrecovered variant at 0xe98f50 */
                34_i64 => 862, /* unrecovered variant at 0xe98f50 */
                35_i64 => 865, /* unrecovered variant at 0xe98f50 */
                36_i64 => 868, /* unrecovered variant at 0xe98f50 */
                37_i64 => 871, /* unrecovered variant at 0xe98f50 */
                _ => 874, /* unrecovered default arm at 0xe98f50 */
            });
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(763);
        }
        763 => {
            l.v82 = (0_i64 as u8);
            return Some(874);
        }
        764 => {
            return Some(765);
        }
        765 => {
            return Some(766);
        }
        766 => {
            l.v82 = (1_i64 as u8);
            return Some(874);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            l.v82 = (2_i64 as u8);
            return Some(874);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v82 = (3_i64 as u8);
            return Some(874);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(775);
        }
        775 => {
            l.v82 = (4_i64 as u8);
            return Some(874);
        }
        776 => {
            return Some(777);
        }
        777 => {
            return Some(778);
        }
        778 => {
            l.v82 = (5_i64 as u8);
            return Some(874);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            l.v82 = (6_i64 as u8);
            return Some(874);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(784);
        }
        784 => {
            l.v82 = (7_i64 as u8);
            return Some(874);
        }
        785 => {
            return Some(786);
        }
        786 => {
            return Some(787);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v82 = (8_i64 as u8);
            return Some(874);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            l.v82 = (9_i64 as u8);
            return Some(874);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            l.v82 = (10_i64 as u8);
            return Some(874);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v82 = (11_i64 as u8);
            return Some(874);
        }
        798 => {
            return Some(799);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part20(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            l.v82 = (12_i64 as u8);
            return Some(874);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(803);
        }
        803 => {
            l.v82 = (13_i64 as u8);
            return Some(874);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(806);
        }
        806 => {
            l.v82 = (14_i64 as u8);
            return Some(874);
        }
        807 => {
            return Some(808);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v82 = ((l.v292.wrapping_add(15_i64)) as u8);
            return Some(874);
        }
        810 => {
            return Some(811);
        }
        811 => {
            return Some(812);
        }
        812 => {
            l.v82 = ((l.v292.wrapping_add(18_i64)) as u8);
            return Some(874);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v82 = (21_i64 as u8);
            return Some(874);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(818);
        }
        818 => {
            l.v82 = (22_i64 as u8);
            return Some(874);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(821);
        }
        821 => {
            l.v82 = (23_i64 as u8);
            return Some(874);
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            l.v82 = (24_i64 as u8);
            return Some(874);
        }
        825 => {
            return Some(826);
        }
        826 => {
            return Some(827);
        }
        827 => {
            l.v82 = (25_i64 as u8);
            return Some(874);
        }
        828 => {
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            l.v82 = (26_i64 as u8);
            return Some(874);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v82 = (27_i64 as u8);
            return Some(874);
        }
        834 => {
            return Some(835);
        }
        835 => {
            return Some(836);
        }
        836 => {
            l.v82 = (28_i64 as u8);
            return Some(874);
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(839);
        }
        839 => {
            l.v82 = (29_i64 as u8);
            return Some(874);
        }
        _ => None,
    }
}

// split-helper 22/22 | addr=0xe98f50 | source=crates/kr-script/src/luau_vm.rs:2257 | blocks=840..877
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e98f50_part21(l: &mut LocalsE98F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_e94ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(842);
        }
        842 => {
            l.v82 = (30_i64 as u8);
            return Some(874);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            l.v82 = (31_i64 as u8);
            return Some(874);
        }
        846 => {
            return Some(847);
        }
        847 => {
            return Some(848);
        }
        848 => {
            l.v82 = (32_i64 as u8);
            return Some(874);
        }
        849 => {
            return Some(850);
        }
        850 => {
            return Some(851);
        }
        851 => {
            l.v82 = (33_i64 as u8);
            return Some(874);
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(854);
        }
        854 => {
            l.v82 = (34_i64 as u8);
            return Some(874);
        }
        855 => {
            return Some(856);
        }
        856 => {
            return Some(857);
        }
        857 => {
            l.v82 = (35_i64 as u8);
            return Some(874);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v82 = (36_i64 as u8);
            return Some(874);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(863);
        }
        863 => {
            l.v82 = (37_i64 as u8);
            return Some(874);
        }
        864 => {
            return Some(865);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v82 = (38_i64 as u8);
            return Some(874);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(869);
        }
        869 => {
            l.v82 = (39_i64 as u8);
            return Some(874);
        }
        870 => {
            return Some(871);
        }
        871 => {
            return Some(872);
        }
        872 => {
            l.v82 = (40_i64 as u8);
            return Some(874);
        }
        873 => {
            return Some(874);
        }
        874 => {
            let _ = sub_e94ed0(&[l.a1, 0_i64, ({ let _ = (0_i64, [(0_i64.wrapping_add((2_i64.wrapping_mul((l.v82 as i64)))))]); 0_i64 }), ({ let _ = (0_i64, [(0_i64.wrapping_add((2_i64.wrapping_mul((l.v82 as i64)))))]); 0_i64 }), 0_i64]);
            return None;
        }
        875 => {
            return Some(876);
        }
        876 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe98f50 | size=9746B | source=crates/kr-script/src/luau_vm.rs:2257
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e98f50(mut a1: i64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: i64) {
    let mut l = LocalsE98F50 {
        a1,
        a2,
        a3,
        a4,
        a5,
        p_src: 0_i64,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i8,
        v102: 0_u8,
        v103: 0_u8,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: false,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_u64,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0.0_f64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_u64,
        v14: 0_i32,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u128,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u8,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_u64,
        v153: 0_u128,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_u128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_u128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_u32,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u128,
        v174: 0_u64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_u128,
        v179: 0_u64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_u64,
        v182: 0_u64,
        v183: 0_u64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i8,
        v188: 0_u64,
        v189: 0_u64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_u64,
        v192: false,
        v193: false,
        v194: 0_u64,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i32,
        v201: 0.0_f64,
        v202: 0_u64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_u64,
        v21: 0_i64,
        v210: 0_u64,
        v211: 0_u64,
        v212: 0_u64,
        v213: 0_u64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_u64,
        v221: 0_u64,
        v222: 0_i64,
        v223: 0_u64,
        v224: 0_u64,
        v225: 0_u64,
        v226: 0_u64,
        v227: 0_u64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_u64,
        v254: 0_i8,
        v255: 0_i8,
        v256: 0_u64,
        v257: 0.0_f64,
        v258: 0_u8,
        v259: 0_u8,
        v26: 0_i64,
        v260: 0_i32,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_u32,
        v265: 0_i8,
        v266: 0_i8,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_u64,
        v274: 0_u64,
        v275: 0_u128,
        v277: 0_i128,
        v278: 0_i64,
        v28: 0_i64,
        v280: 0.0_f64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i32,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_u64,
        v288: 0_u64,
        v289: 0_u64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v294: 0_i128,
        v295: 0_i64,
        v297: 0_i64,
        v298: 0_i32,
        v299: 0_i16,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_i64,
        v305: 0_i128,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_u32,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i128,
        v314: 0_i32,
        v315: 0_u64,
        v316: 0_u64,
        v317: 0_u64,
        v318: 0_i64,
        v319: 0_u64,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_u8,
        v40: 0_u8,
        v41: 0_u64,
        v42: 0_u8,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_u8,
        v46: 0_i8,
        v47: 0_u8,
        v48: 0_i64,
        v49: 0_i128,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_u64,
        v70: false,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0.0_f64,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_u8,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_u32,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_u8,
        v94: 0_u8,
        v95: 0_u64,
        v96: 0_u8,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e98f50_part0(&mut l, _pc),
            1 => sub_e98f50_part1(&mut l, _pc),
            2 => sub_e98f50_part2(&mut l, _pc),
            3 => sub_e98f50_part3(&mut l, _pc),
            4 => sub_e98f50_part4(&mut l, _pc),
            5 => sub_e98f50_part5(&mut l, _pc),
            6 => sub_e98f50_part6(&mut l, _pc),
            7 => sub_e98f50_part7(&mut l, _pc),
            8 => sub_e98f50_part8(&mut l, _pc),
            9 => sub_e98f50_part9(&mut l, _pc),
            10 => sub_e98f50_part10(&mut l, _pc),
            11 => sub_e98f50_part11(&mut l, _pc),
            12 => sub_e98f50_part12(&mut l, _pc),
            13 => sub_e98f50_part13(&mut l, _pc),
            14 => sub_e98f50_part14(&mut l, _pc),
            15 => sub_e98f50_part15(&mut l, _pc),
            16 => sub_e98f50_part16(&mut l, _pc),
            17 => sub_e98f50_part17(&mut l, _pc),
            18 => sub_e98f50_part18(&mut l, _pc),
            19 => sub_e98f50_part19(&mut l, _pc),
            20 => sub_e98f50_part20(&mut l, _pc),
            21 => sub_e98f50_part21(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8b030 | size=87B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b030(mut a1: i64) {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(1_i64));
                v3 = (a1.wrapping_add(2_i64));
                _pc = if (v3 != 0_i64) { 1 } else { 4 };
            }
            1 => {
                v4 = (a1.wrapping_add(1_i64));
                _pc = 2;
            }
            2 => {
                let _ = sub_e8b330(&[v4]);
                v4 = (v4 as i64).wrapping_add(32_i64);
                v3 = (v3 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v3 != 0_i64) { 2 } else { 3 };
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if (a1 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = free(&[v2]);
                _pc = 6;
            }
            6 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8b090 | size=667B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b090(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: u32, mut a5: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: u32 = 0_u32;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i8 = 0_i8;
    let mut v8: u32 = 0_u32;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4a200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8bb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8bd70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8c8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a5 == 0_i64) { 1 } else { 4 };
            }
            1 => {
                let _ = ((a1.wrapping_add(8_i64)), ("value too large".as_ptr() as i64));
                let _ = ((a1.wrapping_add(16_i64)), 16_i64);
                _pc = 2;
            }
            2 => {
                let _ = (a1, -1_i64);
                return;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v8 = ((a3 as i64) as u32);
                let _ = ((a5.wrapping_neg()).wrapping_neg());
                _pc = if (sub_1e472d0(&[a2, (a3 as i64)]) != 7_i64) { 5 } else { 7 };
            }
            5 => {
                let _ = sub_e8bb40(&[a1, a2, (v8 as i64), a5]);
                return;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = if (((a4 as i64) > 399_i64) || (sub_1e46ef0(&[a2, 4_i64]) == 0_i64)) { 8 } else { 10 };
            }
            8 => {
                let _ = ((a1.wrapping_add(8_i64)), ("value nested too deep".as_ptr() as i64));
                let _ = ((a1.wrapping_add(16_i64)), 22_i64);
                _pc = 2;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (((v8 as i64) & 2147483648_i64) != 0_i64) { 11 } else { 12 };
            }
            11 => {
                v8 = ((v8 as i64).wrapping_add((sub_1e47030(&[a2]).wrapping_add(1_i64))) as u32);
                _pc = 12;
            }
            12 => {
                v28 = sub_1e47ab0(&[a2, (v8 as i64)]);
                v23 = 0_i64;
                ptr = 0_i64;
                v25 = (0_i64 as i128);
                v26 = 0_i64;
                v27 = 0_i64;
                v29 = (1_i64 as i8);
                let _ = sub_1e490f0(&[a2]);
                v10 = (((a4 as i64).wrapping_add(1_i64)) as u32);
                _pc = 13;
            }
            13 => {
                _pc = if true { 14 } else { 24 };
            }
            14 => {
                _pc = if (sub_1e4a200(&[a2, (v8 as i64)]) == 0_i64) { 15 } else { 17 };
            }
            15 => {
                let _ = sub_e8bd70(&[a1, v23, a2, (v8 as i64)]);
                return;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_e8b090(&[a1, a2, 4294967295_i64, (v10 as i64), a5]);
                _pc = if (a1 == 255_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 24;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = sub_e8c8f0(&[v23, a2, a1]);
                let _ = sub_1e492a0(&[a2, 4294967294_i64, v13, v14]);
                _pc = if (a5 == 0_i64) { 21 } else { 23 };
            }
            21 => {
                let _ = sub_1e492a0(&[a2, 4294967294_i64, v15, v16]);
                let _ = ((a1.wrapping_add(8_i64)), ("value too large".as_ptr() as i64));
                let _ = ((a1.wrapping_add(16_i64)), 16_i64);
                let _ = (a1, -1_i64);
                _pc = 25;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 13;
            }
            24 => {
                let _ = sub_1e492a0(&[a2, 4294967293_i64, v11, v12]);
                _pc = 25;
            }
            25 => {
                v17 = ptr;
                v18 = (v25 as i64);
                _pc = if ((v25 as i64) != 0_i64) { 26 } else { 29 };
            }
            26 => {
                v19 = (ptr.wrapping_add(8_i64));
                _pc = 27;
            }
            27 => {
                let _ = sub_e8b330(&[v19]);
                v19 = (v19 as i64).wrapping_add(40_i64);
                v18 = (v18 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v18 != 0_i64) { 27 } else { 28 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if (v23 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = free(&[v17]);
                _pc = 31;
            }
            31 => {
                v20 = v26;
                v21 = v27;
                _pc = if (v27 != 0_i64) { 32 } else { 37 };
            }
            32 => {
                v22 = (v26.wrapping_add(24_i64));
                _pc = 33;
            }
            33 => {
                _pc = if ((v22.wrapping_sub(3_i64)) != 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = free(&[(v22.wrapping_sub(2_i64))]);
                _pc = 35;
            }
            35 => {
                let _ = sub_e8b330(&[v22]);
                v22 = (v22 as i64).wrapping_add(7_i64);
                v21 = (v21 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v21 != 0_i64) { 33 } else { 36 };
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = if (((v25 as i64).wrapping_add(1_i64)) != 0_i64) { 38 } else { 39 };
            }
            38 => {
                let _ = free(&[v20]);
                _pc = 39;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8b330 | size=190B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b330(mut a1: i64) {
    let mut v1: u32 = 0_u32;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (a1 as u32);
                _pc = if ((v1 as i64) >= 3_i64) { 1 } else { 22 };
            }
            1 => {
                _pc = if ((v1 as i64) == 3_i64) { 2 } else { 5 };
            }
            2 => {
                _pc = if ((a1.wrapping_add(1_i64)) != 0_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = free(&[(a1.wrapping_add(2_i64))]);
                _pc = 4;
            }
            4 => {
                _pc = 21;
            }
            5 => {
                _pc = if ((v1 as i64) == 4_i64) { 6 } else { 11 };
            }
            6 => {
                v2 = (a1.wrapping_add(2_i64));
                v3 = a1;
                v4 = (a1.wrapping_add(3_i64));
                _pc = if (v4 != 0_i64) { 7 } else { 10 };
            }
            7 => {
                v5 = (a1.wrapping_add(2_i64));
                _pc = 8;
            }
            8 => {
                let _ = sub_e8b330(&[v5]);
                v5 = (v5 as i64).wrapping_add(32_i64);
                v4 = (v4 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v4 != 0_i64) { 8 } else { 9 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 18;
            }
            11 => {
                v2 = (a1.wrapping_add(2_i64));
                v3 = a1;
                v6 = (a1.wrapping_add(3_i64));
                _pc = if (v6 != 0_i64) { 12 } else { 17 };
            }
            12 => {
                v7 = (v2.wrapping_add(24_i64));
                _pc = 13;
            }
            13 => {
                _pc = if ((v7.wrapping_sub(3_i64)) != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = free(&[(v7.wrapping_sub(2_i64))]);
                _pc = 15;
            }
            15 => {
                let _ = sub_e8b330(&[v7]);
                v7 = (v7 as i64).wrapping_add(7_i64);
                v6 = (v6 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v6 != 0_i64) { 13 } else { 16 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if ((v3.wrapping_add(1_i64)) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = free(&[v2]);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8b4e0 | size=623B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b4e0(mut a1: i64, mut a2: i64, mut a3: u32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u32 = 0_u32;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: u32 = 0_u32;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i8 = 0_i8;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b4e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a3 as i64) > 402_i64) || (sub_1e46ef0(&[a1, 4_i64]) == 0_i64)) { 1 } else { 3 };
            }
            1 => {
                return sub_1e490f0(&[a1]);
            }
            2 => {
                _pc = 3;
            }
            3 => {
                _pc = match a2 {
                    0_i64 => 5, /* unrecovered variant at 0xe8b4e0 */
                    1_i64 => 7, /* unrecovered variant at 0xe8b4e0 */
                    2_i64 => 9, /* unrecovered variant at 0xe8b4e0 */
                    3_i64 => 11, /* unrecovered variant at 0xe8b4e0 */
                    4_i64 => 16, /* unrecovered variant at 0xe8b4e0 */
                    5_i64 => 25, /* unrecovered variant at 0xe8b4e0 */
                    _ => 36, /* unrecovered default arm at 0xe8b4e0 */
                };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                return sub_1e490f0(&[a1]);
            }
            6 => {
                _pc = 7;
            }
            7 => {
                return sub_1e49860(&[a1, (a2.wrapping_add(1_i64))]);
            }
            8 => {
                _pc = 9;
            }
            9 => {
                return sub_1e49430(&[a1, (a2.wrapping_add(8_i64))]);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v15 = (a2.wrapping_add(24_i64));
                _pc = if (v15 != 0_i64) { 12 } else { 13 };
            }
            12 => {
                v16 = (a2.wrapping_add(16_i64));
                _pc = 14;
            }
            13 => {
                v16 = 0_i64;
                _pc = 14;
            }
            14 => {
                let _ = sub_1e49620(&[a1, v16, v15]);
                return sub_1e478b0(&[a1, 4294967295_i64, 0_i64]);
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v7 = (a2.wrapping_add(24_i64));
                let _ = sub_1e49d90(&[a1, v7, 0_i64]);
                v9 = 4294967296_i64;
                v10 = (a2.wrapping_add(16_i64));
                v11 = (((a3 as i64).wrapping_add(1_i64)) as u32);
                v12 = (32_i64.wrapping_mul(v7));
                v13 = (0_i64 as u64);
                _pc = 17;
            }
            17 => {
                _pc = if (v12 != 0_i64) { 18 } else { 23 };
            }
            18 => {
                let _ = sub_e8b4e0(&[a1, v10, (v11 as i64)]);
                v14 = (v9 as u64);
                _pc = if ((v13 as i64) >= 2147483647_i64) { 19 } else { 20 };
            }
            19 => {
                v14 = (513_i64 as u64);
                _pc = 20;
            }
            20 => {
                _pc = if (((v14 as i64) & 1_i64) != 0_i64) { 21 } else { 22 };
            }
            21 => {
                v25 = ((((((v14 as i64) as u64) >> 8) as u8) as i64) as i8);
                let _ = sub_172770(&[0_i64, 37_i64, (v25 as i64), 0_i64, 0_i64]);
                _pc = 22;
            }
            22 => {
                v10 = (v10 as i64).wrapping_add(32_i64);
                v9 = (v9 as i64).wrapping_add(4294967296_i64);
                v12 = (v12 as i64).wrapping_sub(32_i64);
                v13 = (v13 as i64).wrapping_add(1_i64) as u64;
                let _ = sub_1e48510(&[a1, 4294967294_i64, ((((v14 as i64) as u64) >> 32) as i64)]);
                _pc = 17;
            }
            23 => {
                v24 = a1;
                v18 = 0_i64;
                _pc = 33;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v17 = (a2.wrapping_add(24_i64));
                let _ = sub_1e49d90(&[a1, 0_i64, v17]);
                v18 = (a2.wrapping_add(16_i64));
                _pc = if (v17 != 0_i64) { 26 } else { 32 };
            }
            26 => {
                v27 = v17;
                v19 = (56_i64.wrapping_mul(v17));
                v20 = (((a3 as i64).wrapping_add(1_i64)) as u32);
                v26 = v18;
                v21 = (v18.wrapping_add(24_i64));
                _pc = 27;
            }
            27 => {
                v22 = (v21.wrapping_sub(8_i64));
                _pc = if (v22 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                v23 = (v21.wrapping_sub(16_i64));
                _pc = 30;
            }
            29 => {
                v23 = 0_i64;
                v22 = 0_i64;
                _pc = 30;
            }
            30 => {
                let _ = sub_1e49620(&[a1, v23, v22]);
                let _ = sub_1e478b0(&[a1, 4294967295_i64, 0_i64]);
                let _ = sub_e8b4e0(&[a1, v21, (v20 as i64)]);
                let _ = sub_1e48440(&[a1, 4294967293_i64]);
                v21 = (v21 as i64).wrapping_add(56_i64);
                v19 = (v19 as i64).wrapping_sub(56_i64);
                _pc = if (v19 != 0_i64) { 27 } else { 31 };
            }
            31 => {
                result = sub_e8b990(&[a1, v26, v27]);
                _pc = 34;
            }
            32 => {
                v24 = a1;
                v8 = 0_i64;
                _pc = 33;
            }
            33 => {
                result = sub_e8b990(&[v24, v18, v8]);
                _pc = 34;
            }
            34 => {
                _pc = 36;
            }
            35 => {
                _pc = 36;
            }
            36 => {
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

// evidence=ida-playable | addr=0xe8b750 | size=574B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b750(mut a1: i64, mut a2: u32) -> i8 {
    let mut v10: u64 = 0_u64;
    let mut v11: u8 = 0_u8;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i8 = 0_i8;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: i32 = 0_i32;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1583b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = a1;
                _pc = if (a1 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return (0_i64 as i8);
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v4 = (a1.wrapping_add(8_i64));
                v5 = (v4.wrapping_add(7_i64));
                v6 = 0_i64;
                v7 = v4;
                v8 = v2;
                _pc = 4;
            }
            4 => {
                v9 = (4_i64.wrapping_mul((v8.wrapping_add(27_i64))));
                v10 = (-1_i64 as u64);
                _pc = 5;
            }
            5 => {
                _pc = if (v9 == 0_i64) { 6 } else { 12 };
            }
            6 => {
                v10 = ((v8.wrapping_add(27_i64)) as u64);
                _pc = 7;
            }
            7 => {
                _pc = if (0_i64 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                return (0_i64 as i8);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v8 = (v8.wrapping_add(((v10 as i64).wrapping_add(7_i64))));
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                v5 = (((((v5 as i64) >> 8) << 8) | (((v5.wrapping_add(7_i64)) as u8) as i64)));
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v11 = (((if ((a2 as i64) > (v8.wrapping_add(((v10 as i64).wrapping_add(3_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a2 as i64) < (v8.wrapping_add(((v10 as i64).wrapping_add(3_i64))))) { 1_i64 } else { 0_i64 }))) as u8);
                v10 = (v10 as i64).wrapping_add(1_i64) as u64;
                v9 = (v9 as i64).wrapping_sub(4_i64);
                _pc = if ((v11 as i64) == 1_i64) { 5 } else { 13 };
            }
            13 => {
                _pc = if ((v11 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 7;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v30 = (0_i64 as i8);
                _pc = if (v7 != 0_i64) { 17 } else { 36 };
            }
            17 => {
                v13 = (v8.wrapping_add(((v10 as i64).wrapping_add(7_i64))));
                v14 = (v7.wrapping_sub(1_i64));
                _pc = if (v7 != 1_i64) { 18 } else { 27 };
            }
            18 => {
                v10 = ((v4.wrapping_sub((v6.wrapping_sub(2_i64)))) as u64);
                _pc = if ((v14 & 7_i64) != 0_i64) { 19 } else { 22 };
            }
            19 => {
                v5 = ((v5 & 7_i64).wrapping_neg());
                v15 = 1_i64;
                _pc = 20;
            }
            20 => {
                v13 = (v13.wrapping_add(((8_i64.wrapping_mul((v13.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v16 = (v5.wrapping_add((0_i64.wrapping_add(1_i64))));
                _pc = if (v16 != 1_i64) { 20 } else { 21 };
            }
            21 => {
                v14 = (v7.wrapping_sub(v15));
                _pc = 22;
            }
            22 => {
                _pc = if ((v10 as i64) >= 7_i64) { 23 } else { 26 };
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v17 = (v13.wrapping_add(((8_i64.wrapping_mul((v13.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v18 = (v17.wrapping_add(((8_i64.wrapping_mul((v17.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v19 = (v18.wrapping_add(((8_i64.wrapping_mul((v18.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v20 = (v19.wrapping_add(((8_i64.wrapping_mul((v19.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v21 = (v20.wrapping_add(((8_i64.wrapping_mul((v20.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v22 = (v21.wrapping_add(((8_i64.wrapping_mul((v21.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v23 = (v22.wrapping_add(((8_i64.wrapping_mul((v22.wrapping_add(54_i64)))).wrapping_add(56_i64))));
                v5 = (v23.wrapping_add(54_i64));
                v13 = (v23.wrapping_add(((8_i64.wrapping_mul(v5)).wrapping_add(56_i64))));
                v14 = (v14 as i64).wrapping_sub(8_i64);
                _pc = if (v14 != 0_i64) { 24 } else { 25 };
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v24 = ((v13.wrapping_add(54_i64)).wrapping_sub(1_i64));
                v31 = v13;
                v32 = 0_i64;
                v33 = (v24 as u64);
                let _ = sub_1583b50(&[(v34 as i64), v31, (v30 as i64), v5, (v10 as i64), (v11 as i64)]);
                v25 = v35;
                v26 = ((v37 as i64) as u64);
                _pc = if ((v37 as i64) >= (v35.wrapping_add(27_i64))) { 28 } else { 31 };
            }
            28 => {
                v27 = v36;
                _pc = 29;
            }
            29 => {
                v26 = ((v25.wrapping_add(26_i64)) as u64);
                v25 = v25;
                v27 = (v27 as i64).wrapping_add(1_i64) as i64;
                _pc = if ((v26 as i64) >= (v25.wrapping_add(27_i64))) { 29 } else { 30 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = ((v25.wrapping_add(((v26 as i64).wrapping_add(2_i64)))), (v34 as i64));
                let _ = (((a1.wrapping_add(16_i64)).wrapping_neg()).wrapping_neg());
                _pc = if ((v30 as i64) != 1_i64) { 32 } else { 34 };
            }
            32 => {
                return (1_i64 as i8);
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 38;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v31 = v8;
                v32 = 0_i64;
                v33 = ((v10 as i64) as u64);
                let _ = sub_1583b50(&[(v34 as i64), v31, (v30 as i64), v5, (v10 as i64), (v11 as i64)]);
                let _ = (((a1.wrapping_add(16_i64)).wrapping_neg()).wrapping_neg());
                _pc = if ((v30 as i64) == 1_i64) { 37 } else { 41 };
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = if (v4 == 0_i64) { 39 } else { 40 };
            }
            39 => {
                let _ = sub_172620(&[0_i64, 33_i64, 0_i64]);
                _pc = 40;
            }
            40 => {
                v29 = (v2.wrapping_add(7_i64));
                let _ = (a1, v29);
                let _ = ((a1.wrapping_add(8_i64)), (v4.wrapping_sub(1_i64)));
                let _ = (v29, 0_i64);
                let _ = free(&[v2]);
                _pc = 41;
            }
            41 => {
                return (1_i64 as i8);
            }
            42 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xe8b990 | size=424B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8b990(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i8 = 0_i8;
    let mut v19: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v19 = a2;
    result = sub_1e46ef0(&[a1, 4_i64]);
    if (result != 0_i64) {
        if (sub_1e49a90(&[a1, 4293965296_i64, ("krs_ord".as_ptr() as i64)]) == 7_i64) {
            let _ = sub_1e49350(&[a1, 4294967294_i64]);
            if (v19 != 0_i64) {
                let _ = sub_1e49d90(&[a1, a3, 0_i64]);
                v8 = 4294967296_i64;
                v9 = (56_i64.wrapping_mul(a3));
                v10 = 0_i64;
                v11 = (0_i64 as u64);
                v12 = v19;
                while (v9 != v10) {
                    v13 = (v12.wrapping_add(16_i64));
                    if (v13 != 0_i64) {
                        v14 = (v19.wrapping_add((v10.wrapping_add(8_i64))));
                    } else {
                        v14 = 0_i64;
                        v13 = 0_i64;
                    }
                    let _ = sub_1e49620(&[a1, v14, v13]);
                    let _ = sub_1e478b0(&[a1, 4294967295_i64, 0_i64]);
                    v15 = (v8 as u64);
                    if ((v11 as i64) >= 2147483647_i64) {
                        v15 = (513_i64 as u64);
                    }
                    if (((v15 as i64) & 1_i64) != 0_i64) {
                        v18 = ((((((v15 as i64) as u64) >> 8) as u8) as i64) as i8);
                        let _ = sub_172770(&[0_i64, 37_i64, (v18 as i64), 0_i64, 0_i64]);
                    }
                    v12 = (v12 as i64).wrapping_add(56_i64);
                    v8 = (v8 as i64).wrapping_add(4294967296_i64);
                    v10 = (v10 as i64).wrapping_add(56_i64);
                    v11 = (v11 as i64).wrapping_add(1_i64) as u64;
                    let _ = sub_1e48510(&[a1, 4294967294_i64, ((((v15 as i64) as u64) >> 32) as i64)]);
                }
            } else {
                let _ = sub_1e49860(&[a1, 1_i64]);
            }
            let _ = sub_1e48440(&[a1, 4294967293_i64]);
            return sub_1e492a0(&[a1, 4294967294_i64, v16, v17]);
        } else {
            return sub_1e492a0(&[a1, 4294967294_i64, v6, v7]);
        }
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xe8bcc0 | size=164B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8bcc0(mut a1: i64) {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(1_i64));
                v3 = (a1.wrapping_add(2_i64));
                _pc = if (v3 != 0_i64) { 1 } else { 4 };
            }
            1 => {
                v4 = (v2.wrapping_add(1_i64));
                _pc = 2;
            }
            2 => {
                let _ = sub_e8b330(&[v4]);
                v4 = (v4 as i64).wrapping_add(5_i64);
                v3 = (v3 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v3 != 0_i64) { 2 } else { 3 };
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if (a1 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = free(&[v2]);
                _pc = 6;
            }
            6 => {
                v5 = (a1.wrapping_add(4_i64));
                v6 = (a1.wrapping_add(5_i64));
                _pc = if (v6 != 0_i64) { 7 } else { 12 };
            }
            7 => {
                v7 = (v5.wrapping_add(3_i64));
                _pc = 8;
            }
            8 => {
                _pc = if ((v7.wrapping_sub(3_i64)) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = free(&[(v7.wrapping_sub(2_i64))]);
                _pc = 10;
            }
            10 => {
                let _ = sub_e8b330(&[v7]);
                v7 = (v7 as i64).wrapping_add(7_i64);
                v6 = (v6 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v6 != 0_i64) { 8 } else { 11 };
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = if ((a1.wrapping_add(3_i64)) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = free(&[v5]);
                _pc = 14;
            }
            14 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe8edc0 | size=873B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8edc0(mut a1: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v2: i32 = 0_i32;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: u8 = 0_u8;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: u8 = 0_u8;
    let mut v7: i32 = 0_i32;
    let mut v8: i32 = 0_i32;
    let mut v9: u32 = 0_u32;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v12 = (1_i64 as i32);
    if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) {
        let _ = ((v22.wrapping_add(0_i64)), (v12 as i64));
        let _ = ((v22.wrapping_add(1_i64)), 0_i64);
        let _ = sub_30d440(&[v23, 0_i64, v22]);
        let _ = sub_e85060(&[a1, v23]);
    }
    v6 = (__readfsbyte(&[4294964257_i64]) as u8);
    if ((v6 as i64) == 2_i64) {
        let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v2 as i64), (v3 as i64), (v4 as i64), (v5 as i64)]);
    }
    if ((v6 as i64) == 255_i64) {
        let _ = sub_225610(&[0_i64]);
    }
    v7 = ((v2 as i64) as i32);
    let _ = ({ let _ = v23; __readfsqword(&[4294964216_i64]) });
    v8 = ((v23.wrapping_add(0_i64)) as i32);
    if ((v23.wrapping_add(0_i64)) == 2_i64) {
        let _ = sub_1e490f0(&[a1]);
    } else {
        v21 = ((v23.wrapping_add(4_i64)) as f64);
        v20 = ((v23.wrapping_add(5_i64)) as f64);
        v19 = ((v23.wrapping_add(6_i64)) as f64);
        v18 = ((v23.wrapping_add(7_i64)) as f64);
        v17 = ((v23.wrapping_add(8_i64)) as f64);
        v16 = ((v23.wrapping_add(9_i64)) as f64);
        v9 = ((v24 as i64) as u32);
        v15 = ((v23.wrapping_add(10_i64)) as f64);
        v14 = ((v23.wrapping_add(1_i64)) as f64);
        v10 = (v23.wrapping_add(2_i64));
        v13 = ((v23.wrapping_add(3_i64)) as f64);
        let _ = sub_1e49d90(&[a1, 0_i64, 10_i64]);
        let _ = sub_1e49430(&[a1, (v7 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("id".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v21 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("x".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v20 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("y".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v19 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("z".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v18 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("sx".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v17 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("sy".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v16 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("sz".as_ptr() as i64)]);
        let _ = sub_1e49430(&[a1, (v15 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("health".as_ptr() as i64)]);
        let _ = sub_1e49860(&[a1, (v9 as i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("active".as_ptr() as i64)]);
        let _ = sub_1e49860(&[a1, ((v9 as i64) ^ 1_i64)]);
        let _ = sub_1e48340(&[a1, 4294967294_i64, ("destroyed".as_ptr() as i64)]);
        if ((v8 as i64) == 1_i64) {
            let _ = sub_1e49430(&[a1, (v14 as i64)]);
            let _ = sub_1e48340(&[a1, 4294967294_i64, ("interface".as_ptr() as i64)]);
        }
        if (v10 != 0_i64) {
            let _ = sub_1e49430(&[a1, (v13 as i64)]);
            let _ = sub_1e48340(&[a1, 4294967294_i64, ("sid".as_ptr() as i64)]);
        }
    }
    return 1_i64;
    0_i64
}

// evidence=ida-playable | addr=0xe8f130 | size=336B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8f130(mut a1: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i32 = 0_i32;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v2: u32 = 0_u32;
    let mut v3: u32 = 0_u32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: i32 = 0_i32;
    let mut v7: i32 = 0_i32;
    let mut v8: u8 = 0_u8;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v11 = (1_i64 as i32);
    if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) {
        let _ = ((v13.wrapping_add(0_i64)), (v11 as i64));
        let _ = ((v13.wrapping_add(1_i64)), 0_i64);
        let _ = sub_30d440(&[v12, 0_i64, v13]);
        let _ = sub_e85060(&[a1, v12]);
    }
    v3 = ((v2 as i64) as u32);
    if (sub_1e472d0(&[a1, 2_i64]) != 1_i64) {
        v10 = malloc(&[34_i64]);
        if (v10 == 0_i64) {
            let _ = sub_16c973(&[1_i64, 34_i64]);
        }
        let _ = qmemcpy(&[v10, ("bad argument #2 (boolean expected)".as_ptr() as i64), 34_i64]);
        let _ = ((v12.wrapping_add(0_i64)), 34_i64);
        let _ = ((v12.wrapping_add(1_i64)), v10);
        let _ = ((v12.wrapping_add(2_i64)), 34_i64);
        let _ = sub_e85060(&[a1, v12]);
    }
    v4 = (sub_1e47790(&[a1, 2_i64]) as i32);
    v8 = (__readfsbyte(&[4294964257_i64]) as u8);
    if ((v8 as i64) == 2_i64) {
        let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v5 as i64), 2_i64, (v6 as i64), (v7 as i64)]);
    }
    if ((v8 as i64) == 255_i64) {
        let _ = sub_225610(&[0_i64]);
    }
    let _ = ({ let _ = __readfsqword(&[4294964216_i64]); ({ let _ = (v3 as i64); (if ((v4 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) }) });
    return 0_i64;
    0_i64
}

// evidence=ida-playable | addr=0xe8f280 | size=263B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8f280(mut a1: i64) -> i64 {
    let mut v11: i32 = 0_i32;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v2: u32 = 0_u32;
    let mut v3: u32 = 0_u32;
    let mut v4: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v6: i32 = 0_i32;
    let mut v7: u32 = 0_u32;
    let mut v8: i64 = 0_i64;
    let mut v9: i32 = 0_i32;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v11 = (1_i64 as i32);
                _pc = if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 11;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v3 = ((v2 as i64) as u32);
                _pc = if (sub_1e472d0(&[a1, 2_i64]) > 0_i64) { 4 } else { 12 };
            }
            4 => {
                v11 = (2_i64 as i32);
                _pc = if ((sub_e84e90(&[a1, 2_i64]) & 1_i64) != 0_i64) { 5 } else { 10 };
            }
            5 => {
                v4 = (v7 as i64);
                v8 = 1_i64;
                v9 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v9 as i64) != 2_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 16;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), v8, v4, (v5 as i64), (v6 as i64)]);
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = ((v12.wrapping_add(0_i64)), (v11 as i64));
                let _ = ((v12.wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[v13, 0_i64, v12]);
                let _ = sub_e85060(&[a1, v13]);
                _pc = 12;
            }
            12 => {
                v8 = 0_i64;
                v9 = (__readfsbyte(&[4294964257_i64]) as i32);
                _pc = if ((v9 as i64) == 2_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 9;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v9 as i64) == 255_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = ({ let _ = __readfsqword(&[4294964216_i64]); ({ let _ = (v3 as i64); ({ let _ = v8; v4 }) }) });
                return 0_i64;
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe8f660 | size=1489B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8f660(mut a1: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut v10: f64 = 0.0_f64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v15: u32 = 0_u32;
    let mut v16: u32 = 0_u32;
    let mut v17: u32 = 0_u32;
    let mut v18: u32 = 0_u32;
    let mut v19: i32 = 0_i32;
    let mut v2: i32 = 0_i32;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v3: i32 = 0_i32;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: f64 = 0.0_f64;
    let mut v33: i64 = 0_i64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v4: i32 = 0_i32;
    let mut v40: f64 = 0.0_f64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: i32 = 0_i32;
    let mut v47: i32 = 0_i32;
    let mut v48: u8 = 0_u8;
    let mut v49: u8 = 0_u8;
    let mut v5: i32 = 0_i32;
    let mut v50: u8 = 0_u8;
    let mut v51: u8 = 0_u8;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v6: u8 = 0_u8;
    let mut v7: i32 = 0_i32;
    let mut v8: i32 = 0_i32;
    let mut v9: i32 = 0_i32;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                v19 = (1_i64 as i32);
                _pc = if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = (v33, (v19 as i64));
                let _ = (0_i64, 0_i64);
                let _ = sub_30d440(&[v52, 0_i64, v33]);
                let _ = sub_e85060(&[a1, v52]);
                _pc = 2;
            }
            2 => {
                v6 = (__readfsbyte(&[4294964257_i64]) as u8);
                _pc = if ((v6 as i64) == 2_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v2 as i64), (v3 as i64), (v4 as i64), (v5 as i64)]);
                _pc = 4;
            }
            4 => {
                _pc = if ((v6 as i64) == 255_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v7 = ((v2 as i64) as i32);
                let _ = ({ let _ = v33; __readfsqword(&[4294964216_i64]) });
                _pc = if ((v51 as i64) == 2_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_1e490f0(&[a1]);
                _pc = 16;
            }
            8 => {
                v15 = ((v51 as i64) as u32);
                v20 = (v33 as f64);
                v21 = (0_i64 as f64);
                v22 = ((v35 as i64) as f64);
                v23 = ((v36 as i64) as f64);
                v24 = ((v37 as i64) as f64);
                v25 = ((v38 as i64) as f64);
                v26 = ((v39 as i64) as f64);
                v27 = ((v40 as i64) as f64);
                v28 = ((v41 as i64) as f64);
                v29 = ((v42 as i64) as f64);
                v30 = ((v43 as i64) as f64);
                v31 = ((v44 as i64) as f64);
                v32 = ((v45 as i64) as f64);
                v8 = ((v46 as i64) as i32);
                v9 = ((v47 as i64) as i32);
                v18 = ((v48 as i64) as u32);
                v17 = ((v49 as i64) as u32);
                v16 = ((v50 as i64) as u32);
                let _ = sub_1e49d90(&[a1, 0_i64, 20_i64]);
                v10 = ((v8 as i64) as f64);
                let _ = ((v52.wrapping_add(0_i64)), 0_i64);
                let _ = ((v52.wrapping_add(1_i64)), 16_i64);
                let _ = ((v52.wrapping_add(2_i64)), ("id".as_ptr() as i64));
                let _ = ((v52.wrapping_add(3_i64)), 3_i64);
                v11 = v53;
                let _ = ((v53.wrapping_add(0_i64)), (v7 as i64));
                let _ = ((v53.wrapping_add(1_i64)), ("x".as_ptr() as i64));
                let _ = ((v53.wrapping_add(2_i64)), 2_i64);
                let _ = ((v53.wrapping_add(3_i64)), (v20 as i64));
                let _ = ((v53.wrapping_add(4_i64)), ("y".as_ptr() as i64));
                let _ = ((v53.wrapping_add(5_i64)), 2_i64);
                let _ = ((v53.wrapping_add(6_i64)), (v21 as i64));
                let _ = ((v53.wrapping_add(7_i64)), ("z".as_ptr() as i64));
                let _ = ((v53.wrapping_add(8_i64)), 2_i64);
                let _ = ((v53.wrapping_add(9_i64)), (v22 as i64));
                let _ = ((v53.wrapping_add(10_i64)), ("vx".as_ptr() as i64));
                let _ = ((v53.wrapping_add(11_i64)), 3_i64);
                let _ = ((v53.wrapping_add(12_i64)), (v23 as i64));
                let _ = ((v53.wrapping_add(13_i64)), ("vy".as_ptr() as i64));
                let _ = ((v53.wrapping_add(14_i64)), 3_i64);
                let _ = ((v53.wrapping_add(15_i64)), (v24 as i64));
                let _ = ((v53.wrapping_add(16_i64)), ("vz".as_ptr() as i64));
                let _ = ((v53.wrapping_add(17_i64)), 3_i64);
                let _ = ((v53.wrapping_add(18_i64)), (v25 as i64));
                let _ = ((v53.wrapping_add(19_i64)), 0_i64);
                let _ = ((v53.wrapping_add(20_i64)), 4_i64);
                let _ = ((v53.wrapping_add(21_i64)), (v26 as i64));
                let _ = ((v53.wrapping_add(22_i64)), ("pitch".as_ptr() as i64));
                let _ = ((v53.wrapping_add(23_i64)), 6_i64);
                let _ = ((v53.wrapping_add(24_i64)), (v27 as i64));
                let _ = ((v53.wrapping_add(25_i64)), ("hp".as_ptr() as i64));
                let _ = ((v53.wrapping_add(26_i64)), 3_i64);
                let _ = ((v53.wrapping_add(27_i64)), (v28 as i64));
                let _ = ((v53.wrapping_add(28_i64)), ("maxHp".as_ptr() as i64));
                let _ = ((v53.wrapping_add(29_i64)), 6_i64);
                let _ = ((v53.wrapping_add(30_i64)), (v29 as i64));
                let _ = ((v53.wrapping_add(31_i64)), ("team".as_ptr() as i64));
                let _ = ((v53.wrapping_add(32_i64)), 5_i64);
                let _ = ((v53.wrapping_add(33_i64)), (v10 as i64));
                let _ = ((v53.wrapping_add(34_i64)), ("score".as_ptr() as i64));
                let _ = ((v53.wrapping_add(35_i64)), 6_i64);
                let _ = ((v53.wrapping_add(36_i64)), (v30 as i64));
                let _ = ((v53.wrapping_add(37_i64)), ("kills".as_ptr() as i64));
                let _ = ((v53.wrapping_add(38_i64)), 6_i64);
                let _ = ((v53.wrapping_add(39_i64)), (v31 as i64));
                let _ = ((v53.wrapping_add(40_i64)), ("deaths".as_ptr() as i64));
                let _ = ((v53.wrapping_add(41_i64)), 7_i64);
                let _ = ((v53.wrapping_add(42_i64)), (v32 as i64));
                let _ = ((v53.wrapping_add(43_i64)), ("classIndex".as_ptr() as i64));
                let _ = ((v53.wrapping_add(44_i64)), 11_i64);
                let _ = ((v53.wrapping_add(45_i64)), (v9 as i64));
                i = 1_i64;
                _pc = 9;
            }
            9 => {
                _pc = if (i != 17_i64) { 10 } else { 15 };
            }
            10 => {
                let _ = ((v52.wrapping_add(0_i64)), i);
                v13 = (v11.wrapping_sub(2_i64));
                _pc = if (v13 == 0_i64) { 12 } else { 14 };
            }
            11 => {
                i = (i as i64).wrapping_add(1_i64) as i64;
                _pc = 9;
            }
            12 => {
                _pc = 15;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = sub_1e49430(&[a1, v11]);
                v11 = (v11 as i64).wrapping_add(3_i64);
                let _ = sub_1e48340(&[a1, 4294967294_i64, v13]);
                _pc = 9;
            }
            15 => {
                let _ = sub_1e49860(&[a1, (v18 as i64)]);
                let _ = sub_1e48340(&[a1, 4294967294_i64, ("alive".as_ptr() as i64)]);
                let _ = sub_1e49860(&[a1, (v17 as i64)]);
                let _ = sub_1e48340(&[a1, 4294967294_i64, ("isBot".as_ptr() as i64)]);
                let _ = sub_1e49860(&[a1, (v16 as i64)]);
                let _ = sub_1e48340(&[a1, 4294967294_i64, ("isYou".as_ptr() as i64)]);
                let _ = sub_1e49860(&[a1, (v15 as i64)]);
                let _ = sub_1e48340(&[a1, 4294967294_i64, ("onGround".as_ptr() as i64)]);
                _pc = 16;
            }
            16 => {
                return 1_i64;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe8fc40 | size=305B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8fc40(mut a1: i64) -> i64 {
    let mut v10: f64 = 0.0_f64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v2: i32 = 0_i32;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: u8 = 0_u8;
    let mut v7: u32 = 0_u32;
    let mut v9: i32 = 0_i32;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v9 = (1_i64 as i32);
    if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) {
        let _ = ((v12.wrapping_add(0_i64)), (v9 as i64));
        let _ = ((v12.wrapping_add(1_i64)), 0_i64);
        let _ = sub_30d440(&[v13, 0_i64, v12]);
        let _ = sub_e85060(&[a1, v13]);
    }
    v6 = (__readfsbyte(&[4294964257_i64]) as u8);
    if ((v6 as i64) == 2_i64) {
        let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v2 as i64), (v3 as i64), (v4 as i64), (v5 as i64)]);
    }
    if ((v6 as i64) == 255_i64) {
        let _ = sub_225610(&[0_i64]);
    }
    let _ = ({ let _ = v13; __readfsqword(&[4294964216_i64]) });
    if ((v14 as i64) == 2_i64) {
        v7 = (1_i64 as u32);
        let _ = sub_1e490f0(&[a1]);
    } else {
        v11 = ((v13.wrapping_add(1_i64)) as f64);
        v10 = ((v13.wrapping_add(2_i64)) as f64);
        let _ = sub_1e49430(&[a1, (v13.wrapping_add(0_i64))]);
        let _ = sub_1e49430(&[a1, (v11 as i64)]);
        v7 = (3_i64 as u32);
        let _ = sub_1e49430(&[a1, (v10 as i64)]);
    }
    return (v7 as i64);
    0_i64
}

// split-locals | addr=0xe8fd80 | source=crates/kr-script/src/luau_vm.rs:? | blocks=89 | chunks=3
#[allow(dead_code)]
struct LocalsE8FD80 {
    a1: i64,
    v10: i64,
    v11: i32,
    v12: f64,
    v13: i64,
    v14: u64,
    v15: i32,
    v16: i32,
    v17: u32,
    v18: u32,
    v19: u32,
    v2: u32,
    v20: i32,
    v21: i32,
    v22: i32,
    v23: i32,
    v25: f64,
    v26: f64,
    v27: i32,
    v28: f64,
    v29: f64,
    v3: u32,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: i32,
    v34: i32,
    v35: u8,
    v36: u8,
    v37: u8,
    v38: u8,
    v4: i64,
    v5: i32,
    v6: i32,
    v7: i32,
    v8: i64,
    v9: u8,
    _ret: i64,
}

// split-helper 1/3 | addr=0xe8fd80 | source=crates/kr-script/src/luau_vm.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8fd80_part0(l: &mut LocalsE8FD80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e871f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v27 = (1_i64 as i32);
            return Some(if ((sub_e84e90(&[l.a1, 1_i64]) & 1_i64) == 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = ((l.v31.wrapping_add(0_i64)), (l.v27 as i64));
            let _ = ((l.v31.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v32, 0_i64, l.v31]);
            let _ = sub_e85060(&[l.a1, l.v32]);
            return Some(2);
        }
        2 => {
            l.v3 = ((l.v2 as i64) as u32);
            l.v8 = sub_e871f0(&[l.a1, 2_i64, 16_i64]);
            l.v9 = (__readfsbyte(&[4294964257_i64]) as u8);
            return Some(if ((l.v9 as i64) == 2_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_1e4ac70(&[l.a1, ("GAME API is not available outside hooks".as_ptr() as i64), l.v4, (l.v5 as i64), (l.v6 as i64), (l.v7 as i64)]);
            return Some(4);
        }
        4 => {
            return Some(if ((l.v9 as i64) == 255_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = sub_225610(&[0_i64]);
            return Some(6);
        }
        6 => {
            l.v10 = l.v4;
            let _ = ({ let _ = l.v32; ({ let _ = __readfsqword(&[4294964216_i64]); (l.v3 as i64) }) });
            return Some(if ((l.v38 as i64) == 2_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_1e490f0(&[l.a1]);
            return Some(87);
        }
        9 => {
            return Some(match l.v10 {
                1_i64 => 11, /* unrecovered variant at 0xe8fd80 */
                2_i64 => 23, /* unrecovered variant at 0xe8fd80 */
                3_i64 => 38, /* unrecovered variant at 0xe8fd80 */
                4_i64 => 40, /* unrecovered variant at 0xe8fd80 */
                5_i64 => 45, /* unrecovered variant at 0xe8fd80 */
                6_i64 => 68, /* unrecovered variant at 0xe8fd80 */
                8_i64 => 74, /* unrecovered variant at 0xe8fd80 */
                10_i64 => 79, /* unrecovered variant at 0xe8fd80 */
                _ => 84, /* unrecovered default arm at 0xe8fd80 */
            });
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v11 = (l.v8 as i32);
            return Some(match (l.v11 as i64) {
                0_i64 => 13, /* unrecovered variant at 0xe8fd80 */
                _ => 19, /* unrecovered default arm at 0xe8fd80 */
            });
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v12 = (l.v32 as f64);
            return Some(21);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v12 = ((l.v32.wrapping_add(1_i64)) as f64);
            return Some(21);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v12 = ((l.v32.wrapping_add(2_i64)) as f64);
            return Some(21);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(8);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(36);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(match l.v8 {
                30838_i64 => 25, /* unrecovered variant at 0xe8fd80 */
                31094_i64 => 27, /* unrecovered variant at 0xe8fd80 */
                31350_i64 => 29, /* unrecovered variant at 0xe8fd80 */
                28776_i64 => 31, /* unrecovered variant at 0xe8fd80 */
                _ => 33, /* unrecovered default arm at 0xe8fd80 */
            });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v12 = ((l.v32.wrapping_add(3_i64)) as f64);
            return Some(35);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v12 = ((l.v32.wrapping_add(4_i64)) as f64);
            return Some(35);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v12 = ((l.v32.wrapping_add(5_i64)) as f64);
            return Some(35);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v12 = ((l.v32.wrapping_add(8_i64)) as f64);
            return Some(35);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(8);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = sub_1e49430(&[l.a1, (l.v12 as i64)]);
            l._ret = 1_i64;
            return None;
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v25 = ((l.v32.wrapping_add(6_i64)) as f64);
            l.v13 = 0_i64;
            l.v14 = (3_i64 as u64);
            return Some(69);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xe8fd80 | source=crates/kr-script/src/luau_vm.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8fd80_part1(l: &mut LocalsE8FD80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (l.v8 != 1835099508_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(8);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v12 = ((l.v33 as i64) as f64);
            return Some(36);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v26 = ((l.v32.wrapping_add(7_i64)) as f64);
            l.v30 = ((l.v32.wrapping_add(9_i64)) as f64);
            l.v17 = ((l.v35 as i64) as u32);
            l.v29 = ((l.v32.wrapping_add(10_i64)) as f64);
            l.v28 = ((l.v32.wrapping_add(11_i64)) as f64);
            l.v18 = ((l.v36 as i64) as u32);
            l.v19 = ((l.v37 as i64) as u32);
            l.v20 = (bcmp(&[l.v8, 0_i64, 5_i64]) as i32);
            l.v12 = ((l.v26 as i64) as f64);
            return Some(if ((l.v20 as i64) == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(36);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v21 = (bcmp(&[l.v8, 0_i64, 5_i64]) as i32);
            l.v12 = ((l.v30 as i64) as f64);
            return Some(if ((l.v21 as i64) == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(36);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v22 = (bcmp(&[l.v8, 0_i64, 5_i64]) as i32);
            l.v12 = ((l.v29 as i64) as f64);
            return Some(if ((l.v22 as i64) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(36);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v23 = (bcmp(&[l.v8, 0_i64, 5_i64]) as i32);
            l.v12 = ((l.v28 as i64) as f64);
            return Some(if ((l.v23 as i64) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(36);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (bcmp(&[l.v8, 0_i64, 5_i64]) != 0_i64) { 58 } else { 65 });
        }
        58 => {
            return Some(if (bcmp(&[l.v8, 0_i64, 5_i64]) != 0_i64) { 59 } else { 63 });
        }
        59 => {
            return Some(if (bcmp(&[l.v8, 0_i64, 5_i64]) != 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(8);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = sub_1e49860(&[l.a1, (l.v19 as i64)]);
            return Some(64);
        }
        63 => {
            let _ = sub_1e49860(&[l.a1, (l.v18 as i64)]);
            return Some(64);
        }
        64 => {
            return Some(66);
        }
        65 => {
            let _ = sub_1e49860(&[l.a1, (l.v17 as i64)]);
            return Some(66);
        }
        66 => {
            return Some(86);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v25 = ((l.v32.wrapping_add(12_i64)) as f64);
            l.v13 = 0_i64;
            l.v14 = (6_i64 as u64);
            return Some(69);
        }
        69 => {
            l.v16 = (bcmp(&[l.v8, l.v13, (l.v14 as i64)]) as i32);
            l.v12 = ((l.v25 as i64) as f64);
            return Some(if ((l.v16 as i64) == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(36);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(8);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (l.v8 != 7236850772750069359_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(8);
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = sub_1e49860(&[l.a1, (l.v38 as i64)]);
            l._ret = 1_i64;
            return None;
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v15 = ((l.v34 as i64) as i32);
            return Some(if (bcmp(&[l.v8, 0_i64, 10_i64]) != 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xe8fd80 | source=crates/kr-script/src/luau_vm.rs:? | blocks=80..89
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e8fd80_part2(l: &mut LocalsE8FD80, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(8);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v12 = ((l.v15 as i64) as f64);
            return Some(36);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(8);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l._ret = 1_i64;
            return None;
        }
        88 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe8fd80 | size=991B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e8fd80(mut a1: i64) -> i64 {
    let mut l = LocalsE8FD80 {
        a1,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0.0_f64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_i32,
        v16: 0_i32,
        v17: 0_u32,
        v18: 0_u32,
        v19: 0_u32,
        v2: 0_u32,
        v20: 0_i32,
        v21: 0_i32,
        v22: 0_i32,
        v23: 0_i32,
        v25: 0.0_f64,
        v26: 0.0_f64,
        v27: 0_i32,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v3: 0_u32,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_i32,
        v35: 0_u8,
        v36: 0_u8,
        v37: 0_u8,
        v38: 0_u8,
        v4: 0_i64,
        v5: 0_i32,
        v6: 0_i32,
        v7: 0_i32,
        v8: 0_i64,
        v9: 0_u8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e8fd80_part0(&mut l, _pc),
            1 => sub_e8fd80_part1(&mut l, _pc),
            2 => sub_e8fd80_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xe90160 | size=299B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e90160(mut a1: i64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut v11: i32 = 0_i32;
    let mut v12: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v2: i32 = 0_i32;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: u8 = 0_u8;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e85060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v11 = (1_i64 as i32);
    if ((sub_e84e90(&[a1, 1_i64]) & 1_i64) == 0_i64) {
        let _ = ((v15.wrapping_add(0_i64)), (v11 as i64));
        let _ = ((v15.wrapping_add(1_i64)), 0_i64);
        let _ = sub_30d440(&[v12, 0_i64, v15]);
        let _ = sub_e85060(&[a1, v12]);
    }
    v6 = (__readfsbyte(&[4294964257_i64]) as u8);
    if ((v6 as i64) == 2_i64) {
        let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v2 as i64), (v3 as i64), (v4 as i64), (v5 as i64)]);
    }
    if ((v6 as i64) == 255_i64) {
        let _ = sub_225610(&[0_i64]);
    }
    let _ = ({ let _ = v12; __readfsqword(&[4294964216_i64]) });
    v7 = v12;
    if (v12 == -1_i64) {
        let _ = sub_1e490f0(&[a1]);
    } else {
        v8 = ptr;
        v9 = 0_i64;
        if (v14 != 0_i64) {
            v9 = ptr;
        }
        let _ = sub_1e49620(&[a1, v9, v14]);
        let _ = sub_1e478b0(&[a1, 4294967295_i64, 0_i64]);
        if (v7 != 0_i64) {
            let _ = free(&[v8]);
        }
    }
    return 1_i64;
    0_i64
}

// evidence=ida-playable | addr=0xe90290 | size=238B | source=crates/kr-script/src/luau_vm.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e90290(mut a1: i64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v2: i32 = 0_i32;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: u8 = 0_u8;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e478b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ac70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e84e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (sub_e84e90(&[a1, 1_i64]) != 1_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 9;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v6 = (__readfsbyte(&[4294964257_i64]) as u8);
                _pc = if ((v6 as i64) == 2_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_1e4ac70(&[a1, ("GAME API is not available outside hooks".as_ptr() as i64), (v2 as i64), (v3 as i64), (v4 as i64), (v5 as i64)]);
                _pc = 5;
            }
            5 => {
                _pc = if ((v6 as i64) == 255_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = ({ let _ = v11; __readfsqword(&[4294964216_i64]) });
                v7 = v11;
                _pc = if (v11 == -1_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = sub_1e490f0(&[a1]);
                _pc = 15;
            }
            10 => {
                v8 = ptr;
                v9 = 0_i64;
                _pc = if (v13 != 0_i64) { 11 } else { 12 };
            }
            11 => {
                v9 = ptr;
                _pc = 12;
            }
            12 => {
                let _ = sub_1e49620(&[a1, v9, v13]);
                let _ = sub_1e478b0(&[a1, 4294967295_i64, 0_i64]);
                _pc = if (v7 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = free(&[v8]);
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                return 1_i64;
            }
            16 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
