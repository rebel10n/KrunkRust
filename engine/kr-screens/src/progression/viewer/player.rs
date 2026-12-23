// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/progression/viewer/player.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xddd0be | source=crates/kr-screens/src/progression/viewer/player.rs:40 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsDDD0BE {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i64,
    v1: i64,
    v10: i128,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i64,
    v114: i128,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i128,
    v12: i32,
    v120: i64,
    v121: i64,
    v122: i128,
    v123: i64,
    v124: i128,
    v125: i64,
    v126: i64,
    v127: bool,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i8,
    v24: i128,
    v25: i32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i128,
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
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i32,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i32,
    v66: i64,
    v67: i64,
    v68: i128,
    v69: i128,
    v7: i128,
    v70: i32,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i128,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i128,
    v84: i64,
    v85: i128,
    v86: i64,
    v87: i128,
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
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xddd0be | source=crates/kr-screens/src/progression/viewer/player.rs:40 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ddd0be_part0(l: &mut LocalsDDD0BE, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a3;
            l.v3 = 0_i64;
            l.v4 = 0_i64;
            // function_dd55d0(&v5, a3);
            l.v6 = (l.v4.wrapping_add(192_i64));
            l.v8 = 0_i64;
            l.v9 = 0_i64;
            l.v11 = (l.v10 as i64);
            l.v12 = (1_i64 as i32);
            return Some(1);
        }
        1 => {
            return Some(if true { 2 } else { 49 });
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v25 = ((l.v12 as i64) as i32);
            l.v30 = l.v13;
            l.v31 = l.v20;
            l.v32 = l.v11;
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 47 });
        }
        5 => {
            l.v22 = l.v32;
            l.v19 = l.v31;
            l.v33 = l.v30;
            l.v34 = l.v9;
            l.v9 = (l.v34.wrapping_add(1_i64));
            l.v18 = l.v9;
            l.v27 = 0_i64;
            l.v35 = 0_i64;
            // function_d2a7e3((int64_t *)&v7, v35);
            l.v28 = (l.v7 as i64);
            return Some(if (l.v28 == -1_i64) { 6 } else { 7 });
        }
        6 => {
            l.v24 = (2_i64 as i128);
            l.v38 = l.v22;
            l.v37 = l.v19;
            l.v36 = l.v33;
            return Some(43);
        }
        7 => {
            return Some(if (0_i64 != 2_i64) { 8 } else { 38 });
        }
        8 => {
            // function_a5d860();
            l.v42 = 0_i64;
            return Some(if (l.v42 == 0_i64) { 9 } else { 34 });
        }
        9 => {
            l.v15 = l.v33;
            return Some(if (0_i64 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(47);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            l.v46 = 0_i64;
            l.v47 = 0_i64;
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = l.v45;
            l.v51 = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 29 });
        }
        14 => {
            l.v54 = l.v51;
            l.v55 = ((l.v49 as i64) as i128);
            l.v56 = 0_i64;
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v59 = (0_i64 as i32);
            l.v60 = ((l.v55 as i64) as i128);
            l.v61 = ((l.v57 as i64) as i128);
            return Some(if ((l.v59 as i64) != 0_i64) { 15 } else { 25 });
        }
        15 => {
            l.v62 = (l.v59 as i64);
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            l.v65 = (l.v62 as i32);
            l.v52 = 0_i64;
            l.v66 = 0_i64;
            l.v53 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(30);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v67 = 0_i64;
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v60 = ((l.v68 as i64) as i128);
            l.v61 = ((l.v69 as i64) as i128);
            return Some(19);
        }
        19 => {
            return Some(if (l.v67 != 0_i64) { 20 } else { 24 });
        }
        20 => {
            l.v62 = l.v67;
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            l.v65 = (l.v62 as i32);
            l.v52 = 0_i64;
            l.v66 = 0_i64;
            l.v53 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(30);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v67 = 0_i64;
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v60 = ((l.v68 as i64) as i128);
            l.v61 = ((l.v69 as i64) as i128);
            return Some(19);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v70 = (0_i64 as i32);
            return Some(if ((l.v70 as i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            l.v15 = (l.v70 as i64);
            return Some(76);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v49 = ((l.v60 as i64) as i128);
            l.v51 = (l.v54.wrapping_add(16_i64));
            l.v50 = (l.v51.wrapping_add(l.v56));
            return Some(13);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v71 = (l.v52.wrapping_sub(32_i64));
            return Some(if (0_i64 == -1_i64) { 31 } else { 32 });
        }
        31 => {
            l.v24 = (-1_i64 as i128);
            l.v41 = l.v22;
            l.v40 = l.v19;
            l.v39 = l.v53;
            return Some(33);
        }
        32 => {
            // function_ced4cc((char *)&v24, v71);
            l.v41 = l.v22;
            l.v40 = l.v19;
            l.v39 = l.v53;
            return Some(33);
        }
        33 => {
            return Some(37);
        }
        34 => {
            // function_a50350((int64_t *)&v17, v42 + 16);
            l.v72 = l.v33;
            l.v73 = 255_i64;
            return Some(if ((l.v17 as i64) != -1_i64) { 35 } else { 36 });
        }
        35 => {
            // __asm_movups_92(0, __asm_movups(0));
            l.v74 = (0_i64 as i128);
            // __asm_movdqu_93(__asm_movdqu(v10));
            // __asm_movdqu_93(v74);
            l.v72 = 0_i64;
            l.v73 = 0_i64;
            return Some(36);
        }
        36 => {
            l.v23 = (l.v73 as i8);
            l.v7 = (2_i64 as i128);
            // function_cebbd7((int64_t *)&v24, (int64_t *)&v23, (int64_t *)&v7);
            // function_cd86f3(v42);
            l.v41 = 1_i64;
            l.v40 = -1_i64;
            l.v39 = l.v72;
            return Some(37);
        }
        37 => {
            return Some(39);
        }
        38 => {
            l.v24 = (2_i64 as i128);
            l.v41 = l.v22;
            l.v40 = l.v19;
            l.v39 = l.v33;
            return Some(39);
        }
        39 => {
            // function_3f795d(v28, v22);
            l.v38 = l.v41;
            l.v37 = l.v40;
            l.v36 = l.v39;
            l.v11 = l.v41;
            l.v21 = l.v40;
            l.v14 = l.v39;
            l.v16 = l.v22;
            return Some(if ((l.v24 as i64) == -1_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xddd0be | source=crates/kr-screens/src/progression/viewer/player.rs:40 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ddd0be_part1(l: &mut LocalsDDD0BE, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(77);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v30 = l.v36;
            l.v31 = l.v37;
            l.v32 = l.v38;
            l.v77 = 0_i64;
            // function_cd6a26((int64_t *)v77, v27);
            l.v29 = (0_i64 as i128);
            // *(int128_t *)(v77 + 16) = (int128_t)__asm_movdqu_93(__asm_movdqu(0));
            // *(int128_t *)v77 = (int128_t)__asm_movdqu_93(v29);
            return Some(if (l.v9 == 12_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(50);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(4);
        }
        47 => {
            return Some(76);
        }
        48 => {
            return Some(1);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v78 = l.v27;
            return Some(if ((l.v25 as i64) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            // *(char *)a1 = -1;
            l.v79 = l.v78;
            return Some(74);
        }
        53 => {
            // function_a33660(v1 + 480, v27);
            l.v81 = 0_i64;
            l.v7 = (2_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 54 } else { 55 });
        }
        54 => {
            // function_cd6a26((int64_t *)&v7, v8);
            // function_ced4cc((char *)&v18, (int64_t)&v82);
            return Some(58);
        }
        55 => {
            l.v83 = (0_i64 as i128);
            l.v84 = 0_i64;
            l.v85 = (0_i64 as i128);
            l.v86 = 0_i64;
            l.v87 = (0_i64 as i128);
            // __asm_ucomisd(v83, v87);
            // __asm_ucomisd_106(v83, 0x43efffffffffffff);
            // __asm_ucomisd(v83, v87);
            // function_cd6a26((int64_t *)&v7, v8);
            l.v88 = 0_i64;
            l.v89 = 0_i64;
            return Some(if (l.v88 != 0_i64) { 56 } else { 57 });
        }
        56 => {
            l.v89 = 0_i64;
            // __asm_movq(*(int64_t *)(v88 + 8));
            return Some(57);
        }
        57 => {
            // function_d2a7d5(&v23, v89);
            l.v7 = (2_i64 as i128);
            // function_cebbd7(&v18, (int64_t *)&v23, (int64_t *)&v7);
            return Some(58);
        }
        58 => {
            l.v90 = (l.v3.wrapping_add(32_i64));
            l.v91 = (l.v3.wrapping_add(128_i64));
            l.v92 = (l.v3.wrapping_add(96_i64));
            l.v93 = (l.v3.wrapping_add(104_i64));
            l.v94 = (l.v3.wrapping_add(8_i64));
            l.v95 = 2_i64;
            // *v90 = (char)(int64_t)&v96;
            l.v97 = 0_i64;
            // function_d2a7e3((int64_t *)&v23, v97);
            l.v98 = 0_i64;
            return Some(if (l.v98 == -1_i64) { 59 } else { 60 });
        }
        59 => {
            // *(int64_t *)(v3 - 8) = 1;
            l.v101 = l.v97;
            l.v99 = 0_i64;
            l.v100 = 1_i64;
            return Some(61);
        }
        60 => {
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            // function_3f795d(v98, v103);
            l.v101 = l.v103;
            l.v99 = l.v104;
            l.v100 = l.v106;
            return Some(61);
        }
        61 => {
            l.v107 = l.v101;
            // *v92 = v100;
            // *v93 = v99;
            // function_dd86b4((int64_t)&v23);
            // unsigned char v108 = *v90 & (char)(v100 != 0);
            // v95++;
            return Some(62);
        }
        62 => {
            return Some(if (l.v95 != 14_i64) { 63 } else { 67 });
        }
        63 => {
            // *v90 = (char)(int64_t)v108;
            l.v97 = 0_i64;
            // function_d2a7e3((int64_t *)&v23, v97);
            l.v98 = 0_i64;
            return Some(if (l.v98 == -1_i64) { 64 } else { 65 });
        }
        64 => {
            // *(int64_t *)(v3 - 8) = 1;
            l.v101 = l.v97;
            l.v99 = 0_i64;
            l.v100 = 1_i64;
            return Some(66);
        }
        65 => {
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            // function_3f795d(v98, v103);
            l.v101 = l.v103;
            l.v99 = l.v104;
            l.v100 = l.v106;
            return Some(66);
        }
        66 => {
            l.v107 = l.v101;
            // *v92 = v100;
            // *v93 = v99;
            // function_dd86b4((int64_t)&v23);
            // v108 = *v90 & (char)(v100 != 0);
            // v95++;
            return Some(62);
        }
        67 => {
            return Some(if (0_i64 != 0_i64) { 68 } else { 73 });
        }
        68 => {
            l.v109 = 0_i64;
            // function_ddd992(v91, v109);
            l.v110 = (l.v3.wrapping_add(776_i64));
            // function_cd6a26((int64_t *)v110, v109);
            l.v111 = l.v91;
            l.v112 = (0_i64 as i128);
            l.v113 = (l.v3.wrapping_add(144_i64));
            l.v114 = (0_i64 as i128);
            l.v115 = 0_i64;
            // __asm_movups_92(*(int128_t *)(v3 + 792), v114);
            // __asm_movups_92(*(int128_t *)v110, v112);
            l.v116 = (l.v115.wrapping_add(448_i64));
            return Some(if (0_i64 == 0_i64) { 69 } else { 70 });
        }
        69 => {
            // *(char *)v91 = 0;
            l.v117 = l.v109;
            return Some(71);
        }
        70 => {
            // function_ddd992(v91, v116);
            l.v117 = l.v116;
            return Some(71);
        }
        71 => {
            l.v118 = (l.v3.wrapping_add(840_i64));
            // function_cd6a26((int64_t *)v118, v117);
            l.v119 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v3 + 856), __asm_movups(*v113));
            // __asm_movups_92(*(int128_t *)v118, v119);
            l.v120 = 0_i64;
            // function_ddd992(v91, v120);
            l.v121 = 0_i64;
            // function_cd6a26((int64_t *)v121, v120);
            l.v122 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v3 + (int64_t)"o.2" + 16), __asm_movups(*v113));
            // __asm_movups_92(*(int128_t *)v121, v122);
            l.v123 = (l.v115.wrapping_add(512_i64));
            // function_ddd992(v91, v123);
            // function_cd6a26((int64_t *)(v3 + 904), v123);
            l.v124 = (0_i64 as i128);
            l.v125 = 0_i64;
            // *(int128_t *)(v3 + (int64_t)"o.2" + 48) = (int128_t)v125;
            // *(int128_t *)(v3 + (int64_t)"o.2" + 32) = (int128_t)__asm_movdqu_93(v124);
            l.v126 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)v126, (char *)(v3 + 392), 544);
            // function_cd6a26((int64_t *)(v3 + 240), v126 + (v127 ? -544 : 544));
            l.result = 0_i64;
            l.v80 = l.result;
            // *v80 = *v80 + 1;
            l._ret = l.result;
            return None;
        }
        72 => {
            return Some(73);
        }
        73 => {
            // *(char *)*(int64_t *)(v3 + 24) = -1;
            // function_cd6a26((int64_t *)(v3 + 240), v107);
            l.v79 = l.v107;
            return Some(74);
        }
        74 => {
            // function_d1efe9((int64_t *)(v3 + 392), v79);
            l.result = 0_i64;
            l.v80 = l.result;
            // *v80 = *v80 + 1;
            l._ret = l.result;
            return None;
        }
        75 => {
            return Some(76);
        }
        76 => {
            // function_30da80((int64_t *)&v17, v22, v19, v15, v26);
            l.v7 = (-1_i64 as i128);
            // function_dd336b((int64_t *)&v23, v6, (int64_t *)&v17, (int64_t *)&v7);
            // function_dd34cc((int64_t *)&v23);
            l.v7 = (l.v28 as i128);
            // function_cd7a4d(v4 + 48, (int64_t *)&v7);
            l.v24 = (-1_i64 as i128);
            l.v11 = l.v22;
            l.v21 = l.v19;
            l.v14 = l.v8;
            l.v16 = l.v8;
            return Some(77);
        }
        77 => {
            l.v13 = l.v14;
            l.v20 = l.v21;
            l.v12 = (0_i64 as i32);
            l.v78 = l.v16;
            return Some(if (l.v9 == 12_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(52);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xddd0be | source=crates/kr-screens/src/progression/viewer/player.rs:40 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ddd0be_part2(l: &mut LocalsDDD0BE, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(3);
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xddd0be | size=2130B | source=crates/kr-screens/src/progression/viewer/player.rs:40
// attributed_module=kr_screens::progression::viewer::player | attr_crate=kr-screens | attr_source=crates/kr-screens/src/progression/viewer/player.rs:40 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_ddd0be(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsDDD0BE {
        a1,
        a2,
        a3,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i128,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i32,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_i64,
        v126: 0_i64,
        v127: false,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i8,
        v24: 0_i128,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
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
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i32,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i128,
        v70: 0_i32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i128,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i128,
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
            0 => sub_ddd0be_part0(&mut l, _pc),
            1 => sub_ddd0be_part1(&mut l, _pc),
            2 => sub_ddd0be_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
