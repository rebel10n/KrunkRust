// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/ks/lex.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1220 | chunks=31
#[allow(dead_code)]
struct LocalsE2F7E0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i32,
    a5: i64,
    ptr: i64,
    si128: i128,
    src: i64,
    v10: i64,
    v100: i32,
    v101: i8,
    v102: i64,
    v103: i64,
    v104: bool,
    v105: bool,
    v106: bool,
    v107: bool,
    v108: bool,
    v109: i32,
    v11: i8,
    v110: i32,
    v111: i32,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i32,
    v116: u64,
    v117: i32,
    v118: u32,
    v119: u32,
    v12: i64,
    v120: i32,
    v121: i64,
    v122: i64,
    v123: i32,
    v124: i32,
    v125: i32,
    v126: u32,
    v127: u32,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i32,
    v131: i64,
    v132: u32,
    v133: i32,
    v134: bool,
    v135: u64,
    v136: i32,
    v137: i32,
    v138: i32,
    v139: i32,
    v14: u32,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i8,
    v15: i32,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i32,
    v160: f64,
    v161: u64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: u64,
    v166: u64,
    v167: u64,
    v168: u64,
    v169: u64,
    v17: i32,
    v170: u8,
    v171: i64,
    v172: i64,
    v173: u8,
    v174: i8,
    v175: i64,
    v176: i32,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: u32,
    v180: i64,
    v181: i64,
    v182: i128,
    v183: i64,
    v184: i128,
    v185: i64,
    v186: u64,
    v187: u64,
    v188: i64,
    v189: i64,
    v19: i8,
    v190: i64,
    v191: i32,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v197: i128,
    v198: i128,
    v199: i64,
    v20: u64,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: u64,
    v21: u32,
    v210: i128,
    v211: i64,
    v212: i128,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i8,
    v22: i8,
    v220: i64,
    v221: i8,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i32,
    v227: i32,
    v228: i32,
    v229: u8,
    v23: i8,
    v230: i128,
    v231: i32,
    v232: i64,
    v233: i128,
    v234: i64,
    v235: i64,
    v236: i32,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i32,
    v240: i64,
    v241: i64,
    v242: f64,
    v243: i64,
    v244: i32,
    v245: i32,
    v246: i128,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i32,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: u32,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: u64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i8,
    v272: i64,
    v273: i128,
    v274: i128,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: u64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: u64,
    v289: i64,
    v29: u64,
    v290: i64,
    v291: i64,
    v292: i32,
    v293: i32,
    v294: i32,
    v295: u8,
    v296: i64,
    v297: i64,
    v298: i8,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: i64,
    v303: f64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: u64,
    v309: i64,
    v31: u64,
    v310: u64,
    v311: i32,
    v312: i128,
    v313: u8,
    v314: i128,
    v315: i64,
    v318: i128,
    v319: i64,
    v32: i32,
    v320: i64,
    v321: i64,
    v322: i128,
    v323: i64,
    v324: i64,
    v325: i128,
    v326: i8,
    v327: i64,
    v328: i128,
    v329: i128,
    v33: i64,
    v330: i64,
    v331: i32,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: u64,
    v338: i8,
    v339: i64,
    v34: i32,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i128,
    v345: i64,
    v346: i128,
    v347: i64,
    v348: i128,
    v349: i64,
    v35: u64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i32,
    v363: i32,
    v364: i8,
    v365: bool,
    v366: i8,
    v367: i8,
    v368: i128,
    v369: i64,
    v37: u64,
    v370: u64,
    v371: i64,
    v372: i64,
    v373: u64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v38: u32,
    v39: i32,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u32,
    v44: i32,
    v45: u32,
    v46: bool,
    v47: bool,
    v48: u32,
    v49: bool,
    v50: bool,
    v51: u32,
    v52: i32,
    v53: u32,
    v54: bool,
    v55: bool,
    v56: i32,
    v57: i64,
    v58: i128,
    v59: i32,
    v6: u64,
    v60: i8,
    v61: i32,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: u64,
    v67: i64,
    v68: i32,
    v69: u64,
    v7: i64,
    v70: bool,
    v71: u32,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i8,
    v79: u32,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i8,
    v83: u32,
    v84: u64,
    v85: u32,
    v86: i32,
    v87: u64,
    v88: i32,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i128,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i32,
    v96: i32,
    v97: i32,
    v98: i64,
    v99: i32,
}

// split-helper 1/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part0(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v271;
            // __m256i v317;
            l.v371 = l.a5;
            l.v330 = l.a1;
            let _ = sub_e33350(&[0_i64, l.a2, l.a3, 0_i64, 0_i64]);
            l.v6 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            let _ = sub_e33350(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = free(&[0_i64]);
            return Some(2);
        }
        2 => {
            l.v7 = l.v375;
            l.v8 = ((l.v375.wrapping_add(l.v376)) as u64);
            l.v9 = 0_i64;
            return Some(if (l.v376 != 0_i64) { 3 } else { 60 });
        }
        3 => {
            l.v10 = l.v375;
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 59 });
        }
        5 => {
            l.v12 = l.v10;
            l.v13 = l.v9;
            l.v14 = (l.v10 as u32);
            return Some(if (((l.v14 as i64) & 128_i64) != 0_i64) { 6 } else { 13 });
        }
        6 => {
            l.v15 = (((l.v14 as i64) & 31_i64) as i32);
            l.v16 = (((l.v10.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v14 as i64) <= 223_i64) { 7 } else { 8 });
        }
        7 => {
            l.v10 = (l.v10 as i64).wrapping_add(2_i64);
            l.v14 = (((l.v16 as i64) | ((l.v15 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(12);
        }
        8 => {
            l.v17 = ((((l.v16 as i64).wrapping_shl((6_i64 as u32))) | ((l.v10.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v14 as i64) < 240_i64) { 9 } else { 10 });
        }
        9 => {
            l.v10 = (l.v10 as i64).wrapping_add(3_i64);
            l.v14 = ((((l.v15 as i64).wrapping_shl((12_i64 as u32))) | (l.v17 as i64)) as u32);
            return Some(11);
        }
        10 => {
            l.v10 = (l.v10 as i64).wrapping_add(4_i64);
            l.v14 = (((((l.v14 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v17 as i64).wrapping_shl((6_i64 as u32))) | ((l.v12.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(14);
        }
        13 => {
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as i64;
            return Some(14);
        }
        14 => {
            l.v9 = (l.v13.wrapping_add((l.v10.wrapping_sub(l.v12))));
            return Some(if ((((l.v14 as i64).wrapping_sub(9_i64)) < 5_i64) || ((l.v14 as i64) == 32_i64)) { 15 } else { 17 });
        }
        15 => {
            return Some(55);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.v14 as i64) < 133_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(61);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v18 = (((l.v14 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v14 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 21 } else { 34 });
        }
        21 => {
            return Some(if ((l.v18 as i64) == 32_i64) { 22 } else { 27 });
        }
        22 => {
            l.v11 = (((0_i64.wrapping_add((l.v14 as i64))).wrapping_shr((1_i64 as u32))) as i8);
            return Some(if ((l.v14 as i64) == 65279_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(55);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(39);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.v18 as i64) == 48_i64) { 28 } else { 33 });
        }
        28 => {
            l.v11 = ((if ((l.v14 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v14 as i64) == 65279_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(55);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(39);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(51);
        }
        34 => {
            return Some(if ((l.v18 as i64) == 0_i64) { 35 } else { 44 });
        }
        35 => {
            l.v11 = ((0_i64.wrapping_add((l.v14 as i64))) as i8);
            return Some(if ((l.v14 as i64) == 65279_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(55);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if (((l.v11 as i64) & 1_i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part1(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(61);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(55);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v18 as i64) == 22_i64) { 45 } else { 50 });
        }
        45 => {
            l.v11 = ((if ((l.v14 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v14 as i64) == 65279_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(55);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v14 as i64) != 65279_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(61);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if (l.v10 == (l.v8 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(129);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(4);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v10 = l.v375;
            l.v13 = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if (l.v10 == (l.v8 as i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(127);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if true { 66 } else { 122 });
        }
        66 => {
            l.v20 = ((l.v8 as i64) as u64);
            l.v21 = (((l.v8 as i64).wrapping_sub(1_i64)) as u32);
            return Some(if (((l.v21 as i64) & 2147483648_i64) != 0_i64) { 67 } else { 77 });
        }
        67 => {
            l.v22 = (((l.v8 as i64).wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v22 as i64) >= -64_i64) { 68 } else { 69 });
        }
        68 => {
            l.v8 = ((l.v8 as i64).wrapping_sub(2_i64) as u64);
            l.v25 = (((l.v22 as i64) & 31_i64) as i32);
            return Some(73);
        }
        69 => {
            l.v23 = (((l.v8 as i64).wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v23 as i64) >= -64_i64) { 70 } else { 71 });
        }
        70 => {
            l.v8 = ((l.v8 as i64).wrapping_sub(3_i64) as u64);
            l.v24 = (((l.v23 as i64) & 15_i64) as i32);
            return Some(72);
        }
        71 => {
            l.v8 = ((l.v8 as i64).wrapping_sub(4_i64) as u64);
            l.v6 = (((((l.v20 as i64).wrapping_sub(4_i64)) & 7_i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v24 = (((l.v6 as i64) | ((l.v23 as i64) & 63_i64)) as i32);
            return Some(72);
        }
        72 => {
            l.v25 = ((((l.v24 as i64).wrapping_shl((6_i64 as u32))) | ((l.v22 as i64) & 63_i64)) as i32);
            return Some(73);
        }
        73 => {
            l.v21 = ((((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v21 as i64) & 63_i64)) as u32);
            return Some(if (((l.v21 as i64).wrapping_sub(9_i64)) < 5_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(118);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(81);
        }
        77 => {
            l.v8 = (l.v8 as i64).wrapping_sub(1_i64) as u64;
            return Some(if (((l.v21 as i64).wrapping_sub(9_i64)) < 5_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(118);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part2(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if ((l.v21 as i64) == 32_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(118);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.v21 as i64) < 133_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(126);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v26 = (((l.v21 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v21 as i64).wrapping_shr((8_i64 as u32))) <= 31_i64) { 88 } else { 102 });
        }
        88 => {
            return Some(if ((l.v26 as i64) != 0_i64) { 89 } else { 96 });
        }
        89 => {
            return Some(if ((l.v26 as i64) != 22_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(122);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v19 = ((if ((l.v21 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v21 as i64) == 65279_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(118);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(100);
        }
        96 => {
            l.v19 = ((0_i64.wrapping_add((l.v21 as i64))) as i8);
            return Some(if ((l.v21 as i64) == 65279_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(118);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(113);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if ((l.v26 as i64) == 32_i64) { 103 } else { 108 });
        }
        103 => {
            l.v19 = (((0_i64.wrapping_add((l.v21 as i64))).wrapping_shr((1_i64 as u32))) as i8);
            return Some(if ((l.v21 as i64) == 65279_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(118);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(113);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if ((l.v26 as i64) != 48_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(122);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v19 = ((if ((l.v21 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v21 as i64) != 65279_i64) { 112 } else { 117 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if (((l.v19 as i64) & 1_i64) == 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(126);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(if (l.v10 == (l.v8 as i64)) { 119 } else { 121 });
        }
        119 => {
            return Some(127);
        }
        _ => None,
    }
}

// split-helper 4/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part3(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(65);
        }
        122 => {
            return Some(if ((l.v21 as i64) == 65279_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(118);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v9 = ((l.v20 as i64).wrapping_add((l.v9.wrapping_sub(l.v10))));
            return Some(127);
        }
        127 => {
            l.v27 = (l.v9.wrapping_sub(l.v13));
            return Some(if (l.v9 == l.v13) { 128 } else { 131 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v331 = ((l.a4 as i64) as i32);
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v321 = (((((l.v321 as i64) >> 32) << 32) | ((l.v13 as u32) as i64)));
            l.v28 = 0_i64;
            l.v29 = (0_i64 as u64);
            return Some(212);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v214 = (l.v13.wrapping_add(l.v375));
            l.v215 = (l.v13.wrapping_add(1_i64));
            return Some(if (l.v9 == l.v215) { 132 } else { 134 });
        }
        132 => {
            l.v216 = 0_i64;
            l.v8 = (0_i64 as u64);
            return Some(161);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v217 = (l.v215.wrapping_add(l.v375));
            l.v216 = 0_i64;
            l.v8 = (0_i64 as u64);
            return Some(135);
        }
        135 => {
            return Some(if (2_i64 != 0_i64) { 136 } else { 159 });
        }
        136 => {
            l.v219 = ((l.v217.wrapping_add((l.v216.wrapping_sub(1_i64)))) as i8);
            l.v218 = 1_i64;
            l.v220 = 1_i64;
            return Some(if ((l.v219 as i64) < 0_i64) { 137 } else { 147 });
        }
        137 => {
            return Some(if ((l.v219 as i64) >= 192_i64) { 138 } else { 142 });
        }
        138 => {
            l.v220 = (2_i64.wrapping_sub((if ((l.v219 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            l.v221 = ((l.v217.wrapping_add(l.v216)) as i8);
            return Some(if ((l.v221 as i64) < 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(149);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(146);
        }
        142 => {
            l.v220 = 0_i64;
            l.v221 = ((l.v217.wrapping_add(l.v216)) as i8);
            return Some(if ((l.v221 as i64) < 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(149);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(154);
        }
        147 => {
            l.v221 = ((l.v217.wrapping_add(l.v216)) as i8);
            return Some(if ((l.v221 as i64) < 0_i64) { 148 } else { 153 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if ((l.v221 as i64) >= 192_i64) { 150 } else { 151 });
        }
        150 => {
            l.v218 = (2_i64.wrapping_sub((if ((l.v221 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(152);
        }
        151 => {
            l.v218 = 0_i64;
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v8 = ((l.v8 as i64).wrapping_add((l.v218.wrapping_add(l.v220))) as u64);
            l.v216 = (l.v216 as i64).wrapping_add(2_i64);
            return Some(if ((l.v27 & -2_i64) != l.v216) { 155 } else { 157 });
        }
        155 => {
            return Some(135);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(159);
        }
        158 => {
            return Some(135);
        }
        159 => {
            return Some(if ((l.v27 & 1_i64) != 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part4(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_e3d900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v27 = (l.v214.wrapping_add(l.v216));
            l.v222 = 1_i64;
            return Some(if (l.v27 < 0_i64) { 162 } else { 166 });
        }
        162 => {
            return Some(if (l.v27 >= 192_i64) { 163 } else { 164 });
        }
        163 => {
            l.v222 = (2_i64.wrapping_sub((if (l.v27 < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(165);
        }
        164 => {
            l.v222 = 0_i64;
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v8 = ((l.v8 as i64).wrapping_add(l.v222) as u64);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v8 as i64) > 0_i64) { 168 } else { 176 });
        }
        168 => {
            l.v224 = malloc(&[0_i64]);
            return Some(if (l.v224 != 0_i64) { 169 } else { 171 });
        }
        169 => {
            let _ = (l.v224, _mm_loadu_si128(&[0_i64]));
            let _ = ((l.v224.wrapping_add(13_i64)), 7306934683183378287_i64);
            l.v225 = l.v330;
            let _ = ((l.v330.wrapping_add(1_i64)), 21_i64);
            let _ = ((l.v225.wrapping_add(2_i64)), l.v224);
            let _ = ((l.v225.wrapping_add(3_i64)), 21_i64);
            let _ = ((l.v225.wrapping_add(4_i64)), 0_i64);
            let _ = (l.v225, -1_i64);
            return Some(1217);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(172);
        }
        172 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(173);
        }
        173 => {
            let _ = sub_e3d900(&[0_i64, 0_i64]);
            return Some(174);
        }
        174 => {
            l.v275 = l.v304;
            l.v282 = l.v320;
            return Some(1206);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v7 = (l.v375.wrapping_add(l.v9));
            l.v226 = (l.v214 as i32);
            return Some(if (((l.v226 as i64) & 128_i64) != 0_i64) { 177 } else { 184 });
        }
        177 => {
            l.v227 = (((l.v226 as i64) & 31_i64) as i32);
            l.v8 = (((l.v214.wrapping_add(1_i64)) & 63_i64) as u64);
            return Some(if ((l.v226 as i64) <= 223_i64) { 178 } else { 179 });
        }
        178 => {
            l.v214 = (l.v214 as i64).wrapping_add(2_i64);
            l.v226 = (((l.v8 as i64) | ((l.v227 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(183);
        }
        179 => {
            l.v8 = (((l.v8 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v228 = (((l.v8 as i64) | ((l.v214.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v226 as i64) < 240_i64) { 180 } else { 181 });
        }
        180 => {
            l.v214 = (l.v214 as i64).wrapping_add(3_i64);
            l.v226 = ((((l.v227 as i64).wrapping_shl((12_i64 as u32))) | (l.v228 as i64)) as i32);
            return Some(182);
        }
        181 => {
            l.v229 = ((l.v214.wrapping_add(3_i64)) as u8);
            l.v214 = (l.v214 as i64).wrapping_add(4_i64);
            l.v226 = (((((l.v227 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v228 as i64).wrapping_shl((6_i64 as u32))) | ((l.v229 as i64) & 63_i64))) as i32);
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(185);
        }
        184 => {
            l.v214 = (l.v214 as i64).wrapping_add(1_i64) as i64;
            return Some(185);
        }
        185 => {
            l.v287 = ((l.v7.wrapping_sub(l.v214)) & 3_i64);
            l.v288 = ((((l.v7.wrapping_sub(l.v214)).wrapping_shr((2_i64 as u32))).wrapping_sub(((if (l.v287 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))) as u64);
            l.v289 = 3_i64;
            return Some(if ((l.v288 as i64) >= 4_i64) { 186 } else { 187 });
        }
        186 => {
            l.v289 = (((l.v7.wrapping_sub(l.v214)).wrapping_shr((2_i64 as u32))).wrapping_sub(((if (l.v287 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(187);
        }
        187 => {
            l.v6 = (((4_i64.wrapping_mul(l.v289)).wrapping_add(4_i64)) as u64);
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | ((-2_i64 as u32) as i64)));
            return Some(if (((l.v288 as i64) > 4611686018427387902_i64) || ((l.v6 as i64) > 9223372036854775804_i64)) { 188 } else { 189 });
        }
        188 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(189);
        }
        189 => {
            return Some(if ((4_i64.wrapping_mul(l.v289)) == -4_i64) { 190 } else { 191 });
        }
        190 => {
            l.v28 = 0_i64;
            l.v291 = 0_i64;
            return Some(195);
        }
        191 => {
            l.v290 = malloc(&[((0_i64.wrapping_mul(l.v289)).wrapping_add(4_i64))]);
            return Some(if (l.v290 == 0_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(172);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v28 = l.v290;
            l.v291 = (l.v289.wrapping_add(1_i64));
            return Some(195);
        }
        195 => {
            l.v331 = ((l.a4 as i64) as i32);
            let _ = (l.v28, (l.v226 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v291);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v28);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), 1_i64);
            l.v29 = (1_i64 as u64);
            return Some(if (l.v214 == l.v7) { 196 } else { 197 });
        }
        196 => {
            l.v321 = (((((l.v321 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(211);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v292 = (l.v214 as i32);
            return Some(if (((l.v292 as i64) & 128_i64) == 0_i64) { 199 } else { 200 });
        }
        199 => {
            l.v214 = (l.v214 as i64).wrapping_add(1_i64) as i64;
            return Some(207);
        }
        _ => None,
    }
}

// split-helper 6/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part5(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v293 = (((l.v292 as i64) & 31_i64) as i32);
            l.v8 = (((l.v214.wrapping_add(1_i64)) & 63_i64) as u64);
            return Some(if ((l.v292 as i64) <= 223_i64) { 201 } else { 202 });
        }
        201 => {
            l.v214 = (l.v214 as i64).wrapping_add(2_i64);
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | ((((l.v8 as i64) | ((l.v293 as i64).wrapping_shl((6_i64 as u32)))) as u32) as i64)));
            l.v292 = (l.v290 as i32);
            return Some(206);
        }
        202 => {
            l.v8 = (((l.v8 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v294 = (((l.v8 as i64) | ((l.v214.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v292 as i64) < 240_i64) { 203 } else { 204 });
        }
        203 => {
            l.v214 = (l.v214 as i64).wrapping_add(3_i64);
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | ((((l.v293 as i64).wrapping_shl((12_i64 as u32))) as u32) as i64)));
            l.v292 = ((l.v290 | (l.v294 as i64)) as i32);
            return Some(205);
        }
        204 => {
            l.v295 = ((l.v214.wrapping_add(3_i64)) as u8);
            l.v214 = (l.v214 as i64).wrapping_add(4_i64);
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | (((((l.v293 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) as u32) as i64)));
            l.v292 = ((l.v290 | (((l.v294 as i64).wrapping_shl((6_i64 as u32))) | ((l.v295 as i64) & 63_i64))) as i32);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if ((l.v29 as i64) == ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64))) { 208 } else { 209 });
        }
        208 => {
            l.v290 = sub_1c1e70(&[0_i64, 0_i64, ({ let _ = ((({ let _ = (0_i64, [((l.v7.wrapping_sub(l.v214)).wrapping_shr((2_i64 as u32)))]); 0_i64 }).wrapping_sub(((if (((l.v7.wrapping_sub(l.v214)) & 3_i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))).wrapping_add(1_i64)); ({ let _ = 0_i64; 0_i64 }) })]);
            l.v28 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(209);
        }
        209 => {
            let _ = ((l.v28.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v292 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v29 as i64));
            return Some(if (l.v214 != l.v7) { 198 } else { 210 });
        }
        210 => {
            l.v28 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v290 = (((((l.v290 as i64) >> 8) << 8) | (((if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v321 = (((((l.v321 as i64) >> 32) << 32) | ((l.v290 as u32) as i64)));
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = (((l.v318 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v318 as i64).wrapping_add(1_i64)), 8_i64);
            l.v319 = 0_i64;
            let _ = (((l.v322 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v322 as i64).wrapping_add(1_i64)), 8_i64);
            l.v323 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v305 = l.v28;
            return Some(if ((l.v29 as i64) == 0_i64) { 213 } else { 220 });
        }
        213 => {
            l.v33 = (((((l.v33 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v32 = (1_i64 as i32);
            l.v144 = 0_i64;
            return Some(214);
        }
        214 => {
            let _ = sub_1c25c0(&[0_i64]);
            l.v28 = l.v305;
            l.v143 = ((l.v318 as i64).wrapping_add(0_i64));
            return Some(215);
        }
        215 => {
            l.v145 = ((l.v318 as i64).wrapping_add(1_i64));
            l.v146 = (5_i64.wrapping_mul(l.v144));
            let _ = ((((l.v318 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v146)))), 62_i64);
            let _ = ((l.v145.wrapping_add(((2_i64.wrapping_mul(l.v146)).wrapping_add(8_i64)))), (l.v32 as i64));
            let _ = ((l.v145.wrapping_add(((2_i64.wrapping_mul(l.v146)).wrapping_add(9_i64)))), l.v33);
            l.v147 = (l.v144.wrapping_add(1_i64));
            l.v148 = ((l.v322 as i64).wrapping_add(0_i64));
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), ((l.v322 as i64).wrapping_add(2_i64)));
            l.v33 = ((l.v322 as i64).wrapping_add(3_i64));
            l.v335 = l.v323;
            l.v304 = (0_i64.wrapping_add(1_i64));
            l.v334 = (0_i64.wrapping_add(0_i64));
            l.v320 = (0_i64.wrapping_add(2_i64));
            l.v315 = ((l.v322 as i64).wrapping_add(0_i64));
            return Some(if (l.v321 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(900);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(901);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v30 = 0_i64;
            l.v31 = (0_i64 as u64);
            l.v32 = (1_i64 as i32);
            l.v33 = 0_i64;
            return Some(221);
        }
        221 => {
            l.v36 = (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64)))));
            let _ = ((((l.v372.wrapping_add(0_i64)) as u32) as i64), l.v36);
            return Some(if (l.v36 == 35_i64) { 222 } else { 239 });
        }
        222 => {
            l.v37 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v31 as i64) < (l.v29 as i64)) { 223 } else { 238 });
        }
        223 => {
            l.v38 = ((l.v33.wrapping_add(((l.v29 as i64).wrapping_sub((l.v31 as i64))))) as u32);
            l.v35 = ((l.v31 as i64) as u64);
            return Some(224);
        }
        224 => {
            return Some(if true { 225 } else { 232 });
        }
        225 => {
            l.v39 = ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) as i32);
            return Some(if (((l.v39 as i64) == 10_i64) || ((l.v39 as i64) == 13_i64)) { 226 } else { 228 });
        }
        226 => {
            return Some(232);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v33 = (l.v33.wrapping_add(1_i64));
            return Some(if ((l.v29 as i64) == 0_i64) { 229 } else { 231 });
        }
        229 => {
            l.v33 = (l.v38 as i64);
            l.v35 = ((l.v29 as i64) as u64);
            return Some(232);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(224);
        }
        232 => {
            return Some(if (((l.v35 as i64) > (l.v31 as i64)) && ((l.v35 as i64) <= (l.v29 as i64))) { 233 } else { 237 });
        }
        233 => {
            let _ = sub_e33760(&[0_i64, (0_i64.wrapping_add((4_i64.wrapping_mul((l.v37 as i64))))), (0_i64.wrapping_add((4_i64.wrapping_mul((l.v35 as i64)))))]);
            l.v40 = l.v323;
            return Some(if (l.v323 == ((l.v322 as i64).wrapping_add(0_i64))) { 234 } else { 235 });
        }
        234 => {
            let _ = sub_1c2030(&[0_i64]);
            return Some(235);
        }
        235 => {
            l.v41 = ((l.v322 as i64).wrapping_add(1_i64));
            l.v36 = (32_i64.wrapping_mul(l.v40));
            l.v8 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            let _ = ((((l.v322 as i64).wrapping_add(1_i64)).wrapping_add((l.v36.wrapping_add(16_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v41.wrapping_add(l.v36)), _mm_loadu_si128(&[l.ptr]));
            let _ = ((l.v41.wrapping_add((l.v36.wrapping_add(24_i64)))), (l.v32 as i64));
            l.v323 = (l.v40.wrapping_add(1_i64));
            l.v28 = l.v305;
            l.v30 = 0_i64;
            return Some(718);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v31 = ((l.v35 as i64) as u64);
            return Some(238);
        }
        238 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(239);
        }
        239 => {
            return Some(if (((l.v36 & 4294967291_i64) == 9_i64) || ((l.v36 == 10_i64) || (l.v36 == 32_i64))) { 240 } else { 244 });
        }
        _ => None,
    }
}

// split-helper 7/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part6(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v33 = (l.v33.wrapping_add(1_i64));
            l.v34 = (0_i64 as i32);
            return Some(if (l.v36 == 10_i64) { 241 } else { 242 });
        }
        241 => {
            l.v33 = 0_i64;
            return Some(242);
        }
        242 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | (((if (l.v36 == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v32 = ((l.v32 as i64).wrapping_add((l.v34 as i64)) as i32);
            l.v35 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            return Some(718);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v42 = (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64)))));
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), (l.v32 as i64));
            return Some(if (((l.v36.wrapping_sub(97_i64)) < 26_i64) || (((l.v36.wrapping_sub(65_i64)) < 26_i64) || (l.v36 == 95_i64))) { 245 } else { 404 });
        }
        245 => {
            l.v43 = (l.v33 as u32);
            l.v35 = ((l.v31 as i64) as u64);
            return Some(if ((l.v31 as i64) < (l.v29 as i64)) { 246 } else { 262 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(if true { 248 } else { 261 });
        }
        248 => {
            l.v45 = ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) as u32);
            l.v46 = ((if (((l.v45 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v45 as i64) >= 65_i64) { 249 } else { 250 });
        }
        249 => {
            l.v46 = ((if ((l.v45 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(250);
        }
        250 => {
            l.v47 = ((if ((l.v45 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v45 as i64) < 97_i64) { 251 } else { 252 });
        }
        251 => {
            l.v47 = ((l.v46 as i64) != 0_i64);
            return Some(252);
        }
        252 => {
            return Some(if (((l.v45 as i64) != 95_i64) && (!((l.v47 as i64) != 0_i64))) { 253 } else { 255 });
        }
        253 => {
            return Some(261);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v43 = (l.v43 as i64).wrapping_add(1_i64) as u32;
            l.v44 = (0_i64 as i32);
            return Some(if ((l.v45 as i64) == 10_i64) { 256 } else { 257 });
        }
        256 => {
            l.v43 = (0_i64 as u32);
            return Some(257);
        }
        257 => {
            l.v44 = ((((((l.v44 as i64) >> 8) << 8) | (((if ((l.v45 as i64) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v32 = ((l.v32 as i64).wrapping_add((l.v44 as i64)) as i32);
            return Some(if ((l.v29 as i64) == 0_i64) { 258 } else { 260 });
        }
        258 => {
            l.v35 = ((l.v29 as i64) as u64);
            return Some(261);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(247);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if (((l.v35 as i64) < (l.v31 as i64)) || ((l.v35 as i64) > (l.v29 as i64))) { 263 } else { 264 });
        }
        263 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(264);
        }
        264 => {
            let _ = sub_e33760(&[0_i64, 0_i64, (0_i64.wrapping_add((4_i64.wrapping_mul((l.v35 as i64)))))]);
            l.v58 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as i128);
            l.v59 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)).wrapping_sub(2_i64)) as i32);
            let _ = (((l.v314 as i64).wrapping_add(0_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.src.wrapping_add(0_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            return Some(match ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) {
                2_i64 => 266, /* unrecovered variant at 0xe2f7e0 */
                3_i64 => 280, /* unrecovered variant at 0xe2f7e0 */
                4_i64 => 297, /* unrecovered variant at 0xe2f7e0 */
                5_i64 => 318, /* unrecovered variant at 0xe2f7e0 */
                6_i64 => 341, /* unrecovered variant at 0xe2f7e0 */
                7_i64 => 370, /* unrecovered variant at 0xe2f7e0 */
                8_i64 => 378, /* unrecovered variant at 0xe2f7e0 */
                _ => 401, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) == 26217_i64) { 267 } else { 271 });
        }
        267 => {
            l.v60 = (47_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)).wrapping_sub(2_i64)) as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(399);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(278);
        }
        271 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) != 28265_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(396);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v60 = (50_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)).wrapping_sub(2_i64)) as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(399);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(352);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part7(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v94 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) == 0_i64) { 281 } else { 283 });
        }
        281 => {
            l.v60 = (49_i64 as i8);
            return Some(364);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 284 } else { 286 });
        }
        284 => {
            l.v60 = (53_i64 as i8);
            return Some(364);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 287 } else { 289 });
        }
        287 => {
            l.v60 = (54_i64 as i8);
            return Some(364);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v97 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v97 as i64) != 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(396);
        }
        291 => {
            return Some(292);
        }
        292 => {
            let _ = ((l.v58 as i64), l.v94);
            l.v60 = (55_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(352);
        }
        294 => {
            return Some(295);
        }
        295 => {
            return Some(399);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(match ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) {
                1702195828_i64 => 299, /* unrecovered variant at 0xe2f7e0 */
                1702063205_i64 => 304, /* unrecovered variant at 0xe2f7e0 */
                1819242338_i64 => 309, /* unrecovered variant at 0xe2f7e0 */
                _ => 314, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v60 = (41_i64 as i8);
            l.v59 = ((((((l.v59 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((l.v59 as i64) as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(399);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(316);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v60 = (48_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)).wrapping_sub(2_i64)) as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(399);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(316);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v60 = (52_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)).wrapping_sub(2_i64)) as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(399);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(316);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(396);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(352);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v94 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) == 0_i64) { 319 } else { 321 });
        }
        319 => {
            l.v60 = (19_i64 as i8);
            return Some(364);
        }
        _ => None,
    }
}

// split-helper 9/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part8(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 322 } else { 324 });
        }
        322 => {
            l.v60 = (20_i64 as i8);
            return Some(364);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 325 } else { 327 });
        }
        325 => {
            l.v60 = (41_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(365);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 328 } else { 330 });
        }
        328 => {
            l.v60 = (44_i64 as i8);
            return Some(364);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 331 } else { 333 });
        }
        331 => {
            l.v60 = (51_i64 as i8);
            return Some(364);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v96 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v96 as i64) != 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(396);
        }
        335 => {
            return Some(336);
        }
        336 => {
            let _ = ((l.v58 as i64), l.v94);
            l.v60 = (56_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(352);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(399);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v94 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) != 0_i64) { 342 } else { 362 });
        }
        342 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 343 } else { 360 });
        }
        343 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 344 } else { 358 });
        }
        344 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 345 } else { 357 });
        }
        345 => {
            l.v95 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v95 as i64) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(396);
        }
        347 => {
            return Some(348);
        }
        348 => {
            let _ = ((l.v58 as i64), l.v94);
            l.v60 = (60_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(399);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v58 = ((((((l.v58 as i64) >> 32) << 32) | ((l.v304 as u32) as i64))) as i128);
            return Some(353);
        }
        353 => {
            l.v102 = l.v319;
            l.v28 = l.v305;
            l.v30 = 0_i64;
            return Some(if (l.v319 == ((l.v318 as i64).wrapping_add(0_i64))) { 354 } else { 355 });
        }
        354 => {
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | (((l.v58 as i64) as u32) as i64)));
            l.v315 = (((((l.v315 as i64) >> 8) << 8) | (((l.v60 as i64) as u8) as i64)));
            l.v320 = l.v57;
            let _ = sub_1c25c0(&[0_i64]);
            l.v57 = l.v320;
            l.v58 = ((((((l.v58 as i64) >> 8) << 8) | ((l.v304 as u8) as i64))) as i128);
            l.v60 = (l.v315 as i8);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            l.v30 = 0_i64;
            l.v28 = l.v305;
            return Some(355);
        }
        355 => {
            l.v103 = ((l.v318 as i64).wrapping_add(1_i64));
            l.v36 = (5_i64.wrapping_mul(l.v102));
            let _ = ((((l.v318 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v36)))), (l.v60 as i64));
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(1_i64)))), (l.v58 as i64));
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(8_i64)))), l.v57);
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(16_i64)))), (l.src.wrapping_add(0_i64)));
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(24_i64)))), ((l.v58 as i64).wrapping_add(1_i64)));
            l.v8 = (((l.v312 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(32_i64)))), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(36_i64)))), l.v33);
            l.v319 = (l.v102.wrapping_add(1_i64));
            l.v33 = (l.v43 as i64);
            return Some(718);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v60 = (59_i64 as i8);
            return Some(359);
        }
        358 => {
            l.v60 = (58_i64 as i8);
            return Some(359);
        }
        359 => {
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 10/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part9(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v60 = (57_i64 as i8);
            return Some(361);
        }
        361 => {
            return Some(363);
        }
        362 => {
            l.v60 = (46_i64 as i8);
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(365);
        }
        365 => {
            let _ = ((l.v58 as i64), l.v94);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 366 } else { 368 });
        }
        366 => {
            return Some(352);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(399);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v98 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v99 = (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) as i32);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v99 as i64) != 0_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(396);
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = ((l.v58 as i64), l.v98);
            l.v60 = (18_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(352);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(399);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(match ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) {
                7372225964189574508_i64 => 380, /* unrecovered variant at 0xe2f7e0 */
                8751743590506721134_i64 => 385, /* unrecovered variant at 0xe2f7e0 */
                7310870969309884259_i64 => 390, /* unrecovered variant at 0xe2f7e0 */
                _ => 395, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v60 = (16_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((1735288172_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(352);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(398);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v60 = (17_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((1165258606_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(352);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(398);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v60 = (45_i64 as i8);
            l.v304 = (((((l.v304 as i64) >> 32) << 32) | ((1953394531_i64 as u32) as i64)));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(352);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(398);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v60 = (61_i64 as i8);
            l.v57 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(353);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v101 = ((l.v60 as i64) as i8);
            let _ = free(&[0_i64]);
            l.v60 = ((l.v101 as i64) as i8);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v314 as i64).wrapping_add(0_i64)));
            return Some(352);
        }
        _ => None,
    }
}

// split-helper 11/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part10(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(396);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if ((l.v36.wrapping_sub(48_i64)) < 10_i64) { 405 } else { 510 });
        }
        405 => {
            return Some(if (l.v36 == 48_i64) { 406 } else { 430 });
        }
        406 => {
            l.v35 = (((l.v31 as i64).wrapping_add(2_i64)) as u64);
            return Some(if ((((l.v31 as i64).wrapping_add(2_i64)) < (l.v29 as i64)) && (((l.v42.wrapping_add(1_i64)) | 32_i64) == 120_i64)) { 407 } else { 429 });
        }
        407 => {
            l.v48 = ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(8_i64)))) as u32);
            l.v49 = ((if (((l.v48 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v48 as i64) >= 65_i64) { 408 } else { 409 });
        }
        408 => {
            l.v49 = ((if ((l.v48 as i64) < 71_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(409);
        }
        409 => {
            l.v50 = ((if ((l.v48 as i64) < 103_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v48 as i64) < 97_i64) { 410 } else { 411 });
        }
        410 => {
            l.v50 = ((l.v49 as i64) != 0_i64);
            return Some(411);
        }
        411 => {
            return Some(if ((l.v50 as i64) != 0_i64) { 412 } else { 428 });
        }
        412 => {
            l.v51 = ((l.v33.wrapping_add(2_i64)) as u32);
            l.v52 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(413);
        }
        413 => {
            return Some(if true { 414 } else { 427 });
        }
        414 => {
            l.v53 = ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) as u32);
            l.v54 = ((if (((l.v53 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v53 as i64) >= 65_i64) { 415 } else { 416 });
        }
        415 => {
            l.v54 = ((if ((l.v53 as i64) < 71_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(416);
        }
        416 => {
            l.v55 = ((if ((l.v53 as i64) < 103_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v53 as i64) < 97_i64) { 417 } else { 418 });
        }
        417 => {
            l.v55 = ((l.v54 as i64) != 0_i64);
            return Some(418);
        }
        418 => {
            return Some(if (!((l.v55 as i64) != 0_i64)) { 419 } else { 421 });
        }
        419 => {
            return Some(495);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as u32;
            l.v56 = (0_i64 as i32);
            return Some(if ((l.v53 as i64) == 10_i64) { 422 } else { 423 });
        }
        422 => {
            l.v51 = (0_i64 as u32);
            return Some(423);
        }
        423 => {
            l.v56 = ((((((l.v56 as i64) >> 8) << 8) | (((if ((l.v53 as i64) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v52 = ((l.v52 as i64).wrapping_add((l.v56 as i64)) as i32);
            return Some(if ((l.v29 as i64) == 0_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(494);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(413);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v51 = (l.v33 as u32);
            l.v35 = ((l.v31 as i64) as u64);
            return Some(if ((l.v31 as i64) >= (l.v29 as i64)) { 431 } else { 433 });
        }
        431 => {
            return Some(440);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v51 = ((l.v33.wrapping_add(((l.v29 as i64).wrapping_sub((l.v31 as i64))))) as u32);
            l.v84 = ((l.v31 as i64) as u64);
            l.v85 = (l.v33 as u32);
            return Some(434);
        }
        434 => {
            return Some(if true { 435 } else { 482 });
        }
        435 => {
            l.v86 = ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v84 as i64))))) as i32);
            return Some(if (((l.v86 as i64).wrapping_sub(48_i64)) >= 10_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(482);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v85 = (l.v85 as i64).wrapping_add(1_i64) as u32;
            return Some(if ((l.v29 as i64) == 0_i64) { 439 } else { 481 });
        }
        439 => {
            l.v35 = ((l.v29 as i64) as u64);
            l.v42 = (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64)))));
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part11(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(if (((l.v35 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 441 } else { 479 });
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(if (((l.v35 as i64) >= (l.v29 as i64)) || (((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) | 32_i64) != 101_i64)) { 443 } else { 445 });
        }
        443 => {
            return Some(476);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v87 = (((l.v35 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v35 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 446 } else { 449 });
        }
        446 => {
            l.v88 = ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v35 as i64))).wrapping_add(4_i64)))) as i32);
            return Some(if (((l.v88 as i64) == 45_i64) || ((l.v88 as i64) == 43_i64)) { 447 } else { 448 });
        }
        447 => {
            l.v87 = (((l.v35 as i64).wrapping_add(2_i64)) as u64);
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(if (((l.v87 as i64) < (l.v29 as i64)) && (((l.v28.wrapping_add((4_i64.wrapping_mul((l.v87 as i64))))).wrapping_sub(48_i64)) <= 9_i64)) { 450 } else { 475 });
        }
        450 => {
            return Some(if ((l.v87 as i64) <= (l.v35 as i64)) { 451 } else { 452 });
        }
        451 => {
            l.v52 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(466);
        }
        452 => {
            l.v89 = (((l.v35 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v87 as i64).wrapping_sub((l.v35 as i64))) & 1_i64) != 0_i64) { 453 } else { 456 });
        }
        453 => {
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as u32;
            return Some(if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) == 10_i64) { 454 } else { 455 });
        }
        454 => {
            l.v51 = (0_i64 as u32);
            return Some(455);
        }
        455 => {
            l.v52 = ((((l.v312 as i64).wrapping_add(0_i64)).wrapping_add((if ((l.v28.wrapping_add((4_i64.wrapping_mul(0_i64)))) == 10_i64) { 1_i64 } else { 0_i64 }))) as i32);
            return Some(457);
        }
        456 => {
            l.v52 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(457);
        }
        457 => {
            return Some(if ((l.v87 as i64) != (l.v89 as i64)) { 458 } else { 465 });
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v51 = ((l.v51 as i64).wrapping_add(2_i64) as u32);
            l.v123 = (0_i64 as i32);
            return Some(if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) == 10_i64) { 460 } else { 461 });
        }
        460 => {
            l.v51 = (1_i64 as u32);
            return Some(461);
        }
        461 => {
            l.v123 = ((((((l.v123 as i64) >> 8) << 8) | (((if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v124 = (((l.v123 as i64).wrapping_add((l.v52 as i64))) as i32);
            l.v125 = (0_i64 as i32);
            return Some(if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v35 as i64))).wrapping_add(4_i64)))) == 10_i64) { 462 } else { 463 });
        }
        462 => {
            l.v51 = (0_i64 as u32);
            return Some(463);
        }
        463 => {
            l.v125 = ((((((l.v125 as i64) >> 8) << 8) | (((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v35 as i64))).wrapping_add(4_i64)))) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v52 = (((l.v124 as i64).wrapping_add((l.v125 as i64))) as i32);
            l.v35 = ((l.v35 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((l.v87 as i64) != (l.v35 as i64)) { 459 } else { 464 });
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v35 = ((l.v87 as i64) as u64);
            return Some(466);
        }
        466 => {
            return Some(if ((l.v35 as i64) < (l.v29 as i64)) { 467 } else { 474 });
        }
        467 => {
            l.v126 = (((l.v51 as i64).wrapping_add(((l.v29 as i64).wrapping_sub((l.v35 as i64))))) as u32);
            return Some(468);
        }
        468 => {
            return Some(if (((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))).wrapping_sub(48_i64)) <= 9_i64) { 469 } else { 473 });
        }
        469 => {
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as u32;
            return Some(if ((l.v29 as i64) == 0_i64) { 470 } else { 472 });
        }
        470 => {
            l.v51 = ((l.v126 as i64) as u32);
            return Some(494);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(468);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(477);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v52 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(477);
        }
        477 => {
            return Some(495);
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

// split-helper 13/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part12(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(481);
        }
        481 => {
            return Some(434);
        }
        482 => {
            l.v35 = (((l.v84 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v84 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 483 } else { 485 });
        }
        483 => {
            l.v51 = ((l.v85 as i64) as u32);
            l.v35 = ((l.v84 as i64) as u64);
            l.v42 = (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64)))));
            return Some(442);
        }
        484 => {
            return Some(485);
        }
        485 => {
            l.v42 = (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64)))));
            return Some(if (((l.v86 as i64) != 46_i64) || (((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v84 as i64))).wrapping_add(4_i64)))).wrapping_sub(48_i64)) > 9_i64)) { 486 } else { 488 });
        }
        486 => {
            l.v51 = ((l.v85 as i64) as u32);
            l.v35 = ((l.v84 as i64) as u64);
            return Some(442);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v100 = (-1_i64 as i32);
            return Some(489);
        }
        489 => {
            return Some(if (((l.v28.wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))).wrapping_sub(48_i64)) > 9_i64) { 490 } else { 492 });
        }
        490 => {
            l.v51 = (((l.v85 as i64).wrapping_sub((l.v100 as i64))) as u32);
            return Some(442);
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as u64;
            l.v100 = (l.v100 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v29 as i64) != (l.v35 as i64)) { 489 } else { 493 });
        }
        493 => {
            l.v52 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(494);
        }
        494 => {
            l.v35 = ((l.v29 as i64) as u64);
            return Some(495);
        }
        495 => {
            return Some(if (((l.v35 as i64) < (l.v31 as i64)) || ((l.v35 as i64) > (l.v29 as i64))) { 496 } else { 497 });
        }
        496 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(497);
        }
        497 => {
            let _ = sub_e33760(&[0_i64, 0_i64, (0_i64.wrapping_add((4_i64.wrapping_mul((l.v35 as i64)))))]);
            return Some(if ((((l.v328 as i64).wrapping_add(0_i64)) <= 0_i64) || (({ let _ = ({ l.v90 = (l.v327.wrapping_add(1_i64)); (l.v90 as i64) }); ((l.v327.wrapping_add(1_i64)) != 48_i64) }) || ((((l.v327.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_sub(48_i64)) > 9_i64))) { 498 } else { 502 });
        }
        498 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(7_i64)), ((l.v328 as i64).wrapping_add(0_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(3_i64)), l.v327);
            l.v91 = (_mm_loadu_si128(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64))]) as i128);
            let _ = ((l.v332.wrapping_add(0_i64)), (l.ptr.wrapping_add(0_i64)));
            let _ = ((((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v91 as i64));
            l.v92 = l.v319;
            return Some(if (l.v319 == ((l.v318 as i64).wrapping_add(0_i64))) { 499 } else { 500 });
        }
        499 => {
            let _ = sub_1c25c0(&[0_i64]);
            return Some(500);
        }
        500 => {
            l.v93 = ((l.v318 as i64).wrapping_add(1_i64));
            l.v36 = (5_i64.wrapping_mul(l.v92));
            let _ = ((((l.v318 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v36)))), 42_i64);
            let _ = ((l.v93.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(1_i64)))), (l.v332.wrapping_add(0_i64)));
            let _ = ((l.v93.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(16_i64)))), _mm_loadu_si128(&[(((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64))]));
            l.v8 = (((l.v312 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v93.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(32_i64)))), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = ((l.v93.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(36_i64)))), l.v33);
            l.v319 = (l.v92.wrapping_add(1_i64));
            l.v33 = (l.v51 as i64);
            l.v32 = ((l.v52 as i64) as i32);
            return Some(717);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v148 = 109_i64;
            l.v297 = malloc(&[0_i64]);
            return Some(if (l.v297 == 0_i64) { 503 } else { 505 });
        }
        503 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(823);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v147 = l.v297;
            let _ = qmemcpy(&[l.v297, ("SYNTAX ERROR: numbers with a leading zero are not allowed in strict mode (the io runtime rejects this script)".as_ptr() as i64), 109_i64]);
            l.v298 = (l.v321 as i8);
            return Some(if ((l.v327.wrapping_add(0_i64)) != 0_i64) { 506 } else { 508 });
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = free(&[0_i64]);
            return Some(508);
        }
        508 => {
            return Some(896);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v61 = (1_i64 as i32);
            return Some(match l.v36 {
                0_i64 => 512, /* unrecovered variant at 0xe2f7e0 */
                _ => 614, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((12_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 513 } else { 515 });
        }
        513 => {
            return Some(572);
        }
        514 => {
            return Some(515);
        }
        515 => {
            l.v107 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 61_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = ((l.v107 as i64) != 0_i64);
            l.v109 = (35_i64 as i32);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((12_i64 as u32) as i64)));
            return Some(568);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v35 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v324.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v324.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v324.wrapping_add(2_i64)), 0_i64);
            l.v62 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 519 } else { 521 });
        }
        519 => {
            return Some(690);
        }
        _ => None,
    }
}

// split-helper 14/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part13(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            l.v63 = 1_i64;
            l.v64 = 0_i64;
            l.v65 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            let _ = (((l.v314 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(620);
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((24_i64 as u8) as i64)));
            return Some(572);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((36_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 526 } else { 527 });
        }
        526 => {
            l.v106 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 38_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((((3_i64.wrapping_mul((l.v106 as i64))).wrapping_add(36_i64)) as u32) as i64)));
            l.v61 = (((l.v106 as i64).wrapping_add(1_i64)) as i32);
            return Some(527);
        }
        527 => {
            return Some(572);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(572);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(572);
        }
        532 => {
            return Some(533);
        }
        533 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((22_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 534 } else { 535 });
        }
        534 => {
            l.v105 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 42_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | (((22_i64.wrapping_sub((l.v105 as i64))) as u8) as i64)));
            l.v61 = (((l.v105 as i64).wrapping_add(1_i64)) as i32);
            return Some(535);
        }
        535 => {
            return Some(572);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((25_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 538 } else { 540 });
        }
        538 => {
            return Some(572);
        }
        539 => {
            return Some(540);
        }
        540 => {
            l.v107 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 43_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = ((l.v107 as i64) != 0_i64);
            l.v109 = (14_i64 as i32);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((25_i64 as u32) as i64)));
            return Some(568);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((7_i64 as u8) as i64)));
            return Some(572);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((26_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) >= (l.v29 as i64)) { 545 } else { 547 });
        }
        545 => {
            return Some(572);
        }
        546 => {
            return Some(547);
        }
        547 => {
            l.v107 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 45_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = ((l.v107 as i64) != 0_i64);
            l.v109 = (15_i64 as i32);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((26_i64 as u32) as i64)));
            return Some(568);
        }
        548 => {
            return Some(549);
        }
        549 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((11_i64 as u8) as i64)));
            return Some(572);
        }
        550 => {
            return Some(551);
        }
        551 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((23_i64 as u8) as i64)));
            return Some(572);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((10_i64 as u8) as i64)));
            return Some(572);
        }
        554 => {
            return Some(555);
        }
        555 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((6_i64 as u8) as i64)));
            return Some(572);
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((30_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 558 } else { 564 });
        }
        558 => {
            l.v110 = ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) as i32);
            return Some(if ((l.v110 as i64) == 60_i64) { 559 } else { 560 });
        }
        559 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((27_i64 as u8) as i64)));
            l.v61 = (2_i64 as i32);
            return Some(563);
        }
        _ => None,
    }
}

// split-helper 15/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part14(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if ((l.v110 as i64) == 61_i64) { 561 } else { 562 });
        }
        561 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((31_i64 as u8) as i64)));
            l.v61 = (2_i64 as i32);
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(572);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((8_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 567 } else { 571 });
        }
        567 => {
            l.v107 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 61_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = ((l.v107 as i64) != 0_i64);
            l.v109 = (34_i64 as i32);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | ((8_i64 as u32) as i64)));
            return Some(568);
        }
        568 => {
            return Some(if ((l.v107 as i64) != 0_i64) { 569 } else { 570 });
        }
        569 => {
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | (((l.v109 as i64) as u32) as i64)));
            return Some(570);
        }
        570 => {
            l.v61 = (((l.v108 as i64).wrapping_add(1_i64)) as i32);
            return Some(571);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v116 = ((l.v29 as i64) as u64);
            return Some(if ((l.v31 as i64) > (l.v29 as i64)) { 573 } else { 574 });
        }
        573 => {
            l.v116 = ((l.v31 as i64) as u64);
            return Some(574);
        }
        574 => {
            l.v117 = ((l.v32 as i64) as i32);
            l.v118 = (l.v33 as u32);
            return Some(575);
        }
        575 => {
            return Some(if ((l.v116 as i64) == (l.v31 as i64)) { 576 } else { 577 });
        }
        576 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(577);
        }
        577 => {
            l.v119 = (((l.v118 as i64).wrapping_add(1_i64)) as u32);
            l.v118 = (0_i64 as u32);
            l.v120 = (0_i64 as i32);
            return Some(if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64))))) != 10_i64) { 578 } else { 579 });
        }
        578 => {
            l.v118 = ((l.v119 as i64) as u32);
            return Some(579);
        }
        579 => {
            l.v120 = ((((((l.v120 as i64) >> 8) << 8) | (((if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64))))) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v117 = ((l.v117 as i64).wrapping_add((l.v120 as i64)) as i32);
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as u64;
            l.v61 = (l.v61 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v61 as i64) != 0_i64) { 575 } else { 580 });
        }
        580 => {
            l.v121 = l.v319;
            return Some(if (l.v319 == ((l.v318 as i64).wrapping_add(0_i64))) { 581 } else { 582 });
        }
        581 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), l.v42);
            let _ = sub_1c25c0(&[0_i64]);
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | (((l.src.wrapping_add(0_i64)) as u8) as i64)));
            l.v30 = 0_i64;
            l.v28 = l.v305;
            return Some(582);
        }
        582 => {
            l.v122 = ((l.v318 as i64).wrapping_add(1_i64));
            l.v36 = (5_i64.wrapping_mul(l.v121));
            let _ = ((((l.v318 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v36)))), l.v42);
            l.v8 = (((l.v312 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v122.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(32_i64)))), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = ((l.v122.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(36_i64)))), l.v33);
            l.v319 = (l.v121.wrapping_add(1_i64));
            l.v33 = (l.v118 as i64);
            l.v32 = ((l.v117 as i64) as i32);
            l.v35 = ((l.v31 as i64) as u64);
            return Some(718);
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((32_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 585 } else { 594 });
        }
        585 => {
            l.v111 = ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) as i32);
            return Some(if ((l.v111 as i64) == 61_i64) { 586 } else { 587 });
        }
        586 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((33_i64 as u8) as i64)));
            l.v61 = (2_i64 as i32);
            return Some(593);
        }
        587 => {
            return Some(if ((l.v111 as i64) == 62_i64) { 588 } else { 592 });
        }
        588 => {
            return Some(if ((((l.v31 as i64).wrapping_add(2_i64)) < (l.v29 as i64)) && ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(8_i64)))) == 62_i64)) { 589 } else { 590 });
        }
        589 => {
            l.v61 = (3_i64 as i32);
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((29_i64 as u8) as i64)));
            return Some(591);
        }
        590 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((28_i64 as u8) as i64)));
            l.v61 = (2_i64 as i32);
            return Some(591);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(594);
        }
        594 => {
            return Some(572);
        }
        595 => {
            return Some(596);
        }
        596 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((9_i64 as u8) as i64)));
            return Some(572);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(572);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part15(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(572);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((37_i64 as u8) as i64)));
            return Some(572);
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(572);
        }
        605 => {
            return Some(606);
        }
        606 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((38_i64 as u8) as i64)));
            return Some(if (((l.v31 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 607 } else { 608 });
        }
        607 => {
            l.v104 = ((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v31 as i64))).wrapping_add(4_i64)))) == 124_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | (((2_i64.wrapping_mul((l.v104 as i64))) as u32) as i64)));
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((((2_i64.wrapping_mul((l.v104 as i64))).wrapping_add(38_i64)) as u8) as i64)));
            l.v61 = (((l.v104 as i64).wrapping_add(1_i64)) as i32);
            return Some(608);
        }
        608 => {
            return Some(572);
        }
        609 => {
            return Some(610);
        }
        610 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            return Some(572);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((13_i64 as u8) as i64)));
            return Some(572);
        }
        613 => {
            return Some(614);
        }
        614 => {
            let _ = ((l.src.wrapping_add(0_i64)), (l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64))))));
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v372);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v112 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) == (0_i64.wrapping_add(0_i64))) { 615 } else { 616 });
        }
        615 => {
            let _ = sub_1c2030(&[0_i64]);
            return Some(616);
        }
        616 => {
            l.v113 = (0_i64.wrapping_add(1_i64));
            l.v114 = (32_i64.wrapping_mul(l.v112));
            l.v8 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v114.wrapping_add(16_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v113.wrapping_add(l.v114)), _mm_loadu_si128(&[l.ptr]));
            let _ = ((l.v113.wrapping_add((l.v114.wrapping_add(24_i64)))), (l.v32 as i64));
            let _ = ((l.v113.wrapping_add((l.v114.wrapping_add(28_i64)))), l.v33);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v112.wrapping_add(1_i64)));
            l.v33 = (l.v33.wrapping_add(1_i64));
            l.v115 = (0_i64 as i32);
            l.v36 = (l.src.wrapping_add(0_i64));
            l.v30 = 0_i64;
            return Some(if ((l.src.wrapping_add(0_i64)) == 10_i64) { 617 } else { 618 });
        }
        617 => {
            l.v33 = 0_i64;
            return Some(618);
        }
        618 => {
            l.v115 = ((((((l.v115 as i64) >> 8) << 8) | (((if ((l.src.wrapping_add(0_i64)) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v32 = ((l.v32 as i64).wrapping_add((l.v115 as i64)) as i32);
            l.v35 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            l.v28 = l.v305;
            return Some(718);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v66 = (((l.v65 as i64).wrapping_add(1_i64)) as u64);
            l.v67 = l.v64;
            l.v62 = ((l.v65 as i64) as u64);
            return Some(622);
        }
        622 => {
            return Some(if true { 623 } else { 868 });
        }
        623 => {
            l.v71 = ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_sub(4_i64)))) as u32);
            return Some(if ((l.v71 as i64) == (((l.v372.wrapping_add(0_i64)) as u32) as i64)) { 624 } else { 626 });
        }
        624 => {
            return Some(868);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(if ((l.v71 as i64) != 92_i64) { 627 } else { 701 });
        }
        627 => {
            l.v73 = ((l.v71 as i64).wrapping_sub(10_i64));
            return Some(match (l.v71 as i64) {
                10_i64 => 629, /* unrecovered variant at 0xe2f7e0 */
                13_i64 => 630, /* unrecovered variant at 0xe2f7e0 */
                11_i64 => 632, /* unrecovered variant at 0xe2f7e0 */
                12_i64 => 633, /* unrecovered variant at 0xe2f7e0 */
                14_i64 => 634, /* unrecovered variant at 0xe2f7e0 */
                15_i64 => 635, /* unrecovered variant at 0xe2f7e0 */
                16_i64 => 636, /* unrecovered variant at 0xe2f7e0 */
                17_i64 => 637, /* unrecovered variant at 0xe2f7e0 */
                18_i64 => 638, /* unrecovered variant at 0xe2f7e0 */
                19_i64 => 639, /* unrecovered variant at 0xe2f7e0 */
                20_i64 => 640, /* unrecovered variant at 0xe2f7e0 */
                21_i64 => 641, /* unrecovered variant at 0xe2f7e0 */
                22_i64 => 642, /* unrecovered variant at 0xe2f7e0 */
                23_i64 => 643, /* unrecovered variant at 0xe2f7e0 */
                24_i64 => 644, /* unrecovered variant at 0xe2f7e0 */
                25_i64 => 645, /* unrecovered variant at 0xe2f7e0 */
                26_i64 => 646, /* unrecovered variant at 0xe2f7e0 */
                27_i64 => 647, /* unrecovered variant at 0xe2f7e0 */
                28_i64 => 648, /* unrecovered variant at 0xe2f7e0 */
                29_i64 => 649, /* unrecovered variant at 0xe2f7e0 */
                30_i64 => 650, /* unrecovered variant at 0xe2f7e0 */
                31_i64 => 651, /* unrecovered variant at 0xe2f7e0 */
                32_i64 => 652, /* unrecovered variant at 0xe2f7e0 */
                33_i64 => 653, /* unrecovered variant at 0xe2f7e0 */
                35_i64 => 654, /* unrecovered variant at 0xe2f7e0 */
                36_i64 => 655, /* unrecovered variant at 0xe2f7e0 */
                37_i64 => 656, /* unrecovered variant at 0xe2f7e0 */
                38_i64 => 657, /* unrecovered variant at 0xe2f7e0 */
                34_i64 => 659, /* unrecovered variant at 0xe2f7e0 */
                39_i64 => 660, /* unrecovered variant at 0xe2f7e0 */
                _ => 662, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(666);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(636);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part16(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(648);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(650);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(657);
        }
        657 => {
            return Some(664);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(690);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v73 = ((l.v71 as i64).wrapping_sub(8232_i64));
            return Some(if (l.v73 >= 2_i64) { 663 } else { 665 });
        }
        663 => {
            return Some(664);
        }
        664 => {
            l.v74 = ((l.v66 as i64).wrapping_sub(1_i64));
            return Some(667);
        }
        665 => {
            return Some(666);
        }
        666 => {
            l.v74 = ((l.v66 as i64).wrapping_sub(1_i64));
            l.v73 = (((((l.v73 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((l.v314 as i64).wrapping_add(0_i64)), l.v73);
            return Some(667);
        }
        667 => {
            l.v75 = l.v74;
            l.v76 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v71 as i64) >= 128_i64) { 668 } else { 671 });
        }
        668 => {
            l.v76 = (0_i64.wrapping_add(2_i64));
            return Some(if ((l.v71 as i64) >= 2048_i64) { 669 } else { 670 });
        }
        669 => {
            l.v76 = (4_i64.wrapping_sub((if ((l.v71 as i64) < 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(670);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(if (l.v76 > ((l.v324.wrapping_add(0_i64)).wrapping_sub(l.v67))) { 672 } else { 677 });
        }
        672 => {
            l.v304 = l.v67;
            l.v77 = l.v76;
            let _ = ((l.src.wrapping_add(0_i64)), l.v42);
            l.v315 = l.v75;
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v76 = l.v77;
            l.v67 = l.v304;
            l.v75 = l.v315;
            l.v42 = (l.src.wrapping_add(0_i64));
            l.v30 = 0_i64;
            l.v28 = l.v305;
            l.v63 = (l.v324.wrapping_add(1_i64));
            return Some(if ((l.v71 as i64) < 128_i64) { 673 } else { 676 });
        }
        673 => {
            return Some(674);
        }
        674 => {
            let _ = ((l.v67.wrapping_add(l.v63)), (l.v71 as i64));
            return Some(688);
        }
        675 => {
            return Some(676);
        }
        676 => {
            return Some(681);
        }
        677 => {
            l.v63 = (l.v324.wrapping_add(1_i64));
            return Some(if ((l.v71 as i64) < 128_i64) { 678 } else { 680 });
        }
        678 => {
            return Some(674);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part17(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            l.v78 = ((((l.v71 as i64) & 63_i64) | 128_i64) as i8);
            l.v79 = (((l.v71 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v71 as i64) >= 2048_i64) { 682 } else { 686 });
        }
        682 => {
            l.v80 = l.v67;
            l.v81 = l.v42;
            l.v82 = ((((l.v79 as i64) & 63_i64) | 128_i64) as i8);
            l.v83 = (((l.v71 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v71 as i64) > 65535_i64) { 683 } else { 684 });
        }
        683 => {
            let _ = ((l.v80.wrapping_add(l.v63)), (((l.v71 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v80.wrapping_add((l.v63.wrapping_add(1_i64)))), (((l.v83 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v80.wrapping_add((l.v63.wrapping_add(2_i64)))), (l.v82 as i64));
            let _ = ((l.v80.wrapping_add((l.v63.wrapping_add(3_i64)))), (l.v78 as i64));
            return Some(685);
        }
        684 => {
            let _ = ((l.v80.wrapping_add(l.v63)), ((l.v83 as i64) | 224_i64));
            let _ = ((l.v80.wrapping_add((l.v63.wrapping_add(1_i64)))), (l.v82 as i64));
            let _ = ((l.v80.wrapping_add((l.v63.wrapping_add(2_i64)))), (l.v78 as i64));
            return Some(685);
        }
        685 => {
            l.v42 = l.v81;
            l.v67 = l.v80;
            return Some(687);
        }
        686 => {
            let _ = ((l.v67.wrapping_add(l.v63)), ((l.v79 as i64) | 192_i64));
            let _ = ((l.v67.wrapping_add((l.v63.wrapping_add(1_i64)))), (l.v78 as i64));
            return Some(687);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v64 = (l.v76.wrapping_add(l.v67));
            let _ = ((l.v324.wrapping_add(2_i64)), l.v64);
            l.v65 = ((l.v75.wrapping_add(1_i64)) as u64);
            l.v62 = ((l.v65 as i64) as u64);
            return Some(if ((l.v65 as i64) >= (l.v29 as i64)) { 689 } else { 697 });
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(if ((l.v29 as i64) < (l.v62 as i64)) { 691 } else { 692 });
        }
        691 => {
            l.v62 = ((l.v29 as i64) as u64);
            return Some(692);
        }
        692 => {
            return Some(if ((l.v62 as i64) < (l.v31 as i64)) { 693 } else { 695 });
        }
        693 => {
            return Some(706);
        }
        694 => {
            return Some(695);
        }
        695 => {
            return Some(708);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(699);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(621);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(if ((l.v66 as i64) >= (l.v29 as i64)) { 702 } else { 726 });
        }
        702 => {
            l.v62 = (((l.v66 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v29 as i64) < ((l.v66 as i64).wrapping_sub(1_i64))) { 703 } else { 704 });
        }
        703 => {
            l.v62 = ((l.v29 as i64) as u64);
            return Some(704);
        }
        704 => {
            return Some(if ((l.v62 as i64) < (l.v31 as i64)) { 705 } else { 707 });
        }
        705 => {
            return Some(706);
        }
        706 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(707);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v128 = l.v42;
            let _ = sub_e33760(&[0_i64, 0_i64, (0_i64.wrapping_add((4_i64.wrapping_mul((l.v62 as i64)))))]);
            let _ = ((l.v368 as i64), l.v332);
            let _ = (((l.v368 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v129 = (0_i64.wrapping_add(2_i64));
            l.v130 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((0_i64.wrapping_add(2_i64)) == (0_i64.wrapping_add(0_i64))) { 709 } else { 710 });
        }
        709 => {
            let _ = sub_1c2030(&[0_i64]);
            return Some(710);
        }
        710 => {
            l.v131 = (0_i64.wrapping_add(1_i64));
            l.v36 = (32_i64.wrapping_mul(l.v129));
            l.v8 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v36.wrapping_add(16_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v131.wrapping_add(l.v36)), _mm_loadu_si128(&[l.ptr]));
            let _ = ((l.v131.wrapping_add((l.v36.wrapping_add(24_i64)))), (l.v130 as i64));
            let _ = ((l.v131.wrapping_add((l.v36.wrapping_add(28_i64)))), l.v33);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v129.wrapping_add(1_i64)));
            l.v132 = ((l.v33.wrapping_add(1_i64)) as u32);
            l.v33 = 0_i64;
            l.v133 = (0_i64 as i32);
            l.v134 = ((if (l.v128 == 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v134 as i64) != 0_i64)) { 711 } else { 712 });
        }
        711 => {
            l.v33 = (l.v132 as i64);
            return Some(712);
        }
        712 => {
            return Some(if (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 713 } else { 714 });
        }
        713 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(714);
        }
        714 => {
            l.v133 = ((((((l.v133 as i64) >> 8) << 8) | (((l.v134 as i64) as u8) as i64))) as i32);
            l.v32 = (((l.v133 as i64).wrapping_add((l.v130 as i64))) as i32);
            return Some(if ((l.v324.wrapping_add(0_i64)) != 0_i64) { 715 } else { 716 });
        }
        715 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(716);
        }
        716 => {
            return Some(717);
        }
        717 => {
            l.v28 = l.v305;
            l.v30 = 0_i64;
            return Some(718);
        }
        718 => {
            l.v31 = ((l.v35 as i64) as u64);
            return Some(if ((l.v35 as i64) >= (l.v29 as i64)) { 719 } else { 724 });
        }
        719 => {
            l.v143 = ((l.v318 as i64).wrapping_add(0_i64));
            l.v144 = l.v319;
            return Some(if (l.v319 != ((l.v318 as i64).wrapping_add(0_i64))) { 720 } else { 722 });
        }
        _ => None,
    }
}

// split-helper 19/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part18(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(215);
        }
        721 => {
            return Some(722);
        }
        722 => {
            return Some(214);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(221);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v68 = (((l.v28.wrapping_add((4_i64.wrapping_mul((l.v66 as i64))))).wrapping_sub(34_i64)) as i32);
            l.v72 = ((l.v62 as i64) as u64);
            return Some(match (l.v28.wrapping_add((4_i64.wrapping_mul((l.v66 as i64))))) {
                0_i64 => 728, /* unrecovered variant at 0xe2f7e0 */
                _ => 865, /* unrecovered default arm at 0xe2f7e0 */
            });
        }
        727 => {
            return Some(728);
        }
        728 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((34_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 729 } else { 731 });
        }
        729 => {
            return Some(828);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(830);
        }
        732 => {
            return Some(733);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(738);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(743);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(745);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(748);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(752);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(754);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(759);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part19(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(764);
        }
        764 => {
            return Some(765);
        }
        765 => {
            return Some(766);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return Some(773);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(775);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(777);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(779);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(785);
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
            return Some(789);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            return Some(798);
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

// split-helper 21/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part20(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e331c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(if ((l.v29 as i64) < (l.v62 as i64)) { 807 } else { 808 });
        }
        807 => {
            l.v62 = ((l.v29 as i64) as u64);
            return Some(808);
        }
        808 => {
            return Some(if ((l.v62 as i64) < (l.v31 as i64)) { 809 } else { 811 });
        }
        809 => {
            return Some(706);
        }
        810 => {
            return Some(811);
        }
        811 => {
            return Some(708);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((39_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 814 } else { 816 });
        }
        814 => {
            return Some(828);
        }
        815 => {
            return Some(816);
        }
        816 => {
            return Some(830);
        }
        817 => {
            return Some(818);
        }
        818 => {
            return Some(if ((((l.v66 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) && (((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_add(4_i64)))).wrapping_sub(48_i64)) <= 9_i64)) { 819 } else { 826 });
        }
        819 => {
            l.v148 = 104_i64;
            l.v299 = malloc(&[0_i64]);
            return Some(if (l.v299 != 0_i64) { 820 } else { 822 });
        }
        820 => {
            l.v147 = l.v299;
            let _ = qmemcpy(&[l.v299, ("SYNTAX ERROR: octal escape sequences are not allowed in strict mode (the io runtime rejects this script)".as_ptr() as i64), 104_i64]);
            return Some(892);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(823);
        }
        823 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(824);
        }
        824 => {
            l.v303 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_e331c0(&[0_i64]);
            return None;
        }
        825 => {
            return Some(826);
        }
        826 => {
            l.v68 = (0_i64 as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 827 } else { 829 });
        }
        827 => {
            return Some(828);
        }
        828 => {
            l.v304 = l.v67;
            l.v320 = (((((l.v320 as i64) >> 32) << 32) | (((l.v68 as i64) as u32) as i64)));
            let _ = ((l.src.wrapping_add(0_i64)), l.v42);
            l.v315 = (l.v65 as i64);
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((l.v320 as u8) as i64))) as i32);
            l.v62 = ((l.v72 as i64) as u64);
            l.v67 = l.v304;
            l.v65 = (l.v315 as u64);
            l.v42 = (l.src.wrapping_add(0_i64));
            l.v30 = 0_i64;
            l.v28 = l.v305;
            l.v63 = (l.v324.wrapping_add(1_i64));
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            let _ = ((l.v67.wrapping_add(l.v63)), (l.v68 as i64));
            l.v67 = (l.v67.wrapping_add(1_i64));
            let _ = ((l.v324.wrapping_add(2_i64)), l.v67);
            l.v62 = ((l.v62 as i64).wrapping_add(2_i64) as u64);
            l.v69 = (((l.v66 as i64).wrapping_add(2_i64)) as u64);
            l.v70 = ((if (((l.v66 as i64).wrapping_add(1_i64)) < (l.v29 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v66 = ((l.v66 as i64).wrapping_add(2_i64) as u64);
            return Some(if (!((l.v70 as i64) != 0_i64)) { 831 } else { 833 });
        }
        831 => {
            l.v62 = (((l.v69 as i64).wrapping_sub(1_i64)) as u64);
            return Some(690);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(867);
        }
        834 => {
            return Some(835);
        }
        835 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((92_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 836 } else { 838 });
        }
        836 => {
            return Some(828);
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(830);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part21(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((8_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 841 } else { 843 });
        }
        841 => {
            return Some(828);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(830);
        }
        844 => {
            return Some(845);
        }
        845 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((12_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 != (l.v324.wrapping_add(0_i64))) { 846 } else { 848 });
        }
        846 => {
            return Some(830);
        }
        847 => {
            return Some(848);
        }
        848 => {
            return Some(828);
        }
        849 => {
            return Some(850);
        }
        850 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((10_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 851 } else { 853 });
        }
        851 => {
            return Some(828);
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(830);
        }
        854 => {
            return Some(855);
        }
        855 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((13_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 856 } else { 858 });
        }
        856 => {
            return Some(828);
        }
        857 => {
            return Some(858);
        }
        858 => {
            return Some(830);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((9_i64 as u8) as i64))) as i32);
            return Some(if (l.v67 == (l.v324.wrapping_add(0_i64))) { 861 } else { 863 });
        }
        861 => {
            return Some(828);
        }
        862 => {
            return Some(863);
        }
        863 => {
            return Some(830);
        }
        864 => {
            return Some(865);
        }
        865 => {
            return Some(690);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(622);
        }
        868 => {
            return Some(if ((((l.v314 as i64).wrapping_add(0_i64)) & 1_i64) == 0_i64) { 869 } else { 888 });
        }
        869 => {
            return Some(if ((l.v31 as i64) <= ((l.v66 as i64).wrapping_sub(1_i64))) { 870 } else { 883 });
        }
        870 => {
            l.v135 = ((l.v31 as i64) as u64);
            l.v32 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            l.v127 = (l.v33 as u32);
            return Some(if ((((l.v65 as i64).wrapping_sub((l.v31 as i64))) & 1_i64) == 0_i64) { 871 } else { 874 });
        }
        871 => {
            l.v127 = (0_i64 as u32);
            return Some(if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64))))) != 10_i64) { 872 } else { 873 });
        }
        872 => {
            l.v127 = ((l.v33.wrapping_add(1_i64)) as u32);
            return Some(873);
        }
        873 => {
            l.v32 = ((((l.v312 as i64).wrapping_add(0_i64)).wrapping_add((if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v31 as i64))))) == 10_i64) { 1_i64 } else { 0_i64 }))) as i32);
            l.v135 = (((l.v31 as i64).wrapping_add(1_i64)) as u64);
            return Some(874);
        }
        874 => {
            return Some(if (((l.v66 as i64).wrapping_sub((l.v31 as i64))) != 1_i64) { 875 } else { 882 });
        }
        875 => {
            return Some(876);
        }
        876 => {
            l.v136 = (((l.v127 as i64).wrapping_add(2_i64)) as i32);
            l.v137 = (1_i64 as i32);
            return Some(if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v135 as i64))))) != 10_i64) { 877 } else { 878 });
        }
        877 => {
            l.v137 = ((l.v136 as i64) as i32);
            return Some(878);
        }
        878 => {
            l.v138 = (((if ((l.v28.wrapping_add((4_i64.wrapping_mul((l.v135 as i64))))) == 10_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v32 as i64))) as i32);
            l.v127 = (0_i64 as u32);
            l.v139 = (0_i64 as i32);
            return Some(if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v135 as i64))).wrapping_add(4_i64)))) != 10_i64) { 879 } else { 880 });
        }
        879 => {
            l.v127 = ((l.v137 as i64) as u32);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part22(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v139 = ((((((l.v139 as i64) >> 8) << 8) | (((if ((l.v28.wrapping_add(((4_i64.wrapping_mul((l.v135 as i64))).wrapping_add(4_i64)))) == 10_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v32 = (((l.v138 as i64).wrapping_add((l.v139 as i64))) as i32);
            l.v135 = ((l.v135 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((l.v66 as i64) != (l.v135 as i64)) { 876 } else { 881 });
        }
        881 => {
            return Some(882);
        }
        882 => {
            l.v35 = ((l.v66 as i64) as u64);
            return Some(884);
        }
        883 => {
            l.v127 = (l.v33 as u32);
            l.v32 = (((l.v312 as i64).wrapping_add(0_i64)) as i32);
            l.v35 = ((l.v31 as i64) as u64);
            return Some(884);
        }
        884 => {
            let _ = qmemcpy(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(3_i64)), l.v324, 24_i64]);
            l.v140 = (_mm_loadu_si128(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64))]) as i128);
            let _ = ((l.v332.wrapping_add(0_i64)), (l.ptr.wrapping_add(0_i64)));
            let _ = ((((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v140 as i64));
            l.v141 = l.v319;
            return Some(if (l.v319 == ((l.v318 as i64).wrapping_add(0_i64))) { 885 } else { 886 });
        }
        885 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (l.v127 as i64));
            let _ = sub_1c25c0(&[0_i64]);
            l.v127 = ((l.src.wrapping_add(0_i64)) as u32);
            l.v30 = 0_i64;
            l.v28 = l.v305;
            return Some(886);
        }
        886 => {
            l.v142 = ((l.v318 as i64).wrapping_add(1_i64));
            l.v36 = (5_i64.wrapping_mul(l.v141));
            let _ = ((((l.v318 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v36)))), 43_i64);
            let _ = ((l.v142.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(1_i64)))), (l.v332.wrapping_add(0_i64)));
            let _ = ((l.v142.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(16_i64)))), _mm_loadu_si128(&[(((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64))]));
            l.v8 = (((l.v312 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v142.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(32_i64)))), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = ((l.v142.wrapping_add(((8_i64.wrapping_mul(l.v36)).wrapping_add(36_i64)))), l.v33);
            l.v319 = (l.v141.wrapping_add(1_i64));
            l.v33 = (l.v127 as i64);
            return Some(718);
        }
        887 => {
            return Some(888);
        }
        888 => {
            l.v148 = 85_i64;
            l.v300 = malloc(&[0_i64]);
            return Some(if (l.v300 == 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(824);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v147 = l.v300;
            let _ = qmemcpy(&[l.v300, ("SYNTAX ERROR: line break inside a string literal (the io runtime rejects this script)".as_ptr() as i64), 85_i64]);
            return Some(892);
        }
        892 => {
            l.v298 = (l.v321 as i8);
            return Some(if ((l.v324.wrapping_add(0_i64)) != 0_i64) { 893 } else { 895 });
        }
        893 => {
            l.v90 = (l.v324.wrapping_add(1_i64));
            return Some(507);
        }
        894 => {
            return Some(895);
        }
        895 => {
            return Some(896);
        }
        896 => {
            let _ = sub_e33920(&[0_i64]);
            let _ = sub_e33920(&[0_i64]);
            let _ = sub_e33990(&[0_i64]);
            return Some(if ((l.v298 as i64) != 0_i64) { 897 } else { 899 });
        }
        897 => {
            l.v315 = l.v148;
            return Some(903);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v143 = -1_i64;
            l.v145 = l.v148;
            l.v28 = l.v305;
            return Some(900);
        }
        900 => {
            let _ = free(&[0_i64]);
            l.v315 = l.v148;
            return Some(901);
        }
        901 => {
            return Some(if (l.v143 == -1_i64) { 902 } else { 905 });
        }
        902 => {
            l.v148 = l.v145;
            return Some(903);
        }
        903 => {
            l.v213 = l.v330;
            let _ = ((l.v330.wrapping_add(1_i64)), l.v148);
            let _ = (((l.v213.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v147);
            let _ = (((l.v213.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v315);
            let _ = (((l.v213.wrapping_add(2_i64)).wrapping_add(0_i64)), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = (((l.v213.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v33);
            let _ = ((l.v213.wrapping_add(0_i64)), -1_i64);
            return Some(1217);
        }
        904 => {
            return Some(905);
        }
        905 => {
            l.v149 = ((l.v371.wrapping_add(3_i64)) as i8);
            let _ = ((l.v324.wrapping_add(0_i64)), l.v143);
            let _ = ((l.v324.wrapping_add(1_i64)), l.v145);
            let _ = ((l.v324.wrapping_add(2_i64)), l.v147);
            l.v325 = (0_i64 as i128);
            l.v326 = ((l.v149 as i64) as i8);
            let _ = (((l.v322 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v322 as i64).wrapping_add(1_i64)), 8_i64);
            l.v323 = 0_i64;
            return Some(if (l.v147 == 0_i64) { 906 } else { 909 });
        }
        906 => {
            return Some(907);
        }
        907 => {
            l.v151 = 0_i64;
            l.v147 = 0_i64;
            return Some(908);
        }
        908 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(909);
        }
        909 => {
            l.v150 = (((l.v312 as i64).wrapping_add(0_i64)) | (l.v33.wrapping_shl((32_i64 as u32))));
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), 8_i64);
            l.v151 = 0_i64;
            l.v306 = 0_i64;
            return Some(910);
        }
        910 => {
            return Some(if true { 911 } else { 1011 });
        }
        911 => {
            l.v152 = (l.v324.wrapping_add(1_i64));
            l.v153 = ((l.v324.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(l.v151))));
            return Some(if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 912 } else { 914 });
        }
        912 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v323);
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v322 as i64)]));
            return Some(1105);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v161 = ((l.v147.wrapping_sub(1_i64)) as u64);
            return Some(if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 915 } else { 924 });
        }
        915 => {
            l.v165 = ((l.v151.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v161 as i64) < (l.v151.wrapping_add(1_i64))) { 916 } else { 917 });
        }
        916 => {
            l.v165 = ((l.v161 as i64) as u64);
            return Some(917);
        }
        917 => {
            l.v166 = (1_i64 as u64);
            return Some(if (((l.v152.wrapping_add((5_i64.wrapping_mul((l.v165 as i64))))) & 60_i64) != 52_i64) { 918 } else { 923 });
        }
        918 => {
            return Some(919);
        }
        919 => {
            l.v166 = ((l.v166 as i64).wrapping_add(l.v151) as u64);
            return Some(if ((l.v161 as i64) < (l.v166 as i64)) { 920 } else { 921 });
        }
        _ => None,
    }
}

// split-helper 24/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part23(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v166 = ((l.v161 as i64) as u64);
            return Some(921);
        }
        921 => {
            l.v167 = ((l.v166 as i64) as u64);
            return Some(946);
        }
        922 => {
            return Some(923);
        }
        923 => {
            return Some(928);
        }
        924 => {
            l.v166 = (0_i64 as u64);
            return Some(if (((l.v153.wrapping_add(0_i64)) & 60_i64) != 52_i64) { 925 } else { 927 });
        }
        925 => {
            return Some(919);
        }
        926 => {
            return Some(927);
        }
        927 => {
            return Some(928);
        }
        928 => {
            l.v167 = (((l.v166 as i64).wrapping_add((l.v151.wrapping_add(1_i64)))) as u64);
            return Some(if ((l.v161 as i64) < (l.v167 as i64)) { 929 } else { 930 });
        }
        929 => {
            l.v167 = ((l.v161 as i64) as u64);
            return Some(930);
        }
        930 => {
            l.v162 = (5_i64.wrapping_mul((l.v167 as i64)));
            return Some(if ((((l.v152.wrapping_add((5_i64.wrapping_mul((l.v167 as i64))))) as u8) as i64) == 2_i64) { 931 } else { 945 });
        }
        931 => {
            l.v168 = (((l.v166 as i64).wrapping_add((1_i64.wrapping_add((l.v151.wrapping_add(1_i64)))))) as u64);
            return Some(if ((l.v161 as i64) < (l.v168 as i64)) { 932 } else { 933 });
        }
        932 => {
            l.v168 = ((l.v161 as i64) as u64);
            return Some(933);
        }
        933 => {
            l.v162 = (5_i64.wrapping_mul((l.v168 as i64)));
            return Some(if ((((l.v152.wrapping_add((5_i64.wrapping_mul((l.v168 as i64))))) as u8) as i64) == 3_i64) { 934 } else { 944 });
        }
        934 => {
            l.v166 = ((l.v166 as i64).wrapping_add((l.v151.wrapping_add(4_i64))) as u64);
            return Some(935);
        }
        935 => {
            l.v167 = (((l.v166 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v161 as i64) < ((l.v166 as i64).wrapping_sub(1_i64))) { 936 } else { 937 });
        }
        936 => {
            l.v167 = ((l.v161 as i64) as u64);
            return Some(937);
        }
        937 => {
            l.v162 = (5_i64.wrapping_mul((l.v167 as i64)));
            return Some(if ((((l.v152.wrapping_add((5_i64.wrapping_mul((l.v167 as i64))))) as u8) as i64) != 2_i64) { 938 } else { 940 });
        }
        938 => {
            return Some(943);
        }
        939 => {
            return Some(940);
        }
        940 => {
            l.v169 = ((l.v166 as i64) as u64);
            return Some(if ((l.v161 as i64) < (l.v166 as i64)) { 941 } else { 942 });
        }
        941 => {
            l.v169 = ((l.v161 as i64) as u64);
            return Some(942);
        }
        942 => {
            l.v162 = (5_i64.wrapping_mul((l.v169 as i64)));
            l.v166 = ((l.v166 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((((l.v152.wrapping_add(l.v162)) as u8) as i64) == 3_i64) { 935 } else { 943 });
        }
        943 => {
            return Some(944);
        }
        944 => {
            return Some(945);
        }
        945 => {
            return Some(946);
        }
        946 => {
            return Some(if (sub_e33a20(&[(0_i64.wrapping_add((5_i64.wrapping_mul((l.v167 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 947 } else { 966 });
        }
        947 => {
            l.v191 = ((l.v153.wrapping_add(0_i64)) as i32);
            return Some(if ((((l.v191 as i64).wrapping_sub(52_i64)) < 4_i64) || ((l.v191 as i64) == 58_i64)) { 948 } else { 959 });
        }
        948 => {
            let _ = sub_e36360(&[0_i64, 0_i64]);
            l.v192 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            let _ = (l.v327, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v328 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as i128);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 949 } else { 958 });
        }
        949 => {
            let _ = (((l.v332.wrapping_add(2_i64)).wrapping_add(3_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(3_i64)));
            let _ = (((l.v332.wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(3_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(3_i64)));
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(3_i64)), (l.v328 as i64));
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v327);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v193 = l.v304;
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 950 } else { 954 });
        }
        950 => {
            let _ = (0_i64, (l.ptr.wrapping_add(0_i64)));
            return Some(if (l.v192 != 0_i64) { 951 } else { 952 });
        }
        951 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(952);
        }
        952 => {
            let _ = sub_e369f0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1076);
        }
        953 => {
            return Some(954);
        }
        954 => {
            let _ = qmemcpy(&[l.ptr, l.v332, 0_i64]);
            l.v194 = l.v306;
            return Some(if (l.v306 == ((l.v322 as i64).wrapping_add(0_i64))) { 955 } else { 956 });
        }
        955 => {
            let _ = sub_1c2110(&[0_i64]);
            l.v194 = l.v306;
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), ((l.v322 as i64).wrapping_add(1_i64)));
            return Some(956);
        }
        956 => {
            l.v195 = (104_i64.wrapping_mul(l.v194));
            l.v36 = ((l.v312 as i64).wrapping_add(0_i64));
            let _ = ((((l.v312 as i64).wrapping_add(0_i64)).wrapping_add(l.v195)), -1_i64);
            l.si128 = (_mm_load_si128(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64))]) as i128);
            l.v197 = (_mm_load_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v198 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(2_i64)) as i128);
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(8_i64)))), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(24_i64)))), (l.si128 as i64));
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(40_i64)))), (l.v197 as i64));
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(56_i64)))), (l.v198 as i64));
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(72_i64)))), (l.ptr.wrapping_add(2_i64)));
            let _ = ((l.v36.wrapping_add((l.v195.wrapping_add(88_i64)))), _mm_load_si128(&[((l.ptr.wrapping_add(2_i64)).wrapping_add(2_i64))]));
            l.v190 = (l.v194.wrapping_add(1_i64));
            l.v323 = l.v190;
            return Some(1007);
        }
        957 => {
            return Some(958);
        }
        958 => {
            l.v230 = (_mm_load_si128(&[(l.v328 as i64)]) as i128);
            let _ = (0_i64, _mm_load_si128(&[l.v327]));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v230 as i64));
            return Some(964);
        }
        959 => {
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 59_i64);
            let _ = sub_e36530(&[0_i64, 0_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v332);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), l.v372);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 960 } else { 961 });
        }
        _ => None,
    }
}

// split-helper 25/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part24(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(961);
        }
        961 => {
            l.v296 = ((l.v153.wrapping_add(2_i64)).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v327);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v296);
            return Some(if ((l.v327.wrapping_add(0_i64)) != 0_i64) { 962 } else { 963 });
        }
        962 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(963);
        }
        963 => {
            return Some(964);
        }
        964 => {
            l.v193 = l.v304;
            return Some(1076);
        }
        965 => {
            return Some(966);
        }
        966 => {
            let _ = ((l.v378.wrapping_add(0_i64)), _mm_loadl_epi64(&[(l.v153.wrapping_add(2_i64))]));
            l.v170 = (sub_e33a70(&[0_i64, 0_i64]) as u8);
            l.v171 = (l.v324.wrapping_add(2_i64));
            l.v172 = (l.v325 as i64);
            return Some(if ((l.v325 as i64) >= (l.v324.wrapping_add(2_i64))) { 967 } else { 969 });
        }
        967 => {
            return Some(1020);
        }
        968 => {
            return Some(969);
        }
        969 => {
            l.v173 = ((l.v170 as i64) as u8);
            l.v174 = ((((l.v324.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v325 as i64))))) & 60_i64) as i8);
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u64);
            l.v321 = (5_i64.wrapping_mul((l.v325 as i64)));
            return Some(if ((l.v174 as i64) == 52_i64) { 970 } else { 974 });
        }
        970 => {
            let _ = sub_e33b20(&[0_i64, 0_i64]);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v176 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) as i32);
            l.v161 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(12_i64)) as u64);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 971 } else { 973 });
        }
        971 => {
            l.v310 = ((((((l.v310 as i64) >> 32) << 32) | ((((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)) | (((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)).wrapping_shl((16_i64 as u32)))) as u32) as i64))) as u64);
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(976);
        }
        972 => {
            return Some(973);
        }
        973 => {
            l.v321 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(974);
        }
        974 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 975 } else { 978 });
        }
        975 => {
            l.v176 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)) as i32);
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v161 = ((((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64) >> 32) as i64) as u64);
            l.v310 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_shr((40_i64 as u32))) as u64);
            return Some(976);
        }
        976 => {
            l.v186 = ((((((l.v186 as i64) >> 32) << 32) | ((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)) as u32) as i64))) as u64);
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), (((((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64) >> 32) as i64));
            return Some(1002);
        }
        977 => {
            return Some(978);
        }
        978 => {
            let _ = sub_e33f60(&[0_i64, 0_i64]);
            l.v336 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v333 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 979 } else { 981 });
        }
        979 => {
            l.v161 = (((((l.v336 as i64) as u64) >> 32) as i64) as u64);
            l.v310 = (((l.v336 as i64).wrapping_shr((40_i64 as u32))) as u64);
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), (((((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64) >> 32) as i64));
            l.v186 = ((((((l.v186 as i64) >> 32) << 32) | ((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)) as u32) as i64))) as u64);
            l.v176 = ((l.v336 as i64) as i32);
            l.v183 = l.v333;
            return Some(1002);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v370 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64);
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 982 } else { 984 });
        }
        982 => {
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v308 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            l.v186 = ((((((l.v186 as i64) >> 32) << 32) | ((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)) as u32) as i64))) as u64);
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), (((((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64) >> 32) as i64));
            return Some(1071);
        }
        983 => {
            return Some(984);
        }
        984 => {
            let _ = ((l.v327.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v327.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v328 as i64).wrapping_add(0_i64)), 0_i64);
            l.v171 = (l.v324.wrapping_add(2_i64));
            l.v172 = (l.v325 as i64);
            return Some(if ((l.v325 as i64) >= (l.v324.wrapping_add(2_i64))) { 985 } else { 987 });
        }
        985 => {
            return Some(1020);
        }
        986 => {
            return Some(987);
        }
        987 => {
            l.v313 = ((l.v173 as i64) as u8);
            l.v373 = ((l.v161 as i64) as u64);
            return Some(if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v325 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 988 } else { 990 });
        }
        988 => {
            return Some(1011);
        }
        989 => {
            return Some(990);
        }
        990 => {
            l.v181 = 0_i64;
            return Some(991);
        }
        991 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 992 } else { 994 });
        }
        992 => {
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v308 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            l.v186 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64);
            return Some(1058);
        }
        993 => {
            return Some(994);
        }
        994 => {
            let _ = sub_e34460(&[0_i64, 0_i64]);
            l.v182 = (_mm_loadu_si128(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]) as i128);
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64));
            l.v184 = (_mm_loadl_epi64(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 995 } else { 1000 });
        }
        995 => {
            l.v186 = ((((((l.v186 as i64) >> 32) << 32) | ((_mm_cvtsi128_si32(&[(l.v184 as i64)]) as u32) as i64))) as u64);
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[_mm_shuffle_epi32(&[(l.v184 as i64), 85_i64])]));
            l.v175 = ((l.v182 as i64).wrapping_add(0_i64));
            l.v308 = ((_mm_shuffle_epi32(&[(l.v182 as i64), 238_i64]).wrapping_add(0_i64)) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v327.wrapping_add(1_i64)));
            return Some(if (l.v181 != 0_i64) { 996 } else { 998 });
        }
        996 => {
            return Some(1060);
        }
        997 => {
            return Some(998);
        }
        998 => {
            return Some(1068);
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part25(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c2110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v185 = (l.v327.wrapping_add(0_i64));
            l.v186 = ((l.v327.wrapping_add(1_i64)) as u64);
            l.v187 = ((l.v336 as i64) as u64);
            return Some(if ((l.v336 as i64) == -1_i64) { 1001 } else { 1004 });
        }
        1001 => {
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), ((l.v327.wrapping_add(1_i64)).wrapping_shr((32_i64 as u32))));
            l.v176 = ((l.v370 as i64) as i32);
            l.v310 = (((l.v370 as i64).wrapping_shr((40_i64 as u32))) as u64);
            l.v175 = l.v333;
            l.v183 = (l.v327.wrapping_add(0_i64));
            l.v161 = (((((l.v370 as i64) as u64) >> 32) as i64) as u64);
            return Some(1002);
        }
        1002 => {
            l.v193 = l.v304;
            return Some(1075);
        }
        1003 => {
            return Some(1004);
        }
        1004 => {
            l.v188 = l.v323;
            return Some(if (l.v323 == ((l.v322 as i64).wrapping_add(0_i64))) { 1005 } else { 1006 });
        }
        1005 => {
            l.v309 = l.v323;
            l.v312 = ((l.v182 as i64) as i128);
            let _ = (l.src, (l.v184 as i64));
            let _ = sub_1c2110(&[0_i64]);
            l.v184 = (_mm_load_si128(&[l.src]) as i128);
            l.v182 = (_mm_load_si128(&[(l.v312 as i64)]) as i128);
            l.v188 = l.v309;
            return Some(1006);
        }
        1006 => {
            l.v8 = (((l.v322 as i64).wrapping_add(1_i64)) as u64);
            l.v189 = (104_i64.wrapping_mul(l.v188));
            let _ = ((((l.v322 as i64).wrapping_add(1_i64)).wrapping_add(l.v189)), (l.v187 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(8_i64)))), l.v333);
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(16_i64)))), (l.v370 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(24_i64)))), l.v185);
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(32_i64)))), (l.v186 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(40_i64)))), l.v181);
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(48_i64)))), (l.v182 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(64_i64)))), l.v183);
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(72_i64)))), l.v321);
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(76_i64)))), (l.v373 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(80_i64)))), _mm_unpacklo_epi64(&[_mm_load_si128(&[l.v378]), (l.v184 as i64)]));
            l.v36 = (l.v313 as i64);
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), (l.v8 as i64));
            let _ = (((l.v8 as i64).wrapping_add((l.v189.wrapping_add(96_i64)))), (l.v313 as i64));
            l.v190 = (l.v188.wrapping_add(1_i64));
            l.v323 = l.v190;
            return Some(1007);
        }
        1007 => {
            l.v306 = l.v190;
            l.v147 = (l.v324.wrapping_add(2_i64));
            l.v151 = (l.v325 as i64);
            return Some(if ((l.v325 as i64) >= (l.v324.wrapping_add(2_i64))) { 1008 } else { 1010 });
        }
        1008 => {
            return Some(908);
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            return Some(910);
        }
        1011 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v199 = 0_i64;
            l.v181 = 0_i64;
            return Some(1012);
        }
        1012 => {
            return Some(if true { 1013 } else { 1055 });
        }
        1013 => {
            return Some(if ((l.v326 as i64) == 1_i64) { 1014 } else { 1016 });
        }
        1014 => {
            l.v200 = (l.v324.wrapping_add(2_i64));
            l.v201 = ((l.v325 as i64) as u64);
            return Some(1041);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            let _ = sub_e33a70(&[0_i64, 0_i64]);
            l.v201 = ((l.v325 as i64) as u64);
            l.v307 = (l.v324.wrapping_add(2_i64));
            return Some(if ((l.v325 as i64) >= (l.v324.wrapping_add(2_i64))) { 1017 } else { 1018 });
        }
        1017 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(1018);
        }
        1018 => {
            l.v202 = (l.v324.wrapping_add(1_i64));
            l.v203 = malloc(&[0_i64]);
            return Some(if (l.v203 == 0_i64) { 1019 } else { 1021 });
        }
        1019 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1020);
        }
        1020 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1021);
        }
        1021 => {
            l.v208 = l.v203;
            let _ = ((l.v203.wrapping_add(3_i64)), 1667853665_i64);
            let _ = (l.v203, 1634629988_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), l.v203);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 61_i64);
            let _ = (((l.v314 as i64).wrapping_add(0_i64)), (l.v202.wrapping_add((40_i64.wrapping_mul((l.v201 as i64))))));
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), sub_e33a20(&[(0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            let _ = free(&[0_i64]);
            return Some(if (((l.v312 as i64).wrapping_add(0_i64)) == 0_i64) { 1022 } else { 1024 });
        }
        1022 => {
            return Some(1037);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            l.v200 = l.v307;
            l.v209 = (((l.v201 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v307.wrapping_sub(1_i64)) < ((l.v201 as i64).wrapping_add(1_i64))) { 1025 } else { 1026 });
        }
        1025 => {
            l.v209 = ((l.v307.wrapping_sub(1_i64)) as u64);
            return Some(1026);
        }
        1026 => {
            return Some(if (((l.v202.wrapping_add((40_i64.wrapping_mul((l.v209 as i64))))) & 60_i64) == 52_i64) { 1027 } else { 1040 });
        }
        1027 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add(0_i64))]);
            return Some(if ((l.v201 as i64) < (l.v307.wrapping_sub(1_i64))) { 1028 } else { 1029 });
        }
        1028 => {
            let _ = ((l.v325 as i64), 0_i64);
            return Some(1029);
        }
        1029 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 42_i64) { 1030 } else { 1034 });
        }
        1030 => {
            l.v200 = l.v307;
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64) { 1031 } else { 1033 });
        }
        1031 => {
            return Some(1036);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(1039);
        }
        1034 => {
            l.v200 = l.v307;
            return Some(if (((((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 43_i64) || (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 61_i64)) && (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64)) { 1035 } else { 1038 });
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(2_i64))]);
            return Some(1037);
        }
        1037 => {
            l.v200 = l.v307;
            return Some(1038);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part26(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c20a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e341b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            return Some(if ((l.v201 as i64) >= l.v200) { 1042 } else { 1043 });
        }
        1042 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1043);
        }
        1043 => {
            l.v312 = (((l.v324.wrapping_add(1_i64)).wrapping_add(((5_i64.wrapping_mul((l.v201 as i64))).wrapping_add(4_i64)))) as i128);
            let _ = sub_e341b0(&[0_i64, 0_i64]);
            l.v210 = (_mm_loadu_si128(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]) as i128);
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64));
            l.v186 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1044 } else { 1046 });
        }
        1044 => {
            l.v175 = ((l.v210 as i64).wrapping_add(0_i64));
            l.v308 = ((_mm_shuffle_epi32(&[(l.v210 as i64), 238_i64]).wrapping_add(0_i64)) as u64);
            return Some(1058);
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            l.v314 = ((l.v210 as i64) as i128);
            let _ = ((l.v332.wrapping_add(0_i64)), (l.v210 as i64));
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(2_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)));
            let _ = sub_e33f60(&[0_i64, 0_i64]);
            l.v308 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            l.v175 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v186 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)) as u64);
            l.v183 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(1055);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v332.wrapping_add(0_i64)));
            return Some(if (l.v181 == (l.v327.wrapping_add(0_i64))) { 1050 } else { 1051 });
        }
        1050 => {
            let _ = sub_1c20a0(&[0_i64]);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v327.wrapping_add(1_i64)));
            return Some(1051);
        }
        1051 => {
            l.v211 = (l.src.wrapping_add(0_i64));
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(l.v199)), (l.v308 as i64));
            let _ = ((l.v211.wrapping_add((l.v199.wrapping_add(8_i64)))), l.v183);
            let _ = ((l.v211.wrapping_add((l.v199.wrapping_add(16_i64)))), (l.v186 as i64));
            l.v212 = (_mm_load_si128(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64))]) as i128);
            let _ = ((l.v211.wrapping_add((l.v199.wrapping_add(24_i64)))), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.v211.wrapping_add((l.v199.wrapping_add(40_i64)))), (l.v212 as i64));
            let _ = ((l.v211.wrapping_add((l.v199.wrapping_add(56_i64)))), (_mm_load_si128(&[(l.v312 as i64)]).wrapping_add(0_i64)));
            let _ = (((l.v328 as i64).wrapping_add(0_i64)), 0_i64);
            l.v199 = (l.v199 as i64).wrapping_add(64_i64);
            return Some(if (sub_e33a70(&[0_i64, 0_i64]) == 0_i64) { 1052 } else { 1054 });
        }
        1052 => {
            return Some(991);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            return Some(1012);
        }
        1055 => {
            return Some(if ((_mm_load_si128(&[(l.v314 as i64)]).wrapping_add(0_i64)) != -1_i64) { 1056 } else { 1057 });
        }
        1056 => {
            let _ = sub_e34400(&[0_i64]);
            return Some(1057);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), ((((l.v186 as i64) as u64) >> 32) as i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v327.wrapping_add(1_i64)));
            return Some(if (l.v181 != 0_i64) { 1059 } else { 1067 });
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v223 = ((l.src.wrapping_add(0_i64)).wrapping_add(24_i64));
            return Some(1061);
        }
        1061 => {
            return Some(if (l.v223 != -1_i64) { 1062 } else { 1063 });
        }
        1062 => {
            let _ = sub_e34400(&[0_i64]);
            return Some(1063);
        }
        1063 => {
            return Some(if ((l.v223.wrapping_sub(3_i64)) != 0_i64) { 1064 } else { 1065 });
        }
        1064 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v223.wrapping_sub(2_i64))]); 0_i64 })]);
            return Some(1065);
        }
        1065 => {
            l.v223 = (l.v223 as i64).wrapping_add(8_i64);
            l.v181 = (l.v181 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v181 != 0_i64) { 1061 } else { 1066 });
        }
        1066 => {
            return Some(1067);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            return Some(if ((l.v327.wrapping_add(0_i64)) != 0_i64) { 1069 } else { 1070 });
        }
        1069 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(1070);
        }
        1070 => {
            return Some(1071);
        }
        1071 => {
            l.v193 = l.v304;
            l.v176 = ((l.v308 as i64) as i32);
            l.v161 = (((((l.v308 as i64) as u64) >> 32) as i64) as u64);
            l.v310 = (((l.v308 as i64).wrapping_shr((40_i64 as u32))) as u64);
            return Some(if ((l.v336 as i64) != 0_i64) { 1072 } else { 1074 });
        }
        1072 => {
            l.v231 = ((l.v176 as i64) as i32);
            let _ = free(&[0_i64]);
            l.v176 = ((l.v231 as i64) as i32);
            return Some(1002);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v175);
            let _ = ((0_i64.wrapping_add(13_i64)), (l.v310 as i64));
            let _ = ((0_i64.wrapping_add(14_i64)), (((((l.v310 as i64) as u64) >> 8) as u8) as i64));
            let _ = ((0_i64.wrapping_add(15_i64)), (((((l.v310 as i64) as u64) >> 16) as u8) as i64));
            let _ = ((0_i64.wrapping_add(12_i64)), (l.v161 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v176 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v183);
            let _ = ((0_i64.wrapping_add(7_i64)), ((l.v312 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(24_i64)), (l.v186 as i64));
            let _ = ((0_i64.wrapping_add(25_i64)), (((((l.v186 as i64) as u64) >> 8) as u8) as i64));
            let _ = ((0_i64.wrapping_add(26_i64)), (((((l.v186 as i64) as u64) >> 16) as u8) as i64));
            let _ = ((0_i64.wrapping_add(27_i64)), (((((l.v186 as i64) as u64) >> 24) as u8) as i64));
            return Some(1076);
        }
        1076 => {
            let _ = sub_e36b90(&[0_i64]);
            l.v232 = (0_i64.wrapping_add(0_i64));
            l.v152 = (l.v324.wrapping_add(1_i64));
            l.v147 = (l.v324.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 1077 } else { 1104 });
        }
        1077 => {
            l.v319 = (0_i64.wrapping_add(3_i64));
            l.v233 = (_mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v318 = ((l.v233 as i64) as i128);
            l.v234 = l.v330;
            let _ = (((l.v330.wrapping_add(2_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v234.wrapping_add(1_i64)), (l.v233 as i64));
            let _ = ((l.v234.wrapping_add(1_i64)), l.v232);
            let _ = ((l.v234.wrapping_add(0_i64)), -1_i64);
            return Some(if (l.v147 != 0_i64) { 1078 } else { 1083 });
        }
        1078 => {
            l.v235 = (l.v152.wrapping_add(2_i64));
            return Some(1079);
        }
        1079 => {
            l.v236 = ((l.v235.wrapping_sub(16_i64)) as i32);
            return Some(if ((((l.v236 as i64) == 42_i64) || (((l.v236 as i64) == 43_i64) || ((l.v236 as i64) == 61_i64))) && ((l.v235.wrapping_sub(1_i64)) != 0_i64)) { 1080 } else { 1081 });
        }
        _ => None,
    }
}

// split-helper 28/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part27(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = free(&[0_i64]);
            return Some(1081);
        }
        1081 => {
            l.v235 = (l.v235 as i64).wrapping_add(5_i64);
            l.v147 = (l.v147 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v147 != 0_i64) { 1079 } else { 1082 });
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(if ((l.v324.wrapping_add(0_i64)) != 0_i64) { 1084 } else { 1085 });
        }
        1084 => {
            let _ = free(&[0_i64]);
            return Some(1085);
        }
        1085 => {
            l.v237 = l.v320;
            l.v238 = l.v335;
            return Some(if (l.v320 != 0_i64) { 1086 } else { 1091 });
        }
        1086 => {
            l.v239 = (l.v193.wrapping_add(1_i64));
            return Some(1087);
        }
        1087 => {
            return Some(if ((l.v239.wrapping_sub(1_i64)) != 0_i64) { 1088 } else { 1089 });
        }
        1088 => {
            let _ = free(&[0_i64]);
            return Some(1089);
        }
        1089 => {
            l.v239 = (l.v239 as i64).wrapping_add(4_i64);
            l.v237 = (l.v237 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v237 != 0_i64) { 1087 } else { 1090 });
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            return Some(if (l.v334 != 0_i64) { 1092 } else { 1093 });
        }
        1092 => {
            let _ = free(&[0_i64]);
            return Some(1093);
        }
        1093 => {
            return Some(if (l.v238 != 0_i64) { 1094 } else { 1099 });
        }
        1094 => {
            l.v240 = (l.v150.wrapping_add(1_i64));
            return Some(1095);
        }
        1095 => {
            return Some(if ((l.v240.wrapping_sub(1_i64)) != 0_i64) { 1096 } else { 1097 });
        }
        1096 => {
            let _ = free(&[0_i64]);
            return Some(1097);
        }
        1097 => {
            l.v240 = (l.v240 as i64).wrapping_add(4_i64);
            l.v238 = (l.v238 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v238 != 0_i64) { 1095 } else { 1098 });
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            return Some(if (l.v315 != 0_i64) { 1100 } else { 1102 });
        }
        1100 => {
            l.v241 = l.v150;
            return Some(1215);
        }
        1101 => {
            return Some(1102);
        }
        1102 => {
            return Some(1217);
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            l.v319 = (0_i64.wrapping_add(3_i64));
            l.v242 = ((0_i64.wrapping_add(1_i64)) as f64);
            l.v318 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v368 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v369 = (0_i64.wrapping_add(3_i64));
            return Some(if (l.v147 != 0_i64) { 1106 } else { 1111 });
        }
        1106 => {
            l.v243 = (l.v152.wrapping_add(2_i64));
            return Some(1107);
        }
        1107 => {
            l.v244 = ((l.v243.wrapping_sub(16_i64)) as i32);
            return Some(if ((((l.v244 as i64) == 42_i64) || (((l.v244 as i64) == 43_i64) || ((l.v244 as i64) == 61_i64))) && ((l.v243.wrapping_sub(1_i64)) != 0_i64)) { 1108 } else { 1109 });
        }
        1108 => {
            let _ = free(&[0_i64]);
            return Some(1109);
        }
        1109 => {
            l.v243 = (l.v243 as i64).wrapping_add(5_i64);
            l.v147 = (l.v147 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v147 != 0_i64) { 1107 } else { 1110 });
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            return Some(if ((l.v324.wrapping_add(0_i64)) != 0_i64) { 1112 } else { 1113 });
        }
        1112 => {
            let _ = free(&[0_i64]);
            return Some(1113);
        }
        1113 => {
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), l.v369);
            l.v245 = (l.v371 as i32);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1114 } else { 1115 });
        }
        1114 => {
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), __readfsqword(&[4294967272_i64]));
            let _ = (((l.v246 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(1116);
        }
        1115 => {
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            let _ = __writefsqword(&[4294967280_i64, ((l.v246 as i64).wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1116);
        }
        1116 => {
            let _ = __writefsqword(&[4294967272_i64, (((l.v246 as i64).wrapping_add(0_i64)).wrapping_add(1_i64))]);
            let _ = (l.v327, 0_i64);
            l.v328 = (0_i64 as i128);
            l.v329 = ((l.v246 as i64) as i128);
            l.v247 = malloc(&[0_i64]);
            return Some(if (l.v247 == 0_i64) { 1117 } else { 1119 });
        }
        1117 => {
            return Some(1145);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            let _ = (l.v247, 1162690887_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v247);
            let _ = ((0_i64.wrapping_add(2_i64)), 4_i64);
            l.v248 = malloc(&[0_i64]);
            return Some(if (l.v248 == 0_i64) { 1120 } else { 1122 });
        }
        _ => None,
    }
}

// split-helper 29/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part28(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e36d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1145);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            let _ = (l.v248, 1162690887_i64);
            let _ = ((l.v332.wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v248);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(2_i64)), 4_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(24_i64)), 2_i64);
            let _ = sub_e36d00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v249 = (l.v324.wrapping_add(0_i64));
            return Some(if ((l.v324.wrapping_add(0_i64)) != -1_i64) { 1123 } else { 1126 });
        }
        1123 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if (l.v249 != 0_i64) { 1124 } else { 1125 });
        }
        1124 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1125);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            l.v29 = (0_i64 as u64);
            return Some(if (((l.v245 as i64) & 1_i64) != 0_i64) { 1127 } else { 1128 });
        }
        1127 => {
            l.v29 = (0_i64 as u64);
            return Some(1128);
        }
        1128 => {
            l.v250 = 0_i64;
            return Some(if (((l.v245 as i64) & 1_i64) != 0_i64) { 1129 } else { 1130 });
        }
        1129 => {
            l.v250 = 0_i64;
            return Some(1130);
        }
        1130 => {
            l.v35 = (15_i64 as u64);
            return Some(if (((l.v245 as i64) & 1_i64) != 0_i64) { 1131 } else { 1132 });
        }
        1131 => {
            l.v35 = (4_i64 as u64);
            return Some(1132);
        }
        1132 => {
            l.v251 = malloc(&[0_i64]);
            return Some(if ((l.v251 == 0_i64) || ({ let _ = ({ let _ = (l.src.wrapping_add(0_i64)); l.v250 }); ({ let _ = ({ let _ = (l.v251.wrapping_add(4_i64)); 83_i64 }); ({ let _ = ({ let _ = l.v251; 1279874133_i64 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(0_i64)); 5_i64 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(1_i64)); l.v251 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(2_i64)); 5_i64 }); (({ l.v252 = malloc(&[0_i64]); (l.v252 as i64) }) == 0_i64) }) }) }) }) }) })) { 1133 } else { 1135 });
        }
        1133 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1137);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            l.v253 = l.v252;
            l.v311 = ((l.v245 as i64) as i32);
            l.v250 = ((5_i64.wrapping_mul((if (((l.v245 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(5_i64));
            let _ = ((l.v252.wrapping_add(4_i64)), 83_i64);
            let _ = (l.v252, 1279874133_i64);
            l.v254 = malloc(&[0_i64]);
            return Some(if (l.v254 == 0_i64) { 1136 } else { 1139 });
        }
        1136 => {
            return Some(1137);
        }
        1137 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1149);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            l.v255 = l.v254;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(3_i64)), 5_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v253);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(1_i64)), 5_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v250);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v255);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(2_i64)), l.v250);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(24_i64)), 2_i64);
            let _ = sub_e36d00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v256 = (l.v324.wrapping_add(0_i64));
            return Some(if ((l.v324.wrapping_add(0_i64)) != -1_i64) { 1140 } else { 1143 });
        }
        1140 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if (l.v256 != 0_i64) { 1141 } else { 1142 });
        }
        1141 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1142);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            l.v257 = malloc(&[0_i64]);
            return Some(if (l.v257 == 0_i64) { 1144 } else { 1147 });
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(907);
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            let _ = (l.v257, 1752457549_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v257);
            let _ = ((0_i64.wrapping_add(2_i64)), 4_i64);
            l.v258 = malloc(&[0_i64]);
            return Some(if (l.v258 == 0_i64) { 1148 } else { 1151 });
        }
        1148 => {
            return Some(1149);
        }
        1149 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1153);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            l.v259 = l.v258;
            let _ = qmemcpy(&[l.v258, ("UTILS.math".as_ptr() as i64), 10_i64]);
            l.v260 = malloc(&[0_i64]);
            return Some(if (l.v260 == 0_i64) { 1152 } else { 1155 });
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(480);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            l.v261 = l.v260;
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(3_i64)), 10_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v259);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(1_i64)), 10_i64);
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v35 as i64));
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v261);
            let _ = (((l.v332.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v35 as i64));
            let _ = (((l.v332.wrapping_add(1_i64)).wrapping_add(24_i64)), 2_i64);
            let _ = sub_e36d00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v262 = (l.v324.wrapping_add(0_i64));
            return Some(if ((l.v324.wrapping_add(0_i64)) != -1_i64) { 1156 } else { 1159 });
        }
        1156 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if (l.v262 != 0_i64) { 1157 } else { 1158 });
        }
        1157 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1158);
        }
        1158 => {
            return Some(1159);
        }
        1159 => {
            return Some(if (((l.v311 as i64) & 256_i64) != 0_i64) { 1160 } else { 1169 });
        }
        _ => None,
    }
}

// split-helper 30/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part29(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e36b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e373d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3d680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v267 = 0_i64;
            l.v268 = l.v335;
            return Some(if (((l.v311 as i64) & 1_i64) != 0_i64) { 1161 } else { 1162 });
        }
        1161 => {
            l.v268 = 0_i64;
            return Some(1162);
        }
        1162 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v268);
            l.v266 = 8_i64;
            l.v263 = l.v150;
            return Some(if (((l.v311 as i64) & 1_i64) != 0_i64) { 1163 } else { 1164 });
        }
        1163 => {
            l.v263 = 8_i64;
            return Some(1164);
        }
        1164 => {
            l.v264 = l.v315;
            return Some(if (((l.v311 as i64) & 1_i64) != 0_i64) { 1165 } else { 1166 });
        }
        1165 => {
            l.v264 = 0_i64;
            return Some(1166);
        }
        1166 => {
            l.v265 = (0_i64 as u64);
            return Some(if (((l.v311 as i64) & 1_i64) != 0_i64) { 1167 } else { 1168 });
        }
        1167 => {
            l.v265 = (l.v335 as u64);
            l.v266 = l.v150;
            l.v267 = l.v315;
            return Some(1168);
        }
        1168 => {
            return Some(1170);
        }
        1169 => {
            l.v263 = 8_i64;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v264 = 0_i64;
            l.v265 = (0_i64 as u64);
            l.v266 = 8_i64;
            l.v267 = 0_i64;
            return Some(1170);
        }
        1170 => {
            l.v269 = malloc(&[0_i64]);
            return Some(if (l.v269 == 0_i64) { 1171 } else { 1172 });
        }
        1171 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(1172);
        }
        1172 => {
            l.v270 = ((l.v331 as i64) as i8);
            let _ = (0_i64, (if ((l.v331 as i64) != 2_i64) { 1_i64 } else { 0_i64 }));
            l.v272 = 0_i64;
            return Some(if ((l.v331 as i64) == 2_i64) { 1173 } else { 1174 });
        }
        1173 => {
            l.v272 = 0_i64;
            return Some(1174);
        }
        1174 => {
            l.v70 = ((if (((l.v312 as i64).wrapping_add(0_i64)) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v273 = (l.v327 as i128);
            l.v274 = (_mm_load_si128(&[(l.v328 as i64)]) as i128);
            let _ = ((l.v269.wrapping_add(2_i64)), _mm_load_si128(&[(l.v329 as i64)]));
            let _ = ((l.v269.wrapping_add(1_i64)), (l.v274 as i64));
            let _ = (l.v269, (l.v273 as i64));
            l.v367 = ((l.v270 as i64) as i8);
            l.v362 = ((l.v311 as i64) as i32);
            l.v364 = ((l.v311 as i64) as i8);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)), l.v267);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v266);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v265 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(3_i64)), 8_i64);
            let _ = memset(&[(l.ptr.wrapping_add(2_i64)), 0_i64, 24_i64]);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(3_i64)), 1_i64);
            l.v338 = ((l.v311 as i64) as i8);
            l.v360 = 0_i64;
            l.v361 = 0_i64;
            l.v365 = ((if (l.v70 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v339 = 1_i64;
            l.v340 = l.v269;
            l.v341 = 1_i64;
            l.v342 = 0_i64;
            l.v343 = 8_i64;
            l.v344 = (0_i64 as i128);
            l.v345 = 8_i64;
            l.v346 = (0_i64 as i128);
            l.v347 = 8_i64;
            l.v348 = (0_i64 as i128);
            l.v357 = -1_i64;
            l.v349 = 8_i64;
            l.v350 = 0_i64;
            l.v363 = (0_i64 as i32);
            l.v358 = l.v272;
            l.v359 = ((2_i64.wrapping_mul(0_i64)).wrapping_add(5_i64));
            l.v351 = 0_i64;
            l.v352 = 8_i64;
            l.v353 = 0_i64;
            l.v354 = l.v264;
            l.v355 = l.v263;
            l.v356 = (l.src.wrapping_add(0_i64));
            l.v366 = (0_i64 as i8);
            l.v275 = l.v304;
            l.v276 = l.v320;
            return Some(if (((l.v311 as i64) & 256_i64) == 0_i64) { 1175 } else { 1184 });
        }
        1175 => {
            l.v277 = l.v335;
            return Some(if (l.v335 != 0_i64) { 1176 } else { 1181 });
        }
        1176 => {
            l.v278 = (l.v150.wrapping_add(1_i64));
            return Some(1177);
        }
        1177 => {
            return Some(if ((l.v278.wrapping_sub(1_i64)) != 0_i64) { 1178 } else { 1179 });
        }
        1178 => {
            let _ = free(&[0_i64]);
            return Some(1179);
        }
        1179 => {
            l.v278 = (l.v278 as i64).wrapping_add(4_i64);
            l.v277 = (l.v277 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v277 != 0_i64) { 1177 } else { 1180 });
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            return Some(if (l.v315 != 0_i64) { 1182 } else { 1183 });
        }
        1182 => {
            let _ = free(&[0_i64]);
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            return Some(if (l.v276 != 0_i64) { 1185 } else { 1188 });
        }
        1185 => {
            l.v279 = (32_i64.wrapping_mul(l.v320));
            l.v280 = (0_i64 as u64);
            return Some(1186);
        }
        1186 => {
            let _ = sub_e37100(&[0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [(l.v304.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v280 as i64).wrapping_div(_d) } }).wrapping_add(3_i64))))]); 0_i64 }), (0_i64.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v280 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))), (0_i64.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v280 as i64).wrapping_div(_d) } }).wrapping_add(2_i64))))]);
            l.v280 = ((l.v280 as i64).wrapping_add(32_i64) as u64);
            return Some(if (l.v279 != (l.v280 as i64)) { 1186 } else { 1187 });
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            return Some(if ((l.v311 as i64) != 0_i64) { 1189 } else { 1190 });
        }
        1189 => {
            let _ = sub_e37100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(1190);
        }
        1190 => {
            let _ = sub_e373d0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v368 as i64).wrapping_add(1_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]);
            l.v281 = ((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v324, ((l.v332.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64]);
            l.v282 = l.v320;
            return Some(if (((l.v332.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 1191 } else { 1199 });
        }
        1191 => {
            l.v283 = l.v330;
            let _ = (((l.v330.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v324.wrapping_add(2_i64)));
            let _ = ((l.v283.wrapping_add(1_i64)), _mm_load_si128(&[l.v324]));
            let _ = ((l.v283.wrapping_add(1_i64)), l.v281);
            let _ = ((l.v283.wrapping_add(0_i64)), -1_i64);
            let _ = sub_e3d680(&[0_i64]);
            let _ = sub_e36b90(&[0_i64]);
            return Some(if (l.v282 != 0_i64) { 1192 } else { 1197 });
        }
        1192 => {
            l.v284 = (l.v304.wrapping_add(1_i64));
            return Some(1193);
        }
        1193 => {
            return Some(if ((l.v284.wrapping_sub(1_i64)) != 0_i64) { 1194 } else { 1195 });
        }
        1194 => {
            let _ = free(&[0_i64]);
            return Some(1195);
        }
        1195 => {
            l.v284 = (l.v284 as i64).wrapping_add(4_i64);
            l.v282 = (l.v282 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v282 != 0_i64) { 1193 } else { 1196 });
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            return Some(1213);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            let _ = qmemcpy(&[l.v377, l.v324, 24_i64]);
            l.v214 = l.v351;
            l.v6 = (l.v352 as u64);
            l.v7 = l.v353;
            l.v351 = 0_i64;
            l.v352 = 8_i64;
            l.v353 = 0_i64;
            return Some(if (l.v7 >= 2_i64) { 1200 } else { 1205 });
        }
        _ => None,
    }
}

// split-helper 31/31 | addr=0xe2f7e0 | source=crates/kr-script/src/ks/lex.rs:240 | blocks=1200..1220
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e2f7e0_part30(l: &mut LocalsE2F7E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3d680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3da00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.v301 = ((l.v6 as i64) as u64);
            l.v302 = l.v7;
            return Some(if (l.v7 >= 21_i64) { 1201 } else { 1203 });
        }
        1201 => {
            return Some(173);
        }
        1202 => {
            return Some(1203);
        }
        1203 => {
            let _ = sub_e3da00(&[0_i64, 0_i64]);
            return Some(174);
        }
        1204 => {
            return Some(1205);
        }
        1205 => {
            return Some(1206);
        }
        1206 => {
            l.v285 = l.v330;
            let _ = (((l.v330.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v377.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = (l.v285, _mm_load_si128(&[l.v377]));
            let _ = (((l.v285.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v214);
            let _ = (((l.v285.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v6 as i64));
            let _ = (((l.v285.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v7);
            let _ = sub_e3d680(&[0_i64]);
            let _ = sub_e36b90(&[0_i64]);
            return Some(if (l.v282 != 0_i64) { 1207 } else { 1212 });
        }
        1207 => {
            l.v286 = (l.v275.wrapping_add(1_i64));
            return Some(1208);
        }
        1208 => {
            return Some(if ((l.v286.wrapping_sub(1_i64)) != 0_i64) { 1209 } else { 1210 });
        }
        1209 => {
            let _ = free(&[0_i64]);
            return Some(1210);
        }
        1210 => {
            l.v286 = (l.v286 as i64).wrapping_add(4_i64);
            l.v282 = (l.v282 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v282 != 0_i64) { 1208 } else { 1211 });
        }
        1211 => {
            return Some(1212);
        }
        1212 => {
            return Some(1213);
        }
        1213 => {
            return Some(if (l.v334 != 0_i64) { 1214 } else { 1216 });
        }
        1214 => {
            l.v241 = l.v275;
            return Some(1215);
        }
        1215 => {
            let _ = free(&[0_i64]);
            return Some(1216);
        }
        1216 => {
            return Some(1217);
        }
        1217 => {
            return Some(if (l.v374 != 0_i64) { 1218 } else { 1219 });
        }
        1218 => {
            let _ = free(&[0_i64]);
            return Some(1219);
        }
        1219 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe2f7e0 | size=14811B | source=crates/kr-script/src/ks/lex.rs:240
// attributed_module=kr_script::ks::lex | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/lex.rs:138 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e2f7e0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i32, mut a5: i64) {
    let mut l = LocalsE2F7E0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i8,
        v102: 0_i64,
        v103: 0_i64,
        v104: false,
        v105: false,
        v106: false,
        v107: false,
        v108: false,
        v109: 0_i32,
        v11: 0_i8,
        v110: 0_i32,
        v111: 0_i32,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i32,
        v116: 0_u64,
        v117: 0_i32,
        v118: 0_u32,
        v119: 0_u32,
        v12: 0_i64,
        v120: 0_i32,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i32,
        v124: 0_i32,
        v125: 0_i32,
        v126: 0_u32,
        v127: 0_u32,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i32,
        v131: 0_i64,
        v132: 0_u32,
        v133: 0_i32,
        v134: false,
        v135: 0_u64,
        v136: 0_i32,
        v137: 0_i32,
        v138: 0_i32,
        v139: 0_i32,
        v14: 0_u32,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i8,
        v15: 0_i32,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i32,
        v160: 0.0_f64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u64,
        v166: 0_u64,
        v167: 0_u64,
        v168: 0_u64,
        v169: 0_u64,
        v17: 0_i32,
        v170: 0_u8,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u8,
        v174: 0_i8,
        v175: 0_i64,
        v176: 0_i32,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_u32,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i128,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_u64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i8,
        v190: 0_i64,
        v191: 0_i32,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i64,
        v20: 0_u64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_u64,
        v21: 0_u32,
        v210: 0_i128,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i8,
        v22: 0_i8,
        v220: 0_i64,
        v221: 0_i8,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i32,
        v227: 0_i32,
        v228: 0_i32,
        v229: 0_u8,
        v23: 0_i8,
        v230: 0_i128,
        v231: 0_i32,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i32,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i32,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0.0_f64,
        v243: 0_i64,
        v244: 0_i32,
        v245: 0_i32,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i32,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u32,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_u64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i8,
        v272: 0_i64,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_u64,
        v289: 0_i64,
        v29: 0_u64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i32,
        v293: 0_i32,
        v294: 0_i32,
        v295: 0_u8,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i8,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0.0_f64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_u64,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_u64,
        v311: 0_i32,
        v312: 0_i128,
        v313: 0_u8,
        v314: 0_i128,
        v315: 0_i64,
        v318: 0_i128,
        v319: 0_i64,
        v32: 0_i32,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i128,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i128,
        v326: 0_i8,
        v327: 0_i64,
        v328: 0_i128,
        v329: 0_i128,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i32,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_u64,
        v338: 0_i8,
        v339: 0_i64,
        v34: 0_i32,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i128,
        v345: 0_i64,
        v346: 0_i128,
        v347: 0_i64,
        v348: 0_i128,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i32,
        v363: 0_i32,
        v364: 0_i8,
        v365: false,
        v366: 0_i8,
        v367: 0_i8,
        v368: 0_i128,
        v369: 0_i64,
        v37: 0_u64,
        v370: 0_u64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_u64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v38: 0_u32,
        v39: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u32,
        v44: 0_i32,
        v45: 0_u32,
        v46: false,
        v47: false,
        v48: 0_u32,
        v49: false,
        v50: false,
        v51: 0_u32,
        v52: 0_i32,
        v53: 0_u32,
        v54: false,
        v55: false,
        v56: 0_i32,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i32,
        v6: 0_u64,
        v60: 0_i8,
        v61: 0_i32,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_u64,
        v7: 0_i64,
        v70: false,
        v71: 0_u32,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i8,
        v79: 0_u32,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i8,
        v83: 0_u32,
        v84: 0_u64,
        v85: 0_u32,
        v86: 0_i32,
        v87: 0_u64,
        v88: 0_i32,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i32,
        v96: 0_i32,
        v97: 0_i32,
        v98: 0_i64,
        v99: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e2f7e0_part0(&mut l, _pc),
            1 => sub_e2f7e0_part1(&mut l, _pc),
            2 => sub_e2f7e0_part2(&mut l, _pc),
            3 => sub_e2f7e0_part3(&mut l, _pc),
            4 => sub_e2f7e0_part4(&mut l, _pc),
            5 => sub_e2f7e0_part5(&mut l, _pc),
            6 => sub_e2f7e0_part6(&mut l, _pc),
            7 => sub_e2f7e0_part7(&mut l, _pc),
            8 => sub_e2f7e0_part8(&mut l, _pc),
            9 => sub_e2f7e0_part9(&mut l, _pc),
            10 => sub_e2f7e0_part10(&mut l, _pc),
            11 => sub_e2f7e0_part11(&mut l, _pc),
            12 => sub_e2f7e0_part12(&mut l, _pc),
            13 => sub_e2f7e0_part13(&mut l, _pc),
            14 => sub_e2f7e0_part14(&mut l, _pc),
            15 => sub_e2f7e0_part15(&mut l, _pc),
            16 => sub_e2f7e0_part16(&mut l, _pc),
            17 => sub_e2f7e0_part17(&mut l, _pc),
            18 => sub_e2f7e0_part18(&mut l, _pc),
            19 => sub_e2f7e0_part19(&mut l, _pc),
            20 => sub_e2f7e0_part20(&mut l, _pc),
            21 => sub_e2f7e0_part21(&mut l, _pc),
            22 => sub_e2f7e0_part22(&mut l, _pc),
            23 => sub_e2f7e0_part23(&mut l, _pc),
            24 => sub_e2f7e0_part24(&mut l, _pc),
            25 => sub_e2f7e0_part25(&mut l, _pc),
            26 => sub_e2f7e0_part26(&mut l, _pc),
            27 => sub_e2f7e0_part27(&mut l, _pc),
            28 => sub_e2f7e0_part28(&mut l, _pc),
            29 => sub_e2f7e0_part29(&mut l, _pc),
            30 => sub_e2f7e0_part30(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
