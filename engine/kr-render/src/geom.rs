// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/geom.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=174 | chunks=5
#[allow(dead_code)]
struct LocalsC11BE0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: i64,
    result: i64,
    size: i64,
    size2: i32,
    v1: i128,
    v10: i32,
    v100: i32,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i64,
    v108: i64,
    v109: i128,
    v11: i128,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i32,
    v115: i128,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i64,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i128,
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
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: u32,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i32,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i32,
    v172: u32,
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
    v184: i128,
    v185: i128,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i128,
    v203: i128,
    v204: i128,
    v205: i128,
    v206: i64,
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
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i128,
    v50: i64,
    v51: i128,
    v52: i32,
    v53: i32,
    v54: i64,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i32,
    v6: i64,
    v60: i32,
    v61: i64,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i32,
    v70: i128,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i128,
    v80: i64,
    v81: i32,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i32,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i32,
    v99: i128,
    _ret: i64,
}

// split-helper 1/5 | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c11be0_part0(l: &mut LocalsC11BE0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = 0_i64;
            l.v5 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.size = 0_i64;
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            return Some(if l.mem.is_empty() { 1 } else { 3 });
        }
        1 => {
            panic!("allocation failed");
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v6 = (l.v3.wrapping_add(1_i64));
            // __asm_xorps(v2, v2);
            l.v7 = (l.a3 as i32);
            l.v8 = (0_i64 as i128);
            l.v9 = 0_i64;
            // __asm_xorps(v8, v8);
            l.v10 = (l.a2 as i32);
            l.v11 = (0_i64 as i128);
            l.size2 = (0_i64 as i32);
            l.v12 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.mem2 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v17 = 16_i64;
            l.v18 = 0_i64;
            l.v19 = l.a5;
            return Some(if l.mem2.is_empty() { 4 } else { 6 });
        }
        4 => {
            return Some(137);
        }
        5 => {
            return Some(136);
        }
        6 => {
            l.v77 = l.a1;
            l.v78 = 0_i64;
            l.v56 = (l.mem.len() as i64);
            l.v79 = (l.a2.wrapping_add(1_i64));
            l.v57 = 0_i64;
            l.v80 = 0_i64;
            l.v81 = (l.v4 as i32);
            l.v58 = 0_i64;
            l.mem3 = (l.mem2.len() as i64);
            l.v25 = 0_i64;
            l.v82 = 0_i64;
            l.v83 = 16_i64;
            l.v84 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 39 });
        }
        8 => {
            l.v87 = l.v84;
            l.v45 = l.v83;
            l.v85 = l.v82;
            l.v51 = ((l.v78.wrapping_add(1_i64)) as i128);
            l.v88 = (0_i64 as i128);
            l.v89 = (l.v85 as i32);
            l.v54 = 0_i64;
            l.v90 = ((l.v88 as i64) as i128);
            return Some(if ((l.v89 as i64) != 0_i64) { 9 } else { 12 });
        }
        9 => {
            l.v91 = (0_i64 as i128);
            l.v54 = 0_i64;
            l.v90 = ((l.v91 as i64) as i128);
            return Some(if ((l.v7 as i64) == (l.v89 as i64)) { 10 } else { 11 });
        }
        10 => {
            l.v92 = (0_i64 as i128);
            l.v54 = 0_i64;
            l.v90 = ((l.v92 as i64) as i128);
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v93 = ((l.v90 as i64) as i128);
            // __asm_xorps(v93, v93);
            l.v94 = (0_i64 as i128);
            l.v95 = 0_i64;
            // sincosf(&v96, &v97, __asm_mulss(v94, 0x40490fdb));
            l.v98 = (0_i64 as i32);
            l.v99 = (0_i64 as i128);
            l.v59 = (0_i64 as i32);
            l.v100 = (0_i64 as i32);
            l.v101 = (0_i64 as i128);
            l.v60 = (0_i64 as i32);
            l.v64 = ((l.v101 as i64) as i128);
            l.v69 = ((l.v102 as i64) as i128);
            l.v73 = ((l.v103 as i64) as i128);
            l.v40 = 0_i64;
            l.v22 = (l.v5 as i64);
            l.v26 = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 29 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v104 = l.v22;
            l.v41 = l.v40;
            l.v105 = ((l.v64 as i64) as i128);
            // __asm_xorps(v105, v105);
            l.v106 = (0_i64 as i128);
            l.v61 = 0_i64;
            // sincosf(&v107, &v108, __asm_mulss(v106, 0x40c90fdb));
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            // __asm_xorps(v111, v111);
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i32);
            return Some(if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v114 as i64).wrapping_rem(_d) } })) { 16 } else { 22 });
        }
        16 => {
            l.v115 = (0_i64 as i128);
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            l.v65 = ((l.v62 as i64) as i128);
            l.v66 = ((l.v63 as i64) as i128);
            l.v67 = ((l.v117 as i64) as i128);
            l.v70 = ((l.v115 as i64) as i128);
            l.v74 = ((l.v116 as i64) as i128);
            l.v23 = l.v104;
            l.v68 = ((l.v117 as i64) as i128);
            l.v72 = ((l.v115 as i64) as i128);
            l.v76 = ((l.v116 as i64) as i128);
            return Some(if ((l.v41.wrapping_add(l.v87)) != l.v104) { 17 } else { 19 });
        }
        17 => {
            return Some(139);
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(146);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(28);
        }
        22 => {
            l.v118 = ((l.v73 as i64) as i128);
            l.v119 = ((l.v69 as i64) as i128);
            l.v120 = (0_i64 as i128);
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v65 = ((l.v62 as i64) as i128);
            l.v66 = ((l.v63 as i64) as i128);
            l.v67 = ((l.v122 as i64) as i128);
            l.v70 = ((l.v120 as i64) as i128);
            l.v74 = ((l.v121 as i64) as i128);
            l.v23 = l.v104;
            l.v68 = ((l.v122 as i64) as i128);
            l.v72 = ((l.v120 as i64) as i128);
            l.v76 = ((l.v121 as i64) as i128);
            return Some(if ((l.v41.wrapping_add(l.v87)) == l.v104) { 23 } else { 25 });
        }
        23 => {
            return Some(146);
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(139);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(13);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if (l.v6 == l.v85) { 31 } else { 32 });
        }
        31 => {
            // function_1baee0(&v6);
            return Some(32);
        }
        32 => {
            l.v55 = (((l.v89 as i64).wrapping_add(1_i64)) as i32);
            l.v86 = (l.v41.wrapping_add((l.v87.wrapping_add(1_i64))));
            l.v123 = (0_i64 as i128);
            l.v124 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v124 + 16) = v57;
            // __asm_movups(*(int128_t *)v124, v123);
            l.v82 = (l.v55 as i64);
            return Some(if (l.v80 == l.v82) { 33 } else { 35 });
        }
        33 => {
            return Some(39);
        }
        34 => {
            return Some(35);
        }
        35 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v83 = (l.v45.wrapping_add(24_i64));
            l.mem3 = 0_i64;
            l.v25 = 0_i64;
            l.v103 = ((l.v75 as i64) as i128);
            l.v102 = ((l.v71 as i64) as i128);
            l.v84 = l.v86;
            l.v17 = l.v83;
            l.v52 = ((l.v55 as i64) as i32);
            l.v18 = l.v82;
            l.v19 = l.a5;
            return Some(if (l.mem3 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(137);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(7);
        }
        39 => {
            l.v125 = (0_i64 as i128);
            l.v126 = 0_i64;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            l.v130 = l.v80;
            l.v131 = (l.v129.wrapping_add(1_i64));
            l.v44 = l.v45;
            l.v53 = ((l.v55 as i64) as i32);
            l.v38 = l.v130;
            l.v30 = l.v131;
            l.v33 = l.v3;
            l.v21 = l.v56;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c11be0_part1(l: &mut LocalsC11BE0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (l.v129 != l.v85) { 41 } else { 134 });
        }
        41 => {
            l.v132 = l.v128;
            l.v133 = l.v127;
            l.v134 = 0_i64;
            return Some(if (l.v129 == 0_i64) { 42 } else { 92 });
        }
        42 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v139 = (l.v134.wrapping_add(16_i64));
            return Some(if (l.v129 == l.v126) { 43 } else { 65 });
        }
        43 => {
            l.v140 = 0_i64;
            l.v141 = 0_i64;
            l.v142 = (l.v141.wrapping_sub(1_i64));
            l.v143 = 0_i64;
            l.v48 = l.v140;
            l.v39 = l.v131;
            l.v31 = l.v142;
            l.v34 = l.v3;
            l.v24 = l.v141;
            return Some(if (l.v142 == l.v143) { 44 } else { 46 });
        }
        44 => {
            return Some(155);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v144 = (0_i64 as u64);
            l.v145 = (l.v143.wrapping_add(1_i64));
            l.v20 = l.v145;
            l.v36 = (l.v144 as i64);
            l.v46 = l.v140;
            l.v42 = l.v131;
            l.v49 = l.v143;
            l.v32 = l.v142;
            return Some(if (l.v143 >= (l.v144 as i64)) { 47 } else { 49 });
        }
        47 => {
            return Some(148);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v37 = (l.v144 as i64);
            l.v47 = l.v140;
            l.v43 = l.v131;
            l.v50 = l.v145;
            l.v29 = l.v142;
            return Some(if (l.v145 >= (l.v144 as i64)) { 50 } else { 52 });
        }
        50 => {
            return Some(150);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v138 = l.v133;
            l.v136 = l.v131;
            l.v137 = l.v132;
            l.v135 = l.v131;
            return Some(53);
        }
        53 => {
            return Some(if (l.v78 != l.v145) { 54 } else { 64 });
        }
        54 => {
            l.v143 = l.v145;
            return Some(if (l.v142 == l.v143) { 55 } else { 57 });
        }
        55 => {
            return Some(155);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v144 = (0_i64 as u64);
            l.v145 = (l.v143.wrapping_add(1_i64));
            l.v20 = l.v145;
            l.v36 = (l.v144 as i64);
            l.v46 = l.v140;
            l.v42 = l.v131;
            l.v49 = l.v143;
            l.v32 = l.v142;
            return Some(if (l.v143 >= (l.v144 as i64)) { 58 } else { 60 });
        }
        58 => {
            return Some(148);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v37 = (l.v144 as i64);
            l.v47 = l.v140;
            l.v43 = l.v131;
            l.v50 = l.v145;
            l.v29 = l.v142;
            return Some(if (l.v145 >= (l.v144 as i64)) { 61 } else { 63 });
        }
        61 => {
            return Some(150);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v138 = l.v133;
            l.v136 = l.v131;
            l.v137 = l.v132;
            l.v135 = l.v131;
            return Some(53);
        }
        64 => {
            return Some(91);
        }
        65 => {
            l.v146 = l.v133;
            l.v147 = 0_i64;
            l.v148 = (l.v147.wrapping_add(1_i64));
            l.v149 = 0_i64;
            l.v48 = l.v149;
            l.v39 = l.v130;
            l.v31 = 1_i64;
            l.v34 = l.v3;
            l.v24 = l.v148;
            return Some(if (l.v148 >= l.v149) { 66 } else { 68 });
        }
        66 => {
            return Some(155);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v150 = (0_i64 as u64);
            l.v20 = l.v148;
            l.v36 = (l.v150 as i64);
            l.v46 = l.v149;
            l.v42 = l.v130;
            l.v49 = l.v147;
            l.v32 = 1_i64;
            return Some(if (l.v147 >= (l.v150 as i64)) { 69 } else { 71 });
        }
        69 => {
            return Some(148);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v37 = (l.v150 as i64);
            l.v47 = l.v149;
            l.v43 = l.v130;
            l.v50 = l.v148;
            l.v29 = 1_i64;
            return Some(if (l.v148 >= (l.v150 as i64)) { 72 } else { 74 });
        }
        72 => {
            return Some(150);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v151 = l.v132;
            l.v152 = 0_i64;
            l.v153 = (0_i64 as u32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v154 = 0_i64;
            l.v155 = l.v151;
            return Some(if (((l.v125 as i64).wrapping_sub(l.v151)) < 3_i64) { 75 } else { 76 });
        }
        75 => {
            l.v155 = l.v146;
            // function_1b97a0((int64_t *)&v125, v151, 3, 4, 4);
            return Some(76);
        }
        76 => {
            l.v156 = (l.v153 as i64);
            l.v157 = 0_i64;
            // *(int32_t *)(v157 + 4) = v153;
            // *(int32_t *)(v157 + 8) = *(int32_t *)v154;
            // *(int32_t *)(v157 + 12) = *(int32_t *)(v154 + 4);
            l.v158 = (l.v155.wrapping_add(3_i64));
            l.v138 = l.v158;
            l.v136 = l.v156;
            l.v137 = l.v158;
            l.v135 = 1_i64;
            return Some(77);
        }
        77 => {
            return Some(if (l.v78 != l.v148) { 78 } else { 90 });
        }
        78 => {
            l.v147 = l.v148;
            l.v148 = (l.v147.wrapping_add(1_i64));
            l.v149 = 0_i64;
            l.v48 = l.v149;
            l.v39 = l.v156;
            l.v31 = 1_i64;
            l.v34 = l.v3;
            l.v24 = l.v148;
            return Some(if (l.v148 >= l.v149) { 79 } else { 81 });
        }
        79 => {
            return Some(155);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c11be0_part2(l: &mut LocalsC11BE0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v150 = (0_i64 as u64);
            l.v20 = l.v148;
            l.v36 = (l.v150 as i64);
            l.v46 = l.v149;
            l.v42 = l.v156;
            l.v49 = l.v147;
            l.v32 = 1_i64;
            return Some(if (l.v147 >= (l.v150 as i64)) { 82 } else { 84 });
        }
        82 => {
            return Some(148);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v37 = (l.v150 as i64);
            l.v47 = l.v149;
            l.v43 = l.v156;
            l.v50 = l.v148;
            l.v29 = 1_i64;
            return Some(if (l.v148 >= (l.v150 as i64)) { 85 } else { 87 });
        }
        85 => {
            return Some(150);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v151 = l.v158;
            l.v152 = 0_i64;
            l.v153 = (0_i64 as u32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v154 = 0_i64;
            l.v155 = l.v151;
            return Some(if (((l.v125 as i64).wrapping_sub(l.v151)) < 3_i64) { 88 } else { 89 });
        }
        88 => {
            l.v155 = l.v158;
            // function_1b97a0((int64_t *)&v125, v151, 3, 4, 4);
            return Some(89);
        }
        89 => {
            l.v156 = (l.v153 as i64);
            l.v157 = 0_i64;
            // *(int32_t *)(v157 + 4) = v153;
            // *(int32_t *)(v157 + 8) = *(int32_t *)v154;
            // *(int32_t *)(v157 + 12) = *(int32_t *)(v154 + 4);
            l.v158 = (l.v155.wrapping_add(3_i64));
            l.v138 = l.v158;
            l.v136 = l.v156;
            l.v137 = l.v158;
            l.v135 = 1_i64;
            return Some(77);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(126);
        }
        92 => {
            l.v159 = l.v133;
            l.v160 = l.v131;
            l.v161 = 0_i64;
            l.v162 = (l.v161.wrapping_add(1_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v163 = 0_i64;
            l.v48 = l.v163;
            l.v39 = l.v130;
            l.v31 = l.v160;
            l.v34 = l.v3;
            l.v24 = l.v162;
            return Some(if (l.v162 >= l.v163) { 93 } else { 95 });
        }
        93 => {
            return Some(155);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v164 = (0_i64 as u64);
            l.v20 = l.v162;
            l.v36 = (l.v164 as i64);
            l.v46 = l.v163;
            l.v42 = l.v130;
            l.v49 = l.v161;
            l.v32 = l.v160;
            return Some(if (l.v161 >= (l.v164 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(148);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v37 = (l.v164 as i64);
            l.v47 = l.v163;
            l.v43 = l.v130;
            l.v50 = l.v162;
            l.v29 = l.v160;
            return Some(if (l.v162 >= (l.v164 as i64)) { 99 } else { 101 });
        }
        99 => {
            return Some(150);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v165 = l.v132;
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = (0_i64 as i32);
            l.v169 = (l.v167.wrapping_add(4_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v170 = 0_i64;
            l.v171 = (0_i64 as i32);
            l.v172 = (0_i64 as u32);
            l.v173 = l.v165;
            l.v174 = l.v160;
            return Some(if (((l.v125 as i64).wrapping_sub(l.v165)) < 3_i64) { 102 } else { 103 });
        }
        102 => {
            l.v173 = l.v159;
            // function_1b97a0((int64_t *)&v125, v165, 3, 4, 4);
            l.v174 = 0_i64;
            return Some(103);
        }
        103 => {
            l.v175 = l.v173;
            l.v176 = 0_i64;
            // *(int32_t *)(v176 + 4) = *(int32_t *)(v166 + v169);
            // *(int32_t *)(v176 + 8) = v168;
            // *(int32_t *)(v176 + 12) = v172;
            l.v177 = (l.v175.wrapping_add(3_i64));
            l.v178 = l.v177;
            return Some(if (l.v129 != l.v126) { 104 } else { 107 });
        }
        104 => {
            return Some(if (((l.v125 as i64).wrapping_sub(l.v177)) < 3_i64) { 105 } else { 106 });
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v179 = 0_i64;
            // *(int32_t *)(v179 + 4) = v168;
            // *(int32_t *)(v179 + 8) = v171;
            // *(int32_t *)(v179 + 12) = v172;
            l.v178 = (l.v175.wrapping_add(6_i64));
            return Some(107);
        }
        107 => {
            l.v180 = (l.v172 as i64);
            l.v181 = l.v174;
            l.v182 = l.v178;
            l.v138 = l.v182;
            l.v136 = l.v180;
            l.v137 = l.v182;
            l.v135 = l.v181;
            return Some(108);
        }
        108 => {
            return Some(if (l.v78 != l.v162) { 109 } else { 125 });
        }
        109 => {
            l.v160 = l.v181;
            l.v161 = l.v162;
            l.v162 = (l.v161.wrapping_add(1_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v163 = 0_i64;
            l.v48 = l.v163;
            l.v39 = l.v180;
            l.v31 = l.v160;
            l.v34 = l.v3;
            l.v24 = l.v162;
            return Some(if (l.v162 >= l.v163) { 110 } else { 112 });
        }
        110 => {
            return Some(155);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v164 = (0_i64 as u64);
            l.v20 = l.v162;
            l.v36 = (l.v164 as i64);
            l.v46 = l.v163;
            l.v42 = l.v180;
            l.v49 = l.v161;
            l.v32 = l.v160;
            return Some(if (l.v161 >= (l.v164 as i64)) { 113 } else { 115 });
        }
        113 => {
            return Some(148);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v37 = (l.v164 as i64);
            l.v47 = l.v163;
            l.v43 = l.v180;
            l.v50 = l.v162;
            l.v29 = l.v160;
            return Some(if (l.v162 >= (l.v164 as i64)) { 116 } else { 118 });
        }
        116 => {
            return Some(150);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v165 = l.v182;
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = (0_i64 as i32);
            l.v169 = (l.v167.wrapping_add(4_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v170 = 0_i64;
            l.v171 = (0_i64 as i32);
            l.v172 = (0_i64 as u32);
            l.v173 = l.v165;
            l.v174 = l.v160;
            return Some(if (((l.v125 as i64).wrapping_sub(l.v165)) < 3_i64) { 119 } else { 120 });
        }
        119 => {
            l.v173 = l.v182;
            // function_1b97a0((int64_t *)&v125, v165, 3, 4, 4);
            l.v174 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c11be0_part3(l: &mut LocalsC11BE0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v175 = l.v173;
            l.v176 = 0_i64;
            // *(int32_t *)(v176 + 4) = *(int32_t *)(v166 + v169);
            // *(int32_t *)(v176 + 8) = v168;
            // *(int32_t *)(v176 + 12) = v172;
            l.v177 = (l.v175.wrapping_add(3_i64));
            l.v178 = l.v177;
            return Some(if (l.v129 != l.v126) { 121 } else { 124 });
        }
        121 => {
            return Some(if (((l.v125 as i64).wrapping_sub(l.v177)) < 3_i64) { 122 } else { 123 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v179 = 0_i64;
            // *(int32_t *)(v179 + 4) = v168;
            // *(int32_t *)(v179 + 8) = v171;
            // *(int32_t *)(v179 + 12) = v172;
            l.v178 = (l.v175.wrapping_add(6_i64));
            return Some(124);
        }
        124 => {
            l.v180 = (l.v172 as i64);
            l.v181 = l.v174;
            l.v182 = l.v178;
            l.v138 = l.v182;
            l.v136 = l.v180;
            l.v137 = l.v182;
            l.v135 = l.v181;
            return Some(108);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v183 = l.v138;
            l.v127 = l.v183;
            l.v128 = l.v137;
            return Some(if (l.v135 == l.v3) { 127 } else { 133 });
        }
        127 => {
            // *(int64_t *)(v77 + 248) = v86;
            // __asm_movups(*(int128_t *)(v77 + 232), __asm_movups_92(0));
            l.v184 = (0_i64 as i128);
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int128_t *)(v77 + 256) = (int128_t)__asm_movaps(v184);
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(v77 + 272) = v183;
            // *(int64_t *)(v77 + 280) = 0;
            // field: Frame::fog ([f32; 4] @ +288) | *(int64_t *)(v77 + 288) = 4;
            l.v185 = (0_i64 as i128);
            // __asm_movups(*(int128_t *)(v77 + 296), v185);
            // *(int64_t *)(v77 + 184) = -1;
            // *(int64_t *)(v77 + 312) = 1;
            // field: SceneNode::dirty_flags (u8 @ +320) | *(int128_t *)(v77 + 320) = (int128_t)__asm_movaps(v185);
            // field: Frame::shadow ([f32; 4] @ +352) | *(int32_t *)(v77 + 352) = 0;
            // field: CFrag::base ([f32; 3] @ +208) | *(int64_t *)(v77 + 208) = -1;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int64_t *)(v77 + 336) = 8;
            // *(int64_t *)(v77 + 344) = 0;
            // *(char *)(v77 + 356) = 0;
            l.result = l.v183;
            return Some(if ((l.v55 as i64) == 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(157);
        }
        129 => {
            return Some(132);
        }
        130 => {
            l.v35 = l.v183;
            l.v27 = l.v80;
            l.v28 = (l.v56.wrapping_add(8_i64));
            return Some(162);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v129 = l.v135;
            l.v130 = l.v136;
            l.v131 = (l.v129.wrapping_add(1_i64));
            l.v44 = l.v45;
            l.v53 = ((l.v55 as i64) as i32);
            l.v38 = l.v130;
            l.v30 = l.v131;
            l.v33 = l.v3;
            l.v21 = l.v56;
            return Some(40);
        }
        134 => {
            return Some(152);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            panic!("allocation failed");
            l.v44 = l.v17;
            l.v53 = ((l.v52 as i64) as i32);
            l.v38 = l.v18;
            l.v30 = l.v19;
            l.v33 = l.v186;
            l.v21 = l.v187;
            return Some(152);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v75 = ((l.v74 as i64) as i128);
            l.v71 = ((l.v70 as i64) as i128);
            l.v194 = (0_i64 as i128);
            // *(int32_t *)(v26 + 4) = (int32_t)__asm_movss_96(v65);
            // *(int32_t *)(v26 + 8) = (int32_t)__asm_movss_96(__asm_movss(v59));
            // *(int32_t *)(v26 + 12) = (int32_t)__asm_movss_96(v66);
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v26 + 16) = (int32_t)__asm_movss_96(v71);
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v26 + 20) = (int32_t)__asm_movss_96(v75);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int32_t *)(v26 + 24) = (int32_t)__asm_movss_96(v67);
            // *(int32_t *)(v26 + 28) = (int32_t)__asm_movss_96(v194);
            // field: Material::uv0 ([f32; 4] @ +32) | *(int32_t *)(v26 + 32) = (int32_t)__asm_movss_96(__asm_movss(v60));
            l.v195 = (0_i64 as i128);
            // field: MeshOut::flags (u32 @ +36) | __asm_movups(*(int128_t *)(v26 + 36), v195);
            return Some(if (l.v41 == (l.v51 as i64)) { 140 } else { 141 });
        }
        140 => {
            // function_178920(v58);
            return Some(141);
        }
        141 => {
            // *(int32_t *)(4 * v41 + (int64_t)mem3) = (int32_t)(v41 + v25);
            l.v196 = (l.v41.wrapping_add(1_i64));
            l.v64 = ((l.v195 as i64) as i128);
            l.v69 = ((l.v71 as i64) as i128);
            l.v73 = ((l.v75 as i64) as i128);
            l.v40 = l.v196;
            l.v22 = l.v23;
            // v26 += 48;
            return Some(if (l.v57 == l.v196) { 142 } else { 144 });
        }
        142 => {
            return Some(30);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(15);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v197 = 0_i64;
            l.v198 = 0_i64;
            l.v199 = 0_i64;
            l.v200 = 0_i64;
            l.v201 = 0_i64;
            // function_193520((int64_t)&v5);
            l.v202 = (0_i64 as i128);
            l.v203 = (0_i64 as i128);
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v66 = ((l.v205 as i64) as i128);
            l.v67 = ((l.v204 as i64) as i128);
            l.v70 = ((l.v203 as i64) as i128);
            l.v74 = ((l.v202 as i64) as i128);
            l.v23 = (l.v5 as i64);
            return Some(139);
        }
        147 => {
            return Some(148);
        }
        148 => {
            panic!("index out of bounds");
            l.v37 = l.v206;
            l.v47 = l.v46;
            l.v43 = l.v42;
            l.v50 = l.v20;
            l.v29 = l.v32;
            return Some(150);
        }
        149 => {
            return Some(150);
        }
        150 => {
            panic!("index out of bounds");
            l.v17 = l.v45;
            l.v52 = ((l.v55 as i64) as i32);
            l.v18 = l.v43;
            l.v19 = l.v29;
            l.v186 = l.v3;
            l.v187 = l.v56;
            return Some(137);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v188 = l.v30;
            l.v189 = 0_i64;
            l.v48 = l.v189;
            l.v39 = l.v38;
            l.v31 = l.v188;
            l.v34 = l.v33;
            l.v24 = 1_i64;
            return Some(if (l.v189 >= 2_i64) { 153 } else { 154 });
        }
        153 => {
            panic!("index out of bounds");
            l.v48 = l.v189;
            l.v39 = l.v38;
            l.v31 = l.v188;
            l.v34 = l.v33;
            l.v24 = 1_i64;
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v190 = l.v48;
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (l.v6 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            l._ret = l.result;
            return None;
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xc11be0 | source=crates/kr-render/src/geom.rs:152 | blocks=160..174
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c11be0_part4(l: &mut LocalsC11BE0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.mem.clear();
            l._ret = 0_i64;
            return None;
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v191 = l.v28;
            l.v192 = l.v35;
            return Some(if (0_i64 == 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(168);
        }
        164 => {
            return Some(167);
        }
        165 => {
            // free((int64_t *)*(int64_t *)v191);
            l.v192 = 0_i64;
            return Some(168);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v193 = (l.v27.wrapping_sub(1_i64));
            l.v35 = l.v192;
            l.v27 = l.v193;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v28 = (l.v191.wrapping_add(24_i64));
            l.result = l.v192;
            return Some(if (l.v193 == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(157);
        }
        170 => {
            return Some(173);
        }
        171 => {
            return Some(162);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc11be0 | size=2413B | source=crates/kr-render/src/geom.rs:152
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:150 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c11be0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64 {
    let mut l = LocalsC11BE0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: 0_i64,
        result: 0_i64,
        size: 0_i64,
        size2: 0_i32,
        v1: 0_i128,
        v10: 0_i32,
        v100: 0_i32,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_i128,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i32,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i64,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i128,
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
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_u32,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i32,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_u32,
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
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i64,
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
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i128,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i32,
        v53: 0_i32,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i32,
        v6: 0_i64,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i32,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i32,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i32,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c11be0_part0(&mut l, _pc),
            1 => sub_c11be0_part1(&mut l, _pc),
            2 => sub_c11be0_part2(&mut l, _pc),
            3 => sub_c11be0_part3(&mut l, _pc),
            4 => sub_c11be0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc16d60 | source=crates/kr-render/src/geom.rs:204 | blocks=132 | chunks=4
#[allow(dead_code)]
struct LocalsC16D60 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    result: i64,
    result2: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i32,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i32,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i32,
    v119: u32,
    v12: i128,
    v120: i32,
    v121: i64,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i32,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i128,
    v134: i128,
    v135: i32,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i128,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i32,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i128,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i32,
    v154: i64,
    v155: i32,
    v156: i32,
    v157: i32,
    v158: i128,
    v159: i128,
    v16: i128,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: i128,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i128,
    v176: i128,
    v177: i32,
    v178: i32,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i128,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i32,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i128,
    v194: i128,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i128,
    v200: i128,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i128,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i32,
    v210: i64,
    v211: i64,
    v212: i128,
    v213: i128,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i128,
    v219: i64,
    v22: u32,
    v220: i64,
    v221: i64,
    v222: i128,
    v223: i128,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i128,
    v229: i64,
    v23: i128,
    v230: i64,
    v231: i64,
    v232: i128,
    v233: i128,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i32,
    v240: i64,
    v241: i128,
    v242: i128,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i32,
    v250: i128,
    v251: i128,
    v252: i128,
    v253: i128,
    v26: i128,
    v27: i128,
    v28: i32,
    v29: i32,
    v3: i64,
    v30: i32,
    v31: i64,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i32,
    v45: i32,
    v46: i32,
    v47: i64,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i128,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i64,
    v64: i128,
    v65: i64,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i128,
    v70: i64,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i32,
    v8: i32,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: i64,
    v89: i32,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xc16d60 | source=crates/kr-render/src/geom.rs:204 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c16d60_part0(l: &mut LocalsC16D60, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v7 = ((l.v6 as i64) as i128);
            // __asm_movss_96(v7);
            // __asm_movss_96(v6);
            l.v8 = (0_i64 as i32);
            // __asm_movss_96(v6);
            l.v9 = 0_i64;
            l.v10 = 0_i64;
            l.v11 = (0_i64 as i32);
            // __asm_movss_96(v6);
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i32);
            // __asm_movss_96(v12);
            l.v14 = (0_i64 as i128);
            l.v15 = (0_i64 as i128);
            l.v16 = (0_i64 as i128);
            l.v17 = 0_i64;
            l.v18 = 0_i64;
            l.v19 = (0_i64 as i32);
            l.v20 = (0_i64 as i128);
            l.v21 = (0_i64 as i32);
            // __asm_xorps(v7, v7);
            l.v22 = (l.a3 as u32);
            l.v23 = (0_i64 as i128);
            l.v24 = (0_i64 as i32);
            l.v25 = (0_i64 as i32);
            l.v26 = (0_i64 as i128);
            // __asm_xorps(v23, v23);
            l.v27 = (0_i64 as i128);
            l.v28 = (0_i64 as i32);
            l.v29 = (0_i64 as i32);
            l.v30 = (0_i64 as i32);
            l.v31 = 0_i64;
            l.v33 = 0_i64;
            l.v34 = 0_i64;
            l.v35 = ((l.v27 as i64) as i128);
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            return Some(1);
        }
        1 => {
            return Some(if true { 2 } else { 26 });
        }
        2 => {
            l.v63 = l.v37;
            l.v64 = ((l.v35 as i64) as i128);
            l.v65 = l.v34;
            l.v32 = (0_i64 as i128);
            // __asm_xorps(v64, v64);
            l.v66 = (0_i64 as i128);
            l.v44 = (0_i64 as i32);
            l.v67 = (0_i64 as i128);
            l.v45 = (0_i64 as i32);
            l.v46 = (0_i64 as i32);
            l.v50 = ((l.v67 as i64) as i128);
            l.v55 = ((l.v68 as i64) as i128);
            l.v59 = ((l.v69 as i64) as i128);
            l.v38 = 0_i64;
            l.v39 = (l.v14 as i64);
            l.v41 = 0_i64;
            return Some(3);
        }
        3 => {
            return Some(if true { 4 } else { 19 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v42 = l.v41;
            l.v70 = l.v39;
            l.v71 = ((l.v50 as i64) as i128);
            // __asm_xorps(v71, v71);
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v47 = 0_i64;
            // sincosf(&v74, &v75, __asm_addss_106(__asm_mulss_103(v73, v72), v8));
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            // __asm_xorps(v76, v76);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i32);
            return Some(if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v79 as i64).wrapping_rem(_d) } })) { 6 } else { 12 });
        }
        6 => {
            l.v80 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v51 = ((l.v82 as i64) as i128);
            l.v53 = ((l.v48 as i64) as i128);
            l.v54 = ((l.v49 as i64) as i128);
            l.v56 = ((l.v80 as i64) as i128);
            l.v60 = ((l.v81 as i64) as i128);
            l.v40 = l.v70;
            l.v52 = ((l.v82 as i64) as i128);
            l.v58 = ((l.v80 as i64) as i128);
            l.v62 = ((l.v81 as i64) as i128);
            return Some(if ((l.v42.wrapping_add(l.v65)) != l.v70) { 7 } else { 9 });
        }
        7 => {
            return Some(86);
        }
        8 => {
            return Some(11);
        }
        9 => {
            return Some(93);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(18);
        }
        12 => {
            l.v83 = ((l.v59 as i64) as i128);
            l.v84 = ((l.v55 as i64) as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            l.v51 = ((l.v87 as i64) as i128);
            l.v53 = ((l.v48 as i64) as i128);
            l.v54 = ((l.v49 as i64) as i128);
            l.v56 = ((l.v85 as i64) as i128);
            l.v60 = ((l.v86 as i64) as i128);
            l.v40 = l.v70;
            l.v52 = ((l.v87 as i64) as i128);
            l.v58 = ((l.v85 as i64) as i128);
            l.v62 = ((l.v86 as i64) as i128);
            return Some(if ((l.v42.wrapping_add(l.v65)) == l.v70) { 13 } else { 15 });
        }
        13 => {
            return Some(93);
        }
        14 => {
            return Some(17);
        }
        15 => {
            return Some(86);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(3);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if (l.v63 == l.v17) { 21 } else { 22 });
        }
        21 => {
            // function_1baee0(&v17);
            return Some(22);
        }
        22 => {
            l.v34 = (l.v42.wrapping_add((l.v65.wrapping_add(1_i64))));
            l.v37 = (l.v63.wrapping_add(1_i64));
            l.v35 = (0_i64 as i128);
            l.v88 = 0_i64;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v88 + 24) = v43;
            // __asm_movups(*(int128_t *)(v88 + 8), v35);
            l.v68 = ((l.v57 as i64) as i128);
            l.v69 = ((l.v61 as i64) as i128);
            l.v36 = 0_i64;
            return Some(if (l.v37 == l.v31) { 23 } else { 25 });
        }
        23 => {
            return Some(26);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(1);
        }
        26 => {
            l.v89 = (l.v18 as i32);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            // __asm_ucomiss(v92, v91);
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = 0_i64;
            l.v96 = 0_i64;
            l.v97 = 0_i64;
            l.v98 = l.v93;
            l.v99 = 0_i64;
            return Some(if (l.v94 != 0_i64) { 27 } else { 84 });
        }
        27 => {
            l.v128 = 0_i64;
            l.v129 = l.v94;
            l.v130 = (l.v128.wrapping_sub(24_i64));
            l.v131 = (l.v128.wrapping_sub(48_i64));
            l.v132 = l.v10;
            l.v133 = ((l.v91 as i64) as i128);
            l.v134 = ((l.v92 as i64) as i128);
            l.v135 = (0_i64 as i32);
            l.v136 = l.v93;
            l.v102 = 0_i64;
            l.v137 = 0_i64;
            l.v138 = l.v137;
            l.v139 = l.v136;
            l.v140 = l.v102;
            return Some(28);
        }
        28 => {
            return Some(if (l.v102 < l.v137) { 29 } else { 82 });
        }
        29 => {
            l.v116 = (l.v102.wrapping_add(1_i64));
            l.v141 = l.v137;
            l.v142 = l.v136;
            l.v143 = l.v116;
            return Some(if (l.v116 >= l.v137) { 30 } else { 32 });
        }
        30 => {
            l.v111 = l.v141;
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v109 = l.v129;
            l.v110 = l.v137;
            l.v105 = l.v136;
            l.v103 = l.v116;
            return Some(if (l.v116 >= l.v129) { 33 } else { 35 });
        }
        33 => {
            return Some(96);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v144 = ((l.v135 as i64) as i32);
            l.v145 = ((l.v134 as i64) as i128);
            l.v146 = ((l.v133 as i64) as i128);
            l.v147 = l.v132;
            l.v148 = l.v131;
            l.v149 = l.v130;
            l.v150 = 0_i64;
            l.v151 = 0_i64;
            l.v152 = 0_i64;
            l.v153 = (0_i64 as i32);
            l.v154 = 0_i64;
            l.v155 = (0_i64 as i32);
            // __asm_ucomiss(__asm_movss(v19), v146);
            l.v156 = (0_i64 as i32);
            l.v157 = ((l.v144 as i64) as i32);
            l.v158 = ((l.v145 as i64) as i128);
            l.v159 = ((l.v146 as i64) as i128);
            l.v160 = l.v151;
            l.v161 = l.v147;
            l.v162 = l.v136;
            l.v163 = l.v149;
            return Some(if (l.v116 > l.v129) { 36 } else { 39 });
        }
        36 => {
            l.v164 = (l.v144 as i64);
            l.v165 = ((l.v145 as i64) as i128);
            l.v166 = ((l.v146 as i64) as i128);
            l.v167 = l.v151;
            l.v168 = l.v147;
            l.v169 = l.v136;
            l.v170 = l.v149;
            return Some(if (((l.v15 as i64).wrapping_sub(l.v164)) < 3_i64) { 37 } else { 38 });
        }
        37 => {
            // function_1b97a0((int64_t *)&v15, v164, 3, 4, 4);
            l.v166 = (0_i64 as i128);
            l.v165 = (0_i64 as i128);
            l.v167 = 4_i64;
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            l.v170 = 0_i64;
            return Some(38);
        }
        38 => {
            l.v159 = ((l.v166 as i64) as i128);
            l.v171 = 0_i64;
            // *(int32_t *)(v171 + 4) = *(int32_t *)(v150 + v152);
            // *(int32_t *)(v171 + 8) = v153;
            // *(int32_t *)(v171 + 12) = v156;
            l.v157 = (((l.v144 as i64).wrapping_add(3_i64)) as i32);
            l.v158 = ((l.v165 as i64) as i128);
            l.v160 = l.v167;
            l.v161 = l.v168;
            l.v162 = l.v169;
            l.v163 = l.v170;
            return Some(39);
        }
        39 => {
            l.v172 = l.v163;
            l.v173 = l.v162;
            l.v174 = l.v161;
            l.v175 = ((l.v159 as i64) as i128);
            l.v176 = ((l.v158 as i64) as i128);
            l.v177 = ((l.v157 as i64) as i32);
            l.v178 = ((l.v177 as i64) as i32);
            l.v179 = ((l.v176 as i64) as i128);
            l.v180 = ((l.v175 as i64) as i128);
            l.v181 = l.v160;
            l.v182 = l.v174;
            l.v183 = l.v173;
            return Some(if (l.v173 != 0_i64) { 40 } else { 71 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xc16d60 | source=crates/kr-render/src/geom.rs:204 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c16d60_part1(l: &mut LocalsC16D60, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v184 = (l.v177 as i64);
            l.v185 = ((l.v15 as i64).wrapping_sub(l.v184));
            l.v186 = ((l.v176 as i64) as i128);
            l.v187 = ((l.v175 as i64) as i128);
            l.v188 = l.v185;
            l.v189 = l.v174;
            l.v190 = l.v173;
            return Some(if (l.v185 < 3_i64) { 41 } else { 42 });
        }
        41 => {
            // function_1b97a0((int64_t *)&v15, v184, 3, 4, 4);
            l.v187 = (0_i64 as i128);
            l.v186 = (0_i64 as i128);
            l.v188 = 4_i64;
            l.v189 = 0_i64;
            l.v190 = 0_i64;
            return Some(42);
        }
        42 => {
            l.v191 = l.v190;
            l.v192 = l.v189;
            l.v193 = ((l.v187 as i64) as i128);
            l.v194 = ((l.v186 as i64) as i128);
            l.v195 = (l.v184.wrapping_add(3_i64));
            l.v196 = 0_i64;
            // *(int32_t *)(v196 + 4) = v153;
            // *(int32_t *)(v196 + 8) = v155;
            // *(int32_t *)(v196 + 12) = v156;
            l.v178 = (l.v195 as i32);
            l.v179 = ((l.v194 as i64) as i128);
            l.v180 = ((l.v193 as i64) as i128);
            l.v181 = l.v188;
            l.v182 = l.v192;
            l.v183 = l.v191;
            return Some(if ((l.v22 as i64) >= 2_i64) { 43 } else { 70 });
        }
        43 => {
            l.v197 = 0_i64;
            return Some(if (l.v102 >= l.v197) { 44 } else { 46 });
        }
        44 => {
            return Some(95);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 69 });
        }
        48 => {
            l.v104 = (0_i64 as u64);
            l.v117 = ((l.v104 as i64).wrapping_add(72_i64));
            l.v199 = 0_i64;
            l.v138 = l.v199;
            l.v139 = l.v191;
            l.v140 = l.v116;
            return Some(if (l.v102 >= l.v199) { 49 } else { 51 });
        }
        49 => {
            return Some(83);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v141 = l.v199;
            return Some(if (l.v116 >= l.v199) { 52 } else { 54 });
        }
        52 => {
            l.v111 = l.v141;
            panic!("index out of bounds");
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v109 = l.v197;
            l.v110 = l.v199;
            l.v105 = l.v191;
            l.v103 = l.v116;
            return Some(if (l.v116 >= l.v197) { 55 } else { 57 });
        }
        55 => {
            return Some(96);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v200 = ((l.v193 as i64) as i128);
            l.v201 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64)
            l.v202 = 0_i64;
            l.v118 = (0_i64 as i32);
            l.v119 = (0_i64 as u32);
            l.v120 = (0_i64 as i32);
            l.v203 = ((l.v194 as i64) as i128);
            l.v204 = ((l.v200 as i64) as i128);
            l.v205 = l.v195;
            l.v206 = l.v192;
            l.v207 = l.v191;
            l.v208 = l.v148;
            l.v209 = l.v172;
            return Some(if (((l.v15 as i64).wrapping_sub(l.v195)) < 3_i64) { 58 } else { 59 });
        }
        58 => {
            // function_1b97a0((int64_t *)&v15, v195, 3, 4, 4);
            l.v204 = (0_i64 as i128);
            l.v203 = (0_i64 as i128);
            l.v205 = 0_i64;
            l.v206 = 0_i64;
            l.v207 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v191.wrapping_rem(_d) } });
            l.v208 = 0_i64;
            l.v209 = 0_i64;
            return Some(59);
        }
        59 => {
            l.v101 = l.v209;
            l.v198 = l.v208;
            l.v108 = l.v207;
            l.v113 = l.v206;
            l.v127 = ((l.v204 as i64) as i128);
            l.v124 = ((l.v203 as i64) as i128);
            l.v210 = 0_i64;
            // *(int32_t *)(v210 + 4) = *(int32_t *)(v201 + v152);
            // *(int32_t *)(v210 + 8) = v118;
            // *(int32_t *)(v210 + 12) = v120;
            l.v121 = (l.v205.wrapping_add(3_i64));
            return Some(if (l.v198 != (l.v104 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(98);
        }
        61 => {
            return Some(68);
        }
        62 => {
            // __asm_ucomiss(v124, v127);
            l.v115 = l.v121;
            l.v123 = ((l.v124 as i64) as i128);
            l.v126 = ((l.v127 as i64) as i128);
            l.v112 = l.v113;
            l.v106 = l.v108;
            l.v100 = l.v101;
            return Some(if (l.v198 > (l.v104 as i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(98);
        }
        64 => {
            return Some(67);
        }
        65 => {
            return Some(102);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(47);
        }
        69 => {
            l.v178 = (l.v211 as i32);
            l.v179 = ((l.v212 as i64) as i128);
            l.v180 = ((l.v213 as i64) as i128);
            l.v181 = (l.v119 as i64);
            l.v182 = l.v214;
            l.v183 = l.v107;
            l.v215 = l.v198;
            l.v217 = l.v216;
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v132 = l.v182;
            l.v125 = ((l.v180 as i64) as i128);
            l.v218 = ((l.v179 as i64) as i128);
            l.v114 = ((l.v178 as i64) as i32);
            return Some(if (l.v116 == l.v132) { 72 } else { 78 });
        }
        72 => {
            l.v122 = ((l.v218 as i64) as i128);
            return Some(if ((l.v16 as i64) == 0_i64) { 73 } else { 75 });
        }
        73 => {
            // function_1936e0((int64_t *)&v16);
            l.v122 = (0_i64 as i128);
            return Some(110);
        }
        74 => {
            return Some(77);
        }
        75 => {
            return Some(110);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v129 = 0_i64;
            l.v130 = l.v172;
            l.v131 = l.v148;
            l.v133 = ((l.v125 as i64) as i128);
            l.v134 = ((l.v218 as i64) as i128);
            l.v135 = ((l.v114 as i64) as i32);
            l.v95 = l.v116;
            l.v96 = l.v129;
            l.v97 = l.v181;
            l.v98 = l.v183;
            l.v99 = l.v116;
            return Some(if (l.v116 >= l.v129) { 79 } else { 81 });
        }
        79 => {
            return Some(95);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xc16d60 | source=crates/kr-render/src/geom.rs:204 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c16d60_part2(l: &mut LocalsC16D60, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v136 = l.v183;
            l.v102 = l.v116;
            l.v137 = 0_i64;
            l.v138 = l.v137;
            l.v139 = l.v136;
            l.v140 = l.v102;
            return Some(28);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v219 = l.v138;
            panic!("index out of bounds");
            l.v95 = l.v102;
            l.v96 = l.v220;
            l.v97 = l.v219;
            l.v98 = l.v139;
            l.v99 = l.v140;
            return Some(84);
        }
        84 => {
            return Some(95);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v61 = ((l.v60 as i64) as i128);
            l.v57 = ((l.v56 as i64) as i128);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v90 = (0_i64 as i128);
            l.v243 = 0_i64;
            l.v244 = 0_i64;
            // *(int32_t *)(v244 - 28) = (int32_t)v243;
            // *(int32_t *)(v244 - 24) = (int32_t)__asm_movss_96(__asm_movss(v46));
            // *(int32_t *)(v244 - 20) = (int32_t)__asm_movss_96(v90);
            // *(int32_t *)(v244 - 16) = (int32_t)__asm_movss_96(v57);
            // *(int32_t *)(v244 - 12) = (int32_t)__asm_movss_96(v61);
            // *(int32_t *)(v244 - 8) = (int32_t)__asm_movss_96(v51);
            // *(int32_t *)(v244 - 4) = (int32_t)__asm_movss_96(__asm_movss((int32_t)v47));
            // *(int32_t *)v244 = (int32_t)__asm_movss_96(__asm_movss(v45));
            // __asm_movups(*(int128_t *)(v244 + 4), __asm_movaps_93(g79));
            return Some(if (l.v42 == (l.v32 as i64)) { 87 } else { 88 });
        }
        87 => {
            // function_178920(v33);
            return Some(88);
        }
        88 => {
            // *(int32_t *)(4 * v42 + 4) = (int32_t)(v42 + v36);
            l.v43 = (l.v42.wrapping_add(1_i64));
            l.v50 = ((l.v51 as i64) as i128);
            l.v55 = ((l.v57 as i64) as i128);
            l.v59 = ((l.v61 as i64) as i128);
            // v38 += 12;
            l.v39 = l.v40;
            l.v41 = l.v43;
            return Some(if ((l.v9.wrapping_add(1_i64)) == l.v43) { 89 } else { 91 });
        }
        89 => {
            return Some(20);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(5);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v245 = 0_i64;
            l.v246 = 0_i64;
            l.v247 = 0_i64;
            l.v248 = 0_i64;
            l.v249 = 0_i64;
            // function_193520((int64_t)&v14);
            l.v250 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            l.v253 = (0_i64 as i128);
            l.v51 = ((l.v252 as i64) as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = ((l.v253 as i64) as i128);
            l.v56 = ((l.v251 as i64) as i128);
            l.v60 = ((l.v250 as i64) as i128);
            l.v40 = (l.v14 as i64);
            return Some(86);
        }
        94 => {
            return Some(95);
        }
        95 => {
            panic!("index out of bounds");
            l.v109 = l.v221;
            l.v110 = l.v97;
            l.v105 = l.v98;
            l.v103 = l.v99;
            return Some(96);
        }
        96 => {
            panic!("index out of bounds");
            l.v111 = l.v110;
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v222 = ((l.v124 as i64) as i128);
            l.v223 = ((l.v127 as i64) as i128);
            l.v224 = l.v121;
            l.v225 = l.v113;
            l.v226 = l.v108;
            l.v227 = l.v101;
            return Some(if (((l.v15 as i64).wrapping_sub(l.v121)) < 3_i64) { 99 } else { 100 });
        }
        99 => {
            // function_1b97a0((int64_t *)&v15, v121, 3, 4, 4);
            l.v228 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v223 = ((l.v228 as i64) as i128);
            l.v224 = 0_i64;
            l.v225 = 0_i64;
            l.v226 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v108.wrapping_rem(_d) } });
            l.v227 = 0_i64;
            return Some(100);
        }
        100 => {
            l.v229 = 0_i64;
            // *(int32_t *)(v229 + 4) = v118;
            // *(int32_t *)(v229 + 8) = v119;
            // *(int32_t *)(v229 + 12) = v120;
            l.v115 = (l.v224.wrapping_add(3_i64));
            l.v123 = ((l.v222 as i64) as i128);
            l.v126 = ((l.v223 as i64) as i128);
            l.v112 = l.v225;
            l.v106 = l.v226;
            l.v100 = l.v227;
            return Some(102);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v107 = l.v106;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v230 = ((l.v104 as i64).wrapping_add(24_i64));
            return Some(if (l.v100 == l.v230) { 103 } else { 105 });
        }
        103 => {
            return None;
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v231 = 0_i64;
            return Some(if (l.v102 >= l.v231) { 106 } else { 108 });
        }
        106 => {
            l.v95 = l.v102;
            l.v96 = l.v231;
            l.v97 = (l.v119 as i64);
            l.v98 = l.v107;
            l.v99 = l.v116;
            return Some(95);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return None;
        }
        109 => {
            return Some(110);
        }
        110 => {
            // *(int32_t *)4 = 0;
            // *(int32_t *)8 = v114;
            // *(int32_t *)12 = 0;
            return Some(if (l.a4 != 0_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(116);
        }
        112 => {
            return Some(115);
        }
        113 => {
            l.v232 = (0_i64 as i128);
            // __asm_ucomiss(__asm_movss(v19), v232);
            // __asm_ucomiss(v122, v232);
            return Some(116);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            // *(int64_t *)(a1 + 248) = v34;
            // __asm_movups(*(int128_t *)(a1 + 232), __asm_movups_92(0));
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int128_t *)(a1 + 256) = (int128_t)__asm_movaps(__asm_movups_92(0));
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(a1 + 272) = (int64_t)v114;
            // *(int64_t *)(a1 + 296) = 1;
            l.v233 = (0_i64 as i128);
            // __asm_movups(*(int128_t *)(a1 + 280), v233);
            // *(int64_t *)(a1 + 184) = -1;
            // field: Frame::ambient ([f32; 4] @ +304) | *(int64_t *)(a1 + 304) = 0;
            // *(int64_t *)(a1 + 312) = 1;
            // field: SceneNode::dirty_flags (u8 @ +320) | *(int128_t *)(a1 + 320) = (int128_t)__asm_movaps(__asm_xorps(v233, v233));
            // field: Frame::shadow ([f32; 4] @ +352) | *(int32_t *)(a1 + 352) = 0;
            // field: CFrag::base ([f32; 3] @ +208) | *(int64_t *)(a1 + 208) = -1;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int64_t *)(a1 + 336) = 8;
            // *(int64_t *)(a1 + 344) = 0;
            // *(char *)(a1 + 356) = 0;
            l.v234 = 1_i64;
            l.v235 = l.v31;
            l.v236 = 16_i64;
            return Some(118);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v237 = l.v236;
            l.v238 = l.v234;
            return Some(if (0_i64 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(124);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xc16d60 | source=crates/kr-render/src/geom.rs:204 | blocks=120..132
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c16d60_part3(l: &mut LocalsC16D60, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            // free((int64_t *)*(int64_t *)v237);
            l.v238 = 0_i64;
            return Some(124);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v239 = (l.v235.wrapping_sub(1_i64));
            l.v234 = l.v238;
            l.v235 = l.v239;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v236 = (l.v237.wrapping_add(24_i64));
            return Some(if (l.v239 == 0_i64) { 125 } else { 130 });
        }
        125 => {
            return Some(if (l.v17 == 0_i64) { 126 } else { 128 });
        }
        126 => {
            l.result2 = l.v240;
            l._ret = l.result2;
            return None;
        }
        127 => {
            return Some(128);
        }
        128 => {
            // free((int64_t *)8);
            l._ret = 0_i64;
            return None;
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(118);
        }
        131 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc16d60 | size=2843B | source=crates/kr-render/src/geom.rs:204
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:203 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c16d60(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = LocalsC16D60 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i32,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i32,
        v119: 0_u32,
        v12: 0_i128,
        v120: 0_i32,
        v121: 0_i64,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i32,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i32,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i32,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i128,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i32,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_i32,
        v157: 0_i32,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i32,
        v178: 0_i32,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i128,
        v200: 0_i128,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i32,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i128,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i128,
        v229: 0_i64,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i32,
        v240: 0_i64,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i32,
        v250: 0_i128,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i32,
        v29: 0_i32,
        v3: 0_i64,
        v30: 0_i32,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i32,
        v46: 0_i32,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i128,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i32,
        v8: 0_i32,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i32,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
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
            0 => sub_c16d60_part0(&mut l, _pc),
            1 => sub_c16d60_part1(&mut l, _pc),
            2 => sub_c16d60_part2(&mut l, _pc),
            3 => sub_c16d60_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xcd2080 | size=1102B | source=crates/kr-render/src/geom.rs:345
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:345 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cd2080(a1: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    v2 = 0_i64;
    // __asm_movaps_92(__asm_movaps(g326));
    // __asm_movaps_92(__asm_movaps(g294));
    // __asm_movaps_92(__asm_movaps(g302));
    // __asm_movaps_92(__asm_movaps(g300));
    // __asm_movsd_103(__asm_movsd(-0x4080000000000000));
    mem = vec![0u8; (0_i64 as usize).min(65536)];
    if mem.is_empty() {
        panic!("allocation failed");
    }
    v4 = 0_i64;
    v5 = (v2 as i128);
    v6 = (0_i64 as i128);
    v7 = (0_i64 as i128);
    v8 = (0_i64 as i128);
    v9 = ((v7 as i64) as i128);
    v10 = 0_i64;
    v11 = 0_i64;
    // field: Material::extra ([f32; 4] @ +96)
    v12 = (0_i64 as u64);
    while ((v12 as i64) < 6_i64) {
        v13 = 0_i64;
        // field: SceneNode::dirty_flags (u8 @ +320)
        v14 = (0_i64 as i128);
        v15 = (0_i64 as i128);
        v16 = (0_i64 as i128);
        v17 = (0_i64 as i128);
        v18 = (0_i64 as i128);
        v19 = (0_i64 as i128);
        // __asm_xorps(v18, v18);
        v20 = (0_i64 as i128);
        v21 = (0_i64 as i128);
        v22 = (0_i64 as i128);
        v23 = (0_i64 as i128);
        v24 = (0_i64 as i128);
        v25 = (0_i64 as i128);
        v26 = (0_i64 as i128);
        v27 = 0_i64;
        // float32_t v28 = atan2f((float32_t)(int32_t)v26, (float32_t)(int32_t)v25);
        v29 = 0_i64;
        v30 = (0_i64 as i128);
        v31 = (0_i64 as i128);
        v32 = (0_i64 as i128);
        v33 = (0_i64 as i128);
        v34 = (0_i64 as i128);
        // __asm_xorps(v32, v32);
        // float32_t v35 = atan2f((float32_t)(int32_t)v30, (float32_t)(int32_t)__asm_sqrtss(v34));
        v36 = (0_i64 as i128);
        v37 = (0_i64 as i128);
        v38 = (0_i64 as i128);
        v39 = (0_i64 as i128);
        v40 = ((v39 as i64) as i128);
        if (v10 == 24_i64) {
            v41 = 0_i64;
            // function_193520();
            v40 = (0_i64 as i128);
        }
        v42 = 0_i64;
        v43 = 0_i64;
        // *(int32_t *)v43 = (int32_t)v42;
        // __asm_movups_94(*(int128_t *)(v43 + 4), __asm_movaps(v24));
        // field: MeshIn::flags (u32 @ +20) | __asm_movups_94(*(int128_t *)(v43 + 20), v40);
        // field: MeshOut::flags (u32 @ +36) | *(int64_t *)(v43 + 36) = __asm_movsd_103(__asm_movsd((int64_t)g293));
        // field: CSurf::has_normal (bool @ +44) | *(int32_t *)(v43 + 44) = 0x3f800000;
        // v11 += 48;
        v9 = (0_i64 as i128);
        // v10++;
        if (v11 == 0_i64) {
            v44 = (0_i64 as i128);
            // __asm_movups_94(v1, v44);
            v45 = (0_i64 as i128);
            // __asm_movaps_92(v45);
            // __asm_movups_94(v1, v45);
            // __asm_movaps_92(v45);
            // function_c14ca0(&v46);
            return 0_i64;
        }
        // field: Material::extra ([f32; 4] @ +96)
        v12 = (0_i64 as u64);
    }
    panic!("index out of bounds");
    panic!("allocation failed");
    0_i64
}

// evidence=ida-playable | addr=0xbb9040 | size=784B | source=crates/kr-render/src/geom.rs:363
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:363 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_bb9040(mut a1: i64, mut a2: i64, mut a3: i64) {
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
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: u64 = 0_u64;
    let mut v33: u64 = 0_u64;
    let mut v34: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = ((a2.wrapping_add(34_i64)) as u64);
                _pc = if ((v5 as i64) != 0_i64) { 1 } else { 27 };
            }
            1 => {
                _pc = if ((v5 as i64) >= 192153584101141163_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_16c9a0(&[a1, a2, a3]);
                _pc = 3;
            }
            3 => {
                v18 = (a2.wrapping_add(33_i64));
                v7 = (48_i64.wrapping_mul((v5 as i64)));
                _pc = if ((48_i64.wrapping_mul((v5 as i64))) != 0_i64) { 4 } else { 8 };
            }
            4 => {
                v8 = malloc(&[(48_i64.wrapping_mul((v5 as i64)))]);
                v6 = ((v5 as i64) as u64);
                _pc = if (v8 == 0_i64) { 5 } else { 7 };
            }
            5 => {
                let _ = sub_16c973(&[4_i64, (48_i64.wrapping_mul((v5 as i64)))]);
                _pc = 31;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 9;
            }
            8 => {
                v8 = 0_i64;
                v6 = (0_i64 as u64);
                _pc = 9;
            }
            9 => {
                v19 = (a2.wrapping_add(30_i64));
                v20 = ((a2.wrapping_add(31_i64)) as u64);
                v21 = 0_i64;
                v22 = v8;
                _pc = 10;
            }
            10 => {
                v23 = ((v18.wrapping_add((4_i64.wrapping_mul(v21)))) as u64);
                _pc = if ((v20 as i64) <= (v23 as i64)) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_172658(&[(v23 as i64), (v20 as i64), 0_i64]);
                _pc = 12;
            }
            12 => {
                v24 = (48_i64.wrapping_mul((v23 as i64)));
                v25 = ((v19.wrapping_add(v24)) as i128);
                // field: Material::emissive ([f32; 4] @ +16)
                v26 = ((v19.wrapping_add((v24.wrapping_add(16_i64)))) as i128);
                // field: Material::uv0 ([f32; 4] @ +32)
                let _ = ((v22.wrapping_add(2_i64)), (v19.wrapping_add((v24.wrapping_add(32_i64)))));
                let _ = ((v22.wrapping_add(1_i64)), (v26 as i64));
                let _ = (v22, (v25 as i64));
                v21 = (v21 as i64).wrapping_add(1_i64) as i64;
                v22 = (v22 as i64).wrapping_add(3_i64);
                _pc = if ((v5 as i64) != v21) { 10 } else { 13 };
            }
            13 => {
                v12 = (a2.wrapping_add(37_i64));
                _pc = if (v12 == 0_i64) { 14 } else { 16 };
            }
            14 => {
                v7 = 4_i64;
                v12 = 0_i64;
                _pc = 33;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v34 = v8;
                v33 = ((v6 as i64) as u64);
                v27 = (a2.wrapping_add(36_i64));
                v14 = (12_i64.wrapping_mul(v12));
                v28 = malloc(&[(12_i64.wrapping_mul(v12))]);
                _pc = if (v28 != 0_i64) { 17 } else { 24 };
            }
            17 => {
                v7 = v28;
                v29 = 0_i64;
                v30 = 0_i64;
                v8 = v34;
                _pc = 18;
            }
            18 => {
                _pc = if (v14 == v29) { 19 } else { 21 };
            }
            19 => {
                _pc = 22;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v30 = (v30 as i64).wrapping_add(1_i64) as i64;
                let _ = ((v7.wrapping_add((v29.wrapping_add(8_i64)))), (v27.wrapping_add((v29.wrapping_add(8_i64)))));
                let _ = ((v7.wrapping_add(v29)), (v27.wrapping_add(v29)));
                v29 = (v29 as i64).wrapping_add(12_i64);
                _pc = if (v12 != v30) { 18 } else { 22 };
            }
            22 => {
                v6 = ((v33 as i64) as u64);
                _pc = 33;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = sub_16c973(&[4_i64, v14]);
                _pc = 49;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v6 = ((a2.wrapping_add(31_i64)) as u64);
                v7 = 4_i64;
                v8 = 0_i64;
                _pc = if ((v6 as i64) == 0_i64) { 28 } else { 45 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v12 = (a2.wrapping_add(37_i64));
                _pc = if (v12 == 0_i64) { 30 } else { 35 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v12 = 0_i64;
                _pc = 32;
            }
            32 => {
                v5 = ((v6 as i64) as u64);
                _pc = 33;
            }
            33 => {
                let _ = ((a1.wrapping_add(232_i64)), (v6 as i64));
                // field: CFrag::mpos ([f32; 3] @ +240)
                let _ = ((a1.wrapping_add(240_i64)), v8);
                let _ = ((a1.wrapping_add(248_i64)), (v5 as i64));
                // field: Frame::cam_pos ([f32; 4] @ +256)
                let _ = ((a1.wrapping_add(256_i64)), 0_i64);
                let _ = ((a1.wrapping_add(264_i64)), 4_i64);
                // field: Frame::fog_color ([f32; 4] @ +272)
                let _ = ((a1.wrapping_add(272_i64)), 0_i64);
                let _ = ((a1.wrapping_add(280_i64)), v12);
                // field: Frame::fog ([f32; 4] @ +288)
                let _ = ((a1.wrapping_add(288_i64)), v7);
                let _ = ((a1.wrapping_add(296_i64)), v12);
                let _ = ((a1.wrapping_add(184_i64)), -1_i64);
                // field: Frame::ambient ([f32; 4] @ +304)
                let _ = ((a1.wrapping_add(304_i64)), 0_i64);
                let _ = ((a1.wrapping_add(312_i64)), 1_i64);
                // field: SceneNode::dirty_flags (u8 @ +320)
                let _ = ((a1.wrapping_add(320_i64)), 0_i64);
                // field: Frame::shadow ([f32; 4] @ +352)
                let _ = ((a1.wrapping_add(352_i64)), 0_i64);
                // field: CFrag::base ([f32; 3] @ +208)
                let _ = ((a1.wrapping_add(208_i64)), -1_i64);
                // field: Frame::sun_color ([f32; 4] @ +336)
                let _ = ((a1.wrapping_add(336_i64)), 8_i64);
                let _ = ((a1.wrapping_add(344_i64)), 0_i64);
                let _ = ((a1.wrapping_add(356_i64)), 0_i64);
                return;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v5 = (v8 as u64);
                v32 = ((v6 as i64) as u64);
                v13 = (a2.wrapping_add(36_i64));
                v14 = (12_i64.wrapping_mul(v12));
                v15 = malloc(&[(12_i64.wrapping_mul(v12))]);
                _pc = if (v15 != 0_i64) { 36 } else { 43 };
            }
            36 => {
                v7 = v15;
                v16 = 0_i64;
                v17 = 0_i64;
                v8 = (v5 as i64);
                _pc = 37;
            }
            37 => {
                _pc = if (v14 == v16) { 38 } else { 40 };
            }
            38 => {
                _pc = 41;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v17 = (v17 as i64).wrapping_add(1_i64) as i64;
                let _ = ((v7.wrapping_add((v16.wrapping_add(8_i64)))), (v13.wrapping_add((v16.wrapping_add(8_i64)))));
                let _ = ((v7.wrapping_add(v16)), (v13.wrapping_add(v16)));
                v16 = (v16 as i64).wrapping_add(12_i64);
                _pc = if (v12 != v17) { 37 } else { 41 };
            }
            41 => {
                v6 = ((v32 as i64) as u64);
                _pc = 32;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 25;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                v9 = (a2.wrapping_add(30_i64));
                v5 = ((48_i64.wrapping_mul((v6 as i64))) as u64);
                v10 = malloc(&[(48_i64.wrapping_mul((v6 as i64)))]);
                _pc = if (v10 != 0_i64) { 46 } else { 48 };
            }
            46 => {
                v11 = v10;
                let _ = memcpy(&[v10, v9, (48_i64.wrapping_mul((v6 as i64)))]);
                v8 = v11;
                _pc = 29;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v31 = (sub_16c973(&[4_i64, (v5 as i64)]) as f64);
                let _ = sub_bb9350(&[(v31 as i64)]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0xc1f090 | source=crates/kr-render/src/geom.rs:374 | blocks=90 | chunks=3
#[allow(dead_code)]
struct LocalsC1F090 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    mem: Vec<u8>,
    result: i64,
    size: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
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
    v31: i128,
    v32: i128,
    v33: i64,
    v34: i128,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i128,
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
    v54: u64,
    v55: u64,
    v56: i64,
    v57: i64,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: i64,
    v65: i128,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xc1f090 | source=crates/kr-render/src/geom.rs:374 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c1f090_part0(l: &mut LocalsC1F090, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v10 = 0_i64;
            l.result = 4_i64;
            l.v9 = 0_i64;
            return Some(46);
        }
        2 => {
            return Some(31);
        }
        3 => {
            return Some(if ((l.a3 as i64) != 1_i64) { 4 } else { 28 });
        }
        4 => {
            l.v6 = 0_i64;
            l.v1 = 0_i64;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 21 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v11 = 0_i64;
            l.v12 = 0_i64;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v13 = 0_i64;
            return Some(if (l.v13 == 0_i64) { 8 } else { 14 });
        }
        8 => {
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v16 = 0_i64;
            l.v7 = l.v14;
            l.v3 = l.v16;
            l.v8 = l.v14;
            l.v5 = l.v15;
            return Some(if (l.v16 != 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(39);
        }
        10 => {
            return Some(13);
        }
        11 => {
            return Some(44);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(20);
        }
        14 => {
            l.v17 = 0_i64;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v18 = 0_i64;
            l.v7 = l.v13;
            l.v3 = l.v18;
            l.v8 = l.v13;
            l.v5 = l.v17;
            return Some(if (l.v18 != 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(39);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(44);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(5);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v20 = l.v19;
            l.v4 = l.v21;
            l.v23 = l.v22;
            l.v24 = l.v21;
            l.v2 = l.v22;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_rem(_d) } }) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(52);
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(48);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(30);
        }
        28 => {
            return Some(48);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v27 = (l.v25.wrapping_add(l.v26));
            l.v29 = (l.v28.wrapping_add(8_i64));
            l.result = l.v30;
            l.v9 = l.v27;
            l.v32 = ((l.v31 as i64) as i128);
            l.v33 = l.v27;
            l.v34 = ((l.v31 as i64) as i128);
            l.v36 = l.v35;
            l.v38 = l.v37;
            l.v28 = l.v29;
            return Some(if (l.v29 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(46);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(63);
        }
        36 => {
            return Some(37);
        }
        37 => {
            // memcpy: memcpy((int64_t *)(v46 + 48 * v26), (int64_t *)v44, 48 * (int32_t)v45);
            l.v31 = ((l.v43 as i64) as i128);
            l.v35 = l.v46;
            l.v37 = l.v47;
            l.v25 = l.v45;
            return Some(32);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v62 = (l.v6.wrapping_add(2_i64));
            l.v6 = l.v62;
            l.v1 = (l.v7.wrapping_add((l.v1.wrapping_add(l.v3))));
            return Some(if (0_i64 == l.v62) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xc1f090 | source=crates/kr-render/src/geom.rs:374 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c1f090_part1(l: &mut LocalsC1F090, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(22);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(7);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v7 = l.v8;
            l.v3 = 0_i64;
            return Some(39);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v63 = ((l.v32 as i64) as i128);
            l.v64 = l.a1;
            // *(int64_t *)(v64 + 248) = v9;
            // *(int64_t *)(v64 + 232) = v10;
            // field: CFrag::mpos ([f32; 3] @ +240) | *(int64_t *)(v64 + 240) = result;
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int64_t *)(v64 + 256) = 0;
            // *(int64_t *)(v64 + 264) = 4;
            l.v65 = (0_i64 as i128);
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int128_t *)(v64 + 272) = (int128_t)__asm_movaps(v65);
            // field: Frame::fog ([f32; 4] @ +288) | *(int64_t *)(v64 + 288) = 4;
            // __asm_movups(*(int128_t *)(v64 + 296), v65);
            // *(int64_t *)(v64 + 184) = -1;
            // *(int64_t *)(v64 + 312) = 1;
            // field: SceneNode::dirty_flags (u8 @ +320) | *(int128_t *)(v64 + 320) = (int128_t)__asm_movaps(v65);
            // field: Frame::shadow ([f32; 4] @ +352) | *(int32_t *)(v64 + 352) = 0;
            // field: CFrag::base ([f32; 3] @ +208) | *(int64_t *)(v64 + 208) = -1;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int64_t *)(v64 + 336) = 8;
            // *(int64_t *)(v64 + 344) = 0;
            // *(char *)(v64 + 356) = 0;
            l._ret = l.result;
            return None;
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v66 = 0_i64;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v67 = 0_i64;
            l.v68 = l.v67;
            return Some(if (l.v67 == 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v68 = 0_i64;
            return Some(50);
        }
        50 => {
            l.v2 = l.v68;
            return Some(52);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (l.v2 > 192153584101141162_i64) { 53 } else { 54 });
        }
        53 => {
            panic!("capacity overflow");
            return Some(54);
        }
        54 => {
            l.size = 0_i64;
            l.v30 = 4_i64;
            l.v69 = 0_i64;
            return Some(if (l.size != 0_i64) { 55 } else { 60 });
        }
        55 => {
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            l.v56 = l.size;
            return Some(if l.mem.is_empty() { 56 } else { 59 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            panic!("allocation failed");
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v30 = (l.mem.len() as i64);
            l.v69 = l.v2;
            return Some(60);
        }
        60 => {
            l.v10 = l.v69;
            l.v33 = 0_i64;
            l.v36 = l.v30;
            l.v38 = l.v4;
            l.v28 = l.a2;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 88 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v39 = l.v38;
            l.v40 = l.v36;
            l.v26 = l.v33;
            l.v41 = 0_i64;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v42 = (0_i64 as u64);
            return Some(if ((l.v42 as i64) == 0_i64) { 64 } else { 74 });
        }
        64 => {
            l.v43 = ((l.v34 as i64) as i128);
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            return Some(if (l.v45 > (l.v10.wrapping_sub(l.v26))) { 65 } else { 67 });
        }
        65 => {
            // function_1b97a0(&v10, v26, v45, 4, 48);
            l.v46 = l.v30;
            l.v47 = 48_i64;
            return Some(37);
        }
        66 => {
            return Some(73);
        }
        67 => {
            l.v46 = l.v40;
            l.v47 = l.v39;
            l.v31 = ((l.v43 as i64) as i128);
            l.v35 = l.v40;
            l.v37 = l.v39;
            l.v25 = l.v45;
            return Some(if (l.v45 != 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(37);
        }
        69 => {
            return Some(72);
        }
        70 => {
            return Some(32);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(87);
        }
        74 => {
            l.v48 = 0_i64;
            l.v49 = l.v40;
            l.v50 = l.v39;
            return Some(if ((l.v42 as i64) > (l.v10.wrapping_sub(l.v26))) { 75 } else { 76 });
        }
        75 => {
            // function_1b97a0(&v10, v26, v42, 4, 48);
            l.v49 = l.v30;
            l.v50 = 48_i64;
            return Some(76);
        }
        76 => {
            l.v51 = l.v50;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v52 = 0_i64;
            l.v53 = 0_i64;
            l.v54 = (0_i64 as u64);
            l.v55 = (0_i64 as u64);
            return Some(if ((l.v55 as i64) <= (l.v54 as i64)) { 77 } else { 79 });
        }
        77 => {
            panic!("index out of bounds");
            l.v56 = l.v48;
            return Some(57);
        }
        78 => {
            return Some(79);
        }
        79 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v57 = 0_i64;
            l.v58 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v59 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32) | __asm_movups(*(int128_t *)(v52 + 32), __asm_movups_92(*(int128_t *)(v57 + 32)));
            // field: Material::emissive ([f32; 4] @ +16) | __asm_movups(*(int128_t *)(v52 + 16), v59);
            // __asm_movups(*(int128_t *)v52, v58);
            l.v60 = (l.v53.wrapping_add(1_i64));
            l.v31 = ((l.v58 as i64) as i128);
            l.v35 = l.v49;
            l.v37 = l.v51;
            l.v25 = l.v60;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v61 = (l.v52.wrapping_add(48_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xc1f090 | source=crates/kr-render/src/geom.rs:374 | blocks=80..90
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c1f090_part2(l: &mut LocalsC1F090, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if ((l.v42 as i64) != l.v60) { 81 } else { 85 });
        }
        81 => {
            l.v52 = l.v61;
            l.v53 = l.v60;
            l.v54 = (0_i64 as u64);
            l.v55 = (0_i64 as u64);
            return Some(if ((l.v55 as i64) <= (l.v54 as i64)) { 82 } else { 84 });
        }
        82 => {
            panic!("index out of bounds");
            l.v56 = l.v48;
            return Some(57);
        }
        83 => {
            return Some(84);
        }
        84 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v57 = 0_i64;
            l.v58 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v59 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32) | __asm_movups(*(int128_t *)(v52 + 32), __asm_movups_92(*(int128_t *)(v57 + 32)));
            // field: Material::emissive ([f32; 4] @ +16) | __asm_movups(*(int128_t *)(v52 + 16), v59);
            // __asm_movups(*(int128_t *)v52, v58);
            l.v60 = (l.v53.wrapping_add(1_i64));
            l.v31 = ((l.v58 as i64) as i128);
            l.v35 = l.v49;
            l.v37 = l.v51;
            l.v25 = l.v60;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v61 = (l.v52.wrapping_add(48_i64));
            return Some(80);
        }
        85 => {
            return Some(32);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(61);
        }
        88 => {
            return Some(46);
        }
        89 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc1f090 | size=912B | source=crates/kr-render/src/geom.rs:374
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:374 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c1f090(a1: i64, a2: i64, a3: u64, a4: i64) -> i64 {
    let mut l = LocalsC1F090 {
        a1,
        a2,
        a3,
        a4,
        mem: Vec::new(),
        result: 0_i64,
        size: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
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
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i128,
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
        v54: 0_u64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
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
            0 => sub_c1f090_part0(&mut l, _pc),
            1 => sub_c1f090_part1(&mut l, _pc),
            2 => sub_c1f090_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc25d20 | source=crates/kr-render/src/geom.rs:388 | blocks=116 | chunks=3
#[allow(dead_code)]
struct LocalsC25D20 {
    a1: i64,
    a2: i64,
    a3: i64,
    data: i64,
    mem: Vec<u8>,
    result: i64,
    result2: i64,
    size: i64,
    v1: i64,
    v10: i64,
    v100: i32,
    v101: i128,
    v102: i128,
    v103: i32,
    v104: i128,
    v105: i32,
    v106: i32,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i32,
    v111: i128,
    v112: i128,
    v113: i32,
    v114: i64,
    v115: i128,
    v116: i128,
    v117: i64,
    v118: i64,
    v119: i128,
    v12: i128,
    v120: i64,
    v121: i128,
    v122: i128,
    v123: i32,
    v124: i128,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u64,
    v134: i128,
    v135: i128,
    v136: i64,
    v137: i64,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i32,
    v143: i32,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i32,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i8,
    v152: i64,
    v153: i64,
    v154: i8,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i8,
    v161: i64,
    v162: i64,
    v163: i128,
    v164: i128,
    v17: i64,
    v18: i64,
    v19: i128,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i32,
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
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i128,
    v50: u64,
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
    v7: i128,
    v70: i64,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i32,
    v76: i128,
    v77: bool,
    v78: i128,
    v79: i32,
    v8: i128,
    v80: i32,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i32,
    v86: i128,
    v87: i32,
    v88: i128,
    v89: i128,
    v9: u64,
    v90: i32,
    v91: i128,
    v92: i32,
    v93: i32,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i128,
    v98: i32,
    v99: i128,
    _ret: i64,
}

// split-helper 1/3 | addr=0xc25d20 | source=crates/kr-render/src/geom.rs:388 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c25d20_part0(l: &mut LocalsC25D20, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            return Some(if (0_i64 != 1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v3 = 0_i64;
            // __writefsqword(-16, a3);
            // __writefsbyte(-8, 1);
            l.v1 = l.v3;
            l.v2 = l.a3;
            return Some(3);
        }
        2 => {
            l.v1 = 0_i64;
            l.v2 = 0_i64;
            return Some(3);
        }
        3 => {
            // __writefsqword(-24, v1 + 1);
            l.v4 = 0_i64;
            l.v5 = (0_i64 as i128);
            l.v6 = l.v1;
            l.v7 = (0_i64 as i128);
            l.v8 = (0_i64 as i128);
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v9 = (0_i64 as u64);
            return Some(if ((l.v9 as i64) == 0_i64) { 4 } else { 25 });
        }
        4 => {
            l.v11 = 0_i64;
            l.v10 = 0_i64;
            return Some(if ((l.v9 as i64) == 0_i64) { 5 } else { 24 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v13 = 0_i64;
            l.result = 4_i64;
            return Some(if (l.v13 != 0_i64) { 7 } else { 17 });
        }
        7 => {
            l.size = 0_i64;
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            l.v14 = (l.mem.len() as i64);
            l.v15 = 0_i64;
            return Some(if l.mem.is_empty() { 8 } else { 10 });
        }
        8 => {
            panic!("allocation failed");
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v16 = l.v13;
            l.result = l.v14;
            return Some(11);
        }
        11 => {
            return Some(if (l.size != l.v15) { 12 } else { 16 });
        }
        12 => {
            // field: Frame::fog ([f32; 4] @ +288)
            l.v17 = 0_i64;
            l.v18 = (l.v15.wrapping_add(l.v14));
            // *(int32_t *)(v18 + 8) = *(int32_t *)(v17 + 8);
            // *(int64_t *)v18 = *(int64_t *)v17;
            // v16--;
            // v15 += 12;
            l.result = l.v14;
            return Some(if (l.v16 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(16);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.result = l.v14;
            return Some(11);
        }
        16 => {
            return Some(17);
        }
        17 => {
            // *(int64_t *)(a1 + 248) = v11;
            // __asm_movups(*(int128_t *)(a1 + 232), __asm_movups_92(0));
            l.v19 = (0_i64 as i128);
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int128_t *)(a1 + 256) = (int128_t)__asm_movaps(v19);
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(a1 + 272) = v10;
            // *(int64_t *)(a1 + 280) = v13;
            // field: Frame::fog ([f32; 4] @ +288) | *(int64_t *)(a1 + 288) = result;
            // *(int64_t *)(a1 + 296) = v13;
            // *(int64_t *)(a1 + 184) = -1;
            // field: Frame::ambient ([f32; 4] @ +304) | *(int64_t *)(a1 + 304) = 0;
            // *(int64_t *)(a1 + 312) = 1;
            // field: SceneNode::dirty_flags (u8 @ +320) | *(int128_t *)(a1 + 320) = (int128_t)__asm_movaps(__asm_xorps(v19, v19));
            // field: Frame::shadow ([f32; 4] @ +352) | *(int32_t *)(a1 + 352) = 0;
            // field: CFrag::base ([f32; 3] @ +208) | *(int64_t *)(a1 + 208) = -1;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int64_t *)(a1 + 336) = 8;
            // *(int64_t *)(a1 + 344) = 0;
            // *(char *)(a1 + 356) = 0;
            l.v20 = (l.v12 as i64);
            return Some(if (l.v20 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            l._ret = l.result;
            return None;
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v21 = 0_i64;
            l.result2 = l.v21;
            return Some(if ((l.v21.wrapping_add(l.v20)) != -81_i64) { 21 } else { 22 });
        }
        21 => {
            // free((int64_t *)(-64 - v21 + (int64_t)v5));
            l.result2 = 0_i64;
            return Some(22);
        }
        22 => {
            l._ret = l.result2;
            return None;
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v22 = 0_i64;
            l.v23 = 0_i64;
            l.v24 = (l.v12 as i64);
            l.v26 = (l.v25 as i64);
            l.v27 = 0_i64;
            l.v28 = 0_i64;
            l.v29 = l.v4;
            l.v30 = l.v22;
            l.v31 = 0_i64;
            l.v32 = 0_i64;
            l.v33 = 0_i64;
            l.v34 = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if true { 27 } else { 91 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v39 = l.v38;
            l.v63 = l.v34;
            l.v35 = l.v33;
            l.v44 = l.v43;
            l.v42 = l.v41;
            l.v45 = l.v32;
            l.v64 = l.v31;
            l.v48 = l.v30;
            l.v54 = l.v29;
            l.v65 = l.v28;
            l.v66 = l.v27;
            l.v67 = l.v35;
            return Some(if ((l.v9 as i64) != 0_i64) { 29 } else { 33 });
        }
        29 => {
            return Some(if (l.v35 >= (l.v9 as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(92);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v67 = 0_i64;
            return Some(33);
        }
        33 => {
            l.v50 = (l.v67 as u64);
            return Some(if ((l.v50 as i64) >= (l.v9 as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(91);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v68 = 0_i64;
            // unsigned char v69 = llvm_ctpop_i8((char)v68);
            l.v70 = (l.v68.wrapping_add(l.v22));
            l.v61 = l.v70;
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i32);
            l.v76 = (0_i64 as i128);
            // __asm_ucomiss(v74, v76);
            l.v77 = (0_i64 != 0_i64);
            // __asm_ucomiss(v74, v74);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i32);
            // __asm_ucomiss(v78, v76);
            // __asm_ucomiss(v78, v78);
            l.v80 = (0_i64 as i32);
            // __asm_ucomiss(v73, v76);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            // __asm_ucomiss(v73, v73);
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i32);
            // __asm_ucomiss(v84, v76);
            l.v86 = (0_i64 as i128);
            // __asm_ucomiss(v84, v84);
            l.v87 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as i32);
            l.data = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v62 = (l.v70.wrapping_add(16_i64));
            l.v88 = (0_i64 as i128);
            l.v89 = (0_i64 as i128);
            l.v90 = (0_i64 as i32);
            // __asm_ucomiss(v89, v76);
            // __asm_ucomiss(v89, v89);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i32);
            // __asm_ucomiss(v91, v76);
            // __asm_ucomiss(v91, v91);
            l.v93 = (0_i64 as i32);
            // __asm_ucomiss(v88, v76);
            l.v94 = (0_i64 as i128);
            l.v95 = (0_i64 as i128);
            // __asm_ucomiss(v88, v88);
            l.v96 = (0_i64 as i128);
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i32);
            // __asm_ucomiss(v97, v76);
            l.v99 = (0_i64 as i128);
            // __asm_ucomiss(v97, v97);
            l.v100 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as i32);
            // __asm_movdqa_99(__asm_punpcklqdq(__asm_punpckldq(v99, __asm_movd(v100)), v96));
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v59 = (l.v70.wrapping_add(32_i64));
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i32);
            // __asm_ucomiss(v102, v76);
            // __asm_ucomiss(v102, v102);
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i32);
            // __asm_ucomiss(v104, v76);
            // __asm_ucomiss(v104, v104);
            l.v106 = (0_i64 as i32);
            // __asm_ucomiss(v101, v76);
            l.v107 = (0_i64 as i128);
            l.v33 = (l.v35.wrapping_add(1_i64));
            // __asm_ucomiss(v101, v101);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i32);
            // __asm_ucomiss(v109, v76);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            // __asm_ucomiss(v109, v109);
            l.v113 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as i32);
            // __asm_movdqa_99(__asm_punpcklqdq(__asm_punpckldq(v112, __asm_movd(v113)), v111));
            l.v60 = 0_i64;
            l.v114 = 0_i64;
            l.v115 = (0_i64 as i128);
            l.v116 = (0_i64 as i128);
            l.v117 = l.v114;
            l.v118 = 0_i64;
            l.v119 = ((l.v116 as i64) as i128);
            l.v120 = 0_i64;
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i32);
            l.v124 = ((l.v119 as i64) as i128);
            l.v125 = ((l.v121 as i64) as i128);
            l.v126 = l.v117;
            return Some(if ((l.v123 as i64) != 0_i64) { 37 } else { 55 });
        }
        37 => {
            l.v128 = (0_i64 as i128);
            l.v129 = (0_i64 as i128);
            l.v127 = (l.v123 as i64);
            l.v130 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 38 } else { 44 });
        }
        38 => {
            l.v131 = 0_i64;
            l.v56 = l.v66;
            l.v28 = l.v65;
            l.v29 = l.v54;
            l.v30 = l.v118;
            l.v31 = l.v64;
            l.v32 = l.v45;
            l.v34 = l.v63;
            l.v37 = l.v131;
            l.v57 = l.v66;
            l.v58 = l.v65;
            l.v55 = l.v54;
            l.v49 = l.v118;
            l.v47 = l.v64;
            l.v46 = l.v45;
            l.v36 = l.v63;
            l.v40 = l.v131;
            return Some(if (l.v35 == (l.v8 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(114);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xc25d20 | source=crates/kr-render/src/geom.rs:388 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c25d20_part1(l: &mut LocalsC25D20, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(109);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v132 = (l.v127.wrapping_add(4294967295_i64));
            l.v133 = (0_i64 as u64);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            return Some(45);
        }
        45 => {
            return Some(if ((l.v133 as i64) != 0_i64) { 46 } else { 54 });
        }
        46 => {
            l.v127 = 0_i64;
            l.v130 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 47 } else { 53 });
        }
        47 => {
            l.v131 = 0_i64;
            l.v56 = l.v66;
            l.v28 = l.v65;
            l.v29 = l.v54;
            l.v30 = l.v118;
            l.v31 = l.v64;
            l.v32 = l.v45;
            l.v34 = l.v63;
            l.v37 = l.v131;
            l.v57 = l.v66;
            l.v58 = l.v65;
            l.v55 = l.v54;
            l.v49 = l.v118;
            l.v47 = l.v64;
            l.v46 = l.v45;
            l.v36 = l.v63;
            l.v40 = l.v131;
            return Some(if (l.v35 == (l.v8 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(114);
        }
        49 => {
            return Some(52);
        }
        50 => {
            return Some(109);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v132 = (l.v127.wrapping_add(4294967295_i64));
            l.v133 = (0_i64 as u64);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            return Some(45);
        }
        54 => {
            l.v124 = ((l.v134 as i64) as i128);
            l.v125 = ((l.v135 as i64) as i128);
            l.v126 = 0_i64;
            return Some(55);
        }
        55 => {
            l.v53 = l.v126;
            return Some(56);
        }
        56 => {
            return Some(if (0_i64 == 0_i64) { 57 } else { 77 });
        }
        57 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v136 = (l.v118.wrapping_add(16_i64));
            l.v117 = l.v53;
            l.v118 = l.v136;
            l.v119 = ((l.v124 as i64) as i128);
            l.v120 = 0_i64;
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i32);
            l.v124 = ((l.v119 as i64) as i128);
            l.v125 = ((l.v121 as i64) as i128);
            l.v126 = l.v117;
            return Some(if ((l.v123 as i64) != 0_i64) { 58 } else { 76 });
        }
        58 => {
            l.v128 = (0_i64 as i128);
            l.v129 = (0_i64 as i128);
            l.v127 = (l.v123 as i64);
            l.v130 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 59 } else { 65 });
        }
        59 => {
            l.v131 = 0_i64;
            l.v56 = l.v66;
            l.v28 = l.v65;
            l.v29 = l.v54;
            l.v30 = l.v118;
            l.v31 = l.v64;
            l.v32 = l.v45;
            l.v34 = l.v63;
            l.v37 = l.v131;
            l.v57 = l.v66;
            l.v58 = l.v65;
            l.v55 = l.v54;
            l.v49 = l.v118;
            l.v47 = l.v64;
            l.v46 = l.v45;
            l.v36 = l.v63;
            l.v40 = l.v131;
            return Some(if (l.v35 == (l.v8 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(114);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(109);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v132 = (l.v127.wrapping_add(4294967295_i64));
            l.v133 = (0_i64 as u64);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            return Some(66);
        }
        66 => {
            return Some(if ((l.v133 as i64) != 0_i64) { 67 } else { 75 });
        }
        67 => {
            l.v127 = 0_i64;
            l.v130 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 68 } else { 74 });
        }
        68 => {
            l.v131 = 0_i64;
            l.v56 = l.v66;
            l.v28 = l.v65;
            l.v29 = l.v54;
            l.v30 = l.v118;
            l.v31 = l.v64;
            l.v32 = l.v45;
            l.v34 = l.v63;
            l.v37 = l.v131;
            l.v57 = l.v66;
            l.v58 = l.v65;
            l.v55 = l.v54;
            l.v49 = l.v118;
            l.v47 = l.v64;
            l.v46 = l.v45;
            l.v36 = l.v63;
            l.v40 = l.v131;
            return Some(if (l.v35 == (l.v8 as i64)) { 69 } else { 71 });
        }
        69 => {
            return Some(114);
        }
        70 => {
            return Some(73);
        }
        71 => {
            return Some(109);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v132 = (l.v127.wrapping_add(4294967295_i64));
            l.v133 = (0_i64 as u64);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            return Some(66);
        }
        75 => {
            l.v124 = ((l.v134 as i64) as i128);
            l.v125 = ((l.v135 as i64) as i128);
            l.v126 = 0_i64;
            return Some(76);
        }
        76 => {
            l.v53 = l.v126;
            return Some(56);
        }
        77 => {
            return Some(if (l.v65 == 0_i64) { 78 } else { 84 });
        }
        78 => {
            // function_1ac230(&v5, &v6);
            l.v51 = l.data;
            l.v52 = l.data;
            return Some(if (l.v45 != (l.v7 as i64)) { 79 } else { 81 });
        }
        79 => {
            return Some(94);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xc25d20 | source=crates/kr-render/src/geom.rs:388 | blocks=80..116
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c25d20_part2(l: &mut LocalsC25D20, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(107);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(90);
        }
        84 => {
            l.v51 = l.data;
            l.v52 = l.data;
            return Some(if (l.v45 == (l.v7 as i64)) { 85 } else { 87 });
        }
        85 => {
            return Some(107);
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
            return Some(26);
        }
        91 => {
            panic!("index out of bounds");
            return Some(92);
        }
        92 => {
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v137 = 0_i64;
            l.v138 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
            // field: MeshOut::flags (u32 @ +36) | *(int128_t *)(v137 + 36) = (int128_t)__asm_movdqu_98(__asm_movdqu(*v59));
            // field: MeshIn::flags (u32 @ +20) | *(int128_t *)(v137 + 20) = (int128_t)__asm_movdqu_98(v139);
            // __asm_movups(*(int128_t *)(v137 | 4), v138);
            l.v140 = (l.v5 as i64);
            l.v141 = 0_i64;
            l.v142 = (0_i64 as i32);
            l.v143 = ((l.v142 as i64) as i32);
            l.v144 = l.v141;
            l.v145 = 16_i64;
            l.v146 = l.v141;
            return Some(if ((l.v142 as i64) == 0_i64) { 95 } else { 99 });
        }
        95 => {
            l.v147 = 0_i64;
            l.v148 = (0_i64 as i32);
            l.v143 = ((l.v148 as i64) as i32);
            l.v144 = l.v147;
            // v145 += 16;
            l.v146 = l.v147;
            return Some(96);
        }
        96 => {
            return Some(if ((l.v148 as i64) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            l.v147 = 0_i64;
            l.v148 = (0_i64 as i32);
            l.v143 = ((l.v148 as i64) as i32);
            l.v144 = l.v147;
            // v145 += 16;
            l.v146 = l.v147;
            return Some(96);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v149 = 0_i64;
            l.v150 = (l.v149.wrapping_add(l.v140));
            l.v151 = (0_i64 as i8);
            l.v152 = l.v150;
            l.v153 = l.v149;
            l.v154 = ((l.v151 as i64) as i8);
            return Some(if ((l.v151 as i64) >= 0_i64) { 100 } else { 101 });
        }
        100 => {
            l.v155 = 0_i64;
            l.v156 = (l.v155.wrapping_add(l.v140));
            l.v152 = l.v156;
            l.v153 = l.v155;
            l.v154 = (0_i64 as i8);
            return Some(101);
        }
        101 => {
            l.v157 = (l.v45.wrapping_add(1_i64));
            l.v158 = (l.v45.wrapping_add(4294967296_i64));
            l.v159 = 0_i64;
            l.v160 = (l.v53 as i8);
            // *v152 = v160;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v140 + 16 + (v153 - 16 & v24)) = v160;
            l.v161 = 0_i64;
            l.v162 = 0_i64;
            // *(int64_t *)(v162 - 52) = v51;
            l.v163 = (0_i64 as i128);
            l.v164 = (0_i64 as i128);
            // *(int128_t *)(v162 - 44) = (int128_t)__asm_movdqu_98(v163);
            // *(int128_t *)(v162 - 28) = (int128_t)__asm_movdqu_98(v164);
            // *(int64_t *)(v162 - 12) = v26;
            // *(int32_t *)(v162 - 4) = (int32_t)v158;
            l.v56 = l.v157;
            l.v28 = l.v161;
            l.v29 = l.v161;
            l.v30 = l.v26;
            l.v31 = l.v140;
            l.v32 = l.v157;
            l.v34 = l.v24;
            l.v37 = l.v159;
            l.v57 = l.v157;
            l.v58 = l.v161;
            l.v55 = l.v161;
            l.v49 = l.v26;
            l.v47 = l.v140;
            l.v46 = l.v157;
            l.v36 = l.v24;
            l.v40 = l.v159;
            return Some(if (l.v35 != (l.v8 as i64)) { 102 } else { 104 });
        }
        102 => {
            return Some(109);
        }
        103 => {
            return Some(106);
        }
        104 => {
            return Some(114);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            // function_193520((int64_t)&v7);
            l.v51 = l.v52;
            return Some(94);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v27 = l.v56;
            // *(int32_t *)(4 * v35 + 4) = (int32_t)v37;
            l.v41 = 0_i64;
            l.v43 = 2147483647_i64;
            l.v38 = l.v37;
            l.v11 = l.v27;
            l.v10 = (l.v9 as i64);
            return Some(if (l.v33 == (l.v9 as i64)) { 110 } else { 112 });
        }
        110 => {
            return Some(6);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(28);
        }
        113 => {
            return Some(114);
        }
        114 => {
            // function_178920((int64_t)&v8);
            l.v56 = l.v57;
            l.v28 = l.v58;
            l.v29 = l.v55;
            l.v30 = l.v49;
            l.v31 = l.v47;
            l.v32 = l.v46;
            l.v34 = l.v36;
            l.v37 = l.v40;
            return Some(109);
        }
        115 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc25d20 | size=2120B | source=crates/kr-render/src/geom.rs:388
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:387 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c25d20(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsC25D20 {
        a1,
        a2,
        a3,
        data: 0_i64,
        mem: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        size: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i32,
        v104: 0_i128,
        v105: 0_i32,
        v106: 0_i32,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i32,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i32,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i32,
        v143: 0_i32,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i32,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i8,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i8,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i8,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i128,
        v164: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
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
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i128,
        v50: 0_u64,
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
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i32,
        v76: 0_i128,
        v77: false,
        v78: 0_i128,
        v79: 0_i32,
        v8: 0_i128,
        v80: 0_i32,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i32,
        v86: 0_i128,
        v87: 0_i32,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_u64,
        v90: 0_i32,
        v91: 0_i128,
        v92: 0_i32,
        v93: 0_i32,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i32,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c25d20_part0(&mut l, _pc),
            1 => sub_c25d20_part1(&mut l, _pc),
            2 => sub_c25d20_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc14ca0 | source=crates/kr-render/src/geom.rs:431 | blocks=124 | chunks=4
#[allow(dead_code)]
struct LocalsC14CA0 {
    a1: i64,
    mem: Vec<u8>,
    result: i64,
    size: i64,
    v1: i128,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i32,
    v122: u32,
    v123: u32,
    v124: bool,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i128,
    v13: i64,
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
    v15: i64,
    v150: i64,
    v151: i8,
    v152: i64,
    v153: i64,
    v154: i128,
    v155: i64,
    v156: u64,
    v157: i64,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i64,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: i128,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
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
    v196: u64,
    v197: i128,
    v198: i64,
    v199: u64,
    v2: i128,
    v20: i128,
    v200: u64,
    v201: u64,
    v202: u64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i128,
    v209: i64,
    v21: i128,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i32,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i128,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i128,
    v227: i128,
    v228: i128,
    v229: i128,
    v23: i128,
    v230: i128,
    v231: i128,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i128,
    v236: i128,
    v237: i128,
    v238: i128,
    v239: i128,
    v24: i64,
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
    v250: i128,
    v251: i128,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i128,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i128,
    v268: i64,
    v269: i64,
    v27: i128,
    v270: i64,
    v28: i128,
    v29: i128,
    v3: i64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: u64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i128,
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
    v7: i64,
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
    v8: i64,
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
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/4 | addr=0xc14ca0 | source=crates/kr-render/src/geom.rs:431 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c14ca0_part0(l: &mut LocalsC14CA0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.a1;
            l.v4 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 1 } else { 24 });
        }
        1 => {
            return Some(if ((l.v4 as i64) < 3_i64) { 2 } else { 4 });
        }
        2 => {
            l._ret = 0_i64;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v19 = 0_i64;
            l.v20 = (0_i64 as i128);
            l.v21 = (0_i64 as i128);
            l.v22 = (0_i64 as i128);
            l.v23 = (0_i64 as i128);
            l.v24 = (l.v19.wrapping_add(548_i64));
            l.v25 = 0_i64;
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (0_i64 as i128);
            l.v36 = (0_i64 as i128);
            l.v37 = (0_i64 as i128);
            l.v38 = (0_i64 as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i128);
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v56 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v59 = (0_i64 as i128);
            l.v60 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v64 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = (0_i64 as i128);
            // *(int32_t *)(v24 - 536) = (int32_t)__asm_movd_104(v81);
            l.v84 = (0_i64 as i128);
            // *(int32_t *)(v24 - 392) = (int32_t)__asm_movd_104(v84);
            l.v85 = (0_i64 as i128);
            // *(int32_t *)(v24 - 248) = (int32_t)__asm_movd_104(v85);
            l.v86 = (0_i64 as i128);
            // *(int32_t *)(v24 - 104) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 532) = (int32_t)__asm_movd_104(v82);
            l.v87 = (0_i64 as i128);
            // *(int32_t *)(v24 - 388) = (int32_t)__asm_movd_104(v87);
            l.v88 = (0_i64 as i128);
            // *(int32_t *)(v24 - 244) = (int32_t)__asm_movd_104(v88);
            l.v89 = (0_i64 as i128);
            // *(int32_t *)(v24 - 100) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 528) = (int32_t)__asm_movd_104(v83);
            l.v90 = (0_i64 as i128);
            // *(int32_t *)(v24 - 384) = (int32_t)__asm_movd_104(v90);
            l.v91 = (0_i64 as i128);
            // *(int32_t *)(v24 - 240) = (int32_t)__asm_movd_104(v91);
            l.v92 = (0_i64 as i128);
            // *(int32_t *)(v24 - 96) = (int32_t)__asm_movd_104(v92);
            // *(int32_t *)(v24 - 488) = (int32_t)__asm_movd_104(v81);
            // *(int32_t *)(v24 - 344) = (int32_t)__asm_movd_104(v84);
            // *(int32_t *)(v24 - 200) = (int32_t)__asm_movd_104(v85);
            // *(int32_t *)(v24 - 56) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 484) = (int32_t)__asm_movd_104(v82);
            // *(int32_t *)(v24 - 340) = (int32_t)__asm_movd_104(v87);
            // *(int32_t *)(v24 - 196) = (int32_t)__asm_movd_104(v88);
            // *(int32_t *)(v24 - 52) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 480) = (int32_t)__asm_movd_104(v83);
            // *(int32_t *)(v24 - 336) = (int32_t)__asm_movd_104(v90);
            // *(int32_t *)(v24 - 192) = (int32_t)__asm_movd_104(v91);
            // *(int32_t *)(v24 - 48) = (int32_t)__asm_movd_104(v92);
            // *(int32_t *)(v24 - 440) = (int32_t)__asm_movd_104(v81);
            // *(int32_t *)(v24 - 296) = (int32_t)__asm_movd_104(v84);
            // *(int32_t *)(v24 - 152) = (int32_t)__asm_movd_104(v85);
            // *(int32_t *)(v24 - 8) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 436) = (int32_t)__asm_movd_104(v82);
            // *(int32_t *)(v24 - 292) = (int32_t)__asm_movd_104(v87);
            // *(int32_t *)(v24 - 148) = (int32_t)__asm_movd_104(v88);
            // *(int32_t *)(v24 - 4) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 432) = (int32_t)__asm_movd_104(v83);
            // *(int32_t *)(v24 - 288) = (int32_t)__asm_movd_104(v90);
            // *(int32_t *)(v24 - 144) = (int32_t)__asm_movd_104(v91);
            // *(int32_t *)v24 = (int32_t)__asm_movd_104(v92);
            // v25 -= 4;
            // v24 += 576;
            return Some(5);
        }
        5 => {
            return Some(if (l.v25 != 0_i64) { 6 } else { 7 });
        }
        6 => {
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (0_i64 as i128);
            l.v36 = (0_i64 as i128);
            l.v37 = (0_i64 as i128);
            l.v38 = (0_i64 as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i128);
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v56 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v59 = (0_i64 as i128);
            l.v60 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v64 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = (0_i64 as i128);
            // *(int32_t *)(v24 - 536) = (int32_t)__asm_movd_104(v81);
            l.v84 = (0_i64 as i128);
            // *(int32_t *)(v24 - 392) = (int32_t)__asm_movd_104(v84);
            l.v85 = (0_i64 as i128);
            // *(int32_t *)(v24 - 248) = (int32_t)__asm_movd_104(v85);
            l.v86 = (0_i64 as i128);
            // *(int32_t *)(v24 - 104) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 532) = (int32_t)__asm_movd_104(v82);
            l.v87 = (0_i64 as i128);
            // *(int32_t *)(v24 - 388) = (int32_t)__asm_movd_104(v87);
            l.v88 = (0_i64 as i128);
            // *(int32_t *)(v24 - 244) = (int32_t)__asm_movd_104(v88);
            l.v89 = (0_i64 as i128);
            // *(int32_t *)(v24 - 100) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 528) = (int32_t)__asm_movd_104(v83);
            l.v90 = (0_i64 as i128);
            // *(int32_t *)(v24 - 384) = (int32_t)__asm_movd_104(v90);
            l.v91 = (0_i64 as i128);
            // *(int32_t *)(v24 - 240) = (int32_t)__asm_movd_104(v91);
            l.v92 = (0_i64 as i128);
            // *(int32_t *)(v24 - 96) = (int32_t)__asm_movd_104(v92);
            // *(int32_t *)(v24 - 488) = (int32_t)__asm_movd_104(v81);
            // *(int32_t *)(v24 - 344) = (int32_t)__asm_movd_104(v84);
            // *(int32_t *)(v24 - 200) = (int32_t)__asm_movd_104(v85);
            // *(int32_t *)(v24 - 56) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 484) = (int32_t)__asm_movd_104(v82);
            // *(int32_t *)(v24 - 340) = (int32_t)__asm_movd_104(v87);
            // *(int32_t *)(v24 - 196) = (int32_t)__asm_movd_104(v88);
            // *(int32_t *)(v24 - 52) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 480) = (int32_t)__asm_movd_104(v83);
            // *(int32_t *)(v24 - 336) = (int32_t)__asm_movd_104(v90);
            // *(int32_t *)(v24 - 192) = (int32_t)__asm_movd_104(v91);
            // *(int32_t *)(v24 - 48) = (int32_t)__asm_movd_104(v92);
            // *(int32_t *)(v24 - 440) = (int32_t)__asm_movd_104(v81);
            // *(int32_t *)(v24 - 296) = (int32_t)__asm_movd_104(v84);
            // *(int32_t *)(v24 - 152) = (int32_t)__asm_movd_104(v85);
            // *(int32_t *)(v24 - 8) = (int32_t)__asm_movd_104(v86);
            // *(int32_t *)(v24 - 436) = (int32_t)__asm_movd_104(v82);
            // *(int32_t *)(v24 - 292) = (int32_t)__asm_movd_104(v87);
            // *(int32_t *)(v24 - 148) = (int32_t)__asm_movd_104(v88);
            // *(int32_t *)(v24 - 4) = (int32_t)__asm_movd_104(v89);
            // *(int32_t *)(v24 - 432) = (int32_t)__asm_movd_104(v83);
            // *(int32_t *)(v24 - 288) = (int32_t)__asm_movd_104(v90);
            // *(int32_t *)(v24 - 144) = (int32_t)__asm_movd_104(v91);
            // *(int32_t *)v24 = (int32_t)__asm_movd_104(v92);
            // v25 -= 4;
            // v24 += 576;
            return Some(5);
        }
        7 => {
            l.v93 = (0_i64 as i128);
            l.v94 = 0_i64;
            l.v95 = (l.v19.wrapping_add(116_i64));
            l.v96 = 0_i64;
            l.v97 = l.v19;
            l.v12 = l.v94;
            l.v14 = l.v96;
            l.v7 = l.v97;
            return Some(8);
        }
        8 => {
            return Some(if (l.v96 < (l.v4 as i64)) { 9 } else { 22 });
        }
        9 => {
            l.v98 = (l.v96.wrapping_add(1_i64));
            l.v8 = l.v98;
            l.v11 = l.v94;
            l.v6 = l.v97;
            return Some(if (l.v98 >= (l.v4 as i64)) { 10 } else { 12 });
        }
        10 => {
            return Some(88);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v10 = 0_i64;
            l.v13 = l.v96;
            l.v5 = l.v97;
            return Some(if (l.v94 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(87);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v99 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as i128);
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = (0_i64 as i128);
            // __asm_xorps(v118, v118);
            l.v120 = (0_i64 as i128);
            l.v121 = (0_i64 as i32);
            l.v122 = ((({ let _d = 2147483648_i64; if _d == 0 { 0_i64 } else { (l.v121 as i64).wrapping_rem(_d) } }).wrapping_sub(8388608_i64)) as u32);
            l.v123 = (((l.v121 as i64).wrapping_sub(1_i64)) as u32);
            l.v124 = ((0_i64 | 0_i64) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v128 = (0_i64 as i128);
            l.v126 = (0_i64 as i128);
            l.v127 = ((l.v128 as i64) as i128);
            l.v125 = (0_i64 as i128);
            return Some(18);
        }
        17 => {
            l.v129 = (0_i64 as i128);
            l.v126 = (0_i64 as i128);
            l.v127 = ((l.v129 as i64) as i128);
            l.v125 = (0_i64 as i128);
            return Some(18);
        }
        18 => {
            // *(int32_t *)(v95 - 104) = (int32_t)__asm_movss_96(v127);
            // *(int32_t *)(v95 - 100) = (int32_t)__asm_movss_96(v126);
            // *(int32_t *)(v95 - 96) = (int32_t)__asm_movss_96(v125);
            // *(int32_t *)(v95 - 56) = (int32_t)__asm_movss_96(v127);
            // *(int32_t *)(v95 - 52) = (int32_t)__asm_movss_96(v126);
            // *(int32_t *)(v95 - 48) = (int32_t)__asm_movss_96(v125);
            // *(int32_t *)(v95 - 8) = (int32_t)__asm_movss_96(v127);
            // *(int32_t *)(v95 - 4) = (int32_t)__asm_movss_96(v126);
            // *(int32_t *)v95 = (int32_t)__asm_movss_96(v125);
            // v94--;
            // v95 += 144;
            // v96 += 3;
            l.v97 = 0_i64;
            return Some(if (l.v94 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v12 = l.v94;
            l.v14 = l.v96;
            l.v7 = l.v97;
            return Some(8);
        }
        22 => {
            return Some(51);
        }
        23 => {
            return Some(48);
        }
        24 => {
            l.size = 0_i64;
            return Some(if ((l.v4 as i64) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            l.v9 = 4_i64;
            return Some(53);
        }
        26 => {
            return Some(47);
        }
        27 => {
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            return Some(if l.mem.is_empty() { 28 } else { 30 });
        }
        28 => {
            panic!("allocation failed");
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v18 = (l.mem.len() as i64);
            l.v16 = l.v18;
            return Some(if ((l.v4 as i64) == 1_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(67);
        }
        32 => {
            return Some(46);
        }
        33 => {
            l.v130 = (((l.v4 as i64).wrapping_sub(1_i64)) as u64);
            l.v17 = ({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v130 as i64).wrapping_rem(_d) } });
            l.v15 = l.v18;
            return Some(if ((l.v4 as i64) < 9_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(90);
        }
        35 => {
            return Some(45);
        }
        36 => {
            l.v131 = 0_i64;
            // *(int32_t *)(v18 + 8) = 0;
            // *(int64_t *)v18 = 0;
            // *(int64_t *)(v18 + 12) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v18 + 20) = 0;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v18 + 24) = 0;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int32_t *)(v18 + 32) = 0;
            // field: MeshOut::flags (u32 @ +36) | *(int64_t *)(v18 + 36) = 0;
            // field: CSurf::has_normal (bool @ +44) | *(int32_t *)(v18 + 44) = 0;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v18 + 48) = 0;
            // *(int32_t *)(v18 + 56) = 0;
            // *(int64_t *)(v18 + 60) = 0;
            // field: Pulled::idx (u32 @ +68) | *(int32_t *)(v18 + 68) = 0;
            // *(int64_t *)(v18 + 72) = 0;
            // field: Material::pbr ([f32; 4] @ +80) | *(int32_t *)(v18 + 80) = 0;
            // *(int32_t *)(v18 + 92) = 0;
            // *(int64_t *)(v18 + 84) = 0;
            // field: Material::extra ([f32; 4] @ +96)
            l.v132 = (l.v18.wrapping_add(96_i64));
            // v131 -= 8;
            l.v133 = l.v132;
            return Some(37);
        }
        37 => {
            return Some(if (l.v131 != 0_i64) { 38 } else { 39 });
        }
        38 => {
            // *(int32_t *)(v133 + 8) = 0;
            // *(int64_t *)v133 = 0;
            // *(int64_t *)(v133 + 12) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v133 + 20) = 0;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v133 + 24) = 0;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int32_t *)(v133 + 32) = 0;
            // field: MeshOut::flags (u32 @ +36) | *(int64_t *)(v133 + 36) = 0;
            // field: CSurf::has_normal (bool @ +44) | *(int32_t *)(v133 + 44) = 0;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v133 + 48) = 0;
            // *(int32_t *)(v133 + 56) = 0;
            // *(int64_t *)(v133 + 60) = 0;
            // field: Pulled::idx (u32 @ +68) | *(int32_t *)(v133 + 68) = 0;
            // *(int64_t *)(v133 + 72) = 0;
            // field: Material::pbr ([f32; 4] @ +80) | *(int32_t *)(v133 + 80) = 0;
            // *(int32_t *)(v133 + 92) = 0;
            // *(int64_t *)(v133 + 84) = 0;
            // field: Material::extra ([f32; 4] @ +96)
            l.v132 = (l.v133.wrapping_add(96_i64));
            // v131 -= 8;
            l.v133 = l.v132;
            return Some(37);
        }
        39 => {
            l.v15 = l.v132;
            l.v16 = l.v132;
            return Some(if (l.v17 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xc14ca0 | source=crates/kr-render/src/geom.rs:431 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c14ca0_part1(l: &mut LocalsC14CA0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(67);
        }
        41 => {
            return Some(44);
        }
        42 => {
            return Some(90);
        }
        43 => {
            return Some(44);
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
            return Some(49);
        }
        49 => {
            panic!("index out of bounds");
            l.v137 = l.v136;
            return Some(86);
        }
        50 => {
            return Some(51);
        }
        51 => {
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        52 => {
            return Some(53);
        }
        53 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v145 = 0_i64;
            l.v146 = (l.v145.wrapping_add(4_i64));
            l.v147 = (l.v145.wrapping_add(8_i64));
            l.v148 = (l.v9.wrapping_add(4_i64));
            l.v149 = (l.v9.wrapping_add(8_i64));
            l.v135 = 0_i64;
            l.v134 = 0_i64;
            l.v150 = 0_i64;
            l.v137 = l.v150;
            return Some(54);
        }
        54 => {
            return Some(if ((l.v4 as i64) > l.v150) { 55 } else { 65 });
        }
        55 => {
            l.v155 = 0_i64;
            l.v136 = l.v155;
            return Some(if ((l.v4 as i64) <= l.v155) { 56 } else { 58 });
        }
        56 => {
            return Some(49);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v156 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) <= (l.v156 as i64)) { 59 } else { 61 });
        }
        59 => {
            panic!("index out of bounds");
            return Some(49);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v157 = 0_i64;
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            l.v160 = (0_i64 as i128);
            l.v161 = 0_i64;
            l.v162 = (0_i64 as i128);
            l.v163 = (0_i64 as i128);
            l.v164 = (0_i64 as i128);
            l.v165 = 0_i64;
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
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i128);
            l.v179 = (0_i64 as i128);
            l.v180 = 0_i64;
            l.v181 = (l.v180.wrapping_add(l.v9));
            // *v181 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v181), v177));
            l.v182 = (l.v180.wrapping_add(l.v148));
            // *v182 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v182), v178));
            l.v183 = (l.v180.wrapping_add(l.v149));
            // *v183 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v183), v179));
            l.v184 = 0_i64;
            l.v185 = (l.v184.wrapping_add(l.v9));
            // *v185 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v185), v177));
            l.v186 = (l.v184.wrapping_add(l.v148));
            // *v186 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v186), v178));
            l.v187 = (l.v184.wrapping_add(l.v149));
            // *v187 = (int32_t)__asm_movss_96(__asm_addss(__asm_movss(*v187), v179));
            l.v188 = 0_i64;
            l.v189 = (l.v188.wrapping_add(l.v9));
            // *v189 = (int32_t)__asm_movss_96(__asm_addss_106(v177, *v189));
            l.v190 = (l.v188.wrapping_add(l.v148));
            // *v190 = (int32_t)__asm_movss_96(__asm_addss_106(v178, *v190));
            l.v191 = (l.v188.wrapping_add(l.v149));
            l.v192 = (l.v134.wrapping_sub(3_i64));
            // *v191 = (int32_t)__asm_movss_96(__asm_addss_106(v179, *v191));
            l.v154 = ((l.v176 as i64) as i128);
            l.v152 = l.v9;
            l.v153 = l.v145;
            l.v151 = (0_i64 as i8);
            return Some(if (l.v192 < 3_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(69);
        }
        63 => {
            return Some(64);
        }
        64 => {
            // v135 += 12;
            l.v134 = l.v192;
            l.v150 = 0_i64;
            l.v137 = l.v150;
            return Some(54);
        }
        65 => {
            return Some(86);
        }
        66 => {
            return Some(67);
        }
        67 => {
            // *(int32_t *)(v16 + 8) = 0;
            // *(int64_t *)v16 = 0;
            l.v9 = l.v18;
            return Some(if false { 68 } else { 83 });
        }
        68 => {
            l.v152 = l.v18;
            l.v153 = 0_i64;
            l.v151 = (0_i64 as i8);
            return Some(69);
        }
        69 => {
            l.v198 = ((l.v4 as i64).wrapping_sub(1_i64));
            l.v199 = (0_i64 as u64);
            l.v200 = (0_i64 as u64);
            l.v195 = (0_i64 as u64);
            l.v193 = l.v152;
            l.v194 = l.v153;
            return Some(if ((l.v195 as i64) < 3_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(95);
        }
        71 => {
            return Some(82);
        }
        72 => {
            l.v197 = ((l.v154 as i64) as i128);
            l.v201 = (0_i64 as u64);
            l.v202 = (0_i64 as u64);
            l.v203 = 0_i64;
            l.v196 = ((l.v153.wrapping_add(12_i64)) as u64);
            return Some(if ((l.v196 as i64) >= 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(115);
        }
        74 => {
            return Some(81);
        }
        75 => {
            l.v193 = l.v152;
            l.v194 = l.v153;
            return Some(if (l.v152 < 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(95);
        }
        77 => {
            return Some(80);
        }
        78 => {
            return Some(115);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xc14ca0 | source=crates/kr-render/src/geom.rs:431 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c14ca0_part2(l: &mut LocalsC14CA0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(85);
        }
        83 => {
            return Some(53);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            panic!("index out of bounds");
            l.v10 = l.v9;
            l.v13 = l.v137;
            l.v5 = l.v134;
            l.v138 = l.v135;
            l.v139 = l.size;
            return Some(87);
        }
        87 => {
            panic!("index out of bounds");
            l.v8 = l.v140;
            l.v11 = l.v10;
            l.v6 = l.v5;
            l.v141 = l.v138;
            l.v142 = l.v139;
            return Some(88);
        }
        88 => {
            panic!("index out of bounds");
            l.v12 = l.v11;
            l.v14 = l.v8;
            l.v7 = l.v6;
            l.v143 = l.v141;
            l.v144 = l.v142;
            return Some(51);
        }
        89 => {
            return Some(90);
        }
        90 => {
            // *(int32_t *)(v15 + 8) = 0;
            // *(int64_t *)v15 = 0;
            l.v204 = (l.v15.wrapping_add(12_i64));
            l.v205 = (l.v17.wrapping_sub(1_i64));
            l.v206 = l.v205;
            l.v207 = l.v204;
            l.v16 = l.v204;
            return Some(91);
        }
        91 => {
            return Some(if (l.v205 != 0_i64) { 92 } else { 93 });
        }
        92 => {
            // *(int32_t *)(v207 + 8) = 0;
            // *(int64_t *)v207 = 0;
            l.v204 = (l.v207.wrapping_add(12_i64));
            l.v205 = (l.v206.wrapping_sub(1_i64));
            l.v206 = l.v205;
            l.v207 = l.v204;
            l.v16 = l.v204;
            return Some(91);
        }
        93 => {
            return Some(67);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v208 = (0_i64 as i128);
            l.v209 = l.v193;
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = (0_i64 as i128);
            // __asm_xorps(v213, v213);
            l.v215 = (0_i64 as i128);
            l.v216 = (0_i64 as i32);
            return Some(if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v216 as i64).wrapping_rem(_d) } })) { 96 } else { 97 });
        }
        96 => {
            l.v218 = (0_i64 as i128);
            l.v219 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            return Some(98);
        }
        97 => {
            l.v218 = (0_i64 as i128);
            l.v219 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            return Some(98);
        }
        98 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v220 = (l.v194.wrapping_add(48_i64));
            // *(int32_t *)(v194 + 12) = (int32_t)__asm_movss_96(v218);
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v194 + 16) = (int32_t)__asm_movss_96(v219);
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v194 + 20) = (int32_t)__asm_movss_96(v217);
            l.v221 = l.v209;
            return Some(99);
        }
        99 => {
            return Some(if (l.v220 != 0_i64) { 100 } else { 107 });
        }
        100 => {
            l.v222 = (l.v209.wrapping_add(12_i64));
            l.v209 = l.v222;
            l.v223 = l.v220;
            l.v221 = l.v222;
            return Some(if (l.v222 == (l.v152.wrapping_add(l.size))) { 101 } else { 103 });
        }
        101 => {
            return Some(107);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = (0_i64 as i128);
            // __asm_xorps(v213, v213);
            l.v215 = (0_i64 as i128);
            l.v216 = (0_i64 as i32);
            return Some(if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v216 as i64).wrapping_rem(_d) } })) { 104 } else { 105 });
        }
        104 => {
            l.v218 = (0_i64 as i128);
            l.v219 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            return Some(106);
        }
        105 => {
            l.v218 = (0_i64 as i128);
            l.v219 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            return Some(106);
        }
        106 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v220 = (l.v223.wrapping_add(48_i64));
            // *(int32_t *)(v223 + 12) = (int32_t)__asm_movss_96(v218);
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v223 + 16) = (int32_t)__asm_movss_96(v219);
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v223 + 20) = (int32_t)__asm_movss_96(v217);
            l.v221 = l.v209;
            return Some(99);
        }
        107 => {
            return Some(109);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.result = l.v221;
            return Some(if ((l.v151 as i64) == 0_i64) { 110 } else { 112 });
        }
        110 => {
            // free((int64_t *)v152);
            l._ret = 0_i64;
            return None;
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l._ret = l.result;
            return None;
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v224 = ((l.v195 as i64).wrapping_add(1_i64));
            l.v225 = 0_i64;
            l.v226 = (0_i64 as i128);
            l.v227 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v230 = (0_i64 as i128);
            l.v231 = (0_i64 as i128);
            l.v232 = (0_i64 as i128);
            l.v233 = 0_i64;
            l.v234 = (l.v233.wrapping_add(l.v152));
            l.v235 = (0_i64 as i128);
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v238 = (0_i64 as i128);
            // field: MeshOut::flags (u32 @ +36)
            l.v239 = (0_i64 as i128);
            l.v240 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            // field: MeshIn::flags (u32 @ +20)
            l.v246 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v247 = (0_i64 as i128);
            // field: CSurf::has_normal (bool @ +44)
            l.v248 = (0_i64 as i128);
            l.v249 = (0_i64 as i128);
            l.v250 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            l.v253 = (0_i64 as i128);
            l.v254 = (0_i64 as i128);
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = (0_i64 as i128);
            l.v262 = (0_i64 as i128);
            l.v263 = 0_i64;
            l.v264 = 0_i64;
            // *(int32_t *)(v264 + v196) = (int32_t)v263;
            l.v265 = 0_i64;
            l.v266 = (l.v264.wrapping_add(l.v153));
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v266 + 16) = (int32_t)v265;
            l.v267 = (0_i64 as i128);
            // __asm_movlps(*(int64_t *)(v266 + 60), v267);
            // __asm_movq_102(*(int64_t *)(v266 + 108), __asm_punpckhdq(__asm_movdqa(v260), v261));
            // __asm_movlps(*(int64_t *)(v266 + 156), __asm_shufps(__asm_shufps(v261, v260, -1), v260, -30));
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v266 + 20) = (int32_t)__asm_movd_104(v262);
            // field: Pulled::idx (u32 @ +68) | *(int32_t *)(v266 + 68) = (int32_t)__asm_movd_104(__asm_pshufd(v262, 85));
            // *(int32_t *)(v266 + 116) = (int32_t)__asm_movd_104(__asm_pshufd(v262, -18));
            // *(int32_t *)(v266 + 164) = (int32_t)__asm_movd_104(__asm_pshufd(v262, -1));
            l.v268 = (l.v225.wrapping_sub(4_i64));
            // v233 += 48;
            l.v269 = l.v268;
            return Some(116);
        }
        116 => {
            return Some(if (l.v268 != 0_i64) { 117 } else { 118 });
        }
        117 => {
            l.v234 = (l.v233.wrapping_add(l.v152));
            l.v235 = (0_i64 as i128);
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v238 = (0_i64 as i128);
            // field: MeshOut::flags (u32 @ +36)
            l.v239 = (0_i64 as i128);
            l.v240 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            // field: MeshIn::flags (u32 @ +20)
            l.v246 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v247 = (0_i64 as i128);
            // field: CSurf::has_normal (bool @ +44)
            l.v248 = (0_i64 as i128);
            l.v249 = (0_i64 as i128);
            l.v250 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            l.v253 = (0_i64 as i128);
            l.v254 = (0_i64 as i128);
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = (0_i64 as i128);
            l.v262 = (0_i64 as i128);
            l.v263 = 0_i64;
            l.v264 = 0_i64;
            // *(int32_t *)(v264 + v196) = (int32_t)v263;
            l.v265 = 0_i64;
            l.v266 = (l.v264.wrapping_add(l.v153));
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v266 + 16) = (int32_t)v265;
            l.v267 = (0_i64 as i128);
            // __asm_movlps(*(int64_t *)(v266 + 60), v267);
            // __asm_movq_102(*(int64_t *)(v266 + 108), __asm_punpckhdq(__asm_movdqa(v260), v261));
            // __asm_movlps(*(int64_t *)(v266 + 156), __asm_shufps(__asm_shufps(v261, v260, -1), v260, -30));
            // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v266 + 20) = (int32_t)__asm_movd_104(v262);
            // field: Pulled::idx (u32 @ +68) | *(int32_t *)(v266 + 68) = (int32_t)__asm_movd_104(__asm_pshufd(v262, 85));
            // *(int32_t *)(v266 + 116) = (int32_t)__asm_movd_104(__asm_pshufd(v262, -18));
            // *(int32_t *)(v266 + 164) = (int32_t)__asm_movd_104(__asm_pshufd(v262, -1));
            l.v268 = (l.v269.wrapping_sub(4_i64));
            // v233 += 48;
            l.v269 = l.v268;
            return Some(116);
        }
        118 => {
            l.v270 = 0_i64;
            l.v193 = l.v270;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v194 = 0_i64;
            l.v221 = l.v270;
            return Some(if (l.v224 == l.v225) { 119 } else { 121 });
        }
        119 => {
            return Some(109);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xc14ca0 | source=crates/kr-render/src/geom.rs:431 | blocks=120..124
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c14ca0_part3(l: &mut LocalsC14CA0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            return Some(95);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc14ca0 | size=3259B | source=crates/kr-render/src/geom.rs:431
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:417 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c14ca0(a1: i64) -> i64 {
    let mut l = LocalsC14CA0 {
        a1,
        mem: Vec::new(),
        result: 0_i64,
        size: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i32,
        v122: 0_u32,
        v123: 0_u32,
        v124: false,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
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
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i8,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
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
        v196: 0_u64,
        v197: 0_i128,
        v198: 0_i64,
        v199: 0_u64,
        v2: 0_i128,
        v20: 0_i128,
        v200: 0_u64,
        v201: 0_u64,
        v202: 0_u64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i128,
        v209: 0_i64,
        v21: 0_i128,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i32,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i128,
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i128,
        v230: 0_i128,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i128,
        v239: 0_i128,
        v24: 0_i64,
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
        v250: 0_i128,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i128,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i128,
        v270: 0_i64,
        v28: 0_i128,
        v29: 0_i128,
        v3: 0_i64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_u64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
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
        v7: 0_i64,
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
        v8: 0_i64,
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
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c14ca0_part0(&mut l, _pc),
            1 => sub_c14ca0_part1(&mut l, _pc),
            2 => sub_c14ca0_part2(&mut l, _pc),
            3 => sub_c14ca0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xc1ef20 | size=355B | source=crates/kr-render/src/geom.rs:503
// attributed_module=kr_render::geom | attr_crate=kr-render | attr_source=crates/kr-render/src/geom.rs:503 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c1ef20(a1: i64, result2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut v1: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v3: u64 = 0_u64;
    let mut v30: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    // field: Frame::fog_color ([f32; 4] @ +272)
    v1 = (0_i64 as u64);
    if ((v1 as i64) < 3_i64) {
        return result;
    }
    v2 = 0_i64;
    v3 = (0_i64 as u64);
    v4 = 0_i64;
    if ((v3 as i64) <= v4) {
        panic!("index out of bounds");
    }
    // field: CFrag::mpos ([f32; 3] @ +240)
    v6 = 0_i64;
    v7 = (0_i64 as i128);
    v8 = 0_i64;
    v9 = 0_i64;
    // field: Material::uv0 ([f32; 4] @ +32)
    v10 = (v6.wrapping_add(32_i64));
    // *(int64_t *)(v10 + v8) = v9;
    v11 = 0_i64;
    v12 = (v6.wrapping_add(40_i64));
    // *(int32_t *)(v12 + v8) = (int32_t)v11;
    // field: CSurf::has_normal (bool @ +44)
    v13 = (v6.wrapping_add(44_i64));
    // *(int32_t *)(v13 + v8) = 0x3f800000;
    v14 = 0_i64;
    if ((v3 as i64) <= v14) {
        panic!("index out of bounds");
    }
    // field: MeshIn::flags (u32 @ +20)
    v15 = (0_i64 as i128);
    v16 = 0_i64;
    // *(int64_t *)(v16 + v10) = __asm_movsd_111(__asm_movsd(*(int64_t *)(result2 + 12)));
    // *(int32_t *)(v16 + v12) = (int32_t)__asm_movss_96(v15);
    // *(int32_t *)(v16 + v13) = 0x3f800000;
    v17 = 0_i64;
    if ((v3 as i64) <= v17) {
        panic!("index out of bounds");
    }
    // field: Material::uv0 ([f32; 4] @ +32)
    v18 = (0_i64 as i128);
    v19 = 0_i64;
    // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v19 + v10) = __asm_movsd_111(__asm_movsd(*(int64_t *)(result2 + 24)));
    // *(int32_t *)(v19 + v12) = (int32_t)__asm_movss_96(v18);
    // *(int32_t *)(v19 + v13) = 0x3f800000;
    if ((v1 as i64) < 6_i64) {
        return result2;
    }
    v20 = 0_i64;
    if ((v3 as i64) <= v20) {
        panic!("index out of bounds");
    }
    // field: MeshOut::flags (u32 @ +36)
    v21 = (0_i64 as i128);
    // field: CSurf::has_normal (bool @ +44)
    v22 = (0_i64 as i128);
    v23 = 0_i64;
    // __asm_movlps(*(int64_t *)(v23 + v10), v21);
    // *(int32_t *)(v23 + v12) = (int32_t)__asm_movss_96(v22);
    // *(int32_t *)(v23 + v13) = 0x3f800000;
    // field: Material::emissive ([f32; 4] @ +16)
    v24 = 0_i64;
    if ((v3 as i64) <= v24) {
        panic!("index out of bounds");
    }
    // field: SceneSlot::generations (Vec<u32> @ +48)
    v25 = (0_i64 as i128);
    v26 = (0_i64 as i128);
    v27 = 0_i64;
    // __asm_movlps(*(int64_t *)(v27 + v10), v25);
    // *(int32_t *)(v27 + v12) = (int32_t)__asm_movss_96(v26);
    // *(int32_t *)(v27 + v13) = 0x3f800000;
    // field: MeshIn::flags (u32 @ +20)
    v28 = 0_i64;
    if ((v3 as i64) <= v28) {
        panic!("index out of bounds");
    }
    v29 = (0_i64 as i128);
    // field: Pulled::idx (u32 @ +68)
    v30 = (0_i64 as i128);
    result3 = 0_i64;
    // __asm_movlps(*(int64_t *)(result3 + v10), v29);
    // *(int32_t *)(result3 + v12) = (int32_t)__asm_movss_96(v30);
    // *(int32_t *)(result3 + v13) = 0x3f800000;
    return result3;
    0_i64
}

// evidence=native-neighbor | addr=0xc15960 | size=5105B | source=crates/kr-render/src/geom.rs:? | panic_locs=0
pub fn sub_c15960() {
    todo!()
}
