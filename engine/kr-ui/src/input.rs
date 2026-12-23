// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/input.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=502 | chunks=13
#[allow(dead_code)]
struct Locals10C5BC0 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    result: i64,
    result2: i64,
    v1: i64,
    v10: i64,
    v100: i32,
    v101: i32,
    v102: i64,
    v103: i8,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v11: i64,
    v110: u64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v116: u64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i32,
    v125: i64,
    v126: i64,
    v127: i32,
    v128: i32,
    v129: i32,
    v13: i64,
    v130: i32,
    v131: i32,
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
    v142: i32,
    v143: i32,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i32,
    v151: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v161: i64,
    v162: i64,
    v163: u32,
    v164: i64,
    v165: i64,
    v166: u32,
    v167: u32,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: u32,
    v171: u32,
    v172: i64,
    v173: i64,
    v174: u32,
    v175: u32,
    v176: i64,
    v177: i64,
    v178: u32,
    v179: u32,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: u32,
    v183: u32,
    v184: i64,
    v185: i64,
    v186: u32,
    v187: u32,
    v188: i64,
    v189: i64,
    v19: i32,
    v190: u32,
    v191: u32,
    v192: i64,
    v193: i64,
    v194: u32,
    v195: u32,
    v196: i64,
    v197: u32,
    v198: u32,
    v199: i32,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i32,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i32,
    v21: i32,
    v210: i32,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i8,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v224: u64,
    v225: i64,
    v226: i64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i32,
    v238: i8,
    v24: i64,
    v240: i64,
    v241: i32,
    v242: u32,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i32,
    v25: i64,
    v250: i32,
    v251: i8,
    v252: i8,
    v253: i32,
    v254: i32,
    v255: i32,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i8,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v268: u64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v274: u64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i32,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v288: i64,
    v289: u32,
    v29: i8,
    v290: i64,
    v291: i64,
    v292: u32,
    v293: u32,
    v294: i64,
    v295: i64,
    v296: u32,
    v297: u32,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i32,
    v300: u32,
    v301: u32,
    v302: i64,
    v303: i64,
    v304: u32,
    v305: u32,
    v306: i64,
    v307: i64,
    v308: u32,
    v309: u32,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: u32,
    v313: u32,
    v314: i64,
    v315: i64,
    v316: u32,
    v317: u32,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: u32,
    v321: u32,
    v322: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i32,
    v37: i32,
    v38: i32,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i32,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i32,
    v50: i32,
    v51: i32,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i32,
    v58: i64,
    v59: i64,
    v6: i32,
    v60: i64,
    v61: i64,
    v62: i32,
    v63: i8,
    v64: i32,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i32,
    v69: i32,
    v7: i64,
    v70: i64,
    v71: i8,
    v72: i64,
    v73: i64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i64,
    v8: i64,
    v80: u64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i32,
    v86: i32,
    v87: i32,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i32,
    v99: i32,
    _ret: i64,
}

// split-helper 1/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part0(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(382);
        }
        2 => {
            return Some(9);
        }
        3 => {
            l.v2 = (l.a2 as i64);
            return Some(if (0_i64 < -64_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(480);
        }
        5 => {
            return Some(8);
        }
        6 => {
            return Some(382);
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
            l.v4 = l.v3;
            panic!("runtime panic");
            l.v6 = ((l.v5 as i64) as i32);
            l.v8 = l.v7;
            l.v10 = l.v9;
            l.v12 = l.v11;
            l.v14 = l.v13;
            return Some(12);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v15 = l.v14;
            l.v16 = l.v12;
            l.v17 = l.v10;
            l.v18 = l.v8;
            l.v19 = ((l.v6 as i64) as i32);
            l.v20 = (l.v19 as i64);
            l.v21 = ((l.v19 as i64) as i32);
            l.v22 = l.v18;
            l.v23 = l.v17;
            l.v24 = l.v16;
            l.v25 = l.v20;
            l.v26 = l.v15;
            l.v27 = l.v17;
            l.v28 = l.v18;
            return Some(if (l.v1 < 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(485);
        }
        14 => {
            return Some(29);
        }
        15 => {
            return Some(if (l.v17 == l.v20) { 16 } else { 18 });
        }
        16 => {
            return Some(487);
        }
        17 => {
            return Some(28);
        }
        18 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(492);
        }
        20 => {
            return Some(27);
        }
        21 => {
            l.v21 = ((l.v19 as i64) as i32);
            l.v22 = l.v18;
            l.v23 = l.v17;
            l.v24 = l.v16;
            l.v25 = l.v20;
            l.v26 = l.v15;
            l.v27 = l.v17;
            l.v28 = l.v18;
            return Some(if (0_i64 < -64_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(485);
        }
        23 => {
            return Some(26);
        }
        24 => {
            return Some(492);
        }
        25 => {
            return Some(26);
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
            return Some(30);
        }
        30 => {
            l.v29 = (1_i64 as i8);
            l.v5 = ((l.v30 as i64) as i32);
            l.v7 = l.a1;
            l.v9 = l.v1;
            l.v11 = l.a1;
            l.v3 = 0_i64;
            l.v13 = l.v31;
            return Some(10);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v33 = l.v32;
            l.v35 = l.v34;
            l.v37 = ((l.v36 as i64) as i32);
            return Some(if ((l.v37 as i64) > 0_i64) { 33 } else { 47 });
        }
        33 => {
            return Some(if ((l.v37 as i64) > 0_i64) { 34 } else { 40 });
        }
        34 => {
            l.v39 = l.v33;
            l.v38 = ((l.v37 as i64) as i32);
            l.v41 = l.v35;
            l.v40 = l.v33;
            return Some(if ((l.v37 as i64) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(92);
        }
        36 => {
            return Some(39);
        }
        37 => {
            return Some(94);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part1(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v39 = l.v33;
            l.v38 = ((l.v37 as i64) as i32);
            l.v41 = l.v35;
            l.v40 = l.v33;
            return Some(if (0_i64 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(94);
        }
        42 => {
            return Some(45);
        }
        43 => {
            return Some(92);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(61);
        }
        47 => {
            return Some(if ((l.v37 as i64) > 0_i64) { 48 } else { 54 });
        }
        48 => {
            l.v39 = l.v33;
            l.v38 = ((l.v37 as i64) as i32);
            l.v41 = l.v35;
            l.v40 = l.v33;
            return Some(if ((l.v37 as i64) == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(92);
        }
        50 => {
            return Some(53);
        }
        51 => {
            return Some(94);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(60);
        }
        54 => {
            l.v39 = l.v33;
            l.v38 = ((l.v37 as i64) as i32);
            l.v41 = l.v35;
            l.v40 = l.v33;
            return Some(if ((l.v37 as i64) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(92);
        }
        56 => {
            return Some(59);
        }
        57 => {
            return Some(94);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v43 = l.v42;
            l.v45 = l.v44;
            l.v47 = ((l.v46 as i64) as i32);
            return Some(if ((l.v47 as i64) > 0_i64) { 63 } else { 77 });
        }
        63 => {
            return Some(if ((l.v47 as i64) > 0_i64) { 64 } else { 70 });
        }
        64 => {
            l.v39 = l.v43;
            l.v38 = ((l.v47 as i64) as i32);
            l.v41 = l.v45;
            l.v40 = l.v43;
            return Some(if ((l.v47 as i64) == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(92);
        }
        66 => {
            return Some(69);
        }
        67 => {
            return Some(94);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(76);
        }
        70 => {
            l.v39 = l.v43;
            l.v38 = ((l.v47 as i64) as i32);
            l.v41 = l.v45;
            l.v40 = l.v43;
            return Some(if ((l.v47 as i64) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(92);
        }
        72 => {
            return Some(75);
        }
        73 => {
            return Some(94);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(91);
        }
        77 => {
            return Some(if ((l.v47 as i64) > 0_i64) { 78 } else { 84 });
        }
        78 => {
            l.v39 = l.v43;
            l.v38 = ((l.v47 as i64) as i32);
            l.v41 = l.v45;
            l.v40 = l.v43;
            return Some(if ((l.v47 as i64) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(92);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part2(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(94);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(90);
        }
        84 => {
            l.v39 = l.v43;
            l.v38 = ((l.v47 as i64) as i32);
            l.v41 = l.v45;
            l.v40 = l.v43;
            return Some(if ((l.v47 as i64) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(92);
        }
        86 => {
            return Some(89);
        }
        87 => {
            return Some(94);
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
            l.v49 = (l.v48.wrapping_add(1_i64));
            l.v50 = (1_i64 as i32);
            l.v51 = (l.v49 as i32);
            l.v52 = l.v49;
            l.v53 = l.v49;
            l.v54 = 1_i64;
            l.v55 = l.v39;
            return Some(102);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v248 = l.v41;
            l.v289 = ((l.v38 as i64) as u32);
            l.v290 = 0_i64;
            l.v291 = 0_i64;
            l.v292 = (0_i64 as u32);
            l.v293 = (0_i64 as u32);
            l.v294 = (0_i64.wrapping_add(94_i64));
            l.v295 = 0_i64;
            l.v296 = (0_i64 as u32);
            l.v297 = (0_i64 as u32);
            l.v298 = (0_i64.wrapping_add(47_i64));
            l.v299 = 0_i64;
            l.v300 = (0_i64 as u32);
            l.v301 = (0_i64 as u32);
            l.v302 = (0_i64.wrapping_add(24_i64));
            l.v303 = 0_i64;
            l.v304 = (0_i64 as u32);
            l.v305 = (0_i64 as u32);
            l.v306 = (0_i64.wrapping_add(12_i64));
            l.v307 = 0_i64;
            l.v308 = (0_i64 as u32);
            l.v309 = (0_i64 as u32);
            l.v310 = (0_i64.wrapping_add(6_i64));
            l.v311 = 0_i64;
            l.v312 = (0_i64 as u32);
            l.v313 = (0_i64 as u32);
            l.v314 = (0_i64.wrapping_add(3_i64));
            l.v315 = 0_i64;
            l.v316 = (0_i64 as u32);
            l.v317 = (0_i64 as u32);
            l.v318 = 0_i64;
            l.v319 = 0_i64;
            l.v320 = (0_i64 as u32);
            l.v321 = (0_i64 as u32);
            l.v322 = 0_i64;
            return Some(if (0_i64 < (l.v289 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(321);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v50 = ((l.v69 as i64) as i32);
            l.v51 = ((l.v68 as i64) as i32);
            l.v52 = l.v67;
            l.v53 = l.v48;
            l.v54 = l.v66;
            l.v55 = l.v40;
            return Some(if (0_i64 > (l.v289 as i64)) { 98 } else { 100 });
        }
        98 => {
            return Some(321);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(102);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v56 = ((l.v50 as i64) as i32);
            l.v57 = ((l.v51 as i64) as i32);
            l.v58 = l.v52;
            l.v59 = l.v53;
            l.v60 = l.v54;
            l.v61 = l.v55;
            l.v62 = ((l.v50 as i64) as i32);
            l.v63 = (4_i64 as i8);
            l.v64 = ((l.v51 as i64) as i32);
            return Some(if (l.v55 == l.a1) { 103 } else { 105 });
        }
        103 => {
            return Some(325);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(300);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v5 = ((l.v87 as i64) as i32);
            l.v7 = l.v88;
            l.v9 = l.v89;
            l.v11 = l.v90;
            l.v3 = 0_i64;
            l.v13 = l.v91;
            return Some(if ((l.v29 as i64) == 0_i64) { 108 } else { 110 });
        }
        108 => {
            l.v4 = 0_i64;
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(10);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v94 = (l.v92.wrapping_add(l.v93));
            l.v30 = (l.v94 as i32);
            return Some(if (l.v95 == l.a1) { 113 } else { 115 });
        }
        113 => {
            return Some(472);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v97 = l.v96;
            l.v99 = ((l.v98 as i64) as i32);
            l.v101 = ((l.v100 as i64) as i32);
            l.v102 = (l.v95.wrapping_sub(1_i64));
            l.v103 = (0_i64 as i8);
            l.v104 = (l.v103 as i64);
            l.v105 = l.v97;
            l.v106 = l.v104;
            l.v107 = l.v102;
            return Some(if ((l.v103 as i64) < 0_i64) { 116 } else { 123 });
        }
        116 => {
            l.v108 = (l.v95.wrapping_sub(2_i64));
            // unsigned char v109 = *(char *)v108;
            l.v110 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 117 } else { 118 });
        }
        117 => {
            l.v112 = l.v97;
            l.v111 = l.v108;
            l.v113 = ({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v110 as i64).wrapping_rem(_d) } });
            return Some(122);
        }
        118 => {
            l.v114 = (l.v95.wrapping_sub(3_i64));
            // unsigned char v115 = *(char *)v114;
            l.v116 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 119 } else { 120 });
        }
        119 => {
            l.v118 = l.v97;
            l.v117 = l.v114;
            l.v119 = ({ let _d = 16_i64; if _d == 0 { 0_i64 } else { (l.v116 as i64).wrapping_rem(_d) } });
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part3(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v120 = (l.v95.wrapping_sub(4_i64));
            l.v121 = 0_i64;
            l.v118 = l.v121;
            l.v117 = l.v120;
            l.v119 = (l.v121 | ({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v116 as i64).wrapping_rem(_d) } }));
            return Some(121);
        }
        121 => {
            l.v112 = l.v118;
            l.v111 = l.v117;
            l.v113 = 0_i64;
            return Some(122);
        }
        122 => {
            l.v105 = l.v112;
            l.v106 = 0_i64;
            l.v107 = l.v111;
            return Some(123);
        }
        123 => {
            l.v31 = l.v106;
            l.v122 = l.v105;
            l.v123 = 0_i64;
            l.v124 = (0_i64 as i32);
            return Some(if (0_i64 < 2_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(136);
        }
        125 => {
            return Some(135);
        }
        126 => {
            return Some(if (0_i64 == 3_i64) { 127 } else { 129 });
        }
        127 => {
            l.v125 = 0_i64;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v124 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v122;
            return Some(223);
        }
        128 => {
            return Some(134);
        }
        129 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if (0_i64 == 4_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(12);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(136);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v131 = (0_i64 as i32);
            l.v132 = 0_i64;
            l.v133 = (l.v132.wrapping_shr((32_i64 as u32)));
            return Some(if (l.v1 <= l.v133) { 137 } else { 141 });
        }
        137 => {
            l.v5 = ((l.v30 as i64) as i32);
            l.v7 = l.a1;
            l.v9 = l.v1;
            l.v11 = l.a1;
            l.v3 = 3_i64;
            l.v13 = l.v31;
            return Some(if ((l.v131 as i64) == (0_i64.wrapping_neg())) { 138 } else { 140 });
        }
        138 => {
            return Some(10);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v5 = ((l.v30 as i64) as i32);
            l.v7 = l.a1;
            l.v9 = l.v1;
            l.v11 = l.a1;
            l.v3 = 0_i64;
            l.v13 = l.v31;
            return Some(if ((l.v29 as i64) != 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(10);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if ((l.v131 as i64) == -1_i64) { 145 } else { 173 });
        }
        145 => {
            return Some(if (l.v132 != 0_i64) { 146 } else { 156 });
        }
        146 => {
            return Some(if (l.v1 <= l.v133) { 147 } else { 151 });
        }
        147 => {
            l.v143 = ((l.v30 as i64) as i32);
            l.v149 = l.a1;
            l.v147 = l.v1;
            l.v145 = l.a1;
            l.v139 = l.v31;
            l.v135 = l.v133;
            return Some(if (l.v133 != l.v1) { 148 } else { 150 });
        }
        148 => {
            return Some(481);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(155);
        }
        151 => {
            l.v143 = ((l.v30 as i64) as i32);
            l.v149 = l.a1;
            l.v147 = l.v1;
            l.v145 = l.a1;
            l.v139 = l.v31;
            l.v135 = l.v133;
            return Some(if (0_i64 <= 191_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(481);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(if (l.v133 == l.v1) { 157 } else { 159 });
        }
        157 => {
            panic!("runtime panic");
            l.v142 = ((l.v30 as i64) as i32);
            l.v148 = l.a1;
            l.v146 = l.v1;
            l.v144 = l.a1;
            l.v138 = l.v31;
            l.v2 = l.v123;
            l.v134 = l.v1;
            return Some(480);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v151 = (l.v133.wrapping_add(l.a1));
            // unsigned char v152 = *(char *)v151;
            l.v153 = 0_i64;
            l.v154 = l.v122;
            l.v155 = l.v153;
            return Some(if (0_i64 < 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part4(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v156 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v153.wrapping_rem(_d) } }) as u64);
            l.v157 = 0_i64;
            return Some(if (0_i64 < 224_i64) { 161 } else { 162 });
        }
        161 => {
            l.v154 = l.v157;
            l.v155 = 0_i64;
            return Some(166);
        }
        162 => {
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 163 } else { 164 });
        }
        163 => {
            l.v154 = l.v158;
            l.v155 = 0_i64;
            return Some(165);
        }
        164 => {
            // unsigned char v160 = *(char *)(v151 + 3);
            l.v154 = l.v158;
            l.v155 = 0_i64;
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v161 = 0_i64;
            l.v150 = (0_i64 as i32);
            l.v136 = l.v161;
            l.v140 = l.v154;
            l.v137 = l.v161;
            l.v141 = l.v154;
            return Some(if ((l.v30 as i64) != 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(182);
        }
        169 => {
            return Some(172);
        }
        170 => {
            return Some(209);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(179);
        }
        173 => {
            l.v162 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v131 as i64).wrapping_rem(_d) } });
            l.v150 = ((l.v131 as i64) as i32);
            l.v136 = l.v162;
            l.v140 = l.v122;
            l.v137 = l.v162;
            l.v141 = l.v122;
            return Some(if (l.v132 == 0_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(209);
        }
        175 => {
            return Some(178);
        }
        176 => {
            return Some(182);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v164 = 0_i64;
            l.v165 = 0_i64;
            l.v166 = (0_i64 as u32);
            l.v167 = (0_i64 as u32);
            l.v168 = (0_i64.wrapping_add(94_i64));
            l.v169 = 0_i64;
            l.v170 = (0_i64 as u32);
            l.v171 = (0_i64 as u32);
            l.v172 = (0_i64.wrapping_add(47_i64));
            l.v173 = 0_i64;
            l.v174 = (0_i64 as u32);
            l.v175 = (0_i64 as u32);
            l.v176 = (0_i64.wrapping_add(24_i64));
            l.v177 = 0_i64;
            l.v178 = (0_i64 as u32);
            l.v179 = (0_i64 as u32);
            l.v180 = (0_i64.wrapping_add(12_i64));
            l.v181 = 0_i64;
            l.v182 = (0_i64 as u32);
            l.v183 = (0_i64 as u32);
            l.v184 = (0_i64.wrapping_add(6_i64));
            l.v185 = 0_i64;
            l.v186 = (0_i64 as u32);
            l.v187 = (0_i64 as u32);
            l.v188 = (0_i64.wrapping_add(3_i64));
            l.v189 = 0_i64;
            l.v190 = (0_i64 as u32);
            l.v191 = (0_i64 as u32);
            l.v192 = 0_i64;
            l.v193 = 0_i64;
            l.v194 = (0_i64 as u32);
            l.v195 = (0_i64 as u32);
            l.v196 = 0_i64;
            l.v197 = (0_i64 as u32);
            l.v198 = (0_i64 as u32);
            l.v100 = (0_i64 as i32);
            l.v98 = ((l.v199 as i64) as i32);
            l.v96 = 0_i64;
            return Some(112);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v200 = l.v140;
            l.v201 = ((l.v124 as i64) as i32);
            l.v202 = l.v136;
            l.v203 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v124 as i64).wrapping_rem(_d) } });
            l.v204 = l.v200;
            return Some(if ((l.v124 as i64) == -1_i64) { 183 } else { 207 });
        }
        183 => {
            l.v210 = ((l.v30 as i64) as i32);
            l.v216 = l.a1;
            l.v214 = l.v1;
            l.v212 = l.a1;
            l.v208 = l.v31;
            return Some(if (l.v132 == 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(483);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(if (l.v1 <= l.v133) { 187 } else { 191 });
        }
        187 => {
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (l.v133 != l.v1) { 188 } else { 190 });
        }
        188 => {
            return Some(482);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(195);
        }
        191 => {
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (0_i64 <= 191_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(482);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v218 = (0_i64 as i8);
            l.v219 = (l.v218 as i64);
            l.v220 = l.v200;
            l.v221 = l.v219;
            return Some(if ((l.v218 as i64) < 0_i64) { 196 } else { 203 });
        }
        196 => {
            l.v222 = (l.v133.wrapping_add(l.a1));
            // unsigned char v223 = *(char *)(v222 - 2);
            l.v224 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 197 } else { 198 });
        }
        197 => {
            l.v225 = l.v200;
            l.v226 = ({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v224 as i64).wrapping_rem(_d) } });
            return Some(202);
        }
        198 => {
            // unsigned char v227 = *(char *)(v222 - 3);
            l.v228 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 199 } else { 200 });
        }
        199 => {
            l.v229 = l.v200;
            l.v230 = ({ let _d = 16_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_rem(_d) } });
            return Some(201);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part5(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v231 = 0_i64;
            l.v229 = l.v231;
            l.v230 = (l.v231 | ({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_rem(_d) } }));
            return Some(201);
        }
        201 => {
            l.v225 = l.v229;
            l.v226 = 0_i64;
            return Some(202);
        }
        202 => {
            l.v220 = l.v225;
            l.v221 = 0_i64;
            return Some(203);
        }
        203 => {
            l.v232 = l.v221;
            l.v233 = l.v220;
            l.v234 = 0_i64;
            l.v201 = (0_i64 as i32);
            l.v202 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v150 as i64).wrapping_rem(_d) } });
            l.v203 = 0_i64;
            l.v204 = l.v233;
            return Some(if ((l.v150 as i64) == -1_i64) { 204 } else { 206 });
        }
        204 => {
            panic!("runtime panic");
            l.v21 = ((l.v30 as i64) as i32);
            l.v22 = l.a1;
            l.v23 = l.v1;
            l.v24 = l.a1;
            l.v25 = l.v233;
            l.v26 = l.v31;
            l.v27 = l.v232;
            l.v28 = 0_i64;
            return Some(485);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(228);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(match l.v288 {
                _ => 222, /* unrecovered default arm at 0x10c5bc0 */
            });
        }
        210 => {
            return Some(30);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(30);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(30);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v201 = ((l.v124 as i64) as i32);
            l.v202 = l.v137;
            l.v203 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v124 as i64).wrapping_rem(_d) } });
            l.v204 = l.v141;
            return Some(if ((l.v124 as i64) == -1_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(30);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(228);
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
            l.v253 = ((l.v128 as i64) as i32);
            l.v254 = ((l.v129 as i64) as i32);
            l.v255 = ((l.v127 as i64) as i32);
            l.v93 = l.v125;
            l.v256 = l.v126;
            l.v257 = l.v31;
            l.v258 = l.v107;
            l.v5 = (0_i64 as i32);
            l.v7 = l.a1;
            l.v9 = l.v1;
            l.v11 = l.a1;
            l.v3 = 1_i64;
            l.v13 = l.v31;
            return Some(if ((l.v30 as i64) == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(10);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(397);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v235 = l.v203;
            l.v236 = l.v202;
            l.v237 = ((l.v201 as i64) as i32);
            l.v238 = (l.v235 as i8);
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            // unsigned char v239;
            return Some(match (l.v238 as i64) {
                _ => 284, /* unrecovered default arm at 0x10c5bc0 */
            });
        }
        229 => {
            l.v125 = l.v133;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v204;
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if (l.v236 != 7_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(12);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(223);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(12);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(12);
        }
        237 => {
            return Some(238);
        }
        238 => {
            // v239 = (char)v236;
            return Some(if (0_i64 < 8_i64) { 239 } else { 243 });
        }
        239 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if (0_i64 != 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part6(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(12);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v240 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v236.wrapping_rem(_d) } });
            return Some(if ((l.v238 as i64) == 6_i64) { 244 } else { 260 });
        }
        244 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if (0_i64 >= 16_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(12);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v125 = l.v133;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v240;
            return Some(if (0_i64 == 0_i64) { 248 } else { 257 });
        }
        248 => {
            l.v125 = l.v133;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v240;
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(match 0_i64 {
                _ => 256, /* unrecovered default arm at 0x10c5bc0 */
            });
        }
        249 => {
            return Some(287);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(223);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(12);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(259);
        }
        257 => {
            return Some(223);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(282);
        }
        260 => {
            l.v242 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v235.wrapping_rem(_d) } }) as u32);
            l.v241 = (l.v240 as i32);
            return Some(if (0_i64 == 0_i64) { 261 } else { 266 });
        }
        261 => {
            l.result2 = l.v236;
            return Some(if ((l.v241 as i64) < 16_i64) { 262 } else { 264 });
        }
        262 => {
            l._ret = l.result2;
            return None;
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(327);
        }
        265 => {
            return Some(281);
        }
        266 => {
            l.v125 = l.v133;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v240;
            return Some(match 0_i64 {
                _ => 280, /* unrecovered default arm at 0x10c5bc0 */
            });
        }
        267 => {
            return Some(223);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(223);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(223);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(223);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(223);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(327);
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

// split-helper 8/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part7(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v100 = (1_i64 as i32);
            l.v98 = (((l.v199 as i64).wrapping_sub(1_i64)) as i32);
            l.v96 = 1_i64;
            return Some(112);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v62 = ((l.v101 as i64) as i32);
            l.v63 = (4_i64 as i8);
            l.v64 = ((l.v99 as i64) as i32);
            return Some(if (l.v132 != 0_i64) { 288 } else { 324 });
        }
        288 => {
            return Some(if (l.v1 <= l.v133) { 289 } else { 293 });
        }
        289 => {
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (l.v133 != l.v1) { 290 } else { 292 });
        }
        290 => {
            return Some(482);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v243 = (l.v133.wrapping_add(l.a1));
            return Some(297);
        }
        293 => {
            l.v244 = (l.v133.wrapping_add(l.a1));
            l.v243 = l.v244;
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (0_i64 <= 191_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(482);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v245 = (l.v101 as i64);
            l.v246 = (l.v99 as i64);
            l.v56 = ((l.v101 as i64) as i32);
            l.v57 = ((l.v99 as i64) as i32);
            l.v58 = l.v246;
            l.v59 = 0_i64;
            l.v60 = l.v245;
            l.v61 = l.v243;
            return Some(298);
        }
        298 => {
            return Some(if true { 299 } else { 320 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v65 = l.v61;
            l.v66 = l.v60;
            l.v48 = l.v59;
            l.v67 = l.v58;
            l.v68 = ((l.v57 as i64) as i32);
            l.v69 = ((l.v56 as i64) as i32);
            l.v70 = (l.v65.wrapping_sub(1_i64));
            l.v71 = (0_i64 as i8);
            l.v72 = (l.v71 as i64);
            return Some(if ((l.v71 as i64) < 0_i64) { 301 } else { 313 });
        }
        301 => {
            l.v73 = (l.v65.wrapping_sub(2_i64));
            // unsigned char v74 = *(char *)v73;
            l.v75 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 302 } else { 303 });
        }
        302 => {
            l.v76 = l.v73;
            l.v77 = ({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v75 as i64).wrapping_rem(_d) } });
            return Some(307);
        }
        303 => {
            l.v78 = (l.v65.wrapping_sub(3_i64));
            // unsigned char v79 = *(char *)v78;
            l.v80 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 304 } else { 305 });
        }
        304 => {
            l.v81 = l.v78;
            l.v82 = ({ let _d = 16_i64; if _d == 0 { 0_i64 } else { (l.v80 as i64).wrapping_rem(_d) } });
            return Some(306);
        }
        305 => {
            l.v83 = (l.v65.wrapping_sub(4_i64));
            l.v81 = l.v83;
            l.v82 = 0_i64;
            return Some(306);
        }
        306 => {
            l.v76 = l.v81;
            l.v77 = 0_i64;
            return Some(307);
        }
        307 => {
            l.v84 = 0_i64;
            l.v85 = (l.v84 as i32);
            l.v46 = ((l.v85 as i64) as i32);
            l.v44 = l.v84;
            l.v42 = l.v76;
            l.v36 = ((l.v85 as i64) as i32);
            l.v34 = l.v84;
            l.v32 = l.v76;
            return Some(if ((l.v85 as i64) > 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(32);
        }
        309 => {
            return Some(312);
        }
        310 => {
            return Some(62);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(319);
        }
        313 => {
            l.v86 = ((l.v71 as i64) as i32);
            l.v46 = ((l.v86 as i64) as i32);
            l.v44 = l.v72;
            l.v42 = l.v70;
            l.v36 = ((l.v86 as i64) as i32);
            l.v34 = l.v72;
            l.v32 = l.v70;
            return Some(if ((l.v86 as i64) > 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(32);
        }
        315 => {
            return Some(318);
        }
        316 => {
            return Some(62);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(298);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part8(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v62 = ((l.v69 as i64) as i32);
            l.v63 = (4_i64 as i8);
            l.v64 = ((l.v68 as i64) as i32);
            return Some(if (0_i64 == 1_i64) { 322 } else { 323 });
        }
        322 => {
            l.v247 = 0_i64;
            l.v62 = ((l.v69 as i64) as i32);
            l.v63 = (0_i64 as i8);
            l.v64 = ((l.v68 as i64) as i32);
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v249 = ((l.v64 as i64) as i32);
            l.v250 = ((l.v62 as i64) as i32);
            l.v251 = (((l.v63 as i64).wrapping_sub(2_i64)) as i8);
            return None;
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v125 = l.v133;
            l.v128 = ((l.v101 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v99 as i64) as i32);
            l.v126 = l.v240;
            return Some(if ((l.v238 as i64) != 10_i64) { 328 } else { 366 });
        }
        328 => {
            return Some(if (0_i64 == 11_i64) { 329 } else { 345 });
        }
        329 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if ((l.v238 as i64) != 11_i64) { 330 } else { 332 });
        }
        330 => {
            return Some(12);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (l.v132 != 0_i64) { 333 } else { 343 });
        }
        333 => {
            return Some(if (l.v1 <= l.v133) { 334 } else { 338 });
        }
        334 => {
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (l.v133 != l.v1) { 335 } else { 337 });
        }
        335 => {
            return Some(482);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(342);
        }
        338 => {
            // unsigned char v286 = *(char *)(v133 + a1);
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (0_i64 <= 191_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(482);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            // function_19f4e40((int64_t *)&v29, a1, v133, v235);
            return Some(377);
        }
        344 => {
            return Some(365);
        }
        345 => {
            return Some(if ((l.v241 as i64) == 5_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(287);
        }
        347 => {
            return Some(364);
        }
        348 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            return Some(if ((l.v241 as i64) == 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(12);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(if (l.v132 != 0_i64) { 352 } else { 362 });
        }
        352 => {
            return Some(if (l.v1 <= l.v133) { 353 } else { 357 });
        }
        353 => {
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (l.v133 != l.v1) { 354 } else { 356 });
        }
        354 => {
            return Some(482);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(361);
        }
        357 => {
            // unsigned char v287 = *(char *)(v133 + a1);
            l.v209 = ((l.v30 as i64) as i32);
            l.v215 = l.a1;
            l.v213 = l.v1;
            l.v211 = l.a1;
            l.v207 = l.v31;
            l.v206 = 0_i64;
            l.v205 = l.v133;
            return Some(if (0_i64 <= 191_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(482);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part9(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            // function_19f4f30((int64_t *)&v29, a1, v133, v235);
            return Some(377);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(368);
        }
        366 => {
            return Some(223);
        }
        367 => {
            return Some(368);
        }
        368 => {
            // lab_dec_label_pc_unknown:;
            l.v252 = ((l.v251 as i64) as i8);
            l.v125 = l.v133;
            l.v128 = ((l.v250 as i64) as i32);
            l.v129 = ((l.v237 as i64) as i32);
            l.v127 = ((l.v249 as i64) as i32);
            l.v126 = 5_i64;
            return Some(if ((l.v252 as i64) != 1_i64) { 369 } else { 375 });
        }
        369 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v31;
            l.v87 = ((l.v30 as i64) as i32);
            l.v88 = l.a1;
            l.v89 = l.v1;
            l.v90 = l.a1;
            l.v91 = l.v31;
            return Some(if ((l.v252 as i64) != 2_i64) { 370 } else { 372 });
        }
        370 => {
            return Some(107);
        }
        371 => {
            return Some(374);
        }
        372 => {
            return Some(12);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(223);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v249 = ((l.v99 as i64) as i32);
            l.v250 = ((l.v101 as i64) as i32);
            l.v251 = (0_i64 as i8);
            l.v87 = ((l.v30 as i64) as i32);
            l.v88 = l.a1;
            l.v89 = l.v1;
            l.v90 = l.a1;
            l.v91 = l.v31;
            return Some(if (0_i64 < 2_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(107);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return None;
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v29 = (0_i64 as i8);
            return Some(if (l.v1 == 0_i64) { 383 } else { 385 });
        }
        383 => {
            l._ret = 0_i64;
            return None;
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v217 = (l.a1.wrapping_sub(1_i64));
            l.v260 = (0_i64 as i8);
            l.v261 = (l.v260 as i64);
            l.v262 = (l.v1.wrapping_add(l.a1));
            return Some(if ((l.v260 as i64) < 0_i64) { 386 } else { 393 });
        }
        386 => {
            l.v266 = (l.v262.wrapping_sub(2_i64));
            // unsigned char v267 = *(char *)v266;
            l.v268 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 387 } else { 388 });
        }
        387 => {
            l.v270 = l.a3;
            l.v269 = l.v266;
            l.v271 = ({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v268 as i64).wrapping_rem(_d) } });
            return Some(392);
        }
        388 => {
            l.v272 = (l.v262.wrapping_sub(3_i64));
            // unsigned char v273 = *(char *)v272;
            l.v274 = (0_i64 as u64);
            return Some(if (0_i64 > -65_i64) { 389 } else { 390 });
        }
        389 => {
            l.v276 = l.a3;
            l.v275 = l.v272;
            l.v277 = ({ let _d = 16_i64; if _d == 0 { 0_i64 } else { (l.v274 as i64).wrapping_rem(_d) } });
            return Some(391);
        }
        390 => {
            l.v278 = (l.v262.wrapping_sub(4_i64));
            l.v279 = 0_i64;
            l.v276 = l.v279;
            l.v275 = l.v278;
            l.v277 = (l.v279 | ({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v274 as i64).wrapping_rem(_d) } }));
            return Some(391);
        }
        391 => {
            l.v270 = l.v276;
            l.v269 = l.v275;
            l.v271 = 0_i64;
            return Some(392);
        }
        392 => {
            l.v265 = l.v270;
            l.v264 = 0_i64;
            l.v263 = l.v269;
            return Some(394);
        }
        393 => {
            l.v265 = l.a3;
            l.v264 = l.v261;
            l.v263 = (l.v262.wrapping_sub(1_i64));
            return Some(394);
        }
        394 => {
            l.v253 = (0_i64 as i32);
            l.v93 = l.v1;
            l.v256 = l.v265;
            l.v257 = l.v264;
            l.v258 = l.v263;
            return Some(395);
        }
        395 => {
            return Some(if true { 396 } else { 471 });
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v95 = l.v258;
            l.v259 = l.v257;
            l.v199 = ((l.v255 as i64) as i32);
            l.v130 = ((l.v254 as i64) as i32);
            l.v163 = (l.v259 as u32);
            l.v92 = -1_i64;
            return Some(if ((l.v163 as i64) >= 128_i64) { 398 } else { 401 });
        }
        398 => {
            l.v92 = -2_i64;
            return Some(if ((l.v163 as i64) >= 0_i64) { 399 } else { 400 });
        }
        399 => {
            l.v92 = 0_i64;
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part10(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v100 = ((l.v253 as i64) as i32);
            l.v98 = ((l.v199 as i64) as i32);
            l.v96 = l.v256;
            return Some(if ((l.v253 as i64) != 1_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(112);
        }
        403 => {
            return Some(470);
        }
        404 => {
            return Some(if ((l.v199 as i64) == 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(180);
        }
        406 => {
            return Some(469);
        }
        407 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 408 } else { 438 });
        }
        408 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 409 } else { 423 });
        }
        409 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 410 } else { 416 });
        }
        410 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 411 } else { 413 });
        }
        411 => {
            return Some(285);
        }
        412 => {
            return Some(415);
        }
        413 => {
            return Some(180);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(422);
        }
        416 => {
            return Some(if (0_i64 == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(180);
        }
        418 => {
            return Some(421);
        }
        419 => {
            return Some(285);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(437);
        }
        423 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 424 } else { 430 });
        }
        424 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 425 } else { 427 });
        }
        425 => {
            return Some(285);
        }
        426 => {
            return Some(429);
        }
        427 => {
            return Some(180);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(436);
        }
        430 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(285);
        }
        432 => {
            return Some(435);
        }
        433 => {
            return Some(180);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(468);
        }
        438 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 439 } else { 453 });
        }
        439 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 440 } else { 446 });
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part11(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 441 } else { 443 });
        }
        441 => {
            return Some(285);
        }
        442 => {
            return Some(445);
        }
        443 => {
            return Some(180);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(452);
        }
        446 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(285);
        }
        448 => {
            return Some(451);
        }
        449 => {
            return Some(180);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(467);
        }
        453 => {
            return Some(if ((l.v163 as i64) > 0_i64) { 454 } else { 460 });
        }
        454 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(285);
        }
        456 => {
            return Some(459);
        }
        457 => {
            return Some(180);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(466);
        }
        460 => {
            return Some(if ((l.v163 as i64) == 0_i64) { 461 } else { 463 });
        }
        461 => {
            return Some(285);
        }
        462 => {
            return Some(465);
        }
        463 => {
            return Some(180);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(395);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v6 = ((l.v30 as i64) as i32);
            l.v8 = l.a1;
            l.v10 = l.v1;
            l.v12 = l.a1;
            l.v14 = l.v259;
            l.v280 = ((l.v30 as i64) as i32);
            l.v281 = l.a1;
            l.v282 = l.v1;
            l.v283 = l.a1;
            l.v284 = l.v259;
            return Some(if (l.v94 != 0_i64) { 473 } else { 475 });
        }
        473 => {
            return Some(478);
        }
        474 => {
            return Some(477);
        }
        475 => {
            return Some(12);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            // function_19f4ca0((int64_t *)&v29, v284 & 0xffffffff);
            l.v5 = ((l.v280 as i64) as i32);
            l.v7 = l.v281;
            l.v9 = l.v282;
            l.v11 = l.v283;
            l.v3 = 1_i64;
            l.v13 = l.v284;
            return Some(10);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0x10c5bc0 | source=crates/kr-ui/src/input.rs:48 | blocks=480..502
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5bc0_part12(l: &mut Locals10C5BC0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            // function_1726a0(a1, v2, 0, v1, &g405);
            l.v143 = ((l.v142 as i64) as i32);
            l.v149 = l.v148;
            l.v147 = l.v146;
            l.v145 = l.v144;
            l.v139 = l.v138;
            l.v135 = l.v134;
            return Some(481);
        }
        481 => {
            // function_1726a0(a1, v1, (int32_t)v135, v1, (char (**)[26])&g411);
            l.v209 = ((l.v143 as i64) as i32);
            l.v215 = l.v149;
            l.v213 = l.v147;
            l.v211 = l.v145;
            l.v207 = l.v139;
            l.v206 = 0_i64;
            l.v205 = l.v135;
            return Some(482);
        }
        482 => {
            // function_1726a0(a1, v1, 0, v205, (char (**)[26])v206);
            l.v210 = ((l.v209 as i64) as i32);
            l.v216 = l.v215;
            l.v214 = l.v213;
            l.v212 = l.v211;
            l.v208 = l.v207;
            return Some(483);
        }
        483 => {
            panic!("runtime panic");
            l.v87 = ((l.v210 as i64) as i32);
            l.v88 = l.v216;
            l.v89 = l.v214;
            l.v90 = l.v212;
            l.v91 = l.v208;
            return Some(107);
        }
        484 => {
            return Some(485);
        }
        485 => {
            // function_1726a0(v28, v27, (int32_t)v25, v1, (char (**)[26])&g408);
            l.v280 = ((l.v21 as i64) as i32);
            l.v281 = l.v22;
            l.v282 = l.v23;
            l.v283 = l.v24;
            l.v284 = l.v26;
            return Some(478);
        }
        486 => {
            return Some(487);
        }
        487 => {
            l.v285 = (l.v18.wrapping_add(l.v20));
            return Some(if (l.v285 == 0_i64) { 488 } else { 490 });
        }
        488 => {
            l._ret = 0_i64;
            return None;
        }
        489 => {
            return Some(490);
        }
        490 => {
            l._ret = (l.v285.wrapping_sub(l.v16));
            return None;
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(if (l.v1 == l.v17) { 493 } else { 495 });
        }
        493 => {
            return Some(487);
        }
        494 => {
            return Some(501);
        }
        495 => {
            l.v21 = ((l.v19 as i64) as i32);
            l.v22 = l.v18;
            l.v23 = l.v17;
            l.v24 = l.v16;
            l.v25 = l.v20;
            l.v26 = l.v15;
            l.v27 = l.v17;
            l.v28 = l.v18;
            return Some(if (0_i64 < -64_i64) { 496 } else { 498 });
        }
        496 => {
            return Some(485);
        }
        497 => {
            return Some(500);
        }
        498 => {
            return Some(487);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x10c5bc0 | size=3652B | source=crates/kr-ui/src/input.rs:48
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c5bc0(a1: i64, a2: u64, a3: i64, a4: i64) -> i64 {
    let mut l = Locals10C5BC0 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i32,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i32,
        v128: 0_i32,
        v129: 0_i32,
        v13: 0_i64,
        v130: 0_i32,
        v131: 0_i32,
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
        v142: 0_i32,
        v143: 0_i32,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i32,
        v151: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_u32,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u32,
        v167: 0_u32,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_u32,
        v171: 0_u32,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_u32,
        v175: 0_u32,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_u32,
        v179: 0_u32,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_u32,
        v183: 0_u32,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_u32,
        v187: 0_u32,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_u32,
        v191: 0_u32,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_u32,
        v195: 0_u32,
        v196: 0_i64,
        v197: 0_u32,
        v198: 0_u32,
        v199: 0_i32,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i32,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i32,
        v21: 0_i32,
        v210: 0_i32,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i8,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_i64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i32,
        v238: 0_i8,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i32,
        v242: 0_u32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i32,
        v25: 0_i64,
        v250: 0_i32,
        v251: 0_i8,
        v252: 0_i8,
        v253: 0_i32,
        v254: 0_i32,
        v255: 0_i32,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i8,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v268: 0_u64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v274: 0_u64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i32,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v288: 0_i64,
        v289: 0_u32,
        v29: 0_i8,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_u32,
        v293: 0_u32,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u32,
        v297: 0_u32,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i32,
        v300: 0_u32,
        v301: 0_u32,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_u32,
        v305: 0_u32,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_u32,
        v309: 0_u32,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u32,
        v313: 0_u32,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_u32,
        v317: 0_u32,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_u32,
        v321: 0_u32,
        v322: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i32,
        v37: 0_i32,
        v38: 0_i32,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i32,
        v50: 0_i32,
        v51: 0_i32,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i32,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i32,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_i8,
        v64: 0_i32,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i32,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i8,
        v72: 0_i64,
        v73: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i32,
        v86: 0_i32,
        v87: 0_i32,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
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
            0 => sub_10c5bc0_part0(&mut l, _pc),
            1 => sub_10c5bc0_part1(&mut l, _pc),
            2 => sub_10c5bc0_part2(&mut l, _pc),
            3 => sub_10c5bc0_part3(&mut l, _pc),
            4 => sub_10c5bc0_part4(&mut l, _pc),
            5 => sub_10c5bc0_part5(&mut l, _pc),
            6 => sub_10c5bc0_part6(&mut l, _pc),
            7 => sub_10c5bc0_part7(&mut l, _pc),
            8 => sub_10c5bc0_part8(&mut l, _pc),
            9 => sub_10c5bc0_part9(&mut l, _pc),
            10 => sub_10c5bc0_part10(&mut l, _pc),
            11 => sub_10c5bc0_part11(&mut l, _pc),
            12 => sub_10c5bc0_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x10c5a50 | size=256B | source=crates/kr-ui/src/input.rs:55
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c5a50(a1: i64, result: u64, a3: u64) -> i64 {
    let mut v1: i64 = 0_i64;
    if ((result as i64) <= (a3 as i64)) {
        return (result as i64);
    }
    if ((a3 as i64) != 0_i64) {
        if (0_i64 < -64_i64) {
            return 0_i64;
        }
    }
    v1 = 0_i64;
    return 0_i64;
    0_i64
}

// split-locals | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=298 | chunks=8
#[allow(dead_code)]
struct Locals10C6AA0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    data: i64,
    mem: Vec<u8>,
    mem2: i64,
    result: i64,
    size: u64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i32,
    v108: i64,
    v109: i8,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i8,
    v120: i64,
    v121: i64,
    v122: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: u64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i64,
    v157: bool,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i128,
    v163: i64,
    v164: i128,
    v165: i128,
    v166: i128,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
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
    v36: i64,
    v37: i64,
    v38: u32,
    v39: i64,
    v4: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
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
    v69: i64,
    v7: i64,
    v70: u64,
    v71: i64,
    v72: i64,
    v74: i64,
    v75: i64,
    v77: i32,
    v78: i64,
    v79: u64,
    v8: i64,
    v80: u64,
    v81: i64,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: i64,
    v86: i32,
    v88: i32,
    v89: i32,
    v9: i64,
    v90: i32,
    v91: i128,
    v92: i128,
    v93: i64,
    v94: bool,
    v95: i64,
    v96: i64,
    v97: u32,
    v98: u32,
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part0(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = 0_i64;
            return Some(if (l.v2 == 0_i64) { 1 } else { 4 });
        }
        1 => {
            l.v3 = 0_i64;
            // *(int64_t *)a1 = 0;
            // *(int64_t *)(a1 + 8) = 8;
            // *(int64_t *)(a1 + 16) = 0;
            l.result = 8_i64;
            return Some(2);
        }
        2 => {
            l._ret = l.result;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.mem = vec![0u8; (96_i64 as usize).min(65536)];
            l.size = (l.v2 as u64);
            // unsigned char v40;
            return Some(if !l.mem.is_empty() { 5 } else { 182 });
        }
        5 => {
            l.v55 = (l.mem.len() as i64);
            // *mem = v2 - a2;
            l.v43 = (l.v55.wrapping_add(8_i64));
            // *(int64_t *)v43 = v2;
            l.v45 = (l.v55.wrapping_add(16_i64));
            // *(int64_t *)v45 = a3;
            l.v36 = 4_i64;
            // memcpy: memcpy(&v3, &v1, 200);
            l.v56 = 0_i64;
            l.v21 = 0_i64;
            l.v57 = 1_i64;
            return Some(if (l.v56 != 0_i64) { 6 } else { 14 });
        }
        6 => {
            l.v58 = 40_i64;
            l.v59 = 1_i64;
            return Some(if (l.v59 == l.v36) { 7 } else { 8 });
        }
        7 => {
            // function_1dc630(&v36, (int32_t)v59, 1, 8, 24);
            return Some(8);
        }
        8 => {
            l.v60 = (l.v58.wrapping_add(l.v55));
            // *(int64_t *)(v60 - 16) = v56 - v61;
            // *(int64_t *)(v60 - 8) = v56;
            // *(int64_t *)v60 = 200;
            l.v62 = (l.v59.wrapping_add(1_i64));
            l.v63 = 0_i64;
            // v58 += 24;
            l.v21 = l.v59;
            l.v57 = l.v62;
            return Some(9);
        }
        9 => {
            return Some(if (l.v63 != 0_i64) { 10 } else { 13 });
        }
        10 => {
            l.v59 = l.v62;
            return Some(if (l.v59 == l.v36) { 11 } else { 12 });
        }
        11 => {
            // function_1dc630(&v36, (int32_t)v59, 1, 8, 24);
            return Some(12);
        }
        12 => {
            l.v60 = (l.v58.wrapping_add(l.v55));
            // *(int64_t *)(v60 - 16) = v63 - v61;
            // *(int64_t *)(v60 - 8) = v63;
            // *(int64_t *)v60 = 200;
            l.v62 = (l.v59.wrapping_add(1_i64));
            l.v63 = 0_i64;
            // v58 += 24;
            l.v21 = l.v59;
            l.v57 = l.v62;
            return Some(9);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.size = (l.v57 as u64);
            l.mem2 = 0_i64;
            return Some(if (l.mem2 == 0_i64) { 15 } else { 17 });
        }
        15 => {
            panic!("allocation failed");
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v37 = l.mem2;
            l.v47 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v7 = l.v21;
            l.v13 = 0_i64;
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 121 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v8 = l.v7;
            l.v54 = ((l.v53 as i64) as i128);
            l.v51 = ((l.v50 as i64) as i128);
            l.v48 = ((l.v47 as i64) as i128);
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            l.v67 = 32_i64;
            return Some(if (l.v66 != 0_i64) { 21 } else { 30 });
        }
        21 => {
            // unsigned char v68 = *(char *)v65;
            l.v69 = 0_i64;
            l.v67 = l.v69;
            return Some(if (0_i64 < 0_i64) { 22 } else { 29 });
        }
        22 => {
            l.v70 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v69.wrapping_rem(_d) } }) as u64);
            l.v71 = 0_i64;
            l.v29 = l.v71;
            return Some(if (0_i64 < 224_i64) { 23 } else { 24 });
        }
        23 => {
            l.v67 = 0_i64;
            return Some(28);
        }
        24 => {
            l.v72 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 25 } else { 26 });
        }
        25 => {
            l.v67 = 0_i64;
            return Some(27);
        }
        26 => {
            // unsigned char v73 = *(char *)(v65 + 3);
            l.v67 = 0_i64;
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v20 = (l.v67 as u64);
            l.v74 = (l.v66.wrapping_add(l.v65));
            l.v75 = l.v65;
            return Some(31);
        }
        31 => {
            return Some(if (l.v75 != l.v74) { 32 } else { 63 });
        }
        32 => {
            // unsigned char v76 = *(char *)v75;
            return Some(if (0_i64 < 0_i64) { 33 } else { 49 });
        }
        33 => {
            l.v79 = (0_i64 as u64);
            l.v80 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v79 as i64).wrapping_rem(_d) } }) as u64);
            l.v81 = 0_i64;
            l.v82 = (l.v75.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 34 } else { 38 });
        }
        34 => {
            l.v83 = (0_i64 as i32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            l.v77 = ((l.v83 as i64) as i32);
            l.v78 = l.v82;
            return Some(if ((l.v83 as i64) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(184);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(48);
        }
        38 => {
            l.v84 = 0_i64;
            l.v29 = l.v84;
            l.v85 = (l.v75.wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 39 } else { 43 });
        }
        39 => {
            l.v86 = (0_i64 as i32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            l.v77 = ((l.v86 as i64) as i32);
            l.v78 = l.v85;
            return Some(if ((l.v86 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part1(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(184);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(47);
        }
        43 => {
            // unsigned char v87 = *(char *)v85;
            l.v88 = (0_i64 as i32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            l.v77 = ((l.v88 as i64) as i32);
            l.v78 = (l.v75.wrapping_add(4_i64));
            return Some(if ((l.v88 as i64) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(184);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(53);
        }
        49 => {
            l.v89 = (0_i64 as i32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            return Some(if ((l.v89 as i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(184);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v77 = ((l.v89 as i64) as i32);
            l.v78 = (l.v75.wrapping_add(1_i64));
            return Some(53);
        }
        53 => {
            l.v90 = ((l.v77 as i64) as i32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            return Some(if ((l.v90 as i64) == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(184);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            return Some(if (0_i64 != 15_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(184);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v93 = l.v78;
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (5_i64 as i8);
            return Some(if (((l.v90 as i64).wrapping_sub(8592_i64)) < 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(184);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v75 = l.v93;
            return Some(31);
        }
        63 => {
            l.v38 = ((l.v20 as i64) as u32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v74;
            l.v5 = l.v8;
            l.v12 = (2_i64 as i8);
            return Some(if ((l.v38 as i64) < 12448_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(184);
        }
        65 => {
            return Some(120);
        }
        66 => {
            l.v94 = (0_i64 != 0_i64);
            l.v95 = 0_i64;
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v95;
            l.v5 = l.v8;
            l.v12 = (3_i64 as i8);
            return Some(if ((l.v94 as i64) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(184);
        }
        68 => {
            return Some(119);
        }
        69 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v95;
            l.v5 = l.v8;
            l.v12 = (4_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(184);
        }
        71 => {
            return Some(118);
        }
        72 => {
            l.v96 = ((l.v20 as i64).wrapping_add(4294967287_i64));
            l.v39 = 0_i64;
            l.v97 = (l.v96 as u32);
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(184);
        }
        74 => {
            return Some(117);
        }
        75 => {
            return Some(if ((l.v38 as i64) >= 133_i64) { 76 } else { 114 });
        }
        76 => {
            l.v98 = (0_i64 as u32);
            return Some(if ((l.v98 as i64) > 31_i64) { 77 } else { 95 });
        }
        77 => {
            return Some(if ((l.v98 as i64) == 32_i64) { 78 } else { 84 });
        }
        78 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(184);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part2(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(270);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(94);
        }
        84 => {
            return Some(if ((l.v98 as i64) != 48_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(270);
        }
        86 => {
            return Some(93);
        }
        87 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (0_i64 as i8);
            return Some(if ((l.v38 as i64) == 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(184);
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(270);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(113);
        }
        95 => {
            return Some(if ((l.v98 as i64) == 0_i64) { 96 } else { 102 });
        }
        96 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(184);
        }
        98 => {
            return Some(101);
        }
        99 => {
            return Some(270);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(112);
        }
        102 => {
            return Some(if ((l.v98 as i64) != 22_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(270);
        }
        104 => {
            return Some(111);
        }
        105 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (0_i64 as i8);
            return Some(if ((l.v38 as i64) == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(184);
        }
        107 => {
            return Some(110);
        }
        108 => {
            return Some(270);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(116);
        }
        114 => {
            return Some(270);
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
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part3(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(18);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v3 = 0_i64;
            l.v34 = 0_i64;
            l.v27 = l.v25;
            l.v31 = 0_i64;
            l.v16 = 0_i64;
            return Some(123);
        }
        123 => {
            return Some(if true { 124 } else { 180 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v99 = l.v16;
            l.v100 = l.v27;
            return Some(if (l.v99 >= (l.size as i64)) { 126 } else { 128 });
        }
        126 => {
            return Some(180);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v32 = l.v31;
            l.v35 = l.v34;
            // v40 = *(char *)(v99 + v37);
            l.v41 = 0_i64;
            l.v101 = (l.v99.wrapping_add(1_i64));
            l.v22 = l.v100;
            l.v18 = l.v101;
            return Some(if (0_i64 <= 4_i64) { 129 } else { 165 });
        }
        129 => {
            l.v10 = l.v101;
            return Some(if (0_i64 != 1_i64) { 130 } else { 137 });
        }
        130 => {
            l.v102 = (l.v99.wrapping_sub(l.v6));
            l.v103 = l.v101;
            l.v22 = l.v100;
            l.v18 = l.v103;
            return Some(131);
        }
        131 => {
            return Some(if (0_i64 == 0_i64) { 132 } else { 136 });
        }
        132 => {
            // v102++;
            l.v104 = (l.v103.wrapping_add(1_i64));
            return Some(if (l.v102 == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(189);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v103 = l.v104;
            l.v22 = l.v100;
            l.v18 = l.v103;
            return Some(131);
        }
        136 => {
            return Some(164);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if true { 139 } else { 163 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v11 = l.v10;
            return Some(if (0_i64 != 1_i64) { 141 } else { 160 });
        }
        141 => {
            l.v42 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = (l.v105.wrapping_add(l.v55));
            l.v44 = 0_i64;
            return Some(if (l.v44 != 1_i64) { 142 } else { 150 });
        }
        142 => {
            l.v22 = l.v42;
            l.v18 = l.v11;
            return Some(if (l.v44 != 3_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(163);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.data = 0_i64;
            l.v107 = (0_i64 as i32);
            l.v17 = l.data;
            l.v22 = l.v42;
            l.v18 = l.v11;
            return Some(if ((l.v107 as i64) != 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(163);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(205);
        }
        149 => {
            return Some(159);
        }
        150 => {
            l.v108 = 0_i64;
            l.v109 = (0_i64 as i8);
            l.v17 = l.v108;
            return Some(if ((l.v109 as i64) == 39_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(205);
        }
        152 => {
            return Some(158);
        }
        153 => {
            l.v28 = l.v42;
            return Some(if (0_i64 != 46_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(163);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(223);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(162);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part4(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v19 = (l.v11.wrapping_add(1_i64));
            return Some(200);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(138);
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
            l.v110 = l.v18;
            l.v111 = 0_i64;
            return Some(if (l.v110 < (l.size as i64)) { 167 } else { 173 });
        }
        167 => {
            l.v9 = 0_i64;
            l.v14 = l.v110;
            l.v33 = l.v35;
            l.v26 = l.v111;
            l.v30 = l.v32;
            l.v15 = l.v110;
            return Some(if (0_i64 == 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(261);
        }
        169 => {
            return Some(172);
        }
        170 => {
            return Some(266);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(179);
        }
        173 => {
            l.v9 = l.a3;
            l.v14 = l.v110;
            l.v33 = l.v35;
            l.v26 = l.v111;
            l.v30 = l.v32;
            l.v15 = l.v110;
            return Some(if (0_i64 != 0_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(266);
        }
        175 => {
            return Some(178);
        }
        176 => {
            return Some(261);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(123);
        }
        180 => {
            l.v29 = l.v99;
            panic!("index out of bounds");
            l.v4 = l.v99;
            l.v23 = l.v100;
            return Some(181);
        }
        181 => {
            panic!("index out of bounds");
            return Some(182);
        }
        182 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v6 = l.v5;
            l.v25 = l.v24;
            // *(char *)(v13 + v37) = v12;
            l.v112 = (l.v13.wrapping_add(1_i64));
            l.v47 = ((l.v46 as i64) as i128);
            l.v50 = ((l.v49 as i64) as i128);
            l.v53 = ((l.v52 as i64) as i128);
            l.v7 = l.v6;
            l.v13 = l.v112;
            return Some(if (l.v112 == (l.size as i64)) { 185 } else { 187 });
        }
        185 => {
            return Some(122);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(20);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v9 = l.a3;
            l.v14 = (l.size as i64);
            l.v113 = l.v35;
            return Some(if (0_i64 != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(266);
        }
        191 => {
            return Some(194);
        }
        192 => {
            return Some(195);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            // *(int64_t *)(a1 + 16) = v113;
            // __asm_movups_96(*(int128_t *)&v29, __asm_movups((int128_t)v3));
            // free(mem2);
            l.result = 0_i64;
            return Some(if (l.v36 != 0_i64) { 196 } else { 198 });
        }
        196 => {
            l.mem.clear();
            l._ret = 0_i64;
            return None;
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(2);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part5(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v10 = l.v19;
            return Some(if (l.v19 == (l.size as i64)) { 201 } else { 203 });
        }
        201 => {
            return Some(189);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(140);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v114 = l.v17;
            l.v115 = (l.v11.wrapping_add(1_i64));
            l.v116 = l.v42;
            return Some(if (l.v115 >= (l.size as i64)) { 206 } else { 208 });
        }
        206 => {
            return Some(215);
        }
        207 => {
            return Some(214);
        }
        208 => {
            l.v19 = l.v115;
            l.v116 = l.v37;
            return Some(if (0_i64 == 1_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(200);
        }
        210 => {
            return Some(213);
        }
        211 => {
            return Some(215);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v117 = l.v116;
            l.v22 = l.v117;
            l.v18 = l.v11;
            return Some(if (l.v44 != 1_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(166);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v28 = l.v117;
            l.v22 = l.v117;
            l.v18 = l.v11;
            return Some(if (0_i64 != 46_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(166);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(223);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v118 = (l.v11.wrapping_sub(1_i64));
            l.v29 = l.v118;
            l.v4 = l.v118;
            l.v23 = l.v28;
            return Some(if (l.v118 >= (l.size as i64)) { 224 } else { 226 });
        }
        224 => {
            return Some(181);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v119 = 0_i64;
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = l.v120;
            return Some(227);
        }
        227 => {
            return Some(if (l.v122 != l.v121) { 228 } else { 241 });
        }
        228 => {
            // unsigned char v123 = *(char *)v122;
            l.v124 = 0_i64;
            return Some(if (0_i64 >= 0_i64) { 229 } else { 230 });
        }
        229 => {
            l.v125 = (l.v122.wrapping_add(1_i64));
            l.v126 = l.v124;
            return Some(237);
        }
        230 => {
            l.v127 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v124.wrapping_rem(_d) } }) as u64);
            l.v128 = 0_i64;
            l.v129 = (l.v122.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 231 } else { 232 });
        }
        231 => {
            l.v125 = l.v129;
            l.v126 = 0_i64;
            return Some(236);
        }
        232 => {
            l.v130 = 0_i64;
            l.v29 = l.v130;
            l.v131 = (l.v122.wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 233 } else { 234 });
        }
        233 => {
            l.v125 = l.v131;
            l.v126 = 0_i64;
            return Some(235);
        }
        234 => {
            // unsigned char v132 = *(char *)v131;
            l.v125 = (l.v122.wrapping_add(4_i64));
            l.v126 = 0_i64;
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v133 = l.v125;
            l.v22 = l.v121;
            l.v18 = l.v11;
            return Some(if (l.v126 < 48_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(166);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part6(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v122 = l.v133;
            return Some(227);
        }
        241 => {
            l.v134 = (l.v11.wrapping_add(1_i64));
            l.v22 = l.v121;
            l.v18 = l.v11;
            return Some(if (l.v134 >= (l.size as i64)) { 242 } else { 244 });
        }
        242 => {
            return Some(166);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            l.v137 = l.v136;
            l.v19 = l.v134;
            return Some(245);
        }
        245 => {
            return Some(if (l.v137 != 0_i64) { 246 } else { 259 });
        }
        246 => {
            // unsigned char v138 = *(char *)v137;
            l.v139 = 0_i64;
            return Some(if (0_i64 >= 0_i64) { 247 } else { 248 });
        }
        247 => {
            l.v140 = (l.v137.wrapping_add(1_i64));
            l.v141 = l.v139;
            return Some(255);
        }
        248 => {
            l.v142 = ({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v139.wrapping_rem(_d) } });
            l.v29 = l.v142;
            l.v143 = 0_i64;
            l.v144 = (l.v137.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 249 } else { 250 });
        }
        249 => {
            l.v140 = l.v144;
            l.v141 = 0_i64;
            return Some(254);
        }
        250 => {
            l.v145 = 0_i64;
            l.v146 = (l.v137.wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 251 } else { 252 });
        }
        251 => {
            l.v140 = l.v146;
            l.v141 = 0_i64;
            return Some(253);
        }
        252 => {
            // unsigned char v147 = *(char *)v146;
            l.v140 = (l.v137.wrapping_add(4_i64));
            l.v141 = 0_i64;
            return Some(253);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v148 = l.v140;
            l.v22 = l.v140;
            l.v18 = l.v11;
            return Some(if (l.v141 < 48_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(166);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v137 = l.v148;
            l.v19 = l.v134;
            return Some(245);
        }
        259 => {
            return Some(200);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v34 = l.v33;
            l.v27 = l.v26;
            l.v31 = l.v30;
            l.v16 = l.v15;
            l.v113 = l.v33;
            return Some(if (l.v15 >= (l.size as i64)) { 262 } else { 264 });
        }
        262 => {
            return Some(195);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(125);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(if (l.v32 == l.v3) { 267 } else { 268 });
        }
        267 => {
            // function_1e0630(&v3);
            return Some(268);
        }
        268 => {
            l.v149 = 0_i64;
            // *(int64_t *)(v149 | 8) = v41;
            // *(int64_t *)(v149 + 16) = v9;
            l.v150 = (l.v32.wrapping_add(1_i64));
            l.v33 = l.v150;
            l.v26 = 8_i64;
            l.v30 = l.v150;
            l.v15 = l.v14;
            return Some(261);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v39;
            l.v5 = l.v8;
            l.v12 = (1_i64 as i8);
            return Some(if ((l.v38 as i64) == 95_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(184);
        }
        272 => {
            return Some(295);
        }
        273 => {
            l.v156 = ((l.v20 as i64).wrapping_add(4294967248_i64));
            l.v157 = (0_i64 != 0_i64);
            l.v152 = 0_i64;
            l.v153 = ((l.v48 as i64) as i128);
            l.v154 = ((l.v51 as i64) as i128);
            l.v155 = ((l.v54 as i64) as i128);
            l.v151 = l.v8;
            return Some(if (0_i64 != 0_i64) { 274 } else { 292 });
        }
        274 => {
            l.v46 = ((l.v48 as i64) as i128);
            l.v49 = ((l.v51 as i64) as i128);
            l.v52 = ((l.v54 as i64) as i128);
            l.v24 = l.v152;
            l.v5 = l.v8;
            l.v12 = (6_i64 as i8);
            return Some(if ((l.v38 as i64) < 170_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(184);
        }
        276 => {
            return Some(291);
        }
        277 => {
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            l.v160 = (0_i64 as i128);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v153 = ((l.v162 as i64) as i128);
            l.v154 = ((l.v161 as i64) as i128);
            l.v155 = ((l.v160 as i64) as i128);
            l.v151 = l.v21;
            return Some(if (l.v159 != 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(296);
        }
        279 => {
            return Some(290);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x10c6aa0 | source=crates/kr-ui/src/input.rs:107 | blocks=280..298
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c6aa0_part7(l: &mut Locals10C6AA0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v46 = ((l.v162 as i64) as i128);
            l.v49 = ((l.v161 as i64) as i128);
            l.v52 = ((l.v160 as i64) as i128);
            l.v24 = l.v152;
            l.v5 = l.v21;
            l.v12 = (6_i64 as i8);
            return Some(if ((l.v38 as i64) < 178_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(184);
        }
        282 => {
            return Some(289);
        }
        283 => {
            l.v163 = 0_i64;
            l.v164 = (0_i64 as i128);
            l.v165 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            l.v46 = ((l.v166 as i64) as i128);
            l.v49 = ((l.v165 as i64) as i128);
            l.v52 = ((l.v164 as i64) as i128);
            l.v24 = l.v152;
            l.v5 = l.v21;
            l.v12 = (6_i64 as i8);
            l.v153 = ((l.v166 as i64) as i128);
            l.v154 = ((l.v165 as i64) as i128);
            l.v155 = ((l.v164 as i64) as i128);
            l.v151 = l.v21;
            return Some(if (l.v163 == 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(184);
        }
        285 => {
            return Some(288);
        }
        286 => {
            return Some(296);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(294);
        }
        292 => {
            return Some(296);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v46 = ((l.v153 as i64) as i128);
            l.v49 = ((l.v154 as i64) as i128);
            l.v52 = ((l.v155 as i64) as i128);
            l.v24 = l.v152;
            l.v5 = l.v151;
            l.v12 = (1_i64 as i8);
            return Some(184);
        }
        297 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x10c6aa0 | size=2701B | source=crates/kr-ui/src/input.rs:107
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:107 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c6aa0(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut l = Locals10C6AA0 {
        a1,
        a2,
        a3,
        a4,
        data: 0_i64,
        mem: Vec::new(),
        mem2: 0_i64,
        result: 0_i64,
        size: 0_u64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i8,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i8,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_u64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i64,
        v157: false,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i64,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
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
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u32,
        v39: 0_i64,
        v4: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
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
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v77: 0_i32,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i32,
        v88: 0_i32,
        v89: 0_i32,
        v9: 0_i64,
        v90: 0_i32,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i64,
        v94: false,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u32,
        v98: 0_u32,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_10c6aa0_part0(&mut l, _pc),
            1 => sub_10c6aa0_part1(&mut l, _pc),
            2 => sub_10c6aa0_part2(&mut l, _pc),
            3 => sub_10c6aa0_part3(&mut l, _pc),
            4 => sub_10c6aa0_part4(&mut l, _pc),
            5 => sub_10c6aa0_part5(&mut l, _pc),
            6 => sub_10c6aa0_part6(&mut l, _pc),
            7 => sub_10c6aa0_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-hexrays | addr=0x10c48a0 | size=205B | source=crates/kr-ui/src/input.rs:211
pub fn sub_10c48a0(a1: i64, a2: i64) -> i64 {
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
        fn memcpy(
            dest: *mut core::ffi::c_void,
            src: *const core::ffi::c_void,
            n: usize,
        ) -> *mut core::ffi::c_void;
    }
    #[allow(non_snake_case)]
    let sub_1726a0 = |_ptr: i64, len: u64, start: u64, end: u64| -> ! {
        panic!("slice index {start}..{end} out of bounds or not char boundary for len {len}")
    };
    #[allow(non_snake_case)]
    let sub_16c9a0 = || -> ! { panic!("capacity overflow") };
    #[allow(non_snake_case)]
    let sub_16c973 = |align: usize, size: usize| -> ! {
        use std::alloc::{handle_alloc_error, Layout};
        handle_alloc_error(Layout::from_size_align(size, align).expect("invalid layout"));
    };
    let out = a1 as usize as *mut i64;
    let state = a2 as usize as *const u64;
    unsafe {
        let mut result: i64 = core::ptr::read_unaligned(state.add(190)) as i64;
        let v5: i64 = core::ptr::read_unaligned(state.add(191)) as i64;
        let v6: i64 = if v5 < result { v5 } else { result };
        let v7: i64 = if v5 > result { v5 } else { result };
        let v8: i64 = core::ptr::read_unaligned(state.add(182)) as i64;
        let v9: i64 = core::ptr::read_unaligned(state.add(183)) as i64;
        let base_ptr = v8 as usize as *const i8;
        if (v7 as u64) > (v9 as u64)
            || v6 != v9
                && ((v6 != 0 && *base_ptr.add(v6 as usize) <= -65)
                    || (v7 != v9 && *base_ptr.add(v7 as usize) <= -65))
        {
            sub_1726a0(v8, v9 as u64, v6 as u64, v7 as u64);
        }
        let v10: i64 = v7.wrapping_sub(v6);
        if v10 < 0 {
            sub_16c9a0();
        }
        let mut v11: i64 = 1;
        if v5 != result {
            let v13 = malloc(v10 as usize);
            if v13.is_null() {
                sub_16c973(1, v10 as usize);
            }
            v11 = v13 as usize as i64;
            result = memcpy(
                v13,
                base_ptr.add(v6 as usize) as *const core::ffi::c_void,
                v10 as usize,
            ) as usize as i64;
        }
        core::ptr::write_unaligned(out, v10);
        core::ptr::write_unaligned(out.add(1), v11);
        core::ptr::write_unaligned(out.add(2), v10);
        let _ = sub_10c4970;
        result
    }
}

// evidence=retdec-exact | addr=0x10c8300 | size=369B | source=crates/kr-ui/src/input.rs:217
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:217 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c8300(a1: i64) -> i64 {
    let mut dest_mem: i64 = 0_i64;
    let mut mem: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut size: i32 = 0_i32;
    let mut v1: i64 = 0_i64;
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
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = 0_i64;
                _pc = if (v1 == 0_i64) { 1 } else { 7 };
            }
            1 => {
                v12 = 0_i64;
                v13 = 0_i64;
                v14 = 0_i64;
                v15 = 0_i64;
                v3 = v12;
                v5 = 1_i64;
                v7 = v14;
                v9 = v13;
                v2 = v12;
                v4 = v15;
                v6 = 1_i64;
                v8 = v14;
                v10 = v13;
                _pc = if (v13 != 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 17;
            }
            3 => {
                _pc = 6;
            }
            4 => {
                _pc = 30;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 16;
            }
            7 => {
                v16 = 0_i64;
                size = (v1 as i32);
                mem = vec![0u8; ((size as i64) as usize).min(65536)];
                _pc = if mem.is_empty() { 8 } else { 10 };
            }
            8 => {
                panic!("allocation failed");
                v11 = v16;
                panic!("slice index out of bounds");
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v17 = (mem.len() as i64);
                // memcpy: memcpy(mem, (int64_t *)v16, size);
                v18 = 0_i64;
                v19 = 0_i64;
                v20 = 0_i64;
                v21 = 0_i64;
                v3 = v18;
                v5 = v17;
                v7 = v20;
                v9 = v19;
                v2 = v18;
                v4 = v21;
                v6 = v17;
                v8 = v20;
                v10 = v19;
                _pc = if (v19 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 30;
            }
            12 => {
                _pc = 15;
            }
            13 => {
                _pc = 17;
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
                v22 = 0_i64;
                v23 = 0_i64;
                v24 = (v22.wrapping_add(v23));
                // *(int64_t *)v24 = v1;
                v25 = (v22.wrapping_add(8_i64));
                // *(int64_t *)(v25 + v23) = v5;
                // *(int64_t *)(v24 + 16) = v1;
                // *(int64_t *)(v24 + 24) = v7;
                v26 = (v9.wrapping_add(1_i64));
                // *v3 = v26;
                result = v23;
                _pc = if (v9 < 100_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 32;
            }
            19 => {
                _pc = 29;
            }
            20 => {
                v27 = v22;
                dest_mem = 0_i64;
                // *v3 = v9;
                result = dest_mem;
                v11 = v9;
                _pc = match 0_i64 {
                    _ => 28, /* unrecovered default arm at 0x10c8300 */
                };
            }
            21 => {
                _pc = 32;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                panic!("slice index out of bounds");
            }
            24 => {
                _pc = 25;
            }
            25 => {
                // free((int64_t *)*(int64_t *)v25);
                result = 0_i64;
                _pc = 32;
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
                _pc = 30;
            }
            30 => {
                // function_1dd7c0(v4);
                v3 = v2;
                v5 = v6;
                v7 = v8;
                v9 = v10;
                _pc = 17;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v28 = 0_i64;
                v29 = 0_i64;
                // *v28 = 0;
                _pc = if (v29 == 0_i64) { 33 } else { 35 };
            }
            33 => {
                return result;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v30 = 0_i64;
                result2 = result;
                _pc = if (0_i64 != 0_i64) { 36 } else { 37 };
            }
            36 => {
                // free((int64_t *)*(int64_t *)v30);
                result2 = 0_i64;
                _pc = 37;
            }
            37 => {
                v31 = (v29.wrapping_sub(1_i64));
                v32 = result2;
                v33 = (v30.wrapping_add(32_i64));
                v34 = v31;
                _pc = 38;
            }
            38 => {
                _pc = if (v31 != 0_i64) { 39 } else { 42 };
            }
            39 => {
                v30 = v33;
                result2 = v32;
                _pc = if (0_i64 != 0_i64) { 40 } else { 41 };
            }
            40 => {
                // free((int64_t *)*(int64_t *)v30);
                result2 = 0_i64;
                _pc = 41;
            }
            41 => {
                v31 = (v34.wrapping_sub(1_i64));
                v32 = result2;
                v33 = (v30.wrapping_add(32_i64));
                v34 = v31;
                _pc = 38;
            }
            42 => {
                return result2;
            }
            43 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=253 | chunks=7
#[allow(dead_code)]
struct Locals10C5110 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i64,
    v106: i128,
    v107: i128,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i64,
    v113: u16,
    v114: i128,
    v115: u16,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: u16,
    v134: i128,
    v135: u16,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: u16,
    v149: i128,
    v15: i64,
    v150: u16,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: u16,
    v163: i128,
    v164: u16,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: i128,
    v17: i8,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: u16,
    v177: i128,
    v178: u16,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i128,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: u16,
    v191: i128,
    v192: u16,
    v193: i128,
    v194: i128,
    v195: i128,
    v196: i128,
    v197: i128,
    v198: i128,
    v199: i128,
    v2: i32,
    v20: i64,
    v200: i128,
    v201: i128,
    v202: i128,
    v203: i128,
    v204: u16,
    v205: i128,
    v206: u16,
    v207: i128,
    v208: i128,
    v209: i128,
    v21: i64,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i64,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i64,
    v223: u64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i32,
    v230: i64,
    v231: i128,
    v232: i128,
    v233: i64,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: i128,
    v238: i64,
    v239: i64,
    v24: u32,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i128,
    v244: i128,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: i128,
    v249: i128,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i8,
    v253: i8,
    v254: i64,
    v255: i128,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i128,
    v26: i64,
    v260: i128,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i8,
    v265: i8,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i32,
    v30: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i32,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i32,
    v41: i64,
    v42: i64,
    v43: i32,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: u32,
    v5: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: u64,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i32,
    v70: i64,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i64,
    v77: i64,
    v78: bool,
    v79: bool,
    v8: u32,
    v80: i8,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i128,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part0(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            return Some(if (0_i64 != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = (l.a1 as i32);
            return Some(if (0_i64 == 0_i64) { 4 } else { 10 });
        }
        4 => {
            // function_10c38a0(&v4);
            l.v3 = ((l.v2 as i64) as i32);
            l.v5 = 0_i64;
            return Some(if (l.v6 != 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(74);
        }
        6 => {
            return Some(9);
        }
        7 => {
            return Some(106);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(16);
        }
        10 => {
            // function_10c3b00(&v4);
            l.v3 = ((l.v2 as i64) as i32);
            l.v5 = 0_i64;
            return Some(if (l.v6 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(106);
        }
        12 => {
            return Some(15);
        }
        13 => {
            return Some(74);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v8 = ((l.v7 as i64) as u32);
            return Some(if ((l.v8 as i64) != 10_i64) { 18 } else { 28 });
        }
        18 => {
            l.v12 = 1_i64;
            return Some(if ((l.v8 as i64) < 32_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(49);
        }
        20 => {
            return Some(27);
        }
        21 => {
            l.v12 = 1_i64;
            l.v11 = l.v9;
            l.v17 = (1_i64 as i8);
            l.v15 = 1_i64;
            return Some(if ((l.v8 as i64) >= 127_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(49);
        }
        23 => {
            return Some(26);
        }
        24 => {
            return Some(56);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(34);
        }
        28 => {
            l.v18 = 0_i64;
            l.v13 = 1_i64;
            return Some(if (l.v19 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(51);
        }
        30 => {
            return Some(33);
        }
        31 => {
            l.v1 = 10_i64;
            l.v10 = 10_i64;
            l.v16 = (l.v20.wrapping_sub(l.v19));
            l.v14 = 1_i64;
            return Some(72);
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
            l.v22 = l.v21;
            l.v24 = ((l.v23 as i64) as u32);
            return Some(if ((l.v24 as i64) >= 0_i64) { 36 } else { 42 });
        }
        36 => {
            l.v25 = 0_i64;
            l.v12 = l.v25;
            l.v11 = l.v22;
            l.v17 = (0_i64 as i8);
            l.v15 = l.v25;
            return Some(if ((l.v24 as i64) >= 127_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(49);
        }
        38 => {
            return Some(41);
        }
        39 => {
            return Some(56);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part1(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(48);
        }
        42 => {
            l.v12 = 2_i64;
            l.v11 = l.v22;
            l.v17 = (0_i64 as i8);
            l.v15 = 2_i64;
            return Some(if ((l.v24 as i64) >= 127_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(49);
        }
        44 => {
            return Some(47);
        }
        45 => {
            return Some(56);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v18 = (l.v12.wrapping_add(l.v19));
            l.v13 = l.v12;
            return Some(51);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v26 = l.v18;
            l.v28 = (l.v13.wrapping_add(l.v27));
            l.v29 = l.v26;
            l.v30 = l.v28;
            return Some(if (l.v28 >= l.v6) { 52 } else { 54 });
        }
        52 => {
            return Some(104);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(77);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v44 = l.v15;
            l.v18 = 0_i64;
            l.v13 = l.v44;
            return Some(if (l.v19 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(51);
        }
        58 => {
            return Some(71);
        }
        59 => {
            l.v45 = (l.v11 as u64);
            l.v46 = ((l.v27.wrapping_sub(l.v19)).wrapping_add(l.v6));
            l.v10 = (l.v45 as i64);
            l.v16 = l.v46;
            l.v14 = l.v44;
            return Some(if ((l.v17 as i64) != 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(72);
        }
        61 => {
            return Some(70);
        }
        62 => {
            l.v47 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v45 as i64).wrapping_rem(_d) } }) | 128_i64);
            l.v48 = (0_i64 as u64);
            l.v49 = ((l.v45 as i64) as u32);
            return Some(if ((l.v49 as i64) >= 0_i64) { 63 } else { 67 });
        }
        63 => {
            l.v50 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v48 as i64).wrapping_rem(_d) } }) | 128_i64);
            l.v51 = (0_i64 as u64);
            return Some(if ((l.v49 as i64) > 0_i64) { 64 } else { 65 });
        }
        64 => {
            // *(char *)v46 = (char)(v45 / 0x40000) | -16;
            // *(char *)(v46 + 1) = (char)v51 % 64 | -128;
            // *(char *)(v46 + 2) = (char)v50;
            // *(char *)(v46 + 3) = (char)v47;
            l.v18 = l.v19;
            l.v13 = l.v44;
            return Some(66);
        }
        65 => {
            // *(char *)v46 = (char)v51 | -32;
            // *(char *)(v46 + 1) = (char)v50;
            // *(char *)(v46 + 2) = (char)v47;
            l.v18 = l.v19;
            l.v13 = l.v44;
            return Some(66);
        }
        66 => {
            return Some(68);
        }
        67 => {
            // *(char *)v46 = (char)v48 | -64;
            // *(char *)(v46 + 1) = (char)v47;
            l.v18 = l.v19;
            l.v13 = l.v44;
            return Some(68);
        }
        68 => {
            return Some(51);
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
            // *(char *)v16 = (char)v10;
            l.v18 = l.v19;
            l.v13 = l.v14;
            return Some(51);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v29 = 0_i64;
            l.v30 = 0_i64;
            return Some(75);
        }
        75 => {
            return Some(if true { 76 } else { 103 });
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v27 = l.v30;
            l.v19 = l.v29;
            l.v20 = (l.v27.wrapping_add(l.v6));
            // unsigned char v31 = *(char *)v20;
            l.v32 = 0_i64;
            l.v1 = l.v32;
            l.v7 = (0_i64 as i32);
            l.v9 = l.v32;
            return Some(if (0_i64 < 0_i64) { 78 } else { 100 });
        }
        78 => {
            l.v33 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v32.wrapping_rem(_d) } }) as u64);
            l.v34 = 0_i64;
            return Some(if (0_i64 < 224_i64) { 79 } else { 85 });
        }
        79 => {
            l.v35 = 0_i64;
            l.v36 = (l.v35 | l.v34);
            l.v1 = l.v36;
            l.v37 = (l.v36 as i32);
            l.v7 = ((l.v37 as i64) as i32);
            l.v9 = l.v36;
            l.v23 = ((l.v37 as i64) as i32);
            l.v21 = l.v36;
            return Some(if (l.v35 >= 128_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part2(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(35);
        }
        81 => {
            return Some(84);
        }
        82 => {
            return Some(17);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(99);
        }
        85 => {
            l.v38 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 86 } else { 92 });
        }
        86 => {
            l.v39 = 0_i64;
            l.v1 = l.v39;
            l.v40 = (l.v39 as i32);
            l.v7 = ((l.v40 as i64) as i32);
            l.v9 = l.v39;
            l.v23 = ((l.v40 as i64) as i32);
            l.v21 = l.v39;
            return Some(if ((l.v40 as i64) < 128_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(17);
        }
        88 => {
            return Some(91);
        }
        89 => {
            return Some(35);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(98);
        }
        92 => {
            l.v41 = 0_i64;
            l.v42 = 0_i64;
            l.v1 = l.v42;
            l.v43 = (l.v42 as i32);
            l.v7 = ((l.v43 as i64) as i32);
            l.v9 = l.v42;
            l.v23 = ((l.v43 as i64) as i32);
            l.v21 = l.v42;
            return Some(if (l.v41 < 128_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(17);
        }
        94 => {
            return Some(97);
        }
        95 => {
            return Some(35);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(102);
        }
        100 => {
            return Some(17);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(75);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v3 = (0_i64 as i32);
            l.v5 = (l.v28.wrapping_sub(l.v26));
            return Some(106);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v52 = 0_i64;
            l.v53 = (0_i64 as u64);
            l.v54 = 0_i64;
            l.v55 = (0_i64 as u64);
            l.v56 = 0_i64;
            l.v57 = (0_i64 as u64);
            l.v58 = (l.v53 as i64);
            l.v59 = l.v56;
            l.v60 = l.v5;
            return Some(if ((l.v3 as i64) != 1_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(128);
        }
        108 => {
            return Some(127);
        }
        109 => {
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = (0_i64 as u64);
            l.v62 = l.v64;
            l.v63 = l.v56;
            l.v61 = 0_i64;
            return Some(if ((l.v57 as i64) == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(139);
        }
        111 => {
            return Some(126);
        }
        112 => {
            return Some(if ((l.v57 as i64) >= (l.v66 as i64)) { 113 } else { 119 });
        }
        113 => {
            return Some(if ((l.v57 as i64) != (l.v66 as i64)) { 114 } else { 116 });
        }
        114 => {
            return Some(180);
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(182);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(125);
        }
        119 => {
            return Some(if (0_i64 > -65_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part3(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(182);
        }
        121 => {
            return Some(124);
        }
        122 => {
            return Some(180);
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
            return Some(128);
        }
        128 => {
            return Some(if ((l.v55 as i64) == 0_i64) { 129 } else { 133 });
        }
        129 => {
            l.v67 = 0_i64;
            return Some(if (l.v4 == 0_i64) { 130 } else { 132 });
        }
        130 => {
            l._ret = 0_i64;
            return None;
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(137);
        }
        133 => {
            // function_10c8300(a1);
            l.v68 = 0_i64;
            l.v69 = (l.v60.wrapping_add((l.v57 as i64)));
            // *v52 = v69;
            // *v54 = v69;
            l.result = 0_i64;
            l.v67 = l.result;
            return Some(if (l.v4 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            l._ret = l.result;
            return None;
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            // free((int64_t *)v6);
            l._ret = 0_i64;
            return None;
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v70 = l.v61;
            l.v71 = 0_i64;
            l.v73 = ((l.v72 as i64) as i128);
            l.v75 = ((l.v74 as i64) as i128);
            l.v76 = l.v62;
            return Some(if (l.v63 == 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(153);
        }
        141 => {
            return Some(152);
        }
        142 => {
            l.v79 = (0_i64 != 0_i64);
            l.v77 = l.v62;
            return Some(if ((l.v66 as i64) > l.v63) { 143 } else { 149 });
        }
        143 => {
            l.v80 = (0_i64 as i8);
            l.v78 = (0_i64 != 0_i64);
            l.v70 = l.v61;
            l.v71 = l.v63;
            l.v73 = ((l.v72 as i64) as i128);
            l.v75 = ((l.v74 as i64) as i128);
            l.v76 = l.v62;
            return Some(if ((l.v80 as i64) > -65_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(153);
        }
        145 => {
            return Some(148);
        }
        146 => {
            return Some(222);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(151);
        }
        149 => {
            return Some(174);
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
            l.v81 = ((l.v75 as i64) as i128);
            l.v82 = ((l.v73 as i64) as i128);
            l.v83 = l.v71;
            l.v84 = (((l.v66 as i64).wrapping_sub(l.v83)) as u64);
            return Some(if ((l.v84 as i64) >= 32_i64) { 154 } else { 156 });
        }
        154 => {
            l.v89 = ((l.v81 as i64) as i128);
            l.v90 = ((l.v82 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = l.v83;
            return Some(205);
        }
        155 => {
            return Some(173);
        }
        156 => {
            l.v89 = ((l.v81 as i64) as i128);
            l.v90 = ((l.v82 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = l.v83;
            return Some(if ((l.v66 as i64) != l.v83) { 157 } else { 170 });
        }
        157 => {
            l.v87 = 0_i64;
            l.v88 = 0_i64;
            return Some(if ((l.v84 as i64) >= 4_i64) { 158 } else { 167 });
        }
        158 => {
            l.v88 = 0_i64;
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i128);
            l.v95 = 0_i64;
            l.v96 = (l.v83.wrapping_add((l.v65.wrapping_add(l.v95))));
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (l.v95.wrapping_add(4_i64));
            l.v106 = ((l.v104 as i64) as i128);
            l.v94 = ((l.v101 as i64) as i128);
            l.v95 = l.v105;
            return Some(159);
        }
        159 => {
            return Some(if (l.v88 != l.v105) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part4(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v96 = (l.v83.wrapping_add((l.v65.wrapping_add(l.v95))));
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (l.v95.wrapping_add(4_i64));
            l.v106 = ((l.v104 as i64) as i128);
            l.v94 = ((l.v101 as i64) as i128);
            l.v95 = l.v105;
            return Some(159);
        }
        161 => {
            l.v107 = (0_i64 as i128);
            l.v87 = 0_i64;
            l.v89 = ((l.v107 as i64) as i128);
            l.v90 = ((l.v101 as i64) as i128);
            l.v85 = l.v87;
            l.v86 = l.v105;
            return Some(if ((l.v84 as i64) == l.v88) { 162 } else { 164 });
        }
        162 => {
            return Some(205);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(224);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(169);
        }
        167 => {
            return Some(224);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(172);
        }
        170 => {
            return Some(205);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v78 = (0_i64 != 0_i64);
            l.v70 = l.v61;
            l.v71 = l.v63;
            l.v73 = ((l.v72 as i64) as i128);
            l.v75 = ((l.v74 as i64) as i128);
            l.v76 = l.v77;
            return Some(if (0_i64 != 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(222);
        }
        176 => {
            return Some(179);
        }
        177 => {
            return Some(153);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            // function_1726a0(v65, v66, 0, v57, &g391);
            l.v70 = 0_i64;
            l.v71 = 0_i64;
            l.v76 = (l.v57 as i64);
            return Some(153);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if ((l.v57 as i64) < 32_i64) { 183 } else { 202 });
        }
        183 => {
            return Some(if ((l.v57 as i64) >= 4_i64) { 184 } else { 199 });
        }
        184 => {
            l.v112 = 0_i64;
            l.v113 = (0_i64 as u16);
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as u16);
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = (0_i64 as i128);
            l.v120 = (0_i64 as i128);
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i128);
            l.v124 = (0_i64 as i128);
            l.v125 = (0_i64 as i128);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            return Some(if (l.v112 != 4_i64) { 185 } else { 196 });
        }
        185 => {
            l.v133 = (0_i64 as u16);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as u16);
            l.v136 = (0_i64 as i128);
            l.v137 = (0_i64 as i128);
            l.v138 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
            l.v140 = (0_i64 as i128);
            l.v141 = (0_i64 as i128);
            l.v142 = (0_i64 as i128);
            l.v143 = (0_i64 as i128);
            l.v144 = (0_i64 as i128);
            l.v145 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            l.v147 = 0_i64;
            l.v130 = ((l.v145 as i64) as i128);
            l.v131 = ((l.v146 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = l.v147;
            return Some(if (l.v112 != 8_i64) { 186 } else { 195 });
        }
        186 => {
            l.v148 = (0_i64 as u16);
            l.v149 = (0_i64 as i128);
            l.v150 = (0_i64 as u16);
            l.v151 = (0_i64 as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = (0_i64 as i128);
            l.v154 = (0_i64 as i128);
            l.v155 = (0_i64 as i128);
            l.v156 = (0_i64 as i128);
            l.v157 = (0_i64 as i128);
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            l.v160 = (0_i64 as i128);
            l.v161 = (0_i64 as i128);
            l.v130 = ((l.v160 as i64) as i128);
            l.v131 = ((l.v161 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = l.v147;
            return Some(if (l.v112 != 12_i64) { 187 } else { 194 });
        }
        187 => {
            l.v162 = (0_i64 as u16);
            l.v163 = (0_i64 as i128);
            l.v164 = (0_i64 as u16);
            l.v165 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            l.v167 = (0_i64 as i128);
            l.v168 = (0_i64 as i128);
            l.v169 = (0_i64 as i128);
            l.v170 = (0_i64 as i128);
            l.v171 = (0_i64 as i128);
            l.v172 = (0_i64 as i128);
            l.v173 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v175 = (0_i64 as i128);
            l.v130 = ((l.v174 as i64) as i128);
            l.v131 = ((l.v175 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = l.v147;
            return Some(if (l.v112 != 16_i64) { 188 } else { 193 });
        }
        188 => {
            l.v176 = (0_i64 as u16);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as u16);
            l.v179 = (0_i64 as i128);
            l.v180 = (0_i64 as i128);
            l.v181 = (0_i64 as i128);
            l.v182 = (0_i64 as i128);
            l.v183 = (0_i64 as i128);
            l.v184 = (0_i64 as i128);
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i128);
            l.v187 = (0_i64 as i128);
            l.v188 = (0_i64 as i128);
            l.v189 = (0_i64 as i128);
            l.v130 = ((l.v188 as i64) as i128);
            l.v131 = ((l.v189 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = l.v147;
            return Some(if (l.v112 != 20_i64) { 189 } else { 192 });
        }
        189 => {
            l.v190 = (0_i64 as u16);
            l.v191 = (0_i64 as i128);
            l.v192 = (0_i64 as u16);
            l.v193 = (0_i64 as i128);
            l.v194 = (0_i64 as i128);
            l.v195 = (0_i64 as i128);
            l.v196 = (0_i64 as i128);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            l.v200 = (0_i64 as i128);
            l.v201 = (0_i64 as i128);
            l.v202 = (0_i64 as i128);
            l.v203 = (0_i64 as i128);
            l.v130 = ((l.v202 as i64) as i128);
            l.v131 = ((l.v203 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = l.v147;
            return Some(if (l.v112 != 24_i64) { 190 } else { 191 });
        }
        190 => {
            l.v204 = (0_i64 as u16);
            l.v205 = (0_i64 as i128);
            l.v206 = (0_i64 as u16);
            l.v207 = (0_i64 as i128);
            l.v208 = (0_i64 as i128);
            l.v209 = (0_i64 as i128);
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v132 = ((l.v215 as i64) as i128);
            l.v129 = l.v147;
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
            return Some(197);
        }
        196 => {
            l.v130 = ((l.v124 as i64) as i128);
            l.v131 = ((l.v128 as i64) as i128);
            l.v132 = ((l.v118 as i64) as i128);
            l.v129 = 0_i64;
            return Some(197);
        }
        197 => {
            l.v216 = l.v129;
            l.v217 = ((l.v132 as i64) as i128);
            l.v218 = ((l.v131 as i64) as i128);
            l.v219 = ((l.v130 as i64) as i128);
            l.v220 = (0_i64 as i128);
            l.v221 = (0_i64 as i128);
            l.v110 = ((l.v220 as i64) as i128);
            l.v111 = ((l.v217 as i64) as i128);
            l.v109 = l.v216;
            l.v108 = 0_i64;
            return Some(237);
        }
        198 => {
            return Some(201);
        }
        199 => {
            return Some(243);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part5(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(204);
        }
        202 => {
            l.v222 = 0_i64;
            l.v62 = l.v64;
            l.v63 = 0_i64;
            l.v61 = l.v222;
            return Some(139);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v223 = ((l.v85.wrapping_add(l.v70)) as u64);
            l.v224 = (l.v64.wrapping_sub((l.v223 as i64)));
            return Some(if (l.v5 >= 32_i64) { 206 } else { 208 });
        }
        206 => {
            l.v228 = 0_i64;
            return Some(229);
        }
        207 => {
            return Some(221);
        }
        208 => {
            l.v225 = 0_i64;
            return Some(if (l.v5 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(235);
        }
        210 => {
            return Some(220);
        }
        211 => {
            l.v226 = 0_i64;
            l.v229 = 0_i64;
            return Some(if (l.v5 >= 4_i64) { 212 } else { 217 });
        }
        212 => {
            l.v231 = ((l.v90 as i64) as i128);
            l.v232 = ((l.v89 as i64) as i128);
            l.v233 = 0_i64;
            l.v234 = (0_i64 as i128);
            l.v235 = (0_i64 as i128);
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            l.v238 = 0_i64;
            l.v239 = (l.v238.wrapping_add(l.v6));
            l.v240 = (0_i64 as i128);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v246 = (0_i64 as i128);
            l.v247 = (0_i64 as i128);
            // v238 += 4;
            l.v248 = ((l.v247 as i64) as i128);
            l.v237 = ((l.v244 as i64) as i128);
            return Some(213);
        }
        213 => {
            return Some(if (l.v233 != l.v238) { 214 } else { 215 });
        }
        214 => {
            l.v239 = (l.v238.wrapping_add(l.v6));
            l.v240 = (0_i64 as i128);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v246 = (0_i64 as i128);
            l.v247 = (0_i64 as i128);
            // v238 += 4;
            l.v248 = ((l.v247 as i64) as i128);
            l.v237 = ((l.v244 as i64) as i128);
            return Some(213);
        }
        215 => {
            l.v249 = (0_i64 as i128);
            l.v227 = 0_i64;
            l.v230 = l.v233;
            return Some(247);
        }
        216 => {
            return Some(219);
        }
        217 => {
            return Some(245);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            // function_1726a0(v65, v66, (int32_t)v63, v66, &g392);
            l.v79 = ((l.v78 as i64) != 0_i64);
            l.v77 = (l.v66 as i64);
            return Some(174);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v250 = l.v87;
            l.v251 = 0_i64;
            l.v252 = (0_i64 as i8);
            l.v253 = (((l.v252 as i64).wrapping_add(64_i64)) as i8);
            l.v254 = (l.v251.wrapping_add(1_i64));
            // v250 += (int64_t)(v253 < 0 == ((v253 ^ v252) & (v252 ^ -128)) < 0);
            l.v251 = l.v254;
            return Some(225);
        }
        225 => {
            return Some(if ((l.v66 as i64) != l.v254) { 226 } else { 227 });
        }
        226 => {
            l.v252 = (0_i64 as i8);
            l.v253 = (((l.v252 as i64).wrapping_add(64_i64)) as i8);
            l.v254 = (l.v251.wrapping_add(1_i64));
            // v250 += (int64_t)(v253 < 0 == ((v253 ^ v252) & (v252 ^ -128)) < 0);
            l.v251 = l.v254;
            return Some(225);
        }
        227 => {
            return Some(205);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v225 = l.v5;
            return Some(if (l.v228 > 0_i64) { 230 } else { 233 });
        }
        230 => {
            // function_10c3cb0((int64_t *)&v255, &v256);
            return Some(if (l.v4 != 0_i64) { 231 } else { 232 });
        }
        231 => {
            // free((int64_t *)v6);
            return Some(232);
        }
        232 => {
            l.v4 = 0_i64;
            return Some(233);
        }
        233 => {
            return Some(235);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = l.v225;
            return Some(128);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v258 = (l.v257.wrapping_add(1_i64));
            l.v259 = ((l.v110 as i64) as i128);
            l.v260 = ((l.v111 as i64) as i128);
            l.v257 = l.v258;
            l.v261 = l.v109;
            l.v262 = l.v108;
            l.v74 = ((l.v110 as i64) as i128);
            l.v72 = ((l.v111 as i64) as i128);
            l.v62 = l.v263;
            l.v63 = l.v109;
            l.v61 = l.v108;
            return Some(if ((l.v57 as i64) != l.v258) { 238 } else { 240 });
        }
        238 => {
            return Some(243);
        }
        239 => {
            return Some(242);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x10c5110 | source=crates/kr-ui/src/input.rs:245 | blocks=240..253
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c5110_part6(l: &mut Locals10C5110, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(139);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(237);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v264 = (0_i64 as i8);
            l.v265 = (((l.v264 as i64).wrapping_add(64_i64)) as i8);
            l.v227 = 0_i64;
            l.v230 = (l.v229.wrapping_add(1_i64));
            return Some(247);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v226 = l.v227;
            l.v229 = l.v230;
            l.v228 = l.v227;
            return Some(if (l.v5 != l.v230) { 248 } else { 250 });
        }
        248 => {
            return Some(245);
        }
        249 => {
            return Some(252);
        }
        250 => {
            return Some(229);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x10c5110 | size=2112B | source=crates/kr-ui/src/input.rs:245
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:245 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c5110(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals10C5110 {
        a1,
        a2,
        a3,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_u16,
        v114: 0_i128,
        v115: 0_u16,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_u16,
        v134: 0_i128,
        v135: 0_u16,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_u16,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_u16,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_u16,
        v163: 0_i128,
        v164: 0_u16,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i8,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_u16,
        v177: 0_i128,
        v178: 0_u16,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_u16,
        v191: 0_i128,
        v192: 0_u16,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i32,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i128,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_u16,
        v205: 0_i128,
        v206: 0_u16,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i64,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i64,
        v223: 0_u64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i32,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u32,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i128,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i8,
        v253: 0_i8,
        v254: 0_i64,
        v255: 0_i128,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i8,
        v265: 0_i8,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i32,
        v30: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i32,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i32,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_u32,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i64,
        v78: false,
        v79: false,
        v8: 0_u32,
        v80: 0_i8,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i128,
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
            0 => sub_10c5110_part0(&mut l, _pc),
            1 => sub_10c5110_part1(&mut l, _pc),
            2 => sub_10c5110_part2(&mut l, _pc),
            3 => sub_10c5110_part3(&mut l, _pc),
            4 => sub_10c5110_part4(&mut l, _pc),
            5 => sub_10c5110_part5(&mut l, _pc),
            6 => sub_10c5110_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0x11c8f30 | size=8241B | source=crates/kr-ui/src/input.rs:273 | panic_locs=9
pub fn sub_11c8f30() {
    todo!()
}

// split-locals | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=337 | chunks=9
#[allow(dead_code)]
struct Locals10C4220 {
    result: i64,
    result2: i64,
    v1: u64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u32,
    v11: i64,
    v13: i64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: u32,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i32,
    v41: i64,
    v42: i64,
    v43: u32,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u32,
    v66: u64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i64,
    v71: i64,
    v72: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i8,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u32,
    v9: i64,
    v90: u64,
    v91: i64,
    v93: i64,
    v95: u32,
    v96: i64,
    v97: i8,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part0(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = (0_i64 as u64);
            return Some(if ((l.v1 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = l.result;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = 0_i64;
            return Some(if (l.v4 >= (l.v1 as i64)) { 4 } else { 12 });
        }
        4 => {
            return Some(if (l.v4 == 1_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(26);
        }
        6 => {
            return Some(11);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(if true { 9 } else { 10 });
        }
        9 => {
            return Some(8);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(25);
        }
        12 => {
            return Some(if (l.v4 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(26);
        }
        14 => {
            return Some(24);
        }
        15 => {
            l.v11 = (l.v4.wrapping_add(l.v2));
            // unsigned char v12 = *(char *)v11;
            return Some(if (0_i64 <= 191_i64) { 16 } else { 18 });
        }
        16 => {
            l.v10 = 0_i64;
            l._ret = 0_i64;
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v13 = 0_i64;
            l.v8 = l.v13;
            l.v9 = l.v11;
            l.v5 = l.v4;
            l.v6 = l.v4;
            l.v7 = l.v13;
            return Some(if (0_i64 >= 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(190);
        }
        20 => {
            return Some(23);
        }
        21 => {
            return Some(182);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            // unsigned char v14 = *(char *)v2;
            l.v15 = 0_i64;
            l.v8 = l.v15;
            l.v9 = l.v2;
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = l.v15;
            return Some(if (0_i64 < 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(182);
        }
        28 => {
            return Some(31);
        }
        29 => {
            return Some(190);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v17 = (l.v16 as u64);
            l.v19 = l.v18;
            l.v20 = ((l.v17 as i64) as u32);
            l.v21 = (0_i64 as i32);
            l.v23 = l.v22;
            return Some(if ((l.v20 as i64) < 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(129);
        }
        34 => {
            return Some(47);
        }
        35 => {
            l.v24 = 0_i64;
            l.v25 = l.v22;
            return Some(if ((l.v20 as i64) < 170_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(134);
        }
        37 => {
            return Some(46);
        }
        38 => {
            l.v27 = 0_i64;
            l.v21 = (0_i64 as i32);
            l.v23 = l.v26;
            return Some(if (0_i64 != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(129);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part1(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(45);
        }
        41 => {
            l.v24 = 0_i64;
            l.v25 = l.v26;
            return Some(if ((l.v20 as i64) >= 178_i64) { 42 } else { 43 });
        }
        42 => {
            l.v24 = 0_i64;
            l.v25 = l.v26;
            return Some(43);
        }
        43 => {
            return Some(134);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            // unsigned char v28 = *(char *)v2;
            l.v29 = 0_i64;
            l.v30 = 1_i64;
            l.v31 = 0_i64;
            l.v32 = l.v29;
            l.v33 = l.v2;
            l.v18 = 0_i64;
            l.v16 = l.v29;
            return Some(if (0_i64 < 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(121);
        }
        50 => {
            return Some(53);
        }
        51 => {
            return Some(32);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            // *(int64_t *)(result2 + (int64_t)&g479) = v34;
            // *v3 = v35;
            l._ret = l.result2;
            return None;
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v37 = l.v36;
            l.v35 = l.v38;
            l.v34 = l.v39;
            return Some(if ((l.v40 as i64) != l.v37) { 57 } else { 59 });
        }
        57 => {
            return Some(54);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v41 = 1_i64;
            l.v42 = l.v37;
            return Some(if ((l.v43 as i64) >= 128_i64) { 60 } else { 63 });
        }
        60 => {
            l.v41 = 2_i64;
            l.v42 = l.v37;
            return Some(if ((l.v43 as i64) >= 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v41 = 0_i64;
            l.v42 = l.v37;
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(65);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v44 = (l.v41.wrapping_add(l.v38));
            l.v45 = l.v44;
            l.v46 = l.v42;
            l.v35 = l.v44;
            l.v34 = l.v39;
            return Some(if (l.v44 >= (l.v1 as i64)) { 66 } else { 68 });
        }
        66 => {
            return Some(54);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(300);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v61 = l.v59;
            l.v40 = (0_i64 as i32);
            l.v36 = l.v61;
            return Some(if (0_i64 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(56);
        }
        72 => {
            return Some(114);
        }
        73 => {
            return Some(if ((l.v43 as i64) == 32_i64) { 74 } else { 79 });
        }
        74 => {
            l.v41 = 1_i64;
            l.v42 = l.v61;
            l.v35 = l.v38;
            l.v34 = l.v39;
            return Some(if (l.v61 != 1_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(54);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(65);
        }
        78 => {
            return Some(113);
        }
        79 => {
            return Some(if ((l.v43 as i64) >= 14_i64) { 80 } else { 106 });
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part2(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if ((l.v43 as i64) < 133_i64) { 81 } else { 83 });
        }
        81 => {
            l.v40 = (2_i64 as i32);
            l.v36 = l.v61;
            return Some(56);
        }
        82 => {
            return Some(105);
        }
        83 => {
            l.v63 = (0_i64 as u32);
            return Some(if ((l.v63 as i64) > 31_i64) { 84 } else { 94 });
        }
        84 => {
            return Some(if ((l.v63 as i64) == 32_i64) { 85 } else { 87 });
        }
        85 => {
            // unsigned char v64 = *(char *)(v57 % 256 + (int64_t)&g323);
            l.v62 = 0_i64;
            return Some(115);
        }
        86 => {
            return Some(93);
        }
        87 => {
            return Some(if ((l.v63 as i64) != 48_i64) { 88 } else { 90 });
        }
        88 => {
            l.v40 = (2_i64 as i32);
            l.v36 = l.v61;
            return Some(56);
        }
        89 => {
            return Some(92);
        }
        90 => {
            l.v62 = 0_i64;
            return Some(115);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(104);
        }
        94 => {
            return Some(if ((l.v63 as i64) == 0_i64) { 95 } else { 97 });
        }
        95 => {
            // unsigned char v65 = *(char *)(v57 % 256 + (int64_t)&g323);
            l.v62 = 0_i64;
            return Some(115);
        }
        96 => {
            return Some(103);
        }
        97 => {
            return Some(if ((l.v63 as i64) != 22_i64) { 98 } else { 100 });
        }
        98 => {
            l.v40 = (2_i64 as i32);
            l.v36 = l.v61;
            return Some(56);
        }
        99 => {
            return Some(102);
        }
        100 => {
            l.v62 = 0_i64;
            return Some(115);
        }
        101 => {
            return Some(102);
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
            return Some(112);
        }
        106 => {
            l.v40 = (1_i64 as i32);
            l.v36 = l.v61;
            return Some(if ((l.v43 as i64) == 10_i64) { 107 } else { 109 });
        }
        107 => {
            l.v40 = (2_i64 as i32);
            l.v36 = l.v61;
            return Some(56);
        }
        108 => {
            return Some(111);
        }
        109 => {
            return Some(56);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v40 = (1_i64 as i32);
            l.v36 = l.v61;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v62.wrapping_rem(_d) } }) != 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(56);
        }
        117 => {
            return Some(120);
        }
        118 => {
            l.v40 = (2_i64 as i32);
            l.v36 = l.v61;
            return Some(56);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part3(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v66 = (l.v32 as u64);
            l.v67 = l.v31;
            l.v68 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v66 as i64).wrapping_rem(_d) } }) as u64);
            l.v69 = 0_i64;
            // unsigned char v70 = (char)v66;
            return Some(if (0_i64 < 224_i64) { 122 } else { 123 });
        }
        122 => {
            l.v18 = l.v67;
            l.v16 = 0_i64;
            return Some(127);
        }
        123 => {
            l.v71 = l.v33;
            l.v72 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 124 } else { 125 });
        }
        124 => {
            l.v18 = l.v67;
            l.v16 = 0_i64;
            return Some(126);
        }
        125 => {
            // unsigned char v73 = *(char *)(v71 + 3);
            l.v18 = l.v67;
            l.v16 = 0_i64;
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(32);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v74 = l.v23;
            l.v75 = l.v19;
            l.v76 = l.v23;
            return Some(if ((l.v21 as i64) != l.v23) { 130 } else { 132 });
        }
        130 => {
            return Some(296);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(267);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v85 = l.v25;
            l.v21 = (0_i64 as i32);
            l.v23 = l.v85;
            return Some(if (0_i64 != 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(129);
        }
        136 => {
            return Some(175);
        }
        137 => {
            l.v21 = (1_i64 as i32);
            l.v23 = l.v85;
            return Some(if ((l.v20 as i64) == 32_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(129);
        }
        139 => {
            return Some(174);
        }
        140 => {
            return Some(if ((l.v20 as i64) >= 14_i64) { 141 } else { 167 });
        }
        141 => {
            return Some(if ((l.v20 as i64) < 133_i64) { 142 } else { 144 });
        }
        142 => {
            l.v21 = (2_i64 as i32);
            l.v23 = l.v85;
            return Some(129);
        }
        143 => {
            return Some(166);
        }
        144 => {
            l.v87 = (0_i64 as u32);
            return Some(if ((l.v87 as i64) > 31_i64) { 145 } else { 155 });
        }
        145 => {
            return Some(if ((l.v87 as i64) == 32_i64) { 146 } else { 148 });
        }
        146 => {
            // unsigned char v88 = *(char *)(v17 % 256 + (int64_t)&g323);
            l.v86 = 0_i64;
            return Some(176);
        }
        147 => {
            return Some(154);
        }
        148 => {
            return Some(if ((l.v87 as i64) != 48_i64) { 149 } else { 151 });
        }
        149 => {
            l.v21 = (2_i64 as i32);
            l.v23 = l.v85;
            return Some(129);
        }
        150 => {
            return Some(153);
        }
        151 => {
            l.v86 = 0_i64;
            return Some(176);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(165);
        }
        155 => {
            return Some(if ((l.v87 as i64) == 0_i64) { 156 } else { 158 });
        }
        156 => {
            // unsigned char v89 = *(char *)(v17 % 256 + (int64_t)&g323);
            l.v86 = 0_i64;
            return Some(176);
        }
        157 => {
            return Some(164);
        }
        158 => {
            return Some(if ((l.v87 as i64) != 22_i64) { 159 } else { 161 });
        }
        159 => {
            l.v21 = (2_i64 as i32);
            l.v23 = l.v85;
            return Some(129);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part4(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            l.v86 = 0_i64;
            return Some(176);
        }
        162 => {
            return Some(163);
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
            return Some(173);
        }
        167 => {
            l.v21 = (1_i64 as i32);
            l.v23 = l.v85;
            return Some(if ((l.v20 as i64) != 10_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(129);
        }
        169 => {
            return Some(172);
        }
        170 => {
            l.v21 = (2_i64 as i32);
            l.v23 = l.v85;
            return Some(129);
        }
        171 => {
            return Some(172);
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
            return Some(176);
        }
        176 => {
            l.v21 = (1_i64 as i32);
            l.v23 = l.v85;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v86.wrapping_rem(_d) } }) != 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(129);
        }
        178 => {
            return Some(181);
        }
        179 => {
            l.v21 = (2_i64 as i32);
            l.v23 = l.v85;
            return Some(129);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v90 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v8.wrapping_rem(_d) } }) as u64);
            l.v91 = 0_i64;
            // unsigned char v92 = (char)v8;
            return Some(if (0_i64 < 224_i64) { 183 } else { 184 });
        }
        183 => {
            l.v6 = l.v5;
            l.v7 = 0_i64;
            return Some(188);
        }
        184 => {
            l.v93 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 185 } else { 186 });
        }
        185 => {
            l.v6 = l.v5;
            l.v7 = 0_i64;
            return Some(187);
        }
        186 => {
            // unsigned char v94 = *(char *)(v9 + 3);
            l.v6 = l.v5;
            l.v7 = 0_i64;
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(190);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v95 = (l.v7 as u32);
            l.v96 = 0_i64;
            return Some(if ((l.v95 as i64) < 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(206);
        }
        192 => {
            return Some(205);
        }
        193 => {
            l.v97 = (0_i64 as i8);
            return Some(if ((l.v95 as i64) >= 170_i64) { 194 } else { 202 });
        }
        194 => {
            l.v99 = 0_i64;
            l.v98 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 195 } else { 199 });
        }
        195 => {
            l.v97 = (0_i64 as i8);
            return Some(if ((l.v95 as i64) >= 178_i64) { 196 } else { 197 });
        }
        196 => {
            l.v97 = (0_i64 as i8);
            return Some(197);
        }
        197 => {
            return Some(222);
        }
        198 => {
            return Some(201);
        }
        199 => {
            return Some(212);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part5(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(204);
        }
        202 => {
            return Some(222);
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
            l.v98 = l.v96;
            l.v100 = 1_i64;
            l.v101 = l.v96;
            return Some(if ((l.v95 as i64) >= 128_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(212);
        }
        208 => {
            return Some(211);
        }
        209 => {
            return Some(216);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v100 = 2_i64;
            l.v101 = l.v98;
            return Some(if ((l.v95 as i64) >= 0_i64) { 213 } else { 214 });
        }
        213 => {
            l.v100 = 0_i64;
            l.v101 = l.v98;
            return Some(214);
        }
        214 => {
            return Some(216);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v102 = (l.v100.wrapping_add(l.v6));
            l.v103 = l.v102;
            l.v104 = l.v101;
            l.v35 = l.v102;
            l.v34 = l.v6;
            return Some(if (l.v101 != 2_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(264);
        }
        218 => {
            return Some(221);
        }
        219 => {
            return Some(54);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v96 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 223 } else { 261 });
        }
        223 => {
            return Some(if ((l.v95 as i64) != 32_i64) { 224 } else { 258 });
        }
        224 => {
            return Some(if ((l.v95 as i64) >= 14_i64) { 225 } else { 251 });
        }
        225 => {
            l.v96 = 2_i64;
            return Some(if ((l.v95 as i64) < 133_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(206);
        }
        227 => {
            return Some(250);
        }
        228 => {
            l.v106 = (0_i64 as u32);
            return Some(if ((l.v106 as i64) > 31_i64) { 229 } else { 239 });
        }
        229 => {
            return Some(if ((l.v106 as i64) == 32_i64) { 230 } else { 232 });
        }
        230 => {
            // unsigned char v107 = *(char *)(v7 % 256 + (int64_t)&g323);
            l.v105 = 0_i64;
            return Some(331);
        }
        231 => {
            return Some(238);
        }
        232 => {
            return Some(if ((l.v106 as i64) != 48_i64) { 233 } else { 235 });
        }
        233 => {
            l.v98 = 2_i64;
            return Some(212);
        }
        234 => {
            return Some(237);
        }
        235 => {
            l.v105 = 0_i64;
            return Some(331);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(249);
        }
        239 => {
            return Some(if ((l.v106 as i64) == 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part6(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            // unsigned char v108 = *(char *)(v7 % 256 + (int64_t)&g323);
            l.v105 = 0_i64;
            return Some(331);
        }
        241 => {
            return Some(248);
        }
        242 => {
            return Some(if ((l.v106 as i64) != 22_i64) { 243 } else { 245 });
        }
        243 => {
            l.v98 = 2_i64;
            return Some(212);
        }
        244 => {
            return Some(247);
        }
        245 => {
            l.v105 = 0_i64;
            return Some(331);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(257);
        }
        251 => {
            return Some(if ((l.v95 as i64) != 10_i64) { 252 } else { 254 });
        }
        252 => {
            l.v103 = (l.v6.wrapping_add(1_i64));
            l.v104 = 1_i64;
            return Some(264);
        }
        253 => {
            return Some(256);
        }
        254 => {
            l.v35 = (l.v6.wrapping_add(1_i64));
            l.v34 = l.v6;
            return Some(54);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(260);
        }
        258 => {
            l.v103 = (l.v6.wrapping_add(1_i64));
            l.v104 = 1_i64;
            return Some(264);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(263);
        }
        261 => {
            return Some(206);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v26 = 0_i64;
            l.v74 = l.v104;
            l.v75 = l.v6;
            return Some(265);
        }
        265 => {
            return Some(if true { 266 } else { 295 });
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v39 = l.v75;
            l.v22 = l.v74;
            l.v76 = l.v22;
            return Some(if (l.v39 == 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(295);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v77 = (l.v39.wrapping_sub(1_i64));
            l.v78 = l.v77;
            l.v79 = l.v39;
            return Some(if (l.v77 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(48);
        }
        272 => {
            return Some(294);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(if true { 275 } else { 288 });
        }
        275 => {
            l.v80 = l.v78;
            return Some(if (l.v80 < (l.v1 as i64)) { 276 } else { 280 });
        }
        276 => {
            l.v81 = (l.v80.wrapping_add(l.v2));
            l.v82 = (0_i64 as i8);
            return Some(if ((l.v82 as i64) > -65_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(288);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(284);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part7(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v18 = (l.v1 as i64);
            l.v16 = 32_i64;
            return Some(if (l.v80 == (l.v1 as i64)) { 281 } else { 283 });
        }
        281 => {
            return Some(32);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v83 = (l.v80.wrapping_sub(1_i64));
            l.v78 = l.v83;
            l.v79 = l.v80;
            return Some(if (l.v83 == 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(48);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(274);
        }
        288 => {
            l.v84 = (l.v82 as i64);
            l.v30 = l.v79;
            l.v31 = l.v80;
            l.v32 = l.v84;
            l.v33 = l.v81;
            l.v18 = l.v80;
            l.v16 = l.v84;
            return Some(if ((l.v82 as i64) >= 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(32);
        }
        290 => {
            return Some(293);
        }
        291 => {
            return Some(121);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(265);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v45 = l.v103;
            l.v46 = l.v76;
            l.v35 = l.v103;
            l.v34 = l.v39;
            return Some(if (l.v103 < (l.v1 as i64)) { 297 } else { 329 });
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(if true { 299 } else { 327 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v38 = l.v45;
            l.v47 = (l.v38.wrapping_add(l.v2));
            // unsigned char v48 = *(char *)v47;
            l.v49 = l.v38;
            return Some(if (0_i64 < -64_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(327);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v50 = l.v46;
            l.v51 = 0_i64;
            l.v52 = l.v51;
            return Some(if (0_i64 < 0_i64) { 304 } else { 311 });
        }
        304 => {
            l.v53 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v51.wrapping_rem(_d) } }) as u64);
            l.v54 = 0_i64;
            return Some(if (0_i64 < 224_i64) { 305 } else { 306 });
        }
        305 => {
            l.v52 = 0_i64;
            return Some(310);
        }
        306 => {
            l.v55 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 307 } else { 308 });
        }
        307 => {
            l.v52 = 0_i64;
            return Some(309);
        }
        308 => {
            // unsigned char v56 = *(char *)(v47 + 3);
            l.v52 = 0_i64;
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v57 = (l.v52 as u64);
            l.v43 = ((l.v57 as i64) as u32);
            l.v40 = (0_i64 as i32);
            l.v36 = l.v50;
            return Some(if ((l.v43 as i64) < 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(56);
        }
        313 => {
            return Some(326);
        }
        314 => {
            l.v58 = 0_i64;
            l.v59 = l.v50;
            return Some(if ((l.v43 as i64) < 170_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(70);
        }
        316 => {
            return Some(325);
        }
        317 => {
            l.v60 = 0_i64;
            l.v40 = (0_i64 as i32);
            l.v36 = l.v26;
            return Some(if (0_i64 == 0_i64) { 318 } else { 322 });
        }
        318 => {
            l.v58 = 0_i64;
            l.v59 = l.v26;
            return Some(if ((l.v43 as i64) >= 178_i64) { 319 } else { 320 });
        }
        319 => {
            l.v58 = 0_i64;
            l.v59 = l.v26;
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x10c4220 | source=crates/kr-ui/src/input.rs:312 | blocks=320..337
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_10c4220_part8(l: &mut Locals10C4220, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(70);
        }
        321 => {
            return Some(324);
        }
        322 => {
            return Some(56);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(298);
        }
        327 => {
            l.v10 = 0_i64;
            l._ret = 0_i64;
            return None;
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(54);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v98 = 1_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v105.wrapping_rem(_d) } }) != 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(212);
        }
        333 => {
            return Some(336);
        }
        334 => {
            l.v98 = 2_i64;
            return Some(212);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x10c4220 | size=1653B | source=crates/kr-ui/src/input.rs:312
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:312 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c4220(result2: i64) -> i64 {
    let mut l = Locals10C4220 {
        result: 0_i64,
        result2,
        v1: 0_u64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u32,
        v11: 0_i64,
        v13: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_u32,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u32,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u32,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u32,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_i64,
        v93: 0_i64,
        v95: 0_u32,
        v96: 0_i64,
        v97: 0_i8,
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
            0 => sub_10c4220_part0(&mut l, _pc),
            1 => sub_10c4220_part1(&mut l, _pc),
            2 => sub_10c4220_part2(&mut l, _pc),
            3 => sub_10c4220_part3(&mut l, _pc),
            4 => sub_10c4220_part4(&mut l, _pc),
            5 => sub_10c4220_part5(&mut l, _pc),
            6 => sub_10c4220_part6(&mut l, _pc),
            7 => sub_10c4220_part7(&mut l, _pc),
            8 => sub_10c4220_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x10c3f40 | size=199B | source=crates/kr-ui/src/input.rs:476
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:476 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c3f40(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c3f91,
        Lab10c3fc0,
        Lab10c3fe5,
        Lab10c3f7d,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                if (0_i64 == 0_i64) {
                    v1 = 0_i64;
                    v2 = 0_i64;
                    { _block = CfgBlock::Lab10c3f91; continue; }
                } else {
                    v3 = 0_i64;
                    v4 = (0_i64 as u64);
                    v5 = 0_i64;
                    if ((v4 as i64) == 0_i64) {
                        { _block = CfgBlock::Lab10c3fc0; continue; }
                    } else {
                        v6 = 0_i64;
                        v7 = (0_i64 as u64);
                        if ((v4 as i64) >= (v7 as i64)) {
                            if ((v4 as i64) != (v7 as i64)) {
                                { _block = CfgBlock::Lab10c3f7d; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c3fc0; continue; }
                            }
                        } else {
                            if (0_i64 > -65_i64) {
                                { _block = CfgBlock::Lab10c3fc0; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c3f7d; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab10c3f91;
                continue;
            }
            CfgBlock::Lab10c3f91 => {
                // *(int64_t *)(a1 + (int64_t)&g479) = 0;
                result = 0_i64;
                // *v1 = result;
                return result;
                _block = CfgBlock::Lab10c3fc0;
                continue;
            }
            CfgBlock::Lab10c3fc0 => {
                loop {
                    v8 = 0_i64;
                    if (0_i64 != 1_i64) {
                        break;
                    }
                    if (0_i64 == 10_i64) {
                        v8 = ((v4 as i64).wrapping_add(1_i64));
                        { _block = CfgBlock::Lab10c3fe5; continue; }
                    }
                }
                { _block = CfgBlock::Lab10c3fe5; continue; }
                _block = CfgBlock::Lab10c3fe5;
                continue;
            }
            CfgBlock::Lab10c3fe5 => {
                // *(int64_t *)(a1 + (int64_t)&g479) = v8;
                result = 0_i64;
                // *v3 = result;
                return result;
                _block = CfgBlock::Lab10c3f7d;
                continue;
            }
            CfgBlock::Lab10c3f7d => {
                // function_1726a0(v5, v7, 0, v4, &g386);
                v1 = v3;
                v2 = v6;
                { _block = CfgBlock::Lab10c3f91; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x10c6a10 | size=142B | source=crates/kr-ui/src/input.rs:476
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c6a10(a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c6a70,
        Lab10c6a95,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                v2 = 0_i64;
                v3 = 0_i64;
                if (v1 == 0_i64) {
                    { _block = CfgBlock::Lab10c6a70; continue; }
                } else {
                    v4 = (0_i64 as u64);
                    if (v1 >= (v4 as i64)) {
                        v3 = v1;
                        if (v1 != (v4 as i64)) {
                            // function_1726a0(v2, v4, 0, v1, &g386);
                            v3 = 0_i64;
                            { _block = CfgBlock::Lab10c6a70; continue; }
                        } else {
                            { _block = CfgBlock::Lab10c6a70; continue; }
                        }
                    } else {
                        v3 = v1;
                        if (0_i64 > -65_i64) {
                            { _block = CfgBlock::Lab10c6a70; continue; }
                        } else {
                            // function_1726a0(v2, v4, 0, v1, &g386);
                            v3 = 0_i64;
                            { _block = CfgBlock::Lab10c6a70; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab10c6a70;
                continue;
            }
            CfgBlock::Lab10c6a70 => {
                loop {
                    result = 0_i64;
                    if (0_i64 != 1_i64) {
                        break;
                    }
                    if (0_i64 == 10_i64) {
                        result = (v3.wrapping_add(1_i64));
                        return result;
                    }
                }
                _block = CfgBlock::Lab10c6a95;
                continue;
            }
            CfgBlock::Lab10c6a95 => {
                return result;
                break;
            }
        }
    }
    0_i64
}

// evidence=ida-hexrays | addr=0x10c4010 | size=514B | source=crates/kr-ui/src/input.rs:480
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:480 | confidence=high
pub fn sub_10c4010(a1: i64) -> i64 {
    #[allow(non_snake_case)]
    let sub_1726a0 = |_ptr: i64, len: u64, start: u64, end: u64| -> ! {
        panic!("slice index {start}..{end} out of bounds or not char boundary for len {len}")
    };
    let state = a1 as usize as *const u64;
    unsafe {
        let v3: u64 = core::ptr::read_unaligned(state.add(190));
        let v4: i64 = core::ptr::read_unaligned(state.add(182)) as i64;
        let v5: u64 = core::ptr::read_unaligned(state.add(183));
        let buf = v4 as usize as *const u8;
        if v3 != 0 {
            if v5 <= v3 {
                if v5 != v3 {
                    sub_1726a0(v4, v5, v3, v5);
                }
            } else if (*buf.add(v3 as usize) as i8) < -64 {
                sub_1726a0(v4, v5, v3, v5);
            }
        }
        let v6: u64 = v5.wrapping_sub(v3);
        let v7: *const u8 = buf.add(v3 as usize);
        let mut v8: u64 = 0;
        let mut v17: u64;
        let mut v18: u8;
        loop {
            let v9: u64 = v6.wrapping_sub(v8);
            let v10: *const u8 = v7.add(v8 as usize);
            let mut v11: u64;
            if v9 > 0xF {
                let addr = v10 as usize as u64;
                let mut v12: u64 = ((addr.wrapping_add(7)) & 0xFFFF_FFFF_FFFF_FFF8_u64).wrapping_sub(addr);
                if v12 != 0 {
                    v11 = 0;
                    loop {
                        if *v10.add(v11 as usize) == 10 {
                            break;
                        }
                        v11 += 1;
                        if v12 == v11 {
                            let v13 = v9.wrapping_sub(16);
                            if v12 <= v13 {
                                while v12 <= v13 {
                                    let w0 = core::ptr::read_unaligned(v7.add((v8 + v12) as usize) as *const u64);
                                    let w1 = core::ptr::read_unaligned(v7.add((v8 + v12 + 8) as usize) as *const u64);
                                    let x1 = w1 ^ 0x0A0A_0A0A_0A0A_0A0A_u64;
                                    let x0 = w0 ^ 0x0A0A_0A0A_0A0A_0A0A_u64;
                                    let mask = (x1 | 0x0101_0101_0101_0100_u64.wrapping_sub(x1))
                                        & (x0 | 0x0101_0101_0101_0100_u64.wrapping_sub(x0))
                                        & 0x8080_8080_8080_8080_u64;
                                    if mask != 0x8080_8080_8080_8080_u64 {
                                        break;
                                    }
                                    v12 += 16;
                                }
                            }
                            if v9 == v12 {
                                return v5 as i64;
                            }
                            let v14 = v10.add(v12 as usize);
                            let mut v15: u64 = 0;
                            while *v14.add(v15 as usize) != 10 {
                                v15 += 1;
                                if v6.wrapping_sub(v12).wrapping_sub(v8) == v15 {
                                    return v5 as i64;
                                }
                            }
                            v11 = v12.wrapping_add(v15);
                            break;
                        }
                    }
                } else {
                    let v13 = v9.wrapping_sub(16);
                    v12 = 0;
                    while v12 <= v13 {
                        let w0 = core::ptr::read_unaligned(v7.add((v8 + v12) as usize) as *const u64);
                        let w1 = core::ptr::read_unaligned(v7.add((v8 + v12 + 8) as usize) as *const u64);
                        let x1 = w1 ^ 0x0A0A_0A0A_0A0A_0A0A_u64;
                        let x0 = w0 ^ 0x0A0A_0A0A_0A0A_0A0A_u64;
                        let mask = (x1 | 0x0101_0101_0101_0100_u64.wrapping_sub(x1))
                            & (x0 | 0x0101_0101_0101_0100_u64.wrapping_sub(x0))
                            & 0x8080_8080_8080_8080_u64;
                        if mask != 0x8080_8080_8080_8080_u64 {
                            break;
                        }
                        v12 += 16;
                    }
                    if v9 == v12 {
                        return v5 as i64;
                    }
                    let v14 = v10.add(v12 as usize);
                    let mut v15: u64 = 0;
                    while *v14.add(v15 as usize) != 10 {
                        v15 += 1;
                        if v6.wrapping_sub(v12).wrapping_sub(v8) == v15 {
                            return v5 as i64;
                        }
                    }
                    v11 = v12.wrapping_add(v15);
                }
            } else {
                if v6 == v8 {
                    return v5 as i64;
                }
                v11 = 0;
                while *v10.add(v11 as usize) != 10 {
                    v11 += 1;
                    if v9 == v11 {
                        return v5 as i64;
                    }
                }
            }
            let v16 = v11.wrapping_add(v8).wrapping_add(1);
            v17 = v8.wrapping_add(v11);
            if v17 < v6 {
                v18 = *v7.add(v17 as usize);
                if v16 > v6 {
                    break;
                }
                v8 = v16;
                if v18 == 10 {
                    break;
                }
            } else {
                v8 = v16;
                if v16 > v6 {
                    return v5 as i64;
                }
            }
        }
        let v19 = v3.wrapping_add(v17);
        if v18 == 10 {
            v19 as i64
        } else {
            v5 as i64
        }
    }
}

// evidence=retdec-exact | addr=0x10c2a30 | size=2234B | source=crates/kr-ui/src/input.rs:503
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c2a30(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v100: i128 = 0_i128;
    let mut v101: i128 = 0_i128;
    let mut v102: i128 = 0_i128;
    let mut v103: i128 = 0_i128;
    let mut v104: i128 = 0_i128;
    let mut v105: i128 = 0_i128;
    let mut v106: i128 = 0_i128;
    let mut v107: i128 = 0_i128;
    let mut v108: i128 = 0_i128;
    let mut v109: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v110: i128 = 0_i128;
    let mut v111: i128 = 0_i128;
    let mut v112: i128 = 0_i128;
    let mut v113: i128 = 0_i128;
    let mut v114: i128 = 0_i128;
    let mut v115: i128 = 0_i128;
    let mut v116: i128 = 0_i128;
    let mut v117: i128 = 0_i128;
    let mut v118: i128 = 0_i128;
    let mut v119: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v120: i128 = 0_i128;
    let mut v121: i128 = 0_i128;
    let mut v122: i128 = 0_i128;
    let mut v123: i128 = 0_i128;
    let mut v124: i128 = 0_i128;
    let mut v125: i128 = 0_i128;
    let mut v126: i128 = 0_i128;
    let mut v127: i128 = 0_i128;
    let mut v128: i128 = 0_i128;
    let mut v129: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v130: i128 = 0_i128;
    let mut v131: i128 = 0_i128;
    let mut v132: i128 = 0_i128;
    let mut v133: i128 = 0_i128;
    let mut v134: i128 = 0_i128;
    let mut v135: i128 = 0_i128;
    let mut v136: i128 = 0_i128;
    let mut v137: i128 = 0_i128;
    let mut v138: i128 = 0_i128;
    let mut v139: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v140: i128 = 0_i128;
    let mut v141: i128 = 0_i128;
    let mut v142: i128 = 0_i128;
    let mut v143: i128 = 0_i128;
    let mut v144: i128 = 0_i128;
    let mut v145: i128 = 0_i128;
    let mut v146: i128 = 0_i128;
    let mut v147: i128 = 0_i128;
    let mut v148: i128 = 0_i128;
    let mut v149: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v150: i128 = 0_i128;
    let mut v151: i128 = 0_i128;
    let mut v152: i128 = 0_i128;
    let mut v153: i128 = 0_i128;
    let mut v154: i128 = 0_i128;
    let mut v155: i128 = 0_i128;
    let mut v156: i128 = 0_i128;
    let mut v157: i128 = 0_i128;
    let mut v158: i128 = 0_i128;
    let mut v159: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v160: i128 = 0_i128;
    let mut v161: i128 = 0_i128;
    let mut v162: i128 = 0_i128;
    let mut v163: i128 = 0_i128;
    let mut v164: i128 = 0_i128;
    let mut v165: i128 = 0_i128;
    let mut v166: i128 = 0_i128;
    let mut v167: i128 = 0_i128;
    let mut v168: i128 = 0_i128;
    let mut v169: i128 = 0_i128;
    let mut v17: i8 = 0_i8;
    let mut v170: i128 = 0_i128;
    let mut v171: i128 = 0_i128;
    let mut v172: i64 = 0_i64;
    let mut v173: i128 = 0_i128;
    let mut v174: i128 = 0_i128;
    let mut v175: i128 = 0_i128;
    let mut v176: i128 = 0_i128;
    let mut v177: i128 = 0_i128;
    let mut v178: i128 = 0_i128;
    let mut v179: i128 = 0_i128;
    let mut v18: i8 = 0_i8;
    let mut v180: i128 = 0_i128;
    let mut v181: i128 = 0_i128;
    let mut v182: i128 = 0_i128;
    let mut v183: i128 = 0_i128;
    let mut v184: i128 = 0_i128;
    let mut v185: i128 = 0_i128;
    let mut v186: i128 = 0_i128;
    let mut v187: i128 = 0_i128;
    let mut v188: i128 = 0_i128;
    let mut v189: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v190: i128 = 0_i128;
    let mut v191: i128 = 0_i128;
    let mut v192: i128 = 0_i128;
    let mut v193: i128 = 0_i128;
    let mut v194: i128 = 0_i128;
    let mut v195: i128 = 0_i128;
    let mut v196: i128 = 0_i128;
    let mut v197: i128 = 0_i128;
    let mut v198: i128 = 0_i128;
    let mut v199: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v200: i128 = 0_i128;
    let mut v201: i128 = 0_i128;
    let mut v202: i128 = 0_i128;
    let mut v203: i128 = 0_i128;
    let mut v204: i128 = 0_i128;
    let mut v205: i128 = 0_i128;
    let mut v206: i128 = 0_i128;
    let mut v207: i128 = 0_i128;
    let mut v208: i128 = 0_i128;
    let mut v209: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v210: i128 = 0_i128;
    let mut v211: i128 = 0_i128;
    let mut v212: i128 = 0_i128;
    let mut v213: i128 = 0_i128;
    let mut v214: i128 = 0_i128;
    let mut v215: i128 = 0_i128;
    let mut v216: i128 = 0_i128;
    let mut v217: i128 = 0_i128;
    let mut v218: i128 = 0_i128;
    let mut v219: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v220: i128 = 0_i128;
    let mut v221: i128 = 0_i128;
    let mut v222: i128 = 0_i128;
    let mut v223: i128 = 0_i128;
    let mut v224: i128 = 0_i128;
    let mut v225: i128 = 0_i128;
    let mut v226: i128 = 0_i128;
    let mut v227: i128 = 0_i128;
    let mut v228: i128 = 0_i128;
    let mut v229: i128 = 0_i128;
    let mut v23: i8 = 0_i8;
    let mut v230: i128 = 0_i128;
    let mut v231: i128 = 0_i128;
    let mut v232: i128 = 0_i128;
    let mut v233: i128 = 0_i128;
    let mut v234: i128 = 0_i128;
    let mut v235: i128 = 0_i128;
    let mut v236: i128 = 0_i128;
    let mut v237: i128 = 0_i128;
    let mut v238: i128 = 0_i128;
    let mut v239: i128 = 0_i128;
    let mut v24: i8 = 0_i8;
    let mut v240: i128 = 0_i128;
    let mut v241: i128 = 0_i128;
    let mut v242: i128 = 0_i128;
    let mut v243: i128 = 0_i128;
    let mut v244: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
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
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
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
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i8 = 0_i8;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i128 = 0_i128;
    let mut v87: i128 = 0_i128;
    let mut v88: i128 = 0_i128;
    let mut v89: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut v90: i128 = 0_i128;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i128 = 0_i128;
    let mut v94: i128 = 0_i128;
    let mut v95: i128 = 0_i128;
    let mut v96: i128 = 0_i128;
    let mut v97: i128 = 0_i128;
    let mut v98: i128 = 0_i128;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c3256,
        Lab10c2b26,
        Lab10c326a,
        Lab10c32cc,
        Lab10c2b4c,
        Lab10c2b00,
        Lab10c326f,
        Lab10c32c7,
        Lab10c3296,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                result = 0_i64;
                v1 = (0_i64 as u64);
                if (result == 0_i64) {
                    if ((v1 as i64) == 0_i64) {
                        return 0_i64;
                    }
                    v5 = 0_i64;
                    v7 = 0_i64;
                    if ((v1 as i64) >= v7) {
                        v2 = v7;
                        v3 = v5;
                        if ((v1 as i64) != v7) {
                            { _block = CfgBlock::Lab10c3256; continue; }
                        } else {
                            { _block = CfgBlock::Lab10c2b26; continue; }
                        }
                    } else {
                        v2 = v7;
                        v3 = v5;
                        if (0_i64 > -65_i64) {
                            { _block = CfgBlock::Lab10c2b26; continue; }
                        } else {
                            { _block = CfgBlock::Lab10c3256; continue; }
                        }
                    }
                } else {
                    v8 = (0_i64 as i8);
                    if (result != 2_i64) {
                        if ((v1 as i64) == 0_i64) {
                            return 0_i64;
                        }
                        v6 = 0_i64;
                        v9 = 0_i64;
                        if ((v1 as i64) >= v9) {
                            v2 = v9;
                            v3 = v6;
                            if ((v1 as i64) != v9) {
                                { _block = CfgBlock::Lab10c3256; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c2b4c; continue; }
                            }
                        } else {
                            v2 = v9;
                            v3 = v6;
                            if (0_i64 > -65_i64) {
                                { _block = CfgBlock::Lab10c2b4c; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c3256; continue; }
                            }
                        }
                    } else {
                        if ((v8 as i64) != 1_i64) {
                            return result;
                        }
                        if ((v1 as i64) == 0_i64) {
                            return 0_i64;
                        }
                        v4 = 0_i64;
                        v10 = 0_i64;
                        if ((v1 as i64) >= v10) {
                            v2 = v10;
                            v3 = v4;
                            if ((v1 as i64) != v10) {
                                { _block = CfgBlock::Lab10c3256; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c2b00; continue; }
                            }
                        } else {
                            v2 = v10;
                            v3 = v4;
                            if (0_i64 > -65_i64) {
                                { _block = CfgBlock::Lab10c2b00; continue; }
                            } else {
                                { _block = CfgBlock::Lab10c3256; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab10c3256;
                continue;
            }
            CfgBlock::Lab10c3256 => {
                v11 = 0_i64;
                v12 = 0_i64;
                v13 = 0_i64;
                { _block = CfgBlock::Lab10c326a; continue; }
                _block = CfgBlock::Lab10c2b26;
                continue;
            }
            CfgBlock::Lab10c2b26 => {
                if ((v1 as i64) >= 32_i64) {
                    return 0_i64;
                }
                v19 = 0_i64;
                v21 = 0_i64;
                if ((v1 as i64) >= 4_i64) {
                    v172 = 0_i64;
                    v173 = (0_i64 as i128);
                    v174 = (0_i64 as i128);
                    v175 = (0_i64 as i128);
                    v176 = (0_i64 as i128);
                    v177 = (0_i64 as i128);
                    v178 = (0_i64 as i128);
                    v179 = (0_i64 as i128);
                    v180 = (0_i64 as i128);
                    v181 = (0_i64 as i128);
                    v182 = (0_i64 as i128);
                    v183 = (0_i64 as i128);
                    v184 = ((v180 as i64) as i128);
                    v185 = ((v183 as i64) as i128);
                    if (v172 != 4_i64) {
                        v186 = (0_i64 as i128);
                        v187 = (0_i64 as i128);
                        v188 = (0_i64 as i128);
                        v189 = (0_i64 as i128);
                        v190 = (0_i64 as i128);
                        v191 = (0_i64 as i128);
                        v192 = (0_i64 as i128);
                        v193 = (0_i64 as i128);
                        v194 = (0_i64 as i128);
                        v195 = (0_i64 as i128);
                        v184 = ((v194 as i64) as i128);
                        v185 = ((v195 as i64) as i128);
                        if (v172 != 8_i64) {
                            v196 = (0_i64 as i128);
                            v197 = (0_i64 as i128);
                            v198 = (0_i64 as i128);
                            v199 = (0_i64 as i128);
                            v200 = (0_i64 as i128);
                            v201 = (0_i64 as i128);
                            v202 = (0_i64 as i128);
                            v203 = (0_i64 as i128);
                            v204 = (0_i64 as i128);
                            v205 = (0_i64 as i128);
                            v184 = ((v204 as i64) as i128);
                            v185 = ((v205 as i64) as i128);
                            if (v172 != 12_i64) {
                                v206 = (0_i64 as i128);
                                v207 = (0_i64 as i128);
                                v208 = (0_i64 as i128);
                                v209 = (0_i64 as i128);
                                v210 = (0_i64 as i128);
                                v211 = (0_i64 as i128);
                                v212 = (0_i64 as i128);
                                v213 = (0_i64 as i128);
                                v214 = (0_i64 as i128);
                                v215 = (0_i64 as i128);
                                v184 = ((v214 as i64) as i128);
                                v185 = ((v215 as i64) as i128);
                                if (v172 != 16_i64) {
                                    v216 = (0_i64 as i128);
                                    v217 = (0_i64 as i128);
                                    v218 = (0_i64 as i128);
                                    v219 = (0_i64 as i128);
                                    v220 = (0_i64 as i128);
                                    v221 = (0_i64 as i128);
                                    v222 = (0_i64 as i128);
                                    v223 = (0_i64 as i128);
                                    v224 = (0_i64 as i128);
                                    v225 = (0_i64 as i128);
                                    v184 = ((v224 as i64) as i128);
                                    v185 = ((v225 as i64) as i128);
                                    if (v172 != 20_i64) {
                                        v226 = (0_i64 as i128);
                                        v227 = (0_i64 as i128);
                                        v228 = (0_i64 as i128);
                                        v229 = (0_i64 as i128);
                                        v230 = (0_i64 as i128);
                                        v231 = (0_i64 as i128);
                                        v232 = (0_i64 as i128);
                                        v233 = (0_i64 as i128);
                                        v234 = (0_i64 as i128);
                                        v235 = (0_i64 as i128);
                                        v184 = ((v234 as i64) as i128);
                                        v185 = ((v235 as i64) as i128);
                                        if (v172 != 24_i64) {
                                            v236 = (0_i64 as i128);
                                            v237 = (0_i64 as i128);
                                            v238 = (0_i64 as i128);
                                            v239 = (0_i64 as i128);
                                            v240 = (0_i64 as i128);
                                            v241 = (0_i64 as i128);
                                            v242 = (0_i64 as i128);
                                            v243 = (0_i64 as i128);
                                            v184 = (0_i64 as i128);
                                            v185 = (0_i64 as i128);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v244 = (0_i64 as i128);
                    v20 = 0_i64;
                    v22 = v172;
                    { _block = CfgBlock::Lab10c32c7; continue; }
                } else {
                    { _block = CfgBlock::Lab10c32cc; continue; }
                }
                _block = CfgBlock::Lab10c326a;
                continue;
            }
            CfgBlock::Lab10c326a => {
                v14 = v11;
                v15 = v12;
                v16 = v13;
                result2 = v11;
                if ((v1 as i64) == v13) {
                    return result2;
                }
                { _block = CfgBlock::Lab10c326f; continue; }
                _block = CfgBlock::Lab10c32cc;
                continue;
            }
            CfgBlock::Lab10c32cc => {
                v23 = (0_i64 as i8);
                v24 = (((v23 as i64).wrapping_add(64_i64)) as i8);
                v20 = 0_i64;
                v22 = (v21.wrapping_add(1_i64));
                { _block = CfgBlock::Lab10c32c7; continue; }
                _block = CfgBlock::Lab10c2b4c;
                continue;
            }
            CfgBlock::Lab10c2b4c => {
                if ((v1 as i64) >= 32_i64) {
                    // function_34d290(v6, v1, v6, v1);
                    return 0_i64;
                }
                if ((v1 as i64) >= 4_i64) {
                    v26 = 0_i64;
                    v27 = (0_i64 as i128);
                    v28 = (0_i64 as i128);
                    v29 = (0_i64 as i128);
                    v30 = (0_i64 as i128);
                    v31 = (0_i64 as i128);
                    v32 = (0_i64 as i128);
                    v33 = (0_i64 as i128);
                    v34 = (0_i64 as i128);
                    v35 = (0_i64 as i128);
                    v36 = (0_i64 as i128);
                    v37 = (0_i64 as i128);
                    v38 = ((v34 as i64) as i128);
                    v39 = ((v37 as i64) as i128);
                    if (v26 != 4_i64) {
                        v40 = (0_i64 as i128);
                        v41 = (0_i64 as i128);
                        v42 = (0_i64 as i128);
                        v43 = (0_i64 as i128);
                        v44 = (0_i64 as i128);
                        v45 = (0_i64 as i128);
                        v46 = (0_i64 as i128);
                        v47 = (0_i64 as i128);
                        v48 = (0_i64 as i128);
                        v49 = (0_i64 as i128);
                        v38 = ((v48 as i64) as i128);
                        v39 = ((v49 as i64) as i128);
                        if (v26 != 8_i64) {
                            v50 = (0_i64 as i128);
                            v51 = (0_i64 as i128);
                            v52 = (0_i64 as i128);
                            v53 = (0_i64 as i128);
                            v54 = (0_i64 as i128);
                            v55 = (0_i64 as i128);
                            v56 = (0_i64 as i128);
                            v57 = (0_i64 as i128);
                            v58 = (0_i64 as i128);
                            v59 = (0_i64 as i128);
                            v38 = ((v58 as i64) as i128);
                            v39 = ((v59 as i64) as i128);
                            if (v26 != 12_i64) {
                                v60 = (0_i64 as i128);
                                v61 = (0_i64 as i128);
                                v62 = (0_i64 as i128);
                                v63 = (0_i64 as i128);
                                v64 = (0_i64 as i128);
                                v65 = (0_i64 as i128);
                                v66 = (0_i64 as i128);
                                v67 = (0_i64 as i128);
                                v68 = (0_i64 as i128);
                                v69 = (0_i64 as i128);
                                v38 = ((v68 as i64) as i128);
                                v39 = ((v69 as i64) as i128);
                                if (v26 != 16_i64) {
                                    v70 = (0_i64 as i128);
                                    v71 = (0_i64 as i128);
                                    v72 = (0_i64 as i128);
                                    v73 = (0_i64 as i128);
                                    v74 = (0_i64 as i128);
                                    v75 = (0_i64 as i128);
                                    v76 = (0_i64 as i128);
                                    v77 = (0_i64 as i128);
                                    v78 = (0_i64 as i128);
                                    v79 = (0_i64 as i128);
                                    v38 = ((v78 as i64) as i128);
                                    v39 = ((v79 as i64) as i128);
                                    if (v26 != 20_i64) {
                                        v80 = (0_i64 as i128);
                                        v81 = (0_i64 as i128);
                                        v82 = (0_i64 as i128);
                                        v83 = (0_i64 as i128);
                                        v84 = (0_i64 as i128);
                                        v85 = (0_i64 as i128);
                                        v86 = (0_i64 as i128);
                                        v87 = (0_i64 as i128);
                                        v88 = (0_i64 as i128);
                                        v89 = (0_i64 as i128);
                                        v38 = ((v88 as i64) as i128);
                                        v39 = ((v89 as i64) as i128);
                                        if (v26 != 24_i64) {
                                            v90 = (0_i64 as i128);
                                            v91 = (0_i64 as i128);
                                            v92 = (0_i64 as i128);
                                            v93 = (0_i64 as i128);
                                            v94 = (0_i64 as i128);
                                            v95 = (0_i64 as i128);
                                            v96 = (0_i64 as i128);
                                            v97 = (0_i64 as i128);
                                            v38 = (0_i64 as i128);
                                            v39 = (0_i64 as i128);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v98 = (0_i64 as i128);
                    // __asm_movq_105(__asm_paddq(__asm_pshufd(v98, -18), v98));
                    v25 = v26;
                    { _block = CfgBlock::Lab10c3296; continue; }
                } else {
                    v25 = 1_i64;
                    { _block = CfgBlock::Lab10c3296; continue; }
                }
                _block = CfgBlock::Lab10c2b00;
                continue;
            }
            CfgBlock::Lab10c2b00 => {
                if ((v1 as i64) >= 32_i64) {
                    return 0_i64;
                }
                v14 = 0_i64;
                v15 = v4;
                v16 = 0_i64;
                if ((v1 as i64) >= 4_i64) {
                    v99 = 0_i64;
                    v100 = (0_i64 as i128);
                    v101 = (0_i64 as i128);
                    v102 = (0_i64 as i128);
                    v103 = (0_i64 as i128);
                    v104 = (0_i64 as i128);
                    v105 = (0_i64 as i128);
                    v106 = (0_i64 as i128);
                    v107 = (0_i64 as i128);
                    v108 = (0_i64 as i128);
                    v109 = (0_i64 as i128);
                    v110 = (0_i64 as i128);
                    v111 = ((v107 as i64) as i128);
                    v112 = ((v110 as i64) as i128);
                    if (v99 != 4_i64) {
                        v113 = (0_i64 as i128);
                        v114 = (0_i64 as i128);
                        v115 = (0_i64 as i128);
                        v116 = (0_i64 as i128);
                        v117 = (0_i64 as i128);
                        v118 = (0_i64 as i128);
                        v119 = (0_i64 as i128);
                        v120 = (0_i64 as i128);
                        v121 = (0_i64 as i128);
                        v122 = (0_i64 as i128);
                        v111 = ((v121 as i64) as i128);
                        v112 = ((v122 as i64) as i128);
                        if (v99 != 8_i64) {
                            v123 = (0_i64 as i128);
                            v124 = (0_i64 as i128);
                            v125 = (0_i64 as i128);
                            v126 = (0_i64 as i128);
                            v127 = (0_i64 as i128);
                            v128 = (0_i64 as i128);
                            v129 = (0_i64 as i128);
                            v130 = (0_i64 as i128);
                            v131 = (0_i64 as i128);
                            v132 = (0_i64 as i128);
                            v111 = ((v131 as i64) as i128);
                            v112 = ((v132 as i64) as i128);
                            if (v99 != 12_i64) {
                                v133 = (0_i64 as i128);
                                v134 = (0_i64 as i128);
                                v135 = (0_i64 as i128);
                                v136 = (0_i64 as i128);
                                v137 = (0_i64 as i128);
                                v138 = (0_i64 as i128);
                                v139 = (0_i64 as i128);
                                v140 = (0_i64 as i128);
                                v141 = (0_i64 as i128);
                                v142 = (0_i64 as i128);
                                v111 = ((v141 as i64) as i128);
                                v112 = ((v142 as i64) as i128);
                                if (v99 != 16_i64) {
                                    v143 = (0_i64 as i128);
                                    v144 = (0_i64 as i128);
                                    v145 = (0_i64 as i128);
                                    v146 = (0_i64 as i128);
                                    v147 = (0_i64 as i128);
                                    v148 = (0_i64 as i128);
                                    v149 = (0_i64 as i128);
                                    v150 = (0_i64 as i128);
                                    v151 = (0_i64 as i128);
                                    v152 = (0_i64 as i128);
                                    v111 = ((v151 as i64) as i128);
                                    v112 = ((v152 as i64) as i128);
                                    if (v99 != 20_i64) {
                                        v153 = (0_i64 as i128);
                                        v154 = (0_i64 as i128);
                                        v155 = (0_i64 as i128);
                                        v156 = (0_i64 as i128);
                                        v157 = (0_i64 as i128);
                                        v158 = (0_i64 as i128);
                                        v159 = (0_i64 as i128);
                                        v160 = (0_i64 as i128);
                                        v161 = (0_i64 as i128);
                                        v162 = (0_i64 as i128);
                                        v111 = ((v161 as i64) as i128);
                                        v112 = ((v162 as i64) as i128);
                                        if (v99 != 24_i64) {
                                            v163 = (0_i64 as i128);
                                            v164 = (0_i64 as i128);
                                            v165 = (0_i64 as i128);
                                            v166 = (0_i64 as i128);
                                            v167 = (0_i64 as i128);
                                            v168 = (0_i64 as i128);
                                            v169 = (0_i64 as i128);
                                            v170 = (0_i64 as i128);
                                            v111 = (0_i64 as i128);
                                            v112 = (0_i64 as i128);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v171 = (0_i64 as i128);
                    v11 = 0_i64;
                    v12 = v4;
                    v13 = v99;
                    { _block = CfgBlock::Lab10c326a; continue; }
                } else {
                    { _block = CfgBlock::Lab10c326f; continue; }
                }
                _block = CfgBlock::Lab10c326f;
                continue;
            }
            CfgBlock::Lab10c326f => {
                v17 = (0_i64 as i8);
                v18 = (((v17 as i64).wrapping_add(64_i64)) as i8);
                v11 = 0_i64;
                v12 = v15;
                v13 = (v16.wrapping_add(1_i64));
                { _block = CfgBlock::Lab10c326a; continue; }
                _block = CfgBlock::Lab10c32c7;
                continue;
            }
            CfgBlock::Lab10c32c7 => {
                v19 = v20;
                v21 = v22;
                result2 = v20;
                if ((v1 as i64) == v22) {
                    return result2;
                }
                { _block = CfgBlock::Lab10c32cc; continue; }
                _block = CfgBlock::Lab10c3296;
                continue;
            }
            CfgBlock::Lab10c3296 => {
                if ((v1 as i64) == v25) {
                    return 0_i64;
                }
                // v25++;
                { _block = CfgBlock::Lab10c3296; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x1115920 | size=28245B | source=crates/kr-ui/src/input.rs:503 | panic_locs=3
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:503 | confidence=high
pub fn sub_1115920() {
    todo!()
}

// evidence=native-neighbor | addr=0x10c32f0 | size=1442B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c32f0() {
    todo!()
}

// RawVec::grow_amortized helper matching Rust alloc layout [cap, ptr, len].
unsafe fn grow_input_vec(vec: *mut u64, len: usize, additional: usize, align: usize, elem_size: usize) {
    use std::alloc::{alloc, handle_alloc_error, realloc, Layout};
    let old_cap = *vec as usize;
    let required = len.checked_add(additional).expect("capacity overflow");
    let min_cap = if elem_size == 1 {
        8
    } else if elem_size <= 1024 {
        4
    } else {
        1
    };
    let new_cap = old_cap.saturating_mul(2).max(required).max(min_cap);
    let new_size = new_cap.checked_mul(elem_size).expect("capacity overflow");
    let new_layout = Layout::from_size_align(new_size, align).expect("capacity overflow");
    let new_ptr = if old_cap == 0 {
        alloc(new_layout)
    } else {
        let old_size = old_cap.checked_mul(elem_size).expect("capacity overflow");
        let old_layout = Layout::from_size_align(old_size, align).expect("capacity overflow");
        let old_ptr = *vec.add(1) as usize as *mut u8;
        realloc(old_ptr, old_layout, new_size)
    };
    if new_ptr.is_null() {
        handle_alloc_error(new_layout);
    }
    *vec = new_cap as u64;
    *vec.add(1) = new_ptr as usize as u64;
}

// evidence=ida-hexrays | addr=0x10c38a0 | size=596B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c38a0(a1: *mut u64, a2: *const u8, a3: usize) -> *mut u64 {
    let mut out = [0_u64, 1_u64, 0_u64];
    let mut pos: usize = 0;
    let mut span_start: usize = 0;
    while pos < a3 {
        let step_start = pos;
        let b0 = *a2.add(pos) as u32;
        let (ch, width) = if (b0 & 0x80) != 0 {
            let low = b0 & 0x1F;
            let b1 = (*a2.add(pos + 1) & 0x3F) as u32;
            if b0 <= 0xDF {
                (b1 | (low << 6), 2_usize)
            } else {
                let b12 = (b1 << 6) | ((*a2.add(pos + 2) & 0x3F) as u32);
                if b0 < 0xF0 {
                    ((low << 12) | b12, 3_usize)
                } else {
                    (((b0 & 7) << 18) | (b12 << 6) | ((*a2.add(pos + 3) & 0x3F) as u32), 4_usize)
                }
            }
        } else {
            (b0, 1_usize)
        };
        pos += width;
        if ch == 13 || ch == 10 {
            let chunk_len = step_start - span_start;
            let cur_len = out[2] as usize;
            if chunk_len > (out[0] as usize).wrapping_sub(cur_len) {
                grow_input_vec(out.as_mut_ptr(), cur_len, chunk_len, 1, 1);
            }
            if chunk_len != 0 {
                let dst = (out[1] as usize as *mut u8).add(out[2] as usize);
                core::ptr::copy_nonoverlapping(a2.add(span_start), dst, chunk_len);
            }
            let after_chunk = (out[2] as usize) + chunk_len;
            out[2] = after_chunk as u64;
            if out[0] as usize == after_chunk {
                grow_input_vec(out.as_mut_ptr(), out[0] as usize, 1, 1, 1);
            }
            *(out[1] as usize as *mut u8).add(after_chunk) = b' ';
            out[2] = (after_chunk + 1) as u64;
            span_start = pos;
        }
    }
    let tail_len = a3 - span_start;
    let cur_len = out[2] as usize;
    if tail_len > (out[0] as usize).wrapping_sub(cur_len) {
        grow_input_vec(out.as_mut_ptr(), cur_len, tail_len, 1, 1);
    }
    if tail_len != 0 {
        let dst = (out[1] as usize as *mut u8).add(out[2] as usize);
        core::ptr::copy_nonoverlapping(a2.add(span_start), dst, tail_len);
    }
    out[2] = (cur_len + tail_len) as u64;
    *a1 = out[0];
    *a1.add(1) = out[1];
    *a1.add(2) = out[2];
    a1
}

// evidence=native-neighbor | addr=0x10c3b00 | size=431B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c3b00() {
    todo!()
}

// evidence=ida-hexrays | addr=0x10c3cb0 | size=653B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c3cb0(a1: *mut u64, a2: *const u64) -> *mut u8 {
    let mut out = [0_u64, 1_u64, 0_u64];
    let mut limit = *a2.add(2) as usize;
    if limit != 0 {
        let mut ptr = *a2 as usize as *const u8;
        let end = *a2.add(1) as usize as *const u8;
        let byte_len = (end as usize).wrapping_sub(ptr as usize);
        if byte_len != 0 {
            let est = (byte_len + 3) / 4;
            let reserve = if limit < est { limit } else { est };
            grow_input_vec(out.as_mut_ptr(), 0, reserve, 1, 1);
        }
        while limit != 0 && ptr != end {
            let b0 = *ptr as u32;
            let (cp, is_ascii, enc_len) = if (b0 & 0x80) == 0 {
                ptr = ptr.add(1);
                (b0, true, 1_usize)
            } else {
                let low = b0 & 0x1F;
                let b1 = (*ptr.add(1) & 0x3F) as u32;
                let val = if b0 <= 0xDF {
                    ptr = ptr.add(2);
                    b1 | (low << 6)
                } else {
                    let b12 = (b1 << 6) | ((*ptr.add(2) & 0x3F) as u32);
                    if b0 < 0xF0 {
                        ptr = ptr.add(3);
                        (low << 12) | b12
                    } else {
                        let b3 = (*ptr.add(3) & 0x3F) as u32;
                        ptr = ptr.add(4);
                        ((b0 & 7) << 18) | (b12 << 6) | b3
                    }
                };
                if val < 0x80 {
                    (val, true, 1_usize)
                } else if val < 0x800 {
                    (val, false, 2_usize)
                } else if val < 0x10000 {
                    (val, false, 3_usize)
                } else {
                    (val, false, 4_usize)
                }
            };
            let cur_len = out[2] as usize;
            if enc_len > (out[0] as usize).wrapping_sub(cur_len) {
                grow_input_vec(out.as_mut_ptr(), cur_len, enc_len, 1, 1);
            }
            let dst = (out[1] as usize as *mut u8).add(cur_len);
            if is_ascii {
                *dst = cp as u8;
            } else if cp < 0x800 {
                *dst = ((cp >> 6) | 0xC0) as u8;
                *dst.add(1) = ((cp & 0x3F) | 0x80) as u8;
            } else if cp <= 0xFFFF {
                *dst = ((cp >> 12) | 0xE0) as u8;
                *dst.add(1) = (((cp >> 6) & 0x3F) | 0x80) as u8;
                *dst.add(2) = ((cp & 0x3F) | 0x80) as u8;
            } else {
                *dst = ((cp >> 18) | 0xF0) as u8;
                *dst.add(1) = (((cp >> 12) & 0x3F) | 0x80) as u8;
                *dst.add(2) = (((cp >> 6) & 0x3F) | 0x80) as u8;
                *dst.add(3) = ((cp & 0x3F) | 0x80) as u8;
            }
            out[2] = (cur_len + enc_len) as u64;
            limit -= 1;
        }
    }
    *a1 = out[0];
    *a1.add(1) = out[1];
    *a1.add(2) = out[2];
    out[1] as usize as *mut u8
}

// evidence=ida-hexrays | addr=0x10c4970 | size=857B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c4970(a1: *const u8, mut a2: i64, a3: u64) -> u64 {
    let mut v3: *const u8 = *(a1.add(1432) as *const *const u8);
    let v4: u64 = *(a1.add(1440) as *const u64);
    let v37: *const u8 = v3.wrapping_add(8);
    let mut v5: u64;
    let mut v6: u64;
    let mut v7: u64;
    let mut v8: i64;
    v5 = 0;
    v6 = 0;
    v7 = 0;
    v8 = 0;
    let v34: i64 = a2;

    let mut _outer_guard = 2_u32;
    let v19: u64 = loop {
        if _outer_guard == 0 {
            break 0;
        }
        let mut v9: i8 = 1;
        let v20: u64;
        let v21: u64;

        if v4 < v5 {
            v20 = v7;
            v21 = *(a1.add(1440) as *const u64);
        } else {
            let mut v10: u64 = v5;
            let (found_v20, found_v21, found_v9) = loop {
                let v11: u64 = v4.wrapping_sub(v10);
                let v12: *const u8 = v3.wrapping_add(v10 as usize);
                if v11 <= 0xF {
                    if v4 == v10 {
                        v5 = *(a1.add(1440) as *const u64);
                        break (v7, *(a1.add(1440) as *const u64), 1_i8);
                    }
                    let mut v13: u64;
                    v13 = 0;
                    let mut hit = false;
                    while *v12.add(v13 as usize) != 10 {
                        v13 += 1;
                        if v11 == v13 {
                            hit = true;
                            break;
                        }
                    }
                    if hit {
                        v5 = *(a1.add(1440) as *const u64);
                        break (v7, *(a1.add(1440) as *const u64), 1_i8);
                    }
                    v5 = v10 + v13 + 1;
                    let cand_v21 = v13 + v10;
                    if cand_v21 < v4 && *v3.add(cand_v21 as usize) == 10 {
                        break (v5, cand_v21, 0_i8);
                    }
                    v10 = v5;
                    if v5 > v4 {
                        break (v7, *(a1.add(1440) as *const u64), 1_i8);
                    }
                    continue;
                }

                let v12_addr = v12 as usize as u64;
                let mut v14: u64;
                v14 = ((v12_addr.wrapping_add(7)) & 0xFFFF_FFFF_FFFF_FFF8_u64).wrapping_sub(v12_addr);
                let mut skip_swar = false;
                if v14 != 0 {
                    let mut v16: u64;
                    v16 = 0;
                    let mut matched_unaligned = false;
                    while *v12.add(v16 as usize) != 10 {
                        v16 += 1;
                        if v14 == v16 {
                            matched_unaligned = true;
                            break;
                        }
                    }
                    if !matched_unaligned {
                        v9 = 1;
                        v5 = v10 + v16 + 1;
                        let cand_v21 = v16 + v10;
                        if cand_v21 < v4 && *v3.add(cand_v21 as usize) == 10 {
                            break (v5, cand_v21, 0_i8);
                        }
                        v10 = v5;
                        if v5 > v4 {
                            break (v7, *(a1.add(1440) as *const u64), 1_i8);
                        }
                        continue;
                    }
                    let v15 = v11 - 16;
                    if v14 > v11 - 16 {
                        skip_swar = true;
                    }
                }

                if !skip_swar {
                    let v15 = v11 - 16;
                    loop {
                        let w_hi = (v37.wrapping_add((v10 + v14) as usize) as *const u64)
                            .read_unaligned();
                        let w_lo = (v37
                            .wrapping_add((v10 + v14) as usize)
                            .wrapping_sub(8) as *const u64)
                            .read_unaligned();
                        let w_lo2 = (v37
                            .wrapping_add((v10 + v14) as usize)
                            .wrapping_sub(8) as *const u64)
                            .read_unaligned();
                        let test = ((w_hi ^ 0x0A0A_0A0A_0A0A_0A0A_u64)
                            | 0x0101_0101_0101_0100_u64
                                .wrapping_sub(w_hi ^ 0x0A0A_0A0A_0A0A_0A0A_u64))
                            & (w_lo
                                | 0x0101_0101_0101_0100_u64
                                    .wrapping_sub(w_lo2 ^ 0x0A0A_0A0A_0A0A_0A0A_u64))
                            & 0x8080_8080_8080_8080_u64;
                        if test != 0x8080_8080_8080_8080_u64 {
                            break;
                        }
                        v14 += 16;
                        if v14 > v15 {
                            break;
                        }
                    }
                }

                if v11 == v14 {
                    v5 = *(a1.add(1440) as *const u64);
                    a2 = v34;
                    v3 = *(a1.add(1432) as *const *const u8);
                    break (v7, v5, 1_i8);
                }

                let v17: *const u8 = v12.wrapping_add(v14 as usize);
                let mut v18: u64;
                v18 = 0;
                v3 = *(a1.add(1432) as *const *const u8);
                v9 = 1;
                let mut reached_end = false;
                while *v17.add(v18 as usize) != 10 {
                    v18 += 1;
                    if v4 - v14 - v10 == v18 {
                        reached_end = true;
                        break;
                    }
                }
                if reached_end {
                    v5 = *(a1.add(1440) as *const u64);
                    a2 = v34;
                    break (v7, v5, 1_i8);
                }
                let v13 = v14 + v18;
                a2 = v34;
                v5 = v10 + v13 + 1;
                let cand_v21 = v13 + v10;
                if cand_v21 < v4 && *v3.add(cand_v21 as usize) == 10 {
                    break (v5, cand_v21, 0_i8);
                }
                v10 = v5;
                if v5 > v4 {
                    break (v7, *(a1.add(1440) as *const u64), 1_i8);
                }
            };
            v20 = found_v20;
            v21 = found_v21;
            v9 = found_v9;
        }

        let line_len = v21.wrapping_sub(v7);
        if v8 != a2 {
            v8 += 1;
            v6 = v6.wrapping_add(line_len + 1);
            v7 = v20;
            if v9 != 0 {
                return *(a1.add(1464) as *const u64);
            }
            continue;
        }
        break line_len;
    };

    let mut v22: u64 = a3;
    if v19 < a3 {
        v22 = v19;
    }
    let v23: u64 = v6.wrapping_add(v22);
    let mut result: u64;
    if *a1.add(1561) != 0 {
        let mut v24: *const u8 = *(a1.add(1456) as *const *const u8);
        result = *(a1.add(1464) as *const u64);
        let v25: *const u8 = v24.wrapping_add(result as usize);
        if v23 <= 2 {
            let v27: u64;
            v27 = 0;
            if v24 != v25 {
                return v27;
            }
        } else {
            let mut v26: u64 = v23 / 3;
            let mut v27: u64;
            v27 = 0;
            let mut v28: *const u8 = *(a1.add(1456) as *const *const u8);
            while v28 != v25 {
                let v29: i8 = *(v28 as *const i8);
                if v29 >= 0 {
                    v24 = v28.wrapping_add(1);
                } else if (v29 as u8) < 0xE0_u8 {
                    v24 = v28.wrapping_add(2);
                } else {
                    let step = 4_usize - (((v29 as u8) < 0xF0_u8) as usize);
                    v24 = v28.wrapping_add(step);
                }
                v27 = v27.wrapping_add((v24 as usize - v28 as usize) as u64);
                v28 = v24;
                v26 -= 1;
                if v26 == 0 {
                    if v24 != v25 {
                        return v27;
                    }
                    break;
                }
            }
        }
    } else if *(a1.add(40) as *const i32) == 2 || v23 <= *(a1.add(1520) as *const u64) {
        if *(a1.add(1464) as *const u64) < v23 {
            return *(a1.add(1464) as *const u64);
        }
        return v23;
    } else {
        result = 0;
        let v32: bool = v23 < *(a1.add(32) as *const u64);
        let v33: u64 = v23.wrapping_sub(*(a1.add(32) as *const u64));
        if !v32 {
            result = v33;
        }
        let v31 = *(a1.add(1520) as *const u64);
        if v31 > result {
            return *(a1.add(1520) as *const u64);
        }
    }
    result
}

// evidence=ida-hexrays | addr=0x10c4cd0 | size=194B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c4cd0(a1: *mut u8, a2: *const u8, a3: usize) {
    use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
    let cur_len = *(a1.add(1464) as *const u64) as usize;
    let cur_ptr = *(a1.add(1456) as *const u64) as usize as *mut u8;
    let same = cur_len == a3
        && (a3 == 0
            || core::slice::from_raw_parts(cur_ptr, cur_len)
                == core::slice::from_raw_parts(a2, a3));
    if !same {
        assert!(a3 <= isize::MAX as usize, "capacity overflow");
        let new_ptr = if a3 != 0 {
            let layout = Layout::from_size_align(a3, 1).expect("capacity overflow");
            let p = alloc(layout);
            if p.is_null() {
                handle_alloc_error(layout);
            }
            core::ptr::copy_nonoverlapping(a2, p, a3);
            p
        } else {
            1_usize as *mut u8
        };
        let old_cap = *(a1.add(1448) as *const u64) as usize;
        if old_cap != 0 {
            let old_layout = Layout::from_size_align(old_cap, 1).expect("invalid old layout");
            dealloc(cur_ptr, old_layout);
        }
        *(a1.add(1448) as *mut u64) = a3 as u64;
        *(a1.add(1456) as *mut u64) = new_ptr as usize as u64;
        *(a1.add(1464) as *mut u64) = a3 as u64;
        *(a1.add(1520) as *mut u64) = a3 as u64;
        *(a1.add(1528) as *mut u64) = a3 as u64;
    }
}

// evidence=native-neighbor | addr=0x10c4da0 | size=112B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c4da0() {
    todo!()
}

// Shared undo/redo stack transfer matching sub_10c4e10 and sub_10c4f90.
unsafe fn transfer_history_entry(a1: *mut u8, pop_off: usize, push_off: usize) -> u8 {
    use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
    let pop_len = *(a1.add(pop_off + 16) as *const u64) as usize;
    if pop_len == 0 {
        return 0;
    }
    let new_pop_len = pop_len - 1;
    *(a1.add(pop_off + 16) as *mut u64) = new_pop_len as u64;
    let pop_ptr = *(a1.add(pop_off + 8) as *const u64) as usize as *const u64;
    let entry = pop_ptr.add(new_pop_len * 4);
    let saved_cap = *entry;
    let saved_ptr = *entry.add(1);
    let saved_len = *entry.add(2);
    let saved_cursor = *entry.add(3);

    let cur_len = *(a1.add(1464) as *const u64) as usize;
    let cur_cursor = *(a1.add(1520) as *const u64);
    let clone_ptr = if cur_len == 0 {
        1_usize as *mut u8
    } else {
        let src = *(a1.add(1456) as *const u64) as usize as *const u8;
        let layout = Layout::from_size_align(cur_len, 1).expect("capacity overflow");
        let dst = alloc(layout);
        if dst.is_null() {
            handle_alloc_error(layout);
        }
        core::ptr::copy_nonoverlapping(src, dst, cur_len);
        dst
    };

    let push_vec = a1.add(push_off) as *mut u64;
    let push_len = *push_vec.add(2) as usize;
    if push_len == *push_vec as usize {
        grow_input_vec(push_vec, push_len, 1, 8, 32);
    }
    let push_buf = *push_vec.add(1) as usize as *mut u64;
    let slot = push_buf.add(push_len * 4);
    *slot = cur_len as u64;
    *slot.add(1) = clone_ptr as usize as u64;
    *slot.add(2) = cur_len as u64;
    *slot.add(3) = cur_cursor;
    *push_vec.add(2) = (push_len + 1) as u64;

    let old_cap = *(a1.add(1448) as *const u64) as usize;
    if old_cap != 0 {
        let old_ptr = *(a1.add(1456) as *const u64) as usize as *mut u8;
        let old_layout = Layout::from_size_align(old_cap, 1).expect("invalid old layout");
        dealloc(old_ptr, old_layout);
    }
    *(a1.add(1448) as *mut u64) = saved_cap;
    *(a1.add(1456) as *mut u64) = saved_ptr;
    *(a1.add(1464) as *mut u64) = saved_len;
    let clamped = if saved_len < saved_cursor { saved_len } else { saved_cursor };
    *(a1.add(1520) as *mut u64) = clamped;
    *(a1.add(1528) as *mut u64) = clamped;
    2
}

// evidence=ida-hexrays | addr=0x10c4e10 | size=370B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c4e10(a1: *mut u8) -> u8 {
    transfer_history_entry(a1, 1496, 1472)
}

// evidence=ida-hexrays | addr=0x10c4f90 | size=370B | source=crates/kr-ui/src/input.rs:?
pub unsafe fn sub_10c4f90(a1: *mut u8) -> u8 {
    transfer_history_entry(a1, 1472, 1496)
}

// evidence=native-neighbor | addr=0x10c5950 | size=129B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c5950() {
    todo!()
}

// evidence=native-neighbor | addr=0x10c59e0 | size=110B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c59e0() {
    todo!()
}

// evidence=native-neighbor | addr=0x10c5b50 | size=103B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c5b50() {
    todo!()
}

// evidence=native-neighbor | addr=0x10c7530 | size=3535B | source=crates/kr-ui/src/input.rs:? | panic_locs=0
pub fn sub_10c7530() {
    todo!()
}

#[cfg(test)]
mod input_lifted_tests {
    use super::*;

    #[test]
    fn test_10c4970_multiline_and_password_offsets() {
        let mut words = [0_u64; 200];
        let state = words.as_mut_ptr() as *mut u8;
        let text = b"hello world 0123456789\nsecond line\nthird";
        unsafe {
            *(state.add(1432) as *mut *const u8) = text.as_ptr();
            *(state.add(1440) as *mut u64) = text.len() as u64;
            *(state.add(1456) as *mut *const u8) = text.as_ptr();
            *(state.add(1464) as *mut u64) = text.len() as u64;
            *(state.add(40) as *mut i32) = 2; // no preedit offset
            *state.add(1561) = 0; // not password masked

            // Line 0, col 5 -> 5
            assert_eq!(sub_10c4970(state, 0, 5), 5);
            // Line 1, col 3 -> 23 + 3 = 26
            assert_eq!(sub_10c4970(state, 1, 3), 26);
            // Line 2, col 99 (clamped to line len 5) -> 23 + 12 + 5 = 40
            assert_eq!(sub_10c4970(state, 2, 99), 40);
            // Line 5 (past EOF) -> returns total len (40)
            assert_eq!(sub_10c4970(state, 5, 0), text.len() as u64);

            // Password mask mode: each character shown as 3-byte bullet; col 6 -> 2 chars -> 2 bytes
            *state.add(1561) = 1;
            assert_eq!(sub_10c4970(state, 0, 6), 2);
        }
    }

    #[test]
    fn test_10c48a0_and_10c4010_selection_and_eol() {
        extern "C" {
            fn free(ptr: *mut core::ffi::c_void);
        }
        let mut words = [0_u64; 200];
        let text = b"hello world 0123456789\nsecond line";
        words[182] = text.as_ptr() as usize as u64;
        words[183] = text.len() as u64;
        words[190] = 6;
        words[191] = 11;
        let mut out = [0_i64; 3];
        sub_10c48a0(out.as_mut_ptr() as usize as i64, words.as_ptr() as usize as i64);
        assert_eq!(out[0], 5);
        assert_eq!(out[2], 5);
        unsafe {
            let slice = core::slice::from_raw_parts(out[1] as usize as *const u8, 5);
            assert_eq!(slice, b"world");
            free(out[1] as usize as *mut core::ffi::c_void);
        }
        // Empty selection does not allocate.
        words[191] = 6;
        sub_10c48a0(out.as_mut_ptr() as usize as i64, words.as_ptr() as usize as i64);
        assert_eq!(out, [0, 1, 0]);

        // End of line from index 6 finds '\n' at index 22.
        assert_eq!(sub_10c4010(words.as_ptr() as usize as i64), 22);
        // End of line from index 23 (no trailing newline) returns len 34.
        words[190] = 23;
        assert_eq!(sub_10c4010(words.as_ptr() as usize as i64), text.len() as i64);
    }

    #[test]
    fn test_10c38a0_replaces_newlines_with_spaces() {
        use std::alloc::{dealloc, Layout};
        let input = "hi\nthere\r\n\u{00e9}!\n";
        let mut out = [0_u64; 3];
        unsafe {
            sub_10c38a0(out.as_mut_ptr(), input.as_ptr(), input.len());
            let slice = core::slice::from_raw_parts(out[1] as usize as *const u8, out[2] as usize);
            assert_eq!(slice, "hi there  \u{00e9}! ".as_bytes());
            dealloc(out[1] as usize as *mut u8, Layout::from_size_align(out[0] as usize, 1).unwrap());
        }
    }

    #[test]
    fn test_10c3cb0_truncates_by_codepoints() {
        use std::alloc::{dealloc, Layout};
        let input = "a\u{00e9}\u{4e2d}\u{1f600}z";
        let desc = [
            input.as_ptr() as usize as u64,
            (input.as_ptr() as usize + input.len()) as u64,
            3_u64,
        ];
        let mut out = [0_u64; 3];
        unsafe {
            sub_10c3cb0(out.as_mut_ptr(), desc.as_ptr());
            let slice = core::slice::from_raw_parts(out[1] as usize as *const u8, out[2] as usize);
            assert_eq!(slice, "a\u{00e9}\u{4e2d}".as_bytes());
            dealloc(out[1] as usize as *mut u8, Layout::from_size_align(out[0] as usize, 1).unwrap());
        }
    }

    #[test]
    fn test_10c4cd0_10c4e10_10c4f90_set_undo_redo() {
        use std::alloc::{dealloc, Layout};
        let mut buf = vec![0_u8; 1600];
        let base = buf.as_mut_ptr();
        unsafe {
            // Undo/redo on empty stacks return 0.
            assert_eq!(sub_10c4f90(base), 0);
            assert_eq!(sub_10c4e10(base), 0);

            // Set initial text "abc".
            sub_10c4cd0(base, b"abc".as_ptr(), 3);
            assert_eq!(*(base.add(1464) as *const u64), 3);
            assert_eq!(*(base.add(1520) as *const u64), 3);

            // Seed undo stack with "abcdef" (cursor=99 -> clamped to 6).
            let mut undo = [0_u64; 3];
            grow_input_vec(undo.as_mut_ptr(), 0, 1, 8, 32);
            let old_layout = Layout::from_size_align(6, 1).unwrap();
            let old_ptr = std::alloc::alloc(old_layout);
            core::ptr::copy_nonoverlapping(b"abcdef".as_ptr(), old_ptr, 6);
            let slot = undo[1] as usize as *mut u64;
            *slot = 6;
            *slot.add(1) = old_ptr as usize as u64;
            *slot.add(2) = 6;
            *slot.add(3) = 99;
            undo[2] = 1;
            core::ptr::copy_nonoverlapping(undo.as_ptr() as *const u8, base.add(1472), 24);

            // Undo swaps in "abcdef" and clamps cursor to 6; pushes "abc" to redo.
            assert_eq!(sub_10c4f90(base), 2);
            let cur_ptr = *(base.add(1456) as *const u64) as usize as *const u8;
            let cur_len = *(base.add(1464) as *const u64) as usize;
            assert_eq!(core::slice::from_raw_parts(cur_ptr, cur_len), b"abcdef");
            assert_eq!(*(base.add(1520) as *const u64), 6);
            assert_eq!(*(base.add(1512) as *const u64), 1);

            // Redo restores "abc" with cursor 3.
            assert_eq!(sub_10c4e10(base), 2);
            let cur_ptr2 = *(base.add(1456) as *const u64) as usize as *const u8;
            let cur_len2 = *(base.add(1464) as *const u64) as usize;
            assert_eq!(core::slice::from_raw_parts(cur_ptr2, cur_len2), b"abc");
            assert_eq!(*(base.add(1520) as *const u64), 3);

            // Cleanup allocations.
            let c_cap = *(base.add(1448) as *const u64) as usize;
            if c_cap != 0 {
                dealloc(*(base.add(1456) as *const u64) as usize as *mut u8, Layout::from_size_align(c_cap, 1).unwrap());
            }
            for off in [1472_usize, 1496_usize] {
                let cap = *(base.add(off) as *const u64) as usize;
                let ptr = *(base.add(off + 8) as *const u64) as usize as *mut u64;
                let len = *(base.add(off + 16) as *const u64) as usize;
                for i in 0..len {
                    let e = ptr.add(i * 4);
                    let e_cap = *e as usize;
                    if e_cap != 0 {
                        dealloc(*e.add(1) as usize as *mut u8, Layout::from_size_align(e_cap, 1).unwrap());
                    }
                }
                if cap != 0 {
                    dealloc(ptr as *mut u8, Layout::from_size_align(cap * 32, 8).unwrap());
                }
            }
        }
    }
}
