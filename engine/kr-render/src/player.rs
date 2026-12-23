// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/player.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=465 | chunks=12
#[allow(dead_code)]
struct LocalsC2EF90 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    mem5: Vec<u8>,
    mem6: i64,
    mem7: Vec<u8>,
    n: i32,
    n2: i64,
    result: i64,
    result2: i64,
    size: i32,
    size2: i32,
    size3: i32,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i128,
    v104: i32,
    v105: i128,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i128,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u64,
    v137: i8,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: u64,
    v142: i64,
    v143: i64,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: u16,
    v159: i64,
    v16: i64,
    v160: u64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: u64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: i128,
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
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: u16,
    v206: i64,
    v207: i64,
    v208: i128,
    v209: i64,
    v21: i64,
    v210: i32,
    v211: i64,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i128,
    v218: i32,
    v22: i64,
    v220: i128,
    v221: u32,
    v222: i64,
    v223: i128,
    v224: i128,
    v225: i64,
    v226: i128,
    v227: i64,
    v228: i128,
    v229: i128,
    v23: i64,
    v230: i128,
    v231: i8,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i32,
    v236: i64,
    v237: i128,
    v238: i128,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i128,
    v243: i64,
    v244: i128,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i64,
    v257: i128,
    v258: i64,
    v259: i128,
    v26: i64,
    v260: i32,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i64,
    v265: i64,
    v266: i128,
    v267: i128,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: u64,
    v271: i128,
    v272: i128,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i128,
    v277: i128,
    v278: i32,
    v279: i128,
    v28: i64,
    v280: i128,
    v281: i128,
    v282: i128,
    v283: i128,
    v284: i128,
    v285: i128,
    v286: i128,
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
    v39: u64,
    v4: i64,
    v40: i64,
    v41: i128,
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
    v7: i64,
    v70: i64,
    v71: i128,
    v72: i128,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: i128,
    v85: i64,
    v86: i128,
    v87: i32,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i64,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part0(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.a5;
            l.v4 = l.a4;
            l.v5 = 0_i64;
            return Some(if (l.v5 == -1_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(39);
        }
        2 => {
            return Some(17);
        }
        3 => {
            l.v10 = 0_i64;
            return Some(if (l.v10 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(39);
        }
        5 => {
            return Some(16);
        }
        6 => {
            l.size = (l.v10 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v6 = l.a5;
            l.v8 = l.v10;
            return Some(if l.mem.is_empty() { 7 } else { 9 });
        }
        7 => {
            return Some(47);
        }
        8 => {
            return Some(15);
        }
        9 => {
            // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(a7 + 80), size);
            l.v9 = (l.mem.len() as i64);
            l.v7 = l.v10;
            return Some(if (l.v10 != -1_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(49);
        }
        11 => {
            return Some(14);
        }
        12 => {
            return Some(39);
        }
        13 => {
            return Some(14);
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
            return Some(18);
        }
        18 => {
            l.v12 = (l.v11 as u64);
            l.v14 = 0_i64;
            l.v15 = l.v14;
            l.v16 = (l.v13 as i64);
            l.v18 = l.v17;
            return Some(if (l.v14 >= (l.v13 as i64)) { 19 } else { 21 });
        }
        19 => {
            return Some(218);
        }
        20 => {
            return Some(38);
        }
        21 => {
            l.v36 = 0_i64;
            l.v4 = l.v36;
            l.v37 = (l.v36.wrapping_add(l.v34));
            l.v21 = l.v17;
            return Some(if (0_i64 == -1_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(224);
        }
        23 => {
            return Some(37);
        }
        24 => {
            l.v38 = 0_i64;
            l.v39 = (0_i64 as u64);
            l.v26 = l.v38;
            l.v19 = l.v32;
            l.v20 = l.v36;
            l.v27 = (l.v39 as i64);
            return Some(if ((l.v39 as i64) > l.v38) { 25 } else { 34 });
        }
        25 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v40 = 0_i64;
            l.v4 = 0_i64;
            return Some(if (l.v31 != 0_i64) { 26 } else { 27 });
        }
        26 => {
            l.v41 = (0_i64 as i128);
            return Some(28);
        }
        27 => {
            l.v41 = (0_i64 as i128);
            return Some(28);
        }
        28 => {
            // *(int32_t *)(v40 + 328 + v4) = (int32_t)__asm_movss_94(v41);
            // __asm_movq(*(int64_t *)(v40 + 332 + v4), __asm_movd(0x40866666));
            // *(char *)(v40 + 412 + v4) = 1;
            // function_bb8970(&v30);
            l.v42 = 0_i64;
            l.v43 = 0_i64;
            l.v24 = l.v17;
            l.v28 = l.v43;
            l.v22 = l.v42;
            l.v25 = l.v17;
            l.v29 = l.v43;
            l.v23 = l.v42;
            return Some(if (l.v43 > l.v17) { 29 } else { 31 });
        }
        29 => {
            return Some(329);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(339);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(36);
        }
        34 => {
            return Some(136);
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
            return Some(39);
        }
        39 => {
            l.mem2 = vec![0u8; (7_i64 as usize).min(65536)];
            l.v44 = l.a5;
            l.v45 = 7_i64;
            return Some(if l.mem2.is_empty() { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part1(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(45);
        }
        41 => {
            return Some(44);
        }
        42 => {
            l.v46 = (l.mem2.len() as i64);
            // *(int32_t *)(v46 + 3) = 0x746c7561;
            // *(int32_t *)mem2 = 0x61666564;
            l.v9 = l.v46;
            l.v7 = 7_i64;
            return Some(49);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            panic!("allocation failed");
            l.v6 = l.v44;
            l.v8 = l.v45;
            return Some(47);
        }
        46 => {
            return Some(47);
        }
        47 => {
            panic!("allocation failed");
            l.v26 = 1_i64;
            l.v19 = l.v6;
            l.v20 = l.v4;
            l.v27 = l.v8;
            return Some(136);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v31 = 0_i64;
            l.v151 = l.v7;
            // field: Material::wave ([f32; 4] @ +112)
            l.v218 = (0_i64 as i32);
            // unsigned char v219 = llvm_ctpop_i8((char)v218);
            return Some(if ((l.v218 as i64) != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(138);
        }
        51 => {
            return Some(135);
        }
        52 => {
            l.v223 = (0_i64 as i128);
            l.v224 = (0_i64 as i128);
            // __asm_ucomiss(v223, v224);
            l.v213 = ((l.v224 as i64) as i128);
            return Some(if ((l.v218 as i64) == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(138);
        }
        54 => {
            return Some(134);
        }
        55 => {
            l.v225 = 0_i64;
            l.v226 = (0_i64 as i128);
            // function_c304f0(v225, a4);
            l.v227 = 0_i64;
            // function_c304f0(v227, a5);
            l.v210 = (0_i64 as i32);
            // function_1fa2470(__asm_movaps(v226));
            l.v228 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v230 = (0_i64 as i128);
            // __asm_ucomiss(v230, v229);
            l.v191 = 0_i64;
            l.v30 = l.v191;
            // function_30d440(&v196, &g162, &v30, v4);
            l.v231 = (0_i64 as i8);
            l.v4 = 0_i64;
            l.v232 = 0_i64;
            l.v233 = l.v232;
            l.v234 = 0_i64;
            l.v235 = (0_i64 as i32);
            l.v236 = 1_i64;
            l.v237 = ((l.v230 as i64) as i128);
            l.v238 = ((l.v228 as i64) as i128);
            l.v239 = l.v232;
            return Some(if (0_i64 != 0_i64) { 56 } else { 59 });
        }
        56 => {
            l.v242 = (0_i64 as i128);
            l.v243 = 0_i64;
            l.v241 = 0_i64;
            // function_1fa2470(v242);
            l.v238 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            // __asm_ucomiss(v237, v244);
            // __asm_ucomiss(__asm_subss(__asm_movaps(v238), v242), __asm_xorps(v242, v242));
            l.v67 = 0_i64;
            // function_30d440(&v30, &g162, &v67, v4);
            l.v210 = (0_i64 as i32);
            // function_30d440(&v67, &g139, (int64_t *)&v210, v4);
            return Some(if (l.v30 != 0_i64) { 57 } else { 58 });
        }
        57 => {
            // free((int64_t *)0x35c1d0);
            return Some(58);
        }
        58 => {
            l.v245 = (0_i64 as i128);
            l.v234 = l.v4;
            l.v235 = (0_i64 as i32);
            l.v240 = 3523024_i64;
            l.v236 = -32_i64;
            l.v239 = l.v191;
            return Some(59);
        }
        59 => {
            l.v246 = ((l.v237 as i64) as i128);
            l.v210 = ((l.v235 as i64) as i32);
            // function_c306d0(&v67, a7, v239, v234);
            l.v30 = 0_i64;
            // function_30d440(&v66, &g142, &v30, 0x306ce0);
            return Some(if (l.v67 != 0_i64) { 60 } else { 61 });
        }
        60 => {
            // free((int64_t *)v240);
            return Some(61);
        }
        61 => {
            return Some(if ((l.v210 as i64) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            // free(v236);
            return Some(63);
        }
        63 => {
            return Some(if (l.v196 != 0_i64) { 64 } else { 65 });
        }
        64 => {
            // free((int64_t *)n2);
            return Some(65);
        }
        65 => {
            return Some(if (l.v187 != 0_i64) { 66 } else { 67 });
        }
        66 => {
            // free((int64_t *)n2);
            return Some(67);
        }
        67 => {
            return Some(if (l.v114 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            // free((int64_t *)n2);
            return Some(69);
        }
        69 => {
            l.data3 = l.n2;
            l.v70 = 0_i64;
            l.v247 = ((l.v238 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 70 } else { 120 });
        }
        70 => {
            l.v248 = 0_i64;
            l.v249 = 0_i64;
            l.v250 = 0_i64;
            l.v251 = 0_i64;
            l.v252 = 0_i64;
            l.v253 = (0_i64 as i128);
            l.v254 = (0_i64 as i128);
            l.v255 = (0_i64 as i128);
            l.v256 = 0_i64;
            l.v257 = ((l.v255 as i64) as i128);
            l.v258 = 0_i64;
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i32);
            l.v261 = ((l.v254 as i64) as i128);
            l.v262 = ((l.v257 as i64) as i128);
            l.v263 = ((l.v259 as i64) as i128);
            return Some(if ((l.v260 as i64) != 0_i64) { 71 } else { 93 });
        }
        71 => {
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v265 = (l.v260 as i64);
            l.v276 = ((l.v257 as i64) as i128);
            l.v268 = 0_i64;
            return Some(if (l.n2 == 0_i64) { 72 } else { 80 });
        }
        72 => {
            l.data4 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 73 } else { 79 });
        }
        73 => {
            l.v273 = (l.v268.wrapping_sub(8_i64));
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            // *v274 = v275;
            l.v57 = l.data4;
            l.v58 = l.v265;
            return Some(if (l.v275 < 1_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(220);
        }
        75 => {
            return Some(78);
        }
        76 => {
            l.v77 = l.v240;
            l.v72 = ((l.v276 as i64) as i128);
            l.v106 = 0_i64;
            return Some(242);
        }
        77 => {
            return Some(78);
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

// split-helper 3/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part2(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v269 = (l.v265.wrapping_add(4294967295_i64));
            l.v270 = (0_i64 as u64);
            l.v271 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v264 = 0_i64;
            l.v261 = ((l.v271 as i64) as i128);
            l.v262 = ((l.v272 as i64) as i128);
            l.v263 = (0_i64 as i128);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v270 as i64) != 0_i64) { 82 } else { 92 });
        }
        82 => {
            l.v276 = ((l.v272 as i64) as i128);
            l.v268 = 0_i64;
            return Some(if (l.n2 == 0_i64) { 83 } else { 91 });
        }
        83 => {
            return Some(if (0_i64 == 0_i64) { 84 } else { 90 });
        }
        84 => {
            l.v273 = (l.v268.wrapping_sub(8_i64));
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            // *v274 = v275;
            return Some(if (l.v275 < 1_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(220);
        }
        86 => {
            return Some(89);
        }
        87 => {
            l.v77 = l.v240;
            l.v72 = ((l.v276 as i64) as i128);
            l.v106 = 0_i64;
            return Some(242);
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
            l.v269 = (l.v264.wrapping_add(4294967295_i64));
            l.v270 = (0_i64 as u64);
            l.v271 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v264 = 0_i64;
            l.v261 = ((l.v271 as i64) as i128);
            l.v262 = ((l.v272 as i64) as i128);
            l.v263 = (0_i64 as i128);
            return Some(81);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v255 = ((l.v262 as i64) as i128);
            l.v277 = (0_i64 as i128);
            l.v278 = (0_i64 as i32);
            l.v247 = ((l.v277 as i64) as i128);
            return Some(94);
        }
        94 => {
            return Some(if ((l.v278 as i64) == 0_i64) { 95 } else { 119 });
        }
        95 => {
            // v256 += 16;
            l.v257 = ((l.v255 as i64) as i128);
            l.v279 = ((l.v261 as i64) as i128);
            l.v258 = 0_i64;
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i32);
            l.v261 = ((l.v279 as i64) as i128);
            l.v262 = ((l.v257 as i64) as i128);
            l.v263 = ((l.v259 as i64) as i128);
            return Some(if ((l.v260 as i64) != 0_i64) { 96 } else { 118 });
        }
        96 => {
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v265 = (l.v260 as i64);
            l.v276 = ((l.v257 as i64) as i128);
            l.v268 = 0_i64;
            return Some(if (l.n2 == 0_i64) { 97 } else { 105 });
        }
        97 => {
            l.data4 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 98 } else { 104 });
        }
        98 => {
            l.v273 = (l.v268.wrapping_sub(8_i64));
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            // *v274 = v275;
            l.v57 = l.data4;
            l.v58 = l.v265;
            return Some(if (l.v275 < 1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(220);
        }
        100 => {
            return Some(103);
        }
        101 => {
            l.v77 = l.v240;
            l.v72 = ((l.v276 as i64) as i128);
            l.v106 = 0_i64;
            return Some(242);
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
            l.v269 = (l.v265.wrapping_add(4294967295_i64));
            l.v270 = (0_i64 as u64);
            l.v271 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v264 = 0_i64;
            l.v261 = ((l.v271 as i64) as i128);
            l.v262 = ((l.v272 as i64) as i128);
            l.v263 = (0_i64 as i128);
            return Some(106);
        }
        106 => {
            return Some(if ((l.v270 as i64) != 0_i64) { 107 } else { 117 });
        }
        107 => {
            l.v265 = l.v264;
            l.v276 = ((l.v272 as i64) as i128);
            l.v268 = 0_i64;
            return Some(if (l.n2 == 0_i64) { 108 } else { 116 });
        }
        108 => {
            l.data4 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 109 } else { 115 });
        }
        109 => {
            l.v273 = (l.v268.wrapping_sub(8_i64));
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            // *v274 = v275;
            l.v57 = l.data4;
            l.v58 = l.v265;
            return Some(if (l.v275 < 1_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(220);
        }
        111 => {
            return Some(114);
        }
        112 => {
            l.v77 = l.v240;
            l.v72 = ((l.v276 as i64) as i128);
            l.v106 = 0_i64;
            return Some(242);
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
            l.v269 = (l.v265.wrapping_add(4294967295_i64));
            l.v270 = (0_i64 as u64);
            l.v271 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v264 = 0_i64;
            l.v261 = ((l.v271 as i64) as i128);
            l.v262 = ((l.v272 as i64) as i128);
            l.v263 = (0_i64 as i128);
            return Some(106);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v255 = ((l.v262 as i64) as i128);
            l.v277 = (0_i64 as i128);
            l.v278 = (0_i64 as i32);
            l.v247 = ((l.v277 as i64) as i128);
            return Some(94);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part3(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v280 = ((l.v247 as i64) as i128);
            l.v241 = 0_i64;
            // __asm_movss_94(__asm_movss(*(int32_t *)(a6 + 124)));
            l.v30 = 0_i64;
            l.v67 = 0_i64;
            // __asm_movss(0x40066666);
            l.v281 = (0_i64 as i128);
            l.v282 = (0_i64 as i128);
            // __asm_movaps(v281);
            // function_c2c9a0(v225, a2, v281);
            // __asm_movups_95((int128_t)n2, __asm_movaps(g116));
            l.v30 = 0_i64;
            l.v67 = 0_i64;
            // __asm_movss(0x3f62d970);
            // __asm_movss(0x3f73818c);
            l.v283 = (0_i64 as i128);
            // function_c2c9a0(v227, a2, __asm_movss(0x3fa66666));
            // __asm_movups_95((int128_t)n2, __asm_movaps(g117));
            l.v30 = 0_i64;
            // __asm_movsd_101(__asm_movsd(0x3f0000003f4ccccd));
            // __asm_movups_95(0x306ce0, __asm_movups(*(int128_t *)&v3));
            l.v3 = 0_i64;
            l.v4 = 2_i64;
            // __asm_xorps(v283, v283);
            l.v284 = (0_i64 as i128);
            // __asm_movd(0x40066666);
            l.v117 = (0_i64 as i128);
            // function_c2c9a0((int64_t)&v196, a2, v284);
            l.v285 = (0_i64 as i128);
            // __asm_movdqu_102(v285);
            l.v286 = (0_i64 as i128);
            // __asm_movdqu_102(v286);
            // __asm_movdqa_99(v286);
            // __asm_movdqu_102(v286);
            // __asm_movdqa_99(v286);
            // field: Material::emissive ([f32; 4] @ +16) | function_bb9040(&v30, v114 + 16);
            // function_c28b80(&v67, &v114);
            // function_bb9350(n2, n2, &v67);
            // memcpy: memcpy(&v67, &v30, 368);
            l.v233 = 0_i64;
            // function_c1f090(&v30, (int64_t *)&v233, 2);
            // function_c1f420(&v67);
            // function_c1f420((int64_t *)&v210);
            // memcpy: memcpy((int64_t *)&v210, &v30, 368);
            // field: Material::emissive ([f32; 4] @ +16) | function_bb9040(&v30, v187 + 16);
            // function_c28b80(&v67, &v187);
            // function_bb9350(n2, n2, &v67);
            // memcpy: memcpy(&v67, &v30, 368);
            l.v233 = 0_i64;
            // function_c1f090(&v30, (int64_t *)&v233, 2);
            // function_c1f420(&v67);
            // function_c1f420((int64_t *)&v210);
            // memcpy: memcpy((int64_t *)&v210, &v30, 368);
            // field: Material::emissive ([f32; 4] @ +16) | function_bb9040(&v30, v196 + 16);
            // function_c28b80(&v67, &v196);
            // function_bb9350(n2, n2, &v67);
            // memcpy: memcpy(&v67, &v30, 368);
            l.v233 = 0_i64;
            // function_c1f090(&v30, (int64_t *)&v233, 2);
            // function_c1f420(&v67);
            // function_c1f420((int64_t *)&v210);
            // memcpy: memcpy((int64_t *)&v210, &v30, 368);
            l.mem6 = 0_i64;
            l.v56 = l.v191;
            return Some(if (l.mem6 == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(177);
        }
        122 => {
            return Some(133);
        }
        123 => {
            l.v118 = l.mem6;
            // *mem6 = 1;
            // *(int64_t *)(v118 + 8) = 1;
            // memcpy: memcpy((int64_t *)(v118 + 16), (int64_t *)&v210, 368);
            return Some(if (l.n2 == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(196);
        }
        125 => {
            return Some(132);
        }
        126 => {
            l.size3 = (l.n2 as i32);
            l.mem7 = vec![0u8; ((l.size3 as i64) as usize).min(65536)];
            return Some(if l.mem7.is_empty() { 127 } else { 129 });
        }
        127 => {
            l.v6 = l.v3;
            return Some(47);
        }
        128 => {
            return Some(131);
        }
        129 => {
            // memcpy: memcpy(mem7, data3, size3);
            return Some(196);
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
            return Some(136);
        }
        136 => {
            panic!("index out of bounds");
            l.v47 = l.v26;
            l.v48 = l.v19;
            l.v49 = l.v27;
            return Some(155);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v212 = ((l.v213 as i64) as i128);
            l.v214 = (0_i64 as i128);
            // __asm_ucomiss(v214, __asm_xorps(v212, v212));
            l.v215 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 139 } else { 140 });
        }
        139 => {
            l.v217 = ((l.v215 as i64) as i128);
            l.v216 = (0_i64 as i128);
            return Some(141);
        }
        140 => {
            l.v217 = (0_i64 as i128);
            l.v216 = (0_i64 as i128);
            return Some(141);
        }
        141 => {
            l.v67 = 0_i64;
            // __asm_movss_94(v217);
            l.v220 = (0_i64 as i128);
            // __asm_movups_95(v1, __asm_movups(v220));
            // __asm_movss_94(v216);
            l.v221 = (0_i64 as u32);
            l.v4 = (l.v221 as i64);
            l.v210 = ((l.v221 as i64) as i32);
            // __asm_movd_100(__asm_movd(*(int32_t *)(a6 + 124)));
            // function_bb40a0(&v30, a7);
            return Some(if (0_i64 == -1_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(157);
        }
        143 => {
            return Some(154);
        }
        144 => {
            l.v222 = 0_i64;
            return Some(if (l.v222 == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(157);
        }
        146 => {
            return Some(153);
        }
        147 => {
            l.size2 = (l.v222 as i32);
            l.mem5 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v6 = (l.v220 as i64);
            l.v8 = l.v222;
            return Some(if l.mem5.is_empty() { 148 } else { 150 });
        }
        148 => {
            return Some(47);
        }
        149 => {
            return Some(152);
        }
        150 => {
            // memcpy: memcpy(mem5, (int64_t *)*(int64_t *)(a7 + 80), size2);
            return Some(157);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            panic!("index out of bounds");
            l.v50 = l.v48;
            l.v51 = l.v4;
            l.v52 = l.v47;
            l.v53 = l.v49;
            return Some(175);
        }
        156 => {
            return Some(157);
        }
        157 => {
            // __asm_movd(0x40866666);
            l.v208 = (0_i64 as i128);
            // __asm_movss(-0x41000000);
            l.v209 = 0_i64;
            l.v4 = l.v209;
            l.v32 = 0_i64;
            l.v3 = l.v32;
            // __asm_movdqa(v208);
            // function_c2c6c0(a1, a2, (int64_t)&v67, v209, v32);
            l.v205 = (0_i64 as u16);
            l.v17 = (l.v205 as i64);
            l.v33 = 0_i64;
            l.v34 = 0_i64;
            l.v35 = 0_i64;
            l.v13 = (0_i64 as u64);
            return Some(if ((l.v13 as i64) > l.v17) { 158 } else { 168 });
        }
        158 => {
            l.v211 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(179);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part4(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(167);
        }
        161 => {
            l.v4 = l.v17;
            l.v11 = l.v17;
            return Some(if (0_i64 != (l.v205 as i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(179);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(18);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(174);
        }
        168 => {
            return Some(if ((l.v13 as i64) == 0_i64) { 169 } else { 171 });
        }
        169 => {
            l.v4 = -1_i64;
            l.v11 = -1_i64;
            return Some(18);
        }
        170 => {
            return Some(173);
        }
        171 => {
            return Some(179);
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
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        176 => {
            return Some(177);
        }
        177 => {
            panic!("allocation failed");
            l.v54 = l.v4;
            l.v55 = l.v56;
            return Some(194);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v4 = 0_i64;
            l.v202 = 0_i64;
            l.v203 = 0_i64;
            l.v204 = (l.v202.wrapping_add(l.v34));
            return Some(if (0_i64 != -1_i64) { 180 } else { 184 });
        }
        180 => {
            l.v11 = l.v203;
            return Some(if (0_i64 == (l.v205 as i64)) { 181 } else { 183 });
        }
        181 => {
            return Some(18);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v206 = (l.v203.wrapping_add(1_i64));
            l.v4 = l.v206;
            l.v207 = (l.v202.wrapping_add(296_i64));
            l.v202 = l.v207;
            return Some(185);
        }
        185 => {
            return Some(if (0_i64 != l.v207) { 186 } else { 192 });
        }
        186 => {
            l.v203 = l.v206;
            l.v204 = (l.v202.wrapping_add(l.v34));
            return Some(if (0_i64 != -1_i64) { 187 } else { 191 });
        }
        187 => {
            l.v11 = l.v203;
            return Some(if (0_i64 == (l.v205 as i64)) { 188 } else { 190 });
        }
        188 => {
            return Some(18);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v206 = (l.v203.wrapping_add(1_i64));
            l.v4 = l.v206;
            l.v207 = (l.v202.wrapping_add(296_i64));
            l.v202 = l.v207;
            return Some(185);
        }
        192 => {
            l.v4 = -1_i64;
            l.v11 = -1_i64;
            return Some(18);
        }
        193 => {
            return Some(194);
        }
        194 => {
            panic!("runtime panic");
            l.v15 = 0_i64;
            l.v16 = 5_i64;
            l.v18 = l.v55;
            return Some(218);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v190 = 0_i64;
            // *mem6 = v190;
            l.v57 = l.v191;
            return Some(if (l.v190 < 1_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(220);
        }
        198 => {
            return Some(217);
        }
        199 => {
            l.v115 = 0_i64;
            l.v192 = 0_i64;
            return Some(if (l.v192 != 0_i64) { 200 } else { 203 });
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part5(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v193 = l.v192;
            l.v194 = 0_i64;
            // *v193 = v194;
            return Some(if (l.v194 == 0_i64) { 201 } else { 202 });
        }
        201 => {
            // function_98dec0(v192, v115);
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v116 = 0_i64;
            l.v195 = l.v196;
            l.v197 = 0_i64;
            // *v195 = v197;
            return Some(if (l.v197 == 0_i64) { 204 } else { 210 });
        }
        204 => {
            // function_98dec0(v196, v115);
            l.v198 = l.v187;
            l.v199 = 0_i64;
            // *v198 = v199;
            return Some(if (l.v199 != 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(228);
        }
        206 => {
            return Some(209);
        }
        207 => {
            return Some(234);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(216);
        }
        210 => {
            l.v200 = l.v187;
            l.v201 = 0_i64;
            // *v200 = v201;
            return Some(if (l.v201 == 0_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(234);
        }
        212 => {
            return Some(215);
        }
        213 => {
            return Some(228);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            panic!("index out of bounds");
            l.v57 = l.v16;
            l.v58 = l.v18;
            return Some(220);
        }
        219 => {
            return Some(220);
        }
        220 => {
            panic!("index out of bounds");
            l.v59 = l.v3;
            l.v60 = l.v57;
            l.v61 = l.v58;
            return Some(222);
        }
        221 => {
            return Some(222);
        }
        222 => {
            panic!("index out of bounds");
            l.v62 = l.v61;
            return Some(226);
        }
        223 => {
            return Some(224);
        }
        224 => {
            panic!("runtime panic");
            l.v56 = l.v21;
            return Some(177);
        }
        225 => {
            return Some(226);
        }
        226 => {
            panic!("allocation failed");
            l.v63 = 3_i64;
            l.v64 = l.v62;
            return Some(240);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v185 = l.v114;
            l.v186 = 0_i64;
            // *v185 = v186;
            return Some(if (l.v186 != 0_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(242);
        }
        230 => {
            return Some(233);
        }
        231 => {
            return Some(327);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            // function_98dec0(v187, v115);
            l.v188 = l.v114;
            l.v189 = 0_i64;
            // *v188 = v189;
            l.v77 = l.v116;
            l.v72 = ((l.v117 as i64) as i128);
            l.v106 = l.v118;
            return Some(if (l.v189 == 0_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(327);
        }
        236 => {
            return Some(239);
        }
        237 => {
            return Some(242);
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

// split-helper 7/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part6(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            panic!("index out of bounds");
            l.v44 = l.v3;
            l.v45 = l.v64;
            return Some(45);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v65 = 0_i64;
            l.v30 = l.v65;
            // function_30d440(&v67, &g141, &v30, v4);
            l.v68 = l.v65;
            return Some(if (0_i64 != 0_i64) { 243 } else { 309 });
        }
        243 => {
            l.v71 = ((l.v72 as i64) as i128);
            l.v73 = 0_i64;
            l.v74 = 0_i64;
            l.v75 = (l.n as i64);
            l.v76 = 0_i64;
            l.v78 = 0_i64;
            l.v79 = 0_i64;
            l.v80 = (0_i64 as i128);
            l.data = l.v77;
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = 0_i64;
            l.v84 = ((l.v82 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i32);
            l.v88 = ((l.v81 as i64) as i128);
            l.v89 = ((l.v84 as i64) as i128);
            l.v90 = ((l.v86 as i64) as i128);
            return Some(if ((l.v87 as i64) != 0_i64) { 244 } else { 274 });
        }
        244 => {
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v91 = (l.v87 as i64);
            l.v103 = ((l.v84 as i64) as i128);
            l.v94 = 0_i64;
            l.v4 = l.v94;
            l.v95 = (l.v78.wrapping_sub(l.v94));
            return Some(if (0_i64 == l.v75) { 245 } else { 257 });
        }
        245 => {
            l.data2 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 246 } else { 256 });
        }
        246 => {
            l.v100 = (l.v95.wrapping_sub(8_i64));
            l.v101 = 0_i64;
            l.v102 = 0_i64;
            // *v101 = v102;
            l.v57 = l.data2;
            l.v58 = l.v75;
            return Some(if (l.v102 < 1_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(220);
        }
        248 => {
            return Some(255);
        }
        249 => {
            l.v69 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(459);
        }
        251 => {
            return Some(254);
        }
        252 => {
            // free(data);
            return Some(459);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v96 = (l.v91.wrapping_add(4294967295_i64));
            l.v97 = (0_i64 as u64);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v91 = 0_i64;
            l.v88 = ((l.v98 as i64) as i128);
            l.v89 = ((l.v99 as i64) as i128);
            l.v90 = (0_i64 as i128);
            return Some(258);
        }
        258 => {
            return Some(if ((l.v97 as i64) != 0_i64) { 259 } else { 273 });
        }
        259 => {
            l.v103 = ((l.v99 as i64) as i128);
            l.v94 = 0_i64;
            l.v4 = l.v94;
            l.v95 = (l.v78.wrapping_sub(l.v94));
            return Some(if (0_i64 == l.v75) { 260 } else { 272 });
        }
        260 => {
            l.data2 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 261 } else { 271 });
        }
        261 => {
            l.v100 = (l.v95.wrapping_sub(8_i64));
            l.v101 = 0_i64;
            l.v102 = 0_i64;
            // *v101 = v102;
            l.v57 = l.data2;
            l.v58 = l.v75;
            return Some(if (l.v102 < 1_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(220);
        }
        263 => {
            return Some(270);
        }
        264 => {
            l.v69 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(459);
        }
        266 => {
            return Some(269);
        }
        267 => {
            // free(data);
            return Some(459);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v96 = (l.v91.wrapping_add(4294967295_i64));
            l.v97 = (0_i64 as u64);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v91 = 0_i64;
            l.v88 = ((l.v98 as i64) as i128);
            l.v89 = ((l.v99 as i64) as i128);
            l.v90 = (0_i64 as i128);
            return Some(258);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v82 = ((l.v89 as i64) as i128);
            l.v104 = (0_i64 as i32);
            l.v4 = (l.v104 as i64);
            l.v68 = l.v75;
            return Some(275);
        }
        275 => {
            return Some(if ((l.v104 as i64) == 0_i64) { 276 } else { 308 });
        }
        276 => {
            // v83 += 16;
            l.v84 = ((l.v82 as i64) as i128);
            l.v105 = ((l.v88 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i32);
            l.v88 = ((l.v105 as i64) as i128);
            l.v89 = ((l.v84 as i64) as i128);
            l.v90 = ((l.v86 as i64) as i128);
            return Some(if ((l.v87 as i64) != 0_i64) { 277 } else { 307 });
        }
        277 => {
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v91 = (l.v87 as i64);
            l.v103 = ((l.v84 as i64) as i128);
            l.v94 = 0_i64;
            l.v4 = l.v94;
            l.v95 = (l.v78.wrapping_sub(l.v94));
            return Some(if (0_i64 == l.v75) { 278 } else { 290 });
        }
        278 => {
            l.data2 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 279 } else { 289 });
        }
        279 => {
            l.v100 = (l.v95.wrapping_sub(8_i64));
            l.v101 = 0_i64;
            l.v102 = 0_i64;
            // *v101 = v102;
            l.v57 = l.data2;
            l.v58 = l.v75;
            return Some(if (l.v102 < 1_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part7(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(220);
        }
        281 => {
            return Some(288);
        }
        282 => {
            l.v69 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(459);
        }
        284 => {
            return Some(287);
        }
        285 => {
            // free(data);
            return Some(459);
        }
        286 => {
            return Some(287);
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
            l.v96 = (l.v91.wrapping_add(4294967295_i64));
            l.v97 = (0_i64 as u64);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v91 = 0_i64;
            l.v88 = ((l.v98 as i64) as i128);
            l.v89 = ((l.v99 as i64) as i128);
            l.v90 = (0_i64 as i128);
            return Some(291);
        }
        291 => {
            return Some(if ((l.v97 as i64) != 0_i64) { 292 } else { 306 });
        }
        292 => {
            l.v103 = ((l.v99 as i64) as i128);
            l.v94 = 0_i64;
            l.v4 = l.v94;
            l.v95 = (l.v78.wrapping_sub(l.v94));
            return Some(if (0_i64 == l.v75) { 293 } else { 305 });
        }
        293 => {
            l.data2 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 294 } else { 304 });
        }
        294 => {
            l.v100 = (l.v95.wrapping_sub(8_i64));
            l.v101 = 0_i64;
            l.v102 = 0_i64;
            // *v101 = v102;
            l.v57 = l.data2;
            l.v58 = l.v75;
            return Some(if (l.v102 < 1_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(220);
        }
        296 => {
            return Some(303);
        }
        297 => {
            l.v69 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(459);
        }
        299 => {
            return Some(302);
        }
        300 => {
            // free(data);
            return Some(459);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v96 = (l.v91.wrapping_add(4294967295_i64));
            l.v97 = (0_i64 as u64);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v91 = 0_i64;
            l.v88 = ((l.v98 as i64) as i128);
            l.v89 = ((l.v99 as i64) as i128);
            l.v90 = (0_i64 as i128);
            return Some(291);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v82 = ((l.v89 as i64) as i128);
            l.v104 = (0_i64 as i32);
            l.v4 = (l.v104 as i64);
            l.v68 = l.v75;
            return Some(275);
        }
        308 => {
            return Some(309);
        }
        309 => {
            // field: Material::emissive ([f32; 4] @ +16) | function_c25d20(&v30, v106 + 16);
            l.mem3 = vec![0u8; (384_i64 as usize).min(65536)];
            l.v56 = l.v68;
            return Some(if l.mem3.is_empty() { 310 } else { 312 });
        }
        310 => {
            return Some(177);
        }
        311 => {
            return Some(326);
        }
        312 => {
            l.v109 = (l.mem3.len() as i64);
            // *mem3 = 1;
            // *(int64_t *)(v109 + 8) = 1;
            // memcpy: memcpy((int64_t *)(v109 + 16), &v30, 368);
            l.v110 = 0_i64;
            // *mem3 = v110;
            l.v57 = 0_i64;
            l.v58 = l.v109;
            return Some(if (l.v110 < 1_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(220);
        }
        314 => {
            return Some(325);
        }
        315 => {
            l.v111 = 0_i64;
            return Some(if (l.v111 != 0_i64) { 316 } else { 319 });
        }
        316 => {
            l.v112 = l.v111;
            l.v113 = 0_i64;
            // *v112 = v113;
            return Some(if (l.v113 == 0_i64) { 317 } else { 318 });
        }
        317 => {
            // function_98dec0(v111, (int64_t)&v67);
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v107 = l.v109;
            l.v108 = l.v109;
            return Some(if (l.v66 == 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part8(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(391);
        }
        321 => {
            return Some(324);
        }
        322 => {
            return Some(417);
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
            return Some(327);
        }
        327 => {
            // function_98dec0(v114, v115);
            l.v77 = l.v116;
            l.v72 = ((l.v117 as i64) as i128);
            l.v106 = l.v118;
            return Some(242);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v119 = 0_i64;
            l.v120 = l.v25;
            l.v121 = l.v29;
            l.v122 = l.v23;
            return Some(if (0_i64 == -1_i64) { 330 } else { 332 });
        }
        330 => {
            return Some(345);
        }
        331 => {
            return Some(338);
        }
        332 => {
            l.v120 = l.v25;
            l.v121 = l.v29;
            l.v122 = l.v23;
            l.v125 = l.v29;
            l.v123 = l.v25;
            l.v124 = l.v23;
            return Some(if (0_i64 == l.v25) { 333 } else { 335 });
        }
        333 => {
            return Some(360);
        }
        334 => {
            return Some(337);
        }
        335 => {
            return Some(345);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v120 = l.v24;
            l.v121 = l.v28;
            l.v122 = l.v22;
            l.v125 = l.v28;
            l.v123 = -1_i64;
            l.v124 = l.v22;
            return Some(if (l.v28 != 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(345);
        }
        341 => {
            return Some(344);
        }
        342 => {
            return Some(360);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v4 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = (l.v126.wrapping_add(l.v122));
            return Some(if (0_i64 != -1_i64) { 346 } else { 350 });
        }
        346 => {
            return Some(if (0_i64 == l.v120) { 347 } else { 349 });
        }
        347 => {
            return None;
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v128 = (l.v126.wrapping_add(296_i64));
            l.v4 = l.v128;
            l.v126 = l.v128;
            l.v129 = 1_i64;
            l.v125 = l.v121;
            l.v123 = -1_i64;
            l.v124 = l.v122;
            return Some(351);
        }
        351 => {
            return Some(if (0_i64 != l.v128) { 352 } else { 358 });
        }
        352 => {
            l.v130 = l.v129;
            l.v127 = (l.v126.wrapping_add(l.v122));
            return Some(if (0_i64 != -1_i64) { 353 } else { 357 });
        }
        353 => {
            l.v125 = l.v121;
            l.v123 = l.v130;
            l.v124 = l.v122;
            return Some(if (0_i64 == l.v120) { 354 } else { 356 });
        }
        354 => {
            return Some(358);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v128 = (l.v126.wrapping_add(296_i64));
            l.v4 = l.v128;
            l.v126 = l.v128;
            l.v129 = (l.v130.wrapping_add(1_i64));
            l.v125 = l.v121;
            l.v123 = -1_i64;
            l.v124 = l.v122;
            return Some(351);
        }
        358 => {
            return Some(360);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part9(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v131 = l.v123;
            l.v132 = 0_i64;
            l.v15 = l.v132;
            l.v16 = l.v125;
            l.v18 = l.v131;
            return Some(if (l.v132 >= l.v125) { 361 } else { 363 });
        }
        361 => {
            return Some(218);
        }
        362 => {
            return Some(390);
        }
        363 => {
            l.v133 = 0_i64;
            l.v21 = l.v131;
            return Some(if (0_i64 == -1_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(224);
        }
        365 => {
            return Some(389);
        }
        366 => {
            l.v134 = 0_i64;
            l.v135 = (l.v133.wrapping_add(40_i64));
            l.v136 = (0_i64 as u64);
            l.v57 = (l.v136 as i64);
            l.v58 = l.v134;
            return Some(if ((l.v136 as i64) > l.v134) { 367 } else { 386 });
        }
        367 => {
            l.v137 = (0_i64 as i8);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v138 = (l.v133.wrapping_add(32_i64));
            l.v139 = 0_i64;
            l.v4 = l.v139;
            l.v140 = 0_i64;
            // *(char *)(v140 + 407 + v139) = 1;
            l.v141 = (0_i64 as u64);
            return Some(if ((l.v141 as i64) > l.v134) { 368 } else { 383 });
        }
        368 => {
            l.v142 = 0_i64;
            l.v4 = l.v142;
            // *(char *)(v140 + 406 + v142) = v137;
            l.mem4 = vec![0u8; (3_i64 as usize).min(65536)];
            l.v62 = l.v134;
            return Some(if l.mem4.is_empty() { 369 } else { 371 });
        }
        369 => {
            return Some(226);
        }
        370 => {
            return Some(382);
        }
        371 => {
            l.v143 = (l.mem4.len() as i64);
            // *(char *)(v143 + 2) = 103;
            // *(int16_t *)mem4 = (int16_t)&g332;
            l.v144 = (0_i64 as u64);
            l.v63 = (l.v144 as i64);
            l.v64 = l.v134;
            return Some(if ((l.v144 as i64) > l.v134) { 372 } else { 380 });
        }
        372 => {
            l.v145 = 0_i64;
            l.v146 = (l.v145.wrapping_add(l.v140));
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v147 = (l.v146.wrapping_add(128_i64));
            l.v148 = 0_i64;
            l.v149 = (l.v146.wrapping_add(136_i64));
            l.v150 = l.v145;
            return Some(if (l.v148 != 0_i64) { 373 } else { 376 });
        }
        373 => {
            l.v150 = l.v145;
            return Some(if (0_i64 != 0_i64) { 374 } else { 375 });
        }
        374 => {
            // free((int64_t *)v148);
            l.v150 = 0_i64;
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            // *v147 = v143;
            // *v149 = 3;
            l.result2 = l.v150;
            return Some(if (l.v151 != 0_i64) { 377 } else { 378 });
        }
        377 => {
            // free((int64_t *)v9);
            l.result2 = 0_i64;
            return Some(378);
        }
        378 => {
            l._ret = l.result2;
            return None;
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(240);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(385);
        }
        383 => {
            l.v59 = l.v3;
            l.v60 = (l.v141 as i64);
            l.v61 = l.v134;
            return Some(222);
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(388);
        }
        386 => {
            return Some(220);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v4 = l.a7;
            // function_bbbfa0(a2, v9, 0x100000000 * v7 >> 32, a7);
            // function_bb7500(a2, v108);
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            l.v154 = (0_i64 as u64);
            return Some(if ((l.v154 as i64) > l.v152) { 392 } else { 414 });
        }
        392 => {
            l.v156 = 0_i64;
            l.v161 = 0_i64;
            l.v4 = l.v161;
            l.v162 = 0_i64;
            l.v54 = l.v161;
            l.v55 = l.v108;
            return Some(if (0_i64 == -1_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(194);
        }
        394 => {
            return Some(413);
        }
        395 => {
            l.v30 = 1_i64;
            // function_bb7810(a1, v162, (int32_t *)&v30, (int128_t)v161);
            l.v157 = (l.a1.wrapping_add(8_i64));
            l.v158 = (0_i64 as u16);
            l.v163 = (l.v158 as i64);
            l.v4 = l.v163;
            l.v159 = 0_i64;
            l.v160 = (0_i64 as u64);
            return Some(if ((l.v160 as i64) > l.v163) { 396 } else { 406 });
        }
        396 => {
            l.v164 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(419);
        }
        398 => {
            return Some(405);
        }
        399 => {
            l.v155 = l.v163;
            return Some(if (0_i64 != (l.v158 as i64)) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part10(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(419);
        }
        401 => {
            return Some(404);
        }
        402 => {
            return Some(434);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(412);
        }
        406 => {
            return Some(if ((l.v160 as i64) == 0_i64) { 407 } else { 409 });
        }
        407 => {
            l.v4 = -1_i64;
            l.v155 = -1_i64;
            return Some(434);
        }
        408 => {
            return Some(411);
        }
        409 => {
            return Some(419);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(416);
        }
        414 => {
            l.v47 = l.v152;
            l.v48 = l.v3;
            l.v49 = (l.v154 as i64);
            return Some(155);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            // free(data3);
            l.v108 = l.v107;
            return Some(391);
        }
        418 => {
            return Some(419);
        }
        419 => {
            l.v3 = 0_i64;
            l.v165 = 0_i64;
            l.v166 = 0_i64;
            l.v167 = (l.v165.wrapping_add(l.v159));
            return Some(if (0_i64 != -1_i64) { 420 } else { 424 });
        }
        420 => {
            return Some(if (0_i64 == (l.v158 as i64)) { 421 } else { 423 });
        }
        421 => {
            l.v4 = l.v166;
            l.v155 = l.v166;
            return Some(434);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            l.v168 = (l.v165.wrapping_add(296_i64));
            l.v3 = l.v168;
            l.v165 = l.v168;
            l.v169 = (l.v166.wrapping_add(1_i64));
            return Some(425);
        }
        425 => {
            return Some(if (0_i64 != l.v168) { 426 } else { 432 });
        }
        426 => {
            l.v166 = l.v169;
            l.v167 = (l.v165.wrapping_add(l.v159));
            return Some(if (0_i64 != -1_i64) { 427 } else { 431 });
        }
        427 => {
            return Some(if (0_i64 == (l.v158 as i64)) { 428 } else { 430 });
        }
        428 => {
            l.v4 = l.v166;
            l.v155 = l.v166;
            return Some(434);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v168 = (l.v165.wrapping_add(296_i64));
            l.v3 = l.v168;
            l.v165 = l.v168;
            l.v169 = (l.v166.wrapping_add(1_i64));
            return Some(425);
        }
        432 => {
            l.v4 = -1_i64;
            l.v155 = -1_i64;
            return Some(434);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v170 = (l.v155 as u64);
            l.v171 = 0_i64;
            l.v15 = l.v171;
            l.v16 = (l.v160 as i64);
            l.v18 = l.v108;
            return Some(if (l.v171 >= (l.v160 as i64)) { 435 } else { 437 });
        }
        435 => {
            return Some(218);
        }
        436 => {
            return Some(458);
        }
        437 => {
            l.v172 = 0_i64;
            l.v4 = l.v172;
            l.v173 = (l.v172.wrapping_add(l.v159));
            l.v21 = l.v108;
            return Some(if (0_i64 == -1_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(224);
        }
        439 => {
            return Some(457);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0xc2ef90 | source=crates/kr-render/src/player.rs:331 | blocks=440..465
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2ef90_part11(l: &mut LocalsC2EF90, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v174 = 0_i64;
            l.v175 = (0_i64 as u64);
            return Some(if ((l.v175 as i64) > l.v174) { 441 } else { 454 });
        }
        441 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v176 = 0_i64;
            l.v4 = 0_i64;
            return Some(if (l.v31 != 0_i64) { 442 } else { 443 });
        }
        442 => {
            l.v177 = (0_i64 as i128);
            return Some(444);
        }
        443 => {
            l.v177 = (0_i64 as i128);
            return Some(444);
        }
        444 => {
            // *(int32_t *)(v176 + 328 + v4) = (int32_t)__asm_movss_94(v177);
            // __asm_movq(*(int64_t *)(v176 + 332 + v4), __asm_movd(0x3fd99998));
            // *(char *)(v176 + 412 + v4) = 1;
            l.v178 = l.v108;
            l.v179 = 0_i64;
            // *v178 = v179;
            return Some(if (l.v179 == 0_i64) { 445 } else { 446 });
        }
        445 => {
            // function_98dec0(v108, v175);
            return Some(446);
        }
        446 => {
            l.v180 = l.v106;
            l.v181 = 0_i64;
            // *v180 = v181;
            return Some(if (l.v181 == 0_i64) { 447 } else { 448 });
        }
        447 => {
            // function_98dec0(v106, v175);
            return Some(448);
        }
        448 => {
            l.v182 = 0_i64;
            l.v183 = 0_i64;
            l.v184 = 0_i64;
            l.v24 = l.v182;
            l.v28 = l.v184;
            l.v22 = l.v183;
            l.v25 = l.v182;
            l.v29 = l.v184;
            l.v23 = l.v183;
            return Some(if (l.v184 > l.v182) { 449 } else { 451 });
        }
        449 => {
            return Some(329);
        }
        450 => {
            return Some(453);
        }
        451 => {
            return Some(339);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(456);
        }
        454 => {
            l.v50 = l.v3;
            l.v51 = l.v172;
            l.v52 = l.v174;
            l.v53 = (l.v175 as i64);
            return Some(175);
        }
        455 => {
            return Some(456);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v107 = l.v69;
            l.v108 = l.v69;
            return Some(if (l.v66 != 0_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(417);
        }
        461 => {
            return Some(464);
        }
        462 => {
            return Some(391);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc2ef90 | size=5464B | source=crates/kr-render/src/player.rs:331
// attributed_module=kr_render::player | attr_crate=kr-render | attr_source=crates/kr-render/src/player.rs:337 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c2ef90(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut l = LocalsC2EF90 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        data: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        mem5: Vec::new(),
        mem6: 0_i64,
        mem7: Vec::new(),
        n: 0_i32,
        n2: 0_i64,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        size2: 0_i32,
        size3: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i32,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_i8,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_u16,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_u64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_i128,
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
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u16,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i128,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i32,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i32,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_u32,
        v222: 0_i64,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i64,
        v226: 0_i128,
        v227: 0_i64,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i8,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i32,
        v236: 0_i64,
        v237: 0_i128,
        v238: 0_i128,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i64,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i32,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_u64,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i32,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_i128,
        v286: 0_i128,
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
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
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
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i32,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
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
            0 => sub_c2ef90_part0(&mut l, _pc),
            1 => sub_c2ef90_part1(&mut l, _pc),
            2 => sub_c2ef90_part2(&mut l, _pc),
            3 => sub_c2ef90_part3(&mut l, _pc),
            4 => sub_c2ef90_part4(&mut l, _pc),
            5 => sub_c2ef90_part5(&mut l, _pc),
            6 => sub_c2ef90_part6(&mut l, _pc),
            7 => sub_c2ef90_part7(&mut l, _pc),
            8 => sub_c2ef90_part8(&mut l, _pc),
            9 => sub_c2ef90_part9(&mut l, _pc),
            10 => sub_c2ef90_part10(&mut l, _pc),
            11 => sub_c2ef90_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xc32460 | size=6108B | source=crates/kr-render/src/player.rs:564
// attributed_module=kr_render::player | attr_crate=kr-render | attr_source=crates/kr-render/src/player.rs:564 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c32460(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i128 = 0_i128;
    let mut v103: i128 = 0_i128;
    let mut v104: i128 = 0_i128;
    let mut v105: i128 = 0_i128;
    let mut v106: i128 = 0_i128;
    let mut v107: i128 = 0_i128;
    let mut v108: i128 = 0_i128;
    let mut v109: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v110: i128 = 0_i128;
    let mut v111: i128 = 0_i128;
    let mut v112: i128 = 0_i128;
    let mut v113: i8 = 0_i8;
    let mut v115: i64 = 0_i64;
    let mut v116: i128 = 0_i128;
    let mut v117: i128 = 0_i128;
    let mut v118: i128 = 0_i128;
    let mut v119: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v120: i128 = 0_i128;
    let mut v121: i64 = 0_i64;
    let mut v122: i64 = 0_i64;
    let mut v123: i128 = 0_i128;
    let mut v124: i64 = 0_i64;
    let mut v125: i64 = 0_i64;
    let mut v126: i64 = 0_i64;
    let mut v127: i128 = 0_i128;
    let mut v128: i128 = 0_i128;
    let mut v129: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v130: i128 = 0_i128;
    let mut v131: i64 = 0_i64;
    let mut v132: i128 = 0_i128;
    let mut v133: i128 = 0_i128;
    let mut v134: i64 = 0_i64;
    let mut v135: i64 = 0_i64;
    let mut v136: i64 = 0_i64;
    let mut v137: i64 = 0_i64;
    let mut v138: i64 = 0_i64;
    let mut v139: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v140: i64 = 0_i64;
    let mut v141: i128 = 0_i128;
    let mut v142: i128 = 0_i128;
    let mut v143: i64 = 0_i64;
    let mut v144: i64 = 0_i64;
    let mut v145: i64 = 0_i64;
    let mut v146: i128 = 0_i128;
    let mut v148: i128 = 0_i128;
    let mut v149: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v150: i64 = 0_i64;
    let mut v151: i128 = 0_i128;
    let mut v152: i128 = 0_i128;
    let mut v153: i128 = 0_i128;
    let mut v155: i64 = 0_i64;
    let mut v156: i128 = 0_i128;
    let mut v157: i64 = 0_i64;
    let mut v158: i64 = 0_i64;
    let mut v159: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v160: i64 = 0_i64;
    let mut v161: i128 = 0_i128;
    let mut v162: i64 = 0_i64;
    let mut v163: i64 = 0_i64;
    let mut v164: i128 = 0_i128;
    let mut v165: i128 = 0_i128;
    let mut v166: i128 = 0_i128;
    let mut v167: i128 = 0_i128;
    let mut v168: i128 = 0_i128;
    let mut v169: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v170: i128 = 0_i128;
    let mut v171: i128 = 0_i128;
    let mut v172: i128 = 0_i128;
    let mut v173: i128 = 0_i128;
    let mut v174: i128 = 0_i128;
    let mut v175: i128 = 0_i128;
    let mut v176: i128 = 0_i128;
    let mut v177: i128 = 0_i128;
    let mut v178: i128 = 0_i128;
    let mut v179: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v180: i128 = 0_i128;
    let mut v181: i64 = 0_i64;
    let mut v182: i64 = 0_i64;
    let mut v183: i128 = 0_i128;
    let mut v184: i128 = 0_i128;
    let mut v185: i128 = 0_i128;
    let mut v186: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i8 = 0_i8;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i8 = 0_i8;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i64 = 0_i64;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i64 = 0_i64;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i64 = 0_i64;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i64 = 0_i64;
    let mut v73: i128 = 0_i128;
    let mut v74: i64 = 0_i64;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i64 = 0_i64;
    let mut v87: i128 = 0_i128;
    let mut v88: i128 = 0_i128;
    let mut v89: i32 = 0_i32;
    let mut v9: i128 = 0_i128;
    let mut v90: i32 = 0_i32;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i64 = 0_i64;
    let mut v94: i32 = 0_i32;
    let mut v95: i128 = 0_i128;
    let mut v96: i128 = 0_i128;
    let mut v97: i128 = 0_i128;
    let mut v98: i64 = 0_i64;
    let mut v99: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc324fc,
        Labc3252a,
        Labc3254b,
        Labc3255e,
        Labc325c2,
        Labc325bf,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = ((v1 as i64) as i128);
                v4 = 0_i64;
                v5 = (0_i64 as i128);
                v6 = 0_i64;
                v7 = (0_i64 as i128);
                if (0_i64 != 0_i64) {
                    v13 = (0_i64 as i128);
                    v14 = (0_i64 as i128);
                    v15 = (0_i64 as i128);
                    v16 = (0_i64 as i128);
                    v17 = (0_i64 as i128);
                    v8 = ((v14 as i64) as i128);
                    v9 = ((v16 as i64) as i128);
                    v11 = ((v17 as i64) as i128);
                    v10 = ((v16 as i64) as i128);
                    v12 = ((v17 as i64) as i128);
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Labc324fc; continue; }
                    } else {
                        { _block = CfgBlock::Labc3252a; continue; }
                    }
                } else {
                    v18 = (0_i64 as i128);
                    v9 = ((v7 as i64) as i128);
                    v11 = ((v18 as i64) as i128);
                    v10 = ((v7 as i64) as i128);
                    v12 = ((v18 as i64) as i128);
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Labc3252a; continue; }
                    } else {
                        { _block = CfgBlock::Labc324fc; continue; }
                    }
                }
                _block = CfgBlock::Labc324fc;
                continue;
            }
            CfgBlock::Labc324fc => {
                v19 = ((v8 as i64) as i128);
                v20 = ((v9 as i64) as i128);
                v21 = ((v11 as i64) as i128);
                v22 = ((v5 as i64) as i128);
                v23 = ((v8 as i64) as i128);
                v24 = ((v9 as i64) as i128);
                v25 = ((v11 as i64) as i128);
                if (a6 != 0_i64) {
                    { _block = CfgBlock::Labc3254b; continue; }
                } else {
                    { _block = CfgBlock::Labc3255e; continue; }
                }
                _block = CfgBlock::Labc3252a;
                continue;
            }
            CfgBlock::Labc3252a => {
                v26 = (0_i64 as i128);
                v27 = (0_i64 as i128);
                v28 = (0_i64 as i128);
                v29 = (0_i64 as i128);
                v19 = ((v27 as i64) as i128);
                v20 = ((v10 as i64) as i128);
                v21 = ((v29 as i64) as i128);
                v22 = ((v5 as i64) as i128);
                v23 = ((v27 as i64) as i128);
                v24 = ((v10 as i64) as i128);
                v25 = ((v29 as i64) as i128);
                if (a6 == 0_i64) {
                    { _block = CfgBlock::Labc3255e; continue; }
                } else {
                    { _block = CfgBlock::Labc3254b; continue; }
                }
                _block = CfgBlock::Labc3254b;
                continue;
            }
            CfgBlock::Labc3254b => {
                v22 = ((v5 as i64) as i128);
                v23 = ((v19 as i64) as i128);
                v24 = ((v20 as i64) as i128);
                v25 = ((v21 as i64) as i128);
                // field: SceneSlot::generations (Vec<u32> @ +48)
                if (0_i64 != 0_i64) {
                    // field: PVOut::mode (f32 @ +52)
                    v30 = (0_i64 as i128);
                    v22 = (0_i64 as i128);
                    v23 = ((v19 as i64) as i128);
                    v24 = ((v20 as i64) as i128);
                    v25 = ((v21 as i64) as i128);
                }
                { _block = CfgBlock::Labc3255e; continue; }
                _block = CfgBlock::Labc3255e;
                continue;
            }
            CfgBlock::Labc3255e => {
                v31 = ((v23 as i64) as i128);
                v32 = (a4 as i8);
                if ((v32 as i64) == 0_i64) {
                    v35 = (0_i64 as i128);
                    // __asm_ucomiss(v35, __asm_xorps(v31, v31));
                    v34 = ((v35 as i64) as i128);
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Labc325c2; continue; }
                    } else {
                        // field: CSurf::has_normal (bool @ +44)
                        v36 = (0_i64 as i128);
                        v33 = ((v36 as i64) as i128);
                        v34 = ((v36 as i64) as i128);
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Labc325c2; continue; }
                        } else {
                            { _block = CfgBlock::Labc325bf; continue; }
                        }
                    }
                } else {
                    // field: CVert::ii (u32 @ +132)
                    v37 = (0_i64 as i128);
                    // __asm_ucomiss(v37, __asm_xorps(v31, v31));
                    v34 = ((v37 as i64) as i128);
                    // field: Material::grad0 ([f32; 4] @ +128)
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Labc325c2; continue; }
                    } else {
                        // field: MeshOut::flags (u32 @ +36)
                        v38 = (0_i64 as i128);
                        v33 = ((v38 as i64) as i128);
                        v34 = ((v38 as i64) as i128);
                        // field: Material::uv0 ([f32; 4] @ +32)
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Labc325bf; continue; }
                        } else {
                            { _block = CfgBlock::Labc325c2; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labc325c2;
                continue;
            }
            CfgBlock::Labc325c2 => {
                // field: Material::uv0 ([f32; 4] @ +32)
                v39 = (a5.wrapping_add(32_i64));
                v40 = 0_i64;
                // field: Material::pbr ([f32; 4] @ +80)
                v41 = 0_i64;
                // field: Material::emissive ([f32; 4] @ +16)
                v42 = (0_i64 as i128);
                v43 = 0_i64;
                v44 = (0_i64 as i128);
                v45 = (0_i64 as i128);
                v46 = ((v45 as i64) as i128);
                // field: Material::extra ([f32; 4] @ +96)
                if (0_i64 != 0_i64) {
                    // field: MeshIn::cov (f32 @ +100)
                    v48 = (0_i64 as i128);
                    v49 = (0_i64 as i128);
                    v50 = (0_i64 as i128);
                    v51 = (0_i64 as i128);
                    v47 = ((v49 as i64) as i128);
                    v46 = (0_i64 as i128);
                }
                v52 = ((v47 as i64) as i128);
                v53 = 0_i64;
                v54 = (0_i64 as i128);
                v55 = (0_i64 as i8);
                v56 = (0_i64 as i128);
                v57 = (0_i64 as i128);
                v58 = 0_i64;
                v59 = (0_i64 as i128);
                v60 = (0_i64 as i128);
                v61 = 0_i64;
                v62 = ((v60 as i64) as i128);
                if (0_i64 == 0_i64) {
                    v62 = (0_i64 as i128);
                }
                v63 = ((v62 as i64) as i128);
                v64 = 0_i64;
                v65 = (0_i64 as i128);
                // field: Material::pbr ([f32; 4] @ +80)
                v66 = (0_i64 as i128);
                v67 = 0_i64;
                v68 = (0_i64 as i128);
                v69 = (0_i64 as i128);
                // __asm_movaps_92(v66);
                v70 = (0_i64 as i128);
                v71 = (0_i64 as i128);
                v72 = 0_i64;
                v73 = (0_i64 as i128);
                v74 = 0_i64;
                v75 = (0_i64 as i128);
                // __asm_xorps(v63, v63);
                v76 = (0_i64 as i128);
                v77 = (0_i64 as i128);
                v78 = (0_i64 as i128);
                v79 = (0_i64 as i128);
                v80 = (0_i64 as i128);
                v81 = (0_i64 as i128);
                v82 = 0_i64;
                v83 = 0_i64;
                v84 = (0_i64 as i128);
                v85 = (0_i64 as i128);
                v86 = 0_i64;
                if (a6 != 0_i64) {
                    v87 = (0_i64 as i128);
                } else {
                    v87 = (0_i64 as i128);
                }
                v88 = (0_i64 as i128);
                v89 = (0_i64 as i32);
                v90 = (0_i64 as i32);
                v91 = ((v88 as i64) as i128);
                if (a6 == 0_i64) {
                    v94 = (0_i64 as i32);
                    // __asm_movss_94(__asm_movss(*(int32_t *)(a5 + 124)));
                    v92 = (0_i64 as i128);
                    v93 = (v94 as i64);
                    // __asm_movss(0x402ccccd);
                    v95 = (0_i64 as i128);
                    // __asm_movaps(v88);
                    // function_c2c9a0((int64_t)&v96, a2, v88);
                    // __asm_movups_95(v1, __asm_movaps(g122));
                    v97 = (0_i64 as i128);
                    v98 = 0_i64;
                    v99 = (0_i64 as i128);
                    v100 = 0_i64;
                    v101 = 0_i64;
                    v102 = (0_i64 as i128);
                    v103 = (0_i64 as i128);
                    v104 = (0_i64 as i128);
                    v105 = (0_i64 as i128);
                    v106 = (0_i64 as i128);
                    // __asm_addss(v106, v106);
                    v92 = (0_i64 as i128);
                    // __asm_xorps(v95, v95);
                    // function_c2c9a0((int64_t)&v107, a2, __asm_movss(v90));
                    v108 = (0_i64 as i128);
                    // __asm_movsd_101(__asm_movsd(0x33fd729800000000));
                    // __asm_movss_94(__asm_mulss_96(__asm_addss_103(__asm_movss(0x3fc90fdb), v89), 0x3f000000));
                    v109 = (0_i64 as i128);
                    v110 = (0_i64 as i128);
                    v111 = (0_i64 as i128);
                    // __asm_movaps_92(v109);
                    // __asm_movaps_92(v110);
                    // __asm_movaps_92(v111);
                    // __asm_movaps_92(__asm_movups(v1));
                    // __asm_movaps_92(__asm_movups(0));
                    v91 = ((v108 as i64) as i128);
                }
                v112 = (v40 as i128);
                v113 = (0_i64 as i8);
                // unsigned char v114 = *(char *)(a5 + 180) & v32;
                v115 = v41;
                if (0_i64 == 1_i64) {
                    v115 = 0_i64;
                }
                v116 = (0_i64 as i128);
                v117 = (0_i64 as i128);
                if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) {
                    v117 = (0_i64 as i128);
                }
                v92 = (0_i64 as i128);
                // __asm_movups_95(v1, __asm_movaps((int128_t)v115));
                v118 = ((v116 as i64) as i128);
                if ((v113 as i64) == 0_i64) {
                    v118 = (0_i64 as i128);
                }
                v119 = ((v118 as i64) as i128);
                // __asm_movaps_92(__asm_movaps((int128_t)v43));
                // __asm_movsd_101(__asm_movsd(0x3f2666663f19999a));
                // __asm_movss_94(v119);
                // __asm_movsd_101(__asm_movsd(0x3e4ccccd3f000000));
                v120 = (0_i64 as i128);
                v121 = 0_i64;
                v93 = v121;
                v122 = 0_i64;
                // __asm_movss_94(v120);
                // __asm_movss(0x402ccccd);
                v123 = (0_i64 as i128);
                // __asm_movaps(v91);
                // function_c2c9a0((int64_t)&v124, a2, v91);
                // sincosf(&v125, &v126, __asm_movss(v89));
                v127 = (0_i64 as i128);
                v128 = (0_i64 as i128);
                v129 = (0_i64 as i128);
                v130 = (0_i64 as i128);
                // __asm_movaps_92(v130);
                // __asm_movlps(v131, v130);
                // __asm_movss_94(v127);
                v132 = (0_i64 as i128);
                // __asm_movups_95(v1, v132);
                // __asm_movaps_92(v132);
                // __asm_movups_95(v1, v132);
                // __asm_movaps_92(v132);
                if (a6 == 0_i64) {
                    panic!("runtime panic");
                    panic!("runtime panic");
                }
                v92 = (0_i64 as i128);
                v93 = v121;
                // __asm_movss_94(__asm_movss((int32_t)v122));
                // __asm_movss(0x41a00000);
                // __asm_xorps(v123, v123);
                v133 = (0_i64 as i128);
                v134 = 0_i64;
                // __asm_movaps(v133);
                // function_c2c9a0((int64_t)&v135, a2, v133);
                // __asm_movlps(v131, __asm_addps(__asm_mulps(__asm_movaps((int128_t)v134), g125), g124));
                // __asm_movss_94(__asm_movss(v89));
                v136 = v135;
                // field: Material::emissive ([f32; 4] @ +16) | function_bb9040((int64_t *)&v92, v136 + 16);
                // function_c28b80(&v93, &v135);
                // function_bb9350(v131, v131, &v93);
                // memcpy: memcpy(&v93, (int64_t *)&v92, 368);
                v137 = 0_i64;
                v138 = v137;
                // function_c1f090((int64_t *)&v92, &v138, 2);
                // function_c1f420(&v93);
                // function_c1f420((int64_t *)&v94);
                // memcpy: memcpy((int64_t *)&v94, (int64_t *)&v92, 368);
                v139 = v136;
                v140 = 0_i64;
                // *v139 = v140;
                if (v140 == 0_i64) {
                    // function_98dec0(v136, (int64_t)&v92);
                }
                // field: Material::emissive ([f32; 4] @ +16) | function_bb9040((int64_t *)&v92, v124 + 16);
                // function_c28b80(&v93, &v124);
                // function_bb9350(v131, v131, &v93);
                // memcpy: memcpy(&v93, (int64_t *)&v92, 368);
                v135 = v137;
                // function_c1f090((int64_t *)&v92, &v135, 2);
                // function_c1f420(&v93);
                // function_c1f420((int64_t *)&v94);
                // memcpy: memcpy((int64_t *)&v94, (int64_t *)&v92, 368);
                mem = vec![0u8; (384_i64 as usize).min(65536)];
                if mem.is_empty() {
                    panic!("allocation failed");
                    panic!("runtime panic");
                    panic!("runtime panic");
                }
                v141 = (v67 as i128);
                v142 = (v74 as i128);
                v143 = (mem.len() as i64);
                // *mem = 1;
                // *(int64_t *)(v143 + 8) = 1;
                // memcpy: memcpy((int64_t *)(v143 + 16), (int64_t *)&v94, 368);
                v144 = 0_i64;
                v145 = 0_i64;
                v146 = (0_i64 as i128);
                // float32_t v147 = atan2f((float32_t)(int32_t)v146, (float32_t)(int32_t)__asm_movaps(v142));
                v148 = (0_i64 as i128);
                v149 = (0_i64 as i128);
                v150 = 0_i64;
                // __asm_movaps_92(__asm_movaps(g104));
                v151 = (0_i64 as i128);
                v152 = (0_i64 as i128);
                if (0_i64 == 0_i64) {
                    v152 = (0_i64 as i128);
                }
                // __asm_movaps_92(__asm_subps(__asm_movaps((int128_t)v144), (int128_t)v58));
                v153 = (0_i64 as i128);
                // float32_t v154 = atan2f((float32_t)(int32_t)__asm_movaps(v142), (float32_t)(int32_t)v153);
                v155 = 0_i64;
                v156 = (0_i64 as i128);
                // sincosf(&v157, &v158, v156);
                v159 = 0_i64;
                v160 = 0_i64;
                v161 = (0_i64 as i128);
                // sincosf(&v162, &v163, v161);
                v164 = (0_i64 as i128);
                v165 = (0_i64 as i128);
                v166 = (0_i64 as i128);
                v167 = (0_i64 as i128);
                v168 = (0_i64 as i128);
                v169 = (0_i64 as i128);
                v170 = (0_i64 as i128);
                v171 = (0_i64 as i128);
                v172 = (0_i64 as i128);
                v173 = (0_i64 as i128);
                v174 = (0_i64 as i128);
                v175 = (0_i64 as i128);
                v176 = (0_i64 as i128);
                v177 = (0_i64 as i128);
                v178 = (0_i64 as i128);
                // __asm_movaps_92(v171);
                v179 = (0_i64 as i128);
                v180 = (0_i64 as i128);
                // __asm_movaps_92(__asm_shufps(__asm_movaps(v179), __asm_shufps(v177, v176, -44), -124));
                // __asm_movaps_92(v179);
                // __asm_movaps_92(__asm_shufps(__asm_movaps(v179), v180, 36));
                // sincosf(&v181, &v182, __asm_mulss(__asm_movss(v89), __asm_movss(0x3f000000)));
                v183 = (0_i64 as i128);
                v184 = (0_i64 as i128);
                v185 = (0_i64 as i128);
                // __asm_mulss(__asm_movaps(__asm_mulss(__asm_movaps(v185), v183)), v183);
                // __asm_mulss(v183, __asm_mulss(__asm_movaps(v184), v183));
                return 0_i64;
                _block = CfgBlock::Labc325bf;
                continue;
            }
            CfgBlock::Labc325bf => {
                v186 = ((v33 as i64) as i128);
                v34 = (0_i64 as i128);
                { _block = CfgBlock::Labc325c2; continue; }
                break;
            }
        }
    }
    0_i64
}
