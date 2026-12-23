// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/wheel.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xd8c8b9 | source=crates/kr-screens/src/store/wheel.rs:168 | blocks=93 | chunks=3
#[allow(dead_code)]
struct LocalsD8C8B9 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    v1: i128,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i128,
    v110: i128,
    v111: i64,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i64,
    v117: i64,
    v118: i128,
    v119: i64,
    v12: i128,
    v120: i64,
    v121: i64,
    v122: i64,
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
    v133: i32,
    v134: i64,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i128,
    v151: i64,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: i64,
    v156: i64,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: i128,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i32,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i128,
    v183: i64,
    v185: i64,
    v186: u32,
    v187: i64,
    v188: i128,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: u64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i128,
    v32: i128,
    v33: i64,
    v34: i128,
    v35: i64,
    v36: i128,
    v37: i64,
    v38: i128,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: i128,
    v50: u64,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i64,
    v55: i64,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i128,
    v70: i128,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i64,
    v8: i64,
    v80: i128,
    v81: i32,
    v83: i128,
    v84: i128,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i128,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/3 | addr=0xd8c8b9 | source=crates/kr-screens/src/store/wheel.rs:168 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d8c8b9_part0(l: &mut LocalsD8C8B9, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // __asm_movsd_93(v1);
            l.v2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = (l.a1.wrapping_add(184_i64));
            l.v5 = (0_i64 as i128);
            // __asm_ucomisd_96(__asm_movsd(0x3ff0000000000000), v5);
            return Some(if (0_i64 > 264_i64) { 1 } else { 2 });
        }
        1 => {
            l.v7 = (0_i64 as i128);
            // *v4 = __asm_movsd_93(__asm_minsd(__asm_movsd(0x3ff0000000000000), v7));
            return Some(2);
        }
        2 => {
            l.v8 = (l.a1.wrapping_add(192_i64));
            l.v9 = (0_i64 as i128);
            l.v10 = (l.a1.wrapping_add(200_i64));
            l.v11 = (0_i64 as i128);
            // __asm_ucomisd_96(v11, v9);
            return Some(if (0_i64 > 264_i64) { 3 } else { 4 });
        }
        3 => {
            l.v12 = (0_i64 as i128);
            // *v8 = __asm_movsd_93(v12);
            // __asm_ucomisd_96(v12, v11);
            // *v8 = __asm_movsd_93(v11);
            return Some(4);
        }
        4 => {
            l.v14 = 0_i64;
            l.v15 = (l.a1.wrapping_add(40_i64));
            l.v16 = (l.a1.wrapping_add(32_i64));
            l.v17 = (l.a1.wrapping_add(8_i64));
            l.v18 = (l.a1.wrapping_add(16_i64));
            l.v19 = (l.a1.wrapping_add(64_i64));
            l.v20 = (l.a1.wrapping_add(56_i64));
            l.v21 = (l.a1.wrapping_add(208_i64));
            l.v22 = 0_i64;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 22 });
        }
        6 => {
            l.v23 = (l.v22 as u64);
            return Some(if (0_i64 == (l.v23 as i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(23);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v22 = ((l.v23 as i64).wrapping_add(1_i64));
            // unsigned char v24 = llvm_ctpop_i8((char)v22);
            l.v25 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v26 = 0_i64;
            // __asm_ucomisd(__asm_movsd((int64_t)v13), *(int64_t *)v26);
            return Some(10);
        }
        10 => {
            return Some(if (l.v22 == 0_i64) { 11 } else { 15 });
        }
        11 => {
            l.v23 = (0_i64 as u64);
            return Some(if (0_i64 == (l.v23 as i64)) { 12 } else { 14 });
        }
        12 => {
            return Some(23);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v22 = ((l.v23 as i64).wrapping_add(1_i64));
            // v24 = llvm_ctpop_i8((char)v22);
            l.v25 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v26 = 0_i64;
            // __asm_ucomisd(__asm_movsd((int64_t)v13), *(int64_t *)v26);
            return Some(10);
        }
        15 => {
            l.v27 = (0_i64 as i128);
            return Some(if ((l.v23 as i64) < 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v27 = (0_i64 as i128);
            return Some(17);
        }
        17 => {
            l.v28 = 0_i64;
            l.v29 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v33 = 0_i64;
            l.v34 = (0_i64 as i128);
            l.v35 = l.v33;
            // *v35 = __asm_movsd_93(__asm_addsd_100(v34, *v35));
            l.v36 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 18 } else { 19 });
        }
        18 => {
            l.v36 = (0_i64 as i128);
            return Some(19);
        }
        19 => {
            l.v13 = (0_i64 as i128);
            l.v37 = 0_i64;
            l.v38 = (0_i64 as i128);
            l.v39 = 0_i64;
            l.v40 = 0_i64;
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            // *v21 = __asm_movsd_93(v43);
            // __asm_ucomisd_96(__asm_xorpd(v38, v38), v43);
            // *v21 = __asm_movsd_93(__asm_addsd_100(__asm_movapd_98(v43), 0x4000c152382d7365));
            l.v44 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v45 = 0_i64;
            l.v46 = (0_i64 as i128);
            // __asm_ucomisd_96(__asm_divsd(__asm_movsd(0x3f689374bc6a7efa), v28), __asm_movapd_98(__asm_andpd(v46, g40)));
            l.v47 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v48 = 0_i64;
            // *(int64_t *)v48 = __asm_movsd_93(__asm_movsd((int64_t)v13));
            l.v49 = (0_i64 as u64);
            l.v50 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 20 } else { 21 });
        }
        20 => {
            // __asm_ucomisd(__asm_movsd(*(int64_t *)*v16), *(int64_t *)*v17);
            return Some(21);
        }
        21 => {
            return Some(5);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v51 = (l.a1.wrapping_add(176_i64));
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = 0_i64;
            l.v55 = (l.a1.wrapping_add(225_i64));
            return Some(if (0_i64 == 0_i64) { 24 } else { 27 });
        }
        24 => {
            return Some(if (l.a5 != 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            // __asm_divsd_104(__asm_movapd_98(v52), __asm_divsd(__asm_mulsd(v58, v57), 0x4084000000000000));
            // __asm_divsd_104(__asm_movapd_98(v52), __asm_divsd(__asm_mulsd_103(v57, v2), 0x4076800000000000));
            // __asm_movapd_98(v52);
            // function_d8d676((int64_t)&v56, 20);
            l.v59 = (l.a1.wrapping_add(72_i64));
            // function_f278d1(*(int64_t *)v59, *(int64_t *)(a1 + 80));
            // *(int64_t *)(a1 + 88) = (int64_t)v1;
            // __asm_movupd_97(*(int128_t *)v59, __asm_movupd(0));
            return Some(26);
        }
        26 => {
            // *v55 = 1;
            return Some(27);
        }
        27 => {
            l.v60 = 0_i64;
            // function_f28f96((int64_t *)&v56, *v16, *v15);
            l.v61 = (0_i64 as i128);
            // __asm_movsd_93(v61);
            l.v62 = 0_i64;
            l.v63 = (l.a1.wrapping_add(226_i64));
            l.v64 = (0_i64 as i8);
            l.v65 = (l.a1.wrapping_add(224_i64));
            return Some(if (0_i64 == 0_i64) { 28 } else { 34 });
        }
        28 => {
            return Some(if (0_i64 != 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(41);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(87);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(40);
        }
        34 => {
            return Some(if ((l.v64 as i64) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(87);
        }
        36 => {
            return Some(39);
        }
        37 => {
            return Some(41);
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

// split-helper 2/3 | addr=0xd8c8b9 | source=crates/kr-screens/src/store/wheel.rs:168 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d8c8b9_part1(l: &mut LocalsD8C8B9, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            // *v63 = 0;
            l.v66 = (l.a1.wrapping_add(120_i64));
            // function_edaa9d(*(int64_t *)v66, *(int64_t *)(a1 + 128));
            // *(int64_t *)(a1 + 152) = v62;
            l.v67 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(a1 + 136), __asm_movups(0));
            // __asm_movups_92(*(int128_t *)v66, v67);
            l.v68 = 0_i64;
            l.v69 = 0_i64;
            // function_1307460(v69);
            l.v70 = (0_i64 as i128);
            // *(int32_t *)(v69 + 452) = (int32_t)__asm_movss_95(v70);
            // *(int32_t *)(v69 + 456) = (int32_t)__asm_movss_95(v70);
            l.v71 = 0_i64;
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            // __asm_movapd(v78);
            // function_1306580(v69, &g347, 7);
            l.v79 = (l.v69.wrapping_add(376_i64));
            // *v79 = 0;
            // __asm_cvtsd2ss(v54);
            // __asm_movss(0x40c90fdb);
            l.v80 = (0_i64 as i128);
            l.v81 = (l.v71 as i32);
            // __asm_movaps(__asm_movss(v81));
            // unsigned char v82 = llvm_ctpop_i8((char)((int32_t)&g347 ^ (int32_t)&g347));
            // function_13072d0();
            // function_112c5e0(v69);
            // function_1128bc0(v69);
            // function_1125fb0(v69);
            l.v83 = (0_i64 as i128);
            // function_1307bb0();
            l.v84 = (0_i64 as i128);
            l.v85 = 0_i64;
            // __asm_ucomisd_96(v84, __asm_xorpd(v83, v83));
            l.v86 = (l.a1.wrapping_add(96_i64));
            l.v87 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 42 } else { 52 });
        }
        42 => {
            l.v88 = (0_i64 as i128);
            l.v89 = l.v87;
            l.v90 = l.a2;
            l.v91 = ((l.v88 as i64) as i128);
            return Some(if (l.v87 != 0_i64) { 43 } else { 50 });
        }
        43 => {
            l.v13 = (0_i64 as i128);
            l.v92 = 0_i64;
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = (0_i64 as i128);
            return Some(44);
        }
        44 => {
            return Some(if (l.v94 == 0_i64) { 45 } else { 49 });
        }
        45 => {
            l.v96 = (0_i64 as i128);
            l.v97 = (l.v89.wrapping_sub(168_i64));
            l.v89 = l.v97;
            // v90 += 168;
            l.v98 = l.v93;
            l.v91 = ((l.v96 as i64) as i128);
            return Some(if (l.v97 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(51);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v13 = (0_i64 as i128);
            l.v92 = 0_i64;
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = (0_i64 as i128);
            return Some(44);
        }
        49 => {
            l.v91 = (0_i64 as i128);
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v99 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            // function_1fa2670(v102, v101);
            l.v103 = (0_i64 as i128);
            // function_1307870(v69, __asm_cvtsd2ss_106(__asm_addsd(__asm_mulsd_103(v103, -0x3ff6de04abbbd2e8), v102)));
            return Some(52);
        }
        52 => {
            l.v104 = (0_i64 as i128);
            // __asm_movss_95(v104);
            l.v105 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v106 = l.a2;
            return Some(if (l.v87 != 0_i64) { 53 } else { 57 });
        }
        53 => {
            l.v108 = 0_i64;
            // function_d8d90b(&v107, *(int64_t *)(v106 + 72), v108, v105);
            // function_d1e053(v69, &v107);
            // *v79 = 0;
            l.v109 = 0_i64;
            l.v110 = (0_i64 as i128);
            l.v111 = 0_i64;
            // function_cd54ad(v86, v110);
            l.v112 = (0_i64 as i128);
            // __asm_movsd(0x100000000 * v111 >> 32);
            // function_d8d93d();
            l.v113 = (0_i64 as i128);
            // __asm_ucomisd_96(v113, __asm_xorpd(v112, v112));
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v116 = (l.v87.wrapping_sub(168_i64));
            l.v117 = l.v116;
            // v106 += 168;
            l.v118 = ((l.v115 as i64) as i128);
            return Some(54);
        }
        54 => {
            return Some(if (l.v116 != 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v108 = 0_i64;
            // function_d8d90b(&v107, *(int64_t *)(v106 + 72), v108, v118);
            // function_d1e053(v69, &v107);
            // *v79 = 0;
            l.v109 = 0_i64;
            l.v110 = (0_i64 as i128);
            l.v111 = 0_i64;
            // function_cd54ad(v86, v110);
            l.v112 = (0_i64 as i128);
            // __asm_movsd(0x100000000 * v111 >> 32);
            // function_d8d93d();
            l.v113 = (0_i64 as i128);
            // __asm_ucomisd_96(v113, __asm_xorpd(v112, v112));
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v116 = (l.v117.wrapping_sub(168_i64));
            l.v117 = l.v116;
            // v106 += 168;
            l.v118 = ((l.v115 as i64) as i128);
            return Some(54);
        }
        56 => {
            return Some(57);
        }
        57 => {
            // function_1127620(v69);
            return Some(if (l.v60 == 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v119 = (l.v14.wrapping_add(16_i64));
            l.v121 = (l.v14.wrapping_sub(8_i64));
            l.v120 = (l.v14.wrapping_add(64_i64));
            return Some(76);
        }
        59 => {
            // function_1125fb0(v69);
            // __asm_movss_95(__asm_cvtsd2ss_106(__asm_mulsd_103(__asm_movsd(0x3feccccccccccccd), v54)));
            l.v122 = (l.v14.wrapping_add(16_i64));
            l.v123 = (0_i64 as i128);
            l.v124 = (l.v14.wrapping_sub(8_i64));
            l.v125 = ((l.v123 as i64) as i128);
            return Some(if (l.v87 != 0_i64) { 60 } else { 68 });
        }
        60 => {
            l.v126 = (l.v14.wrapping_add(48_i64));
            l.v127 = (l.v14.wrapping_add(32_i64));
            l.v128 = (l.v14.wrapping_add(72_i64));
            l.v129 = l.v87;
            l.v130 = 0_i64;
            l.v131 = 0_i64;
            l.v132 = l.v130;
            return Some(if (l.v130 < 4_i64) { 61 } else { 62 });
        }
        61 => {
            l.v133 = (0_i64 as i32);
            l.v131 = 0_i64;
            l.v132 = (l.v130.wrapping_add(1_i64));
            return Some(62);
        }
        62 => {
            l.v134 = l.v132;
            // *v124 = 7;
            // function_d8d90b(&v107, v131, 7, v123);
            // function_d1e053(v69, &v107);
            // *v79 = 0;
            // *v126 = __asm_movsd_93(__asm_movsd(*v8));
            l.v135 = (0_i64 as i128);
            // *v127 = __asm_movsd_93(v135);
            // function_cd54ad(v86, v135);
            l.v136 = (0_i64 as i128);
            // __asm_movsd(*v127);
            // function_d8d93d();
            l.v137 = (0_i64 as i128);
            // __asm_ucomisd_96(v137, __asm_xorpd(v136, v136));
            l.v138 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
            // *(int64_t *)&v13 = __asm_movsd_93(__asm_addsd(v139, v138));
            // *v128 = *v128 + 168;
            // v129 -= 168;
            l.v140 = (0_i64 as i128);
            l.v125 = ((l.v140 as i64) as i128);
            return Some(63);
        }
        63 => {
            return Some(if (l.v129 != 0_i64) { 64 } else { 67 });
        }
        64 => {
            l.v130 = l.v134;
            l.v131 = 0_i64;
            l.v132 = l.v130;
            return Some(if (l.v130 < 4_i64) { 65 } else { 66 });
        }
        65 => {
            l.v133 = (0_i64 as i32);
            l.v131 = 0_i64;
            l.v132 = (l.v130.wrapping_add(1_i64));
            return Some(66);
        }
        66 => {
            l.v134 = l.v132;
            // *v124 = 7;
            // function_d8d90b(&v107, v131, 7, v140);
            // function_d1e053(v69, &v107);
            // *v79 = 0;
            // *v126 = __asm_movsd_93(__asm_movsd(*v8));
            l.v135 = (0_i64 as i128);
            // *v127 = __asm_movsd_93(v135);
            // function_cd54ad(v86, v135);
            l.v136 = (0_i64 as i128);
            // __asm_movsd(*v127);
            // function_d8d93d();
            l.v137 = (0_i64 as i128);
            // __asm_ucomisd_96(v137, __asm_xorpd(v136, v136));
            l.v138 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
            // *(int64_t *)&v13 = __asm_movsd_93(__asm_addsd(v139, v138));
            // *v128 = *v128 + 168;
            // v129 -= 168;
            l.v140 = (0_i64 as i128);
            l.v125 = ((l.v140 as i64) as i128);
            return Some(63);
        }
        67 => {
            return Some(68);
        }
        68 => {
            // *v79 = 0;
            // __asm_movss(0x40c90fdb);
            // __asm_xorpd(v80, v80);
            // __asm_movaps(v125);
            l.v141 = (l.v14.wrapping_add(64_i64));
            // __asm_movss(*(int32_t *)v141);
            // function_13072d0();
            // function_112c5e0(v69);
            // *(int32_t *)(v69 + 244) = 0x40000000;
            // *v124 = 7;
            // function_13070f0(v69, &g348, 7);
            // function_1128e00(v69);
            // function_1127620(v69);
            l.v119 = l.v122;
            l.v121 = l.v124;
            l.v120 = l.v141;
            return Some(if (0_i64 == 0_i64) { 69 } else { 75 });
        }
        69 => {
            l.v142 = 0_i64;
            l.v119 = l.v122;
            l.v121 = l.v124;
            l.v120 = l.v141;
            return Some(if (l.v142 != 0_i64) { 70 } else { 74 });
        }
        70 => {
            l.v143 = l.v142;
            // function_d8d9bb(__asm_movsd(*(int64_t *)(v14 + 96)));
            // v143 -= 56;
            l.v119 = l.v122;
            l.v121 = l.v124;
            l.v120 = l.v141;
            return Some(71);
        }
        71 => {
            return Some(if (l.v143 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            // function_d8d9bb(__asm_movsd(*(int64_t *)(v14 + 96)));
            // v143 -= 56;
            l.v119 = l.v122;
            l.v121 = l.v124;
            l.v120 = l.v141;
            return Some(71);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v144 = 0_i64;
            l.v145 = (l.v69.wrapping_add(160_i64));
            // *(int128_t *)v145 = (int128_t)v144;
            l.v146 = (0_i64 as i128);
            l.v147 = (l.v69.wrapping_add(252_i64));
            // __asm_movlps(*v147, v146);
            l.v148 = (l.v69.wrapping_add(260_i64));
            // *v148 = 0;
            l.v149 = l.v120;
            // *v149 = v145;
            l.v150 = (0_i64 as i128);
            l.v151 = (l.v14.wrapping_add(24_i64));
            l.v152 = (0_i64 as i128);
            l.v153 = (0_i64 as i128);
            l.v154 = (0_i64 as i128);
            l.v155 = 0_i64;
            l.v156 = (l.v14.wrapping_add(48_i64));
            // *v156 = (int32_t)v155;
            l.v157 = (0_i64 as i128);
            l.v158 = 0_i64;
            l.v159 = (l.v14.wrapping_add(96_i64));
            // *v159 = v158;
            l.v160 = (0_i64 as i128);
            l.v161 = 0_i64;
            l.v162 = (l.v14.wrapping_add(32_i64));
            // *v162 = (int32_t)v161;
            l.v163 = (0_i64 as i128);
            // *(int64_t *)&v13 = *v15;
            l.v164 = 0_i64;
            l.v165 = (l.v14.wrapping_add(72_i64));
            // *v165 = (int32_t)v164;
            // *v121 = 1;
            return Some(if (0_i64 != 0_i64) { 77 } else { 81 });
        }
        77 => {
            l.v166 = (l.v14.wrapping_add(120_i64));
            l.v167 = 0_i64;
            l.v168 = (l.v167.wrapping_add(1_i64));
            // function_1125fb0(v69);
            // __asm_movaps(__asm_movss(*v119));
            // function_1307bb0();
            l.v169 = 0_i64;
            // function_1307870(v69, __asm_cvtsd2ss(*(int64_t *)v169));
            // *v121 = 112;
            l.v170 = 0_i64;
            // *(int64_t *)v170 = 0;
            // *(int32_t *)(v170 + 8) = (int32_t)__asm_movss_95(__asm_movss(*v156));
            // *(int32_t *)(v170 + 28) = 1;
            // *(int32_t *)(v170 + 32) = (int32_t)__asm_movss_95(__asm_movss(*v162));
            // *(int32_t *)(v170 + 36) = 0;
            // *(int32_t *)(v170 + 56) = 1;
            // *(int32_t *)(v170 + 60) = (int32_t)__asm_movss_95(__asm_movss(*v165));
            // *(int32_t *)(v170 + 64) = 0;
            // *(int32_t *)(v170 + 84) = 4;
            // *(int64_t *)v166 = 4;
            // *(int64_t *)(v14 + 128) = v170;
            // *(int64_t *)(v14 + 136) = 4;
            // *v121 = 7;
            // function_1306580(v69, &g351, 7);
            // function_1307940(v69, v166);
            // function_1128bc0(v69);
            // function_1127620(v69);
            return Some(78);
        }
        78 => {
            return Some(if (0_i64 != l.v168) { 79 } else { 80 });
        }
        79 => {
            l.v167 = l.v168;
            l.v168 = (l.v167.wrapping_add(1_i64));
            // function_1125fb0(v69);
            // __asm_movaps(__asm_movss(*v119));
            // function_1307bb0();
            l.v169 = 0_i64;
            // function_1307870(v69, __asm_cvtsd2ss(*(int64_t *)v169));
            // *v121 = 112;
            l.v170 = 0_i64;
            // *(int64_t *)v170 = 0;
            // *(int32_t *)(v170 + 8) = (int32_t)__asm_movss_95(__asm_movss(*v156));
            // *(int32_t *)(v170 + 28) = 1;
            // *(int32_t *)(v170 + 32) = (int32_t)__asm_movss_95(__asm_movss(*v162));
            // *(int32_t *)(v170 + 36) = 0;
            // *(int32_t *)(v170 + 56) = 1;
            // *(int32_t *)(v170 + 60) = (int32_t)__asm_movss_95(__asm_movss(*v165));
            // *(int32_t *)(v170 + 64) = 0;
            // *(int32_t *)(v170 + 84) = 4;
            // *(int64_t *)v166 = 4;
            // *(int64_t *)(v14 + 128) = v170;
            // *(int64_t *)(v14 + 136) = 4;
            // *v121 = 7;
            // function_1306580(v69, &g351, 7);
            // function_1307940(v69, v166);
            // function_1128bc0(v69);
            // function_1127620(v69);
            return Some(78);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xd8c8b9 | source=crates/kr-screens/src/store/wheel.rs:168 | blocks=80..93
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d8c8b9_part2(l: &mut LocalsD8C8B9, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            // __asm_cvtsd2ss(*v159);
            // __asm_movaps(__asm_movss(*v119));
            // function_d8db8c();
            l.v171 = (0_i64 as i32);
            // *v121 = 7;
            // function_1306580(v69, (char)v171 != 0 ? &g349 : &g347, 7);
            // function_1307940(v69, v14 + 240);
            // function_1128bc0(v69);
            // *(int128_t *)*v149 = (int128_t)__asm_movaps_94(__asm_movaps(g42));
            // *v147 = 0;
            // *v148 = 0;
            return Some(if (0_i64 == 1_i64) { 82 } else { 85 });
        }
        82 => {
            // *v121 = 7;
            // function_1306580(v69, (char)v171 != 0 ? &g315 : &g350, 7);
            // __asm_cvtsd2ss_106(__asm_mulsd_103(__asm_movsd(*v151), 0x3fdccccccccccccd));
            // __asm_movaps(__asm_movss(*v119));
            // function_d8db8c();
            // function_1307940(v69, v14 + 120);
            // function_1128bc0(v69);
            return Some(if (0_i64 == 1_i64) { 83 } else { 84 });
        }
        83 => {
            l.v172 = (0_i64 as i128);
            l.v173 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v175 = (0_i64 as i128);
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i128);
            l.v179 = (0_i64 as i128);
            l.v180 = (0_i64 as i128);
            l.v181 = (0_i64 as i128);
            l.v182 = (0_i64 as i128);
            // __asm_mulss(v181, v182);
            // __asm_mulss(__asm_subss(v180, v179), v182);
            // function_1305720(v69);
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v183 = 0_i64;
            // *v183 = *v183 + 1;
            // unsigned char v184 = *(char *)(v14 + 112);
            l.v185 = 0_i64;
            l.v186 = (0_i64 as u32);
            l._ret = 0_i64;
            return None;
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (0_i64 != -1_i64) { 88 } else { 91 });
        }
        88 => {
            l.v13 = (0_i64 as i128);
            l.v187 = 0_i64;
            l.v188 = (0_i64 as i128);
            return Some(if (l.v187 != 0_i64) { 89 } else { 90 });
        }
        89 => {
            // __asm_ucomisd_96(__asm_movsd(*(int64_t *)(a1 + 144)), v188);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(41);
        }
        92 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xd8c8b9 | size=3517B | source=crates/kr-screens/src/store/wheel.rs:168
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d8c8b9(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64 {
    let mut l = LocalsD8C8B9 {
        a1,
        a2,
        a3,
        a4,
        a5,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i128,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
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
        v133: 0_i32,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i64,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i128,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i64,
        v185: 0_i64,
        v186: 0_u32,
        v187: 0_i64,
        v188: 0_i128,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_i128,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i32,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i128,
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
            0 => sub_d8c8b9_part0(&mut l, _pc),
            1 => sub_d8c8b9_part1(&mut l, _pc),
            2 => sub_d8c8b9_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
