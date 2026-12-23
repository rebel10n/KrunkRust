// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/lib.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod abi;
pub mod blob;
pub mod collate;
pub mod hitch;
pub mod http;
pub mod locale;
pub mod storage;
pub mod time;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=704 | chunks=18
#[allow(dead_code)]
struct Locals1329530 {
    a1: i64,
    a2: i64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i32,
    v104: u8,
    v105: i64,
    v106: u8,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u8,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u8,
    v120: i32,
    v121: i8,
    v122: i64,
    v123: u8,
    v124: u8,
    v125: u8,
    v126: i64,
    v127: u8,
    v128: i64,
    v129: i32,
    v13: u32,
    v130: i64,
    v131: i32,
    v132: i64,
    v133: i32,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: u32,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: i32,
    v146: i64,
    v147: i32,
    v148: i64,
    v149: i64,
    v15: u32,
    v150: i64,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i64,
    v155: i32,
    v156: u64,
    v157: i64,
    v158: u64,
    v159: u64,
    v16: u32,
    v160: u64,
    v161: i64,
    v162: i64,
    v163: bool,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i32,
    v168: u8,
    v169: i64,
    v17: u32,
    v170: u8,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: i64,
    v175: i64,
    v176: u8,
    v177: i64,
    v178: i32,
    v179: i8,
    v18: u8,
    v180: i64,
    v181: u8,
    v182: u8,
    v183: u8,
    v184: u8,
    v185: i64,
    v186: i32,
    v187: i64,
    v188: i32,
    v189: i64,
    v19: u32,
    v190: i32,
    v191: i64,
    v192: i64,
    v193: i128,
    v194: i128,
    v195: i128,
    v196: i64,
    v197: i128,
    v198: i128,
    v199: i128,
    v2: bool,
    v20: u32,
    v200: i128,
    v201: i32,
    v202: i64,
    v203: i32,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i128,
    v208: i128,
    v209: i128,
    v21: u32,
    v210: i64,
    v211: i32,
    v212: i64,
    v213: i128,
    v214: i128,
    v215: i64,
    v216: i128,
    v217: i128,
    v218: i64,
    v219: i64,
    v22: u32,
    v220: i128,
    v221: i128,
    v222: u8,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i128,
    v228: u8,
    v229: i64,
    v23: u32,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i128,
    v236: u8,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: u8,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i8,
    v246: u64,
    v248: i64,
    v249: i64,
    v25: u32,
    v250: u64,
    v251: u64,
    v252: i128,
    v253: i64,
    v254: i64,
    v255: i64,
    v257: i64,
    v258: u64,
    v259: u64,
    v26: u32,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: u64,
    v264: i64,
    v265: u64,
    v266: u64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: u32,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i8,
    v279: i64,
    v28: u32,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i8,
    v29: u32,
    v3: i64,
    v30: i32,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i32,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v4: u8,
    v40: i64,
    v41: i32,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i32,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: u32,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: u64,
    v56: bool,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u32,
    v60: i32,
    v61: u8,
    v62: u8,
    v63: u8,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u32,
    v69: i64,
    v7: u32,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: u64,
    v75: bool,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i32,
    v8: u32,
    v80: u8,
    v81: u8,
    v82: u8,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i128,
    v87: i64,
    v88: u8,
    v89: i64,
    v9: u32,
    v90: i64,
    v91: i64,
    v92: u64,
    v93: i64,
    v94: u64,
    v95: u64,
    v96: u64,
    v97: i64,
    v98: i64,
    v99: bool,
}

// split-helper 1/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part0(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v2 = ((if ((l.a2.wrapping_add(72_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v249 = l.a2;
            let _ = ((l.v252 as i64), l.a1);
            return Some(if (!((l.v2 as i64) != 0_i64)) { 1 } else { 368 });
        }
        1 => {
            l.ptr = (l.a2.wrapping_add(8_i64));
            l.v3 = (l.a2.wrapping_add(16_i64));
            return Some(if (0_i64 != 2_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1aa8c0(&[]);
            return Some(3);
        }
        3 => {
            let _ = sub_19bf040(&[(l.v263 as i64), 0_i64, 0_i64]);
            return Some(if (0_i64 == 1_i64) { 4 } else { 103 });
        }
        4 => {
            l.v250 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v4 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v4 as i64) != 0_i64) { 5 } else { 97 });
        }
        5 => {
            return Some(if ((l.v4 as i64) == 2_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(191);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 9 } else { 96 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = __writefsbyte(&[4294965126_i64, 1_i64]);
            l.v5 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v7 = ((l.v6 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v8 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v9 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(13);
        }
        12 => {
            l.v9 = (sub_19c1270(&[]) as u32);
            return Some(13);
        }
        13 => {
            l.v30 = (1_i64 as i32);
            return Some(if (((l.v8 as i64) | (l.v9 as i64)) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            l.v30 = ((l.v8 as i64) as i32);
            return Some(15);
        }
        15 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v5 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v7 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) == 0_i64) { 16 } else { 94 });
        }
        16 => {
            l.v31 = 0_i64;
            l.v32 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v33 = (1_i64 as u64);
            l.v34 = _InterlockedExchangeAdd64(&[l.v31, 1_i64]);
            return Some(if (l.v32 == 1_i64) { 17 } else { 21 });
        }
        17 => {
            return Some(if (l.v34 < 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(141);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(25);
        }
        21 => {
            return Some(if (l.v34 < 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(141);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v33 = (0_i64 as u64);
            return Some(25);
        }
        25 => {
            l.v51 = __readfsqword(&[4294965064_i64]);
            l.v52 = __readfsqword(&[4294965072_i64]);
            let _ = __writefsqword(&[4294965064_i64, (l.v33 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v31]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v53 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v53 as i64) != -1_i64) { 26 } else { 92 });
        }
        26 => {
            l.v54 = ((l.v53 as i64).wrapping_add(1_i64));
            let _ = __writefsqword(&[4294965080_i64, l.v54]);
            let _ = ((l.v254.wrapping_add(0_i64)), l.v51);
            let _ = ((l.v254.wrapping_add(1_i64)), l.v52);
            let _ = ((l.v254.wrapping_add(2_i64)), l.v54);
            l.v246 = ((((((l.v246 as i64) >> 32) << 32) | (((l.v9 as i64) as u32) as i64))) as u64);
            let _ = ((l.v254.wrapping_add(3_i64)), __PAIR64__(&[(l.v30 as i64), (l.v9 as i64)]));
            l.v251 = ((((((l.v251 as i64) >> 32) << 32) | (((l.v30 as i64) as u32) as i64))) as u64);
            l.v55 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            l.v56 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v57 = (l.v55 as i64);
            return Some(if ((__readfsbyte(&[4294967240_i64]) == 1_i64) || ({ let _ = ({ l.v57 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]); (l.v57 as i64) }); ({ let _ = ({ l.v56 = (0_i64 != 0_i64); (l.v56 as i64) }); (l.v57 != 0_i64) }) })) { 27 } else { 90 });
        }
        27 => {
            l.v58 = l.v57;
            l.v59 = _InterlockedIncrement64(&[l.v58]);
            return Some(if (!((((if (l.v59 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v56 as i64)) | (if (l.v59 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 28 } else { 88 });
        }
        28 => {
            let _ = ((l.v255.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v255.wrapping_add(1_i64)), (l.v58.wrapping_add(16_i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v255);
            let _ = ((l.v253.wrapping_add(1_i64)), l.v255);
            let _ = ((l.v253.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v279.wrapping_add(2_i64)).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.v279.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v3);
            l.v280 = 8_i64;
            l.v281 = 0_i64;
            l.v282 = (((((l.v282 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            let _ = (((((l.v282 as u64) >> 16) as u8) as i64), 0_i64);
            l.v60 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v60 as i64) != 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(49);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v61 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v62 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_132c9c0(&[l.v274, l.v279, l.v253]);
            l.v63 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v63 as i64) != 0_i64) { 33 } else { 86 });
        }
        33 => {
            return Some(if ((l.v63 as i64) == 2_i64) { 34 } else { 85 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 53 });
        }
        37 => {
            l.v64 = l.v274;
            return Some(if (l.v274 != -2_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(53);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part1(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b62340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v65 = (l.v55 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 41 } else { 45 });
        }
        41 => {
            l.v65 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v65 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(537);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_19c7700(&[(l.v65.wrapping_add(16_i64))]);
            l.v60 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v60 as i64) == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(32);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if ((l.v60 as i64) == 1_i64) { 50 } else { 52 });
        }
        50 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(32);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_132c9c0(&[l.v274, l.v279, l.v253]);
            return Some(36);
        }
        53 => {
            let _ = qmemcpy(&[l.v248, (l.v274.wrapping_add(8_i64)), 48_i64]);
            return Some(if (((((l.v282 as u64) >> 16) as u8) as i64) == 4_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_b62340(&[l.v283]);
            l.v66 = l.v249;
            l.v67 = (l.v252 as i64);
            l.v68 = ((l.v246 as i64) as u32);
            return Some(60);
        }
        55 => {
            l.v66 = l.v249;
            l.v67 = (l.v252 as i64);
            l.v68 = ((l.v246 as i64) as u32);
            return Some(if (((((l.v282 as u64) >> 16) as u8) as i64) == 3_i64) { 56 } else { 59 });
        }
        56 => {
            l.v69 = (l.v283.wrapping_add(0_i64));
            return Some(if (_InterlockedCompareExchange64(&[(l.v283.wrapping_add(0_i64)), 132_i64, 204_i64]) != 204_i64) { 57 } else { 58 });
        }
        57 => {
            // (*(void (**)(void))(*((_QWORD *)v69 + 2) + 32LL))();
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = (l.v255.wrapping_add(1_i64));
            let _ = (l.v67, l.v64);
            l.v220 = (l.v248 as i128);
            l.v221 = ((l.v248.wrapping_add(16_i64)) as i128);
            let _ = ((l.v67.wrapping_add(40_i64)), (l.v248.wrapping_add(32_i64)));
            let _ = ((l.v67.wrapping_add(24_i64)), (l.v221 as i64));
            let _ = ((l.v67.wrapping_add(8_i64)), (l.v220 as i64));
            l.v222 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v222 as i64) != 0_i64) { 61 } else { 68 });
        }
        61 => {
            return Some(if ((l.v222 as i64) == 2_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(191);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v66 = l.v249;
            l.v68 = ((l.v246 as i64) as u32);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(310);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(72);
        }
        68 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(310);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_19c1270(&[]);
            return Some(74);
        }
        74 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v68 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v251 as i64)]);
            let _ = sub_19bf860(&[l.v254]);
            return Some(if ((l.v254.wrapping_add(0_i64)) != (0_i64.wrapping_add(2_i64))) { 75 } else { 83 });
        }
        75 => {
            return Some(if ((l.v254.wrapping_add(0_i64)) != 0_i64) { 76 } else { 79 });
        }
        76 => {
            l.v223 = (l.v254.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v254.wrapping_add(1_i64))]) == 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_19bfb10(&[l.v223]);
            return Some(78);
        }
        78 => {
            return Some(82);
        }
        79 => {
            l.v225 = (l.v254.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v254.wrapping_add(1_i64))]) == 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part2(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_19bf9c0(&[l.v225]);
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(337);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v61 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v62 as i64)]);
            return Some(35);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(141);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(453);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(455);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(457);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(101);
        }
        97 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(10);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = sub_1724b0(&[0_i64, 561_i64, 0_i64]);
            return Some(103);
        }
        103 => {
            let _ = (((l.v279.wrapping_add(2_i64)).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.v279.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v3);
            l.v280 = 8_i64;
            l.v281 = 0_i64;
            l.v282 = (((((l.v282 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            let _ = (((((l.v282 as u64) >> 16) as u8) as i64), 0_i64);
            l.v246 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v18 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v18 as i64) != 0_i64) { 104 } else { 362 });
        }
        104 => {
            return Some(if ((l.v18 as i64) == 2_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(191);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 108 } else { 361 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = __writefsbyte(&[4294965126_i64, 0_i64]);
            l.v19 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v21 = ((l.v20 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v22 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v23 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(112);
        }
        111 => {
            l.v23 = (sub_19c1270(&[]) as u32);
            return Some(112);
        }
        112 => {
            l.v41 = (1_i64 as i32);
            return Some(if (((l.v22 as i64) | (l.v23 as i64)) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            l.v41 = ((l.v22 as i64) as i32);
            return Some(114);
        }
        114 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v19 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v21 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) != 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(457);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v42 = 0_i64;
            l.v43 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v44 = (1_i64 as u64);
            l.v45 = _InterlockedExchangeAdd64(&[l.v42, 1_i64]);
            return Some(if (l.v43 == 1_i64) { 118 } else { 122 });
        }
        118 => {
            return Some(if (l.v45 < 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(141);
        }
        _ => None,
    }
}

// split-helper 4/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part3(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c9330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(126);
        }
        122 => {
            return Some(if (l.v45 < 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(141);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v44 = (0_i64 as u64);
            return Some(126);
        }
        126 => {
            l.v92 = (__readfsqword(&[4294965064_i64]) as u64);
            l.v93 = __readfsqword(&[4294965072_i64]);
            let _ = __writefsqword(&[4294965064_i64, (l.v44 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v42]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v94 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v94 as i64) == -1_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(455);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v95 = (((l.v94 as i64).wrapping_add(1_i64)) as u64);
            let _ = __writefsqword(&[4294965080_i64, (l.v95 as i64)]);
            let _ = (0_i64, (l.v92 as i64));
            l.v257 = l.v93;
            l.v258 = ((l.v95 as i64) as u64);
            l.v259 = (__PAIR64__(&[(l.v41 as i64), (l.v23 as i64)]) as u64);
            return Some(if (0_i64 == 0_i64) { 130 } else { 359 });
        }
        130 => {
            l.v96 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            return Some(131);
        }
        131 => {
            return Some(if true { 132 } else { 358 });
        }
        132 => {
            l.v97 = 0_i64;
            l.v98 = _InterlockedExchange64(&[0_i64, 0_i64]);
            return Some(if (l.v98 != 0_i64) { 133 } else { 261 });
        }
        133 => {
            return Some(if (_InterlockedIncrement64(&[0_i64]) <= 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(141);
        }
        135 => {
            return Some(136);
        }
        136 => {
            let _ = (l.v274, 0_i64);
            let _ = ((l.v274.wrapping_add(8_i64)), l.v97);
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v274.wrapping_add(24_i64)), l.v98);
            let _ = ((l.v274.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v274.wrapping_add(48_i64)), 8_i64);
            l.v275 = 0_i64;
            l.v276 = 0_i64;
            l.v108 = 0_i64;
            l.v109 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v109 as i64) > 2_i64) { 137 } else { 142 });
        }
        137 => {
            l.v110 = _InterlockedIncrement64(&[((l.v109 as i64).wrapping_sub(16_i64))]);
            return Some(if (!((((if (l.v110 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v109 as i64), 2_i64])) | (if (l.v110 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 138 } else { 140 });
        }
        138 => {
            l.v111 = ((l.v109 as i64).wrapping_sub(16_i64));
            return Some(143);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = BUG(&[]);
            return Some(142);
        }
        142 => {
            l.v241 = 0_i64;
            l.v242 = sub_224f20(&[(l.v109 as i64)]);
            l.v108 = l.v241;
            l.v111 = l.v242;
            return Some(143);
        }
        143 => {
            let _ = sub_19c9330(&[(l.v108.wrapping_add(128_i64)), (l.v111.wrapping_add(2_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v111]) == 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = sub_182f2d0(&[l.v111]);
            return Some(145);
        }
        145 => {
            return Some(if (l.v274 != 1_i64) { 146 } else { 259 });
        }
        146 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) == 0_i64) { 147 } else { 257 });
        }
        147 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            l.v115 = (l.v274.wrapping_add(24_i64));
            let _ = ((l.v274.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v115 != 0_i64) { 148 } else { 255 });
        }
        148 => {
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            l.v116 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v116 as i64) == 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(153);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if ((l.v116 as i64) != 2_i64) { 152 } else { 252 });
        }
        152 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(153);
        }
        153 => {
            l.v251 = (__readfsqword(&[4294965096_i64]) as u64);
            let _ = __writefsqword(&[4294965096_i64, l.v274]);
            l.v117 = (l.v274.wrapping_add(8_i64));
            let _ = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)), 1_i64);
            l.v260 = 0_i64;
            l.v261 = (l.v117.wrapping_add(128_i64));
            let _ = ((l.v262.wrapping_add(0_i64)), l.v260);
            let _ = ((l.v262.wrapping_add(1_i64)), l.v260);
            let _ = ((l.v262.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v115.wrapping_add(144_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v115.wrapping_add(152_i64)), (l.v120 as i64));
            return Some(154);
        }
        154 => {
            return Some(if (2_i64 != 0_i64) { 155 } else { 251 });
        }
        155 => {
            l.v121 = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)) as i8);
            let _ = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)), 0_i64);
            return Some(if ((l.v121 as i64) != 0_i64) { 156 } else { 193 });
        }
        156 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(579);
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(if ((l.v274.wrapping_add(24_i64)) != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part4(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_6c99f0(&[(l.v274.wrapping_add(24_i64))]);
            l.v122 = ((l.v274.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(162);
        }
        161 => {
            l.v122 = 0_i64;
            return Some(162);
        }
        162 => {
            let _ = ((l.v274.wrapping_add(24_i64)), l.v115);
            let _ = ((l.v274.wrapping_add(16_i64)), l.v122);
            l.v123 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v123 as i64) != 0_i64) { 163 } else { 167 });
        }
        163 => {
            return Some(if ((l.v123 as i64) == 1_i64) { 164 } else { 166 });
        }
        164 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(168);
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = sub_132c9c0(&[l.v248, l.v279, l.v262]);
            return Some(175);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v124 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v125 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_132c9c0(&[l.v248, l.v279, l.v262]);
            l.v127 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v127 as i64) == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(173);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((l.v127 as i64) != 2_i64) { 172 } else { 174 });
        }
        172 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(173);
        }
        173 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v124 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v125 as i64)]);
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(597);
        }
        177 => {
            return Some(178);
        }
        178 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            l.v115 = (l.v274.wrapping_add(24_i64));
            let _ = ((l.v274.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v115 == 0_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(600);
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            l.v128 = l.v248;
            let _ = qmemcpy(&[l.v253, (l.v248.wrapping_add(8_i64)), 0_i64]);
            return Some(if (l.v248 != -2_i64) { 182 } else { 192 });
        }
        182 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v251 as i64)]);
            let _ = qmemcpy(&[l.v255, l.v253, 0_i64]);
            return Some(if (l.v248 != -3_i64) { 183 } else { 190 });
        }
        183 => {
            let _ = qmemcpy(&[l.v248, l.v255, 48_i64]);
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(184);
        }
        184 => {
            l.v218 = 0_i64;
            return Some(185);
        }
        185 => {
            let _ = ((l.v274.wrapping_add(24_i64)), l.v115);
            let _ = ((l.v274.wrapping_add(16_i64)), l.v218);
            let _ = sub_132c6e0(&[l.v274]);
            return Some(if (l.v128 != -2_i64) { 186 } else { 188 });
        }
        186 => {
            l.v226 = (l.v252 as i64);
            let _ = ((l.v252 as i64), l.v128);
            let _ = qmemcpy(&[(l.v226.wrapping_add(8_i64)), l.v248, 48_i64]);
            return Some(305);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = sub_1724b0(&[0_i64, 171_i64, 0_i64]);
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = sub_225610(&[0_i64]);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v129 = (((l.v274.wrapping_add(8_i64)).wrapping_add(456_i64)) as i32);
            return Some(if ((l.v129 as i64) == 0_i64) { 194 } else { 207 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v131 = ((l.v115.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v131 as i64) != -1_i64) { 196 } else { 199 });
        }
        196 => {
            l.v132 = (l.v115.wrapping_add(144_i64));
            l.v267 = sub_18308d0(&[1_i64]);
            l.v268 = (((((l.v268 as i64) >> 32) << 32) | (((l.v133 as i64) as u32) as i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v132);
            let _ = ((((l.v253.wrapping_add(1_i64)) as u32) as i64), (l.v131 as i64));
            let _ = sub_18307c0(&[l.v248, l.v267, l.v253]);
            l.v134 = (((l.v248.wrapping_add(16_i64)).wrapping_add((1000000000_i64.wrapping_mul((l.v248.wrapping_add(8_i64)))))) | ((if ((((l.v248.wrapping_add(16_i64)).wrapping_add(((l.v248.wrapping_add(8_i64)).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if ((l.v248.wrapping_add(0_i64)) != 0_i64) { 197 } else { 198 });
        }
        197 => {
            l.v134 = 0_i64;
            return Some(198);
        }
        198 => {
            let _ = ((l.v115.wrapping_add(120_i64)), l.v134);
            return Some(199);
        }
        199 => {
            l.v135 = (l.v274.wrapping_add(8_i64));
            l.v136 = l.v115;
            let _ = (l.v115, -1_i64);
            return Some(if (l.v136 != -1_i64) { 200 } else { 205 });
        }
        _ => None,
    }
}

// split-helper 6/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part5(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d21c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (l.v272, l.v136);
            let _ = ((l.v272.wrapping_add(72_i64)), (l.v115.wrapping_add(72_i64)));
            l.v137 = ((l.v115.wrapping_add(8_i64)) as i128);
            l.v138 = ((l.v115.wrapping_add(24_i64)) as i128);
            l.v139 = ((l.v115.wrapping_add(40_i64)) as i128);
            let _ = ((l.v272.wrapping_add(56_i64)), (l.v115.wrapping_add(56_i64)));
            let _ = ((l.v272.wrapping_add(40_i64)), (l.v139 as i64));
            let _ = ((l.v272.wrapping_add(24_i64)), (l.v138 as i64));
            let _ = ((l.v272.wrapping_add(8_i64)), (l.v137 as i64));
            let _ = ((l.v135.wrapping_add(18_i64)), (l.v115.wrapping_add(120_i64)));
            let _ = ((l.v135.wrapping_add(20_i64)), (l.v115.wrapping_add(128_i64)));
            let _ = ((l.v135.wrapping_add(21_i64)), (l.v115.wrapping_add(136_i64)));
            l.v140 = sub_19d1d60(&[(l.v274.wrapping_add(8_i64)), l.v115, (l.v135.wrapping_add(16_i64)), l.v272, 0_i64]);
            l.v115 = l.v140;
            return Some(if (l.v140 != -1_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = sub_19c0980(&[l.v140]);
            return Some(202);
        }
        202 => {
            let _ = ((l.v115.wrapping_add(80_i64)), (l.v272.wrapping_add(80_i64)));
            let _ = ((l.v115.wrapping_add(64_i64)), (l.v272.wrapping_add(64_i64)));
            l.v141 = (l.v272 as i128);
            l.v142 = ((l.v272.wrapping_add(16_i64)) as i128);
            l.v143 = ((l.v272.wrapping_add(32_i64)) as i128);
            l.v144 = ((l.v272.wrapping_add(48_i64)) as i128);
            return Some(203);
        }
        203 => {
            let _ = ((l.v115.wrapping_add(48_i64)), (l.v144 as i64));
            let _ = ((l.v115.wrapping_add(32_i64)), (l.v143 as i64));
            let _ = ((l.v115.wrapping_add(16_i64)), (l.v142 as i64));
            let _ = (l.v115, (l.v141 as i64));
            return Some(249);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = sub_172730(&[0_i64, 14_i64, 0_i64, l.v136, l.v118, l.v119]);
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(if true { 209 } else { 225 });
        }
        209 => {
            return Some(if ((l.v115.wrapping_add(168_i64)) != 0_i64) { 210 } else { 218 });
        }
        210 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v251 as i64)]);
            let _ = qmemcpy(&[l.v248, l.v254, 48_i64]);
            l.v128 = -2_i64;
            return Some(if ((l.v274.wrapping_add(16_i64)) == 0_i64) { 211 } else { 216 });
        }
        211 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(if ((l.v274.wrapping_add(24_i64)) == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(184);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_6c99f0(&[(l.v274.wrapping_add(24_i64))]);
            l.v218 = ((l.v274.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(185);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(218);
        }
        218 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v115.wrapping_add(160_i64))]); 0_i64 });
            l.v130 = sub_19d1c60(&[l.v115, ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64))]);
            return Some(if (l.v130 == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(225);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v115 = sub_19d21c0(&[(l.v274.wrapping_add(8_i64)), l.v130, l.v115]);
            return Some(if ((((l.v129 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(195);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(208);
        }
        225 => {
            l.v145 = ((l.v115.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v145 as i64) != -1_i64) { 226 } else { 229 });
        }
        226 => {
            l.v146 = (l.v115.wrapping_add(144_i64));
            l.v267 = sub_18308d0(&[1_i64]);
            l.v268 = (((((l.v268 as i64) >> 32) << 32) | (((l.v147 as i64) as u32) as i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v146);
            let _ = ((((l.v253.wrapping_add(1_i64)) as u32) as i64), (l.v145 as i64));
            let _ = sub_18307c0(&[l.v248, l.v267, l.v253]);
            l.v148 = (((l.v248.wrapping_add(16_i64)).wrapping_add((1000000000_i64.wrapping_mul((l.v248.wrapping_add(8_i64)))))) | ((if ((((l.v248.wrapping_add(16_i64)).wrapping_add(((l.v248.wrapping_add(8_i64)).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if ((l.v248.wrapping_add(0_i64)) != 0_i64) { 227 } else { 228 });
        }
        227 => {
            l.v148 = 0_i64;
            return Some(228);
        }
        228 => {
            let _ = ((l.v115.wrapping_add(120_i64)), l.v148);
            return Some(229);
        }
        229 => {
            return Some(if ((l.v115.wrapping_add(112_i64)) != 0_i64) { 230 } else { 239 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v149 = (l.v274.wrapping_add(8_i64));
            l.v150 = ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64));
            return Some(232);
        }
        232 => {
            l.v136 = l.v115;
            let _ = (l.v115, -1_i64);
            return Some(if (l.v136 != -1_i64) { 233 } else { 237 });
        }
        233 => {
            let _ = (l.v273, l.v136);
            let _ = ((l.v273.wrapping_add(72_i64)), (l.v115.wrapping_add(72_i64)));
            l.v151 = ((l.v115.wrapping_add(8_i64)) as i128);
            l.v152 = ((l.v115.wrapping_add(24_i64)) as i128);
            l.v153 = ((l.v115.wrapping_add(40_i64)) as i128);
            let _ = ((l.v273.wrapping_add(56_i64)), (l.v115.wrapping_add(56_i64)));
            let _ = ((l.v273.wrapping_add(40_i64)), (l.v153 as i64));
            let _ = ((l.v273.wrapping_add(24_i64)), (l.v152 as i64));
            let _ = ((l.v273.wrapping_add(8_i64)), (l.v151 as i64));
            let _ = ((l.v149.wrapping_add(18_i64)), (l.v115.wrapping_add(120_i64)));
            let _ = ((l.v149.wrapping_add(20_i64)), (l.v115.wrapping_add(128_i64)));
            let _ = ((l.v149.wrapping_add(21_i64)), (l.v115.wrapping_add(136_i64)));
            l.v154 = sub_19d1d60(&[(l.v274.wrapping_add(8_i64)), l.v115, l.v150, l.v273, 0_i64]);
            l.v115 = l.v154;
            return Some(if (l.v154 != -1_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = sub_19c0980(&[l.v154]);
            return Some(235);
        }
        235 => {
            let _ = ((l.v115.wrapping_add(80_i64)), (l.v273.wrapping_add(80_i64)));
            let _ = ((l.v115.wrapping_add(64_i64)), (l.v273.wrapping_add(64_i64)));
            l.v141 = (l.v273 as i128);
            l.v142 = ((l.v273.wrapping_add(16_i64)) as i128);
            l.v143 = ((l.v273.wrapping_add(32_i64)) as i128);
            l.v144 = ((l.v273.wrapping_add(48_i64)) as i128);
            return Some(203);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(206);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if ((l.v274.wrapping_add(32_i64)) >= 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part6(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(636);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(if (l.v275 != 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(231);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v149 = (l.v274.wrapping_add(8_i64));
            l.v150 = ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64));
            return Some(if (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)) != 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(232);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v115 = sub_19d1e90(&[(l.v274.wrapping_add(8_i64)), l.v115, l.v150]);
            return Some(249);
        }
        249 => {
            let _ = ((l.v115.wrapping_add(144_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v115.wrapping_add(152_i64)), (l.v155 as i64));
            return Some(154);
        }
        250 => {
            return Some(154);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            let _ = sub_6c99f0(&[l.v115]);
            return Some(191);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = sub_172730(&[0_i64, 12_i64, 0_i64, l.v112, l.v113, l.v114]);
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = sub_1724b0(&[0_i64, 67_i64, 0_i64]);
            return Some(261);
        }
        261 => {
            let _ = memset(&[(l.v274.wrapping_add(16_i64)), 0_i64, 24_i64]);
            let _ = (l.v274, 0_i64);
            let _ = ((l.v274.wrapping_add(8_i64)), (0_i64.wrapping_shr((2_i64 as u32))));
            let _ = ((l.v274.wrapping_add(48_i64)), 0_i64);
            l.v275 = (((((l.v275 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v99 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v100 = (l.v96 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 262 } else { 266 });
        }
        262 => {
            l.v100 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            l.v99 = (0_i64 != 0_i64);
            return Some(if (l.v100 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(498);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v101 = l.v100;
            l.v102 = _InterlockedIncrement64(&[l.v101]);
            return Some(if ((((if (l.v102 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v99 as i64)) | (if (l.v102 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(141);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = ((l.v262.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v262.wrapping_add(1_i64)), (l.v101.wrapping_add(16_i64)));
            let _ = ((l.v255.wrapping_add(0_i64)), l.v262);
            let _ = ((l.v255.wrapping_add(1_i64)), l.v262);
            let _ = ((l.v255.wrapping_add(2_i64)), 0_i64);
            l.v103 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v103 as i64) == 0_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(276);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if true { 274 } else { 301 });
        }
        274 => {
            l.v104 = (2_i64 as u8);
            return Some(if ((l.v103 as i64) != 2_i64) { 275 } else { 277 });
        }
        275 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(276);
        }
        276 => {
            l.v104 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v3 = (((((l.v3 as i64) >> 8) << 8) | ((__readfsbyte(&[4294965125_i64]) as u8) as i64)));
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            return Some(277);
        }
        277 => {
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            l.v105 = -2_i64;
            return Some(if (sub_19c1460(&[l.v248, (l.v255.wrapping_add(0_i64))]) != 0_i64) { 278 } else { 281 });
        }
        278 => {
            let _ = sub_132c9c0(&[l.v248, l.v279, l.v255]);
            l.v105 = -3_i64;
            return Some(if (l.v248 != -2_i64) { 279 } else { 280 });
        }
        279 => {
            let _ = qmemcpy(&[l.v253, (l.v248.wrapping_add(8_i64)), 0_i64]);
            l.v105 = l.v248;
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part7(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if ((l.v104 as i64) != 2_i64) { 282 } else { 289 });
        }
        282 => {
            l.v106 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v106 as i64) == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(287);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(if ((l.v106 as i64) != 2_i64) { 286 } else { 288 });
        }
        286 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(287);
        }
        287 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v104 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, l.v3]);
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(if (l.v105 != -3_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(301);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v107 = (l.v96 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 293 } else { 297 });
        }
        293 => {
            l.v107 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v107 == 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(537);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            let _ = sub_19c7700(&[(l.v107.wrapping_add(16_i64))]);
            l.v103 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v103 as i64) == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(276);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(273);
        }
        301 => {
            let _ = qmemcpy(&[l.v254, l.v253, 0_i64]);
            let _ = (l.v262.wrapping_add(1_i64));
            return Some(if (l.v105 != -2_i64) { 302 } else { 355 });
        }
        302 => {
            l.v212 = (l.v252 as i64);
            let _ = ((l.v252 as i64), l.v105);
            l.v213 = (l.v254 as i128);
            l.v214 = ((l.v254.wrapping_add(2_i64)) as i128);
            let _ = ((l.v212.wrapping_add(40_i64)), (l.v254.wrapping_add(4_i64)));
            let _ = ((l.v212.wrapping_add(24_i64)), (l.v214 as i64));
            let _ = ((l.v212.wrapping_add(8_i64)), (l.v213 as i64));
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            let _ = sub_19c1b70(&[l.v248]);
            return Some(if ((l.v274.wrapping_add(32_i64)) != 0_i64) { 303 } else { 304 });
        }
        303 => {
            let _ = (l.v274.wrapping_add(40_i64));
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v66 = l.v249;
            l.v227 = ((l.v259 as i64) as i128);
            l.v228 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v228 as i64) == 0_i64) { 306 } else { 311 });
        }
        306 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(318);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            let _ = sub_172620(&[0_i64, 46_i64, 0_i64]);
            return Some(311);
        }
        311 => {
            l.v252 = ((l.v259 as i64) as i128);
            return Some(if ((l.v228 as i64) == 2_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(191);
        }
        313 => {
            return Some(314);
        }
        314 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v66 = l.v249;
            l.v227 = ((l.v252 as i64) as i128);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(310);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 319 } else { 320 });
        }
        319 => {
            l.v252 = ((l.v227 as i64) as i128);
            let _ = sub_19c1270(&[]);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part8(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b62340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = sub_19bf860(&[0_i64]);
            return Some(if (0_i64 != (0_i64.wrapping_add(2_i64))) { 321 } else { 329 });
        }
        321 => {
            return Some(if (0_i64 != 0_i64) { 322 } else { 325 });
        }
        322 => {
            l.v229 = l.v257;
            return Some(if (_InterlockedDecrement64(&[l.v257]) == 0_i64) { 323 } else { 324 });
        }
        323 => {
            let _ = sub_19bfb10(&[l.v229]);
            return Some(324);
        }
        324 => {
            return Some(328);
        }
        325 => {
            l.v230 = l.v257;
            return Some(if (_InterlockedDecrement64(&[l.v257]) == 0_i64) { 326 } else { 327 });
        }
        326 => {
            let _ = sub_19bf9c0(&[l.v230]);
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if (((((l.v282 as u64) >> 16) as u8) as i64) == 4_i64) { 330 } else { 331 });
        }
        330 => {
            let _ = sub_b62340(&[l.v283]);
            return Some(336);
        }
        331 => {
            return Some(if (((((l.v282 as u64) >> 16) as u8) as i64) == 3_i64) { 332 } else { 335 });
        }
        332 => {
            l.v231 = (l.v283.wrapping_add(0_i64));
            return Some(if (_InterlockedCompareExchange64(&[(l.v283.wrapping_add(0_i64)), 132_i64, 204_i64]) != 204_i64) { 333 } else { 334 });
        }
        333 => {
            // (*(void (**)(void))(*((_QWORD *)v231 + 2) + 32LL))();
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            let _ = sub_19bf860(&[(l.v263 as i64)]);
            return Some(if ((l.v263 as i64) != 2_i64) { 338 } else { 346 });
        }
        338 => {
            return Some(if ((l.v263 as i64) != 0_i64) { 339 } else { 342 });
        }
        339 => {
            l.v232 = l.v264;
            return Some(if (_InterlockedDecrement64(&[l.v264]) == 0_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = sub_19bfb10(&[l.v232]);
            return Some(341);
        }
        341 => {
            return Some(345);
        }
        342 => {
            l.v233 = l.v264;
            return Some(if (_InterlockedDecrement64(&[l.v264]) == 0_i64) { 343 } else { 344 });
        }
        343 => {
            let _ = sub_19bf9c0(&[l.v233]);
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if (l.v66 != 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = free(&[l.ptr]);
            return Some(348);
        }
        348 => {
            return Some(if (((l.v66.wrapping_add(48_i64)) >= 11_i64) && ((l.v66.wrapping_add(8_i64)) != 0_i64)) { 349 } else { 350 });
        }
        349 => {
            let _ = free(&[(l.v66.wrapping_add(7_i64))]);
            return Some(350);
        }
        350 => {
            return Some(if ((l.v66.wrapping_add(3_i64)) > 0_i64) { 351 } else { 353 });
        }
        351 => {
            l.v90 = (l.v66.wrapping_add(4_i64));
            return Some(702);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return None;
        }
        354 => {
            return Some(355);
        }
        355 => {
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            let _ = sub_19c1b70(&[l.v248]);
            return Some(if ((l.v274.wrapping_add(32_i64)) != 0_i64) { 356 } else { 357 });
        }
        356 => {
            let _ = (l.v274.wrapping_add(40_i64));
            return Some(357);
        }
        357 => {
            return Some(131);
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

// split-helper 10/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part9(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_1724b0(&[0_i64, 53_i64, 0_i64]);
            return Some(361);
        }
        361 => {
            return Some(366);
        }
        362 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(109);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            let _ = sub_1724b0(&[0_i64, 561_i64, 0_i64]);
            return Some(368);
        }
        368 => {
            let _ = ((l.v262.wrapping_add(5_i64)), (l.a2.wrapping_add(64_i64)));
            let _ = ((l.v262.wrapping_add(3_i64)), (l.a2.wrapping_add(48_i64)));
            l.v10 = (l.a2.wrapping_add(8_i64));
            l.v11 = (l.a2.wrapping_add(16_i64));
            let _ = ((l.v262.wrapping_add(2_i64)), (l.a2.wrapping_add(40_i64)));
            let _ = (l.v262, (l.a2.wrapping_add(24_i64)));
            return Some(if (0_i64 != 2_i64) { 369 } else { 370 });
        }
        369 => {
            let _ = sub_1aa8c0(&[]);
            return Some(370);
        }
        370 => {
            let _ = sub_19bf040(&[l.v267, 0_i64, 0_i64]);
            l.ptr = l.v10;
            return Some(if (0_i64 == 1_i64) { 371 } else { 458 });
        }
        371 => {
            l.v250 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v12 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v12 as i64) != 0_i64) { 372 } else { 379 });
        }
        372 => {
            return Some(if ((l.v12 as i64) != 1_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(191);
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(102);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(383);
        }
        379 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(102);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = __writefsbyte(&[4294965126_i64, 1_i64]);
            l.v13 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v15 = ((l.v14 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 384 } else { 385 });
        }
        384 => {
            l.v16 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v17 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(386);
        }
        385 => {
            l.v17 = (sub_19c1270(&[]) as u32);
            return Some(386);
        }
        386 => {
            l.v35 = (1_i64 as i32);
            return Some(if (((l.v16 as i64) | (l.v17 as i64)) != 0_i64) { 387 } else { 388 });
        }
        387 => {
            l.v35 = ((l.v16 as i64) as i32);
            return Some(388);
        }
        388 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v13 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v15 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) == 0_i64) { 389 } else { 456 });
        }
        389 => {
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v38 = (1_i64 as u64);
            l.v39 = _InterlockedExchangeAdd64(&[l.v36, 1_i64]);
            return Some(if (l.v37 == 1_i64) { 390 } else { 394 });
        }
        390 => {
            l.v40 = l.ptr;
            return Some(if (l.v39 < 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(141);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(398);
        }
        394 => {
            l.v40 = l.ptr;
            return Some(if (l.v39 < 0_i64) { 395 } else { 397 });
        }
        395 => {
            return Some(141);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v38 = (0_i64 as u64);
            return Some(398);
        }
        398 => {
            l.v70 = __readfsqword(&[4294965064_i64]);
            l.v71 = __readfsqword(&[4294965072_i64]);
            let _ = __writefsqword(&[4294965064_i64, (l.v38 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v36]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v72 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v72 as i64) != -1_i64) { 399 } else { 454 });
        }
        399 => {
            l.v73 = ((l.v72 as i64).wrapping_add(1_i64));
            let _ = __writefsqword(&[4294965080_i64, l.v73]);
            let _ = ((l.v254.wrapping_add(0_i64)), l.v70);
            let _ = ((l.v254.wrapping_add(1_i64)), l.v71);
            let _ = ((l.v254.wrapping_add(2_i64)), l.v73);
            l.v246 = ((((((l.v246 as i64) >> 32) << 32) | (((l.v17 as i64) as u32) as i64))) as u64);
            let _ = ((l.v254.wrapping_add(3_i64)), __PAIR64__(&[(l.v35 as i64), (l.v17 as i64)]));
            l.v251 = ((((((l.v251 as i64) >> 32) << 32) | (((l.v35 as i64) as u32) as i64))) as u64);
            let _ = qmemcpy(&[l.v274, l.v262, 48_i64]);
            let _ = ((l.v274.wrapping_add(48_i64)), l.v40);
            l.v275 = l.v11;
            l.v276 = 0_i64;
            l.v277 = 0_i64;
            l.v278 = (0_i64 as i8);
            l.v74 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            l.v75 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v76 = (l.v74 as i64);
            return Some(if ((__readfsbyte(&[4294967240_i64]) == 1_i64) || ({ let _ = ({ l.v76 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]); (l.v76 as i64) }); ({ let _ = ({ l.v75 = (0_i64 != 0_i64); (l.v75 as i64) }); (l.v76 != 0_i64) }) })) { 400 } else { 452 });
        }
        _ => None,
    }
}

// split-helper 11/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part10(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v77 = l.v76;
            l.v78 = _InterlockedIncrement64(&[l.v77]);
            return Some(if ((((if (l.v78 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v75 as i64)) | (if (l.v78 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 401 } else { 403 });
        }
        401 => {
            return Some(141);
        }
        402 => {
            return Some(403);
        }
        403 => {
            let _ = ((l.v255.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v255.wrapping_add(1_i64)), (l.v77.wrapping_add(16_i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v255);
            let _ = ((l.v253.wrapping_add(1_i64)), l.v255);
            let _ = ((l.v253.wrapping_add(2_i64)), 0_i64);
            let _ = qmemcpy(&[l.v279, l.v262, 0_i64]);
            l.v280 = l.v40;
            l.v281 = l.v11;
            l.v282 = 8_i64;
            let _ = ((l.v283.wrapping_add(0_i64)), 0_i64);
            l.v284 = (0_i64 as i8);
            l.v79 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v79 as i64) != 0_i64) { 404 } else { 406 });
        }
        404 => {
            return Some(424);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            l.v80 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v81 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_132c370(&[l.v248, (l.v279.wrapping_add(0_i64))]);
            l.v82 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v82 as i64) != 0_i64) { 408 } else { 450 });
        }
        408 => {
            return Some(if ((l.v82 as i64) == 2_i64) { 409 } else { 449 });
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(if true { 412 } else { 428 });
        }
        412 => {
            l.v83 = l.v248;
            return Some(if (l.v248 != -2_i64) { 413 } else { 415 });
        }
        413 => {
            return Some(428);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v84 = (l.v74 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 416 } else { 420 });
        }
        416 => {
            l.v84 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v84 == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(537);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(420);
        }
        420 => {
            let _ = sub_19c7700(&[(l.v84.wrapping_add(16_i64))]);
            l.v79 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v79 as i64) == 0_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(407);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(if ((l.v79 as i64) == 1_i64) { 425 } else { 427 });
        }
        425 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(407);
        }
        426 => {
            return Some(427);
        }
        427 => {
            let _ = sub_132c370(&[l.v248, (l.v279.wrapping_add(0_i64))]);
            return Some(411);
        }
        428 => {
            l.v85 = ((l.v248.wrapping_add(8_i64)) as i128);
            l.v86 = ((l.v248.wrapping_add(24_i64)) as i128);
            l.v87 = (l.v252 as i64);
            let _ = (((l.v252 as i64).wrapping_add(40_i64)), (l.v248.wrapping_add(40_i64)));
            let _ = ((l.v87.wrapping_add(24_i64)), (l.v86 as i64));
            let _ = ((l.v87.wrapping_add(8_i64)), (l.v85 as i64));
            let _ = sub_132c610(&[l.v279]);
            let _ = (l.v255.wrapping_add(1_i64));
            let _ = (l.v87, l.v83);
            l.v88 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v88 as i64) != 0_i64) { 429 } else { 433 });
        }
        429 => {
            return Some(if ((l.v88 as i64) == 2_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(191);
        }
        431 => {
            return Some(432);
        }
        432 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(433);
        }
        433 => {
            l.v89 = l.v249;
            l.v90 = l.ptr;
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 434 } else { 436 });
        }
        434 => {
            return Some(310);
        }
        435 => {
            return Some(436);
        }
        436 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 437 } else { 438 });
        }
        437 => {
            let _ = sub_19c1270(&[]);
            return Some(438);
        }
        438 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v246 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v251 as i64)]);
            let _ = sub_19bf860(&[l.v254]);
            return Some(if ((l.v254.wrapping_add(0_i64)) != (0_i64.wrapping_add(2_i64))) { 439 } else { 447 });
        }
        439 => {
            return Some(if ((l.v254.wrapping_add(0_i64)) != 0_i64) { 440 } else { 443 });
        }
        _ => None,
    }
}

// split-helper 12/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part11(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v91 = (l.v254.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v254.wrapping_add(1_i64))]) == 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = sub_19bfb10(&[l.v91]);
            return Some(442);
        }
        442 => {
            return Some(446);
        }
        443 => {
            l.v224 = (l.v254.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v254.wrapping_add(1_i64))]) == 0_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = sub_19bf9c0(&[l.v224]);
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(691);
        }
        448 => {
            return Some(449);
        }
        449 => {
            let _ = sub_182f040(&[(l.v250 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(450);
        }
        450 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v80 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v81 as i64)]);
            return Some(410);
        }
        451 => {
            return Some(452);
        }
        452 => {
            let _ = sub_132c610(&[l.v274]);
            return Some(453);
        }
        453 => {
            let _ = sub_172770(&[0_i64, 21_i64, (l.v245 as i64), 0_i64, 0_i64]);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            let _ = sub_1724b0(&[0_i64, 51_i64, 0_i64]);
            return Some(456);
        }
        456 => {
            return Some(457);
        }
        457 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(458);
        }
        458 => {
            let _ = qmemcpy(&[l.v279, l.v262, 0_i64]);
            l.v280 = l.v10;
            l.v281 = l.v11;
            l.v282 = 8_i64;
            let _ = ((l.v283.wrapping_add(0_i64)), 0_i64);
            l.v284 = (0_i64 as i8);
            l.v246 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v24 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v24 as i64) != 0_i64) { 459 } else { 466 });
        }
        459 => {
            return Some(if ((l.v24 as i64) == 2_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(191);
        }
        461 => {
            return Some(462);
        }
        462 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(367);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(470);
        }
        466 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(367);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            let _ = __writefsbyte(&[4294965126_i64, 0_i64]);
            l.v25 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v27 = ((l.v26 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 471 } else { 472 });
        }
        471 => {
            l.v28 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v29 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(473);
        }
        472 => {
            l.v29 = (sub_19c1270(&[]) as u32);
            return Some(473);
        }
        473 => {
            l.v46 = (1_i64 as i32);
            return Some(if (((l.v28 as i64) | (l.v29 as i64)) != 0_i64) { 474 } else { 475 });
        }
        474 => {
            l.v46 = ((l.v28 as i64) as i32);
            return Some(475);
        }
        475 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v25 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v27 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) != 0_i64) { 476 } else { 478 });
        }
        476 => {
            return Some(457);
        }
        477 => {
            return Some(478);
        }
        478 => {
            l.v47 = 0_i64;
            l.v48 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v49 = (1_i64 as u64);
            l.v50 = _InterlockedExchangeAdd64(&[l.v47, 1_i64]);
            return Some(if (l.v48 == 1_i64) { 479 } else { 483 });
        }
        479 => {
            return Some(if (l.v50 < 0_i64) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part12(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(141);
        }
        481 => {
            return Some(482);
        }
        482 => {
            return Some(487);
        }
        483 => {
            return Some(if (l.v50 < 0_i64) { 484 } else { 486 });
        }
        484 => {
            return Some(141);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v49 = (0_i64 as u64);
            return Some(487);
        }
        487 => {
            l.v156 = (__readfsqword(&[4294965064_i64]) as u64);
            l.v157 = __readfsqword(&[4294965072_i64]);
            let _ = __writefsqword(&[4294965064_i64, (l.v49 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v47]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v158 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v158 as i64) == -1_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(455);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v159 = (((l.v158 as i64).wrapping_add(1_i64)) as u64);
            let _ = __writefsqword(&[4294965080_i64, (l.v159 as i64)]);
            l.v263 = ((l.v156 as i64) as u64);
            l.v264 = l.v157;
            l.v265 = ((l.v159 as i64) as u64);
            l.v266 = (__PAIR64__(&[(l.v46 as i64), (l.v29 as i64)]) as u64);
            return Some(if (0_i64 != 0_i64) { 491 } else { 493 });
        }
        491 => {
            return Some(360);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v160 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            return Some(494);
        }
        494 => {
            l.v161 = 0_i64;
            l.v162 = _InterlockedExchange64(&[0_i64, 0_i64]);
            return Some(if (l.v162 == 0_i64) { 495 } else { 546 });
        }
        495 => {
            let _ = memset(&[(l.v274.wrapping_add(16_i64)), 0_i64, 24_i64]);
            let _ = (l.v274, 0_i64);
            let _ = ((l.v274.wrapping_add(8_i64)), (0_i64.wrapping_shr((2_i64 as u32))));
            let _ = ((l.v274.wrapping_add(48_i64)), 0_i64);
            l.v275 = (((((l.v275 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v163 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v164 = (l.v160 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 496 } else { 500 });
        }
        496 => {
            l.v164 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            l.v163 = (0_i64 != 0_i64);
            return Some(if (l.v164 == 0_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(498);
        }
        498 => {
            let _ = sub_172770(&[0_i64, 27_i64, (l.v245 as i64), 0_i64, 0_i64]);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v165 = l.v164;
            l.v166 = _InterlockedIncrement64(&[l.v165]);
            return Some(if ((((if (l.v166 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v163 as i64)) | (if (l.v166 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(141);
        }
        502 => {
            return Some(503);
        }
        503 => {
            let _ = (0_i64, 0_i64);
            l.v257 = (l.v165.wrapping_add(2_i64));
            let _ = ((l.v255.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v255.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v255.wrapping_add(2_i64)), 0_i64);
            l.v167 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v167 as i64) == 0_i64) { 504 } else { 506 });
        }
        504 => {
            return Some(510);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(if true { 508 } else { 543 });
        }
        508 => {
            l.v168 = (2_i64 as u8);
            return Some(if ((l.v167 as i64) != 2_i64) { 509 } else { 511 });
        }
        509 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(510);
        }
        510 => {
            l.v168 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v27 = ((((((l.v27 as i64) >> 8) << 8) | ((__readfsbyte(&[4294965125_i64]) as u8) as i64))) as u32);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            return Some(511);
        }
        511 => {
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            l.v169 = -2_i64;
            return Some(if (sub_19c1460(&[l.v248, (l.v255.wrapping_add(0_i64))]) != 0_i64) { 512 } else { 515 });
        }
        512 => {
            let _ = sub_132c370(&[l.v248, (l.v279.wrapping_add(0_i64))]);
            l.v169 = -3_i64;
            return Some(if (l.v248 != -2_i64) { 513 } else { 514 });
        }
        513 => {
            let _ = qmemcpy(&[l.v253, (l.v248.wrapping_add(8_i64)), 0_i64]);
            l.v169 = l.v248;
            return Some(514);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(if ((l.v168 as i64) != 2_i64) { 516 } else { 523 });
        }
        516 => {
            l.v170 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v170 as i64) == 0_i64) { 517 } else { 519 });
        }
        517 => {
            return Some(544);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(if ((l.v170 as i64) != 2_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part13(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c9330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(543);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(523);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(if (l.v169 != -3_i64) { 525 } else { 534 });
        }
        525 => {
            let _ = qmemcpy(&[l.v254, l.v253, 0_i64]);
            let _ = l.v257;
            return Some(if (l.v169 != -2_i64) { 526 } else { 530 });
        }
        526 => {
            l.v215 = (l.v252 as i64);
            let _ = ((l.v252 as i64), l.v169);
            l.v216 = (l.v254 as i128);
            l.v217 = ((l.v254.wrapping_add(2_i64)) as i128);
            let _ = ((l.v215.wrapping_add(40_i64)), (l.v254.wrapping_add(4_i64)));
            let _ = ((l.v215.wrapping_add(24_i64)), (l.v217 as i64));
            let _ = ((l.v215.wrapping_add(8_i64)), (l.v216 as i64));
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            let _ = sub_19c1b70(&[l.v248]);
            return Some(if ((l.v274.wrapping_add(32_i64)) != 0_i64) { 527 } else { 528 });
        }
        527 => {
            let _ = (l.v274.wrapping_add(40_i64));
            return Some(528);
        }
        528 => {
            l.v89 = l.v249;
            l.v90 = l.ptr;
            return Some(667);
        }
        529 => {
            return Some(530);
        }
        530 => {
            let _ = (l.v248, l.v274);
            let _ = ((l.v248.wrapping_add(8_i64)), l.v275);
            let _ = ((l.v248.wrapping_add(16_i64)), (l.v274.wrapping_add(8_i64)));
            let _ = ((l.v248.wrapping_add(24_i64)), (l.v274.wrapping_add(16_i64)));
            let _ = sub_19c1b70(&[l.v248]);
            return Some(if ((l.v274.wrapping_add(32_i64)) != 0_i64) { 531 } else { 532 });
        }
        531 => {
            let _ = (l.v274.wrapping_add(40_i64));
            return Some(532);
        }
        532 => {
            return Some(494);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v171 = (l.v160 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 535 } else { 539 });
        }
        535 => {
            l.v171 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v171 == 0_i64) { 536 } else { 538 });
        }
        536 => {
            return Some(537);
        }
        537 => {
            let _ = sub_172770(&[0_i64, 43_i64, (l.v245 as i64), 0_i64, 0_i64]);
            return Some(538);
        }
        538 => {
            return Some(539);
        }
        539 => {
            let _ = sub_19c7700(&[(l.v171.wrapping_add(16_i64))]);
            l.v167 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v167 as i64) == 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(510);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(507);
        }
        543 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(544);
        }
        544 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v168 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v27 as i64)]);
            return Some(524);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(if (_InterlockedIncrement64(&[0_i64]) <= 0_i64) { 547 } else { 549 });
        }
        547 => {
            return Some(141);
        }
        548 => {
            return Some(549);
        }
        549 => {
            let _ = (l.v274, 0_i64);
            let _ = ((l.v274.wrapping_add(8_i64)), l.v161);
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v274.wrapping_add(24_i64)), l.v162);
            let _ = ((l.v274.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v274.wrapping_add(48_i64)), 8_i64);
            l.v275 = 0_i64;
            l.v276 = 0_i64;
            l.v172 = 0_i64;
            l.v173 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v173 as i64) <= 2_i64) { 550 } else { 551 });
        }
        550 => {
            l.v243 = 0_i64;
            l.v244 = sub_224f20(&[(l.v173 as i64)]);
            l.v172 = l.v243;
            l.v175 = l.v244;
            return Some(555);
        }
        551 => {
            l.v174 = _InterlockedIncrement64(&[((l.v173 as i64).wrapping_sub(16_i64))]);
            return Some(if ((((if (l.v174 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v173 as i64), 2_i64])) | (if (l.v174 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 552 } else { 554 });
        }
        552 => {
            return Some(141);
        }
        553 => {
            return Some(554);
        }
        554 => {
            l.v175 = ((l.v173 as i64).wrapping_sub(16_i64));
            return Some(555);
        }
        555 => {
            let _ = sub_19c9330(&[(l.v172.wrapping_add(128_i64)), (l.v175.wrapping_add(2_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v175]) == 0_i64) { 556 } else { 557 });
        }
        556 => {
            let _ = sub_182f2d0(&[l.v175]);
            return Some(557);
        }
        557 => {
            return Some(if (l.v274 == 1_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(260);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part14(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 561 } else { 563 });
        }
        561 => {
            return Some(258);
        }
        562 => {
            return Some(563);
        }
        563 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            l.v115 = (l.v274.wrapping_add(24_i64));
            let _ = ((l.v274.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v115 == 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(256);
        }
        565 => {
            return Some(566);
        }
        566 => {
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            l.v176 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v176 as i64) != 0_i64) { 567 } else { 571 });
        }
        567 => {
            return Some(if ((l.v176 as i64) == 2_i64) { 568 } else { 570 });
        }
        568 => {
            return Some(253);
        }
        569 => {
            return Some(570);
        }
        570 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(571);
        }
        571 => {
            l.v251 = (__readfsqword(&[4294965096_i64]) as u64);
            let _ = __writefsqword(&[4294965096_i64, l.v274]);
            l.v177 = (l.v274.wrapping_add(8_i64));
            let _ = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)), 1_i64);
            let _ = ((l.v269.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v269.wrapping_add(1_i64)), (l.v177.wrapping_add(128_i64)));
            let _ = (0_i64, l.v269);
            l.v257 = l.v269;
            l.v258 = (0_i64 as u64);
            let _ = ((l.v115.wrapping_add(144_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v115.wrapping_add(152_i64)), (l.v178 as i64));
            return Some(572);
        }
        572 => {
            return Some(if true { 573 } else { 624 });
        }
        573 => {
            l.v179 = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)) as i8);
            let _ = (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)), 0_i64);
            return Some(if ((l.v179 as i64) == 0_i64) { 575 } else { 577 });
        }
        574 => {
            let _ = ((l.v115.wrapping_add(152_i64)), (l.v211 as i64));
            return Some(572);
        }
        575 => {
            return Some(608);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 578 } else { 580 });
        }
        578 => {
            return Some(579);
        }
        579 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(580);
        }
        580 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(if ((l.v274.wrapping_add(24_i64)) != 0_i64) { 581 } else { 582 });
        }
        581 => {
            let _ = sub_6c99f0(&[(l.v274.wrapping_add(24_i64))]);
            l.v180 = ((l.v274.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(583);
        }
        582 => {
            l.v180 = 0_i64;
            return Some(583);
        }
        583 => {
            let _ = ((l.v274.wrapping_add(24_i64)), l.v115);
            let _ = ((l.v274.wrapping_add(16_i64)), l.v180);
            l.v181 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v181 as i64) != 0_i64) { 584 } else { 588 });
        }
        584 => {
            return Some(if ((l.v181 as i64) != 1_i64) { 585 } else { 587 });
        }
        585 => {
            let _ = sub_132c370(&[l.v248, (l.v279.wrapping_add(0_i64))]);
            return Some(595);
        }
        586 => {
            return Some(587);
        }
        587 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(588);
        }
        588 => {
            l.v182 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v183 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_132c370(&[l.v248, (l.v279.wrapping_add(0_i64))]);
            l.v184 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v184 as i64) == 0_i64) { 589 } else { 591 });
        }
        589 => {
            return Some(593);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(if ((l.v184 as i64) != 2_i64) { 592 } else { 594 });
        }
        592 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(593);
        }
        593 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v182 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v183 as i64)]);
            return Some(594);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 596 } else { 598 });
        }
        596 => {
            return Some(597);
        }
        597 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(598);
        }
        598 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            l.v115 = (l.v274.wrapping_add(24_i64));
            let _ = ((l.v274.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v115 == 0_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part15(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = sub_172730(&[0_i64, 12_i64, 0_i64, l.v126, l.v118, l.v119]);
            return Some(601);
        }
        601 => {
            let _ = ((l.v274.wrapping_add(16_i64)), 0_i64);
            l.v185 = l.v248;
            let _ = qmemcpy(&[l.v253, (l.v248.wrapping_add(8_i64)), 0_i64]);
            return Some(if (l.v248 != -2_i64) { 602 } else { 607 });
        }
        602 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v251 as i64)]);
            let _ = qmemcpy(&[l.v255, l.v253, 0_i64]);
            return Some(if (l.v248 == -3_i64) { 603 } else { 605 });
        }
        603 => {
            return Some(191);
        }
        604 => {
            return Some(605);
        }
        605 => {
            let _ = qmemcpy(&[l.v248, l.v255, 48_i64]);
            l.v90 = l.ptr;
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(662);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v186 = (((l.v274.wrapping_add(8_i64)).wrapping_add(456_i64)) as i32);
            return Some(if ((l.v186 as i64) != 0_i64) { 609 } else { 611 });
        }
        609 => {
            return Some(624);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v188 = ((l.v115.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v188 as i64) != -1_i64) { 613 } else { 616 });
        }
        613 => {
            l.v189 = (l.v115.wrapping_add(144_i64));
            l.v260 = sub_18308d0(&[1_i64]);
            l.v261 = (((((l.v261 as i64) >> 32) << 32) | (((l.v190 as i64) as u32) as i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v189);
            let _ = ((((l.v253.wrapping_add(1_i64)) as u32) as i64), (l.v188 as i64));
            let _ = sub_18307c0(&[l.v248, l.v260, l.v253]);
            l.v191 = (((l.v248.wrapping_add(16_i64)).wrapping_add((1000000000_i64.wrapping_mul((l.v248.wrapping_add(8_i64)))))) | ((if ((((l.v248.wrapping_add(16_i64)).wrapping_add(((l.v248.wrapping_add(8_i64)).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if ((l.v248.wrapping_add(0_i64)) != 0_i64) { 614 } else { 615 });
        }
        614 => {
            l.v191 = 0_i64;
            return Some(615);
        }
        615 => {
            let _ = ((l.v115.wrapping_add(120_i64)), l.v191);
            return Some(616);
        }
        616 => {
            l.v192 = (l.v274.wrapping_add(8_i64));
            l.v136 = l.v115;
            let _ = (l.v115, -1_i64);
            return Some(if (l.v136 == -1_i64) { 617 } else { 619 });
        }
        617 => {
            return Some(206);
        }
        618 => {
            return Some(619);
        }
        619 => {
            let _ = (l.v270, l.v136);
            let _ = ((l.v270.wrapping_add(72_i64)), (l.v115.wrapping_add(72_i64)));
            l.v193 = ((l.v115.wrapping_add(8_i64)) as i128);
            l.v194 = ((l.v115.wrapping_add(24_i64)) as i128);
            l.v195 = ((l.v115.wrapping_add(40_i64)) as i128);
            let _ = ((l.v270.wrapping_add(56_i64)), (l.v115.wrapping_add(56_i64)));
            let _ = ((l.v270.wrapping_add(40_i64)), (l.v195 as i64));
            let _ = ((l.v270.wrapping_add(24_i64)), (l.v194 as i64));
            let _ = ((l.v270.wrapping_add(8_i64)), (l.v193 as i64));
            let _ = ((l.v192.wrapping_add(18_i64)), (l.v115.wrapping_add(120_i64)));
            let _ = ((l.v192.wrapping_add(20_i64)), (l.v115.wrapping_add(128_i64)));
            let _ = ((l.v192.wrapping_add(21_i64)), (l.v115.wrapping_add(136_i64)));
            l.v196 = sub_19d1d60(&[(l.v274.wrapping_add(8_i64)), l.v115, (l.v192.wrapping_add(16_i64)), l.v270, 0_i64]);
            l.v115 = l.v196;
            return Some(if (l.v196 != -1_i64) { 620 } else { 621 });
        }
        620 => {
            let _ = sub_19c0980(&[l.v196]);
            return Some(621);
        }
        621 => {
            let _ = ((l.v115.wrapping_add(80_i64)), (l.v270.wrapping_add(80_i64)));
            let _ = ((l.v115.wrapping_add(64_i64)), (l.v270.wrapping_add(64_i64)));
            l.v197 = (l.v270 as i128);
            l.v198 = ((l.v270.wrapping_add(16_i64)) as i128);
            l.v199 = ((l.v270.wrapping_add(32_i64)) as i128);
            l.v200 = ((l.v270.wrapping_add(48_i64)) as i128);
            return Some(622);
        }
        622 => {
            let _ = ((l.v115.wrapping_add(48_i64)), (l.v200 as i64));
            let _ = ((l.v115.wrapping_add(32_i64)), (l.v199 as i64));
            let _ = ((l.v115.wrapping_add(16_i64)), (l.v198 as i64));
            let _ = (l.v115, (l.v197 as i64));
            return Some(623);
        }
        623 => {
            let _ = ((l.v115.wrapping_add(144_i64)), sub_18308d0(&[1_i64]));
            return Some(572);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(if ((l.v115.wrapping_add(168_i64)) == 0_i64) { 626 } else { 655 });
        }
        626 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v115.wrapping_add(160_i64))]); 0_i64 });
            l.v187 = sub_19d1c60(&[l.v115, ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64))]);
            return Some(if (l.v187 == 0_i64) { 627 } else { 651 });
        }
        627 => {
            l.v201 = ((l.v115.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v201 as i64) != -1_i64) { 628 } else { 631 });
        }
        628 => {
            l.v202 = (l.v115.wrapping_add(144_i64));
            l.v260 = sub_18308d0(&[1_i64]);
            l.v261 = (((((l.v261 as i64) >> 32) << 32) | (((l.v203 as i64) as u32) as i64)));
            let _ = ((l.v253.wrapping_add(0_i64)), l.v202);
            let _ = ((((l.v253.wrapping_add(1_i64)) as u32) as i64), (l.v201 as i64));
            let _ = sub_18307c0(&[l.v248, l.v260, l.v253]);
            l.v204 = (((l.v248.wrapping_add(16_i64)).wrapping_add((1000000000_i64.wrapping_mul((l.v248.wrapping_add(8_i64)))))) | ((if ((((l.v248.wrapping_add(16_i64)).wrapping_add(((l.v248.wrapping_add(8_i64)).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if ((l.v248.wrapping_add(0_i64)) != 0_i64) { 629 } else { 630 });
        }
        629 => {
            l.v204 = 0_i64;
            return Some(630);
        }
        630 => {
            let _ = ((l.v115.wrapping_add(120_i64)), l.v204);
            return Some(631);
        }
        631 => {
            return Some(if ((l.v115.wrapping_add(112_i64)) != 0_i64) { 632 } else { 634 });
        }
        632 => {
            return Some(639);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if ((l.v274.wrapping_add(32_i64)) >= 0_i64) { 635 } else { 637 });
        }
        635 => {
            return Some(636);
        }
        636 => {
            let _ = sub_172700(&[0_i64]);
            return Some(637);
        }
        637 => {
            return Some(if (l.v275 != 0_i64) { 638 } else { 640 });
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v205 = (l.v274.wrapping_add(8_i64));
            l.v206 = ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64));
            return Some(644);
        }
        _ => None,
    }
}

// split-helper 17/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part16(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d21c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v205 = (l.v274.wrapping_add(8_i64));
            l.v206 = ((l.v274.wrapping_add(8_i64)).wrapping_add(128_i64));
            return Some(if (((l.v274.wrapping_add(8_i64)).wrapping_add(472_i64)) == 0_i64) { 641 } else { 643 });
        }
        641 => {
            l.v115 = sub_19d1e90(&[(l.v274.wrapping_add(8_i64)), l.v115, l.v206]);
            return Some(623);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v136 = l.v115;
            let _ = (l.v115, -1_i64);
            return Some(if (l.v136 == -1_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(206);
        }
        646 => {
            return Some(647);
        }
        647 => {
            let _ = (l.v271, l.v136);
            let _ = ((l.v271.wrapping_add(72_i64)), (l.v115.wrapping_add(72_i64)));
            l.v207 = ((l.v115.wrapping_add(8_i64)) as i128);
            l.v208 = ((l.v115.wrapping_add(24_i64)) as i128);
            l.v209 = ((l.v115.wrapping_add(40_i64)) as i128);
            let _ = ((l.v271.wrapping_add(56_i64)), (l.v115.wrapping_add(56_i64)));
            let _ = ((l.v271.wrapping_add(40_i64)), (l.v209 as i64));
            let _ = ((l.v271.wrapping_add(24_i64)), (l.v208 as i64));
            let _ = ((l.v271.wrapping_add(8_i64)), (l.v207 as i64));
            let _ = ((l.v205.wrapping_add(18_i64)), (l.v115.wrapping_add(120_i64)));
            let _ = ((l.v205.wrapping_add(20_i64)), (l.v115.wrapping_add(128_i64)));
            let _ = ((l.v205.wrapping_add(21_i64)), (l.v115.wrapping_add(136_i64)));
            l.v210 = sub_19d1d60(&[(l.v274.wrapping_add(8_i64)), l.v115, l.v206, l.v271, 0_i64]);
            l.v115 = l.v210;
            return Some(if (l.v210 != -1_i64) { 648 } else { 649 });
        }
        648 => {
            let _ = sub_19c0980(&[l.v210]);
            return Some(649);
        }
        649 => {
            let _ = ((l.v115.wrapping_add(80_i64)), (l.v271.wrapping_add(80_i64)));
            let _ = ((l.v115.wrapping_add(64_i64)), (l.v271.wrapping_add(64_i64)));
            l.v197 = (l.v271 as i128);
            l.v198 = ((l.v271.wrapping_add(16_i64)) as i128);
            l.v199 = ((l.v271.wrapping_add(32_i64)) as i128);
            l.v200 = ((l.v271.wrapping_add(48_i64)) as i128);
            return Some(622);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v115 = sub_19d21c0(&[(l.v274.wrapping_add(8_i64)), l.v187, l.v115]);
            return Some(if ((((l.v186 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 652 } else { 654 });
        }
        652 => {
            return Some(612);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(625);
        }
        655 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v251 as i64)]);
            let _ = qmemcpy(&[l.v248, l.v254, 48_i64]);
            l.v185 = -2_i64;
            l.v90 = l.ptr;
            return Some(if ((l.v274.wrapping_add(16_i64)) != 0_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(217);
        }
        657 => {
            return Some(658);
        }
        658 => {
            let _ = ((l.v274.wrapping_add(16_i64)), -1_i64);
            return Some(if ((l.v274.wrapping_add(24_i64)) != 0_i64) { 659 } else { 661 });
        }
        659 => {
            let _ = sub_6c99f0(&[(l.v274.wrapping_add(24_i64))]);
            l.v219 = ((l.v274.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(663);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v219 = 0_i64;
            return Some(663);
        }
        663 => {
            let _ = ((l.v274.wrapping_add(24_i64)), l.v115);
            let _ = ((l.v274.wrapping_add(16_i64)), l.v219);
            let _ = sub_132c6e0(&[l.v274]);
            return Some(if (l.v185 == -2_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(189);
        }
        665 => {
            return Some(666);
        }
        666 => {
            l.v234 = (l.v252 as i64);
            let _ = ((l.v252 as i64), l.v185);
            let _ = qmemcpy(&[(l.v234.wrapping_add(8_i64)), l.v248, 48_i64]);
            l.v89 = l.v249;
            return Some(667);
        }
        667 => {
            l.v235 = ((l.v266 as i64) as i128);
            l.v236 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v236 as i64) != 0_i64) { 668 } else { 675 });
        }
        668 => {
            l.v252 = ((l.v266 as i64) as i128);
            return Some(if ((l.v236 as i64) == 2_i64) { 669 } else { 671 });
        }
        669 => {
            return Some(191);
        }
        670 => {
            return Some(671);
        }
        671 => {
            let _ = sub_182f040(&[(l.v246 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v89 = l.v249;
            l.v90 = l.ptr;
            l.v235 = ((l.v252 as i64) as i128);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(310);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(679);
        }
        675 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(310);
        }
        677 => {
            return Some(678);
        }
        678 => {
            return Some(679);
        }
        679 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 680 } else { 681 });
        }
        _ => None,
    }
}

// split-helper 18/18 | addr=0x1329530 | source=crates/kr-platform/src/lib.rs:141 | blocks=680..704
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1329530_part17(l: &mut Locals1329530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v252 = ((l.v235 as i64) as i128);
            let _ = sub_19c1270(&[]);
            return Some(681);
        }
        681 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = sub_19bf860(&[(l.v263 as i64)]);
            return Some(if ((l.v263 as i64) != 2_i64) { 682 } else { 690 });
        }
        682 => {
            return Some(if ((l.v263 as i64) != 0_i64) { 683 } else { 686 });
        }
        683 => {
            l.v237 = l.v264;
            return Some(if (_InterlockedDecrement64(&[l.v264]) == 0_i64) { 684 } else { 685 });
        }
        684 => {
            let _ = sub_19bfb10(&[l.v237]);
            return Some(685);
        }
        685 => {
            return Some(689);
        }
        686 => {
            l.v238 = l.v264;
            return Some(if (_InterlockedDecrement64(&[l.v264]) == 0_i64) { 687 } else { 688 });
        }
        687 => {
            let _ = sub_19bf9c0(&[l.v238]);
            return Some(688);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(690);
        }
        690 => {
            let _ = sub_132c610(&[l.v279]);
            return Some(691);
        }
        691 => {
            let _ = sub_19bf860(&[l.v267]);
            return Some(if (l.v267 != 2_i64) { 692 } else { 700 });
        }
        692 => {
            return Some(if (l.v267 != 0_i64) { 693 } else { 696 });
        }
        693 => {
            l.v239 = l.v268;
            return Some(if (_InterlockedDecrement64(&[l.v268]) == 0_i64) { 694 } else { 695 });
        }
        694 => {
            let _ = sub_19bfb10(&[l.v239]);
            return Some(695);
        }
        695 => {
            return Some(699);
        }
        696 => {
            l.v240 = l.v268;
            return Some(if (_InterlockedDecrement64(&[l.v268]) == 0_i64) { 697 } else { 698 });
        }
        697 => {
            let _ = sub_19bf9c0(&[l.v240]);
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(if (l.v89 != 0_i64) { 701 } else { 703 });
        }
        701 => {
            return Some(702);
        }
        702 => {
            let _ = free(&[l.v90]);
            return Some(703);
        }
        703 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1329530 | size=11827B | source=crates/kr-platform/src/lib.rs:141
// attributed_module=kr_platform | attr_crate=kr-platform | attr_source=crates/kr-platform/src/lib.rs:141 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1329530(mut a1: i64, mut a2: i64) {
    let mut l = Locals1329530 {
        a1,
        a2,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i32,
        v104: 0_u8,
        v105: 0_i64,
        v106: 0_u8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u8,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u8,
        v120: 0_i32,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_u8,
        v124: 0_u8,
        v125: 0_u8,
        v126: 0_i64,
        v127: 0_u8,
        v128: 0_i64,
        v129: 0_i32,
        v13: 0_u32,
        v130: 0_i64,
        v131: 0_i32,
        v132: 0_i64,
        v133: 0_i32,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_u32,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i32,
        v146: 0_i64,
        v147: 0_i32,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u32,
        v150: 0_i64,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_u64,
        v159: 0_u64,
        v16: 0_u32,
        v160: 0_u64,
        v161: 0_i64,
        v162: 0_i64,
        v163: false,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i32,
        v168: 0_u8,
        v169: 0_i64,
        v17: 0_u32,
        v170: 0_u8,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u8,
        v177: 0_i64,
        v178: 0_i32,
        v179: 0_i8,
        v18: 0_u8,
        v180: 0_i64,
        v181: 0_u8,
        v182: 0_u8,
        v183: 0_u8,
        v184: 0_u8,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_i64,
        v188: 0_i32,
        v189: 0_i64,
        v19: 0_u32,
        v190: 0_i32,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v2: false,
        v20: 0_u32,
        v200: 0_i128,
        v201: 0_i32,
        v202: 0_i64,
        v203: 0_i32,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0_i128,
        v21: 0_u32,
        v210: 0_i64,
        v211: 0_i32,
        v212: 0_i64,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_u8,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i128,
        v228: 0_u8,
        v229: 0_i64,
        v23: 0_u32,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_u8,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u8,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i8,
        v246: 0_u64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u32,
        v250: 0_u64,
        v251: 0_u64,
        v252: 0_i128,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_u64,
        v26: 0_u32,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_u64,
        v264: 0_i64,
        v265: 0_u64,
        v266: 0_u64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u32,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i8,
        v279: 0_i64,
        v28: 0_u32,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i8,
        v29: 0_u32,
        v3: 0_i64,
        v30: 0_i32,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_u8,
        v40: 0_i64,
        v41: 0_i32,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u32,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_u64,
        v56: false,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u32,
        v60: 0_i32,
        v61: 0_u8,
        v62: 0_u8,
        v63: 0_u8,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u32,
        v69: 0_i64,
        v7: 0_u32,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_u64,
        v75: false,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i32,
        v8: 0_u32,
        v80: 0_u8,
        v81: 0_u8,
        v82: 0_u8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_u8,
        v89: 0_i64,
        v9: 0_u32,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i64,
        v99: false,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1329530_part0(&mut l, _pc),
            1 => sub_1329530_part1(&mut l, _pc),
            2 => sub_1329530_part2(&mut l, _pc),
            3 => sub_1329530_part3(&mut l, _pc),
            4 => sub_1329530_part4(&mut l, _pc),
            5 => sub_1329530_part5(&mut l, _pc),
            6 => sub_1329530_part6(&mut l, _pc),
            7 => sub_1329530_part7(&mut l, _pc),
            8 => sub_1329530_part8(&mut l, _pc),
            9 => sub_1329530_part9(&mut l, _pc),
            10 => sub_1329530_part10(&mut l, _pc),
            11 => sub_1329530_part11(&mut l, _pc),
            12 => sub_1329530_part12(&mut l, _pc),
            13 => sub_1329530_part13(&mut l, _pc),
            14 => sub_1329530_part14(&mut l, _pc),
            15 => sub_1329530_part15(&mut l, _pc),
            16 => sub_1329530_part16(&mut l, _pc),
            17 => sub_1329530_part17(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=388 | chunks=10
#[allow(dead_code)]
struct Locals6C5FD0 {
    a1: i64,
    a2: i64,
    v10: u32,
    v100: i128,
    v101: i128,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i32,
    v108: i64,
    v109: i32,
    v11: u32,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i64,
    v117: i32,
    v118: i64,
    v119: i64,
    v12: u32,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u8,
    v130: i64,
    v131: u64,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u32,
    v140: i64,
    v141: i128,
    v142: u8,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i8,
    v15: u32,
    v150: u64,
    v151: i128,
    v152: i64,
    v153: i64,
    v155: i128,
    v156: u32,
    v157: i32,
    v158: u64,
    v159: i64,
    v16: u32,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: u64,
    v167: i64,
    v168: u64,
    v169: i64,
    v17: u32,
    v170: i64,
    v171: i64,
    v172: i128,
    v173: i64,
    v174: i64,
    v175: i128,
    v176: i64,
    v177: i64,
    v178: i128,
    v179: i128,
    v18: u32,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i8,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i8,
    v19: i32,
    v2: u8,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i32,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: u64,
    v32: u64,
    v33: u64,
    v34: bool,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: u8,
    v4: i64,
    v40: u8,
    v41: u8,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u8,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u32,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: bool,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i32,
    v66: u8,
    v67: i64,
    v68: u8,
    v69: i64,
    v7: u8,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u8,
    v79: i64,
    v8: u32,
    v80: i64,
    v81: i64,
    v82: i32,
    v83: i8,
    v84: i64,
    v85: u8,
    v86: u8,
    v87: u8,
    v88: i64,
    v89: u8,
    v9: u32,
    v90: i64,
    v91: i32,
    v92: i64,
    v93: i32,
    v94: i64,
    v95: i32,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
}

// split-helper 1/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part0(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c87d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c97b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ((l.v165 as i64), l.a1);
            l.v164 = (l.a2.wrapping_add(8_i64));
            l.v4 = (l.a2.wrapping_add(16_i64));
            l.v5 = (l.a2.wrapping_add(32_i64));
            l.v6 = (l.a2.wrapping_add(40_i64));
            return Some(if (0_i64 != 2_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1aa8c0(&[]);
            return Some(2);
        }
        2 => {
            let _ = sub_19bf040(&[l.v170, 0_i64, 0_i64]);
            l.v159 = l.v5;
            l.v163 = l.a2;
            return Some(if (0_i64 == 1_i64) { 3 } else { 95 });
        }
        3 => {
            l.v162 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v7 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v7 as i64) != 0_i64) { 4 } else { 90 });
        }
        4 => {
            return Some(if ((l.v7 as i64) != 1_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(186);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_182f040(&[(l.v162 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 8 } else { 89 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = __writefsbyte(&[4294965126_i64, 1_i64]);
            l.v8 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v10 = ((l.v9 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 10 } else { 11 });
        }
        10 => {
            l.v11 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v12 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(12);
        }
        11 => {
            l.v12 = (0_i64 as u32);
            return Some(12);
        }
        12 => {
            l.v19 = (1_i64 as i32);
            return Some(if (((l.v11 as i64) | (l.v12 as i64)) != 0_i64) { 13 } else { 14 });
        }
        13 => {
            l.v19 = ((l.v11 as i64) as i32);
            return Some(14);
        }
        14 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v8 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v10 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) == 0_i64) { 15 } else { 87 });
        }
        15 => {
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v22 = (1_i64 as u64);
            l.v23 = _InterlockedExchangeAdd64(&[l.v20, 1_i64]);
            return Some(if (l.v21 == 1_i64) { 16 } else { 20 });
        }
        16 => {
            return Some(if (l.v23 < 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(84);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(24);
        }
        20 => {
            return Some(if (l.v23 < 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(84);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v22 = (0_i64 as u64);
            return Some(24);
        }
        24 => {
            l.v29 = (__readfsqword(&[4294965064_i64]) as u64);
            l.v30 = (__readfsqword(&[4294965072_i64]) as u64);
            let _ = __writefsqword(&[4294965064_i64, (l.v22 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v20]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v31 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v31 as i64) != -1_i64) { 25 } else { 85 });
        }
        25 => {
            l.v32 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            let _ = __writefsqword(&[4294965080_i64, (l.v32 as i64)]);
            let _ = (0_i64, (l.v29 as i64));
            let _ = ((l.v155 as i64), (l.v30 as i64));
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), (l.v32 as i64));
            l.v156 = ((l.v12 as i64) as u32);
            l.v157 = ((l.v19 as i64) as i32);
            l.v176 = l.v164;
            l.v177 = l.v4;
            let _ = ((l.v178 as i64), l.v5);
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), l.v6);
            l.v183 = (0_i64 as i8);
            l.v33 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            l.v34 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v35 = (l.v33 as i64);
            l.v150 = ((((((l.v150 as i64) >> 32) << 32) | (((l.v12 as i64) as u32) as i64))) as u64);
            l.v158 = ((((((l.v158 as i64) >> 32) << 32) | (((l.v19 as i64) as u32) as i64))) as u64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 26 } else { 29 });
        }
        26 => {
            l.v35 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            l.v34 = (0_i64 != 0_i64);
            return Some(if (l.v35 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_6c97b0(&[l.v176]);
            let _ = sub_172770(&[0_i64, 21_i64, (l.v149 as i64), 0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v36 = l.v35;
            l.v37 = _InterlockedIncrement64(&[l.v36]);
            return Some(if (!((((if (l.v37 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v34 as i64)) | (if (l.v37 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 30 } else { 83 });
        }
        30 => {
            let _ = ((l.v151 as i64), 0_i64);
            let _ = (((l.v151 as i64).wrapping_add(1_i64)), (l.v36.wrapping_add(2_i64)));
            let _ = (l.v152, (l.v151 as i64));
            let _ = ((l.v152.wrapping_add(8_i64)), (l.v151 as i64));
            let _ = ((l.v152.wrapping_add(16_i64)), 0_i64);
            l.v184 = l.v164;
            l.v185 = l.v4;
            l.v186 = l.v159;
            l.v187 = l.v6;
            l.v188 = (0_i64 as i8);
            l.v38 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v38 as i64) != 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(51);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v39 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v40 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_6c87d0(&[(l.v166 as i64), l.v184, l.v152]);
            l.v41 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v41 as i64) != 0_i64) { 35 } else { 81 });
        }
        35 => {
            return Some(if ((l.v41 as i64) == 2_i64) { 36 } else { 80 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if true { 39 } else { 55 });
        }
        39 => {
            l.v42 = (l.v166 as i64);
            return Some(if ((l.v166 as i64) != -2_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part1(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c87d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c97b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(55);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v43 = (l.v33 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 43 } else { 47 });
        }
        43 => {
            l.v43 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v43 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(333);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_19c7700(&[(l.v43.wrapping_add(16_i64))]);
            l.v38 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v38 as i64) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(34);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v38 as i64) == 1_i64) { 52 } else { 54 });
        }
        52 => {
            let _ = sub_182f040(&[(l.v162 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(34);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = sub_6c87d0(&[(l.v166 as i64), l.v184, l.v152]);
            return Some(38);
        }
        55 => {
            l.v44 = (l.v165 as i64);
            let _ = (((l.v165 as i64).wrapping_add(8_i64)), l.v167);
            let _ = sub_6c97b0(&[l.v184]);
            let _ = ((l.v151 as i64).wrapping_add(1_i64));
            let _ = (l.v44, l.v42);
            l.v48 = (__readfsbyte(&[4294965128_i64]) as u8);
            l.v49 = l.v159;
            l.v50 = l.v163;
            return Some(if ((l.v48 as i64) != 0_i64) { 56 } else { 63 });
        }
        56 => {
            return Some(if ((l.v48 as i64) == 2_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(186);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_182f040(&[(l.v162 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v51 = ((l.v150 as i64) as u32);
            l.v52 = (l.v158 as i64);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(354);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(67);
        }
        63 => {
            l.v51 = ((l.v150 as i64) as u32);
            l.v52 = (l.v158 as i64);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(354);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_19c1270(&[l.v46, l.v47, l.v45, l.v52]);
            l.v52 = (((((l.v52 as i64) >> 32) << 32) | (((l.v158 as i64) as u32) as i64)));
            l.v51 = ((l.v150 as i64) as u32);
            return Some(69);
        }
        69 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v51 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, l.v52]);
            let _ = sub_19bf860(&[0_i64]);
            return Some(if (0_i64 != (0_i64.wrapping_add(2_i64))) { 70 } else { 78 });
        }
        70 => {
            return Some(if (0_i64 != 0_i64) { 71 } else { 74 });
        }
        71 => {
            l.v53 = (l.v155 as i64);
            return Some(if (_InterlockedDecrement64(&[(l.v155 as i64)]) == 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_19bfb10(&[l.v53]);
            return Some(73);
        }
        73 => {
            return Some(77);
        }
        74 => {
            l.v120 = (l.v155 as i64);
            return Some(if (_InterlockedDecrement64(&[(l.v155 as i64)]) == 0_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_19bf9c0(&[l.v120]);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(374);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part2(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_182f040(&[(l.v162 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(81);
        }
        81 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v39 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v40 as i64)]);
            return Some(37);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = BUG(&[]);
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_1724b0(&[0_i64, 51_i64, 0_i64]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(89);
        }
        89 => {
            return Some(94);
        }
        90 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(9);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = sub_1724b0(&[0_i64, 561_i64, 0_i64]);
            return Some(95);
        }
        95 => {
            l.v184 = l.v164;
            l.v185 = l.v4;
            l.v186 = l.v5;
            l.v187 = l.v6;
            l.v188 = (0_i64 as i8);
            l.v150 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v13 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v13 as i64) == 0_i64) { 96 } else { 101 });
        }
        96 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(108);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = sub_1724b0(&[0_i64, 561_i64, 0_i64]);
            return Some(101);
        }
        101 => {
            return Some(if ((l.v13 as i64) == 2_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(186);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(100);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            let _ = __writefsbyte(&[4294965126_i64, 0_i64]);
            l.v14 = (sub_19c91c0(&[(0_i64.wrapping_add(((0_i64.wrapping_shl((8_i64 as u32))).wrapping_add(544_i64))))]) as u32);
            l.v16 = ((l.v15 as i64) as u32);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) != 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v17 = (__readfsdword(&[4294965120_i64]) as u32);
            l.v18 = (__readfsdword(&[4294965116_i64]) as u32);
            return Some(111);
        }
        110 => {
            l.v18 = (0_i64 as u32);
            return Some(111);
        }
        111 => {
            l.v24 = (1_i64 as i32);
            return Some(if (((l.v17 as i64) | (l.v18 as i64)) != 0_i64) { 112 } else { 113 });
        }
        112 => {
            l.v24 = ((l.v17 as i64) as i32);
            return Some(113);
        }
        113 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = __writefsdword(&[4294965116_i64, (l.v14 as i64)]);
            let _ = __writefsdword(&[4294965120_i64, (l.v16 as i64)]);
            return Some(if (__readfsqword(&[4294965056_i64]) != 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(88);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v25 = 0_i64;
            l.v26 = 0_i64;
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v27 = (1_i64 as u64);
            l.v28 = _InterlockedExchangeAdd64(&[l.v25, 1_i64]);
            return Some(if (l.v26 == 1_i64) { 117 } else { 121 });
        }
        117 => {
            return Some(if (l.v28 < 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(84);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part3(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c9330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(125);
        }
        121 => {
            return Some(if (l.v28 < 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(84);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v27 = (0_i64 as u64);
            return Some(125);
        }
        125 => {
            l.v54 = (__readfsqword(&[4294965064_i64]) as u64);
            l.v55 = __readfsqword(&[4294965072_i64]);
            let _ = __writefsqword(&[4294965064_i64, (l.v27 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v25]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v56 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v56 as i64) == -1_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(86);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v57 = ((l.v56 as i64).wrapping_add(1_i64));
            let _ = __writefsqword(&[4294965080_i64, l.v57]);
            l.v166 = ((l.v54 as i64) as u64);
            let _ = ((l.v167.wrapping_add(0_i64)), l.v55);
            let _ = ((l.v167.wrapping_add(1_i64)), l.v57);
            l.v168 = (__PAIR64__(&[(l.v24 as i64), (l.v18 as i64)]) as u64);
            return Some(if (0_i64 != 0_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_1724b0(&[0_i64, 53_i64, 0_i64]);
            return Some(130);
        }
        130 => {
            l.v58 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            return Some(131);
        }
        131 => {
            return Some(if (2_i64 != 0_i64) { 132 } else { 346 });
        }
        132 => {
            l.v59 = 0_i64;
            l.v60 = _InterlockedExchange64(&[0_i64, 0_i64]);
            return Some(if (l.v60 != 0_i64) { 133 } else { 298 });
        }
        133 => {
            return Some(if (_InterlockedIncrement64(&[0_i64]) <= 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(84);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v176 = 0_i64;
            l.v177 = l.v59;
            let _ = ((l.v178 as i64), 0_i64);
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), l.v60);
            l.v179 = (0_i64 as i128);
            l.v180 = 0_i64;
            l.v181 = 0_i64;
            l.v182 = 0_i64;
            l.v70 = 0_i64;
            l.v71 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v71 as i64) <= 2_i64) { 137 } else { 138 });
        }
        137 => {
            l.v147 = 0_i64;
            l.v148 = sub_224f20(&[(l.v71 as i64)]);
            l.v70 = l.v147;
            l.v73 = l.v148;
            return Some(142);
        }
        138 => {
            l.v72 = _InterlockedIncrement64(&[((l.v71 as i64).wrapping_sub(16_i64))]);
            return Some(if ((((if (l.v72 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v71 as i64), 2_i64])) | (if (l.v72 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(84);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v73 = ((l.v71 as i64).wrapping_sub(16_i64));
            return Some(142);
        }
        142 => {
            let _ = sub_19c9330(&[(l.v70.wrapping_add(128_i64)), (l.v73.wrapping_add(2_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v73]) == 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = sub_182f2d0(&[l.v73]);
            return Some(144);
        }
        144 => {
            return Some(if (l.v176 == 1_i64) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_1724b0(&[0_i64, 67_i64, 0_i64]);
            return Some(146);
        }
        146 => {
            return Some(if ((l.v178 as i64) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(148);
        }
        148 => {
            l.v77 = ((l.v178 as i64).wrapping_add(1_i64));
            l.v178 = (-1_i64 as i128);
            return Some(if (l.v77 == 0_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = sub_172730(&[0_i64, 12_i64, 0_i64, l.v74, l.v75, l.v76]);
            return Some(150);
        }
        150 => {
            let _ = ((l.v178 as i64), 0_i64);
            l.v78 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v78 as i64) != 0_i64) { 151 } else { 155 });
        }
        151 => {
            return Some(if ((l.v78 as i64) == 2_i64) { 152 } else { 154 });
        }
        152 => {
            let _ = sub_6c99f0(&[l.v77]);
            return Some(186);
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(155);
        }
        155 => {
            l.v158 = (__readfsqword(&[4294965096_i64]) as u64);
            let _ = __writefsqword(&[4294965096_i64, l.v176]);
            l.v79 = l.v177;
            let _ = ((l.v177.wrapping_add(472_i64)), 1_i64);
            let _ = ((l.v169.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v169.wrapping_add(1_i64)), (l.v79.wrapping_add(128_i64)));
            let _ = (l.v152, l.v169);
            let _ = ((l.v152.wrapping_add(8_i64)), l.v169);
            let _ = ((l.v152.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v77.wrapping_add(18_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v77.wrapping_add(38_i64)), (l.v82 as i64));
            return Some(156);
        }
        156 => {
            l.v83 = ((l.v177.wrapping_add(472_i64)) as i8);
            let _ = ((l.v177.wrapping_add(472_i64)), 0_i64);
            return Some(if ((l.v83 as i64) == 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(188);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if ((l.v178 as i64) != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part4(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c87d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(161);
        }
        161 => {
            let _ = ((l.v178 as i64), -1_i64);
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = sub_6c99f0(&[((l.v178 as i64).wrapping_add(1_i64))]);
            l.v84 = ((l.v178 as i64).wrapping_add(1_i64));
            return Some(164);
        }
        163 => {
            l.v84 = 0_i64;
            return Some(164);
        }
        164 => {
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), l.v77);
            let _ = ((l.v178 as i64), l.v84);
            l.v85 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v85 as i64) != 0_i64) { 165 } else { 169 });
        }
        165 => {
            return Some(if ((l.v85 as i64) != 1_i64) { 166 } else { 168 });
        }
        166 => {
            let _ = sub_6c87d0(&[0_i64, l.v184, l.v152]);
            return Some(177);
        }
        167 => {
            return Some(168);
        }
        168 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(169);
        }
        169 => {
            l.v86 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v87 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            let _ = sub_6c87d0(&[0_i64, l.v184, l.v152]);
            l.v89 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v89 as i64) == 0_i64) { 170 } else { 173 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v86 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v87 as i64)]);
            return Some(177);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if ((l.v89 as i64) != 2_i64) { 174 } else { 176 });
        }
        174 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(171);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if ((l.v178 as i64) != 0_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(179);
        }
        179 => {
            l.v77 = ((l.v178 as i64).wrapping_add(1_i64));
            l.v178 = (-1_i64 as i128);
            return Some(if (l.v77 == 0_i64) { 180 } else { 181 });
        }
        180 => {
            let _ = sub_172730(&[0_i64, 12_i64, 0_i64, l.v88, l.v80, l.v81]);
            return Some(181);
        }
        181 => {
            let _ = ((l.v178 as i64), 0_i64);
            l.v90 = 0_i64;
            l.v151 = ((l.v155 as i64) as i128);
            return Some(if (0_i64 != -2_i64) { 182 } else { 187 });
        }
        182 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v158 as i64)]);
            l.v172 = ((l.v151 as i64) as i128);
            return Some(if (0_i64 != -3_i64) { 183 } else { 185 });
        }
        183 => {
            let _ = (l.v152, (l.v172 as i64));
            let _ = ((l.v178 as i64), -1_i64);
            return Some(242);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = sub_225610(&[0_i64]);
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v91 = ((l.v177.wrapping_add(114_i64)) as i32);
            return Some(if ((l.v91 as i64) == 0_i64) { 189 } else { 202 });
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v93 = ((l.v77.wrapping_add(38_i64)) as i32);
            return Some(if ((l.v93 as i64) != -1_i64) { 191 } else { 194 });
        }
        191 => {
            l.v94 = (l.v77.wrapping_add(18_i64));
            let _ = (0_i64, sub_18308d0(&[1_i64]));
            l.v161 = (((((l.v161 as i64) >> 32) << 32) | (((l.v95 as i64) as u32) as i64)));
            let _ = ((l.v151 as i64), l.v94);
            let _ = (DWORD2(&[(l.v151 as i64)]), (l.v93 as i64));
            let _ = sub_18307c0(&[0_i64, 0_i64, (l.v151 as i64)]);
            l.v96 = ((DWORD2(&[(l.v155 as i64)]).wrapping_add((1000000000_i64.wrapping_mul((l.v155 as i64))))) | ((if (((DWORD2(&[(l.v155 as i64)]).wrapping_add(((l.v155 as i64).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if (0_i64 != 0_i64) { 192 } else { 193 });
        }
        192 => {
            l.v96 = 0_i64;
            return Some(193);
        }
        193 => {
            let _ = ((l.v77.wrapping_add(15_i64)), l.v96);
            return Some(194);
        }
        194 => {
            l.v97 = l.v177;
            l.v98 = l.v77;
            let _ = (l.v77, -1_i64);
            return Some(if (l.v98 != -1_i64) { 195 } else { 200 });
        }
        195 => {
            let _ = (l.v173, l.v98);
            let _ = ((l.v173.wrapping_add(72_i64)), (l.v77.wrapping_add(9_i64)));
            l.v99 = ((l.v77.wrapping_add(1_i64)) as i128);
            l.v100 = ((l.v77.wrapping_add(3_i64)) as i128);
            l.v101 = ((l.v77.wrapping_add(5_i64)) as i128);
            let _ = ((l.v173.wrapping_add(56_i64)), (l.v77.wrapping_add(7_i64)));
            let _ = ((l.v173.wrapping_add(40_i64)), (l.v101 as i64));
            let _ = ((l.v173.wrapping_add(24_i64)), (l.v100 as i64));
            let _ = ((l.v173.wrapping_add(8_i64)), (l.v99 as i64));
            let _ = ((l.v97.wrapping_add(18_i64)), (l.v77.wrapping_add(15_i64)));
            let _ = ((l.v97.wrapping_add(20_i64)), (l.v77.wrapping_add(16_i64)));
            let _ = ((l.v97.wrapping_add(21_i64)), (l.v77.wrapping_add(17_i64)));
            l.v102 = sub_19d1d60(&[l.v177, l.v77, (l.v97.wrapping_add(16_i64)), l.v173, 0_i64]);
            l.v77 = l.v102;
            return Some(if (l.v102 != -1_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = sub_19c0980(&[l.v102]);
            return Some(197);
        }
        197 => {
            let _ = ((l.v77.wrapping_add(10_i64)), (l.v173.wrapping_add(80_i64)));
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v173.wrapping_add(64_i64)));
            l.v103 = (l.v173 as i128);
            l.v104 = ((l.v173.wrapping_add(16_i64)) as i128);
            l.v105 = ((l.v173.wrapping_add(32_i64)) as i128);
            l.v106 = ((l.v173.wrapping_add(48_i64)) as i128);
            return Some(198);
        }
        198 => {
            let _ = ((l.v77.wrapping_add(3_i64)), (l.v106 as i64));
            let _ = ((l.v77.wrapping_add(2_i64)), (l.v105 as i64));
            let _ = ((l.v77.wrapping_add(1_i64)), (l.v104 as i64));
            let _ = (l.v77, (l.v103 as i64));
            return Some(223);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part5(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d21c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            let _ = sub_172730(&[0_i64, 14_i64, 0_i64, l.v98, l.v80, l.v81]);
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(if ((l.v77.wrapping_add(168_i64)) == 0_i64) { 204 } else { 232 });
        }
        204 => {
            let _ = ({ let _ = (0_i64, [(l.v77.wrapping_add(40_i64))]); 0_i64 });
            l.v92 = sub_19d1c60(&[l.v77, (l.v177.wrapping_add(128_i64))]);
            return Some(if (l.v92 == 0_i64) { 205 } else { 228 });
        }
        205 => {
            l.v107 = ((l.v77.wrapping_add(38_i64)) as i32);
            return Some(if ((l.v107 as i64) != -1_i64) { 206 } else { 209 });
        }
        206 => {
            l.v108 = (l.v77.wrapping_add(18_i64));
            let _ = (0_i64, sub_18308d0(&[1_i64]));
            l.v161 = (((((l.v161 as i64) >> 32) << 32) | (((l.v109 as i64) as u32) as i64)));
            let _ = ((l.v151 as i64), l.v108);
            let _ = (DWORD2(&[(l.v151 as i64)]), (l.v107 as i64));
            let _ = sub_18307c0(&[0_i64, 0_i64, (l.v151 as i64)]);
            l.v110 = ((DWORD2(&[(l.v155 as i64)]).wrapping_add((1000000000_i64.wrapping_mul((l.v155 as i64))))) | ((if (((DWORD2(&[(l.v155 as i64)]).wrapping_add(((l.v155 as i64).wrapping_mul(0_i64)))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_neg()));
            return Some(if (0_i64 != 0_i64) { 207 } else { 208 });
        }
        207 => {
            l.v110 = 0_i64;
            return Some(208);
        }
        208 => {
            let _ = ((l.v77.wrapping_add(15_i64)), l.v110);
            return Some(209);
        }
        209 => {
            return Some(if ((l.v77.wrapping_add(14_i64)) == 0_i64) { 210 } else { 226 });
        }
        210 => {
            return Some(if ((l.v179 as i64) >= 9223372036854775807_i64) { 211 } else { 212 });
        }
        211 => {
            let _ = sub_172700(&[0_i64]);
            return Some(212);
        }
        212 => {
            return Some(if (l.v181 == 0_i64) { 213 } else { 225 });
        }
        213 => {
            l.v111 = l.v177;
            l.v112 = (l.v177.wrapping_add(128_i64));
            return Some(if ((l.v177.wrapping_add(472_i64)) != 0_i64) { 214 } else { 222 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v98 = l.v77;
            let _ = (l.v77, -1_i64);
            return Some(if (l.v98 != -1_i64) { 216 } else { 220 });
        }
        216 => {
            let _ = (l.v174, l.v98);
            let _ = ((l.v174.wrapping_add(72_i64)), (l.v77.wrapping_add(9_i64)));
            l.v113 = ((l.v77.wrapping_add(1_i64)) as i128);
            l.v114 = ((l.v77.wrapping_add(3_i64)) as i128);
            l.v115 = ((l.v77.wrapping_add(5_i64)) as i128);
            let _ = ((l.v174.wrapping_add(56_i64)), (l.v77.wrapping_add(7_i64)));
            let _ = ((l.v174.wrapping_add(40_i64)), (l.v115 as i64));
            let _ = ((l.v174.wrapping_add(24_i64)), (l.v114 as i64));
            let _ = ((l.v174.wrapping_add(8_i64)), (l.v113 as i64));
            let _ = ((l.v111.wrapping_add(18_i64)), (l.v77.wrapping_add(15_i64)));
            let _ = ((l.v111.wrapping_add(20_i64)), (l.v77.wrapping_add(16_i64)));
            let _ = ((l.v111.wrapping_add(21_i64)), (l.v77.wrapping_add(17_i64)));
            l.v116 = sub_19d1d60(&[l.v177, l.v77, l.v112, l.v174, 0_i64]);
            l.v77 = l.v116;
            return Some(if (l.v116 != -1_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = sub_19c0980(&[l.v116]);
            return Some(218);
        }
        218 => {
            let _ = ((l.v77.wrapping_add(10_i64)), (l.v174.wrapping_add(80_i64)));
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v174.wrapping_add(64_i64)));
            l.v103 = (l.v174 as i128);
            l.v104 = ((l.v174.wrapping_add(16_i64)) as i128);
            l.v105 = ((l.v174.wrapping_add(32_i64)) as i128);
            l.v106 = ((l.v174.wrapping_add(48_i64)) as i128);
            return Some(198);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(201);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v77 = sub_19d1e90(&[l.v177, l.v77, l.v112]);
            return Some(223);
        }
        223 => {
            let _ = ((l.v77.wrapping_add(18_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v77.wrapping_add(38_i64)), (l.v117 as i64));
            return Some(156);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v111 = l.v177;
            l.v112 = (l.v177.wrapping_add(128_i64));
            return Some(215);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v77 = sub_19d21c0(&[l.v177, l.v92, l.v77]);
            return Some(if ((((l.v91 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(190);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(203);
        }
        232 => {
            let _ = __writefsqword(&[4294965096_i64, (l.v158 as i64)]);
            let _ = (l.v152, (l.v175 as i64));
            l.v90 = -2_i64;
            return Some(if ((l.v178 as i64) != 0_i64) { 233 } else { 234 });
        }
        233 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(234);
        }
        234 => {
            let _ = ((l.v178 as i64), -1_i64);
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) != 0_i64) { 235 } else { 241 });
        }
        235 => {
            let _ = sub_6c99f0(&[((l.v178 as i64).wrapping_add(1_i64))]);
            l.v119 = ((l.v178 as i64).wrapping_add(1_i64));
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), l.v77);
            let _ = ((l.v178 as i64), ((l.v178 as i64).wrapping_add(1_i64)));
            return Some(if (l.v176 == 0_i64) { 236 } else { 240 });
        }
        236 => {
            return Some(if (l.v119 != 0_i64) { 237 } else { 238 });
        }
        237 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(238);
        }
        238 => {
            return Some(244);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part6(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19cbc90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19cd040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19cff10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224d21 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(297);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), l.v77);
            let _ = ((l.v178 as i64), 0_i64);
            return Some(if (l.v176 != 1_i64) { 243 } else { 296 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v178 = (-1_i64 as i128);
            l.v121 = l.v182;
            l.v122 = _InterlockedExchange64(&[(l.v182.wrapping_add(4_i64)), l.v77]);
            return Some(if (l.v122 != 0_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = sub_19cd040(&[l.v122]);
            l.v121 = l.v182;
            l.v123 = ((l.v178 as i64).wrapping_add(1_i64));
            return Some(247);
        }
        246 => {
            l.v123 = 0_i64;
            return Some(247);
        }
        247 => {
            l.v49 = l.v159;
            l.v50 = l.v163;
            let _ = sub_19cff10(&[l.v121]);
            let _ = ((l.v178 as i64), l.v123);
            return Some(if (l.v176 != 0_i64) { 248 } else { 281 });
        }
        248 => {
            return Some(if (_InterlockedDecrement64(&[l.v177]) == 0_i64) { 249 } else { 250 });
        }
        249 => {
            let _ = sub_19cbc90(&[l.v177]);
            return Some(250);
        }
        250 => {
            l.v124 = ((l.v178 as i64).wrapping_add(1_i64));
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) != 0_i64) { 251 } else { 276 });
        }
        251 => {
            l.v125 = ((l.v178 as i64).wrapping_add(1_i64));
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) != 0_i64) { 252 } else { 258 });
        }
        252 => {
            l.v126 = ((_InterlockedExchangeAdd64(&[l.v125, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v126 as i64) == 1_i64) { 253 } else { 254 });
        }
        253 => {
            // (*(void (**)(void))(*(_QWORD *)(v125 + 16) + 16LL))();
            return Some(257);
        }
        254 => {
            return Some(if ((l.v126 as i64) == 0_i64) { 255 } else { 256 });
        }
        255 => {
            let _ = sub_172620(&[0_i64, 39_i64, 0_i64]);
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if (((2_i64.wrapping_mul(0_i64)) == 0_i64) || (sub_220540(&[l.v125]) != 0_i64)) { 259 } else { 271 });
        }
        259 => {
            l.v130 = (l.v124.wrapping_add(3_i64));
            l.v131 = ((l.v130.wrapping_add(3_i64)) as u64);
            l.v132 = (((((l.v131 as i64) as u64) >> 32) as i64) as u64);
            l.v151 = ((((((l.v151 as i64) >> 32) << 32) | ((((((l.v131 as i64) as u64) >> 32) as i64) as u32) as i64))) as i128);
            return Some(if ((l.v130.wrapping_add(8_i64)) != (l.v131 as i64)) { 260 } else { 270 });
        }
        260 => {
            l.v133 = (l.v131 as i64);
            return Some(261);
        }
        261 => {
            l.v134 = ((l.v131 as i64).wrapping_add(1_i64));
            let _ = (((0_i64 as u32) as i64), ((l.v131 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v132 as i64) == (l.v131 as i64)) { 262 } else { 263 });
        }
        262 => {
            l.v135 = l.v134;
            l.v136 = ((l.v134.wrapping_shl((32_i64 as u32))) as u64);
            return Some(266);
        }
        263 => {
            return Some(if (l.v134 == (l.v132 as i64)) { 264 } else { 265 });
        }
        264 => {
            let _ = sub_224d21(&[1_i64, (l.v151 as i64), 0_i64, 0_i64, l.v134, 0_i64]);
            return Some(265);
        }
        265 => {
            l.v135 = l.v134;
            l.v136 = ((l.v133 & -4294967296_i64) as u64);
            return Some(266);
        }
        266 => {
            l.v131 = (_InterlockedCompareExchange64(&[(l.v130.wrapping_add(3_i64)), (l.v135 | (l.v136 as i64)), l.v133]) as u64);
            return Some(if (l.v133 == (l.v131 as i64)) { 267 } else { 268 });
        }
        267 => {
            let _ = sub_19c0910(&[((l.v130.wrapping_add(2_i64)).wrapping_add((8_i64.wrapping_mul(l.v133)))), -4294967296_i64]);
            let _ = sub_1724b0(&[0_i64, 31_i64, 0_i64]);
            return Some(268);
        }
        268 => {
            l.v132 = (((((l.v131 as i64) as u64) >> 32) as i64) as u64);
            l.v151 = ((((((l.v151 as i64) >> 32) << 32) | ((((((l.v131 as i64) as u64) >> 32) as i64) as u32) as i64))) as i128);
            l.v133 = (l.v131 as i64);
            return Some(if ((l.v130.wrapping_add(8_i64)) != (l.v131 as i64)) { 261 } else { 269 });
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (_InterlockedDecrement64(&[(l.v124.wrapping_add(3_i64))]) == 0_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = sub_19bfd50(&[(l.v124.wrapping_add(3_i64))]);
            return Some(273);
        }
        273 => {
            l.v137 = (l.v124.wrapping_add(1_i64));
            return Some(if ((l.v137 != 0_i64) && (_InterlockedDecrement64(&[l.v137]) == 0_i64)) { 274 } else { 275 });
        }
        274 => {
            let _ = sub_19bfd80(&[(l.v124.wrapping_add(1_i64))]);
            return Some(275);
        }
        275 => {
            let _ = free(&[l.v124]);
            return Some(276);
        }
        276 => {
            l.v127 = l.v180;
            l.v138 = l.v181;
            return Some(if (l.v181 != 0_i64) { 277 } else { 280 });
        }
        277 => {
            l.v139 = (l.v180.wrapping_add(8_i64));
            return Some(278);
        }
        278 => {
            let _ = l.v139;
            l.v139 = (l.v139 as i64).wrapping_add(2_i64);
            l.v138 = (l.v138 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v138 != 0_i64) { 278 } else { 279 });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part7(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c87d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c99f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(290);
        }
        281 => {
            return Some(if (_InterlockedDecrement64(&[l.v177]) == 0_i64) { 282 } else { 283 });
        }
        282 => {
            let _ = sub_19bf9c0(&[l.v177]);
            return Some(283);
        }
        283 => {
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) != 0_i64) { 284 } else { 285 });
        }
        284 => {
            let _ = sub_6c99f0(&[((l.v178 as i64).wrapping_add(1_i64))]);
            return Some(285);
        }
        285 => {
            l.v127 = l.v180;
            l.v128 = l.v181;
            return Some(if (l.v181 != 0_i64) { 286 } else { 289 });
        }
        286 => {
            l.v129 = (l.v180.wrapping_add(8_i64));
            return Some(287);
        }
        287 => {
            let _ = l.v129;
            l.v129 = (l.v129 as i64).wrapping_add(2_i64);
            l.v128 = (l.v128 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v128 != 0_i64) { 287 } else { 288 });
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(if (((l.v179 as i64).wrapping_add(1_i64)) != 0_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = free(&[l.v127]);
            return Some(292);
        }
        292 => {
            return Some(if (l.v90 == -2_i64) { 293 } else { 294 });
        }
        293 => {
            let _ = sub_1724b0(&[0_i64, 171_i64, 0_i64]);
            return Some(294);
        }
        294 => {
            l.v140 = (l.v165 as i64);
            let _ = ((l.v165 as i64), l.v90);
            let _ = ((l.v140.wrapping_add(8_i64)), l.v152);
            return Some(349);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            let _ = sub_1724b0(&[0_i64, 67_i64, 0_i64]);
            return Some(298);
        }
        298 => {
            l.v178 = (0_i64 as i128);
            let _ = ((l.v179 as i64), 0_i64);
            l.v176 = 0_i64;
            l.v177 = (0_i64.wrapping_shr((2_i64 as u32)));
            l.v180 = 0_i64;
            l.v181 = (((((l.v181 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v61 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v62 = (l.v58 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 299 } else { 302 });
        }
        299 => {
            l.v62 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            l.v61 = (0_i64 != 0_i64);
            return Some(if (l.v62 == 0_i64) { 300 } else { 301 });
        }
        300 => {
            let _ = sub_172770(&[0_i64, 27_i64, (l.v149 as i64), 0_i64, 0_i64]);
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v63 = l.v62;
            l.v64 = _InterlockedIncrement64(&[l.v63]);
            return Some(if ((((if (l.v64 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v61 as i64)) | (if (l.v64 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 303 } else { 305 });
        }
        303 => {
            return Some(84);
        }
        304 => {
            return Some(305);
        }
        305 => {
            let _ = (0_i64, 0_i64);
            l.v161 = (l.v63.wrapping_add(2_i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v155 as i64), 0_i64);
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), 0_i64);
            l.v65 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v65 as i64) == 0_i64) { 306 } else { 309 });
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v66 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v2 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            return Some(315);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(if true { 311 } else { 339 });
        }
        311 => {
            l.v66 = (2_i64 as u8);
            return Some(if ((l.v65 as i64) != 2_i64) { 312 } else { 314 });
        }
        312 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(307);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = (l.v152, l.v176);
            let _ = ((l.v152.wrapping_add(8_i64)), l.v181);
            let _ = ((l.v152.wrapping_add(16_i64)), l.v177);
            l.v153 = (l.v178 as i64);
            l.v67 = -2_i64;
            return Some(if (sub_19c1460(&[l.v152, 0_i64]) != 0_i64) { 316 } else { 319 });
        }
        316 => {
            let _ = sub_6c87d0(&[l.v152, l.v184, 0_i64]);
            l.v67 = -3_i64;
            return Some(if (l.v152 != -2_i64) { 317 } else { 318 });
        }
        317 => {
            l.v151 = ((l.v152.wrapping_add(8_i64)) as i128);
            l.v67 = l.v152;
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(if ((l.v66 as i64) != 2_i64) { 320 } else { 327 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part8(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v68 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v68 as i64) == 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(325);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if ((l.v68 as i64) != 2_i64) { 324 } else { 326 });
        }
        324 => {
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(325);
        }
        325 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v66 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v2 as i64)]);
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(if (l.v67 != -3_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(339);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v69 = (l.v58 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 331 } else { 335 });
        }
        331 => {
            l.v69 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v69 == 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(333);
        }
        333 => {
            let _ = sub_172770(&[0_i64, 43_i64, (l.v149 as i64), 0_i64, 0_i64]);
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            let _ = sub_19c7700(&[(l.v69.wrapping_add(16_i64))]);
            l.v65 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v65 as i64) == 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(307);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(310);
        }
        339 => {
            let _ = (l.v169, (l.v151 as i64));
            let _ = l.v161;
            return Some(if (l.v67 == -2_i64) { 340 } else { 344 });
        }
        340 => {
            let _ = (l.v152, l.v176);
            let _ = ((l.v152.wrapping_add(8_i64)), l.v181);
            let _ = ((l.v152.wrapping_add(16_i64)), l.v177);
            l.v153 = (l.v178 as i64);
            let _ = sub_19c1b70(&[l.v152]);
            return Some(if ((l.v179 as i64) != 0_i64) { 341 } else { 342 });
        }
        341 => {
            let _ = ((l.v179 as i64).wrapping_add(1_i64));
            return Some(342);
        }
        342 => {
            return Some(131);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(346);
        }
        345 => {
            return Some(131);
        }
        346 => {
            l.v118 = (l.v165 as i64);
            let _ = ((l.v165 as i64), l.v67);
            let _ = ((l.v118.wrapping_add(8_i64)), l.v169);
            let _ = (l.v152, l.v176);
            let _ = ((l.v152.wrapping_add(8_i64)), l.v181);
            let _ = ((l.v152.wrapping_add(16_i64)), l.v177);
            l.v153 = (l.v178 as i64);
            let _ = sub_19c1b70(&[l.v152]);
            return Some(if ((l.v179 as i64) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = ((l.v179 as i64).wrapping_add(1_i64));
            return Some(348);
        }
        348 => {
            l.v49 = l.v159;
            l.v50 = l.v163;
            return Some(349);
        }
        349 => {
            l.v141 = ((l.v168 as i64) as i128);
            l.v142 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v142 as i64) == 0_i64) { 350 } else { 355 });
        }
        350 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) != 2_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(362);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            let _ = sub_172620(&[0_i64, 46_i64, 0_i64]);
            return Some(355);
        }
        355 => {
            return Some(if ((l.v142 as i64) == 2_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(186);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v165 = ((l.v168 as i64) as i128);
            let _ = sub_182f040(&[(l.v150 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v141 = ((l.v165 as i64) as i128);
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(354);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x6c5fd0 | source=crates/kr-platform/src/lib.rs:141 | blocks=360..388
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c5fd0_part9(l: &mut Locals6C5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c97b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            let _ = __writefsbyte(&[4294965126_i64, 2_i64]);
            return Some(if ((__readfsbyte(&[4294965112_i64]) & 1_i64) == 0_i64) { 363 } else { 364 });
        }
        363 => {
            l.v165 = ((l.v141 as i64) as i128);
            // ((void (*)(void))sub_19C1270)();
            return Some(364);
        }
        364 => {
            let _ = __writefsdword(&[4294965112_i64, 1_i64]);
            let _ = sub_19bf860(&[(l.v166 as i64)]);
            return Some(if ((l.v166 as i64) != 2_i64) { 365 } else { 373 });
        }
        365 => {
            return Some(if ((l.v166 as i64) != 0_i64) { 366 } else { 369 });
        }
        366 => {
            l.v143 = (l.v167.wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v167.wrapping_add(0_i64))]) == 0_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = sub_19bfb10(&[l.v143]);
            return Some(368);
        }
        368 => {
            return Some(372);
        }
        369 => {
            l.v144 = (l.v167.wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v167.wrapping_add(0_i64))]) == 0_i64) { 370 } else { 371 });
        }
        370 => {
            let _ = sub_19bf9c0(&[l.v144]);
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = sub_6c97b0(&[l.v184]);
            return Some(374);
        }
        374 => {
            let _ = sub_19bf860(&[l.v170]);
            return Some(if (l.v170 != 2_i64) { 375 } else { 383 });
        }
        375 => {
            return Some(if (l.v170 != 0_i64) { 376 } else { 379 });
        }
        376 => {
            l.v145 = l.v171;
            return Some(if (_InterlockedDecrement64(&[l.v171]) == 0_i64) { 377 } else { 378 });
        }
        377 => {
            let _ = sub_19bfb10(&[l.v145]);
            return Some(378);
        }
        378 => {
            return Some(382);
        }
        379 => {
            l.v146 = l.v171;
            return Some(if (_InterlockedDecrement64(&[l.v171]) == 0_i64) { 380 } else { 381 });
        }
        380 => {
            let _ = sub_19bf9c0(&[l.v146]);
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(if (l.v50 != 0_i64) { 384 } else { 385 });
        }
        384 => {
            let _ = free(&[l.v164]);
            return Some(385);
        }
        385 => {
            return Some(if ((l.v50.wrapping_add(3_i64)) != 0_i64) { 386 } else { 387 });
        }
        386 => {
            let _ = free(&[l.v49]);
            return Some(387);
        }
        387 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6c5fd0 | size=6460B | source=crates/kr-platform/src/lib.rs:141
// attributed_module=kr_platform | attr_crate=kr-platform | attr_source=crates/kr-platform/src/lib.rs:141 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6c5fd0(mut a1: i64, mut a2: i64) {
    let mut l = Locals6C5FD0 {
        a1,
        a2,
        v10: 0_u32,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_u32,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i64,
        v117: 0_i32,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u32,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u8,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u32,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_u8,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i8,
        v15: 0_u32,
        v150: 0_u64,
        v151: 0_i128,
        v152: 0_i64,
        v153: 0_i64,
        v155: 0_i128,
        v156: 0_u32,
        v157: 0_i32,
        v158: 0_u64,
        v159: 0_i64,
        v16: 0_u32,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_u32,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i128,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_u32,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i8,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i8,
        v19: 0_i32,
        v2: 0_u8,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i32,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_u64,
        v34: false,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_u8,
        v4: 0_i64,
        v40: 0_u8,
        v41: 0_u8,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u32,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: false,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_u8,
        v67: 0_i64,
        v68: 0_u8,
        v69: 0_i64,
        v7: 0_u8,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u8,
        v79: 0_i64,
        v8: 0_u32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i32,
        v83: 0_i8,
        v84: 0_i64,
        v85: 0_u8,
        v86: 0_u8,
        v87: 0_u8,
        v88: 0_i64,
        v89: 0_u8,
        v9: 0_u32,
        v90: 0_i64,
        v91: 0_i32,
        v92: 0_i64,
        v93: 0_i32,
        v94: 0_i64,
        v95: 0_i32,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6c5fd0_part0(&mut l, _pc),
            1 => sub_6c5fd0_part1(&mut l, _pc),
            2 => sub_6c5fd0_part2(&mut l, _pc),
            3 => sub_6c5fd0_part3(&mut l, _pc),
            4 => sub_6c5fd0_part4(&mut l, _pc),
            5 => sub_6c5fd0_part5(&mut l, _pc),
            6 => sub_6c5fd0_part6(&mut l, _pc),
            7 => sub_6c5fd0_part7(&mut l, _pc),
            8 => sub_6c5fd0_part8(&mut l, _pc),
            9 => sub_6c5fd0_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=777 | chunks=20
#[allow(dead_code)]
struct LocalsB56BD0 {
    a1: i64,
    i: i64,
    j: i64,
    memptr: i64,
    ptr: i64,
    si128: i128,
    size: u64,
    th: i64,
    v1: u64,
    v10: u32,
    v100: i32,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i8,
    v109: i64,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: u8,
    v12: i64,
    v120: u64,
    v121: i64,
    v122: i64,
    v123: u64,
    v124: u64,
    v125: u64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: bool,
    v142: i64,
    v143: i64,
    v145: i64,
    v146: u64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: i64,
    v153: i64,
    v154: u64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i8,
    v159: i64,
    v16: i8,
    v160: i64,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: i8,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: u64,
    v170: i128,
    v171: u64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i32,
    v179: i32,
    v18: i8,
    v180: i8,
    v181: i32,
    v182: i32,
    v183: i32,
    v184: i32,
    v185: i64,
    v186: i64,
    v187: u64,
    v188: i64,
    v189: u64,
    v19: i8,
    v190: u64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i32,
    v197: i64,
    v198: i64,
    v199: u64,
    v20: i64,
    v200: u64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i128,
    v206: i128,
    v207: i128,
    v208: i64,
    v209: u64,
    v21: i64,
    v210: i64,
    v211: bool,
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
    v221: i128,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: u8,
    v23: i64,
    v230: u64,
    v231: bool,
    v232: i8,
    v233: i64,
    v234: i8,
    v235: i128,
    v236: u8,
    v237: u64,
    v238: bool,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i32,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i8,
    v247: u8,
    v248: u8,
    v249: u8,
    v25: i32,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v255: i64,
    v257: i64,
    v258: i128,
    v26: i32,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v267: i128,
    v269: i64,
    v27: i32,
    v270: i64,
    v271: i64,
    v272: i8,
    v273: i8,
    v274: i64,
    v275: i8,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i32,
    v280: i8,
    v281: i64,
    v282: i64,
    v283: i8,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i32,
    v290: i64,
    v291: i32,
    v292: i128,
    v293: u64,
    v294: i64,
    v295: i64,
    v296: i32,
    v297: i64,
    v298: i32,
    v299: i64,
    v3: i64,
    v300: i64,
    v301: i32,
    v302: i64,
    v303: i8,
    v304: i32,
    v305: i64,
    v306: i32,
    v307: i64,
    v308: i64,
    v309: i128,
    v31: i32,
    v310: i64,
    v311: i64,
    v312: bool,
    v313: i64,
    v314: i32,
    v315: u64,
    v316: i64,
    v317: i32,
    v318: i64,
    v319: i64,
    v32: i8,
    v320: i64,
    v321: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i128,
    v328: u64,
    v329: i8,
    v33: i64,
    v330: i64,
    v331: i128,
    v332: i64,
    v333: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v339: i64,
    v34: u64,
    v340: i32,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i32,
    v353: i32,
    v354: i64,
    v355: u64,
    v356: i64,
    v357: u64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: u64,
    v363: i64,
    v364: u64,
    v365: i64,
    v366: i128,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u64,
    v370: u64,
    v371: i64,
    v372: u64,
    v374: i128,
    v375: i128,
    v376: i128,
    v377: i128,
    v378: i64,
    v379: i128,
    v38: u8,
    v380: i128,
    v381: i128,
    v382: i128,
    v383: i128,
    v384: i128,
    v385: i128,
    v386: i128,
    v388: i128,
    v389: i128,
    v39: i64,
    v390: i128,
    v391: i128,
    v392: i64,
    v393: i64,
    v394: i64,
    v396: i128,
    v397: i128,
    v398: i128,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i128,
    v401: i128,
    v402: i128,
    v403: i128,
    v404: i128,
    v405: i128,
    v406: i128,
    v407: i128,
    v41: u64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u32,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i32,
    v52: u32,
    v53: u32,
    v54: i32,
    v55: i32,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: i32,
    v78: u32,
    v79: i64,
    v8: i64,
    v80: bool,
    v81: u64,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: u64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i32,
    v95: i32,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part0(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c1270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c82a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c8950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            // __m256i v373;
            // __m256i dest;
            let _ = (l.a1, 0_i64);
            l.v3 = malloc(&[16_i64]);
            return Some(if (l.v3 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(2);
        }
        2 => {
            l.v8 = l.v3;
            l.v323 = l.a1;
            let _ = (l.v3, 1_i64);
            let _ = ((l.v3.wrapping_add(1_i64)), 1_i64);
            l.v9 = sub_19c1270(&[l.v6, l.v7, l.v4, l.v5]);
            l.v11 = (l.v10 as i64);
            let _ = sub_18468f0(&[l.ptr, 0_i64, 37_i64]);
            return Some(if (l.ptr == -1_i64) { 3 } else { 5 });
        }
        3 => {
            l.v1 = (0_i64 as u64);
            return Some(22);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if ((l.ptr.wrapping_add(4_i64)) == 0_i64) { 6 } else { 11 });
        }
        6 => {
            l.v1 = (0_i64 as u64);
            return Some(if (l.ptr == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(22);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(16);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.ptr.wrapping_add(4_i64)) == 1_i64) { 12 } else { 18 });
        }
        12 => {
            l.v1 = ((((((l.v1 as i64) >> 8) << 8) | (((if ((l.ptr.wrapping_add(2_i64)) != 48_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(if (l.ptr == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(22);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = free(&[(l.ptr.wrapping_add(2_i64))]);
            return Some(22);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v1 = ((((((l.v1 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(if (l.ptr != 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(16);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v336 = -1_i64;
            l.v343 = 1024_i64;
            let _ = (l.ptr, 0_i64);
            l.v344 = 512_i64;
            l.v341 = l.v8;
            l.v342 = 0_i64;
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v345 = 0_i64;
            l.v346 = 0_i64;
            let _ = ((l.v347.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v348.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v349.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v350.wrapping_add(0_i64)), 0_i64);
            l.v340 = (-1_i64 as i32);
            l.v339 = (((((l.v339 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v354 = 4294967357_i64;
            l.v355 = ((((((l.v355 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v351 = 0_i64;
            l.v352 = (l.v9 as i32);
            l.v353 = (l.v11 as i32);
            let _ = (((l.v355 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((((((l.v355 as i64) as u64) >> 40) as u8) as i64), (l.v1 as i64));
            let _ = ((l.ptr.wrapping_add(4_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(6_i64)), 2_i64);
            l.v12 = malloc(&[5_i64]);
            return Some(if (l.v12 == 0_i64) { 23 } else { 26 });
        }
        23 => {
            let _ = sub_16c973(&[1_i64, 5_i64]);
            return Some(24);
        }
        24 => {
            let _ = sub_16c973(&[8_i64, 2048_i64]);
            return Some(109);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v13 = l.v12;
            let _ = ((l.v12.wrapping_add(4_i64)), 111_i64);
            let _ = (l.v12, 1764586091_i64);
            l.v14 = malloc(&[40_i64]);
            return Some(if (l.v14 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(29);
        }
        29 => {
            l.v15 = l.v14;
            let _ = (l.v14, 1_i64);
            let _ = ((l.v14.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v14.wrapping_add(2_i64)), 5_i64);
            let _ = ((l.v14.wrapping_add(3_i64)), l.v13);
            let _ = ((l.v14.wrapping_add(4_i64)), 5_i64);
            return Some(if (_InterlockedDecrement64(&[l.v8]) == 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_19bff20(&[l.v341]);
            return Some(31);
        }
        31 => {
            l.v341 = l.v15;
            l.v342 = 0_i64;
            let _ = ((l.v354.wrapping_add(5_i64)), 257_i64);
            return Some(if (((((l.v354 as u64) >> 32) as u8) as i64) != 1_i64) { 32 } else { 112 });
        }
        32 => {
            let _ = ((l.v365.wrapping_add(24_i64)), 257_i64);
            let _ = ((l.v365.wrapping_add(26_i64)), 1_i64);
            let _ = ((l.v365.wrapping_add(27_i64)), ((((l.v354 as u64) >> 8) as u8) as i64));
            let _ = ((l.v365.wrapping_add(16_i64)), l.v343);
            let _ = (l.v365, _mm_load_si128(&[l.ptr]));
            let _ = sub_19c82a0(&[0_i64, l.v365]);
            l.v21 = (0_i64.wrapping_add(1_i64));
            l.v20 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(169);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(2_i64)), 224_i64]);
            l.v22 = sub_19c8950(&[l.ptr, l.v344, 0_i64]);
            l.v369 = l.v23;
            l.v333 = l.v22;
            l.v24 = _InterlockedIncrement64(&[l.v22]);
            return Some(if ((((if (l.v24 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v211 as i64)) | (if (l.v24 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(685);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v25 = (sub_19c91c0(&[l.v351]) as i32);
            l.v27 = ((l.v26 as i64) as i32);
            l.v28 = (sub_19c91c0(&[l.v351]) as i32);
            l.si128 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            return Some(if ((l.v347.wrapping_add(0_i64)) != 0_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (_InterlockedIncrement64(&[(l.v347.wrapping_add(0_i64))]) <= 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part1(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c9330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(685);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v292 = (l.v347 as i128);
            return Some(43);
        }
        43 => {
            return Some(if ((l.v348.wrapping_add(0_i64)) != 0_i64) { 44 } else { 48 });
        }
        44 => {
            return Some(if (_InterlockedIncrement64(&[(l.v348.wrapping_add(0_i64))]) <= 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(685);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.si128 = (_mm_load_si128(&[l.v348]) as i128);
            return Some(48);
        }
        48 => {
            let _ = (((l.v327 as i64).wrapping_add(0_i64)), (l.v28 as i64));
            return Some(if ((l.v349.wrapping_add(0_i64)) != 0_i64) { 49 } else { 53 });
        }
        49 => {
            return Some(if (_InterlockedIncrement64(&[(l.v349.wrapping_add(0_i64))]) <= 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(685);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v1 = ((l.v349.wrapping_add(0_i64)) as u64);
            l.v332 = (l.v349.wrapping_add(1_i64));
            return Some(54);
        }
        53 => {
            l.v1 = (0_i64 as u64);
            return Some(54);
        }
        54 => {
            l.v285 = l.v21;
            l.v301 = ((l.v27 as i64) as i32);
            return Some(if ((l.v350.wrapping_add(0_i64)) != 0_i64) { 55 } else { 59 });
        }
        55 => {
            return Some(if (_InterlockedIncrement64(&[(l.v350.wrapping_add(0_i64))]) <= 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(685);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v11 = (l.v350.wrapping_add(0_i64));
            l.v356 = (l.v350.wrapping_add(1_i64));
            return Some(60);
        }
        59 => {
            l.v11 = 0_i64;
            return Some(60);
        }
        60 => {
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | (((((l.v339 as u64) >> 32) as i64) as u32) as i64)));
            l.v306 = (l.v339 as i32);
            let _ = (l.v330, (l.v355 as i64));
            l.v32 = ((((((l.v355 as i64) as u64) >> 16) as u8) as i64) as i8);
            l.v358 = l.v20;
            l.v317 = ((l.v29 as i64) as i32);
            l.v296 = ((l.v25 as i64) as i32);
            l.v331 = ((l.si128 as i64) as i128);
            l.v314 = (l.v354 as i32);
            return Some(if (l.v336 == -1_i64) { 61 } else { 62 });
        }
        61 => {
            l.v33 = -1_i64;
            return Some(70);
        }
        62 => {
            l.v33 = (l.size as i64);
            return Some(if ((l.size as i64) != 0_i64) { 63 } else { 68 });
        }
        63 => {
            l.v34 = (l.v337 as u64);
            l.v35 = malloc(&[(l.size as i64)]);
            return Some(if (l.v35 == 0_i64) { 64 } else { 67 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = sub_16c973(&[1_i64, l.v33]);
            return Some(207);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v368 = l.v35;
            let _ = memcpy(&[l.v35, (l.v34 as i64), l.v33]);
            return Some(69);
        }
        68 => {
            l.v368 = 1_i64;
            l.v33 = 0_i64;
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v402 = (0_i64 as i128);
            l.v401 = (0_i64 as i128);
            l.v400 = (0_i64 as i128);
            l.v81 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v81 as i64) <= 2_i64) { 71 } else { 72 });
        }
        71 => {
            l.v9 = sub_224f20(&[(l.v81 as i64)]);
            return Some(76);
        }
        72 => {
            l.v82 = _InterlockedIncrement64(&[((l.v81 as i64).wrapping_sub(16_i64))]);
            return Some(if ((((if (l.v82 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v81 as i64), 2_i64])) | (if (l.v82 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(685);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v9 = ((l.v81 as i64).wrapping_sub(16_i64));
            return Some(76);
        }
        76 => {
            let _ = sub_19c9330(&[(l.v400 as i64), (l.v9.wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v9]) == 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_182f2d0(&[l.v9]);
            return Some(78);
        }
        78 => {
            return Some(if ((l.v32 as i64) != 0_i64) { 79 } else { 83 });
        }
        79 => {
            l.v393 = sub_18308d0(&[1_i64]);
            l.v84 = (l.v1 as i64);
            return Some(if ((l.v1 as i64) == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part2(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1843430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(91);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(87);
        }
        83 => {
            l.v83 = (-1_i64 as i32);
            l.v84 = (l.v1 as i64);
            return Some(if ((l.v1 as i64) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(91);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (_InterlockedIncrement64(&[l.v84]) <= 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(685);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.th = (((((l.th as i64) >> 32) << 32) | (((l.v83 as i64) as u32) as i64)));
            return Some(if ((l.v11 != 0_i64) && (_InterlockedIncrement64(&[l.v11]) <= 0_i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(685);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v85 = calloc(&[96_i64, 1_i64]);
            return Some(if (l.v85 != 0_i64) { 95 } else { 108 });
        }
        95 => {
            l.v9 = l.v85;
            l.v328 = (l.v11 as u64);
            return Some(96);
        }
        96 => {
            l.v86 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v86 == 0_i64) { 96 } else { 97 });
        }
        97 => {
            l.v386 = ((l.v407 as i64) as i128);
            l.v385 = ((l.v406 as i64) as i128);
            l.v384 = ((l.v405 as i64) as i128);
            l.v383 = ((l.v404 as i64) as i128);
            l.v382 = ((l.v403 as i64) as i128);
            l.v381 = ((l.v402 as i64) as i128);
            l.v380 = ((l.v401 as i64) as i128);
            l.v379 = ((l.v400 as i64) as i128);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[l.memptr, 128_i64, 768_i64]) != 0_i64) || ({ let _ = ({ l.v11 = (l.memptr.wrapping_add(0_i64)); (l.v11 as i64) }); ((l.memptr.wrapping_add(0_i64)) == 0_i64) })) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_16c986(&[128_i64, 768_i64]);
            return Some(99);
        }
        99 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v11.wrapping_add(8_i64)), 1_i64);
            l.v357 = (l.v33 as u64);
            let _ = memcpy(&[(l.v11.wrapping_add(16_i64)), 0_i64, 240_i64]);
            let _ = ((l.v11.wrapping_add(256_i64)), l.v393);
            let _ = ((l.v11.wrapping_add(264_i64)), l.th);
            let _ = ((l.v11.wrapping_add(272_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(276_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(304_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(296_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(312_i64)), l.v9);
            let _ = ((l.v11.wrapping_add(320_i64)), 4_i64);
            let _ = ((l.v11.wrapping_add(328_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(344_i64)), 3_i64);
            let _ = ((l.v11.wrapping_add(352_i64)), l.v86);
            let _ = ((l.v11.wrapping_add(360_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(368_i64)), (l.v306 as i64));
            l.v1 = (l.v290 as u64);
            let _ = ((l.v11.wrapping_add(372_i64)), l.v290);
            let _ = ((l.v11.wrapping_add(376_i64)), (l.v292 as i64));
            let _ = ((l.v11.wrapping_add(392_i64)), (l.v331 as i64));
            let _ = ((l.v11.wrapping_add(408_i64)), l.v84);
            l.v87 = l.v332;
            let _ = ((l.v11.wrapping_add(416_i64)), l.v332);
            l.v88 = ((l.v328 as i64) as u64);
            let _ = ((l.v11.wrapping_add(424_i64)), (l.v328 as i64));
            l.v89 = l.v356;
            let _ = ((l.v11.wrapping_add(432_i64)), l.v356);
            let _ = ((l.v11.wrapping_add(440_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(448_i64)), (l.v296 as i64));
            let _ = ((l.v11.wrapping_add(452_i64)), (l.v301 as i64));
            let _ = ((l.v11.wrapping_add(456_i64)), (l.v314 as i64));
            let _ = ((l.v11.wrapping_add(460_i64)), (l.v330.wrapping_add(0_i64)));
            let _ = ((l.v11.wrapping_add(464_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(472_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(512_i64)), l.v84);
            let _ = ((l.v11.wrapping_add(520_i64)), l.v87);
            let _ = ((l.v11.wrapping_add(528_i64)), (l.v88 as i64));
            let _ = ((l.v11.wrapping_add(536_i64)), l.v89);
            let _ = ((l.v11.wrapping_add(544_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(552_i64)), ((l.v327 as i64).wrapping_add(0_i64)));
            let _ = ((l.v11.wrapping_add(556_i64)), (l.v317 as i64));
            let _ = ((l.v11.wrapping_add(560_i64)), 0_i64);
            let _ = ((l.v11.wrapping_add(568_i64)), l.v333);
            let _ = memcpy(&[(l.v11.wrapping_add(576_i64)), ((l.v390 as i64).wrapping_add(8_i64)), 152_i64]);
            l.v90 = ((l.v357 as i64) as u64);
            let _ = ((l.v11.wrapping_add(728_i64)), (l.v357 as i64));
            let _ = ((l.v11.wrapping_add(736_i64)), l.v368);
            let _ = (((l.v327 as i64).wrapping_add(0_i64)), l.v11);
            let _ = ((l.v11.wrapping_add(744_i64)), (l.v90 as i64));
            l.v91 = malloc(&[512_i64]);
            return Some(if (l.v91 != 0_i64) { 100 } else { 106 });
        }
        100 => {
            l.v92 = l.v91;
            l.v93 = sub_18308d0(&[1_i64]);
            l.v95 = ((l.v94 as i64) as i32);
            l.v96 = malloc(&[176_i64]);
            return Some(if (l.v96 == 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_16c986(&[8_i64, 176_i64]);
            return Some(102);
        }
        102 => {
            l.v99 = l.v96;
            l.v100 = (31_i64 as i32);
            return Some(if ((l.v306 as i64) != 0_i64) { 103 } else { 104 });
        }
        103 => {
            l.v100 = (l.v290 as i32);
            return Some(104);
        }
        104 => {
            let _ = (l.v99, l.v358);
            let _ = ((l.v99.wrapping_add(1_i64)), l.v285);
            l.v101 = ((l.v388 as i64) as i128);
            l.v102 = ((l.v389 as i64) as i128);
            let _ = ((l.v99.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v99.wrapping_add(3_i64)), (l.v101 as i64));
            let _ = ((l.v99.wrapping_add(4_i64)), (l.v102 as i64));
            let _ = ((l.v99.wrapping_add(10_i64)), (l.v390 as i64));
            let _ = ((l.v99.wrapping_add(11_i64)), 64_i64);
            let _ = ((l.v99.wrapping_add(12_i64)), l.v92);
            let _ = ((l.v99.wrapping_add(104_i64)), 0_i64);
            let _ = ((l.v99.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v99.wrapping_add(17_i64)), 0_i64);
            let _ = ((l.v99.wrapping_add(18_i64)), l.v93);
            let _ = ((l.v99.wrapping_add(38_i64)), (l.v95 as i64));
            let _ = ((l.v99.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v99.wrapping_add(41_i64)), (l.v100 as i64));
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), l.v99);
            let _ = ((l.v99.wrapping_add(168_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = (0_i64, _mm_loadu_si128(&[0_i64]));
            let _ = (((0_i64.wrapping_add(3_i64)).wrapping_add(3_i64)), 0_i64);
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v302 = 0_i64;
            return Some(391);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(110);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = sub_16c973(&[8_i64, 96_i64]);
            return Some(110);
        }
        110 => {
            let _ = sub_16c973(&[8_i64, 512_i64]);
            return Some(124);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.ptr.wrapping_add(4_i64)) == 1_i64) { 113 } else { 115 });
        }
        113 => {
            l.v16 = (1_i64 as i8);
            l.v17 = ((l.ptr.wrapping_add(6_i64)) as u64);
            l.v18 = (0_i64 as i8);
            l.v19 = (1_i64 as i8);
            return Some(167);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = sub_18468f0(&[0_i64, 0_i64, 20_i64]);
            l.v1 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 116 } else { 122 });
        }
        116 => {
            l.v36 = sub_1843430(&[]);
            l.v17 = ((l.v37 as i64) as u64);
            return Some(if (l.v36 == 1_i64) { 117 } else { 120 });
        }
        117 => {
            l.v17 = (1_i64 as u64);
            return Some(if (((((l.v37 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v37 as i64) & 3_i64) != 0_i64)) { 118 } else { 119 });
        }
        118 => {
            let _ = ((l.v37 as i64).wrapping_sub(1_i64));
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part3(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(166);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v11 = (0_i64.wrapping_add(2_i64));
            l.v9 = (0_i64.wrapping_add(1_i64));
            let _ = sub_34ea90(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v9);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v11);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR128__(&[l.v11, l.v9]));
            return Some(if (l.v11 == 1_i64) { 126 } else { 130 });
        }
        126 => {
            l.v31 = (l.v9 as i32);
            l.v38 = (1_i64 as u8);
            return Some(if (((l.v31 as i64) == 43_i64) || ((l.v31 as i64) == 45_i64)) { 127 } else { 129 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            let _ = sub_22d7d0(&[0_i64, (l.v38 as i64)]);
            return Some(129);
        }
        129 => {
            return Some(133);
        }
        130 => {
            return Some(if (l.v11 == 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = sub_22d7d0(&[0_i64, 0_i64]);
            return Some(132);
        }
        132 => {
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((l.v9 as u8) as i64))) as i32);
            return Some(133);
        }
        133 => {
            l.v39 = (if ((l.v31 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v40 = (l.v39.wrapping_neg());
            l.v41 = ((l.v11.wrapping_sub(l.v39)) as u64);
            l.v42 = (l.v9.wrapping_add(l.v39));
            return Some(if ((l.v41 as i64) < 17_i64) { 134 } else { 148 });
        }
        134 => {
            return Some(if ((l.v41 as i64) != 0_i64) { 135 } else { 146 });
        }
        135 => {
            l.v43 = ((l.v40.wrapping_add(l.v11)).wrapping_neg());
            l.v17 = (0_i64 as u64);
            l.v44 = 0_i64;
            return Some(136);
        }
        136 => {
            return Some(if true { 137 } else { 144 });
        }
        137 => {
            l.v45 = (((l.v42.wrapping_add(l.v44)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v45 as i64) > 9_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(144);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v17 = (((l.v45 as i64).wrapping_add((10_i64.wrapping_mul((l.v17 as i64))))) as u64);
            return Some(if ((0_i64.wrapping_add(l.v43)) == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(160);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(136);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = sub_22d7d0(&[0_i64, 1_i64]);
            return Some(146);
        }
        146 => {
            return Some(162);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v75 = ((l.v40.wrapping_add(l.v11)).wrapping_neg());
            l.v17 = (0_i64 as u64);
            l.v76 = 0_i64;
            return Some(149);
        }
        149 => {
            return Some(if ((l.v76.wrapping_add(l.v75)) != 0_i64) { 150 } else { 159 });
        }
        150 => {
            l.v77 = ((l.v42.wrapping_add(l.v76)) as i32);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v17 as i64)]) != 0_i64)) { 151 } else { 153 });
        }
        151 => {
            l.v38 = (((if (((l.v77 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as u8);
            return Some(128);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v78 = (((l.v77 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v78 as i64) >= 10_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(145);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v79 = (10_i64.wrapping_mul((l.v17 as i64)));
            l.v76 = (l.v76 as i64).wrapping_add(1_i64) as i64;
            l.v80 = ((if ((l.v78 as i64) as u64).overflowing_add(l.v79 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v17 = (((l.v78 as i64).wrapping_add(l.v79)) as u64);
            return Some(if ((l.v80 as i64) != 0_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = sub_22d7d0(&[0_i64, 2_i64]);
            return Some(158);
        }
        158 => {
            return Some(149);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part4(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c82a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c8950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(162);
        }
        162 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(163);
        }
        163 => {
            return Some(if ((l.v1 as i64) != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[l.v9]);
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v19 = (((((l.v354 as u64) >> 40) as u8) as i64) as i8);
            l.v18 = ((((((l.v354 as u64) >> 32) as u8) as i64) ^ 1_i64) as i8);
            l.v16 = (((((l.v354 as u64) >> 48) as u8) as i64) as i8);
            return Some(167);
        }
        167 => {
            let _ = ((l.v365.wrapping_add(24_i64)), (l.v19 as i64));
            let _ = ((l.v365.wrapping_add(25_i64)), (l.v16 as i64));
            let _ = ((l.v365.wrapping_add(26_i64)), (l.v18 as i64));
            let _ = ((l.v365.wrapping_add(27_i64)), ((((l.v354 as u64) >> 8) as u8) as i64));
            let _ = ((l.v365.wrapping_add(16_i64)), l.v343);
            let _ = (l.v365, _mm_load_si128(&[l.ptr]));
            let _ = sub_19c82a0(&[0_i64, l.v365]);
            l.v21 = (0_i64.wrapping_add(1_i64));
            l.v46 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v21);
            let _ = sub_172770(&[0_i64, 13_i64, 0_i64, 0_i64, 0_i64]);
            return Some(170);
        }
        170 => {
            l.v47 = (0_i64.wrapping_add(1_i64));
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(2_i64)), 224_i64]);
            let _ = (l.memptr, _mm_loadu_si128(&[0_i64]));
            l.v396 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v397 = ((l.v388 as i64) as i128);
            l.v398 = ((l.v389 as i64) as i128);
            l.v399 = (l.v390 as i64);
            let _ = memcpy(&[(l.v400 as i64), ((l.v390 as i64).wrapping_add(8_i64)), 152_i64]);
            l.v293 = ((l.v17 as i64) as u64);
            l.v48 = sub_19c8950(&[l.ptr, ((l.v17 as i64).wrapping_add(l.v344)), (l.v17 as i64)]);
            l.v369 = l.v49;
            l.v333 = l.v48;
            l.v50 = _InterlockedIncrement64(&[l.v48]);
            return Some(if ((((if (l.v50 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v211 as i64)) | (if (l.v50 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(685);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v51 = (sub_19c91c0(&[l.v351]) as i32);
            l.v53 = ((l.v52 as i64) as u32);
            l.v54 = (sub_19c91c0(&[l.v351]) as i32);
            l.v56 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            return Some(if ((l.v347.wrapping_add(0_i64)) != 0_i64) { 174 } else { 178 });
        }
        174 => {
            return Some(if (_InterlockedIncrement64(&[(l.v347.wrapping_add(0_i64))]) <= 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(685);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v57 = (l.v347 as i128);
            return Some(178);
        }
        178 => {
            return Some(if ((l.v348.wrapping_add(0_i64)) != 0_i64) { 179 } else { 183 });
        }
        179 => {
            return Some(if (_InterlockedIncrement64(&[(l.v348.wrapping_add(0_i64))]) <= 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(685);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v56 = (_mm_load_si128(&[l.v348]) as i128);
            return Some(183);
        }
        183 => {
            l.v58 = (0_i64 as i128);
            l.v59 = (0_i64 as i128);
            return Some(if ((l.v349.wrapping_add(0_i64)) != 0_i64) { 184 } else { 188 });
        }
        184 => {
            return Some(if (_InterlockedIncrement64(&[(l.v349.wrapping_add(0_i64))]) <= 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(685);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v59 = (l.v349 as i128);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v350.wrapping_add(0_i64)) != 0_i64) { 189 } else { 193 });
        }
        189 => {
            return Some(if (_InterlockedIncrement64(&[(l.v350.wrapping_add(0_i64))]) <= 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(685);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v58 = (l.v350 as i128);
            return Some(193);
        }
        193 => {
            l.v358 = (((((l.v358 as i64) >> 32) << 32) | (((l.v55 as i64) as u32) as i64)));
            l.v328 = ((((((l.v328 as i64) >> 32) << 32) | (((l.v54 as i64) as u32) as i64))) as u64);
            let _ = (l.v365, l.v339);
            let _ = ((l.v365.wrapping_add(8_i64)), (l.v57 as i64));
            let _ = ((l.v365.wrapping_add(24_i64)), (l.v56 as i64));
            let _ = ((l.v365.wrapping_add(40_i64)), (l.v59 as i64));
            let _ = ((l.v365.wrapping_add(56_i64)), (l.v58 as i64));
            let _ = ((l.v365.wrapping_add(72_i64)), 0_i64);
            l.v366 = ((((((l.v366 as i64) >> 32) << 32) | (((l.v51 as i64) as u32) as i64))) as i128);
            let _ = (((l.v366 as i64).wrapping_add(4_i64)), __PAIR64__(&[l.v354, (l.v53 as i64)]));
            l.v366 = ((((l.v366 as u32) as i64) | ((l.v355 as i64).wrapping_shl(32))) as i128);
            l.v367 = (((((l.v367 as i64) >> 8) << 8) | (((((((l.v355 as i64) as u64) >> 32) as u8) as i64) as u8) as i64)));
            return Some(if (l.v336 == -1_i64) { 194 } else { 199 });
        }
        194 => {
            l.v34 = (-1_i64 as u64);
            l.v60 = l.v47;
            l.v63 = malloc(&[112_i64]);
            return Some(if (l.v63 != 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(213);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(204);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v34 = ((l.size as i64) as u64);
            l.v60 = l.v47;
            return Some(if ((l.size as i64) == 0_i64) { 200 } else { 205 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part5(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        200 => {
            l.v332 = (0_i64.wrapping_add(1_i64));
            l.v34 = (0_i64 as u64);
            l.v63 = malloc(&[112_i64]);
            return Some(if (l.v63 != 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(213);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            let _ = sub_16c986(&[8_i64, 112_i64]);
            return Some(205);
        }
        205 => {
            l.v61 = l.v337;
            l.v62 = malloc(&[(l.size as i64)]);
            return Some(if (l.v62 == 0_i64) { 206 } else { 209 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = sub_16c973(&[1_i64, (l.v34 as i64)]);
            return Some(162);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v332 = l.v62;
            let _ = memcpy(&[l.v62, l.v61, (l.v34 as i64)]);
            l.v63 = malloc(&[112_i64]);
            return Some(if (l.v63 == 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(204);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v64 = l.v63;
            let _ = ((l.v63.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v63.wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v63.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v46);
            let _ = (((l.v63.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v60);
            l.v65 = ((l.v396 as i64) as i128);
            l.v66 = ((l.v397 as i64) as i128);
            l.v67 = ((l.v398 as i64) as i128);
            let _ = ((l.v63.wrapping_add(2_i64)), _mm_load_si128(&[l.memptr]));
            let _ = ((l.v63.wrapping_add(3_i64)), (l.v65 as i64));
            let _ = ((l.v63.wrapping_add(4_i64)), (l.v66 as i64));
            let _ = ((l.v63.wrapping_add(5_i64)), (l.v67 as i64));
            let _ = (((l.v63.wrapping_add(6_i64)).wrapping_add(0_i64)), l.v399);
            let _ = (((l.v63.wrapping_add(6_i64)).wrapping_add(8_i64)), 0_i64);
            l.v68 = malloc(&[48_i64]);
            return Some(if (l.v68 == 0_i64) { 214 } else { 216 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(216);
        }
        216 => {
            l.v72 = l.v68;
            l.v357 = ((l.v34 as i64) as u64);
            let _ = (l.v68, 1_i64);
            let _ = ((l.v68.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v68.wrapping_add(2_i64)), l.v64);
            let _ = ((l.v68.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v68.wrapping_add(10_i64)), 0_i64);
            l.v33 = (8_i64.wrapping_mul((l.v293 as i64)));
            l.v34 = (9223372036854775800_i64 as u64);
            return Some(if (((8_i64.wrapping_mul((l.v293 as i64))) > 9223372036854775800_i64) || (((l.v293 as i64).wrapping_shr((61_i64 as u32))) != 0_i64)) { 217 } else { 219 });
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_16c9a0(&[l.v70, l.v71, l.v69]);
            return Some(219);
        }
        219 => {
            let _ = ((l.v330.wrapping_add(0_i64)), (8_i64.wrapping_mul((l.v293 as i64))));
            return Some(if (l.v33 != 0_i64) { 220 } else { 225 });
        }
        220 => {
            l.v73 = malloc(&[(8_i64.wrapping_mul((l.v293 as i64)))]);
            return Some(if (l.v73 == 0_i64) { 221 } else { 224 });
        }
        221 => {
            return Some(222);
        }
        222 => {
            let _ = sub_16c973(&[8_i64, l.v33]);
            return Some(65);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v69 = l.v73;
            l.v74 = ((l.v293 as i64) as u64);
            return Some(226);
        }
        225 => {
            l.v69 = 0_i64;
            l.v74 = (0_i64 as u64);
            return Some(226);
        }
        226 => {
            l.v359 = (l.v74 as i64);
            l.v360 = l.v69;
            l.v361 = 0_i64;
            l.v33 = (16_i64.wrapping_mul((l.v293 as i64)));
            return Some(if (((16_i64.wrapping_mul((l.v293 as i64))) > 9223372036854775800_i64) || (((l.v293 as i64).wrapping_shr((60_i64 as u32))) != 0_i64)) { 227 } else { 229 });
        }
        227 => {
            return Some(218);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.th = l.v72;
            return Some(if (l.v33 != 0_i64) { 230 } else { 235 });
        }
        230 => {
            l.v34 = (l.v69 as u64);
            l.v128 = malloc(&[(16_i64.wrapping_mul((l.v293 as i64)))]);
            return Some(if (l.v128 != 0_i64) { 231 } else { 233 });
        }
        231 => {
            l.v129 = l.v128;
            l.v130 = ((l.v293 as i64) as u64);
            l.v69 = (l.v34 as i64);
            return Some(236);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(222);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v129 = 0_i64;
            l.v130 = (0_i64 as u64);
            return Some(236);
        }
        236 => {
            l.v370 = ((l.v130 as i64) as u64);
            l.v371 = l.v129;
            l.v372 = (0_i64 as u64);
            l.v1 = (9223372036854775680_i64 as u64);
            return Some(if ((((l.v293 as i64).wrapping_shl((7_i64 as u32))) > 9223372036854775680_i64) || (((l.v293 as i64).wrapping_shr((57_i64 as u32))) != 0_i64)) { 237 } else { 239 });
        }
        237 => {
            return Some(218);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if (((l.v293 as i64).wrapping_shl((7_i64 as u32))) != 0_i64) { 240 } else { 244 });
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part6(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE14 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c91c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v1 = (l.v69 as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[0_i64, 128_i64, ((l.v293 as i64).wrapping_shl((7_i64 as u32)))]) != 0_i64) || ({ let _ = ({ l.v149 = (0_i64.wrapping_add(0_i64)); (l.v149 as i64) }); ((0_i64.wrapping_add(0_i64)) == 0_i64) })) { 241 } else { 243 });
        }
        241 => {
            let _ = sub_16c973(&[128_i64, ((l.v293 as i64).wrapping_shl((7_i64 as u32)))]);
            return Some(774);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v150 = ((l.v293 as i64) as u64);
            l.v69 = (l.v1 as i64);
            return Some(245);
        }
        244 => {
            l.v149 = 0_i64;
            l.v150 = (0_i64 as u64);
            return Some(245);
        }
        245 => {
            l.v362 = ((l.v150 as i64) as u64);
            l.v363 = l.v149;
            l.v364 = (0_i64 as u64);
            return Some(if ((l.v293 as i64) == 0_i64) { 246 } else { 251 });
        }
        246 => {
            l.v195 = 8_i64;
            l.v189 = (0_i64 as u64);
            l.v1 = (0_i64 as u64);
            return Some(if (BYTE14(&[(l.v366 as i64)]) != 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(284);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(287);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v9 = 0_i64;
            return Some(252);
        }
        252 => {
            l.v287 = l.v9;
            let _ = (((l.v327 as i64).wrapping_add(0_i64)), l.v69);
            l.v11 = 0_i64;
            l.v172 = malloc(&[2048_i64]);
            return Some(if (l.v172 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(24);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v173 = l.v172;
            l.v174 = malloc(&[40_i64]);
            return Some(if (l.v174 == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(28);
        }
        257 => {
            return Some(258);
        }
        258 => {
            let _ = (l.v174, 1_i64);
            let _ = ((l.v174.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v174.wrapping_add(2_i64)), l.v173);
            let _ = ((l.v174.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v174.wrapping_add(8_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v174]) <= 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(685);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v308 = l.v174;
            l.v175 = (l.th.wrapping_add(2_i64));
            return Some(if (_InterlockedIncrement64(&[l.v175]) <= 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(685);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v176 = malloc(&[48_i64]);
            return Some(if (l.v176 == 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(215);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v177 = l.v176;
            let _ = (l.v176, 1_i64);
            let _ = ((l.v176.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v176.wrapping_add(2_i64)), l.v175);
            let _ = ((l.v176.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v176.wrapping_add(10_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v176]) <= 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(685);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v319 = sub_18308d0(&[1_i64]);
            l.v298 = ((l.v178 as i64) as i32);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            l.v291 = ((l.v179 as i64) as i32);
            l.v180 = (BYTE12(&[(l.v366 as i64)]) as i8);
            l.v303 = (l.v367 as i8);
            l.v181 = (l.v365 as i32);
            l.v182 = ((l.v365.wrapping_add(4_i64)) as i32);
            l.v183 = (sub_19c91c0(&[(l.v365.wrapping_add(72_i64))]) as i32);
            l.v313 = (((((l.v313 as i64) >> 32) << 32) | (((l.v184 as i64) as u32) as i64)));
            l.v185 = malloc(&[120_i64]);
            return Some(if (l.v185 == 0_i64) { 271 } else { 272 });
        }
        271 => {
            let _ = sub_16c986(&[8_i64, 120_i64]);
            return Some(272);
        }
        272 => {
            let _ = (l.v185, 0_i64);
            let _ = ((l.v185.wrapping_add(1_i64)), l.v177);
            let _ = ((l.v185.wrapping_add(4_i64)), (l.v183 as i64));
            let _ = ((l.v185.wrapping_add(5_i64)), l.v313);
            l.v186 = l.v308;
            let _ = ((l.v185.wrapping_add(3_i64)), l.v308);
            let _ = ((l.v185.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v185.wrapping_add(5_i64)), 4659428327387007614_i64);
            let _ = ((l.v185.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v185.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v185.wrapping_add(9_i64)), l.v319);
            let _ = ((l.v185.wrapping_add(20_i64)), (l.v298 as i64));
            let _ = ((l.v185.wrapping_add(11_i64)), ((l.v331 as i64).wrapping_add(0_i64)));
            let _ = ((l.v185.wrapping_add(24_i64)), (l.v291 as i64));
            return Some(if ((l.v181 as i64) == 0_i64) { 273 } else { 274 });
        }
        273 => {
            l.v182 = (61_i64 as i32);
            return Some(274);
        }
        274 => {
            let _ = ((l.v185.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v185.wrapping_add(27_i64)), (l.v182 as i64));
            let _ = ((l.v185.wrapping_add(112_i64)), ((l.v180 as i64) ^ 1_i64));
            let _ = ((l.v185.wrapping_add(113_i64)), 16777216_i64);
            let _ = ((l.v185.wrapping_add(117_i64)), (l.v303 as i64));
            l.v69 = ((l.v327 as i64).wrapping_add(0_i64));
            return Some(if (l.v287 == l.v359) { 275 } else { 276 });
        }
        275 => {
            l.v192 = l.v185;
            let _ = sub_22d560(&[l.v359, l.v308, ((l.v327 as i64).wrapping_add(0_i64))]);
            l.v186 = l.v308;
            l.v185 = l.v192;
            l.v69 = l.v360;
            return Some(276);
        }
        276 => {
            let _ = ((l.v69.wrapping_add(l.v287)), l.v185);
            l.v9 = (l.v287.wrapping_add(1_i64));
            l.v361 = (l.v287.wrapping_add(1_i64));
            l.v187 = ((l.v372 as i64) as u64);
            return Some(if ((l.v372 as i64) == (l.v370 as i64)) { 277 } else { 278 });
        }
        277 => {
            l.v193 = l.v69;
            let _ = sub_22d370(&[(l.v370 as i64)]);
            l.v186 = l.v308;
            l.v69 = l.v193;
            return Some(278);
        }
        278 => {
            l.v129 = l.v371;
            l.v188 = (16_i64.wrapping_mul((l.v187 as i64)));
            let _ = ((l.v371.wrapping_add(l.v188)), l.v186);
            let _ = ((l.v129.wrapping_add((l.v188.wrapping_add(8_i64)))), l.v177);
            l.v189 = (((l.v187 as i64).wrapping_add(1_i64)) as u64);
            l.v372 = ((l.v189 as i64) as u64);
            l.v190 = ((l.v364 as i64) as u64);
            return Some(if ((l.v364 as i64) == (l.v362 as i64)) { 279 } else { 280 });
        }
        279 => {
            l.v191 = l.v69;
            let _ = sub_22d830(&[(l.v362 as i64)]);
            l.v69 = l.v191;
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part7(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE14 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v149 = l.v363;
            l.v171 = (((l.v190 as i64).wrapping_shl((7_i64 as u32))) as u64);
            l.v1 = (((l.v190 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v363.wrapping_add(((l.v171 as i64).wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v149.wrapping_add(((l.v171 as i64).wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v149.wrapping_add((l.v171 as i64))), 0_i64);
            l.v364 = ((l.v1 as i64) as u64);
            return Some(if ((l.v293 as i64) != l.v9) { 252 } else { 281 });
        }
        281 => {
            l.v194 = malloc(&[(l.v330.wrapping_add(0_i64))]);
            return Some(if (l.v194 != 0_i64) { 282 } else { 773 });
        }
        282 => {
            l.v195 = l.v194;
            return Some(if (BYTE14(&[(l.v366 as i64)]) != 0_i64) { 283 } else { 286 });
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v313 = sub_18308d0(&[1_i64]);
            return Some(288);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v196 = (-1_i64 as i32);
            return Some(288);
        }
        288 => {
            l.v327 = (0_i64 as i128);
            l.v309 = (0_i64 as i128);
            return Some(if ((l.v365.wrapping_add(40_i64)) != 0_i64) { 289 } else { 293 });
        }
        289 => {
            return Some(if (_InterlockedIncrement64(&[(l.v365.wrapping_add(40_i64))]) <= 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(685);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v309 = (_mm_loadu_si128(&[(l.v365.wrapping_add(40_i64))]) as i128);
            return Some(293);
        }
        293 => {
            return Some(if ((l.v365.wrapping_add(56_i64)) != 0_i64) { 294 } else { 298 });
        }
        294 => {
            return Some(if (_InterlockedIncrement64(&[(l.v365.wrapping_add(56_i64))]) <= 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(685);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v327 = (_mm_loadu_si128(&[(l.v365.wrapping_add(56_i64))]) as i128);
            return Some(298);
        }
        298 => {
            l.v288 = l.v195;
            l.v304 = ((l.v196 as i64) as i32);
            return Some(if ((l.v370 as i64) > (l.v189 as i64)) { 299 } else { 307 });
        }
        299 => {
            return Some(if ((l.v189 as i64) != 0_i64) { 300 } else { 305 });
        }
        300 => {
            l.v197 = (16_i64.wrapping_mul((l.v189 as i64)));
            l.v129 = sub_308690(&[l.v129]);
            return Some(if (l.v129 == 0_i64) { 301 } else { 304 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            let _ = sub_16c973(&[8_i64, l.v197]);
            return Some(693);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(306);
        }
        305 => {
            let _ = free(&[l.v129]);
            l.v129 = 0_i64;
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v198 = 4_i64;
            return Some(if ((l.v293 as i64) >= 2_i64) { 308 } else { 311 });
        }
        308 => {
            let _ = _BitScanReverse64(&[(l.v199 as i64), ((l.v293 as i64).wrapping_sub(1_i64))]);
            l.v200 = ((4_i64.wrapping_mul((-1_i64.wrapping_shr(((!(l.v199 as i64)) as u32))))) as u64);
            l.v201 = 65532_i64;
            return Some(if ((l.v200 as i64) < 65532_i64) { 309 } else { 310 });
        }
        309 => {
            l.v201 = (l.v200 as i64);
            return Some(310);
        }
        310 => {
            l.v198 = (l.v201.wrapping_add(4_i64));
            return Some(311);
        }
        311 => {
            l.v320 = (l.v198.wrapping_sub(1_i64));
            return Some(if (((l.v198.wrapping_sub(1_i64)) & l.v198) != 0_i64) { 312 } else { 313 });
        }
        312 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(313);
        }
        313 => {
            l.v299 = l.v198;
            l.v197 = (24_i64.wrapping_mul(l.v198));
            l.v202 = malloc(&[(24_i64.wrapping_mul(l.v198))]);
            return Some(if (l.v202 == 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(302);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v290 = ((l.v293 as i64).wrapping_shl((16_i64 as u32)));
            let _ = (l.v202, 0_i64);
            let _ = ((l.v202.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), l.v202);
            let _ = memset(&[(l.v202.wrapping_add(3_i64)), 0_i64, (l.v197.wrapping_sub(24_i64))]);
            return Some(317);
        }
        317 => {
            l.v203 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v203 == 0_i64) { 317 } else { 318 });
        }
        318 => {
            l.v392 = l.v367;
            l.v391 = ((l.v366 as i64) as i128);
            l.v390 = ((l.v365.wrapping_add(64_i64)) as i128);
            l.v389 = ((l.v365.wrapping_add(48_i64)) as i128);
            l.v388 = ((l.v365.wrapping_add(32_i64)) as i128);
            let _ = (0_i64, l.v365);
            return Some(if ((l.v362 as i64) > (l.v1 as i64)) { 319 } else { 325 });
        }
        319 => {
            return Some(if ((l.v1 as i64) != 0_i64) { 320 } else { 324 });
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part8(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19bf040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfdb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v356 = ((l.v1 as i64).wrapping_shl((7_i64 as u32)));
            l.v149 = sub_308690(&[l.v149]);
            return Some(if (l.v149 != 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(326);
        }
        322 => {
            return Some(323);
        }
        323 => {
            let _ = sub_16c973(&[128_i64, l.v356]);
            return Some(324);
        }
        324 => {
            let _ = free(&[l.v149]);
            l.v149 = 0_i64;
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v378 = l.v392;
            l.v377 = ((l.v391 as i64) as i128);
            l.v376 = ((l.v390 as i64) as i128);
            l.v375 = ((l.v389 as i64) as i128);
            l.v374 = ((l.v388 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[0_i64, 128_i64, 1024_i64]) != 0_i64) || ({ let _ = ({ l.v204 = (0_i64.wrapping_add(0_i64)); (l.v204 as i64) }); ((0_i64.wrapping_add(0_i64)) == 0_i64) })) { 327 } else { 328 });
        }
        327 => {
            let _ = sub_16c986(&[128_i64, 1024_i64]);
            return Some(328);
        }
        328 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v204.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v204.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(132_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(160_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(136_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(152_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(256_i64)), l.v290);
            let _ = ((l.v204.wrapping_add(264_i64)), (l.v293 as i64));
            let _ = ((l.v204.wrapping_add(384_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(388_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(392_i64)), (l.v293 as i64));
            let _ = ((l.v204.wrapping_add(400_i64)), l.v288);
            let _ = ((l.v204.wrapping_add(408_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(416_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(420_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(424_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(432_i64)), 8_i64);
            let _ = ((l.v204.wrapping_add(440_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(448_i64)), l.v129);
            let _ = ((l.v204.wrapping_add(456_i64)), (l.v189 as i64));
            let _ = ((l.v204.wrapping_add(464_i64)), l.v149);
            let _ = ((l.v204.wrapping_add(472_i64)), (l.v1 as i64));
            let _ = ((l.v204.wrapping_add(480_i64)), l.v313);
            let _ = ((l.v204.wrapping_add(488_i64)), (l.v304 as i64));
            let _ = ((l.v204.wrapping_add(496_i64)), ((l.v331 as i64).wrapping_add(0_i64)));
            let _ = ((l.v204.wrapping_add(504_i64)), l.v299);
            let _ = ((l.v204.wrapping_add(512_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(528_i64)), l.v320);
            let _ = ((l.v204.wrapping_add(536_i64)), l.v203);
            let _ = ((l.v204.wrapping_add(544_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(648_i64)), l.v378);
            let _ = ((l.v204.wrapping_add(632_i64)), (l.v377 as i64));
            let _ = ((l.v204.wrapping_add(616_i64)), (l.v376 as i64));
            l.v205 = (0_i64 as i128);
            l.v206 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v207 = ((l.v374 as i64) as i128);
            let _ = ((l.v204.wrapping_add(600_i64)), (l.v375 as i64));
            let _ = ((l.v204.wrapping_add(584_i64)), (l.v207 as i64));
            let _ = ((l.v204.wrapping_add(568_i64)), (l.v206 as i64));
            let _ = ((l.v204.wrapping_add(552_i64)), (l.v205 as i64));
            let _ = ((l.v204.wrapping_add(768_i64)), (l.v309 as i64));
            let _ = ((l.v204.wrapping_add(784_i64)), _mm_load_si128(&[(l.v327 as i64)]));
            let _ = ((l.v204.wrapping_add(800_i64)), 0_i64);
            let _ = ((l.v204.wrapping_add(808_i64)), (l.v328 as i64));
            let _ = ((l.v204.wrapping_add(812_i64)), l.v358);
            let _ = ((l.v204.wrapping_add(816_i64)), l.v333);
            let _ = (((l.v327 as i64).wrapping_add(0_i64)), l.v204);
            let _ = memcpy(&[(l.v204.wrapping_add(824_i64)), (l.v400 as i64), 152_i64]);
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            l.v209 = ((l.v357 as i64) as u64);
            let _ = ((((l.v327 as i64).wrapping_add(0_i64)).wrapping_add(976_i64)), (l.v357 as i64));
            let _ = ((l.v208.wrapping_add(984_i64)), l.v332);
            let _ = ((l.v208.wrapping_add(992_i64)), (l.v209 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v361 = 0_i64;
            l.v210 = l.v360;
            return Some(if ((l.v293 as i64) != 0_i64) { 329 } else { 344 });
        }
        329 => {
            l.v189 = (8_i64 as u64);
            l.v211 = (0_i64 != 0_i64);
            l.v212 = 0_i64;
            return Some(330);
        }
        330 => {
            l.v213 = (l.v210.wrapping_add(l.v212));
            l.v214 = _InterlockedIncrement64(&[l.v208]);
            return Some(if ((((if (l.v214 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v211 as i64)) | (if (l.v214 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(685);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v215 = malloc(&[40_i64]);
            return Some(if (l.v215 == 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(28);
        }
        335 => {
            return Some(336);
        }
        336 => {
            let _ = (l.v215, 1_i64);
            let _ = ((l.v215.wrapping_add(1_i64)), 1_i64);
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            let _ = ((l.v215.wrapping_add(2_i64)), ((l.v327 as i64).wrapping_add(0_i64)));
            let _ = ((l.v215.wrapping_add(3_i64)), l.v212);
            let _ = ((l.v215.wrapping_add(4_i64)), l.v213);
            return Some(if (l.v212 == (0_i64.wrapping_add(0_i64))) { 337 } else { 338 });
        }
        337 => {
            l.v217 = l.v215;
            let _ = sub_22d560(&[0_i64, l.v216, l.v208]);
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            l.v215 = l.v217;
            l.v189 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(338);
        }
        338 => {
            let _ = (((l.v189 as i64).wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v215);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v212);
            l.v211 = ((if (-8_i64).overflowing_add((l.v330.wrapping_add(0_i64))).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v330.wrapping_add(0_i64)), 8_i64);
            return Some(if ((l.v330.wrapping_add(0_i64)) != 0_i64) { 330 } else { 339 });
        }
        339 => {
            l.v218 = l.v361;
            l.v300 = (0_i64.wrapping_add(1_i64));
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(if (l.v361 != 0_i64) { 340 } else { 343 });
        }
        340 => {
            l.v219 = 0_i64;
            return Some(341);
        }
        341 => {
            l.v220 = (l.v210.wrapping_add(0_i64));
            let _ = sub_19bfdb0(&[l.v220]);
            return Some(if (l.v218 != l.v219) { 341 } else { 342 });
        }
        342 => {
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            return Some(343);
        }
        343 => {
            return Some(345);
        }
        344 => {
            l.v300 = 0_i64;
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), 0_i64);
            l.v212 = 0_i64;
            return Some(345);
        }
        345 => {
            l.v103 = l.th;
            return Some(if (l.v359 != 0_i64) { 346 } else { 347 });
        }
        346 => {
            let _ = free(&[l.v210]);
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            return Some(347);
        }
        347 => {
            return Some(if (_InterlockedDecrement64(&[l.th]) == 0_i64) { 348 } else { 349 });
        }
        348 => {
            let _ = sub_19bfd80(&[l.th]);
            l.v208 = ((l.v327 as i64).wrapping_add(0_i64));
            return Some(349);
        }
        349 => {
            let _ = sub_19bf040(&[0_i64, 1_i64, l.v208]);
            return Some(if (l.v212 != 0_i64) { 350 } else { 379 });
        }
        350 => {
            l.v103 = l.v300;
            l.v321 = (l.v300.wrapping_add(l.v212));
            return Some(351);
        }
        351 => {
            l.v310 = l.v103;
            let _ = ((l.v221 as i64), sub_19c3080(&[0_i64]));
            let _ = (l.v365, (l.v221 as i64));
            return Some(352);
        }
        352 => {
            l.v222 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v222 == 0_i64) { 352 } else { 353 });
        }
        353 => {
            l.v223 = (((l.v221 as i64).wrapping_add(1_i64)).wrapping_add(816_i64));
            return Some(if (((l.v221 as i64) & 1_i64) == 0_i64) { 354 } else { 355 });
        }
        354 => {
            l.v223 = (((l.v221 as i64).wrapping_add(1_i64)).wrapping_add(568_i64));
            return Some(355);
        }
        355 => {
            l.v224 = ((l.v221 as i64).wrapping_shl((8_i64 as u32)));
            l.v225 = (((l.v221 as i64).wrapping_add(1_i64)).wrapping_add((l.v224.wrapping_add(528_i64))));
            l.v295 = l.v103;
            l.v289 = ((l.v221 as i64).wrapping_add(1_i64));
            l.v305 = (l.v221 as i64);
            return Some(if (l.v225 != 0_i64) { 356 } else { 363 });
        }
        356 => {
            return Some(if (_InterlockedIncrement64(&[l.v225]) <= 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(685);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v226 = (l.v224 | 512_i64);
            l.v227 = (((l.v221 as i64).wrapping_add(1_i64)).wrapping_add((l.v226.wrapping_add(16_i64))));
            l.v189 = ((((l.v221 as i64).wrapping_add(1_i64)).wrapping_add((l.v226.wrapping_add(24_i64)))) as u64);
            return Some(if (_InterlockedIncrement64(&[l.v227]) <= 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part9(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c53a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(685);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(364);
        }
        363 => {
            l.v227 = 0_i64;
            return Some(364);
        }
        364 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[0_i64, 128_i64, 256_i64]) != 0_i64) || ({ let _ = ({ l.v228 = (0_i64.wrapping_add(0_i64)); (l.v228 as i64) }); ((0_i64.wrapping_add(0_i64)) == 0_i64) })) { 365 } else { 366 });
        }
        365 => {
            let _ = sub_16c986(&[128_i64, 256_i64]);
            return Some(366);
        }
        366 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v228.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(32_i64)), l.v227);
            let _ = ((l.v228.wrapping_add(40_i64)), (l.v189 as i64));
            let _ = ((l.v228.wrapping_add(48_i64)), l.v222);
            let _ = ((l.v228.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(64_i64)), l.v310);
            let _ = ((l.v228.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(104_i64)), 0_i64);
            let _ = ((l.v228.wrapping_add(120_i64)), l.v227);
            let _ = ((l.v228.wrapping_add(128_i64)), (l.v189 as i64));
            l.v229 = (sub_19c53a0(&[l.v223, l.v228, l.v365]) as u8);
            return Some(if (((l.v229 as i64) & (if ((l.v230 as i64) != 0_i64) { 1_i64 } else { 0_i64 })) == 1_i64) { 367 } else { 368 });
        }
        367 => {
            l.v362 = ((l.v230 as i64) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v362 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(368);
        }
        368 => {
            l.v231 = ((if (_InterlockedDecrement64(&[l.v289]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v305 != 0_i64) { 369 } else { 372 });
        }
        369 => {
            return Some(if ((l.v231 as i64) != 0_i64) { 370 } else { 371 });
        }
        370 => {
            let _ = sub_19bfb10(&[l.v289]);
            return Some(371);
        }
        371 => {
            return Some(375);
        }
        372 => {
            return Some(if ((l.v231 as i64) != 0_i64) { 373 } else { 374 });
        }
        373 => {
            let _ = sub_19bf9c0(&[l.v289]);
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v228, 132_i64, 204_i64]) != 204_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = l.v228;
            return Some(377);
        }
        377 => {
            l.v103 = (l.v295.wrapping_add(1_i64));
            return Some(if ((l.v295.wrapping_add(1_i64)) != l.v321) { 351 } else { 378 });
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if (((l.v331 as i64).wrapping_add(0_i64)) != 0_i64) { 380 } else { 381 });
        }
        380 => {
            let _ = free(&[l.v300]);
            return Some(381);
        }
        381 => {
            let _ = sub_19bf860(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 2_i64) { 382 } else { 390 });
        }
        382 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 383 } else { 386 });
        }
        383 => {
            l.v97 = (0_i64.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(1_i64))]) == 0_i64) { 384 } else { 385 });
        }
        384 => {
            let _ = sub_19bfb10(&[l.v97]);
            return Some(385);
        }
        385 => {
            return Some(389);
        }
        386 => {
            l.v97 = (0_i64.wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(1_i64))]) == 0_i64) { 387 } else { 388 });
        }
        387 => {
            let _ = sub_19bf9c0(&[l.v97]);
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v104 = 1_i64;
            l.v302 = 1_i64;
            return Some(391);
        }
        391 => {
            let _ = (((l.v394.wrapping_add(1_i64)).wrapping_add(7_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(3_i64)));
            let _ = (l.v394, _mm_load_si128(&[0_i64]));
            return Some(if (l.v336 > 0_i64) { 392 } else { 393 });
        }
        392 => {
            let _ = free(&[l.v337]);
            return Some(393);
        }
        393 => {
            return Some(if (_InterlockedDecrement64(&[l.v341]) == 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = sub_19bff20(&[l.v341]);
            return Some(395);
        }
        395 => {
            return Some(if ((l.v345 != 0_i64) && (_InterlockedDecrement64(&[l.v345]) == 0_i64)) { 396 } else { 397 });
        }
        396 => {
            let _ = sub_19bff20(&[l.v345]);
            return Some(397);
        }
        397 => {
            return Some(if ((l.v346 != 0_i64) && (_InterlockedDecrement64(&[l.v346]) == 0_i64)) { 398 } else { 399 });
        }
        398 => {
            let _ = sub_19bff20(&[l.v346]);
            return Some(399);
        }
        399 => {
            return Some(if (((l.v347.wrapping_add(0_i64)) != 0_i64) && (_InterlockedDecrement64(&[(l.v347.wrapping_add(0_i64))]) == 0_i64)) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part10(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_19bff20(&[(l.v347.wrapping_add(0_i64))]);
            return Some(401);
        }
        401 => {
            return Some(if (((l.v348.wrapping_add(0_i64)) != 0_i64) && (_InterlockedDecrement64(&[(l.v348.wrapping_add(0_i64))]) == 0_i64)) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_19bff20(&[(l.v348.wrapping_add(0_i64))]);
            return Some(403);
        }
        403 => {
            l.v318 = l.v104;
            return Some(if (((l.v349.wrapping_add(0_i64)) != 0_i64) && (_InterlockedDecrement64(&[(l.v349.wrapping_add(0_i64))]) == 0_i64)) { 404 } else { 405 });
        }
        404 => {
            let _ = sub_19bff20(&[(l.v349.wrapping_add(0_i64))]);
            return Some(405);
        }
        405 => {
            return Some(if (((l.v350.wrapping_add(0_i64)) != 0_i64) && (_InterlockedDecrement64(&[(l.v350.wrapping_add(0_i64))]) == 0_i64)) { 406 } else { 407 });
        }
        406 => {
            let _ = sub_19bff20(&[(l.v350.wrapping_add(0_i64))]);
            return Some(407);
        }
        407 => {
            l.v297 = (l.v323.wrapping_add(1_i64));
            l.v294 = l.v297;
            l.v105 = l.v297;
            return Some(if (l.v105 == 2_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(729);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v106 = 9223372036854775807_i64;
            l.v286 = l.v103;
            return Some(if (l.v105 == 1_i64) { 411 } else { 739 });
        }
        411 => {
            return Some(if ((l.v294.wrapping_add(48_i64)) == 0_i64) { 412 } else { 413 });
        }
        412 => {
            let _ = sub_1724b0(&[0_i64, 61_i64, 0_i64]);
            return Some(413);
        }
        413 => {
            l.v107 = (l.v294.wrapping_add(7_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v107.wrapping_add(128_i64)), 1_i64, 0_i64]) != 0_i64) { 414 } else { 422 });
        }
        414 => {
            let _ = sub_220730(&[(l.v107.wrapping_add(128_i64))]);
            l.v106 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 415 } else { 421 });
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v108 = (0_i64 as i8);
            l.v109 = (l.v107.wrapping_add(132_i64));
            l.v110 = ((l.v107.wrapping_add(152_i64)) as i8);
            return Some(if ((l.v110 as i64) != 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(428);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(737);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(426);
        }
        422 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(416);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v232 = (sub_220540(&[l.v97]) as i8);
            l.v106 = 9223372036854775807_i64;
            l.v108 = (((l.v232 as i64) ^ 1_i64) as i8);
            l.v109 = (l.v107.wrapping_add(132_i64));
            l.v110 = ((l.v107.wrapping_add(152_i64)) as i8);
            return Some(if ((l.v110 as i64) != 0_i64) { 427 } else { 736 });
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(if (((l.v108 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v97]) == 0_i64))) { 429 } else { 430 });
        }
        429 => {
            let _ = ((l.v107.wrapping_add(132_i64)), 1_i64);
            return Some(430);
        }
        430 => {
            return Some(if (_InterlockedExchange(&[(l.v107.wrapping_add(128_i64)), 0_i64]) == 2_i64) { 431 } else { 435 });
        }
        431 => {
            let _ = syscall(&[202_i64, (l.v107.wrapping_add(128_i64)), 129_i64, 1_i64]);
            return Some(if ((l.v110 as i64) != 0_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(444);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(439);
        }
        435 => {
            return Some(if ((l.v110 as i64) != 0_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(444);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v111 = (l.v107.wrapping_add(456_i64));
            return Some(if (l.v111 != 0_i64) { 440 } else { 443 });
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part11(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19ccd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v112 = (l.v107.wrapping_add(448_i64));
            l.v113 = (16_i64.wrapping_mul(l.v111));
            l.v114 = (l.v107.wrapping_add(824_i64));
            l.v115 = 0_i64;
            return Some(441);
        }
        441 => {
            let _ = sub_19ccd90(&[(l.v112.wrapping_add((l.v115.wrapping_add(8_i64)))), l.v114, l.v106, l.v109]);
            l.v115 = (l.v115 as i64).wrapping_add(16_i64);
            return Some(if (l.v113 != l.v115) { 441 } else { 442 });
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v132 = l.v294;
            return Some(if (l.v294 == 0_i64) { 445 } else { 497 });
        }
        445 => {
            l.v133 = _InterlockedExchange64(&[(l.v294.wrapping_add(5_i64)), 0_i64]);
            return Some(if (l.v133 != 0_i64) { 446 } else { 496 });
        }
        446 => {
            l.v134 = (l.v133.wrapping_add(88_i64));
            l.v135 = (l.v133.wrapping_add(112_i64));
            return Some(if (l.v135 != 0_i64) { 447 } else { 478 });
        }
        447 => {
            l.v136 = (l.v133.wrapping_add(96_i64));
            l.v324 = l.v133;
            l.v137 = ((l.v133.wrapping_add(104_i64)) as u64);
            l.v109 = 0_i64;
            l.v138 = (l.v133.wrapping_add(88_i64));
            return Some(if ((l.v137 as i64) < l.v134) { 448 } else { 449 });
        }
        448 => {
            l.v138 = 0_i64;
            return Some(449);
        }
        449 => {
            l.v139 = ((l.v137 as i64).wrapping_sub(l.v138));
            l.v106 = (l.v134.wrapping_add((l.v139.wrapping_neg())));
            l.v140 = (l.v135.wrapping_add(l.v139));
            l.v290 = l.v135;
            l.v315 = ((l.v134.wrapping_add((l.v139.wrapping_neg()))) as u64);
            l.v80 = ((if (l.v135 < (l.v134.wrapping_add((l.v139.wrapping_neg())))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v142 = (l.v135.wrapping_sub((l.v134.wrapping_add((l.v139.wrapping_neg())))));
            l.v141 = ((if (((l.v80 as i64) != 0_i64) || (l.v142 == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v80 as i64) != 0_i64) { 450 } else { 451 });
        }
        450 => {
            l.v142 = 0_i64;
            return Some(451);
        }
        451 => {
            l.v307 = l.v134;
            return Some(if (!((l.v141 as i64) != 0_i64)) { 452 } else { 453 });
        }
        452 => {
            l.v140 = l.v134;
            return Some(453);
        }
        453 => {
            l.v143 = (l.v140.wrapping_add((l.v139.wrapping_neg())));
            return Some(if (l.v143 != 0_i64) { 454 } else { 465 });
        }
        454 => {
            l.v151 = (l.v136.wrapping_add((8_i64.wrapping_mul(l.v139))));
            l.i = 0_i64;
            return Some(455);
        }
        455 => {
            return Some(if (l.i != l.v143) { 456 } else { 464 });
        }
        456 => {
            l.v153 = (l.v151.wrapping_add((8_i64.wrapping_mul(l.i))));
            l.v154 = ((_InterlockedExchangeAdd64(&[l.v153, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v154 as i64) == 1_i64) { 458 } else { 459 });
        }
        457 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(455);
        }
        458 => {
            // (*(void (**)(void))(*(_QWORD *)(v153 + 16) + 16LL))();
            return Some(463);
        }
        459 => {
            return Some(if ((l.v154 as i64) == 0_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(461);
        }
        461 => {
            let _ = sub_172620(&[0_i64, 39_i64, 0_i64]);
            return Some(462);
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(455);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v133 = l.v324;
            l.v134 = l.v307;
            return Some(if ((l.v315 as i64) < l.v290) { 466 } else { 477 });
        }
        466 => {
            l.j = 0_i64;
            return Some(467);
        }
        467 => {
            return Some(if (l.v142 != l.j) { 468 } else { 476 });
        }
        468 => {
            l.v145 = (l.v136.wrapping_add((8_i64.wrapping_mul(l.j))));
            l.v146 = ((_InterlockedExchangeAdd64(&[l.v145, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v146 as i64) == 1_i64) { 470 } else { 471 });
        }
        469 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            return Some(467);
        }
        470 => {
            // (*(void (**)(void))(*(_QWORD *)(v145 + 16) + 16LL))();
            return Some(475);
        }
        471 => {
            return Some(if ((l.v146 as i64) == 0_i64) { 472 } else { 474 });
        }
        472 => {
            return Some(461);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(467);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(if (l.v134 != 0_i64) { 479 } else { 480 });
        }
        479 => {
            let _ = free(&[(l.v133.wrapping_add(96_i64))]);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part12(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3a0cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v132 = l.v294;
            return Some(if (l.v133 != -1_i64) { 481 } else { 495 });
        }
        481 => {
            l.v147 = (l.v133.wrapping_add(8_i64));
            return Some(if (l.v147 == -1_i64) { 482 } else { 485 });
        }
        482 => {
            return Some(if (_InterlockedDecrement64(&[(l.v133.wrapping_add(16_i64))]) == 0_i64) { 483 } else { 484 });
        }
        483 => {
            let _ = sub_3a0cd0(&[(l.v133.wrapping_add(16_i64)), l.v98, l.v106, l.v109]);
            return Some(484);
        }
        484 => {
            return Some(494);
        }
        485 => {
            return Some(if (l.v147 != 0_i64) { 486 } else { 487 });
        }
        486 => {
            let _ = free(&[(l.v133.wrapping_add(16_i64))]);
            return Some(487);
        }
        487 => {
            return Some(if ((l.v133.wrapping_add(32_i64)) > 0_i64) { 488 } else { 489 });
        }
        488 => {
            let _ = free(&[(l.v133.wrapping_add(40_i64))]);
            return Some(489);
        }
        489 => {
            let _ = close(&[(l.v133.wrapping_add(56_i64))]);
            let _ = close(&[(l.v133.wrapping_add(72_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.v133.wrapping_add(64_i64))]) == 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = sub_1cf6440(&[(l.v133.wrapping_add(64_i64))]);
            return Some(491);
        }
        491 => {
            l.v148 = (l.v133.wrapping_add(80_i64));
            l.v132 = l.v294;
            return Some(if ((l.v148 != -1_i64) && (_InterlockedDecrement64(&[(l.v148.wrapping_add(1_i64))]) == 0_i64)) { 492 } else { 493 });
        }
        492 => {
            let _ = free(&[l.v148]);
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            let _ = free(&[l.v133]);
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            return Some(if ((l.v132.wrapping_add(48_i64)) != 0_i64) { 498 } else { 501 });
        }
        498 => {
            return Some(if (_InterlockedDecrement64(&[(l.v132.wrapping_add(7_i64))]) == 0_i64) { 499 } else { 500 });
        }
        499 => {
            let _ = sub_19bfb10(&[(l.v132.wrapping_add(7_i64))]);
            return Some(500);
        }
        500 => {
            return Some(504);
        }
        501 => {
            return Some(if (_InterlockedDecrement64(&[(l.v132.wrapping_add(7_i64))]) == 0_i64) { 502 } else { 503 });
        }
        502 => {
            let _ = sub_19bf9c0(&[(l.v132.wrapping_add(7_i64))]);
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v155 = (l.v132.wrapping_add(8_i64));
            l.v156 = (l.v155.wrapping_add(24_i64));
            return Some(if ((l.v155.wrapping_add(16_i64)) == 1_i64) { 505 } else { 553 });
        }
        505 => {
            l.v157 = (l.v155.wrapping_add(792_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v155.wrapping_add(792_i64)), 1_i64, 0_i64]) != 0_i64) { 506 } else { 544 });
        }
        506 => {
            let _ = sub_220730(&[(l.v155.wrapping_add(792_i64))]);
            l.v157 = (l.v155.wrapping_add(792_i64));
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 507 } else { 543 });
        }
        507 => {
            return Some(508);
        }
        508 => {
            l.v158 = (0_i64 as i8);
            return Some(if ((l.v155.wrapping_add(888_i64)) != 0_i64) { 509 } else { 511 });
        }
        509 => {
            return Some(535);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(512);
        }
        512 => {
            let _ = ((l.v155.wrapping_add(888_i64)), 1_i64);
            l.v159 = (l.v155.wrapping_add(848_i64));
            return Some(if ((l.v159 != 0_i64) && (_InterlockedDecrement64(&[l.v159]) == 0_i64)) { 513 } else { 514 });
        }
        513 => {
            l.v160 = l.v157;
            let _ = sub_19bf7d0(&[(l.v155.wrapping_add(848_i64))]);
            l.v157 = l.v160;
            return Some(514);
        }
        514 => {
            l.v290 = (l.v155.wrapping_add(856_i64));
            let _ = ((l.v330.wrapping_add(0_i64)), (l.v155.wrapping_add(864_i64)));
            let _ = ((l.v155.wrapping_add(848_i64)), 0_i64);
            l.th = (l.v155.wrapping_add(872_i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 515 } else { 516 });
        }
        515 => {
            l.v161 = __readfsqword(&[4294967272_i64]);
            l.v162 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(517);
        }
        516 => {
            l.v278 = l.v157;
            l.v161 = sub_1846ab0(&[9223372036854775807_i64, l.v98, l.v106]);
            l.v157 = l.v278;
            let _ = __writefsqword(&[4294967280_i64, (l.v162 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(517);
        }
        517 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v161.wrapping_add(1_i64))]);
            l.v163 = (l.v155.wrapping_add(800_i64));
            let _ = (((l.v374 as i64).wrapping_add(0_i64)), (l.v155.wrapping_add(840_i64)));
            let _ = (0_i64, (l.v155.wrapping_add(808_i64)));
            let _ = ((l.v155.wrapping_add(816_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v155.wrapping_add(800_i64)), _mm_load_si128(&[0_i64]));
            let _ = ((l.v155.wrapping_add(832_i64)), l.v161);
            let _ = ((l.v155.wrapping_add(840_i64)), (l.v162 as i64));
            return Some(if (l.v163 != 0_i64) { 518 } else { 534 });
        }
        518 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), ((l.v374 as i64).wrapping_add(0_i64)));
            let _ = (l.ptr, 0_i64);
            let _ = ((l.v155.wrapping_add(916_i64)), 1_i64);
            let _ = _InterlockedIncrement(&[(l.v155.wrapping_add(912_i64))]);
            let _ = syscall(&[202_i64, (l.v155.wrapping_add(912_i64)), 129_i64, 2147483647_i64, l.v157]);
            l.v164 = (l.v155.wrapping_add(1016_i64));
            return Some(if (((l.v158 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 519 } else { 522 });
        }
        519 => {
            l.v282 = (l.v155.wrapping_add(1016_i64));
            l.v283 = (sub_220540(&[9223372036854775807_i64]) as i8);
            l.v164 = l.v282;
            return Some(if ((l.v283 as i64) == 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part13(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = ((l.v155.wrapping_add(796_i64)), 1_i64);
            return Some(521);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(if (_InterlockedExchange(&[(l.v155.wrapping_add(792_i64)), 0_i64]) == 2_i64) { 523 } else { 527 });
        }
        523 => {
            l.v281 = l.v164;
            let _ = syscall(&[202_i64, (l.v155.wrapping_add(792_i64)), 129_i64, 1_i64]);
            return Some(if (l.v281 != 0_i64) { 524 } else { 526 });
        }
        524 => {
            return Some(529);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(532);
        }
        527 => {
            return Some(if (l.v164 != 0_i64) { 528 } else { 531 });
        }
        528 => {
            return Some(529);
        }
        529 => {
            let _ = (((l.v388 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add(8_i64)));
            l.v165 = (_mm_load_si128(&[l.ptr]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(4_i64)));
            let _ = (0_i64, (l.v165 as i64));
            l.v103 = l.v286;
            return Some(595);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = sub_19bf410(&[l.v156, (l.v155.wrapping_add(1016_i64)), 0_i64]);
            return Some(529);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(if (((l.v158 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 536 } else { 539 });
        }
        536 => {
            l.v279 = l.v157;
            l.v280 = (sub_220540(&[9223372036854775807_i64]) as i8);
            l.v157 = l.v279;
            return Some(if ((l.v280 as i64) == 0_i64) { 537 } else { 538 });
        }
        537 => {
            let _ = ((l.v155.wrapping_add(796_i64)), 1_i64);
            return Some(538);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(if (_InterlockedExchange(&[l.v157, 0_i64]) == 2_i64) { 540 } else { 541 });
        }
        540 => {
            let _ = syscall(&[202_i64, l.v157, 129_i64, 1_i64]);
            return Some(541);
        }
        541 => {
            l.v103 = l.v286;
            return Some(592);
        }
        542 => {
            return Some(543);
        }
        543 => {
            return Some(548);
        }
        544 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 545 } else { 547 });
        }
        545 => {
            return Some(508);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v233 = l.v157;
            l.v234 = (sub_220540(&[9223372036854775807_i64]) as i8);
            l.v157 = l.v233;
            l.v158 = (((l.v234 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v155.wrapping_add(888_i64)) != 0_i64) { 549 } else { 551 });
        }
        549 => {
            return Some(535);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(512);
        }
        552 => {
            return Some(553);
        }
        553 => {
            return Some(if (_InterlockedCompareExchange(&[l.v156, 1_i64, 0_i64]) != 0_i64) { 554 } else { 562 });
        }
        554 => {
            let _ = sub_220730(&[(l.v155.wrapping_add(24_i64))]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 555 } else { 561 });
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v166 = (0_i64 as i8);
            return Some(if ((l.v155.wrapping_add(152_i64)) != 0_i64) { 557 } else { 559 });
        }
        557 => {
            return Some(584);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(570);
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part14(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            return Some(566);
        }
        562 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 563 } else { 565 });
        }
        563 => {
            return Some(556);
        }
        564 => {
            return Some(565);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v166 = ((sub_220540(&[9223372036854775807_i64]) ^ 1_i64) as i8);
            return Some(if ((l.v155.wrapping_add(152_i64)) != 0_i64) { 567 } else { 569 });
        }
        567 => {
            return Some(584);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return Some(570);
        }
        570 => {
            let _ = ((l.v155.wrapping_add(152_i64)), 1_i64);
            l.v167 = (l.v155.wrapping_add(112_i64));
            return Some(if ((l.v167 != 0_i64) && (_InterlockedDecrement64(&[l.v167]) == 0_i64)) { 571 } else { 572 });
        }
        571 => {
            let _ = sub_19bf7d0(&[(l.v155.wrapping_add(112_i64))]);
            return Some(572);
        }
        572 => {
            l.v290 = (l.v155.wrapping_add(120_i64));
            let _ = ((l.v330.wrapping_add(0_i64)), (l.v155.wrapping_add(128_i64)));
            let _ = ((l.v155.wrapping_add(112_i64)), 0_i64);
            l.th = (l.v155.wrapping_add(136_i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 573 } else { 574 });
        }
        573 => {
            l.v168 = __readfsqword(&[4294967272_i64]);
            l.v169 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(575);
        }
        574 => {
            l.v168 = sub_1846ab0(&[9223372036854775807_i64, l.v98, l.v106]);
            let _ = __writefsqword(&[4294967280_i64, (l.v169 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(575);
        }
        575 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v168.wrapping_add(1_i64))]);
            l.v163 = (l.v155.wrapping_add(64_i64));
            let _ = qmemcpy(&[l.ptr, (l.v155.wrapping_add(72_i64)), 0_i64]);
            let _ = ((l.v155.wrapping_add(80_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v155.wrapping_add(64_i64)), _mm_load_si128(&[0_i64]));
            let _ = ((l.v155.wrapping_add(96_i64)), l.v168);
            let _ = ((l.v155.wrapping_add(104_i64)), (l.v169 as i64));
            return Some(if (l.v163 != 0_i64) { 576 } else { 583 });
        }
        576 => {
            let _ = (((l.v388 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add(8_i64)));
            l.v170 = (_mm_load_si128(&[l.ptr]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(4_i64)));
            let _ = (0_i64, (l.v170 as i64));
            let _ = _InterlockedIncrement(&[(l.v155.wrapping_add(168_i64))]);
            let _ = syscall(&[202_i64, (l.v155.wrapping_add(168_i64)), 129_i64, 2147483647_i64]);
            return Some(if (((l.v166 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[9223372036854775807_i64]) == 0_i64))) { 577 } else { 578 });
        }
        577 => {
            let _ = ((l.v155.wrapping_add(28_i64)), 1_i64);
            return Some(578);
        }
        578 => {
            l.v103 = l.v286;
            return Some(if (_InterlockedExchange(&[l.v156, 0_i64]) != 2_i64) { 579 } else { 581 });
        }
        579 => {
            return Some(595);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(590);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(if (((l.v166 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[9223372036854775807_i64]) == 0_i64))) { 585 } else { 586 });
        }
        585 => {
            let _ = ((l.v155.wrapping_add(28_i64)), 1_i64);
            return Some(586);
        }
        586 => {
            l.v163 = 0_i64;
            l.v103 = l.v286;
            return Some(if (_InterlockedExchange(&[l.v156, 0_i64]) != 2_i64) { 587 } else { 589 });
        }
        587 => {
            return Some(592);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            let _ = syscall(&[202_i64, l.v156, 129_i64, 1_i64]);
            return Some(if (l.v163 == 0_i64) { 591 } else { 594 });
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v270 = l.v294;
            return Some(701);
        }
        593 => {
            return Some(594);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l.v335 = ((l.v388 as i64).wrapping_add(0_i64));
            l.v235 = (_mm_load_si128(&[0_i64]) as i128);
            let _ = ((l.ptr.wrapping_add(6_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.v235 as i64));
            let _ = (l.ptr, l.v163);
            l.v328 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v236 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v236 as i64) != 0_i64) { 596 } else { 687 });
        }
        596 => {
            return Some(if (((l.v236 as i64) == 2_i64) || ({ let _ = sub_182f040(&[(l.v328 as i64), 0_i64]); ({ let _ = __writefsbyte(&[4294965128_i64, 0_i64]); ({ let _ = ({ l.v103 = l.v286; (l.v103 as i64) }); (__readfsbyte(&[4294965126_i64]) == 2_i64) }) }) })) { 597 } else { 686 });
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v237 = ((__readfsqword(&[0_i64]).wrapping_sub(64_i64)) as u64);
            l.v238 = (__OFSUB__(&[__readfsbyte(&[4294967240_i64]), 1_i64]) != 0_i64);
            l.v239 = (l.v237 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 599 } else { 603 });
        }
        599 => {
            l.v239 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            l.v238 = (0_i64 != 0_i64);
            return Some(if (l.v239 == 0_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part15(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c7700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d01f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22d720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3a0cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_734d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(628);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(603);
        }
        603 => {
            l.v240 = l.v239;
            l.v241 = _InterlockedIncrement64(&[l.v239]);
            return Some(if (!((((if (l.v241 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v238 as i64)) | (if (l.v241 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 604 } else { 684 });
        }
        604 => {
            l.v325 = (l.v294.wrapping_add(9_i64));
            l.v316 = l.v240;
            l.v311 = (l.v240.wrapping_add(2_i64));
            l.v242 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v242 as i64) != 0_i64) { 605 } else { 607 });
        }
        605 => {
            return Some(621);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v247 = (__readfsbyte(&[4294965124_i64]) as u8);
            l.v248 = (__readfsbyte(&[4294965125_i64]) as u8);
            let _ = __writefsword(&[4294965124_i64, 32769_i64]);
            l.v246 = (sub_19d01f0(&[l.v325, 0_i64, l.v311]) as i8);
            l.v249 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v249 as i64) != 0_i64) { 609 } else { 682 });
        }
        609 => {
            return Some(if ((l.v249 as i64) == 2_i64) { 610 } else { 681 });
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(if ((l.v246 as i64) == 2_i64) { 613 } else { 625 });
        }
        613 => {
            l.v250 = (l.v237 as i64);
            return Some(if (__readfsbyte(&[4294967240_i64]) != 1_i64) { 614 } else { 617 });
        }
        614 => {
            l.v250 = sub_22d720(&[(__readfsqword(&[0_i64]).wrapping_sub(64_i64))]);
            return Some(if (l.v250 == 0_i64) { 615 } else { 616 });
        }
        615 => {
            let _ = sub_172770(&[0_i64, 43_i64, (l.v329 as i64), 0_i64, 0_i64]);
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            let _ = sub_19c7700(&[(l.v250.wrapping_add(16_i64))]);
            l.v242 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v242 as i64) == 0_i64) { 618 } else { 620 });
        }
        618 => {
            return Some(608);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(if ((l.v242 as i64) == 1_i64) { 622 } else { 624 });
        }
        622 => {
            let _ = sub_182f040(&[(l.v328 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(608);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v246 = (sub_19d01f0(&[l.v325, 0_i64, l.v311]) as i8);
            return Some(612);
        }
        625 => {
            return Some(if (_InterlockedDecrement64(&[l.v316]) == 0_i64) { 626 } else { 627 });
        }
        626 => {
            let _ = sub_3a0cd0(&[l.v316, l.v245, l.v243, l.v244]);
            return Some(627);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(if (l.v290 != 0_i64) { 629 } else { 636 });
        }
        629 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v290);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v330.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.th);
            l.v251 = sub_734d00(&[0_i64]);
            return Some(if (l.v251 != 0_i64) { 630 } else { 635 });
        }
        630 => {
            l.v253 = l.v251;
            let _ = (0_i64, l.v252);
            return Some(if (l.v252 != 0_i64) { 631 } else { 632 });
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 633 } else { 634 });
        }
        633 => {
            let _ = free(&[l.v253]);
            return Some(634);
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v255 = (l.ptr.wrapping_add(6_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 637 } else { 641 });
        }
        637 => {
            l.v290 = (l.v163.wrapping_add(((-2_i64.wrapping_mul((l.ptr.wrapping_add(2_i64)))).wrapping_sub(2_i64))));
            l.v312 = ((if ((33_i64.wrapping_mul((l.ptr.wrapping_add(2_i64)))) == -49_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.ptr.wrapping_add(6_i64)) == 0_i64) { 638 } else { 640 });
        }
        638 => {
            return Some(643);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part16(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_734d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(648);
        }
        641 => {
            l.v312 = (1_i64 != 0_i64);
            return Some(if ((l.ptr.wrapping_add(6_i64)) == 0_i64) { 642 } else { 647 });
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(if (!((l.v312 as i64) != 0_i64)) { 644 } else { 645 });
        }
        644 => {
            let _ = free(&[l.v290]);
            return Some(645);
        }
        645 => {
            l.v103 = l.v286;
            return Some(592);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(648);
        }
        648 => {
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v163])])));
            l.v257 = (l.v163.wrapping_add(1_i64));
            return Some(649);
        }
        649 => {
            return Some(if true { 650 } else { 667 });
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(if (0_i64 == 0_i64) { 652 } else { 654 });
        }
        652 => {
            l.v258 = (_mm_load_si128(&[l.v257]) as i128);
            l.v163 = (l.v163 as i64).wrapping_sub(32_i64);
            l.v257 = (l.v257 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v258 as i64)]));
            return Some(651);
        }
        653 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(651);
        }
        654 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v260 = (l.v163.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            l.v261 = (l.v255.wrapping_sub(1_i64));
            l.v262 = ((l.v260.wrapping_add(-2_i64)).wrapping_add(1_i64));
            let _ = (0_i64, _mm_loadu_si128(&[(l.v260.wrapping_sub(1_i64))]));
            return Some(if (l.v262 == 0_i64) { 655 } else { 657 });
        }
        655 => {
            return Some(667);
        }
        656 => {
            return Some(657);
        }
        657 => {
            l.v326 = l.v261;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v262);
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_load_si128(&[0_i64]));
            l.v263 = sub_734d00(&[0_i64]);
            return Some(if (l.v263 != 0_i64) { 658 } else { 663 });
        }
        658 => {
            l.v265 = l.v263;
            let _ = (0_i64, l.v264);
            return Some(if (l.v264 != 0_i64) { 659 } else { 660 });
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 661 } else { 662 });
        }
        661 => {
            let _ = free(&[l.v265]);
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.v255 = l.v326;
            return Some(if (l.v326 == 0_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(643);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(649);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(if (l.v261 != 0_i64) { 669 } else { 679 });
        }
        669 => {
            return Some(671);
        }
        670 => {
            l.v261 = (l.v261 as i64).wrapping_sub(1_i64) as i64;
            return Some(668);
        }
        671 => {
            return Some(if (0_i64 == 0_i64) { 672 } else { 674 });
        }
        672 => {
            l.v267 = (_mm_load_si128(&[l.v257]) as i128);
            l.v163 = (l.v163 as i64).wrapping_sub(32_i64);
            l.v257 = (l.v257 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v267 as i64)]));
            return Some(671);
        }
        673 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(671);
        }
        674 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v269 = (l.v163.wrapping_add(((32_i64.wrapping_mul(0_i64)).wrapping_neg())));
            let _ = pthread_detach(&[(l.v269.wrapping_sub(1_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.v269.wrapping_sub(3_i64))]) == 0_i64) { 675 } else { 676 });
        }
        675 => {
            let _ = sub_182f2d0(&[(l.v269.wrapping_sub(3_i64))]);
            return Some(676);
        }
        676 => {
            return Some(if (_InterlockedDecrement64(&[(l.v269.wrapping_sub(2_i64))]) == 0_i64) { 677 } else { 678 });
        }
        677 => {
            let _ = sub_1c801d0(&[(l.v269.wrapping_sub(2_i64))]);
            return Some(678);
        }
        678 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(668);
        }
        679 => {
            return Some(643);
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part17(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedAnd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedOr64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c03e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            let _ = sub_182f040(&[(l.v328 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(682);
        }
        682 => {
            let _ = __writefsbyte(&[4294965124_i64, (l.v247 as i64)]);
            let _ = __writefsbyte(&[4294965125_i64, (l.v248 as i64)]);
            return Some(611);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            let _ = BUG(&[]);
            return Some(686);
        }
        686 => {
            return Some(691);
        }
        687 => {
            return Some(if (__readfsbyte(&[4294965126_i64]) == 2_i64) { 688 } else { 690 });
        }
        688 => {
            return Some(598);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) == 0_i64) || (sub_220540(&[9223372036854775807_i64]) != 0_i64)) { 692 } else { 694 });
        }
        692 => {
            return Some(693);
        }
        693 => {
            let _ = sub_1724b0(&[0_i64, 283_i64, 0_i64]);
            return Some(694);
        }
        694 => {
            let _ = sub_19c03e0(&[l.ptr]);
            l.v270 = l.v294;
            return Some(if (l.v290 != 0_i64) { 695 } else { 700 });
        }
        695 => {
            let _ = pthread_detach(&[l.th]);
            return Some(if (_InterlockedDecrement64(&[l.v290]) == 0_i64) { 696 } else { 697 });
        }
        696 => {
            let _ = sub_182f2d0(&[l.v290]);
            return Some(697);
        }
        697 => {
            l.v103 = l.v286;
            l.v270 = l.v294;
            return Some(if (_InterlockedDecrement64(&[(l.v330.wrapping_add(0_i64))]) == 0_i64) { 698 } else { 699 });
        }
        698 => {
            let _ = sub_1c801d0(&[(l.v330.wrapping_add(0_i64))]);
            return Some(699);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(if (_InterlockedDecrement64(&[(l.v270.wrapping_add(8_i64))]) == 0_i64) { 702 } else { 703 });
        }
        702 => {
            let _ = sub_19c0050(&[(l.v270.wrapping_add(8_i64))]);
            return Some(703);
        }
        703 => {
            l.v271 = (l.v270.wrapping_add(9_i64));
            return Some(if (l.v271 == 0_i64) { 704 } else { 706 });
        }
        704 => {
            return Some(729);
        }
        705 => {
            return Some(706);
        }
        706 => {
            l.v272 = (_InterlockedOr64(&[(l.v271.wrapping_add(48_i64)), 4_i64]) as i8);
            return Some(if (((l.v272 as i64) & 10_i64) == 8_i64) { 707 } else { 711 });
        }
        707 => {
            l.v273 = ((l.v272 as i64) as i8);
            let _ = (l.v271.wrapping_add(24_i64));
            l.v272 = ((l.v273 as i64) as i8);
            return Some(if (((l.v273 as i64) & 3_i64) != 1_i64) { 708 } else { 710 });
        }
        708 => {
            return Some(713);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(719);
        }
        711 => {
            return Some(if (((l.v272 as i64) & 3_i64) != 1_i64) { 712 } else { 718 });
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(if (((l.v272 as i64) & 2_i64) == 0_i64) { 714 } else { 716 });
        }
        714 => {
            return Some(721);
        }
        715 => {
            return Some(716);
        }
        716 => {
            return Some(727);
        }
        717 => {
            return Some(718);
        }
        718 => {
            return Some(719);
        }
        719 => {
            let _ = _InterlockedAnd64(&[(l.v271.wrapping_add(48_i64)), -2_i64]);
            l.v275 = ((l.v272 as i64) as i8);
            let _ = (l.v271.wrapping_add(40_i64));
            return Some(if (((l.v275 as i64) & 2_i64) == 0_i64) { 720 } else { 726 });
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part18(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c0a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19cf7f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            l.v274 = (l.v294.wrapping_add(9_i64));
            return Some(if (l.v274 == 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(729);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(732);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(727);
        }
        727 => {
            let _ = ((l.v271.wrapping_add(56_i64)), 0_i64);
            l.v274 = (l.v294.wrapping_add(9_i64));
            return Some(if (l.v274 == 0_i64) { 728 } else { 731 });
        }
        728 => {
            return Some(729);
        }
        729 => {
            l.v276 = l.v297;
            let _ = (l.v276, l.v318);
            let _ = ((l.v276.wrapping_add(1_i64)), l.v103);
            let _ = ((l.v276.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v276.wrapping_add(20_i64)), 0_i64);
            let _ = qmemcpy(&[(l.v276.wrapping_add(21_i64)), l.v394, 19_i64]);
            let _ = ((l.v276.wrapping_add(5_i64)), ((l.v331 as i64).wrapping_add(0_i64)));
            let _ = ((l.v276.wrapping_add(6_i64)), l.v302);
            let _ = ((l.v276.wrapping_add(7_i64)), ((l.v327 as i64).wrapping_add(0_i64)));
            let _ = ((l.v276.wrapping_add(8_i64)), l.v333);
            let _ = ((l.v276.wrapping_add(9_i64)), l.v369);
            return None;
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(if (_InterlockedDecrement64(&[l.v274]) == 0_i64) { 733 } else { 734 });
        }
        733 => {
            let _ = sub_19c0a50(&[(l.v294.wrapping_add(9_i64))]);
            return Some(734);
        }
        734 => {
            return Some(729);
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(737);
        }
        737 => {
            let _ = ((l.v107.wrapping_add(152_i64)), 1_i64);
            return Some(428);
        }
        738 => {
            return Some(739);
        }
        739 => {
            l.v116 = (l.v294.wrapping_add(1_i64));
            l.v117 = (l.v294.wrapping_add(6_i64));
            l.v118 = (l.v294.wrapping_add(7_i64));
            l.v119 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v119 as i64) != 0_i64) { 740 } else { 747 });
        }
        740 => {
            l.v277 = (l.v294.wrapping_add(7_i64));
            return Some(if ((l.v119 as i64) == 2_i64) { 741 } else { 743 });
        }
        741 => {
            let _ = sub_19cf7f0(&[l.v116, (l.v294.wrapping_add(6_i64)), l.v118]);
            return Some(444);
        }
        742 => {
            return Some(743);
        }
        743 => {
            let _ = sub_182f040(&[(__readfsqword(&[0_i64]).wrapping_sub(2240_i64)), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            l.v118 = l.v277;
            l.v116 = (l.v294.wrapping_add(1_i64));
            return Some(if (__readfsqword(&[4294965056_i64]) == 0_i64) { 744 } else { 746 });
        }
        744 => {
            return Some(749);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(772);
        }
        747 => {
            return Some(if (__readfsqword(&[4294965056_i64]) == 0_i64) { 748 } else { 771 });
        }
        748 => {
            return Some(749);
        }
        749 => {
            let _ = __writefsqword(&[4294965056_i64, -1_i64]);
            l.v120 = (1_i64 as u64);
            l.v121 = _InterlockedExchangeAdd64(&[l.v118, 1_i64]);
            return Some(if (l.v117 == 1_i64) { 750 } else { 754 });
        }
        750 => {
            l.v122 = l.v294;
            return Some(if (l.v121 < 0_i64) { 751 } else { 753 });
        }
        751 => {
            return Some(685);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(758);
        }
        754 => {
            l.v122 = l.v294;
            return Some(if (l.v121 < 0_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(685);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v120 = (0_i64 as u64);
            return Some(758);
        }
        758 => {
            l.v123 = (__readfsqword(&[4294965064_i64]) as u64);
            l.v124 = (__readfsqword(&[4294965072_i64]) as u64);
            let _ = __writefsqword(&[4294965064_i64, (l.v120 as i64)]);
            let _ = __writefsqword(&[4294965072_i64, l.v118]);
            let _ = __incfsqword(&[4294965056_i64]);
            l.v125 = (__readfsqword(&[4294965080_i64]) as u64);
            return Some(if ((l.v125 as i64) == -1_i64) { 759 } else { 760 });
        }
        759 => {
            let _ = sub_1724b0(&[0_i64, 51_i64, 0_i64]);
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0xb56bd0 | source=crates/kr-platform/src/lib.rs:153 | blocks=760..777
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b56bd0_part19(l: &mut LocalsB56BD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19cf7f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v126 = (((l.v125 as i64).wrapping_add(1_i64)) as u64);
            let _ = __writefsqword(&[4294965080_i64, (l.v126 as i64)]);
            let _ = (l.ptr, (l.v123 as i64));
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.v124 as i64));
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.v126 as i64));
            let _ = sub_19cf7f0(&[l.v116, (l.v122.wrapping_add(6_i64)), l.v118]);
            let _ = sub_19bf860(&[l.ptr]);
            return Some(if (l.ptr != 2_i64) { 761 } else { 769 });
        }
        761 => {
            return Some(if (l.ptr != 0_i64) { 762 } else { 765 });
        }
        762 => {
            l.v127 = (l.ptr.wrapping_add(2_i64));
            return Some(if (_InterlockedDecrement64(&[(l.ptr.wrapping_add(2_i64))]) == 0_i64) { 763 } else { 764 });
        }
        763 => {
            let _ = sub_19bfb10(&[l.v127]);
            return Some(764);
        }
        764 => {
            return Some(768);
        }
        765 => {
            l.v131 = (l.ptr.wrapping_add(2_i64));
            return Some(if (_InterlockedDecrement64(&[(l.ptr.wrapping_add(2_i64))]) == 0_i64) { 766 } else { 767 });
        }
        766 => {
            let _ = sub_19bf9c0(&[l.v131]);
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(444);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(773);
        }
        773 => {
            return Some(774);
        }
        774 => {
            let _ = sub_16c973(&[8_i64, (l.v330.wrapping_add(0_i64))]);
            return Some(if (l.v284 != 0_i64) { 775 } else { 776 });
        }
        775 => {
            let _ = free(&[(l.v284.wrapping_add(8_i64))]);
            return Some(776);
        }
        776 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb56bd0 | size=13363B | source=crates/kr-platform/src/lib.rs:153
// attributed_module=kr_platform | attr_crate=kr-platform | attr_source=crates/kr-platform/src/lib.rs:153 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b56bd0(mut a1: i64) {
    let mut l = LocalsB56BD0 {
        a1,
        i: 0_i64,
        j: 0_i64,
        memptr: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        th: 0_i64,
        v1: 0_u64,
        v10: 0_u32,
        v100: 0_i32,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i8,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_u8,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_u64,
        v125: 0_u64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: false,
        v142: 0_i64,
        v143: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_i64,
        v153: 0_i64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i8,
        v159: 0_i64,
        v16: 0_i8,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_i8,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_u64,
        v170: 0_i128,
        v171: 0_u64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i32,
        v179: 0_i32,
        v18: 0_i8,
        v180: 0_i8,
        v181: 0_i32,
        v182: 0_i32,
        v183: 0_i32,
        v184: 0_i32,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_u64,
        v188: 0_i64,
        v189: 0_u64,
        v19: 0_i8,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i32,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_u64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i128,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_u64,
        v21: 0_i64,
        v210: 0_i64,
        v211: false,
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
        v221: 0_i128,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_u8,
        v23: 0_i64,
        v230: 0_u64,
        v231: false,
        v232: 0_i8,
        v233: 0_i64,
        v234: 0_i8,
        v235: 0_i128,
        v236: 0_u8,
        v237: 0_u64,
        v238: false,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i8,
        v247: 0_u8,
        v248: 0_u8,
        v249: 0_u8,
        v25: 0_i32,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v255: 0_i64,
        v257: 0_i64,
        v258: 0_i128,
        v26: 0_i32,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v267: 0_i128,
        v269: 0_i64,
        v27: 0_i32,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i8,
        v273: 0_i8,
        v274: 0_i64,
        v275: 0_i8,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i32,
        v280: 0_i8,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i32,
        v290: 0_i64,
        v291: 0_i32,
        v292: 0_i128,
        v293: 0_u64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i32,
        v297: 0_i64,
        v298: 0_i32,
        v299: 0_i64,
        v3: 0_i64,
        v300: 0_i64,
        v301: 0_i32,
        v302: 0_i64,
        v303: 0_i8,
        v304: 0_i32,
        v305: 0_i64,
        v306: 0_i32,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i128,
        v31: 0_i32,
        v310: 0_i64,
        v311: 0_i64,
        v312: false,
        v313: 0_i64,
        v314: 0_i32,
        v315: 0_u64,
        v316: 0_i64,
        v317: 0_i32,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i8,
        v320: 0_i64,
        v321: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i128,
        v328: 0_u64,
        v329: 0_i8,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i128,
        v332: 0_i64,
        v333: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v339: 0_i64,
        v34: 0_u64,
        v340: 0_i32,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i32,
        v353: 0_i32,
        v354: 0_i64,
        v355: 0_u64,
        v356: 0_i64,
        v357: 0_u64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_u64,
        v363: 0_i64,
        v364: 0_u64,
        v365: 0_i64,
        v366: 0_i128,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u64,
        v370: 0_u64,
        v371: 0_i64,
        v372: 0_u64,
        v374: 0_i128,
        v375: 0_i128,
        v376: 0_i128,
        v377: 0_i128,
        v378: 0_i64,
        v379: 0_i128,
        v38: 0_u8,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i128,
        v383: 0_i128,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i128,
        v388: 0_i128,
        v389: 0_i128,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i128,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0_i128,
        v404: 0_i128,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_i128,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u32,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i32,
        v52: 0_u32,
        v53: 0_u32,
        v54: 0_i32,
        v55: 0_i32,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i32,
        v78: 0_u32,
        v79: 0_i64,
        v8: 0_i64,
        v80: false,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i32,
        v95: 0_i32,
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
            0 => sub_b56bd0_part0(&mut l, _pc),
            1 => sub_b56bd0_part1(&mut l, _pc),
            2 => sub_b56bd0_part2(&mut l, _pc),
            3 => sub_b56bd0_part3(&mut l, _pc),
            4 => sub_b56bd0_part4(&mut l, _pc),
            5 => sub_b56bd0_part5(&mut l, _pc),
            6 => sub_b56bd0_part6(&mut l, _pc),
            7 => sub_b56bd0_part7(&mut l, _pc),
            8 => sub_b56bd0_part8(&mut l, _pc),
            9 => sub_b56bd0_part9(&mut l, _pc),
            10 => sub_b56bd0_part10(&mut l, _pc),
            11 => sub_b56bd0_part11(&mut l, _pc),
            12 => sub_b56bd0_part12(&mut l, _pc),
            13 => sub_b56bd0_part13(&mut l, _pc),
            14 => sub_b56bd0_part14(&mut l, _pc),
            15 => sub_b56bd0_part15(&mut l, _pc),
            16 => sub_b56bd0_part16(&mut l, _pc),
            17 => sub_b56bd0_part17(&mut l, _pc),
            18 => sub_b56bd0_part18(&mut l, _pc),
            19 => sub_b56bd0_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
