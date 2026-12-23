// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/progression/customize.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xde9818 | source=crates/kr-screens/src/progression/customize.rs:100 | blocks=157 | chunks=4
#[allow(dead_code)]
struct LocalsDE9818 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: i64,
    v1: i128,
    v10: i128,
    v100: i64,
    v101: i64,
    v102: i128,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v11: i128,
    v12: i128,
    v13: i128,
    v14: i128,
    v15: i128,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i64,
    v2: i128,
    v20: i128,
    v21: i64,
    v22: i128,
    v23: i64,
    v24: i128,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: i128,
    v29: i128,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i128,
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
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i32,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i32,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i8,
    v70: i64,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i128,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/4 | addr=0xde9818 | source=crates/kr-screens/src/progression/customize.rs:100 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de9818_part0(l: &mut LocalsDE9818, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = (l.a4.wrapping_add(16_i64));
            l.v4 = 0_i64;
            l.v5 = (l.a4.wrapping_add(24_i64));
            l.v6 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            // function_ced4cc(&v7, function_ddd91a(a3, (int64_t)*(char *)(a4 + 69)));
            return Some(3);
        }
        2 => {
            // function_a32770((int64_t *)(a3 + 384));
            l.v11 = (0_i64 as i128);
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = (0_i64 as i128);
            // function_177cc50((int64_t *)&v7, v14);
            l.v8 = ((l.v14 as i64) as i128);
            l.v9 = ((l.v13 as i64) as i128);
            l.v10 = ((l.v12 as i64) as i128);
            return Some(3);
        }
        3 => {
            l.v16 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 4 } else { 9 });
        }
        4 => {
            l.v20 = ((l.v9 as i64) as i128);
            // function_a32770((int64_t *)&v7);
            // __asm_ucomisd(v8, __asm_xorpd(v20, v20));
            l.v21 = 0_i64;
            // function_a6f8a0();
            l.v22 = (0_i64 as i128);
            l.v23 = 0_i64;
            l.v24 = (0_i64 as i128);
            l.v25 = (l.v23.wrapping_shr((63_i64 as u32)));
            l.v26 = (0_i64 as u64);
            // __asm_ucomisd(v22, __asm_xorpd(v24, v24));
            // __asm_ucomisd_106(v22, 0x43efffffffffffff);
            return Some(if ((l.v26 as i64) >= 0_i64) { 5 } else { 6 });
        }
        5 => {
            l.v29 = (-1_i64 as i128);
            l.v28 = (-1_i64 as i128);
            l.v27 = l.v6;
            return Some(7);
        }
        6 => {
            l.v30 = 0_i64;
            l.v31 = 0_i64;
            // function_30da80((int64_t *)&v29, *(int64_t *)(v30 + 8), v31, v25, v19);
            l.v32 = (0_i64 as i128);
            // __asm_cvttsd2si(v32);
            // __asm_ucomisd_106(v32, 0x43dfffffffffffff);
            // __asm_ucomisd(v32, v32);
            l.v33 = 0_i64;
            l.v18 = (0_i64 as i128);
            l.v15 = (l.v33 as i128);
            // function_cd549c((char *)&v28, &g75, (int64_t *)&v15, v33);
            l.v27 = 0_i64;
            return Some(7);
        }
        7 => {
            // __asm_movups_92(*(int128_t *)&v17, __asm_movups(0));
            // *(int64_t *)(a1 + 24) = -1;
            // *(int128_t *)(a1 + 48) = (int128_t)__asm_movdqu_93(__asm_movdqu(0));
            // *(int64_t *)(a1 + 72) = 0;
            l._ret = 0_i64;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v34 = 0_i64;
            l.v15 = (2_i64 as i128);
            l.v35 = 0_i64;
            // function_cd6a26((int64_t *)&v15, v16);
            return Some(if (l.v35 != 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(99);
        }
        11 => {
            return Some(98);
        }
        12 => {
            // function_d2a7e3((int64_t *)&v15, (int64_t)&v7);
            l.v39 = (l.v15 as i64);
            return Some(if (l.v39 == -1_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(99);
        }
        14 => {
            return Some(97);
        }
        15 => {
            return Some(if ((l.v7 as i64) != 2_i64) { 16 } else { 94 });
        }
        16 => {
            return Some(if (0_i64 == 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v40 = (l.v34.wrapping_add(144_i64));
            l.v41 = 4_i64;
            return Some(92);
        }
        18 => {
            l.v42 = ((l.v10 as i64) as i128);
            l.v43 = 0_i64;
            l.v44 = (l.v34.wrapping_add(144_i64));
            l.v45 = 0_i64;
            l.v46 = 0_i64;
            l.v47 = (0_i64 as i128);
            l.v17 = 0_i64;
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i32);
            l.v54 = ((l.v48 as i64) as i128);
            l.v55 = ((l.v49 as i64) as i128);
            l.v56 = ((l.v52 as i64) as i128);
            return Some(if ((l.v53 as i64) != 0_i64) { 19 } else { 53 });
        }
        19 => {
            l.v57 = (l.v53 as i64);
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = (l.v57 as i32);
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 20 } else { 34 });
        }
        20 => {
            return Some(if (0_i64 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            // function_3f795d(v39, 1);
            l.v38 = 1_i64;
            return Some(147);
        }
        22 => {
            return Some(33);
        }
        23 => {
            l.v68 = 0_i64;
            return Some(if (l.v68 == 0_i64) { 24 } else { 26 });
        }
        24 => {
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = 0_i64;
            return Some(149);
        }
        25 => {
            return Some(32);
        }
        26 => {
            l.v69 = l.v68;
            l.v70 = 0_i64;
            l.v71 = (l.v70.wrapping_add(1_i64));
            // *v69 = v71;
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = l.v68;
            l.result = l.v63;
            return Some(if (0_i64 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(149);
        }
        28 => {
            return Some(31);
        }
        29 => {
            l._ret = l.result;
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v72 = ((l.v49 as i64) as i128);
            l.v64 = 0_i64;
            l.v65 = (0_i64 as i128);
            l.v17 = l.v50;
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v54 = ((l.v65 as i64) as i128);
            l.v55 = ((l.v66 as i64) as i128);
            l.v56 = ((l.v67 as i64) as i128);
            return Some(35);
        }
        35 => {
            return Some(if (l.v64 != 0_i64) { 36 } else { 52 });
        }
        36 => {
            l.v57 = l.v64;
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = (l.v57 as i32);
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 37 } else { 51 });
        }
        37 => {
            return Some(if (0_i64 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            // function_3f795d(v39, 1);
            l.v38 = 1_i64;
            return Some(147);
        }
        39 => {
            return Some(50);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xde9818 | source=crates/kr-screens/src/progression/customize.rs:100 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de9818_part1(l: &mut LocalsDE9818, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v68 = 0_i64;
            return Some(if (l.v68 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = 0_i64;
            return Some(149);
        }
        42 => {
            return Some(49);
        }
        43 => {
            l.v69 = l.v68;
            l.v70 = 0_i64;
            l.v71 = (l.v70.wrapping_add(1_i64));
            // *v69 = v71;
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = l.v68;
            l.result = l.v63;
            return Some(if (0_i64 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(149);
        }
        45 => {
            return Some(48);
        }
        46 => {
            l._ret = l.result;
            return None;
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v72 = ((l.v66 as i64) as i128);
            l.v64 = 0_i64;
            l.v65 = (0_i64 as i128);
            l.v17 = l.v50;
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v54 = ((l.v65 as i64) as i128);
            l.v55 = ((l.v66 as i64) as i128);
            l.v56 = ((l.v67 as i64) as i128);
            return Some(35);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v73 = ((l.v55 as i64) as i128);
            l.v74 = (0_i64 as i128);
            l.v40 = l.v44;
            l.v41 = l.v45;
            return Some(54);
        }
        54 => {
            return Some(if (0_i64 == 0_i64) { 55 } else { 91 });
        }
        55 => {
            l.v75 = (l.v50.wrapping_add(16_i64));
            l.v17 = l.v75;
            l.v49 = ((l.v73 as i64) as i128);
            l.v76 = ((l.v54 as i64) as i128);
            l.v50 = l.v75;
            l.v51 = 0_i64;
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i32);
            l.v54 = ((l.v76 as i64) as i128);
            l.v55 = ((l.v49 as i64) as i128);
            l.v56 = ((l.v52 as i64) as i128);
            return Some(if ((l.v53 as i64) != 0_i64) { 56 } else { 90 });
        }
        56 => {
            l.v57 = (l.v53 as i64);
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = (l.v57 as i32);
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 57 } else { 71 });
        }
        57 => {
            return Some(if (0_i64 == 0_i64) { 58 } else { 60 });
        }
        58 => {
            // function_3f795d(v39, 1);
            l.v38 = 1_i64;
            return Some(147);
        }
        59 => {
            return Some(70);
        }
        60 => {
            l.v68 = 0_i64;
            return Some(if (l.v68 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = 0_i64;
            return Some(149);
        }
        62 => {
            return Some(69);
        }
        63 => {
            l.v69 = l.v68;
            l.v70 = 0_i64;
            l.v71 = (l.v70.wrapping_add(1_i64));
            // *v69 = v71;
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = l.v68;
            l.result = l.v63;
            return Some(if (0_i64 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(149);
        }
        65 => {
            return Some(68);
        }
        66 => {
            l._ret = l.result;
            return None;
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v72 = ((l.v49 as i64) as i128);
            l.v64 = 0_i64;
            l.v65 = (0_i64 as i128);
            l.v17 = l.v50;
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v54 = ((l.v65 as i64) as i128);
            l.v55 = ((l.v66 as i64) as i128);
            l.v56 = ((l.v67 as i64) as i128);
            return Some(72);
        }
        72 => {
            return Some(if (l.v64 != 0_i64) { 73 } else { 89 });
        }
        73 => {
            l.v57 = l.v64;
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = (l.v57 as i32);
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 74 } else { 88 });
        }
        74 => {
            return Some(if (0_i64 == 0_i64) { 75 } else { 77 });
        }
        75 => {
            // function_3f795d(v39, 1);
            l.v38 = 1_i64;
            return Some(147);
        }
        76 => {
            return Some(87);
        }
        77 => {
            l.v68 = 0_i64;
            return Some(if (l.v68 == 0_i64) { 78 } else { 80 });
        }
        78 => {
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = 0_i64;
            return Some(149);
        }
        79 => {
            return Some(86);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xde9818 | source=crates/kr-screens/src/progression/customize.rs:100 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de9818_part2(l: &mut LocalsDE9818, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v69 = l.v68;
            l.v70 = 0_i64;
            l.v71 = (l.v70.wrapping_add(1_i64));
            // *v69 = v71;
            l.v17 = l.v39;
            l.v37 = l.v62;
            l.v36 = l.v68;
            l.result = l.v63;
            return Some(if (0_i64 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(149);
        }
        82 => {
            return Some(85);
        }
        83 => {
            l._ret = l.result;
            return None;
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v72 = ((l.v66 as i64) as i128);
            l.v64 = 0_i64;
            l.v65 = (0_i64 as i128);
            l.v17 = l.v50;
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v54 = ((l.v65 as i64) as i128);
            l.v55 = ((l.v66 as i64) as i128);
            l.v56 = ((l.v67 as i64) as i128);
            return Some(72);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v73 = ((l.v55 as i64) as i128);
            l.v74 = (0_i64 as i128);
            l.v40 = l.v44;
            l.v41 = l.v45;
            return Some(54);
        }
        91 => {
            return Some(92);
        }
        92 => {
            // function_30da80((int64_t *)&v15, 1, -1, v41, -1);
            l.v18 = (0_i64 as i128);
            // function_dd376a((int64_t *)&v18);
            l.v15 = (l.v39 as i128);
            // function_cd7a4d(v34 + 24, (int64_t *)&v15);
            l.v38 = l.v16;
            return Some(147);
        }
        93 => {
            return Some(96);
        }
        94 => {
            l.v17 = l.v39;
            l.v37 = 4_i64;
            l.v36 = 0_i64;
            return Some(149);
        }
        95 => {
            return Some(96);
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
            l.v77 = 4_i64;
            l.v78 = 0_i64;
            return Some(101);
        }
        100 => {
            return Some(101);
        }
        101 => {
            // *(int64_t *)&g55 = (int64_t)"skinBurgpropWALLexec#FFFkingGiftNukeFrogprojmelhprscprmsprglprgtmlrashdymldyatkhigospMovains\xff\xff\x04\x01...
            return Some(if (l.v78 == 0_i64) { 102 } else { 103 });
        }
        102 => {
            l.v17 = 0_i64;
            // function_dd3c6f((int64_t *)&v18, &g267, 15, v77);
            l.v85 = (0_i64 as i128);
            l.v84 = ((l.v85 as i64) as i128);
            l.v79 = ((l.v85 as i64) as i128);
            l.v80 = -1_i64;
            l.v81 = l.v77;
            l.v82 = 15_i64;
            return Some(111);
        }
        103 => {
            // function_cd7810(v16, v78 + 80);
            return Some(if ((l.v15 as i64) == -1_i64) { 104 } else { 105 });
        }
        104 => {
            // function_dd3c6f((int64_t *)&v18, &g267, 15, v77);
            return Some(106);
        }
        105 => {
            l.v18 = (0_i64 as i128);
            l.v86 = -1_i64;
            return Some(106);
        }
        106 => {
            l.v84 = (0_i64 as i128);
            l.v17 = l.v16;
            l.v87 = 0_i64;
            l.v88 = l.v78;
            l.v89 = 0_i64;
            // *v88 = v89;
            l.result = l.v87;
            return Some(if (l.v89 < 1_i64) { 107 } else { 110 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            l._ret = l.result;
            return None;
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v79 = ((l.v84 as i64) as i128);
            l.v83 = l.v86;
            l.v80 = (l.v15 as i64);
            l.v81 = 1_i64;
            l.v82 = -1_i64;
            return Some(111);
        }
        111 => {
            // __asm_movapd_98(__asm_movapd(v79));
            l.v90 = l.v80;
            l.v91 = l.v81;
            l.v92 = l.v82;
            return Some(if (l.v78 != 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(145);
        }
        113 => {
            return Some(144);
        }
        114 => {
            return Some(if (0_i64 == 0_i64) { 115 } else { 125 });
        }
        115 => {
            // unsigned char v96 = *(char *)(a4 + 70);
            return Some(if (0_i64 == -1_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(151);
        }
        117 => {
            return Some(124);
        }
        118 => {
            // function_de842b((int64_t *)&v15, (int64_t)v96);
            return Some(if ((l.v15 as i64) == -1_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(151);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xde9818 | source=crates/kr-screens/src/progression/customize.rs:100 | blocks=120..157
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de9818_part3(l: &mut LocalsDE9818, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            l.v18 = (0_i64 as i128);
            l.v94 = 6_i64;
            l.v95 = 0_i64;
            return Some(155);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(143);
        }
        125 => {
            l.v97 = 0_i64;
            l.v17 = l.v97;
            l.v98 = 0_i64;
            l.v93 = 6_i64;
            return Some(if (l.v98 == 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(153);
        }
        127 => {
            return Some(142);
        }
        128 => {
            l.v93 = 6_i64;
            return Some(if (0_i64 == 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(153);
        }
        130 => {
            return Some(141);
        }
        131 => {
            l.v99 = (0_i64 as i128);
            l.v100 = 0_i64;
            l.v101 = (l.v100.wrapping_shr((63_i64 as u32)));
            l.v102 = (0_i64 as i128);
            l.v103 = 0_i64;
            // __asm_ucomisd(v99, __asm_xorpd(v102, v102));
            // __asm_ucomisd_106(v99, 0x43efffffffffffff);
            l.v104 = 0_i64;
            l.v93 = l.v101;
            return Some(if (l.v104 == 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(153);
        }
        133 => {
            return Some(140);
        }
        134 => {
            // function_cd7810(v16, v104 + (int64_t)&g444);
            l.v93 = l.v101;
            return Some(if ((l.v15 as i64) == -1_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(153);
        }
        136 => {
            return Some(139);
        }
        137 => {
            l.v18 = (0_i64 as i128);
            l.v94 = l.v101;
            l.v95 = 0_i64;
            return Some(155);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v105 = 0_i64;
            // *(int64_t *)(a1 + 16) = v105;
            l.v106 = 0_i64;
            // *(int128_t *)a1 = (int128_t)v106;
            // *(int64_t *)(a1 + 24) = v90;
            // *(int64_t *)(a1 + 32) = v91;
            // *(int64_t *)(a1 + 40) = v92;
            // *(int64_t *)(a1 + 48) = -1;
            // *(int64_t *)(a1 + 72) = v78;
            // function_cd7a40(v16 + 152);
            l._ret = 0_i64;
            return None;
        }
        146 => {
            return Some(147);
        }
        147 => {
            // *(int64_t *)a1 = -2;
            // *(int64_t *)&g55 = (int64_t)"skinBurgpropWALLexec#FFFkingGiftNukeFrogprojmelhprscprmsprglprgtmlrashdymldyatkhigospMovains\xff\xff\x04\x01...
            l._ret = 0_i64;
            return None;
        }
        148 => {
            return Some(149);
        }
        149 => {
            // function_3f795d(v39, 1);
            l.v77 = l.v37;
            l.v78 = l.v36;
            return Some(101);
        }
        150 => {
            return Some(151);
        }
        151 => {
            // function_cd54fd((int64_t)&v18, (int64_t)&g288, 9, 6);
            l.v94 = 6_i64;
            l.v95 = 0_i64;
            return Some(155);
        }
        152 => {
            return Some(153);
        }
        153 => {
            // function_cd54fd((int64_t)&v18, (int64_t)&g288, 9, v93);
            l.v94 = l.v93;
            l.v95 = 0_i64;
            return Some(155);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v84 = (0_i64 as i128);
            // function_cd549c((char *)&v15, (int64_t *)v95, (int64_t *)&v84, v94);
            // function_a376e0((int64_t)&v84, 1, -1, 0, 2);
            // function_3f795d((int64_t)v18, v19);
            // function_3f795d((int64_t)v15, 1);
            l.v90 = (l.v84 as i64);
            l.v91 = 22985394_i64;
            l.v92 = l.v83;
            return Some(145);
        }
        156 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xde9818 | size=1974B | source=crates/kr-screens/src/progression/customize.rs:100
// attributed_module=kr_screens::progression::customize | attr_crate=kr-screens | attr_source=crates/kr-screens/src/progression/customize.rs:100 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_de9818(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut l = LocalsDE9818 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v1: 0_i128,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v11: 0_i128,
        v12: 0_i128,
        v13: 0_i128,
        v14: 0_i128,
        v15: 0_i128,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i128,
        v29: 0_i128,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i128,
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
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i32,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i8,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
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
            0 => sub_de9818_part0(&mut l, _pc),
            1 => sub_de9818_part1(&mut l, _pc),
            2 => sub_de9818_part2(&mut l, _pc),
            3 => sub_de9818_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xdeab94 | size=2545B | source=crates/kr-screens/src/progression/customize.rs:189
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_deab94(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v100: i128 = 0_i128;
    let mut v101: i128 = 0_i128;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v11: i32 = 0_i32;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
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
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i32 = 0_i32;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i8 = 0_i8;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i8 = 0_i8;
    let mut v74: i64 = 0_i64;
    let mut v75: i8 = 0_i8;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: u64 = 0_u64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: u64 = 0_u64;
    let mut v84: i64 = 0_i64;
    let mut v85: u64 = 0_u64;
    let mut v86: u64 = 0_u64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: u64 = 0_u64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labdeabf1,
        Labdeaead,
        Labdeb56d,
        Labdeb129,
        Labdeb1e9,
        Labdeadc2,
        Labdeb48b,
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
                // function_dd3c6f(&v3, (int64_t *)v2, *(int64_t *)(v1 + 40), a4);
                v4 = 0_i64;
                v5 = 0_i64;
                if (v5 == 0_i64) {
                    { _block = CfgBlock::Labdeabf1; continue; }
                } else {
                    v7 = v5;
                    v8 = 0_i64;
                    // *v7 = v8;
                    v6 = v2;
                    if (v8 < 1_i64) {
                        { _block = CfgBlock::Labdeb56d; continue; }
                    } else {
                        { _block = CfgBlock::Labdeabf1; continue; }
                    }
                }
                _block = CfgBlock::Labdeabf1;
                continue;
            }
            CfgBlock::Labdeabf1 => {
                // function_de7a66((int64_t)&v9, v5 == 0 ? 0 : v5 + 16);
                v10 = 0_i64;
                if (0_i64 != 0_i64) {
                    v11 = (0_i64 as i32);
                    v12 = 0_i64;
                    // function_16f3f7d(&v10, v12, v11 == 0 ? 10 : 9);
                }
                v13 = (v1.wrapping_add(68_i64));
                if (0_i64 != 0_i64) {
                    // function_16f3f7d(&v10, (int64_t)" customization-screen__cat-box--small.customization-screen__cat-box--top-box--left-box--right-box.customization-screen__stats-holdergeneric.switch.againgeneric.switching.ingeneric.switch.teams.frvr-loading-holder2147483647REPORT_PLAYERAUTOFIRE_INFOpremiumBadge#mobMenuLoginPOPUP_INFOINPUT_BLOCKERMAIN_MENUCOMPENSATION_SCREENCAMPAIGN_NOTICE_SCREEN.patch-notes-popup__changelist__sectionautoTriggeredWELCOME#FFA806custom.name.fails-regexcustom.name.long.mobilegeneric.prettySuregeneric.goBackwindow.settings.terms.mobilehttps:
                }
                // function_13144b0((int64_t *)&v14, a1, (int64_t *)".customization-screen__cat-box--top-box--left-box--right-box.customization-screen__stats-holdergeneric.switch.againgeneric.switching.ingeneric.switch.teams.frvr-loading-holder2147483647REPORT_PLAYERAUTOFIRE_INFOpremiumBadge#mobMenuLoginPOPUP_INFOINPUT_BLOCKERMAIN_MENUCOMPENSATION_SCREENCAMPAIGN_NOTICE_SCREEN.patch-notes-popup__changelist__sectionautoTriggeredWELCOME#FFA806custom.name.fails-regexcustom.name.long.mobilegeneric.prettySuregeneric.goBackwindow.settings.terms.mobilehttps:
                // function_1314cd0(&v15, (int64_t *)&v14, (int64_t *)1, 0);
                v16 = (0_i64 as i128);
                v18 = 0_i64;
                // function_a53c60(v18, v16);
                v19 = 0_i64;
                v20 = 0_i64;
                // function_cf7162(v19, v20, "--top-box--left-box--right-box.customization-screen__stats-holdergeneric.switch.againgeneric.switching.ingeneric.switch.teams.frvr-loading-holder2147483647REPORT_PLAYERAUTOFIRE_INFOpremiumBadge#mobMenuLoginPOPUP_INFOINPUT_BLOCKERMAIN_MENUCOMPENSATION_SCREENCAMPAIGN_NOTICE_SCREEN.patch-notes-popup__changelist__sectionautoTriggeredWELCOME#FFA806custom.name.fails-regexcustom.name.long.mobilegeneric.prettySuregeneric.goBackwindow.settings.terms.mobilehttps:
                // function_deb585(&v17, __asm_movss_97(*(int32_t *)(a4 + 28)));
                // function_cf7162(v20, v19, "--left-box--right-box.customization-screen__stats-holdergeneric.switch.againgeneric.switching.ingeneric.switch.teams.frvr-loading-holder2147483647REPORT_PLAYERAUTOFIRE_INFOpremiumBadge#mobMenuLoginPOPUP_INFOINPUT_BLOCKERMAIN_MENUCOMPENSATION_SCREENCAMPAIGN_NOTICE_SCREEN.patch-notes-popup__changelist__sectionautoTriggeredWELCOME#FFA806custom.name.fails-regexcustom.name.long.mobilegeneric.prettySuregeneric.goBackwindow.settings.terms.mobilehttps:
                // function_deb585((int64_t *)&v14, __asm_movss_97(*(int32_t *)(a4 + 36)));
                // function_cf7162((int64_t)&v21, v20, "--right-box.customization-screen__stats-holdergeneric.switch.againgeneric.switching.ingeneric.switch.teams.frvr-loading-holder2147483647REPORT_PLAYERAUTOFIRE_INFOpremiumBadge#mobMenuLoginPOPUP_INFOINPUT_BLOCKERMAIN_MENUCOMPENSATION_SCREENCAMPAIGN_NOTICE_SCREEN.patch-notes-popup__changelist__sectionautoTriggeredWELCOME#FFA806custom.name.fails-regexcustom.name.long.mobilegeneric.prettySuregeneric.goBackwindow.settings.terms.mobilehttps:
                v22 = 0_i64;
                // function_10bcfe0(*(int64_t *)(a4 + 8), v22);
                v21 = 1_i64;
                v23 = 0_i64;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Labdeaead; continue; }
                } else {
                    v24 = (v22.wrapping_add(1_i64));
                    // *(int64_t *)a2 = v24;
                    v6 = -1_i64;
                    if (v24 == 0_i64) {
                        { _block = CfgBlock::Labdeb56d; continue; }
                    } else {
                        if (v5 == 0_i64) {
                            { _block = CfgBlock::Labdeadc2; continue; }
                        } else {
                            v25 = v5;
                            v26 = 0_i64;
                            // *v25 = v26;
                            v6 = v22;
                            if (v26 < 1_i64) {
                                { _block = CfgBlock::Labdeb56d; continue; }
                            } else {
                                { _block = CfgBlock::Labdeadc2; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Labdeaead;
                continue;
            }
            CfgBlock::Labdeaead => {
                // function_cd7810(v19, v4);
                v28 = 0_i64;
                // function_13120b0(&v21, v4);
                // function_130e130(v30, (int64_t)v29, v23, v28);
                v14 = ((v1.wrapping_add(71_i64)) as i128);
                // function_cd549c((char *)&v31, &g68, (int64_t *)&v14, v28);
                if (0_i64 != 0_i64) {
                    // function_16f3f7d(&v31, (int64_t)&g260, 43);
                }
                if (0_i64 == 0_i64) {
                    // function_16f3f7d(&v31, (int64_t)&g261, 44);
                }
                v33 = 0_i64;
                v34 = (v33.wrapping_add(88_i64));
                v35 = (v33.wrapping_sub(8_i64));
                // *v35 = 36;
                v36 = v34;
                // function_13144b0(v36, v30, &g262, 36);
                v37 = 0_i64;
                v38 = 0_i64;
                v39 = (v33.wrapping_add(400_i64));
                v40 = (v33.wrapping_add(168_i64));
                // *v40 = v37;
                v41 = v39;
                // function_1314cd0(v41, v36, (int64_t *)v37, v38);
                v42 = 0_i64;
                // function_13120b0(v41, v34);
                v43 = (v33.wrapping_add(460_i64));
                // *v43 = 1;
                v44 = (v33.wrapping_add(456_i64));
                v45 = (v33.wrapping_add(432_i64));
                v46 = 0_i64;
                // function_130e130(v46, (int64_t)*v44, v37, v38);
                // *v35 = 4;
                // function_13144b0(v36, v46, &g58, 4);
                v47 = (v33.wrapping_add(48_i64));
                // *v47 = v42;
                // function_cf36ee(v34, v42, *(int64_t *)(v33 + 248));
                // function_13130d0(v46);
                // function_cf3407(v41);
                // *v35 = 37;
                // function_13144b0(v36, v30, &g263, 37);
                v48 = (v33.wrapping_add(24_i64));
                v49 = (0_i64 as i8);
                v50 = 0_i64;
                // *v35 = 1;
                v51 = 0_i64;
                v52 = (v33.wrapping_add(328_i64));
                v53 = v52;
                // function_1314cd0(v53, v36, (int64_t *)v51, v50);
                // function_13120b0(v53, v34);
                // *(char *)(v33 + 388) = 1;
                v54 = 0_i64;
                v55 = 0_i64;
                // function_130e130(v55, v54, v51, v50);
                v56 = 0_i64;
                if (v56 == 0_i64) {
                    { _block = CfgBlock::Labdeb129; continue; }
                } else {
                    v58 = (0_i64 as i32);
                    if ((v58 as i64) != 0_i64) {
                        { _block = CfgBlock::Labdeb129; continue; }
                    } else {
                        // unsigned char v59 = llvm_ctpop_i8((char)v58);
                        // __asm_ucomisd_106(__asm_movsd(*(int64_t *)(v56 + 24)), 0x4014000000000000);
                        if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) {
                            { _block = CfgBlock::Labdeb129; continue; }
                        } else {
                            // *(int64_t *)(v33 + 16) = *(int64_t *)(v33 + 56) + (int64_t)"K\t";
                            v32 = 0_i64;
                            // *(int64_t *)(v33 + 8) = 11;
                            // function_d47a57(v55, 0, 0, v50, *(int64_t *)(v56 + 240), *(int64_t *)(v56 + 248));
                            v57 = v50;
                            { _block = CfgBlock::Labdeb1e9; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labdeb56d;
                continue;
            }
            CfgBlock::Labdeb56d => {
                panic!("runtime panic");
                panic!("index out of bounds");
                _block = CfgBlock::Labdeb129;
                continue;
            }
            CfgBlock::Labdeb129 => {
                v60 = 0_i64;
                v61 = 0_i64;
                if (v61 == 0_i64) {
                    v62 = 0_i64;
                    if (v62 == 0_i64) {
                        // function_1314560(v55, v54);
                        v57 = v50;
                    } else {
                        v63 = (v33.wrapping_add(568_i64));
                        // *(int64_t *)v63 = v62;
                        // *(int64_t *)(v33 + 576) = v51;
                        // *v35 = 33;
                        // function_13144b0(v36, v55, &g242, 33);
                        // *v41 = v63;
                        // *(int64_t *)(v33 + 408) = 0x17011ca;
                        v64 = (v33.wrapping_add(544_i64));
                        // function_cd549c((char *)v64, &g62, v41, 33);
                        // *v35 = 10;
                        // function_cf7162(v39, v34, "backgroundbackground-size-webkit-background-sizebackground-positionbackground-position-xbackground-position-ybackground-repeatbackground-clip-webkit-background-clipbackground-originbox-shadow-webkit-box-shadow-webkit-filterbackdrop-filter-webkit-backdrop-filter-webkit-transform-ms-transform-moz-transform-webkit-transform-origin-webkit-clip-path-webkit-mask-webkit-mask-image-webkit-mask-size-webkit-mask-positionmask-repeat-webkit-mask-repeatuser-select-webkit-user-select-ms-user-selecttransition-webkit-transitiontransition-propertytransition-durationtransition-timing-functionanimation-webkit-animationanimation-name-webkit-animation-nameanimation-duration-webkit-animation-durationanimation-timing-function-webkit-animation-timing-functionanimation-delay-webkit-animation-delayanimation-iteration-count-webkit-animation-iteration-countanimation-direction-webkit-animation-directionanimation-fill-mode-webkit-animation-fill-modeanimation-play-state-webkit-animation-play-statecontentlist-style-typelist-style-positionlist-styletext-transformtext-shadowword-breakoverflow-wrapword-wrap-webkit-text-stroketext-stroke-webkit-text-stroke-widthtext-stroke-width-webkit-text-stroke-colortext-stroke-color-webkit-text-fill-color-webkit-line-clampline-clampobject-fitobject-position-webkit-writing-modescrollbar-widthscrollbar-colorappearance-webkit-appearance-moz-appearance-ms-overflow-stylescroll-behavioroverflow-anchorscroll-marginscroll-margin-topscroll-margin-rightscroll-margin-bottomscroll-margin-leftscroll-margin-blockscroll-margin-inlinescroll-margin-block-startscroll-margin-block-endscroll-margin-inline-startscroll-margin-inline-endscroll-paddingscroll-padding-topscroll-padding-rightscroll-padding-bottomscroll-padding-leftscroll-padding-blockscroll-padding-inlinescroll-padding-block-startscroll-padding-block-endscroll-padding-inline-startscroll-padding-inline-endtouch-actionwill-change-webkit-tap-highlight-color-webkit-touch-callout-webkit-text-size-adjust-webkit-user-drag-ms-interpolation-mode-khtml-user-selecttransform-stylebackground-blend-modeoverscroll-behavioroverscroll-behavior-y-o-object-fitcontainer-typecontaintext-wraptext-wrap-modecontent-visibilitycontain-intrinsic-sizecontain-intrinsic-widthcontain-intrinsic-height#strutrange must not have end > startr", 10, v64);
                        // function_1310d10(v41);
                        v57 = 10_i64;
                    }
                } else {
                    // function_deb6e4(v55, v61, v51);
                    v57 = v50;
                }
                { _block = CfgBlock::Labdeb1e9; continue; }
                _block = CfgBlock::Labdeb1e9;
                continue;
            }
            CfgBlock::Labdeb1e9 => {
                // function_13130d0(v55);
                // function_cf3407(v53);
                // *v36 = *(int64_t *)(v33 + 200);
                v65 = (v33.wrapping_add(96_i64));
                // *v65 = 0x358320;
                // function_cd549c((char *)v52, &g69, v36, v57);
                if (0_i64 != 0_i64) {
                    // *v35 = 43;
                    // function_16f3f7d(v53, (int64_t)&g265, 43);
                }
                if (v56 != 0_i64) {
                    if (0_i64 != 0_i64) {
                        // function_a53c60(v34, __asm_movsd(*(int64_t *)(v56 + 56)));
                        v66 = (v33.wrapping_add(544_i64));
                        // *v66 = v34;
                        // *(int64_t *)(v33 + 552) = 0x15ebab2;
                        // function_cd549c((char *)v39, &g70, v66, v57);
                        // function_3f795d(*v36, *v65);
                        v67 = 0_i64;
                        // function_16f3f7d(v53, v67, *(int64_t *)(v33 + 416));
                        // function_3f795d(*v41, v67);
                    }
                }
                // *v35 = 36;
                // function_13144b0(v36, v30, &g266, 36);
                v68 = 0_i64;
                v69 = 0_i64;
                v70 = (v33.wrapping_add(40_i64));
                // *v70 = v68;
                // function_1314cd0(v41, v36, (int64_t *)v68, v69);
                // function_13120b0(v41, v34);
                // *v43 = 1;
                v71 = 0_i64;
                // function_130e130(v71, (int64_t)*v44, v68, v69);
                v72 = 0_i64;
                v73 = (0_i64 as i8);
                // *v35 = 1;
                v74 = 0_i64;
                v75 = (0_i64 as i8);
                v76 = (v33.wrapping_add(32_i64));
                v77 = 0_i64;
                // function_de7a89(v71, v77, *(int64_t *)(v33 + 208), v74, v73 == 0 ? 0 : 48, v75);
                // function_13130d0(v71);
                // function_cf3407(v41);
                v78 = (v33.wrapping_add(288_i64));
                // *(char *)(v33 + 111) = -2;
                // function_1315470(v39, v77);
                v79 = 0_i64;
                // *v35 = 14;
                v80 = (0_i64 as u64);
                v81 = 0_i64;
                v82 = v79;
                if ((v80 as i64) != 1_i64) {
                    // *v35 = 14;
                    v83 = (0_i64 as u64);
                    v84 = 0_i64;
                    v85 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v83 as i64).wrapping_rem(_d) } }) as u64);
                    v86 = (0_i64 as u64);
                    if ((v86 as i64) <= (v85 as i64)) {
                        panic!("index out of bounds");
                    }
                    v87 = 0_i64;
                    v88 = 0_i64;
                    v89 = (v88.wrapping_add(1864_i64));
                    // function_cf304b(v89, v86);
                    // *(int64_t *)(v88 + 1880) = *(int64_t *)(v33 + 104);
                    // __asm_movupd_105(*(int128_t *)v89, __asm_movupd(*(int128_t *)v34));
                    v81 = v87;
                    v82 = 0_i64;
                }
                // function_13147d0(v30, v82);
                // function_130e130(v30, v82, v79, v81);
                v90 = v82;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Labdeb48b; continue; }
                } else {
                    v6 = v82;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labdeb56d; continue; }
                    } else {
                        v91 = 0_i64;
                        v92 = 0_i64;
                        v32 = 0_i64;
                        // *v35 = 34;
                        // function_de7bd6(v30, &g240, 34, *(int64_t *)(v33 + 296), v91, v92);
                        v90 = 0_i64;
                        { _block = CfgBlock::Labdeb48b; continue; }
                    }
                }
                _block = CfgBlock::Labdeadc2;
                continue;
            }
            CfgBlock::Labdeadc2 => {
                // function_30da80((int64_t *)&v14, v30, v30, 11, v19);
                // function_1314360(&v21, v30);
                v93 = 0_i64;
                v94 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v29 as i64).wrapping_rem(_d) } });
                v95 = (0_i64 as u64);
                if ((v95 as i64) <= v94) {
                    panic!("index out of bounds");
                }
                v96 = 0_i64;
                v97 = 0_i64;
                v98 = 0_i64;
                // *(int64_t *)v98 = 1;
                // *(int64_t *)(v98 + 8) = 1;
                v99 = (0_i64 as i128);
                v100 = (0_i64 as i128);
                v101 = (0_i64 as i128);
                // __asm_movupd_105(*(int128_t *)(v98 + 16), v99);
                // __asm_movups_92(*(int128_t *)(v98 + 32), v100);
                // __asm_movups_92(*(int128_t *)(v98 + 48), v101);
                v15 = 0_i64;
                // function_cfb9fe(v97 + 2016 + v96, &v15);
                v23 = a2;
                { _block = CfgBlock::Labdeaead; continue; }
                _block = CfgBlock::Labdeb48b;
                continue;
            }
            CfgBlock::Labdeb48b => {
                // function_13130d0(v30);
                if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (v80 as i64).wrapping_rem(_d) } }) != 0_i64) {
                    // function_cf304b(v34, v90);
                }
                v102 = 0_i64;
                // function_3f795d(*v53, *v70);
                // function_3f795d(*(int64_t *)(v33 + 264), *v40);
                // function_13130d0(v30);
                // function_cf3407((int64_t *)(v33 + 472));
                // function_3f795d(v102 != -1 ? v102 : 0, *v76);
                // function_3f795d(*(int64_t *)(v33 + 64), *(int64_t *)(v33 + 224));
                // function_cf5237(*v78, *(int64_t *)(v33 + 296));
                // function_cd7a40(v33 + 256);
                // function_3f795d(*(int64_t *)(v33 + 232), *v47);
                v103 = 0_i64;
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0xdea058 | source=crates/kr-screens/src/progression/customize.rs:251 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsDEA058 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i128,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i128,
    v23: i128,
    v24: i128,
    v25: i64,
    v26: u64,
    v27: i128,
    v28: i128,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i128,
    v42: i128,
    v43: i64,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i128,
    v51: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xdea058 | source=crates/kr-screens/src/progression/customize.rs:251 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dea058_part0(l: &mut LocalsDEA058, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a2;
            l.v3 = 0_i64;
            l.v4 = 0_i64;
            return Some(1);
        }
        1 => {
            return Some(if (0_i64 != l.v4) { 2 } else { 6 });
        }
        2 => {
            return Some(if (0_i64 == -2_i64) { 3 } else { 5 });
        }
        3 => {
            l.result = 0_i64;
            // *(int64_t *)a1 = result;
            l._ret = l.result;
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            // v4 += 80;
            return Some(1);
        }
        6 => {
            l.v2 = l.a5;
            l.v5 = 0_i64;
            // __asm_movsd_95(__asm_movsd(0x3ff0000000000000));
            l.v6 = l.v5;
            l.v7 = l.v1;
            return Some(if (l.v5 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v9 = l.v2;
            return Some(30);
        }
        9 => {
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            return Some(10);
        }
        10 => {
            return Some(if (0_i64 == 0_i64) { 11 } else { 15 });
        }
        11 => {
            // v6 -= 72;
            // v7 += 72;
            return Some(if (l.v6 == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(8);
        }
        13 => {
            return Some(14);
        }
        14 => {
            // v14++;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            return Some(10);
        }
        15 => {
            l.v17 = l.v2;
            l.v18 = l.v14;
            l.v19 = l.v17;
            return Some(if (l.v14 >= l.v17) { 16 } else { 21 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if true { 18 } else { 20 });
        }
        18 => {
            l.v11 = 0_i64;
            l.v8 = l.v18;
            l.v10 = l.v19;
            l.v12 = l.v18;
            return Some(19);
        }
        19 => {
            panic!("index out of bounds");
            l.v18 = l.v8;
            l.v19 = l.v10;
            return Some(17);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v20 = 0_i64;
            l.v9 = l.v17;
            return Some(if (0_i64 != -2_i64) { 22 } else { 29 });
        }
        22 => {
            l.v21 = 0_i64;
            l.v9 = l.v17;
            return Some(if (l.v21 != 0_i64) { 23 } else { 28 });
        }
        23 => {
            l.v9 = l.v17;
            return Some(if (0_i64 != 0_i64) { 24 } else { 27 });
        }
        24 => {
            l.v22 = (0_i64 as i128);
            l.v23 = (0_i64 as i128);
            // __asm_movsd_95(v23);
            l.v24 = (0_i64 as i128);
            // __asm_ucomisd(v22, v24);
            l.v25 = 0_i64;
            l.v26 = (0_i64 as u64);
            // __asm_ucomisd(v22, v24);
            // __asm_ucomisd_106(v22, 0x43efffffffffffff);
            l.v13 = ((l.v24 as i64) as i128);
            l.v9 = l.v17;
            return Some(if ((l.v26 as i64) < 4_i64) { 25 } else { 26 });
        }
        25 => {
            // __asm_movsd_95(__asm_movsd(*(int64_t *)(8 * v26 + (int64_t)&g60)));
            l.v13 = ((l.v24 as i64) as i128);
            l.v9 = l.v17;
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
            l.v27 = ((l.v13 as i64) as i128);
            l.v28 = (0_i64 as i128);
            l.v2 = 0_i64;
            l.v29 = (l.v3.wrapping_add(32_i64));
            l.v30 = (l.v3.wrapping_sub(8_i64));
            return Some(if (0_i64 != l.v1) { 31 } else { 79 });
        }
        31 => {
            l.v31 = ((l.v28 as i64) as i128);
            l.v32 = 0_i64;
            l.v33 = l.a4;
            l.v34 = l.v1;
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 49 });
        }
        33 => {
            l.v37 = (l.v34 as u64);
            l.v36 = l.v33;
            l.v35 = l.v32;
            l.v38 = 0_i64;
            l.v39 = 0_i64;
            return Some(if (l.v39 != 0_i64) { 34 } else { 45 });
        }
        34 => {
            l.v11 = 0_i64;
            l.v8 = 4_i64;
            l.v10 = l.v9;
            l.v12 = l.v35;
            return Some(if (l.v35 >= l.v9) { 35 } else { 37 });
        }
        35 => {
            return Some(19);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if (0_i64 != -2_i64) { 38 } else { 44 });
        }
        38 => {
            l.v40 = 0_i64;
            return Some(if (l.v40 != 0_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (0_i64 != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xdea058 | source=crates/kr-screens/src/progression/customize.rs:251 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dea058_part1(l: &mut LocalsDEA058, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v34 = ((l.v37 as i64).wrapping_add(72_i64));
            l.v32 = (l.v35.wrapping_add(1_i64));
            l.v33 = (l.v36.wrapping_add(80_i64));
            return Some(if (l.v34 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(80);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(32);
        }
        49 => {
            l.v41 = (0_i64 as i128);
            // __asm_ucomisd(v41, __asm_xorpd(v31, v31));
            l.v42 = (0_i64 as i128);
            return Some(if ((l.v37 as i64) <= -73_i64) { 50 } else { 53 });
        }
        50 => {
            l.v43 = 0_i64;
            l.v44 = (0_i64 as i128);
            l.v45 = 0_i64;
            // __asm_ucomisd(v41, __asm_xorpd(v44, v44));
            // __asm_ucomisd_106(v41, 0x43efffffffffffff);
            // *v30 = -1;
            l.v42 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 51 } else { 52 });
        }
        51 => {
            l.v46 = (0_i64 as i128);
            l.v47 = 0_i64;
            l.v42 = (0_i64 as i128);
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v48 = ((l.v37 as i64).wrapping_add(72_i64));
            l.v49 = (l.v35.wrapping_add(1_i64));
            l.v50 = ((l.v42 as i64) as i128);
            l.v2 = 0_i64;
            return Some(54);
        }
        54 => {
            return Some(if (l.v48 != 0_i64) { 55 } else { 78 });
        }
        55 => {
            l.v31 = ((l.v50 as i64) as i128);
            l.v32 = l.v49;
            l.v33 = 0_i64;
            l.v34 = l.v48;
            return Some(56);
        }
        56 => {
            return Some(if true { 57 } else { 73 });
        }
        57 => {
            l.v37 = (l.v34 as u64);
            l.v36 = l.v33;
            l.v35 = l.v32;
            l.v38 = 0_i64;
            l.v39 = 0_i64;
            return Some(if (l.v39 != 0_i64) { 58 } else { 69 });
        }
        58 => {
            l.v11 = 0_i64;
            l.v8 = 4_i64;
            l.v10 = l.v9;
            l.v12 = l.v35;
            return Some(if (l.v35 >= l.v9) { 59 } else { 61 });
        }
        59 => {
            return Some(19);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (0_i64 != -2_i64) { 62 } else { 68 });
        }
        62 => {
            l.v40 = 0_i64;
            return Some(if (l.v40 != 0_i64) { 63 } else { 67 });
        }
        63 => {
            return Some(if (0_i64 != 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(73);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v34 = ((l.v37 as i64).wrapping_add(72_i64));
            l.v32 = (l.v35.wrapping_add(1_i64));
            l.v33 = (l.v36.wrapping_add(80_i64));
            return Some(if (l.v34 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(80);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(56);
        }
        73 => {
            l.v41 = (0_i64 as i128);
            // __asm_ucomisd(v41, __asm_xorpd(v31, v31));
            l.v42 = (0_i64 as i128);
            return Some(if ((l.v37 as i64) <= -73_i64) { 74 } else { 77 });
        }
        74 => {
            l.v43 = 0_i64;
            l.v44 = (0_i64 as i128);
            l.v45 = 0_i64;
            // __asm_ucomisd(v41, __asm_xorpd(v44, v44));
            // __asm_ucomisd_106(v41, 0x43efffffffffffff);
            // *v30 = -1;
            l.v42 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 75 } else { 76 });
        }
        75 => {
            l.v46 = (0_i64 as i128);
            l.v47 = 0_i64;
            l.v42 = (0_i64 as i128);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v48 = ((l.v37 as i64).wrapping_add(72_i64));
            l.v49 = (l.v35.wrapping_add(1_i64));
            l.v50 = ((l.v42 as i64) as i128);
            l.v2 = 0_i64;
            return Some(54);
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

// split-helper 3/3 | addr=0xdea058 | source=crates/kr-screens/src/progression/customize.rs:251 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dea058_part2(l: &mut LocalsDEA058, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v51 = 0_i64;
            // *(int64_t *)(v51 + 8) = __asm_movsd_95(__asm_movsd(*(int64_t *)(v3 + 8)));
            // *(int64_t *)(v51 + 16) = __asm_movsd_95(__asm_movsd(v2));
            // *v30 = 1;
            l.result = 1_i64;
            // *(int64_t *)v51 = result;
            l._ret = l.result;
            return None;
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xdea058 | size=643B | source=crates/kr-screens/src/progression/customize.rs:251
// attributed_module=kr_screens::progression::customize | attr_crate=kr-screens | attr_source=crates/kr-screens/src/progression/customize.rs:244 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dea058(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = LocalsDEA058 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i128,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v6: 0_i64,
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
            0 => sub_dea058_part0(&mut l, _pc),
            1 => sub_dea058_part1(&mut l, _pc),
            2 => sub_dea058_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=881 | chunks=23
#[allow(dead_code)]
struct LocalsDE050A {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    result: i64,
    result2: i64,
    result3: i32,
    v1: i64,
    v10: i64,
    v100: i128,
    v1000: i64,
    v1001: i64,
    v1002: i64,
    v1003: i128,
    v1004: i128,
    v1005: i64,
    v1006: i64,
    v1007: i64,
    v1008: i64,
    v1009: i64,
    v101: i128,
    v1010: i64,
    v1011: i64,
    v1012: i64,
    v1013: i64,
    v1014: i64,
    v1015: i64,
    v1016: u64,
    v1017: i64,
    v1018: i64,
    v1019: i64,
    v102: i128,
    v1020: i64,
    v1021: i64,
    v1022: i64,
    v1023: i64,
    v1024: i64,
    v1025: u64,
    v1026: i64,
    v1027: i64,
    v1028: i64,
    v1029: i64,
    v103: i64,
    v1030: i64,
    v1031: i64,
    v1032: i64,
    v1033: i64,
    v1034: i64,
    v1035: i64,
    v1036: i64,
    v1037: u64,
    v1038: i64,
    v1039: i64,
    v104: i128,
    v1040: i64,
    v1041: i64,
    v1042: i64,
    v1043: i64,
    v1044: i64,
    v1045: i64,
    v1046: i64,
    v1047: i64,
    v1048: i64,
    v1049: i64,
    v105: i32,
    v1050: i64,
    v1051: i64,
    v1052: i64,
    v1053: i64,
    v1054: i64,
    v1055: i64,
    v1056: i64,
    v1057: i64,
    v1058: i64,
    v1059: i64,
    v106: i64,
    v1060: i64,
    v1061: i64,
    v1062: i64,
    v1063: i64,
    v1064: i64,
    v1065: i64,
    v1066: i64,
    v1067: i8,
    v1068: i64,
    v1069: i8,
    v107: i64,
    v1070: i64,
    v1071: i64,
    v1072: i128,
    v1073: i64,
    v1074: u64,
    v1075: i64,
    v1076: i64,
    v1077: i64,
    v1078: i64,
    v1079: i64,
    v108: i64,
    v1080: i64,
    v1081: i32,
    v1082: i128,
    v1083: i64,
    v1084: i64,
    v1085: i64,
    v1086: i64,
    v1087: i64,
    v1088: i64,
    v1089: i64,
    v109: i64,
    v1090: i64,
    v1091: i64,
    v1092: u64,
    v1093: i64,
    v1094: u64,
    v1095: u64,
    v1096: i64,
    v1097: i64,
    v1098: i64,
    v1099: i128,
    v11: i64,
    v110: i64,
    v1100: i64,
    v1101: i64,
    v1102: i64,
    v1103: i64,
    v1104: u64,
    v1105: i64,
    v1106: i64,
    v1107: i64,
    v1108: i64,
    v1109: i64,
    v111: i64,
    v1110: i64,
    v1111: i64,
    v1112: i64,
    v1113: i64,
    v1114: i64,
    v1115: i64,
    v1116: i64,
    v1117: i64,
    v1118: i64,
    v1119: i64,
    v112: i64,
    v1120: i64,
    v1121: i64,
    v1122: i64,
    v1123: i64,
    v1124: i64,
    v1125: i64,
    v1126: i64,
    v1127: u64,
    v1128: i64,
    v1129: i64,
    v113: i64,
    v1130: i64,
    v1131: i64,
    v1132: i64,
    v1133: i64,
    v1134: i64,
    v1135: i64,
    v1136: i64,
    v1137: i64,
    v1138: i64,
    v1139: i64,
    v114: i64,
    v1140: i64,
    v1141: i64,
    v1142: i64,
    v1143: i64,
    v1144: i64,
    v1145: i64,
    v1146: i64,
    v1147: i64,
    v1148: i64,
    v1149: i64,
    v115: i64,
    v1150: i64,
    v1151: i64,
    v1152: i64,
    v1153: i64,
    v1154: i64,
    v1155: i64,
    v1156: i64,
    v1157: i64,
    v1158: i64,
    v1159: i64,
    v116: i64,
    v1160: i64,
    v1161: i64,
    v1162: i64,
    v1163: u64,
    v1164: i64,
    v1165: u64,
    v1166: u64,
    v1167: i64,
    v1168: i64,
    v1169: i64,
    v117: i64,
    v1170: i64,
    v1171: u64,
    v1172: i64,
    v1173: i64,
    v1174: i64,
    v1175: i64,
    v1176: i64,
    v1177: i64,
    v1178: i64,
    v1179: i64,
    v118: i64,
    v1180: i64,
    v1181: i64,
    v1182: i64,
    v1183: i32,
    v1184: i128,
    v1185: i32,
    v1186: i128,
    v1187: i32,
    v1188: i128,
    v1189: i64,
    v119: i64,
    v1190: i64,
    v1191: i64,
    v1192: i64,
    v1193: i64,
    v1194: i64,
    v1195: i64,
    v1196: i64,
    v1197: i64,
    v1198: i64,
    v1199: i64,
    v12: i64,
    v120: i64,
    v1200: i64,
    v1201: i64,
    v1202: i64,
    v1203: i64,
    v1204: i64,
    v1205: i64,
    v1206: i64,
    v1207: i64,
    v1208: i64,
    v1209: i64,
    v121: i64,
    v1210: i64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: i64,
    v1215: i64,
    v1216: i64,
    v1217: i64,
    v1218: i64,
    v1219: i128,
    v122: i64,
    v1220: i64,
    v1221: i64,
    v1222: i64,
    v1223: i64,
    v1224: i64,
    v1225: u32,
    v1226: i64,
    v1227: i64,
    v1228: i64,
    v1229: i64,
    v123: i64,
    v1230: i64,
    v1231: i64,
    v1232: i64,
    v1233: i64,
    v1234: i64,
    v1235: i64,
    v1236: i64,
    v1237: i64,
    v1238: i64,
    v1239: i64,
    v124: i64,
    v1240: i64,
    v1241: i64,
    v1242: i64,
    v1243: i64,
    v1244: i64,
    v1245: i64,
    v1246: i64,
    v1247: i64,
    v1248: i64,
    v1249: i64,
    v125: i64,
    v1250: i64,
    v1251: i64,
    v1252: i64,
    v1253: i64,
    v1254: i64,
    v1255: i64,
    v1256: i64,
    v1257: i64,
    v1258: i64,
    v1259: i64,
    v126: i64,
    v1260: i64,
    v1261: i64,
    v1262: i128,
    v1263: i64,
    v1264: i64,
    v1265: i64,
    v1266: i64,
    v1267: i64,
    v1268: i64,
    v1269: i64,
    v127: i64,
    v1270: i64,
    v1271: i64,
    v1272: u32,
    v1273: i64,
    v1274: i64,
    v1275: i64,
    v1276: i64,
    v1277: i64,
    v1278: i64,
    v1279: i64,
    v128: i64,
    v1280: i8,
    v1281: i64,
    v1282: i64,
    v1283: i64,
    v1284: i64,
    v1285: i64,
    v1286: i64,
    v1287: i64,
    v1288: i64,
    v1289: i64,
    v129: i64,
    v1290: i64,
    v1291: i64,
    v1292: i64,
    v1293: i64,
    v1294: i64,
    v1295: i64,
    v1296: i64,
    v1297: i64,
    v1298: i128,
    v1299: i64,
    v13: i64,
    v130: i64,
    v1300: i64,
    v1301: i64,
    v1302: i64,
    v1303: i64,
    v1304: i64,
    v1305: i64,
    v1306: i64,
    v1307: i64,
    v1308: i64,
    v1309: i64,
    v131: i64,
    v1310: i64,
    v1311: i64,
    v1312: i64,
    v1313: i64,
    v1314: i64,
    v1315: i64,
    v1316: i64,
    v1317: i64,
    v1318: i128,
    v1319: i64,
    v132: i64,
    v1320: i64,
    v1321: i64,
    v1322: i64,
    v1323: i64,
    v1324: u64,
    v1325: i64,
    v1326: i64,
    v1327: i64,
    v1328: i64,
    v1329: i64,
    v133: i64,
    v1330: i64,
    v1331: i64,
    v1332: u32,
    v1333: i64,
    v1334: i64,
    v1335: i64,
    v1336: i64,
    v1337: i64,
    v1338: i64,
    v1339: i64,
    v134: i64,
    v1340: i64,
    v1341: i64,
    v1342: i64,
    v1343: i64,
    v1344: i128,
    v1345: i64,
    v1346: i64,
    v1347: i64,
    v1348: i64,
    v1349: u32,
    v135: i64,
    v1350: i64,
    v1351: i64,
    v1352: i64,
    v1353: i64,
    v1355: i64,
    v1356: i64,
    v1357: i64,
    v1358: i64,
    v1359: i64,
    v136: i128,
    v1360: i64,
    v1361: i64,
    v1362: i64,
    v1363: i64,
    v1364: i64,
    v1365: i64,
    v1366: i64,
    v1367: i64,
    v1368: i64,
    v1369: i64,
    v137: i64,
    v1370: i64,
    v1371: i64,
    v1372: i64,
    v1373: i64,
    v1374: i64,
    v1375: i64,
    v1376: i64,
    v1377: i64,
    v1378: i64,
    v1379: i64,
    v138: i128,
    v1380: i64,
    v1381: i64,
    v1382: i64,
    v1383: i64,
    v1384: i64,
    v1385: i64,
    v1386: i64,
    v1387: i64,
    v1388: i64,
    v1389: i64,
    v139: i64,
    v1390: i64,
    v1391: i64,
    v1392: i64,
    v1393: i128,
    v1394: i128,
    v1395: i64,
    v1396: i64,
    v1397: i64,
    v1398: i128,
    v1399: i128,
    v14: i64,
    v140: i64,
    v1400: i128,
    v1401: i64,
    v1402: i64,
    v1403: i64,
    v1404: i64,
    v1405: i64,
    v1406: i8,
    v1408: i8,
    v1409: i64,
    v141: i128,
    v1410: i64,
    v1411: i64,
    v1412: i64,
    v1413: i128,
    v1414: i64,
    v1415: i64,
    v1416: i64,
    v1417: i64,
    v1418: i64,
    v1419: i128,
    v142: i32,
    v1420: i128,
    v1421: i64,
    v1422: i64,
    v1423: i64,
    v1424: i128,
    v1425: i64,
    v1426: i64,
    v1427: i64,
    v1428: i64,
    v1429: i128,
    v143: i8,
    v1430: i64,
    v1431: i128,
    v1432: i128,
    v1433: i64,
    v1434: i64,
    v1436: i64,
    v1437: i64,
    v1438: i64,
    v1439: i64,
    v144: i64,
    v1440: i64,
    v1441: i64,
    v1442: i64,
    v1443: i64,
    v1444: i64,
    v1445: i64,
    v1446: i64,
    v1447: i64,
    v1448: i64,
    v1449: u64,
    v145: i64,
    v1450: u64,
    v1451: i64,
    v1452: i64,
    v1453: i128,
    v1454: i128,
    v1455: i64,
    v1456: i64,
    v1457: i64,
    v1458: i64,
    v1459: i64,
    v146: i64,
    v1460: i64,
    v1461: i64,
    v1462: u32,
    v1463: i64,
    v1464: i64,
    v1465: i64,
    v1466: i64,
    v1467: u32,
    v1468: i64,
    v1469: i64,
    v147: i64,
    v1470: i64,
    v1471: i64,
    v1472: i64,
    v1473: i64,
    v1474: u32,
    v1475: i64,
    v1476: i64,
    v1477: i64,
    v1478: i64,
    v1479: i128,
    v148: i64,
    v1480: i64,
    v1481: i64,
    v1482: i64,
    v1483: i64,
    v1484: i64,
    v1485: i64,
    v1486: i64,
    v1487: u64,
    v1488: i128,
    v1489: i64,
    v149: i64,
    v1490: i64,
    v1491: u64,
    v1492: i64,
    v1493: u64,
    v1494: u64,
    v1495: i64,
    v1496: i64,
    v1497: i64,
    v1498: i64,
    v1499: i64,
    v15: i64,
    v150: i64,
    v1500: i64,
    v1501: i64,
    v1502: i64,
    v1503: i128,
    v1504: i64,
    v1505: i128,
    v1506: i128,
    v1507: i64,
    v1508: i128,
    v1509: i64,
    v151: i64,
    v1510: i64,
    v1511: i64,
    v1512: i64,
    v1513: i64,
    v1514: i64,
    v1515: i64,
    v1516: i64,
    v1517: i128,
    v1518: i128,
    v152: i64,
    v1520: i64,
    v1521: i64,
    v1522: i128,
    v1523: i64,
    v1524: i64,
    v1525: i128,
    v1526: i128,
    v1527: i64,
    v1528: i64,
    v1529: i64,
    v153: i64,
    v1530: i128,
    v1531: i128,
    v1532: i64,
    v1533: i128,
    v1534: i64,
    v1535: i64,
    v1536: i64,
    v1537: i64,
    v1538: i64,
    v1539: i128,
    v154: i64,
    v1540: i128,
    v1541: i64,
    v1542: i64,
    v1543: i64,
    v1544: i64,
    v1545: i64,
    v1546: i64,
    v1547: i64,
    v1548: i64,
    v1549: i64,
    v155: u64,
    v1550: i64,
    v1551: i64,
    v1552: i64,
    v1553: i64,
    v1554: i64,
    v1555: i64,
    v1556: i128,
    v1557: i128,
    v1558: i64,
    v1559: i64,
    v156: i64,
    v1560: i64,
    v1561: i64,
    v1562: i64,
    v1563: i64,
    v1564: i64,
    v1565: i64,
    v1566: i64,
    v1567: i64,
    v1568: i64,
    v1569: i128,
    v157: i64,
    v1570: i64,
    v1571: i64,
    v1572: i128,
    v1573: u64,
    v1574: u64,
    v1575: i64,
    v1576: i64,
    v1577: i64,
    v1578: i128,
    v1579: i128,
    v158: i64,
    v1580: i128,
    v1582: i64,
    v1583: i32,
    v1584: i64,
    v1585: i64,
    v1586: u64,
    v1587: i64,
    v1588: i64,
    v1589: u64,
    v159: u64,
    v1590: u64,
    v1591: i64,
    v1592: i64,
    v1593: i64,
    v1594: u32,
    v1595: i64,
    v1596: u32,
    v1597: i64,
    v1598: i64,
    v1599: u64,
    v16: i64,
    v160: i64,
    v1600: i64,
    v1601: i64,
    v1602: i64,
    v1603: i64,
    v1604: i64,
    v1605: i64,
    v1606: i64,
    v1607: i64,
    v1608: i64,
    v1609: i64,
    v161: i64,
    v1610: i64,
    v1611: i64,
    v1612: i64,
    v1613: i64,
    v1614: i64,
    v1615: i64,
    v1616: i64,
    v1617: i64,
    v1618: i64,
    v1619: i64,
    v162: i64,
    v1620: i64,
    v1621: i64,
    v1622: i64,
    v1623: i64,
    v1624: u64,
    v1625: i64,
    v1626: i64,
    v1627: i64,
    v1628: i64,
    v1629: i64,
    v163: i64,
    v1630: i64,
    v1631: i64,
    v1632: i64,
    v1633: i64,
    v1634: i64,
    v1635: i64,
    v1636: i64,
    v1637: i64,
    v1638: i64,
    v1639: i64,
    v164: i64,
    v1640: u64,
    v1641: i64,
    v1642: i64,
    v1643: u64,
    v1644: i64,
    v1645: i64,
    v1646: i64,
    v1647: i128,
    v1648: i128,
    v1649: i64,
    v165: i128,
    v1650: u32,
    v1651: i64,
    v1652: i64,
    v1653: i64,
    v1654: i64,
    v1655: i64,
    v1656: i64,
    v1657: i128,
    v1658: i128,
    v1659: i128,
    v166: i64,
    v1660: i64,
    v1661: i32,
    v1663: i128,
    v1664: i64,
    v1665: i128,
    v1666: i128,
    v1667: i64,
    v1668: i64,
    v1669: i64,
    v167: i64,
    v1670: i64,
    v1671: u64,
    v1672: i128,
    v1673: i64,
    v1674: i64,
    v1675: u64,
    v1676: i64,
    v1677: i64,
    v1678: u64,
    v1679: u64,
    v168: i64,
    v1680: i64,
    v1681: i64,
    v1682: i64,
    v1683: i128,
    v1684: i128,
    v1685: i64,
    v1686: i64,
    v1687: i64,
    v1688: i64,
    v1689: i64,
    v169: i64,
    v1690: i64,
    v1691: i128,
    v1692: i64,
    v1693: i64,
    v1694: i64,
    v1695: i128,
    v1696: i128,
    v1697: i64,
    v1698: i64,
    v1699: i64,
    v17: i64,
    v170: i64,
    v1700: i64,
    v1701: u32,
    v1702: i64,
    v1704: i64,
    v1705: i64,
    v1706: i64,
    v1707: i64,
    v1708: i64,
    v1709: i64,
    v171: i64,
    v1710: i128,
    v1711: i64,
    v1712: i64,
    v1713: i64,
    v1714: i64,
    v1715: i128,
    v1716: i64,
    v1717: i64,
    v1718: i64,
    v1719: i64,
    v172: i64,
    v1720: i64,
    v1721: i64,
    v1722: i64,
    v1723: i64,
    v1724: i64,
    v1725: i64,
    v1726: i128,
    v1727: i128,
    v1728: i64,
    v1729: i64,
    v173: i64,
    v1730: i64,
    v1731: i64,
    v1732: i64,
    v1733: i64,
    v1734: i64,
    v1735: u64,
    v1736: i64,
    v1737: i64,
    v1738: i64,
    v1739: i64,
    v174: i64,
    v1740: i64,
    v1741: i64,
    v1742: i64,
    v175: i64,
    v176: i64,
    v177: i128,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i128,
    v183: i64,
    v184: i64,
    v185: i128,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: bool,
    v19: i64,
    v190: bool,
    v191: bool,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: i64,
    v196: i64,
    v197: i128,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i64,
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
    v210: u64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i8,
    v225: i128,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: u64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i32,
    v283: i128,
    v284: i32,
    v285: i32,
    v286: i128,
    v287: u32,
    v288: i32,
    v289: i128,
    v29: i64,
    v290: i128,
    v291: i128,
    v292: i128,
    v293: i64,
    v294: u32,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i32,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i128,
    v311: u64,
    v312: i64,
    v313: u64,
    v314: u64,
    v315: i128,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i128,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: u64,
    v336: u64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: u64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i128,
    v357: i64,
    v358: i128,
    v359: i64,
    v36: i64,
    v360: i128,
    v361: i64,
    v362: i128,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: u64,
    v376: i128,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i128,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i128,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i128,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i128,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i8,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i32,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: u64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: u64,
    v461: i128,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: u64,
    v473: u64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i128,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i128,
    v505: i128,
    v508: i128,
    v509: i128,
    v51: i64,
    v510: i128,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i128,
    v517: i128,
    v518: i8,
    v519: i64,
    v52: i64,
    v520: i128,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: u64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: bool,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: i8,
    v571: i64,
    v572: i64,
    v573: u32,
    v574: i64,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i128,
    v595: i64,
    v596: i64,
    v597: i64,
    v598: i64,
    v599: i64,
    v6: i64,
    v60: i64,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i64,
    v61: i64,
    v610: i128,
    v611: i128,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i32,
    v616: u64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i64,
    v620: u64,
    v621: i64,
    v622: i64,
    v623: i64,
    v624: u64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i64,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i64,
    v656: i64,
    v657: i128,
    v658: i128,
    v659: i64,
    v66: i64,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i128,
    v670: i64,
    v671: i128,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i8,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i128,
    v682: i128,
    v683: i64,
    v684: i128,
    v685: i64,
    v686: i128,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i8,
    v690: i64,
    v691: i128,
    v692: i64,
    v693: i128,
    v694: i128,
    v695: i64,
    v696: i128,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: i64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i64,
    v704: i64,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i16,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: i64,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: u32,
    v719: i64,
    v72: i128,
    v720: u32,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: i64,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i128,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v734: i64,
    v735: bool,
    v736: i64,
    v737: i128,
    v738: i64,
    v739: i128,
    v74: i64,
    v740: i128,
    v741: i32,
    v742: i64,
    v743: i64,
    v744: i128,
    v745: i128,
    v746: i128,
    v747: i64,
    v748: u32,
    v749: i8,
    v75: i64,
    v750: i64,
    v751: i32,
    v752: u64,
    v753: i64,
    v754: i64,
    v755: i64,
    v756: u64,
    v757: i64,
    v758: i64,
    v759: i64,
    v76: i64,
    v760: i64,
    v761: i64,
    v762: i128,
    v763: i128,
    v764: i128,
    v765: i64,
    v766: i64,
    v767: i64,
    v768: i64,
    v769: i64,
    v77: i64,
    v770: i128,
    v771: i64,
    v772: u64,
    v773: i64,
    v774: i64,
    v775: i64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: i64,
    v78: i8,
    v780: i64,
    v781: i128,
    v782: i64,
    v783: i64,
    v784: i64,
    v785: i64,
    v786: i64,
    v787: i64,
    v788: i64,
    v789: i64,
    v79: i128,
    v790: i64,
    v791: i64,
    v792: i64,
    v793: i64,
    v794: i64,
    v795: i64,
    v796: i64,
    v797: i64,
    v798: i64,
    v799: i64,
    v8: i64,
    v80: i8,
    v800: i64,
    v801: i128,
    v802: i64,
    v803: u64,
    v804: i64,
    v805: i64,
    v806: i64,
    v807: u64,
    v808: i64,
    v809: i128,
    v81: i8,
    v810: i64,
    v811: i64,
    v812: i64,
    v813: i64,
    v814: u64,
    v815: u64,
    v816: i64,
    v817: i64,
    v818: i64,
    v819: i64,
    v82: i64,
    v820: i64,
    v821: i64,
    v822: i64,
    v823: i64,
    v824: u64,
    v825: i64,
    v826: i64,
    v827: i64,
    v828: i64,
    v829: i64,
    v83: i64,
    v830: i64,
    v831: i64,
    v832: i64,
    v833: i64,
    v834: i64,
    v835: i64,
    v836: i64,
    v837: i64,
    v838: i64,
    v839: i64,
    v84: i64,
    v840: i64,
    v841: i64,
    v842: i64,
    v843: i64,
    v844: i64,
    v845: i64,
    v846: i64,
    v847: i64,
    v848: i64,
    v849: i64,
    v85: i32,
    v850: i64,
    v851: i64,
    v852: i32,
    v853: i64,
    v854: i64,
    v855: i128,
    v856: i64,
    v857: i64,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: i64,
    v862: i64,
    v863: i64,
    v864: i64,
    v865: i64,
    v866: i64,
    v867: i64,
    v868: i64,
    v869: i128,
    v87: i128,
    v870: i128,
    v871: i64,
    v872: i64,
    v873: i64,
    v874: i64,
    v875: i64,
    v876: i64,
    v877: i64,
    v878: i64,
    v879: i64,
    v880: i64,
    v881: i64,
    v882: i64,
    v883: i128,
    v884: i64,
    v885: i64,
    v886: i64,
    v887: i128,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: i64,
    v891: i64,
    v892: i64,
    v893: i64,
    v894: i64,
    v895: i64,
    v896: i64,
    v897: i64,
    v898: i64,
    v899: u32,
    v9: i64,
    v90: i64,
    v900: i64,
    v901: i64,
    v902: i64,
    v903: i64,
    v904: i64,
    v905: i64,
    v906: u32,
    v907: i64,
    v908: i64,
    v909: i64,
    v91: i64,
    v910: i64,
    v911: i64,
    v912: i64,
    v913: i64,
    v914: i64,
    v915: i64,
    v916: i64,
    v917: i64,
    v918: i64,
    v919: i64,
    v92: i64,
    v920: i64,
    v921: i64,
    v922: i64,
    v923: i64,
    v924: i64,
    v925: i128,
    v926: i128,
    v927: i128,
    v928: i64,
    v929: i64,
    v93: i64,
    v930: i64,
    v931: u64,
    v932: i64,
    v933: i64,
    v934: u64,
    v935: i64,
    v936: i64,
    v937: i64,
    v938: i64,
    v939: i64,
    v94: i64,
    v940: i64,
    v941: i64,
    v942: i64,
    v943: u64,
    v944: i64,
    v945: i64,
    v946: i64,
    v947: i64,
    v948: i64,
    v949: i64,
    v95: i64,
    v950: i64,
    v951: i64,
    v952: i128,
    v953: i128,
    v954: i64,
    v955: i64,
    v956: i64,
    v957: i64,
    v958: i64,
    v959: i64,
    v96: i128,
    v960: i64,
    v961: i64,
    v962: u64,
    v963: u32,
    v964: i64,
    v965: i64,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: i64,
    v97: i64,
    v970: i64,
    v971: i128,
    v972: i128,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: i64,
    v978: i64,
    v979: i64,
    v98: i64,
    v980: i64,
    v981: i128,
    v982: i64,
    v983: i64,
    v984: i64,
    v985: i64,
    v986: i64,
    v987: i64,
    v988: i64,
    v989: i64,
    v99: i128,
    v990: i64,
    v991: i64,
    v992: i64,
    v993: i64,
    v994: i64,
    v995: i64,
    v996: i64,
    v997: i64,
    v998: i64,
    v999: i64,
    _ret: i64,
}

// split-helper 1/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part0(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = l.v1;
            l.v4 = 0_i64;
            // unsigned char v88;
            return Some(if (0_i64 == 0_i64) { 1 } else { 145 });
        }
        1 => {
            return Some(if (0_i64 == 0_i64) { 2 } else { 130 });
        }
        2 => {
            return Some(if (0_i64 == 0_i64) { 3 } else { 107 });
        }
        3 => {
            return Some(if (0_i64 == 0_i64) { 4 } else { 62 });
        }
        4 => {
            return Some(if (0_i64 == 0_i64) { 5 } else { 33 });
        }
        5 => {
            l.result = 0_i64;
            return Some(if (l.result == 0_i64) { 6 } else { 8 });
        }
        6 => {
            l._ret = l.result;
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i32);
            l.result2 = (l.v105 as i64);
            return Some(if ((l.v105 as i64) != 0_i64) { 9 } else { 11 });
        }
        9 => {
            l._ret = l.result2;
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v106 = 0_i64;
            l.v107 = (l.a5.wrapping_add((16_i64.wrapping_add(l.v106))));
            l.v108 = 0_i64;
            l.v109 = 0_i64;
            l.v110 = l.v109;
            l.v111 = 0_i64;
            // *v110 = v111;
            l.v43 = l.result2;
            l.v57 = l.v107;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v108;
            l.v14 = l.v106;
            l.v22 = l.a6;
            return Some(if (l.v111 == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(246);
        }
        13 => {
            return Some(32);
        }
        14 => {
            l.v112 = 0_i64;
            l.v113 = l.v112;
            l.v114 = 0_i64;
            // *v113 = v114;
            l.v43 = l.v112;
            l.v57 = l.v107;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v108;
            l.v14 = l.v106;
            l.v22 = l.a6;
            return Some(if (l.v114 == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(246);
        }
        16 => {
            return Some(31);
        }
        17 => {
            l.v115 = 0_i64;
            l.v116 = l.v115;
            l.v117 = 0_i64;
            // *v116 = v117;
            l.v43 = l.v115;
            l.v57 = l.v107;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v108;
            l.v14 = l.v106;
            l.v22 = l.a6;
            return Some(if (l.v117 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(246);
        }
        19 => {
            return Some(30);
        }
        20 => {
            l.v118 = (l.v107.wrapping_add(72_i64));
            // function_deb9b6(&v70, v118, "skinPrimitemDatamodifierTest 8pxdoublexpselectorassetTexisInGameScammingBoostingsameGlowdoubleXpscoreWontopR...
            // function_deb9b6((int64_t *)&v69, v118, "skinSecui_workspaceWELCOME_STREAKfeedback_sent_successfeedback_sent_failurehostedTournamentId/v1/...
            // function_deb9b6(&v119, v118, "shoeIndexheadIndexchestIndexbackIndexwaistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndexclassInde...
            // function_deb9b6(&v120, v118, "faceIndexshoeIndexheadIndexchestIndexbackIndexwaistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndex...
            // function_deb9b6(&v121, v118, (char *)&g50, 8);
            // function_deb9b6(&v122, v118, "headIndexchestIndexbackIndexwaistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndexclassIndexwristInd...
            // function_deb9b6(&v123, v118, "backIndexwaistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndexclassIndexwristIndexplayerCardIndexbu...
            // function_deb9b6(&v124, v118, "chestIndexbackIndexwaistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndexclassIndexwristIndexplayerC...
            // function_deb9b6(&v125, v118, "waistIndexmeleeIndexskinColIndexhairColkcStatIndexattachIndexclassIndexwristIndexplayerCardIndexbulletTimpa...
            // function_deb9b6(&v126, v118, (char *)&g52, 8);
            // function_deb9b6(&v127, v118, "wristIndexplayerCardIndexbulletTimpactTtakedmg_1takedmg_0siren_0nuke_0adrop_0", 10);
            // function_deb9b6(&v128, v118, "meleeIndexskinColIndexhairColkcStatIndexattachIndexclassIndexwristIndexplayerCardIndexbulletTimpactTtakedmg...
            // function_deb9b6(&v129, v118, "skinColIndexhairColkcStatIndexattachIndexclassIndexwristIndexplayerCardIndexbulletTimpactTtakedmg_1takedmg_...
            // function_deb9b6(&v130, v118, (char *)&g51, 8);
            // function_deb9b6(&v131, v118, (char *)&g278, 12);
            // function_deb9b6(&v132, v118, "classIndexwristIndexplayerCardIndexbulletTimpactTtakedmg_1takedmg_0siren_0nuke_0adrop_0", 10);
            // function_deb9b6(&v133, v118, "attachIndexclassIndexwristIndexplayerCardIndexbulletTimpactTtakedmg_1takedmg_0siren_0nuke_0adrop_0", 11);
            // function_a32770(&v132);
            l.v134 = 0_i64;
            l.v135 = (l.v134.wrapping_shr((63_i64 as u32)));
            l.v136 = (0_i64 as i128);
            l.v137 = 0_i64;
            l.v138 = (0_i64 as i128);
            // __asm_ucomisd(v104, v138);
            // __asm_ucomisd_106(v104, 0x43efffffffffffff);
            // __asm_ucomisd(v104, v138);
            return Some(if (0_i64 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            // function_1314560(a2, v118);
            l.v52 = 0_i64;
            l.v63 = l.v118;
            l.v23 = 0_i64;
            l.v28 = l.v109;
            return Some(441);
        }
        22 => {
            return Some(29);
        }
        23 => {
            l.v139 = 0_i64;
            l.v73 = (l.v139 as i128);
            l.v72 = (0_i64 as i128);
            l.v62 = 72_i64;
            l.v49 = l.a5;
            l.v41 = l.a6;
            l.v19 = l.v106;
            l.v20 = l.v137;
            l.v84 = 0_i64;
            l.v47 = l.a5;
            l.v37 = l.a6;
            l.v15 = l.v106;
            l.v24 = l.v137;
            return Some(if (l.v139 < 9_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(443);
        }
        25 => {
            return Some(28);
        }
        26 => {
            return Some(445);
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
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(61);
        }
        33 => {
            l.v140 = 0_i64;
            l.v141 = (0_i64 as i128);
            l.v142 = (0_i64 as i32);
            l.v143 = (0_i64 as i8);
            return Some(if ((l.v142 as i64) == 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v143 = (0_i64 as i8);
            return Some(35);
        }
        35 => {
            l.v86 = 0_i64;
            l.v80 = ((l.v143 as i64) as i8);
            l.v144 = 0_i64;
            l.v145 = l.v144;
            l.v146 = 0_i64;
            // *v145 = v146;
            l.v43 = l.v144;
            l.v57 = 15_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v86;
            l.v14 = l.a2;
            l.v22 = l.a6;
            return Some(if (l.v146 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(246);
        }
        37 => {
            return Some(60);
        }
        38 => {
            l.v78 = (l.v144 as i8);
            l.v147 = 0_i64;
            l.v148 = l.v147;
            l.v149 = 0_i64;
            // *v148 = v149;
            l.v43 = l.v147;
            l.v57 = 15_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v86;
            l.v14 = l.a2;
            l.v22 = l.a6;
            return Some(if (l.v149 == 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(246);
        }
        _ => None,
    }
}

// split-helper 2/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part1(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(59);
        }
        41 => {
            l.v77 = l.v147;
            l.v150 = 0_i64;
            l.v151 = l.v150;
            l.v152 = 0_i64;
            // *v151 = v152;
            l.v43 = l.v150;
            l.v57 = 15_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v86;
            l.v14 = l.a2;
            l.v22 = l.a6;
            return Some(if (l.v152 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(246);
        }
        43 => {
            return Some(58);
        }
        44 => {
            l.v75 = l.v150;
            l.v92 = 0_i64;
            l.v153 = l.v92;
            l.v154 = 0_i64;
            // *v153 = v154;
            l.v43 = l.v92;
            l.v57 = 15_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v86;
            l.v14 = l.a2;
            l.v22 = l.a6;
            return Some(if (l.v154 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(246);
        }
        46 => {
            return Some(57);
        }
        47 => {
            l.v76 = l.v92;
            l.v81 = (0_i64 as i8);
            l.v93 = 0_i64;
            // function_a32770((int64_t *)v93);
            // __asm_movq_109(v70, v141);
            // function_1315470(v93, v140);
            l.v94 = 0_i64;
            l.v3 = -7712911636984081446_i64;
            return Some(if (0_i64 != 1_i64) { 48 } else { 54 });
        }
        48 => {
            l.v155 = (0_i64 as u64);
            l.v156 = (l.a2.wrapping_add(72_i64));
            l.v157 = 0_i64;
            l.v158 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v155 as i64).wrapping_rem(_d) } });
            l.v159 = (0_i64 as u64);
            l.v60 = 0_i64;
            l.v66 = (l.v159 as i64);
            l.v34 = 1_i64;
            l.v40 = l.a6;
            l.v18 = l.a2;
            l.v27 = l.v158;
            l.v31 = -7712911636984081446_i64;
            return Some(if ((l.v159 as i64) > l.v158) { 49 } else { 51 });
        }
        49 => {
            l.v95 = 0_i64;
            l.v160 = 0_i64;
            l.v161 = (l.v160.wrapping_add(1864_i64));
            // function_cf304b(v161, v159);
            l.v96 = (0_i64 as i128);
            // *(int128_t *)v161 = (int128_t)__asm_movdqu_93(v96);
            l.v162 = 0_i64;
            // *(int64_t *)v162 = -1;
            // *(char *)(v162 + 24) = 0;
            l.v163 = (l.v160.wrapping_add(2104_i64));
            l.v164 = (l.v160.wrapping_add(2112_i64));
            // function_cea3ff(*v163, *v164);
            // *v163 = v162;
            // *v164 = (int64_t)&g304;
            l.v6 = l.v156;
            l.v45 = 0_i64;
            l.v21 = l.v158;
            return Some(465);
        }
        50 => {
            return Some(53);
        }
        51 => {
            return Some(439);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(56);
        }
        54 => {
            l.v6 = (l.a2.wrapping_add(72_i64));
            l.v96 = ((l.v141 as i64) as i128);
            l.v95 = 0_i64;
            l.v45 = l.v94;
            l.v21 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v94.wrapping_rem(_d) } });
            return Some(465);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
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
            return Some(106);
        }
        62 => {
            l.v165 = (0_i64 as i128);
            l.result3 = (0_i64 as i32);
            return Some(if ((l.result3 as i64) != 0_i64) { 63 } else { 65 });
        }
        63 => {
            l._ret = (l.result3 as i64);
            return None;
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = l.v167;
            l.v169 = 0_i64;
            // *v168 = v169;
            l.v43 = l.v167;
            l.v57 = 21_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v166;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v169 == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(246);
        }
        67 => {
            return Some(105);
        }
        68 => {
            l.v170 = 0_i64;
            l.v171 = l.v170;
            l.v172 = 0_i64;
            // *v171 = v172;
            l.v43 = l.v170;
            l.v57 = 21_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v166;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v172 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(246);
        }
        70 => {
            return Some(104);
        }
        71 => {
            l.v173 = 0_i64;
            l.v174 = l.v173;
            l.v175 = 0_i64;
            // *v174 = v175;
            l.v43 = l.v173;
            l.v57 = 21_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v166;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v175 == 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(246);
        }
        73 => {
            return Some(103);
        }
        74 => {
            // v88 = *(char *)(v166 + a5 + 49);
            l.v78 = (0_i64 as i8);
            l.v89 = 0_i64;
            // __asm_movdqa_94(v165);
            return Some(match 0_i64 {
                _ => 102, /* unrecovered default arm at 0xde050a */
            });
        }
        75 => {
            // function_a6f8a0();
            l.v67 = (0_i64 as i128);
            // function_de96a4(&v67, g395);
            l.v176 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 76 } else { 80 });
        }
        76 => {
            l.v178 = 0_i64;
            l.v179 = 136_i64;
            l.v180 = (0_i64.wrapping_add(8_i64));
            l.v181 = 0_i64;
            l.v182 = (0_i64 as i128);
            // function_177cc50(&v183, __asm_addsd_108(__asm_unpckhpd(__asm_movapd(v182), v182), v182));
            l.v184 = 0_i64;
            // function_30da80((int64_t *)&v72, *(int64_t *)v180, v184, 21, a5);
            l.v185 = (0_i64 as i128);
            l.v186 = 0_i64;
            // __asm_ucomisd_106(v185, 0x43dfffffffffffff);
            // __asm_ucomisd(v185, v185);
            l.v187 = 0_i64;
            l.v102 = (l.v187 as i128);
            l.v74 = l.v178;
            // function_cd549c((char *)&v103, &g75, &v74, v187);
            l.v73 = (0_i64 as i128);
            // __asm_rep_movsb_memcpy((char *)v179, (char *)&v73, 136);
            // v181++;
            l.v188 = (0_i64.wrapping_sub(l.v181));
            l.v189 = (0_i64 != 0_i64);
            l.v190 = (0_i64 != 0_i64);
            l.v191 = (0_i64 != 0_i64);
            l.v192 = 0_i64;
            // v179 += 136;
            // v180 += 64;
            l.v177 = ((l.v182 as i64) as i128);
            l.v176 = l.v181;
            return Some(77);
        }
        77 => {
            return Some(if (l.v188 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v182 = (0_i64 as i128);
            // function_177cc50(&v183, __asm_addsd_108(__asm_unpckhpd(__asm_movapd(v182), v182), v182));
            l.v193 = 0_i64;
            l.v184 = 0_i64;
            // function_30da80((int64_t *)&v72, v193, v184, v192, a5);
            l.v185 = (0_i64 as i128);
            l.v186 = 0_i64;
            // __asm_ucomisd_106(v185, 0x43dfffffffffffff);
            // __asm_ucomisd(v185, v185);
            l.v187 = (0_i64 | 0_i64);
            l.v102 = (l.v187 as i128);
            l.v74 = l.v178;
            // function_cd549c((char *)&v103, &g75, &v74, v187);
            l.v73 = (0_i64 as i128);
            // __asm_rep_movsb_memcpy((char *)v179, (char *)&v73, 136);
            // v181++;
            l.v188 = (0_i64.wrapping_sub(l.v181));
            l.v189 = (0_i64 != 0_i64);
            l.v190 = (0_i64 != 0_i64);
            l.v191 = (0_i64 != 0_i64);
            l.v192 = 0_i64;
            // v179 += 136;
            // v180 += 64;
            l.v177 = ((l.v182 as i64) as i128);
            l.v176 = l.v181;
            return Some(77);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part2(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v5 = (l.v4.wrapping_sub(8_i64));
            l.v101 = ((l.v177 as i64) as i128);
            l.v61 = 136_i64;
            l.v51 = (l.v67 as i64);
            l.v46 = l.v176;
            l.v42 = l.a6;
            return Some(316);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v55 = 21_i64;
            return Some(if (l.v89 != 1_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(405);
        }
        84 => {
            return Some(95);
        }
        85 => {
            l.v194 = (0_i64 as i128);
            l.v195 = 0_i64;
            l.v196 = (l.v195.wrapping_shr((63_i64 as u32)));
            l.v197 = (0_i64 as i128);
            l.v198 = 0_i64;
            // __asm_ucomisd(v194, __asm_xorpd(v197, v197));
            // __asm_ucomisd_106(v194, 0x43efffffffffffff);
            l.v199 = 0_i64;
            l.v99 = ((l.v194 as i64) as i128);
            l.v55 = l.v196;
            return Some(if (l.v199 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(405);
        }
        87 => {
            return Some(94);
        }
        88 => {
            // function_cd7810((int64_t)&v73, v199 + (int64_t)&g444);
            l.v99 = ((l.v194 as i64) as i128);
            l.v55 = l.v196;
            return Some(if ((l.v73 as i64) == -1_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(405);
        }
        90 => {
            return Some(93);
        }
        91 => {
            l.v67 = (0_i64 as i128);
            l.v100 = ((l.v194 as i64) as i128);
            l.v56 = l.v196;
            l.v83 = 0_i64;
            return Some(381);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            // function_de842b((int64_t *)&v73, (int64_t)v88);
            return Some(if ((l.v73 as i64) == -1_i64) { 97 } else { 98 });
        }
        97 => {
            // function_cd54fd((int64_t)&v67, (int64_t)&g288, 9, 21);
            l.v56 = 21_i64;
            l.v83 = 0_i64;
            return Some(99);
        }
        98 => {
            l.v67 = (0_i64 as i128);
            l.v56 = 21_i64;
            l.v83 = 0_i64;
            return Some(99);
        }
        99 => {
            return Some(381);
        }
        100 => {
            return Some(101);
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
            return Some(106);
        }
        106 => {
            return Some(129);
        }
        107 => {
            l.v200 = 0_i64;
            // __asm_pmovmskb(__asm_pcmpeqb(__asm_movdqa(0), g40));
            l.v97 = 0_i64;
            l.v201 = l.v97;
            l.v202 = 0_i64;
            // *v201 = v202;
            l.v43 = l.v97;
            l.v57 = 20_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v200;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v202 == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(246);
        }
        109 => {
            return Some(128);
        }
        110 => {
            l.v98 = 0_i64;
            l.v203 = l.v98;
            l.v204 = 0_i64;
            // *v203 = v204;
            l.v43 = l.v97;
            l.v57 = l.v98;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v200;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v204 == 0_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(246);
        }
        112 => {
            return Some(127);
        }
        113 => {
            l.v205 = 0_i64;
            l.v206 = l.v205;
            l.v207 = 0_i64;
            // *v206 = v207;
            l.v43 = l.v205;
            l.v57 = l.v98;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v200;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v207 == 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(246);
        }
        115 => {
            return Some(126);
        }
        116 => {
            l.v208 = 0_i64;
            // function_ddcdc9(&v70, a7, (int64_t)&g136, v98);
            // function_1315470((int64_t)&v70, a7);
            l.v209 = 0_i64;
            l.v3 = -4697853142986897870_i64;
            return Some(if (0_i64 != 1_i64) { 117 } else { 123 });
        }
        117 => {
            l.v210 = (0_i64 as u64);
            l.v211 = (l.a2.wrapping_add(72_i64));
            l.v212 = 0_i64;
            l.v213 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v210 as i64).wrapping_rem(_d) } });
            l.v214 = (0_i64 as u64);
            l.v59 = 0_i64;
            l.v65 = (l.v214 as i64);
            l.v33 = 1_i64;
            l.v39 = l.a6;
            l.v12 = l.v213;
            l.v17 = -4697853142986897870_i64;
            l.v26 = l.a2;
            l.v30 = l.v208;
            return Some(if ((l.v214 as i64) > l.v213) { 118 } else { 120 });
        }
        118 => {
            l.v90 = 0_i64;
            l.v215 = 0_i64;
            l.v216 = (l.v215.wrapping_add(1864_i64));
            // function_cf304b(v216, v214);
            // *(int128_t *)v216 = (int128_t)__asm_movdqu_93(__asm_movdqu(0));
            l.v91 = 0_i64;
            // *(int64_t *)v91 = 0;
            // *(int64_t *)(v91 + 24) = 0;
            // *(int64_t *)(v91 + 32) = 8;
            // *(int64_t *)(v91 + 40) = 0;
            // *(int64_t *)(v91 + 48) = -1;
            // *(char *)(v91 + 72) = 0;
            l.v217 = (l.v215.wrapping_add(2104_i64));
            l.v218 = (l.v215.wrapping_add(2112_i64));
            // function_cea3ff(*v217, *v218);
            // *v217 = v91;
            // *v218 = (int64_t)&g311;
            l.v7 = l.v211;
            l.v53 = 0_i64;
            l.v13 = l.v213;
            return Some(328);
        }
        119 => {
            return Some(122);
        }
        _ => None,
    }
}

// split-helper 4/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part3(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(326);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(125);
        }
        123 => {
            l.v7 = (l.a2.wrapping_add(72_i64));
            l.v90 = 0_i64;
            l.v53 = l.v209;
            l.v13 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v209.wrapping_rem(_d) } });
            l.v91 = l.v208;
            return Some(328);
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
            return Some(129);
        }
        129 => {
            return Some(144);
        }
        130 => {
            l.v219 = 0_i64;
            l.v220 = (l.v73 as i64);
            l.v221 = 0_i64;
            l.v222 = l.v221;
            l.v223 = 0_i64;
            // *v222 = v223;
            l.v43 = l.v220;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v219;
            l.v14 = l.v221;
            l.v22 = l.a6;
            return Some(if (l.v223 != 0_i64) { 131 } else { 142 });
        }
        131 => {
            l.v224 = (0_i64 as i8);
            return Some(if (l.v1 == (0_i64.wrapping_neg())) { 132 } else { 133 });
        }
        132 => {
            l.v224 = (0_i64 as i8);
            return Some(133);
        }
        133 => {
            return Some(if ((l.v67 as i64) == -1_i64) { 134 } else { 135 });
        }
        134 => {
            // function_cd54fd((int64_t)&v78, (int64_t)"USD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-mission...
            return Some(136);
        }
        135 => {
            l.v225 = (0_i64 as i128);
            l.v226 = 0_i64;
            // function_a53c60(v226, v225);
            l.v73 = (0_i64 as i128);
            l.v72 = (l.v226 as i128);
            // function_cd549c(&v78, &g61, (int64_t *)&v73, 0);
            // function_3f795d(v74, (int64_t)v87);
            return Some(136);
        }
        136 => {
            l.v228 = 0_i64;
            // function_13144b0(&v77, a2, &g78, 15);
            // function_13120b0(&v77, a2);
            // function_130e130(v1, (int64_t)v85, (int64_t)&g78, 15);
            // function_de770d(v1, a7, 1);
            // function_13144b0(v228, v1, &g81, 15);
            // function_1310d10(v228);
            // function_13144b0(&v75, v1, &g249, 22);
            // function_13120b0(&v75, v1);
            // function_130e130(v2, (int64_t)v85, (int64_t)&g249, 22);
            l.v229 = 0_i64;
            l.v230 = (l.v229.wrapping_add(1_i64));
            // *v222 = v230;
            l.v43 = -1_i64;
            l.v57 = 0_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = 1_i64;
            l.v14 = l.v221;
            return Some(if (l.v230 != 0_i64) { 137 } else { 141 });
        }
        137 => {
            l.v231 = (l.v229.wrapping_add(2_i64));
            // *v222 = v231;
            l.v43 = 0_i64;
            l.v57 = -1_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = 1_i64;
            l.v14 = l.v221;
            return Some(if (l.v231 != 0_i64) { 138 } else { 140 });
        }
        138 => {
            // function_dd3c6f((int64_t *)&v102, &g205, 23, v230);
            l.v232 = 0_i64;
            // *(int64_t *)v232 = 1;
            // *(int64_t *)(v232 + 8) = 1;
            // *(int64_t *)(v232 + 16) = v221;
            l.v233 = 0_i64;
            // *(int64_t *)v233 = 1;
            // *(int64_t *)(v233 + 8) = 1;
            // *(int64_t *)(v233 + 16) = v221;
            // *(char *)(v233 + 24) = v224;
            l.v73 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v71 = (0_i64 as i16);
            // function_de7dd3(v2, (int128_t *)&v74);
            // function_de8343(v228);
            // function_3f795d((int64_t)v102, v1);
            // function_13144b0(&v76, v2, &g206, 31);
            // function_13120b0(&v76, v2);
            l.v234 = (l.v85 as i64);
            // function_130e130(v234, (int64_t)v85, (int64_t)&g206, 31);
            // function_13144b0(&v70, v234, &g186, 36);
            // function_13120b0(&v70, v234);
            l.v235 = (l.v69 as i64);
            // function_130e130(v235, (int64_t)v85, (int64_t)&g186, 36);
            // function_13144b0(&v68, v235, &g137, 35);
            // function_13120b0(&v68, v235);
            l.v236 = (l.v85 as i64);
            // function_130e130(v1, v236, (int64_t)&g137, 35);
            // function_13144b0((int64_t *)&v102, v1, (int64_t *)".frvr-unlock-bp-screen__vip-textimg.frvr-main-menu-trophies-icon./img/frvr-ui/ticket-o...
            // function_13120b0((int64_t *)&v102, v1);
            l.v237 = (l.v85 as i64);
            // function_130e130(v1, v237, (int64_t)".frvr-unlock-bp-screen__vip-textimg.frvr-main-menu-trophies-icon./img/frvr-ui/ticket-outline.svg.frv...
            // function_13144b0(v228, v1, &g58, 4);
            // function_1314cd0(&v74, v228, &g93, 38);
            // function_dd3c6f(v228, &g94, 27, 38);
            // function_cf5b55(&v74, v228);
            // function_13144b0(v228, v1, &g283, 3);
            l.v238 = 0_i64;
            l.v239 = 0_i64;
            // function_1314c60(v238, v239, &g95, 26);
            // function_1310d10(&v74);
            // function_13144b0(v228, v1, &g58, 4);
            // function_1314cd0(&v74, v228, &g96, 37);
            // function_dd3c6f(v228, &g97, 26, 37);
            // function_cf5b55(&v74, v228);
            // function_13130d0(v1);
            // function_cf3407((int64_t *)&v102);
            l.v240 = 0_i64;
            // *(int64_t *)v240 = 1;
            // *(int64_t *)(v240 + 8) = 1;
            l.v73 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v71 = (0_i64 as i16);
            l.v103 = 0_i64;
            // function_1319e80(v1, v239, v1, v1);
            // function_13130d0(v1);
            // function_cf3407(&v68);
            // function_13144b0((int64_t *)&v102, v235, &g138, 33);
            // function_13120b0((int64_t *)&v102, v235);
            // function_130e130(v1, v237, (int64_t)&g138, 33);
            // function_13144b0(v228, v1, &g283, 3);
            // function_1314c60(v238, v239, &g108, 31);
            // function_1310d10(&v74);
            // function_13130d0(v1);
            // function_cf3407((int64_t *)&v102);
            // function_13130d0((int64_t)v69);
            // function_cf3407(&v70);
            // function_13144b0(&v68, v234, &g187, 33);
            // function_13120b0(&v68, v234);
            // function_130e130(v1, v236, (int64_t)&g187, 33);
            // function_13144b0((int64_t *)&v102, v1, &g139, 31);
            // function_13120b0((int64_t *)&v102, v1);
            // function_130e130(v1, v237, (int64_t)&g139, 31);
            // function_13144b0(v228, v1, &g283, 3);
            // function_1314c60(v238, v239, &g109, 25);
            // function_1310d10(&v74);
            // function_13130d0(v1);
            // function_cf3407((int64_t *)&v102);
            // function_13144b0((int64_t *)&v102, v1, &g140, 36);
            // function_13120b0((int64_t *)&v102, v1);
            // function_130e130(v1, v237, (int64_t)&g140, 36);
            // function_13144b0(v228, v1, &g283, 3);
            // function_1314c60(v238, v239, &g110, 27);
            // function_1310d10(&v74);
            // function_13130d0(v1);
            // function_cf3407((int64_t *)&v102);
            // function_13130d0(v1);
            // function_cf3407(&v68);
            // function_13130d0(v234);
            // function_cf3407(&v76);
            // function_13130d0(v2);
            // function_cf3407(&v75);
            // function_13130d0(v1);
            // function_cf3407(&v77);
            // function_3f795d((int64_t)v78, v1);
            // function_eeead2(&v67);
            l._ret = 0_i64;
            return None;
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(246);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(173);
        }
        145 => {
            l.v241 = 0_i64;
            l.v242 = l.v241;
            l.v243 = 0_i64;
            // *v242 = v243;
            l.v43 = l.v241;
            l.v57 = 17_i64;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.a4;
            l.v14 = l.a3;
            l.v22 = l.a6;
            return Some(if (l.v243 == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(246);
        }
        147 => {
            return Some(172);
        }
        148 => {
            l.v82 = l.v241;
            // function_cedf24((int64_t *)&v79, a7 + (int64_t)&g16);
            // function_cedf24((int64_t *)&v80, a7 + (int64_t)&g460);
            l.v244 = 0_i64;
            return Some(if ((l.v80 as i64) != -1_i64) { 149 } else { 152 });
        }
        149 => {
            l.v245 = 0_i64;
            l.v244 = 0_i64;
            return Some(if (l.v245 != 0_i64) { 150 } else { 151 });
        }
        150 => {
            l.v244 = 0_i64;
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v246 = 0_i64;
            // function_ef6286((int64_t *)&v81, v244);
            l.v247 = l.v244;
            l.v248 = l.v246;
            l.v249 = 0_i64;
            return Some(if ((l.v81 as i64) != -1_i64) { 153 } else { 154 });
        }
        153 => {
            l.v248 = 0_i64;
            // function_d0a097(v248);
            // __asm_ucomisd_106(v87, 0x3ff0000000000000);
            l.v247 = 4_i64;
            l.v249 = 0_i64;
            return Some(154);
        }
        154 => {
            l.v250 = 0_i64;
            l.v251 = 0_i64;
            l.v252 = l.v251;
            l.v253 = 0_i64;
            // *v252 = v253;
            l.v43 = l.v251;
            l.v57 = l.v250;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v249;
            l.v14 = l.a2;
            l.v22 = l.v246;
            return Some(if (l.v253 == 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(246);
        }
        156 => {
            return Some(171);
        }
        157 => {
            l.v254 = 0_i64;
            l.v255 = l.v254;
            l.v256 = 0_i64;
            // *v255 = v256;
            l.v43 = l.v254;
            l.v57 = l.v250;
            l.v35 = l.a5;
            l.v36 = l.a6;
            l.v10 = l.v249;
            l.v14 = l.a2;
            l.v22 = l.v246;
            return Some(if (l.v256 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(246);
        }
        159 => {
            return Some(170);
        }
        _ => None,
    }
}

// split-helper 5/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part4(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            // function_1315470(v248, v247);
            l.v257 = 0_i64;
            l.v3 = -633206141231755031_i64;
            return Some(if (0_i64 != 1_i64) { 161 } else { 167 });
        }
        161 => {
            l.v258 = (0_i64 as u64);
            l.v259 = (l.a2.wrapping_add(72_i64));
            l.v260 = 0_i64;
            l.v261 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v258 as i64).wrapping_rem(_d) } });
            l.v262 = (0_i64 as u64);
            l.v58 = 0_i64;
            l.v48 = l.v261;
            l.v64 = (l.v262 as i64);
            l.v32 = 1_i64;
            l.v38 = l.a6;
            l.v11 = l.v249;
            l.v16 = l.a2;
            l.v25 = 8135594581484738578_i64;
            l.v29 = -633206141231755031_i64;
            return Some(if ((l.v262 as i64) > l.v261) { 162 } else { 164 });
        }
        162 => {
            l.v263 = 0_i64;
            l.v264 = 0_i64;
            l.v265 = (l.v264.wrapping_add(1864_i64));
            // function_cf304b(v265, v262);
            // __asm_movupd_105(*(int128_t *)v265, __asm_movupd(v87));
            l.v266 = 0_i64;
            // *(char *)v266 = 0;
            l.v267 = (l.v264.wrapping_add(2104_i64));
            l.v268 = (l.v264.wrapping_add(2112_i64));
            // function_cea3ff(*v267, *v268);
            // *v267 = v266;
            // *v268 = (int64_t)&g302;
            l.v8 = l.v259;
            l.v54 = l.v263;
            l.v50 = 0_i64;
            l.v44 = l.v261;
            l.v9 = l.v265;
            return Some(283);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(281);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(169);
        }
        167 => {
            l.v8 = (l.a2.wrapping_add(72_i64));
            l.v54 = 0_i64;
            l.v50 = l.v257;
            l.v44 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v257.wrapping_rem(_d) } });
            l.v9 = l.v249;
            return Some(283);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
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
            panic!("index out of bounds");
            l.v47 = l.v271;
            l.v37 = l.v272;
            l.v15 = l.v273;
            l.v24 = l.v274;
            return Some(443);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v271 = l.v1633;
            l.v270 = l.v1634;
            l.v269 = l.v1635;
            l.v272 = l.v1636;
            l.v273 = l.v1637;
            l.v274 = l.v1638;
            return Some(174);
        }
        177 => {
            return Some(178);
        }
        178 => {
            // function_13130d0(*v596);
            // function_cf3407((int64_t *)(v4 + (int64_t)&g1));
            // function_13130d0(*v1348);
            // function_cf3407(v577);
            // function_13130d0(*v574);
            // function_cf3407(v572);
            l.v563 = l.v1360;
            l.v564 = l.v1358;
            l.v565 = 0_i64;
            l.v566 = l.v1359;
            l.v567 = 0_i64;
            return Some(483);
        }
        179 => {
            return Some(180);
        }
        180 => {
            // *v437 = v1404;
            l.v1639 = 0_i64;
            // *v428 = 28;
            // function_13144b0(v1368, v1639, (int64_t *)".item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticke...
            l.v1640 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v1434.wrapping_rem(_d) } }) as u64);
            // *v428 = 37;
            // function_1315340(v1439, v1368, (int32_t)v1640, (int64_t *)"item-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unloc...
            // function_1314360(v1439, v1366);
            l.v1641 = 0_i64;
            l.v1642 = 0_i64;
            l.v1643 = (0_i64 as u64);
            l.v1633 = l.v1436;
            l.v1634 = (l.v1643 as i64);
            l.v1635 = l.v1642;
            l.v1636 = l.v1402;
            l.v1637 = l.v1434;
            l.v1638 = l.v1433;
            return Some(if ((l.v1643 as i64) <= l.v1642) { 181 } else { 183 });
        }
        181 => {
            return Some(176);
        }
        182 => {
            return Some(183);
        }
        183 => {
            // *v428 = 11;
            l.v1644 = 0_i64;
            l.v1645 = 0_i64;
            // *v428 = 80;
            l.v1646 = 0_i64;
            // *v428 = 1;
            // *(int64_t *)v1646 = 1;
            // *(int64_t *)(v1646 + 8) = 1;
            // *(int64_t *)(v1646 + 16) = *v595;
            // *(int64_t *)(v1646 + 24) = __asm_movsd_95(__asm_movsd(*v1369));
            l.v1647 = (0_i64 as i128);
            l.v1648 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)(v1646 + 32), v1647);
            // __asm_movupd_105(*(int128_t *)(v1646 + 48), v1648);
            // *(int64_t *)(v1646 + 64) = *v523;
            // *(char *)(v1646 + 72) = (char)v1434;
            // *(char *)(v1646 + 73) = *v444;
            // unsigned char v1435;
            // *(char *)(v1646 + 74) = v1435 != 0 ? 11 : (char)*v1362;
            // *v1370 = 0;
            // *v560 = v1646;
            // *v1371 = (int64_t)&g321;
            // function_cfb9fe(v1645 + (int64_t)&g444 + v1644, v1368);
            // *v428 = 72;
            // __asm_rep_movsb_memcpy(v1373, (char *)v1436, 72);
            // function_13120b0(v1375, v1374);
            // *(char *)(v4 + 3068) = 1;
            l.v1649 = 0_i64;
            // function_130e130(v1649, (int64_t)*(int32_t *)(v4 + 3064), v1640, 0);
            // *v430 = v1649;
            // *v428 = 27;
            // function_13144b0(v1376, v1649, &g250, 27);
            // function_13120b0(v1376, v1649);
            // *(char *)(v4 + 1020) = 1;
            l.v1650 = (0_i64 as u32);
            l.v1651 = 0_i64;
            // function_130e130(v1651, (int64_t)v1650, (int64_t)&g250, 27);
            return Some(if (0_i64 == 0_i64) { 184 } else { 202 });
        }
        184 => {
            l.v1656 = 0_i64;
            l.v1660 = 0_i64;
            l.v1657 = ((l.v1647 as i64) as i128);
            return Some(if (l.v1660 == 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(208);
        }
        186 => {
            return Some(201);
        }
        187 => {
            l.v1661 = (0_i64 as i32);
            l.v1657 = ((l.v1647 as i64) as i128);
            return Some(if ((l.v1661 as i64) != 0_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(208);
        }
        189 => {
            return Some(200);
        }
        190 => {
            // unsigned char v1662 = llvm_ctpop_i8((char)v1661);
            l.v1663 = (0_i64 as i128);
            // __asm_ucomisd_106(v1663, 0x4014000000000000);
            l.v1657 = ((l.v1663 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(208);
        }
        192 => {
            return Some(199);
        }
        193 => {
            l.v1657 = ((l.v1663 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(208);
        }
        195 => {
            return Some(198);
        }
        196 => {
            l.v1664 = 0_i64;
            // *(int64_t *)(v4 + 16) = *v1356;
            l.v3 = 0_i64;
            // *v448 = 16;
            // function_d47a57(v1651, 0, 0, v1656, *(int64_t *)(v1660 + 240), v1664);
            l.v1658 = ((l.v1663 as i64) as i128);
            l.v1654 = 0_i64;
            l.v1653 = l.v1664;
            return Some(233);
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

// split-helper 6/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part5(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(207);
        }
        202 => {
            // function_13144b0(v1368, v1651, &g212, 27);
            // function_cd7810(v1436, *v437);
            return Some(if (0_i64 == -1_i64) { 203 } else { 204 });
        }
        203 => {
            // *v602 = 0;
            // *v1378 = 1;
            // *v613 = 0;
            l.v1665 = ((l.v1647 as i64) as i128);
            return Some(205);
        }
        204 => {
            // *v613 = *v609;
            l.v1666 = (0_i64 as i128);
            // *v612 = (int128_t)__asm_movapd_98(v1666);
            l.v1665 = ((l.v1666 as i64) as i128);
            return Some(205);
        }
        205 => {
            // *v428 = 14;
            // *v607 = v601;
            // *v608 = 0x15ebab2;
            // function_cd549c(v1379, &g62, v1439, 27);
            // function_3f795d(*v602, *v1378);
            // *v428 = 10;
            // function_cf7162(v1436, v1366, "backgroundbackground-size-webkit-background-sizebackground-positionbackground-position-xbackground-positio...
            // function_1310d10(v1439);
            l.v1659 = ((l.v1665 as i64) as i128);
            l.v1655 = l.v1366;
            l.v1652 = l.v1402;
            return Some(210);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v1667 = 0_i64;
            // *v428 = 1;
            // function_ddb49a(v1651, v1667);
            l.v1658 = ((l.v1657 as i64) as i128);
            l.v1654 = l.v1667;
            l.v1653 = l.v1402;
            return Some(233);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v1668 = l.v1652;
            // function_13130d0(v1651);
            // function_cf3407(v1376);
            // *v595 = *v1363;
            // *(char *)(v4 + 1527) = -2;
            // function_1315470(v1343, v1655);
            l.v1669 = 0_i64;
            l.v1670 = 0_i64;
            l.v1671 = (0_i64 as u64);
            l.v1672 = ((l.v1659 as i64) as i128);
            l.v1673 = 0_i64;
            l.v1674 = l.v1669;
            return Some(if ((l.v1671 as i64) != 1_i64) { 211 } else { 215 });
        }
        211 => {
            l.v1675 = (0_i64 as u64);
            l.v1676 = 0_i64;
            l.v1677 = 0_i64;
            l.v1678 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1675 as i64).wrapping_rem(_d) } }) as u64);
            l.v1679 = (0_i64 as u64);
            l.v1633 = l.v1669;
            l.v1634 = (l.v1679 as i64);
            l.v1635 = (l.v1678 as i64);
            l.v1636 = l.v1668;
            l.v1637 = l.v1670;
            l.v1638 = l.v1676;
            return Some(if ((l.v1679 as i64) <= (l.v1678 as i64)) { 212 } else { 214 });
        }
        212 => {
            return Some(176);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v1680 = 0_i64;
            l.v1681 = 0_i64;
            l.v1682 = 0_i64;
            // function_cf304b(v1682, v1679);
            // *(int64_t *)(v1681 + (int64_t)&g443 + 16) = *v1371;
            l.v1683 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v1682, v1683);
            l.v1672 = ((l.v1683 as i64) as i128);
            l.v1673 = l.v1680;
            l.v1674 = l.v1676;
            return Some(215);
        }
        215 => {
            l.v1684 = ((l.v1672 as i64) as i128);
            // function_13147d0(v1670, v1674);
            // function_130e130(v1670, v1674, v1669, v1673);
            l.v1685 = l.v1673;
            l.v1686 = l.v1674;
            return Some(if (0_i64 != -1_i64) { 216 } else { 217 });
        }
        216 => {
            l.v1687 = 0_i64;
            l.v1688 = 0_i64;
            l.v3 = 0_i64;
            // *v428 = 25;
            // function_de7bd6(v1670, &g213, 25, v1687, *(int64_t *)(v4 + 536), v1688);
            l.v1685 = l.v1687;
            l.v1686 = 0_i64;
            return Some(217);
        }
        217 => {
            l.v1689 = l.v1685;
            // function_13130d0(v1670);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v1671 as i64).wrapping_rem(_d) } }) != 0_i64) { 218 } else { 219 });
        }
        218 => {
            // function_cf304b(v559, v1686);
            return Some(219);
        }
        219 => {
            l.v1690 = 0_i64;
            l.v1691 = ((l.v1684 as i64) as i128);
            return Some(if (l.v1690 == 0_i64) { 220 } else { 222 });
        }
        220 => {
            return Some(235);
        }
        221 => {
            return Some(232);
        }
        222 => {
            l.v1691 = ((l.v1684 as i64) as i128);
            return Some(if (0_i64 != 1_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(235);
        }
        224 => {
            return Some(231);
        }
        225 => {
            l.v1696 = (0_i64 as i128);
            // function_a53c60(v559, v1696);
            // *v1376 = v559;
            // *(int64_t *)(v4 + 968) = 0x15ebab2;
            // function_cd549c(v1382, &g66, v1376, v1689);
            // function_3f795d(*v561, *v560);
            l.v1697 = 0_i64;
            l.v1691 = ((l.v1696 as i64) as i128);
            return Some(if (l.v1697 == -1_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(235);
        }
        227 => {
            return Some(230);
        }
        228 => {
            l.v1694 = l.v1697;
            l.v1695 = ((l.v1696 as i64) as i128);
            l.v1693 = 0_i64;
            l.v1692 = 0_i64;
            return Some(237);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            // *v428 = 14;
            l.v1659 = ((l.v1658 as i64) as i128);
            l.v1655 = l.v1654;
            l.v1652 = l.v1653;
            return Some(210);
        }
        234 => {
            return Some(235);
        }
        235 => {
            // *v428 = 1;
            l.v1694 = 0_i64;
            l.v1695 = ((l.v1691 as i64) as i128);
            l.v1693 = 1_i64;
            l.v1692 = 0_i64;
            return Some(237);
        }
        236 => {
            return Some(237);
        }
        237 => {
            // *v1369 = v1694;
            l.v1698 = 0_i64;
            // *v1383 = v1698 + 136;
            l.v1699 = 0_i64;
            // function_13144b0(v1368, v1699, &g251, 27);
            // function_1314cd0(v1384, v1368, (int64_t *)v1693, v1692);
            l.v1700 = 0_i64;
            // function_13120b0(v1384, v1366);
            // *(char *)(v4 + (int64_t)&g11) = 1;
            l.v1701 = (0_i64 as u32);
            l.v1702 = 0_i64;
            // function_130e130(v1702, (int64_t)v1701, v1693, v1692);
            // unsigned char v1703 = *v1355;
            l.v1704 = 0_i64;
            // *v428 = 1;
            // function_de7a89(v1702, *(int64_t *)(v1698 + 24), v1700, 1, 0, v1703);
            // function_13130d0(v1702);
            // function_cf3407(v1384);
            // function_3f795d(*v1369, v1693);
            // function_13130d0(v1699);
            // function_cf3407(v1375);
            // function_cf5237(*v595, *v1381);
            l.v1705 = 0_i64;
            l.v1706 = 0_i64;
            // *v435 = v1706;
            l.v1707 = 0_i64;
            l.v1385 = l.v1707;
            l.v1386 = 0_i64;
            l.v1387 = l.v1702;
            l.v1388 = l.v1704;
            l.v1389 = 0_i64;
            l.v1390 = l.v1365;
            l.v1391 = l.v1706;
            l.v1392 = l.v1705;
            l.v1393 = ((l.v1648 as i64) as i128);
            l.v1394 = ((l.v1695 as i64) as i128);
            l.v1358 = l.v1704;
            l.v1359 = l.v1702;
            l.v1360 = l.v1707;
            return Some(if (l.v1705 == 0_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(178);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part6(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(710);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v1708 = l.v485;
            // *v1708 = *v1708 + 1;
            // function_3f795d(*(int64_t *)v486, *(int64_t *)(v4 + 656));
            // *v487 = 8;
            l.v5 = l.v487;
            l.v101 = ((l.v482 as i64) as i128);
            l.v61 = 8_i64;
            l.v51 = l.v492;
            l.v46 = 0_i64;
            l.v42 = l.a6;
            return Some(316);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(246);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v1709 = (l.v4.wrapping_add(520_i64));
            // *(int64_t *)v1709 = *(int64_t *)(v4 + 32);
            // *(int64_t *)(v4 + 528) = __asm_movsd_95(__asm_movaps_100(*(int128_t *)(v4 + 96)));
            l.v1710 = (0_i64 as i128);
            // *(int64_t *)(v4 + 72) = __asm_movsd_95(v1710);
            return Some(248);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v1711 = l.v14;
            l.v1712 = l.v36;
            l.v1713 = l.v35;
            l.v1714 = l.v57;
            l.v1715 = ((l.v594 as i64) as i128);
            // *(int64_t *)(v4 + 144) = v22;
            l.v1716 = (l.v4.wrapping_add(752_i64));
            // *(int64_t *)v1716 = 1;
            // *(int64_t *)(v4 + 760) = __asm_movsd_95(v1710);
            l.v1717 = 0_i64;
            // *(int64_t *)v1717 = v43;
            // *(int64_t *)(v4 + (int64_t)&g452 + 8) = v1714;
            l.v1718 = (l.v4.wrapping_add(448_i64));
            // *(int64_t *)(v4 + (int64_t)&g452 + 16) = v1718;
            // *(int64_t *)(v4 + (int64_t)&g452 + 24) = v1709;
            // *(int64_t *)(v4 + (int64_t)&g452 + 32) = v1716;
            l.v1719 = 0_i64;
            // function_de9441(v1719, v1717);
            return Some(if (0_i64 != 2_i64) { 249 } else { 273 });
        }
        249 => {
            l.v1720 = (l.v4.wrapping_sub(8_i64));
            // *v1720 = 8;
            l.v1721 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)136, (char *)(v4 + 0x1260), 136);
            l.v1722 = (l.v4.wrapping_add(4160_i64));
            l.v1723 = l.v1722;
            // *v1723 = v1721;
            // *(int64_t *)(v4 + 0x1048) = 136;
            l.v1724 = (l.v4.wrapping_add(4176_i64));
            // *v1724 = 1;
            l.v1725 = (l.v4.wrapping_add(960_i64));
            // *(int64_t *)(v4 + 992) = *(int64_t *)(v4 + 3040);
            l.v1726 = (0_i64 as i128);
            l.v1727 = (0_i64 as i128);
            // *(int128_t *)(v4 + 976) = (int128_t)__asm_movapd_98(v1727);
            // *(int128_t *)v1725 = (int128_t)__asm_movaps(v1726);
            l.v1728 = (l.v4.wrapping_add(1504_i64));
            // *v1720 = 1;
            // function_de9441(v1728, v1725);
            l.v1729 = l.v1728;
            l.v1730 = l.v1722;
            return Some(if (0_i64 != 2_i64) { 250 } else { 258 });
        }
        250 => {
            l.v1731 = 1_i64;
            l.v1732 = 0_i64;
            l.v1733 = 136_i64;
            return Some(if (l.v1731 == 0_i64) { 251 } else { 252 });
        }
        251 => {
            // *v1720 = 1;
            // function_de96a4(v1730, 1);
            l.v1733 = 0_i64;
            return Some(252);
        }
        252 => {
            l.v1734 = l.v1733;
            // v1732 += 136;
            // __asm_rep_movsb_memcpy((char *)(v1734 + v1732), (char *)v1728, 136);
            // v1731++;
            // *v1724 = v1731;
            // function_de9441(v1728, v1725);
            return Some(253);
        }
        253 => {
            return Some(if (0_i64 != 2_i64) { 254 } else { 257 });
        }
        254 => {
            l.v1733 = l.v1734;
            return Some(if (l.v1731 == 0_i64) { 255 } else { 256 });
        }
        255 => {
            // *v1720 = 1;
            // function_de96a4(v1730, 1);
            l.v1733 = 0_i64;
            return Some(256);
        }
        256 => {
            l.v1734 = l.v1733;
            // v1732 += 136;
            // __asm_rep_movsb_memcpy((char *)(v1734 + v1732), (char *)v1728, 136);
            // v1731++;
            // *v1724 = v1731;
            // function_de9441(v1728, v1725);
            return Some(253);
        }
        257 => {
            return Some(258);
        }
        258 => {
            // *(int128_t *)(v4 + 3616) = (int128_t)__asm_movapd_98(__asm_movupd(*v1730));
            l.v1735 = (0_i64 as u64);
            // *(int64_t *)(v4 + 3632) = v1735;
            l.v1736 = 0_i64;
            l.v1737 = (l.v4.wrapping_add(48_i64));
            l.v1738 = l.v1737;
            // *v1738 = v1735;
            l.v389 = l.v1738;
            l.v390 = l.v1718;
            l.v391 = ((l.v1727 as i64) as i128);
            l.v392 = 0_i64;
            l.v393 = l.v1713;
            l.v394 = l.v1712;
            l.v395 = l.v1736;
            return Some(if ((l.v1735 as i64) >= 2_i64) { 259 } else { 270 });
        }
        259 => {
            l.v381 = l.v1737;
            l.v382 = l.v1718;
            l.v383 = ((l.v1727 as i64) as i128);
            l.v384 = 0_i64;
            l.v385 = l.v1713;
            l.v386 = l.v1712;
            l.v387 = l.v1736;
            l.v388 = (l.v1735 as i64);
            return Some(if ((l.v1735 as i64) >= 21_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(314);
        }
        261 => {
            return Some(269);
        }
        262 => {
            l.v1739 = 0_i64;
            l.v389 = l.v1738;
            l.v390 = l.v1718;
            l.v391 = ((l.v1727 as i64) as i128);
            l.v392 = 0_i64;
            l.v393 = l.v1713;
            l.v394 = l.v1712;
            l.v395 = l.v1736;
            l.v1740 = 136_i64;
            return Some(if (l.v1739 != 136_i64) { 263 } else { 267 });
        }
        263 => {
            // function_de851c(v1736, v1740 + v1736);
            l.v1741 = (l.v1740.wrapping_add(136_i64));
            l.v389 = l.v1738;
            l.v390 = l.v1718;
            l.v391 = ((l.v1727 as i64) as i128);
            l.v392 = 0_i64;
            l.v393 = l.v1713;
            l.v394 = l.v1712;
            l.v395 = l.v1736;
            l.v1740 = l.v1741;
            return Some(264);
        }
        264 => {
            return Some(if (l.v1739 != l.v1741) { 265 } else { 266 });
        }
        265 => {
            // function_de851c(v1736, v1740 + v1736);
            l.v1741 = (l.v1740.wrapping_add(136_i64));
            l.v389 = l.v1738;
            l.v390 = l.v1718;
            l.v391 = ((l.v1727 as i64) as i128);
            l.v392 = 0_i64;
            l.v393 = l.v1713;
            l.v394 = l.v1712;
            l.v395 = l.v1736;
            l.v1740 = l.v1741;
            return Some(264);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(276);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(272);
        }
        270 => {
            return Some(276);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(275);
        }
        273 => {
            // *(int64_t *)(v4 + (int64_t)&g456) = 0;
            // *(int64_t *)(v4 + (int64_t)&g457) = 8;
            // *(int64_t *)(v4 + (int64_t)&g458) = 0;
            l.v1742 = (l.v4.wrapping_add(48_i64));
            // *v1742 = 0;
            l.v389 = l.v1742;
            l.v390 = l.v1718;
            l.v391 = ((l.v1715 as i64) as i128);
            l.v392 = l.v1714;
            l.v393 = l.v1713;
            l.v394 = l.v1712;
            l.v395 = l.v1711;
            return Some(276);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v396 = l.v395;
            l.v397 = 0_i64;
            l.v398 = (l.v4.wrapping_sub(8_i64));
            // *v398 = 15;
            // function_dd3c6f((int64_t *)v397, &g267, 15, v392);
            l.v399 = 0_i64;
            l.v400 = (l.v4.wrapping_add(224_i64));
            // *v400 = (int128_t)v399;
            l.v401 = (l.v4.wrapping_add(152_i64));
            // *v401 = *(int64_t *)(v4 + (int64_t)&g418 + 16);
            l.v402 = (l.v4.wrapping_add(664_i64));
            l.v403 = (l.v4.wrapping_add(1504_i64));
            l.v404 = l.v403;
            // function_30da80(v404, *(int64_t *)(v4 + 656), *v402, v392, v393);
            l.v405 = 0_i64;
            l.v406 = (l.v4.wrapping_add(272_i64));
            // *v406 = (int128_t)v405;
            l.v407 = l.v390;
            l.v408 = (l.v4.wrapping_add(1520_i64));
            l.v409 = 0_i64;
            l.v410 = (l.v4.wrapping_add(4704_i64));
            // *v398 = 15;
            // function_dd3c6f((int64_t *)v410, &g267, 15, v392);
            // *v404 = 1;
            // *(int64_t *)(v4 + 1512) = __asm_movsd_95(__asm_movsd(*(int64_t *)(v4 + 72)));
            // *v408 = 0;
            // *(int64_t *)(v4 + 1536) = 0;
            // *(int64_t *)(v4 + 1552) = *v407 != 0 ? v409 : 0;
            l.v411 = (l.v4.wrapping_add(96_i64));
            // *(int64_t *)(v4 + 1560) = __asm_movsd_95(__asm_movaps_100(*v411));
            // __asm_movups_92(*(int128_t *)(v4 + 1568), __asm_movaps_100(*v400));
            // *(int64_t *)(v4 + 1584) = *v401;
            // *(int64_t *)(v4 + 1592) = -1;
            // *(int64_t *)(v4 + 1616) = -1;
            // __asm_movups_92(*(int128_t *)(v4 + 1640), __asm_movaps_100(*v406));
            // *(int64_t *)(v4 + 1656) = *v408;
            // *(char *)(v4 + 1664) = 0;
            // *(char *)(v4 + 1696) = 0;
            // *(int64_t *)(v4 + 1728) = 0;
            l.v412 = (l.v4.wrapping_add(976_i64));
            // *v412 = *v402;
            // *(int64_t *)(v4 + 1768) = 0;
            l.v413 = (0_i64 as i128);
            l.v414 = 0_i64;
            l.v415 = (l.v4.wrapping_add(960_i64));
            // *v415 = (int128_t)v414;
            // __asm_movups_92(*(int128_t *)(v4 + 1744), __asm_xorps(v413, v413));
            l.v416 = 0_i64;
            l.v417 = 0_i64;
            l.v418 = (l.v4.wrapping_add(3616_i64));
            l.v419 = l.v418;
            return Some(if (l.v417 != 0_i64) { 277 } else { 278 });
        }
        277 => {
            l.v420 = (l.v4.wrapping_add(3624_i64));
            l.v421 = l.v396;
            return Some(279);
        }
        278 => {
            // function_ee8a59(v418);
            l.v422 = (l.v4.wrapping_add(3624_i64));
            l.v420 = l.v422;
            l.v421 = 0_i64;
            return Some(279);
        }
        279 => {
            l.v423 = 0_i64;
            // *(int64_t *)v423 = *v407 != 0 ? v409 : 0;
            // *(int64_t *)(v423 + 8) = __asm_movsd_95(__asm_movaps_100(*v411));
            // __asm_movups_92(*(int128_t *)(v423 + 16), __asm_movups(*(int128_t *)v410));
            // *(int64_t *)(v423 + 32) = *(int64_t *)(v4 + 0x1270);
            // *(int128_t *)(v423 + 40) = (int128_t)__asm_movdqu_93(__asm_movdqa(*v415));
            // *(int64_t *)(v423 + 56) = *v412;
            // *(int64_t *)(v423 + 64) = -1;
            // *(char *)(v423 + 88) = -1;
            // *(int64_t *)(v423 + 120) = v416;
            // *(int16_t *)(v423 + 128) = 256;
            l.v424 = 0_i64;
            // *v424 = *v424 + 1;
            l.v5 = l.v398;
            l.v101 = ((l.v391 as i64) as i128);
            l.v61 = 0_i64;
            l.v51 = 0_i64;
            l.v46 = (l.v417.wrapping_add(1_i64));
            l.v42 = l.v394;
            return Some(316);
        }
        _ => None,
    }
}

// split-helper 8/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part7(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            panic!("index out of bounds");
            l.v461 = ((l.v770 as i64) as i128);
            l.v59 = l.v58;
            l.v65 = l.v64;
            l.v33 = l.v32;
            l.v39 = l.v38;
            l.v12 = l.v11;
            l.v17 = l.v16;
            l.v26 = l.v25;
            l.v30 = l.v29;
            return Some(326);
        }
        282 => {
            return Some(283);
        }
        283 => {
            // function_13147d0(a2, v50);
            l.v771 = 0_i64;
            l.v772 = (0_i64 as u64);
            l.v58 = l.v54;
            l.v48 = l.v44;
            l.v64 = (l.v772 as i64);
            l.v32 = 1_i64;
            l.v38 = l.a6;
            l.v11 = l.v9;
            l.v16 = l.a2;
            l.v25 = 8135594581484738578_i64;
            l.v29 = -633206141231755031_i64;
            return Some(if ((l.v772 as i64) > l.v44) { 284 } else { 311 });
        }
        284 => {
            l.v782 = 0_i64;
            l.v783 = 0_i64;
            l.v784 = 0_i64;
            // *(int64_t *)(v783 + 2104) = 0;
            l.v785 = l.v784;
            return Some(if (l.v784 == 0_i64) { 285 } else { 286 });
        }
        285 => {
            l.v785 = 0_i64;
            return Some(286);
        }
        286 => {
            l.v786 = l.v785;
            // function_130e130(a2, v50, v782, v54);
            l.v787 = (l.v1 ^ 8135594581484738578_i64);
            l.v471 = l.v8;
            l.v469 = l.a2;
            l.v474 = l.a6;
            l.v475 = l.v786;
            l.v476 = l.v787;
            return Some(if (((l.v73 as i64) ^ (0_i64.wrapping_neg())) != 0_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(374);
        }
        288 => {
            return Some(310);
        }
        289 => {
            l.v788 = l.v786;
            return Some(if (0_i64 != 0_i64) { 290 } else { 291 });
        }
        290 => {
            return Some(292);
        }
        291 => {
            // *v788 = 1;
            l.v73 = (-9223372036854775803_i64 as i128);
            // function_dd3c3b(v82, (int64_t *)&v73, v782);
            return Some(292);
        }
        292 => {
            l.v789 = 0_i64;
            // function_13144b0((int64_t *)&v78, a2, &g78, 15);
            // function_13120b0((int64_t *)&v78, a2);
            // function_130e130(v1, (int64_t)v85, (int64_t)&g78, 15);
            // function_de770d(v1, a7, 1);
            // function_13144b0(v789, v1, &g81, 15);
            // function_1310d10(v789);
            l.v790 = 0_i64;
            // function_13144b0(&v77, v1, &g207, 15);
            // function_13120b0(&v77, v1);
            l.v791 = 0_i64;
            l.v792 = l.v82;
            l.v793 = 0_i64;
            // *v792 = v793;
            l.v43 = l.v791;
            l.v57 = 15_i64;
            l.v35 = 1_i64;
            l.v36 = l.a6;
            l.v14 = l.v790;
            return Some(if (l.v793 == 0_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(244);
        }
        294 => {
            return Some(309);
        }
        295 => {
            l.v794 = l.v82;
            l.v795 = 0_i64;
            // *v794 = v795;
            l.v43 = l.v791;
            l.v57 = 15_i64;
            l.v35 = 1_i64;
            l.v36 = l.a6;
            l.v14 = l.v790;
            return Some(if (l.v795 == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(244);
        }
        297 => {
            return Some(308);
        }
        298 => {
            // function_dd3c6f(&v74, &g188, 25, 15);
            l.v796 = (l.v87 as i64);
            l.v797 = 0_i64;
            // *(int64_t *)v797 = 1;
            // *(int64_t *)(v797 + 8) = 1;
            // *(int64_t *)(v797 + 16) = v82;
            l.v798 = 0_i64;
            // *(int64_t *)v798 = 1;
            // *(int64_t *)(v798 + 8) = 1;
            // *(int64_t *)(v798 + 16) = v82;
            l.v73 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v71 = (0_i64 as i16);
            l.v67 = (l.v796 as i128);
            // function_de7dd3(v1, &v67);
            // function_de8343(v789);
            // function_3f795d(v74, v796);
            // function_13144b0(&v75, v1, (int64_t *)&g189, 31);
            // function_13120b0(&v75, v1);
            // function_130e130(v2, (int64_t)v85, (int64_t)&g189, 31);
            l.v799 = 0_i64;
            l.v777 = 0_i64;
            // function_dd3c6f((int64_t *)&v67, &g141, 22, 31);
            l.v800 = 0_i64;
            // function_dd3c6f(v789, &g142, 23, 31);
            // *(int64_t *)(v799 + 16) = v797;
            // __asm_movups_92(*(int128_t *)v799, __asm_movups(v67));
            // *(int64_t *)(v799 + 40) = (int64_t)v72;
            l.v801 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)(v799 + 24), v801);
            l.v776 = 2_i64;
            // function_1315470(v800, (int64_t)&g142);
            l.v802 = 0_i64;
            l.v3 = 5475447888602963662_i64;
            return Some(if (0_i64 != 1_i64) { 299 } else { 305 });
        }
        299 => {
            l.v803 = (0_i64 as u64);
            l.v804 = (l.v2.wrapping_add(72_i64));
            l.v805 = 0_i64;
            l.v806 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v803 as i64).wrapping_rem(_d) } });
            l.v807 = (0_i64 as u64);
            l.v58 = 0_i64;
            l.v48 = l.v806;
            l.v64 = (l.v807 as i64);
            l.v32 = 1_i64;
            l.v38 = l.a6;
            l.v25 = l.v800;
            l.v29 = l.v777;
            return Some(if ((l.v807 as i64) > l.v806) { 300 } else { 302 });
        }
        300 => {
            l.v778 = 0_i64;
            l.v808 = 0_i64;
            l.v779 = (l.v808.wrapping_add(1864_i64));
            // function_cf304b(v779, v807);
            l.v809 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v779, v809);
            l.v780 = 0_i64;
            // *(int64_t *)v780 = 0;
            l.v810 = (l.v808.wrapping_add(2104_i64));
            l.v811 = (l.v808.wrapping_add(2112_i64));
            // function_cea3ff(*v810, *v811);
            // *v810 = v780;
            // *v811 = (int64_t)&g301;
            l.v773 = l.v804;
            l.v781 = ((l.v809 as i64) as i128);
            l.v775 = 0_i64;
            l.v774 = l.v806;
            return Some(533);
        }
        301 => {
            return Some(304);
        }
        302 => {
            return Some(281);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(307);
        }
        305 => {
            l.v773 = (l.v2.wrapping_add(72_i64));
            l.v781 = ((l.v801 as i64) as i128);
            l.v778 = 0_i64;
            l.v775 = l.v802;
            l.v774 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v802.wrapping_rem(_d) } });
            l.v779 = l.v800;
            l.v780 = l.v777;
            return Some(533);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(313);
        }
        311 => {
            return Some(281);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            // function_de849a(v387, v388);
            l.v389 = l.v381;
            l.v390 = l.v382;
            l.v391 = ((l.v383 as i64) as i128);
            l.v392 = l.v384;
            l.v393 = l.v385;
            l.v394 = l.v386;
            l.v395 = l.v387;
            return Some(276);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v425 = l.v42;
            l.v426 = l.v51;
            l.v427 = ((l.v101 as i64) as i128);
            l.v428 = l.v5;
            l.v429 = (l.v4.wrapping_add(128_i64));
            l.v430 = l.v429;
            l.v431 = 0_i64;
            // *v428 = 8;
            l.v432 = 0_i64;
            l.v433 = 0_i64;
            l.v434 = (l.v4.wrapping_add(416_i64));
            // *(int64_t *)v434 = v426 == -1 ? 0 : v426;
            l.v435 = (l.v4.wrapping_add(96_i64));
            // *v435 = v432;
            // *(int64_t *)(v4 + 424) = v432;
            l.v436 = (l.v4.wrapping_add(48_i64));
            l.v437 = l.v436;
            // *v437 = v433;
            // *(int64_t *)(v4 + 432) = v433;
            l.v438 = (l.v4.wrapping_add(3616_i64));
            l.v439 = (l.v4.wrapping_add(8960_i64));
            l.v440 = 0_i64;
            // function_ddcdc9((int64_t *)v438, v440, v61, v432);
            l.v441 = (l.v4.wrapping_add(152_i64));
            // *v441 = *(char *)(v431 + 48);
            l.v442 = (0_i64 as i8);
            l.v443 = (l.v4.wrapping_add(272_i64));
            // *v443 = v442;
            l.v444 = (l.v4.wrapping_add(120_i64));
            // *v444 = (char)(v442 == 0);
            l.v445 = (l.v4.wrapping_add(144_i64));
            l.v446 = l.v445;
            // *v446 = *(char *)(v431 + 50);
            // *(char *)(v4 + 399) = -2;
            // function_1315470(v438, v440);
            l.v447 = 0_i64;
            l.v448 = (l.v4.wrapping_add(8_i64));
            // *v448 = -0x39d7d35f2e167b72;
            l.v3 = -4808756222102081503_i64;
            // *v428 = 1;
            l.v449 = (l.v4.wrapping_add(40_i64));
            l.v450 = 0_i64;
            l.v451 = (0_i64 as i32);
            l.v452 = (l.v4.wrapping_add(184_i64));
            // *(int32_t *)v452 = v451;
            return Some(if ((l.v451 as i64) != 1_i64) { 317 } else { 323 });
        }
        317 => {
            // *v428 = 14;
            l.v457 = (0_i64 as u64);
            l.v458 = 0_i64;
            l.v459 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v457 as i64).wrapping_rem(_d) } });
            l.v460 = (0_i64 as u64);
            l.v461 = ((l.v427 as i64) as i128);
            l.v59 = 0_i64;
            l.v65 = (l.v460 as i64);
            l.v33 = 1_i64;
            l.v39 = l.v425;
            l.v12 = l.v459;
            l.v17 = -4808756222102081503_i64;
            l.v26 = l.v450;
            l.v30 = -4168032385903262578_i64;
            return Some(if ((l.v460 as i64) > l.v459) { 318 } else { 320 });
        }
        318 => {
            l.v462 = 0_i64;
            l.v463 = 0_i64;
            l.v464 = (l.v463.wrapping_add(1864_i64));
            // function_cf304b(v464, v460);
            // *(int64_t *)(v463 + 1880) = *(int64_t *)(v4 + 392);
            l.v465 = 0_i64;
            // *(int128_t *)v464 = (int128_t)v465;
            // *v428 = 1;
            l.v466 = 0_i64;
            // *(char *)v466 = 0;
            l.v467 = (l.v463.wrapping_add(2104_i64));
            l.v468 = (l.v463.wrapping_add(2112_i64));
            // function_cea3ff(*v467, *v468);
            // *v467 = v466;
            // *v468 = (int64_t)&g303;
            l.v456 = l.v462;
            l.v455 = 0_i64;
            l.v453 = l.v459;
            l.v454 = l.v466;
            return Some(407);
        }
        319 => {
            return Some(322);
        }
        _ => None,
    }
}

// split-helper 9/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part8(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(326);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(325);
        }
        323 => {
            l.v456 = 0_i64;
            l.v455 = l.v447;
            l.v453 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v447.wrapping_rem(_d) } });
            l.v454 = -4168032385903262578_i64;
            return Some(407);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            panic!("index out of bounds");
            l.v315 = ((l.v461 as i64) as i128);
            l.v316 = l.v59;
            l.v317 = l.v65;
            l.v318 = l.v33;
            l.v319 = l.v39;
            l.v320 = l.v17;
            l.v321 = l.v26;
            l.v322 = l.v30;
            return Some(372);
        }
        327 => {
            return Some(328);
        }
        328 => {
            // function_13147d0(a2, v53);
            l.v624 = (0_i64 as u64);
            l.v59 = l.v90;
            l.v65 = (l.v624 as i64);
            l.v33 = 1_i64;
            l.v39 = l.a6;
            l.v12 = l.v13;
            l.v17 = -4697853142986897870_i64;
            l.v26 = l.a2;
            l.v30 = l.v91;
            return Some(if ((l.v624 as i64) > l.v13) { 329 } else { 369 });
        }
        329 => {
            l.v658 = ((l.v657 as i64) as i128);
            l.v660 = 0_i64;
            l.v662 = 0_i64;
            l.v663 = (l.v660.wrapping_add(l.v662));
            l.v664 = 0_i64;
            l.v665 = 0_i64;
            // *(int64_t *)(v663 + 2104) = 0;
            l.v666 = l.v665;
            l.v667 = l.v664;
            return Some(if (l.v664 == 0_i64) { 330 } else { 331 });
        }
        330 => {
            l.v668 = 0_i64;
            l.v666 = 0_i64;
            l.v667 = l.v668;
            return Some(331);
        }
        331 => {
            l.v669 = l.v666;
            // function_130e130(a2, v670, v669, v660);
            l.v671 = ((l.v73 as i64) as i128);
            l.v673 = (((l.v671 as i64) ^ -4697853142986897870_i64) | (l.v672 ^ -6595679214701990529_i64));
            return Some(if (l.v673 != 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(458);
        }
        333 => {
            return Some(368);
        }
        334 => {
            l.v674 = l.v667;
            l.v675 = 0_i64;
            l.v676 = (l.v675.wrapping_add(72_i64));
            l.v677 = (0_i64 as i8);
            return Some(if ((l.v677 as i64) == 0_i64) { 335 } else { 336 });
        }
        335 => {
            // *v676 = 1;
            l.v73 = (-9223372036854775794_i64 as i128);
            // function_dd3c3b(v97, (int64_t *)&v73, v669);
            return Some(336);
        }
        336 => {
            l.v678 = (l.v675.wrapping_add(48_i64));
            l.v679 = 0_i64;
            return Some(if (l.v679 != -1_i64) { 337 } else { 338 });
        }
        337 => {
            l.v680 = (l.v675.wrapping_add(64_i64));
            l.v681 = ((l.v658 as i64) as i128);
            return Some(339);
        }
        338 => {
            // function_deb9fc((int64_t *)&v73, a7);
            l.v682 = ((l.v72 as i64) as i128);
            l.v683 = (l.v675.wrapping_add(64_i64));
            // *v683 = (int64_t)v682;
            l.v684 = (0_i64 as i128);
            l.v685 = 0_i64;
            // *(int128_t *)v678 = (int128_t)v685;
            l.v680 = l.v683;
            l.v681 = ((l.v684 as i64) as i128);
            return Some(339);
        }
        339 => {
            l.v686 = ((l.v681 as i64) as i128);
            l.v687 = l.v680;
            l.v688 = 0_i64;
            l.v689 = 0_i64;
            // function_debd8b((int64_t *)&v80, v688, v689);
            l.v690 = 0_i64;
            l.v691 = ((l.v686 as i64) as i128);
            return Some(if (l.v690 != 9_i64) { 340 } else { 341 });
        }
        340 => {
            l.v692 = (l.v675.wrapping_add(24_i64));
            l.v73 = (-2_i64 as i128);
            // function_de96c5(&v67, (int64_t *)&v73, 9, v660);
            // function_de97af(v692);
            l.v693 = ((l.v67 as i64) as i128);
            l.v694 = (0_i64 as i128);
            l.v695 = 0_i64;
            // *(int128_t *)v692 = (int128_t)v695;
            l.v691 = ((l.v694 as i64) as i128);
            return Some(341);
        }
        341 => {
            l.v696 = ((l.v691 as i64) as i128);
            l.v633 = (l.v4.wrapping_add(320_i64));
            l.v634 = (l.v4.wrapping_sub(8_i64));
            // *v634 = 9;
            // function_de97f5(v633, 9);
            l.v697 = (l.v4.wrapping_add(6208_i64));
            l.v635 = (l.v4.wrapping_add(3616_i64));
            l.v636 = (l.v4.wrapping_add(1504_i64));
            l.v698 = 0_i64;
            l.v699 = 0_i64;
            l.v637 = (l.v4.wrapping_add(96_i64));
            l.v638 = (l.v4.wrapping_add(32_i64));
            l.v639 = l.v636;
            l.v700 = 0_i64;
            l.v701 = l.v98;
            l.v702 = 0_i64;
            l.v703 = l.v702;
            l.v704 = l.v701;
            l.v705 = l.v700;
            // function_de9818(v697, v704, v635, v703 + (int64_t)&g349);
            l.v706 = 0_i64;
            return Some(if (l.v706 != -2_i64) { 342 } else { 343 });
        }
        342 => {
            // function_deb7b3(v636, v697);
            l.v709 = 0_i64;
            l.v710 = 0_i64;
            l.v711 = 0_i64;
            l.v712 = 0_i64;
            // function_de9fe0(v712);
            // *v634 = 80;
            l.v713 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)v712, v639, 80);
            l.v707 = l.v713;
            l.v708 = l.v697;
            return Some(344);
        }
        343 => {
            // *v699 = -2;
            l.v707 = l.v704;
            l.v708 = l.v636;
            return Some(344);
        }
        344 => {
            l.v714 = l.v708;
            l.v715 = l.v707;
            // function_dea01f(v633, v714);
            l.v716 = (l.v703.wrapping_add(72_i64));
            l.v700 = (l.v705.wrapping_add(1_i64));
            l.v701 = l.v715;
            l.v702 = l.v716;
            return Some(345);
        }
        345 => {
            return Some(if (l.v716 != 648_i64) { 346 } else { 350 });
        }
        346 => {
            l.v703 = l.v702;
            l.v704 = l.v701;
            l.v705 = l.v700;
            // function_de9818(v697, v704, v635, v703 + (int64_t)&g349);
            l.v706 = 0_i64;
            return Some(if (l.v706 != -2_i64) { 347 } else { 348 });
        }
        347 => {
            // function_deb7b3(v636, v697);
            l.v709 = 0_i64;
            l.v710 = 0_i64;
            l.v711 = 0_i64;
            l.v712 = 0_i64;
            // function_de9fe0(v712);
            // *v634 = 80;
            l.v713 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)v712, v639, 80);
            l.v707 = l.v713;
            l.v708 = l.v697;
            return Some(349);
        }
        348 => {
            // *v699 = -2;
            l.v707 = l.v704;
            l.v708 = l.v636;
            return Some(349);
        }
        349 => {
            l.v714 = l.v708;
            l.v715 = l.v707;
            // function_dea01f(v633, v714);
            l.v716 = (l.v703.wrapping_add(72_i64));
            l.v700 = (l.v705.wrapping_add(1_i64));
            l.v701 = l.v715;
            l.v702 = l.v716;
            return Some(345);
        }
        350 => {
            // *v634 = 15;
            l.v640 = (l.v4.wrapping_add(40_i64));
            l.v717 = 0_i64;
            l.v641 = (l.v4.wrapping_add(752_i64));
            // function_13144b0(v641, v717, &g78, 15);
            // function_13120b0(v641, v717);
            // *(char *)(v4 + 812) = 1;
            l.v718 = (0_i64 as u32);
            l.v642 = (l.v4.wrapping_add(784_i64));
            l.v643 = 0_i64;
            // function_130e130(v643, (int64_t)v718, (int64_t)&g78, 15);
            l.v644 = (l.v4.wrapping_add(8960_i64));
            l.v719 = 0_i64;
            // function_de770d(v643, v719, (int64_t)((int32_t)&g78 ^ (int32_t)&g78));
            // *v634 = 32;
            l.v645 = l.v636;
            // function_13144b0(v645, v643, (int64_t *)".customization-screen__blue-blur.customization-screen__stat-text.store-currency-background-image...
            // function_1310d10(v645);
            // *v634 = 39;
            l.v646 = (l.v4.wrapping_add(648_i64));
            // function_13144b0(v646, v643, &g243, 39);
            // function_13120b0(v646, v643);
            // *(char *)(v4 + 708) = 1;
            l.v720 = (0_i64 as u32);
            l.v647 = (l.v4.wrapping_add(680_i64));
            l.v648 = 0_i64;
            // function_130e130(v648, (int64_t)v720, (int64_t)&g243, 39);
            l.v721 = (l.v4.wrapping_add(352_i64));
            // *v721 = 0x101010101010101;
            l.v722 = (l.v4.wrapping_add(360_i64));
            // *v722 = 0x1010101;
            l.v649 = (l.v4.wrapping_add(4160_i64));
            // function_ddcdc9((int64_t *)v649, v719, (int64_t)&g243, 39);
            l.v723 = (l.v4.wrapping_add(144_i64));
            l.v724 = 0_i64;
            l.v725 = l.v724;
            l.v726 = 0_i64;
            l.v727 = (l.v726.wrapping_add(1_i64));
            // *v725 = v727;
            l.v43 = l.v724;
            l.v57 = 39_i64;
            l.v35 = 1_i64;
            l.v36 = l.a6;
            l.v10 = l.v635;
            l.v14 = l.v636;
            l.v22 = l.v648;
            return Some(if (l.v727 == 0_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(244);
        }
        352 => {
            return Some(367);
        }
        353 => {
            l.v728 = 0_i64;
            l.v729 = l.v728;
            l.v730 = 0_i64;
            l.v731 = (l.v730.wrapping_add(1_i64));
            // *v729 = v731;
            l.v43 = l.v724;
            l.v57 = 39_i64;
            l.v35 = 1_i64;
            l.v36 = l.a6;
            l.v10 = l.v635;
            l.v14 = l.v636;
            l.v22 = l.v648;
            return Some(if (l.v731 == 0_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(244);
        }
        355 => {
            return Some(366);
        }
        356 => {
            l.v732 = (l.v4.wrapping_add(448_i64));
            // *(int64_t *)v732 = -1;
            // *v634 = 1;
            // function_cd54fd(v4 + 0x15c8, 1, 0, 39);
            l.v650 = (l.v4.wrapping_add(520_i64));
            l.v733 = (l.v4.wrapping_add(543_i64));
            // *v733 = -2;
            l.v734 = (l.v4.wrapping_add(5624_i64));
            // __asm_rep_movsb_memcpy((char *)v734, (char *)v649, 544);
            l.v651 = 0_i64;
            l.v736 = (l.v734.wrapping_add(l.v651));
            // *(int64_t *)(v4 + 0x1818) = v728;
            l.v652 = (l.v4.wrapping_add(4704_i64));
            l.v653 = l.v652;
            // *v653 = 0;
            l.v654 = (l.v4.wrapping_add(4712_i64));
            // *v654 = 8;
            l.v655 = (l.v4.wrapping_add(4720_i64));
            // *v655 = 0;
            l.v656 = (l.v4.wrapping_add(4728_i64));
            // *v656 = -1;
            // *(int64_t *)(v4 + 0x12c8) = -1;
            // *(int32_t *)(v4 + 0x1328) = 0;
            // *(int32_t *)(v4 + 0x1330) = 0;
            // *(int32_t *)(v4 + 0x1338) = 0;
            // *(int32_t *)(v4 + 0x1358) = 0;
            // *(char *)(v4 + 0x1360) = 2;
            // *(int64_t *)(v4 + 0x1368) = 1;
            // *(int64_t *)(v4 + 0x1370) = -1;
            // *(char *)(v4 + 0x1380) = 2;
            // *(int64_t *)(v4 + 0x1388) = 1;
            // *(int64_t *)(v4 + 0x1390) = -1;
            // *(char *)(v4 + 0x13a0) = 2;
            // *(int64_t *)(v4 + 0x13a8) = 1;
            // *(int64_t *)(v4 + 0x13b0) = -1;
            // *(char *)(v4 + 0x13c0) = 2;
            // *(int64_t *)(v4 + 0x13c8) = 1;
            // *(int64_t *)(v4 + 0x13d0) = -1;
            // *(char *)(v4 + 0x13e0) = 2;
            // *(int64_t *)(v4 + 0x13e8) = 1;
            // *(int64_t *)(v4 + 0x13f0) = -1;
            // *(char *)(v4 + 0x1400) = 2;
            // *(int64_t *)(v4 + 0x1408) = 1;
            // *(int64_t *)(v4 + 0x1410) = -1;
            // *(char *)(v4 + 0x1420) = 2;
            // *(int64_t *)(v4 + 0x1428) = 1;
            // *(int64_t *)(v4 + 0x1430) = -1;
            // *(char *)(v4 + 0x1440) = 2;
            // *(int64_t *)(v4 + 0x1448) = 1;
            // *(int64_t *)(v4 + 0x1450) = -1;
            // *(char *)(v4 + 0x1460) = 2;
            // *(int64_t *)(v4 + 0x1468) = 1;
            // *(int64_t *)(v4 + 0x1470) = -1;
            // *(char *)(v4 + 0x1480) = 2;
            // *(int64_t *)(v4 + 0x1488) = 1;
            // *(int64_t *)(v4 + 0x1490) = -1;
            // *(char *)(v4 + 0x14a0) = 2;
            // *(int64_t *)(v4 + 0x14a8) = 1;
            // *(int64_t *)(v4 + 0x14b0) = -1;
            // *(char *)(v4 + 0x14c0) = 2;
            // *(int64_t *)(v4 + 0x14c8) = 1;
            // *(int64_t *)(v4 + 0x14d0) = -1;
            // *(char *)(v4 + 0x14e0) = 2;
            // *(int64_t *)(v4 + 0x14e8) = 1;
            // *(int64_t *)(v4 + 0x14f0) = -1;
            // *(char *)(v4 + 0x1500) = 2;
            // *(int64_t *)(v4 + 0x1508) = 1;
            // *(int64_t *)(v4 + 0x1510) = -1;
            // *(char *)(v4 + 0x1520) = 2;
            // *(int64_t *)(v4 + 0x1528) = 0;
            // *(int64_t *)(v4 + 0x1530) = 2;
            // *(char *)(v4 + 0x1540) = 2;
            l.v737 = (0_i64 as i128);
            l.v738 = 0_i64;
            // *(int128_t *)(v4 + 0x1548) = (int128_t)v738;
            // *(char *)(v4 + 0x1560) = 2;
            // *(int64_t *)(v4 + 0x1568) = 1;
            // *(int64_t *)(v4 + 0x1570) = -1;
            l.v739 = (0_i64 as i128);
            l.v740 = (0_i64 as i128);
            // __asm_movups_92(v740, v739);
            // *(int64_t *)(v4 + 0x1590) = 0;
            // *(int64_t *)(v4 + 0x15a0) = 0;
            // *(int32_t *)(v4 + 0x15a8) = 0x3f800000;
            l.v741 = (0_i64 as i32);
            // *(int32_t *)(v4 + 0x15b4) = v741;
            l.v742 = 0_i64;
            // *(int64_t *)(v4 + 0x15ac) = v742;
            // *(int32_t *)(v4 + 0x15b8) = 0;
            // *(int16_t *)(v4 + 0x15bc) = 257;
            // *(int32_t *)(v4 + 0x15be) = 0;
            // *(char *)(v4 + 0x15c2) = 0;
            l.v743 = 0_i64;
            // *(int64_t *)(v4 + 0x1820) = v743;
            l.v744 = (0_i64 as i128);
            l.v745 = (0_i64 as i128);
            l.v746 = (0_i64 as i128);
            // __asm_movupd_105(v746, v745);
            l.v747 = 0_i64;
            // *(int64_t *)(v4 + 0x15f0) = v747;
            // *(int64_t *)(v4 + 0x1828) = 0;
            // function_1315470(v736, v736);
            l.v748 = (0_i64 as u32);
            l.v630 = (l.v748 as i64);
            l.v749 = (0_i64 as i8);
            l.v750 = 0_i64;
            l.v631 = (l.v4.wrapping_add(8_i64));
            // *v631 = 0x3a709d136d6d6701;
            l.v3 = 8247134988376243369_i64;
            // *v634 = 14;
            l.v751 = (0_i64 as i32);
            l.v632 = (l.v4.wrapping_add(168_i64));
            // *(int32_t *)v632 = v751;
            return Some(if ((l.v751 as i64) != 1_i64) { 357 } else { 363 });
        }
        357 => {
            // *v634 = 14;
            l.v752 = (0_i64 as u64);
            l.v753 = (l.v648.wrapping_add(72_i64));
            l.v754 = 0_i64;
            l.v755 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v752 as i64).wrapping_rem(_d) } });
            l.v756 = (0_i64 as u64);
            l.v316 = l.v750;
            l.v317 = (l.v756 as i64);
            l.v318 = 1_i64;
            l.v319 = l.a6;
            l.v320 = 1_i64;
            l.v321 = l.v648;
            l.v322 = l.v755;
            return Some(if ((l.v756 as i64) > l.v755) { 358 } else { 360 });
        }
        358 => {
            l.v757 = 0_i64;
            l.v758 = 0_i64;
            l.v759 = (l.v757.wrapping_add(l.v758));
            l.v760 = (l.v759.wrapping_add(1864_i64));
            // function_cf304b(v760, v756);
            l.v761 = 0_i64;
            // *(int64_t *)(v759 + 1880) = v761;
            l.v762 = (0_i64 as i128);
            l.v763 = (0_i64 as i128);
            l.v764 = (0_i64 as i128);
            // __asm_movupd_105(v764, v763);
            // *v634 = 8;
            l.v765 = 0_i64;
            // *(char *)v765 = -1;
            // *(char *)(v765 + 544) = -1;
            l.v766 = (l.v759.wrapping_add(2104_i64));
            l.v767 = 0_i64;
            l.v768 = (l.v759.wrapping_add(2112_i64));
            l.v769 = 0_i64;
            // function_cea3ff(v767, v769);
            // *v766 = v765;
            // *v768 = (int64_t)&g313;
            l.v625 = l.v753;
            l.v629 = l.v758;
            l.v626 = 0_i64;
            l.v627 = l.v760;
            l.v628 = l.v755;
            return Some(576);
        }
        359 => {
            return Some(362);
        }
        _ => None,
    }
}

// split-helper 10/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part9(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(372);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(365);
        }
        363 => {
            l.v625 = (l.v648.wrapping_add(72_i64));
            l.v629 = l.v750;
            l.v626 = l.v630;
            l.v627 = 1_i64;
            l.v628 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v630.wrapping_rem(_d) } });
            return Some(576);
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
            return Some(368);
        }
        368 => {
            return Some(371);
        }
        369 => {
            return Some(326);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            panic!("index out of bounds");
            l.v376 = ((l.v315 as i64) as i128);
            l.v60 = l.v316;
            l.v66 = l.v317;
            l.v34 = l.v318;
            l.v40 = l.v319;
            l.v18 = l.v320;
            l.v27 = l.v321;
            l.v31 = l.v322;
            return Some(439);
        }
        373 => {
            return Some(374);
        }
        374 => {
            // function_13130d0(v469);
            l.v470 = 0_i64;
            l.v472 = (0_i64 as u64);
            l.v473 = (0_i64 as u64);
            l.v271 = l.v469;
            l.v270 = (l.v472 as i64);
            l.v269 = (l.v473 as i64);
            l.v272 = l.v474;
            l.v273 = l.v475;
            l.v274 = l.v476;
            return Some(if ((l.v472 as i64) > (l.v473 as i64)) { 375 } else { 379 });
        }
        375 => {
            l.v477 = 0_i64;
            l.v478 = 0_i64;
            l.v479 = 0_i64;
            l.v480 = 0_i64;
            l.v481 = 0_i64;
            // function_cea3ff(*v479, v481);
            // *v479 = *(int64_t *)(v4 + 72);
            // *v480 = *(int64_t *)(v4 + 168);
            return Some(if (0_i64 != 0_i64) { 376 } else { 377 });
        }
        376 => {
            // function_cf304b(v4 + 624, v481);
            return Some(377);
        }
        377 => {
            // function_d1ebee(*(int64_t *)(v4 + 592));
            // function_d1ebf8(*(int64_t *)(v4 + 224));
            // function_cd7806(v4 + 320);
            // function_cd7806(v4 + 376);
            // function_cd7806(v4 + 416);
            l._ret = 0_i64;
            return None;
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(174);
        }
        380 => {
            return Some(381);
        }
        381 => {
            l.v482 = ((l.v100 as i64) as i128);
            l.v74 = 0_i64;
            l.v483 = 0_i64;
            // function_cd549c((char *)v483, (int64_t *)v83, &v74, v56);
            l.v484 = 0_i64;
            l.v485 = 0_i64;
            l.v486 = (l.v4.wrapping_add(648_i64));
            l.v487 = (l.v4.wrapping_sub(8_i64));
            // *v487 = 2;
            // function_a376e0(v486, v484, v485, 0, 2);
            // function_3f795d((int64_t)v67, v1);
            // function_3f795d(*(int64_t *)v483, v484);
            l.v488 = 0_i64;
            l.v489 = (l.v488.wrapping_add(72_i64));
            l.v490 = l.v489;
            l.v491 = 0_i64;
            l.v492 = -1_i64;
            return Some(if (l.v491 == -1_i64) { 382 } else { 384 });
        }
        382 => {
            return Some(242);
        }
        383 => {
            return Some(404);
        }
        384 => {
            return Some(if (l.v491 != -2_i64) { 385 } else { 401 });
        }
        385 => {
            l.v493 = (l.v4.wrapping_add(32_i64));
            // *v493 = v89;
            // *v487 = 8;
            l.v494 = 0_i64;
            l.v495 = 0_i64;
            l.v496 = 0_i64;
            l.v497 = l.v496;
            l.v498 = l.v494;
            l.v499 = l.v497;
            return Some(386);
        }
        386 => {
            return Some(if (l.v499 != 0_i64) { 387 } else { 391 });
        }
        387 => {
            l.v500 = l.v498;
            l.v501 = 0_i64;
            l.v497 = (l.v499.wrapping_sub(16_i64));
            l.v498 = (l.v500.wrapping_add(16_i64));
            l.v492 = 0_i64;
            return Some(if (l.v501 == 0_i64) { 388 } else { 390 });
        }
        388 => {
            return Some(242);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v499 = l.v497;
            return Some(386);
        }
        391 => {
            return Some(if (l.v502 == 0_i64) { 392 } else { 394 });
        }
        392 => {
            return Some(246);
        }
        393 => {
            return Some(400);
        }
        394 => {
            l.v503 = 0_i64;
            l.v504 = (0_i64 as i128);
            l.v505 = (0_i64 as i128);
            // __asm_ucomisd(v504, v505);
            // unsigned char v506 = *(char *)(v502 + 64);
            // unsigned char v507 = v506 % 2;
            l.v508 = ((l.v504 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 395 } else { 396 });
        }
        395 => {
            l.v509 = (0_i64 as i128);
            l.v508 = (0_i64 as i128);
            return Some(396);
        }
        396 => {
            l.v510 = ((l.v508 as i64) as i128);
            l.v511 = 0_i64;
            l.v512 = 0_i64;
            l.v513 = (l.v4.wrapping_add(520_i64));
            // *(int64_t *)v513 = v512;
            l.v514 = 0_i64;
            // *(int64_t *)(v4 + 528) = v514;
            l.v515 = 0_i64;
            l.v516 = (0_i64 as i128);
            // __asm_ucomisd(v516, v505);
            l.v517 = (0_i64 as i128);
            l.v518 = (0_i64 as i8);
            l.v519 = 0_i64;
            // *(int64_t *)(v4 + 72) = v519;
            l.v520 = ((l.v516 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 397 } else { 398 });
        }
        397 => {
            l.v520 = (0_i64 as i128);
            return Some(398);
        }
        398 => {
            return Some(248);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part10(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(403);
        }
        401 => {
            // function_d1f577(v489);
            // *v490 = -1;
            // *(char *)(v488 + 240) = 1;
            // *v487 = -1;
            l.v492 = -1_i64;
            return Some(242);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            // function_cd54fd((int64_t)&v67, (int64_t)&g288, 9, v55);
            l.v100 = ((l.v99 as i64) as i128);
            l.v56 = l.v55;
            l.v83 = 0_i64;
            return Some(381);
        }
        406 => {
            return Some(407);
        }
        407 => {
            l.v521 = l.v453;
            l.v522 = l.v455;
            l.v523 = (l.v4.wrapping_add(88_i64));
            l.v524 = 0_i64;
            l.v525 = 0_i64;
            // function_13147d0(v525, v522);
            l.v526 = 0_i64;
            l.v527 = (0_i64 as u64);
            l.v461 = ((l.v427 as i64) as i128);
            l.v59 = l.v456;
            l.v65 = (l.v527 as i64);
            l.v33 = 1_i64;
            l.v39 = l.v425;
            l.v12 = l.v521;
            l.v17 = -4808756222102081503_i64;
            l.v26 = l.v525;
            l.v30 = l.v454;
            return Some(if ((l.v527 as i64) > l.v521) { 408 } else { 436 });
        }
        408 => {
            l.v549 = 0_i64;
            l.v532 = (l.v4.wrapping_add(312_i64));
            // *v532 = v521;
            l.v550 = 0_i64;
            l.v551 = (l.v549.wrapping_add(l.v550));
            l.v552 = (l.v551.wrapping_add(2104_i64));
            l.v553 = 0_i64;
            l.v533 = (l.v4.wrapping_add(256_i64));
            // *v533 = v550;
            // *v552 = 0;
            l.v554 = l.v553;
            l.v555 = 0_i64;
            return Some(if (l.v553 == 0_i64) { 409 } else { 410 });
        }
        409 => {
            // *v428 = 1;
            l.v554 = 0_i64;
            l.v555 = 0_i64;
            return Some(410);
        }
        410 => {
            l.v556 = l.v555;
            l.v557 = l.v554;
            l.v558 = 0_i64;
            // function_130e130(v558, v522, v549, v550);
            l.v559 = (l.v4.wrapping_add(1504_i64));
            l.v534 = (l.v4.wrapping_add(216_i64));
            // *v534 = v557;
            l.v560 = (l.v4.wrapping_add(1512_i64));
            l.v561 = l.v559;
            l.v562 = 0_i64;
            l.v563 = l.v524;
            l.v564 = l.v425;
            l.v565 = l.v556;
            l.v566 = l.v562;
            l.v567 = l.v558;
            return Some(if (l.v562 != 0_i64) { 411 } else { 413 });
        }
        411 => {
            return Some(483);
        }
        412 => {
            return Some(435);
        }
        413 => {
            return Some(if (0_i64 == 0_i64) { 414 } else { 417 });
        }
        414 => {
            // *v568 = 1;
            l.v569 = 0_i64;
            l.v570 = (0_i64 as i8);
            return Some(if ((l.v570 as i64) != -1_i64) { 415 } else { 416 });
        }
        415 => {
            // *v561 = -0x7fffffffffffffec;
            // function_dd3c3b(v524, v561, v549);
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            // *v428 = 15;
            l.v571 = 0_i64;
            l.v572 = (l.v4.wrapping_add(752_i64));
            // function_13144b0(v572, v571, &g78, 15);
            // function_13120b0(v572, v571);
            // *(char *)(v4 + 812) = 1;
            l.v573 = (0_i64 as u32);
            l.v574 = (l.v4.wrapping_add(784_i64));
            l.v575 = 0_i64;
            // function_130e130(v575, (int64_t)v573, (int64_t)&g78, 15);
            l.v576 = 0_i64;
            // function_de770d(v575, v576, (int64_t)((int32_t)&g78 ^ (int32_t)&g78));
            // *v428 = 26;
            // function_13144b0(v561, v575, &g208, 26);
            // function_1310d10(v561);
            // *v428 = 33;
            l.v577 = (l.v4.wrapping_add(648_i64));
            // function_13144b0(v577, v575, &g209, 33);
            // function_13120b0(v577, v575);
            l.v535 = (l.v4.wrapping_add(708_i64));
            // *v535 = 1;
            l.v536 = (l.v4.wrapping_add(704_i64));
            l.v537 = (l.v4.wrapping_add(680_i64));
            l.v578 = 0_i64;
            // function_130e130(v578, (int64_t)*v536, (int64_t)&g209, 33);
            l.v579 = (l.v4.wrapping_add(320_i64));
            l.v580 = l.v579;
            // *v580 = 0x101010101010101;
            l.v581 = (l.v4.wrapping_add(328_i64));
            // *v581 = 0x1010101;
            l.v582 = 0_i64;
            l.v583 = 0_i64;
            l.v538 = (l.v4.wrapping_add(224_i64));
            l.v584 = l.v538;
            // *v584 = (int32_t)v583;
            l.v585 = 0_i64;
            l.v539 = (l.v4.wrapping_add(72_i64));
            l.v586 = l.v539;
            // *v586 = (int32_t)v585;
            l.v587 = (l.v4.wrapping_add(356_i64));
            // *v587 = 0;
            l.v588 = (l.v4.wrapping_add(352_i64));
            // *v588 = 0;
            l.v589 = (l.v4.wrapping_add(4160_i64));
            l.v540 = l.v589;
            // function_ddcdc9(v540, v576, (int64_t)&g209, 33);
            l.v590 = (l.v4.wrapping_add(192_i64));
            l.v591 = 0_i64;
            l.v592 = l.v591;
            l.v593 = 0_i64;
            // *v592 = v593;
            l.v594 = ((l.v427 as i64) as i128);
            l.v43 = l.v591;
            l.v57 = 33_i64;
            l.v35 = 1_i64;
            l.v36 = l.v425;
            l.v10 = l.v556;
            l.v14 = l.v562;
            l.v22 = l.v576;
            return Some(if (l.v593 == 0_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(244);
        }
        419 => {
            return Some(434);
        }
        420 => {
            l.v595 = (l.v4.wrapping_add(32_i64));
            // *v595 = v578;
            l.v596 = (l.v4.wrapping_add(168_i64));
            // *v596 = v575;
            l.v597 = (l.v4.wrapping_add(304_i64));
            // *v597 = v556;
            l.v598 = 0_i64;
            l.v599 = l.v598;
            l.v600 = 0_i64;
            // *v599 = v600;
            l.v594 = ((l.v427 as i64) as i128);
            l.v43 = l.v591;
            l.v57 = 33_i64;
            l.v35 = 1_i64;
            l.v36 = l.v425;
            l.v10 = l.v556;
            l.v14 = l.v562;
            l.v22 = l.v576;
            return Some(if (l.v600 == 0_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(244);
        }
        422 => {
            return Some(433);
        }
        423 => {
            l.v601 = (l.v4.wrapping_add(448_i64));
            l.v602 = l.v601;
            // *v602 = -1;
            l.v603 = (l.v4.wrapping_add(5576_i64));
            // *v428 = 1;
            // function_cd54fd(v603, 1, 0, 33);
            l.v541 = (l.v4.wrapping_add(520_i64));
            l.v604 = (l.v4.wrapping_add(543_i64));
            // *v604 = -2;
            l.v605 = (l.v4.wrapping_add(5624_i64));
            // __asm_rep_movsb_memcpy((char *)v605, (char *)v589, 544);
            l.v542 = 0_i64;
            l.v606 = (l.v605.wrapping_add(l.v542));
            // *(int64_t *)(v4 + 0x1818) = v598;
            l.v543 = (l.v4.wrapping_add(4704_i64));
            l.v607 = l.v543;
            // *v607 = 0;
            l.v608 = (l.v4.wrapping_add(4712_i64));
            // *v608 = 8;
            l.v609 = (l.v4.wrapping_add(4720_i64));
            // *v609 = 0;
            // *(int64_t *)(v4 + 0x1278) = -1;
            // *(int64_t *)(v4 + 0x12c8) = -1;
            // *v428 = 1;
            // *(int32_t *)(v4 + 0x1328) = 1;
            // *(int32_t *)(v4 + 0x132c) = (int32_t)__asm_movss(__asm_movss_97(*v584));
            // *(int32_t *)(v4 + 0x1330) = 1;
            l.v610 = (0_i64 as i128);
            // *(int32_t *)(v4 + 0x1334) = (int32_t)__asm_movss(v610);
            // *(int32_t *)(v4 + 0x1338) = 0;
            // *(int32_t *)(v4 + 0x1358) = 0;
            // *(char *)(v4 + 0x1360) = 2;
            // *(int64_t *)(v4 + 0x1368) = 1;
            // *(int64_t *)(v4 + 0x1370) = -1;
            // *(char *)(v4 + 0x1380) = 2;
            // *(int64_t *)(v4 + 0x1388) = 1;
            // *(int64_t *)(v4 + 0x1390) = -1;
            // *(char *)(v4 + 0x13a0) = 2;
            // *(int64_t *)(v4 + 0x13a8) = 1;
            // *(int64_t *)(v4 + 0x13b0) = -1;
            // *(char *)(v4 + 0x13c0) = 2;
            // *(int64_t *)(v4 + 0x13c8) = 1;
            // *(int64_t *)(v4 + 0x13d0) = -1;
            // *(char *)(v4 + 0x13e0) = 2;
            // *(int64_t *)(v4 + 0x13e8) = 1;
            // *(int64_t *)(v4 + 0x13f0) = -1;
            // *(char *)(v4 + 0x1400) = 2;
            // *(int64_t *)(v4 + 0x1408) = 1;
            // *(int64_t *)(v4 + 0x1410) = -1;
            // *(char *)(v4 + 0x1420) = 2;
            // *(int64_t *)(v4 + 0x1428) = 1;
            // *(int64_t *)(v4 + 0x1430) = -1;
            // *(char *)(v4 + 0x1440) = 2;
            // *(int64_t *)(v4 + 0x1448) = 1;
            // *(int64_t *)(v4 + 0x1450) = -1;
            // *(char *)(v4 + 0x1460) = 2;
            // *(int64_t *)(v4 + 0x1468) = 1;
            // *(int64_t *)(v4 + 0x1470) = -1;
            // *(char *)(v4 + 0x1480) = 2;
            // *(int64_t *)(v4 + 0x1488) = 1;
            // *(int64_t *)(v4 + 0x1490) = -1;
            // *(char *)(v4 + 0x14a0) = 2;
            // *(int64_t *)(v4 + 0x14a8) = 1;
            // *(int64_t *)(v4 + 0x14b0) = -1;
            // *(char *)(v4 + 0x14c0) = 2;
            // *(int64_t *)(v4 + 0x14c8) = 1;
            // *(int64_t *)(v4 + 0x14d0) = -1;
            // *(char *)(v4 + 0x14e0) = 2;
            // *(int64_t *)(v4 + 0x14e8) = 1;
            // *(int64_t *)(v4 + 0x14f0) = -1;
            // *(char *)(v4 + 0x1500) = 2;
            // *(int64_t *)(v4 + 0x1508) = 1;
            // *(int64_t *)(v4 + 0x1510) = -1;
            // *(char *)(v4 + 0x1520) = 2;
            // *(int64_t *)(v4 + 0x1528) = 0;
            // *(int64_t *)(v4 + 0x1530) = 2;
            // *(char *)(v4 + 0x1540) = 2;
            l.v611 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v4 + 0x1548), v611);
            // *(char *)(v4 + 0x1560) = 2;
            // *(int64_t *)(v4 + 0x1568) = 1;
            // *(int64_t *)(v4 + 0x1570) = -1;
            // __asm_movups_92(*(int128_t *)(v4 + 0x1580), __asm_movhps(v611, -0x4010000000000000));
            // *(int64_t *)(v4 + 0x1590) = 0;
            // *(int64_t *)(v4 + 0x15a0) = 0;
            // *(int32_t *)(v4 + 0x15a8) = 0x3f800000;
            // *(int32_t *)(v4 + 0x15b4) = *v581;
            // *(int64_t *)(v4 + 0x15ac) = *v580;
            // *(int32_t *)(v4 + 0x15b8) = *v588;
            // *(char *)(v4 + 0x15bc) = *v587;
            // *(char *)(v4 + 0x15bd) = 1;
            // *(int32_t *)(v4 + 0x15be) = 0;
            // *(char *)(v4 + 0x15c2) = 0;
            // *(int64_t *)(v4 + 0x1820) = *v590;
            l.v612 = l.v601;
            // *(int128_t *)(v4 + 0x15e0) = (int128_t)__asm_movdqu_93(__asm_movdqu(*v612));
            l.v613 = (l.v4.wrapping_add(464_i64));
            // *(int64_t *)(v4 + 0x15f0) = *v613;
            // *(int64_t *)(v4 + 0x1828) = 0;
            // function_1315470(v606, v606);
            l.v544 = 0_i64;
            l.v614 = 0_i64;
            // *v448 = 0x3a709d136d6d6701;
            l.v3 = 8247134988376243369_i64;
            // *v428 = 14;
            l.v545 = 0_i64;
            l.v615 = (0_i64 as i32);
            // *v586 = v615;
            return Some(if ((l.v615 as i64) != 1_i64) { 424 } else { 430 });
        }
        424 => {
            // *v428 = 14;
            l.v616 = (0_i64 as u64);
            l.v617 = (l.v545.wrapping_add(72_i64));
            l.v618 = 0_i64;
            l.v619 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v616 as i64).wrapping_rem(_d) } });
            l.v620 = (0_i64 as u64);
            l.v376 = ((l.v427 as i64) as i128);
            l.v60 = l.v614;
            l.v66 = (l.v620 as i64);
            l.v34 = 1_i64;
            l.v40 = l.v425;
            l.v18 = l.v603;
            l.v27 = l.v619;
            l.v31 = l.v544;
            return Some(if ((l.v620 as i64) > l.v619) { 425 } else { 427 });
        }
        425 => {
            l.v546 = 0_i64;
            l.v621 = 0_i64;
            l.v547 = (l.v621.wrapping_add(1864_i64));
            // function_cf304b(v547, v620);
            // *(int64_t *)(v621 + 1880) = *(int64_t *)(v4 + 536);
            // *(int128_t *)v547 = (int128_t)__asm_movdqu_93(__asm_movdqu(*(int128_t *)v541));
            // *v428 = 8;
            l.v548 = 0_i64;
            // *(char *)v548 = -1;
            // *(char *)(v548 + 544) = -1;
            l.v622 = (l.v621.wrapping_add(2104_i64));
            l.v623 = (l.v621.wrapping_add(2112_i64));
            // function_cea3ff(*v622, *v623);
            // *v622 = v548;
            // *v623 = (int64_t)&g313;
            l.v528 = l.v617;
            l.v530 = 0_i64;
            l.v529 = l.v619;
            return Some(614);
        }
        426 => {
            return Some(429);
        }
        427 => {
            return Some(439);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(432);
        }
        430 => {
            l.v528 = (l.v545.wrapping_add(72_i64));
            l.v546 = l.v614;
            l.v530 = l.v544;
            l.v548 = l.v603;
            l.v529 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v544.wrapping_rem(_d) } });
            l.v547 = l.v544;
            return Some(614);
        }
        431 => {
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
            return Some(438);
        }
        436 => {
            return Some(326);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            panic!("index out of bounds");
            l.v381 = (l.v4.wrapping_add(48_i64));
            l.v382 = (l.v4.wrapping_add(448_i64));
            l.v383 = ((l.v376 as i64) as i128);
            l.v384 = l.v60;
            l.v385 = l.v34;
            l.v386 = l.v40;
            l.v387 = l.v18;
            l.v388 = l.v31;
            return Some(314);
        }
        _ => None,
    }
}

// split-helper 12/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part11(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            // function_d1efe9((int64_t *)(v4 + (int64_t)&g456), v63);
            // function_d1ebf8(v23);
            // function_d1ebee(v52);
            l._ret = 0_i64;
            return None;
        }
        442 => {
            return Some(443);
        }
        443 => {
            // *(int64_t *)(v4 - 8) = 72;
            // function_16c957(v4 + (int64_t)&g418, 0, 9, 8, 72);
            l.v62 = 0_i64;
            l.v49 = l.v47;
            l.v41 = l.v37;
            l.v19 = l.v15;
            l.v20 = l.v24;
            l.v84 = 0_i64;
            return Some(445);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v275 = l.v19;
            l.v276 = l.v41;
            l.v277 = l.v49;
            l.v278 = (l.v4.wrapping_add(272_i64));
            // *v278 = v84 + 9;
            l.v279 = 0_i64;
            l.v280 = 0_i64;
            l.v281 = 0_i64;
            l.v282 = (0_i64 as i32);
            l.v283 = (0_i64 as i128);
            l.v284 = (0_i64 as i32);
            l.v285 = (0_i64 as i32);
            l.v286 = (0_i64 as i128);
            l.v287 = (0_i64 as u32);
            l.v288 = (0_i64 as i32);
            l.v289 = (0_i64 as i128);
            l.v290 = (0_i64 as i128);
            l.v291 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            l.v293 = (l.v279.wrapping_add(l.v62));
            // *(int32_t *)v293 = v284;
            // *(int32_t *)(v293 + 4) = (int32_t)__asm_movss(v286);
            // *(int32_t *)(v293 + 8) = v287;
            // *(int32_t *)(v293 + 12) = (int32_t)__asm_movss(v289);
            // __asm_movupd_105(*(int128_t *)(v293 + 16), v290);
            // __asm_movups_92(*(int128_t *)(v293 + 32), v291);
            // __asm_movups_92(*(int128_t *)(v293 + 48), v292);
            // *(int32_t *)(v293 + 64) = (int32_t)__asm_movss(v283);
            l.v294 = (0_i64 as u32);
            // *(int32_t *)(v293 + 68) = v294;
            l.v295 = (l.v279.wrapping_add(72_i64));
            l.v296 = (l.v280.wrapping_add(20_i64));
            l.v279 = l.v295;
            l.v280 = l.v296;
            // v281 += 72;
            return Some(446);
        }
        446 => {
            return Some(if (l.v296 != 180_i64) { 447 } else { 448 });
        }
        447 => {
            l.v282 = (0_i64 as i32);
            l.v283 = (0_i64 as i128);
            l.v284 = (0_i64 as i32);
            l.v285 = (0_i64 as i32);
            l.v286 = (0_i64 as i128);
            l.v287 = (0_i64 as u32);
            l.v288 = (0_i64 as i32);
            l.v289 = (0_i64 as i128);
            l.v290 = (0_i64 as i128);
            l.v291 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            l.v293 = (l.v279.wrapping_add(l.v62));
            // *(int32_t *)v293 = v284;
            // *(int32_t *)(v293 + 4) = (int32_t)__asm_movss(v286);
            // *(int32_t *)(v293 + 8) = v287;
            // *(int32_t *)(v293 + 12) = (int32_t)__asm_movss(v289);
            // __asm_movupd_105(*(int128_t *)(v293 + 16), v290);
            // __asm_movups_92(*(int128_t *)(v293 + 32), v291);
            // __asm_movups_92(*(int128_t *)(v293 + 48), v292);
            // *(int32_t *)(v293 + 64) = (int32_t)__asm_movss(v283);
            l.v294 = (0_i64 as u32);
            // *(int32_t *)(v293 + 68) = v294;
            l.v295 = (l.v279.wrapping_add(72_i64));
            l.v296 = (l.v280.wrapping_add(20_i64));
            l.v279 = l.v295;
            l.v280 = l.v296;
            // v281 += 72;
            return Some(446);
        }
        448 => {
            // *(int64_t *)(v4 + 216) = v20;
            l.v297 = (l.v4.wrapping_add(144_i64));
            // *v297 = v62;
            l.v298 = 0_i64;
            l.v299 = (l.v4.wrapping_add(160_i64));
            // *v299 = *v298;
            // *(char *)(v4 + 623) = -2;
            // function_1315470((int64_t)v287, (int64_t)v294);
            l.v300 = 0_i64;
            l.v301 = (l.v4.wrapping_add(8_i64));
            // *v301 = -0x590b7312213e7fb8;
            l.v3 = 5182821651949385780_i64;
            l.v302 = (l.v4.wrapping_sub(8_i64));
            // *v302 = 1;
            l.v303 = (l.v4.wrapping_add(40_i64));
            l.v304 = 0_i64;
            l.v305 = (0_i64 as i32);
            l.v306 = (l.v4.wrapping_add(200_i64));
            // *(int32_t *)v306 = v305;
            return Some(if ((l.v305 as i64) != 1_i64) { 449 } else { 455 });
        }
        449 => {
            // *v302 = 14;
            l.v311 = (0_i64 as u64);
            l.v312 = 0_i64;
            l.v313 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v311 as i64).wrapping_rem(_d) } }) as u64);
            l.v314 = (0_i64 as u64);
            l.v315 = ((l.v286 as i64) as i128);
            l.v316 = 0_i64;
            l.v317 = (l.v314 as i64);
            l.v318 = 1_i64;
            l.v319 = l.v276;
            l.v320 = l.v275;
            l.v321 = l.v300;
            l.v322 = (l.v313 as i64);
            return Some(if ((l.v314 as i64) > (l.v313 as i64)) { 450 } else { 452 });
        }
        450 => {
            l.v323 = 0_i64;
            l.v324 = 0_i64;
            l.v325 = (l.v324.wrapping_add(1864_i64));
            // function_cf304b(v325, v314);
            // *(int64_t *)(v324 + 1880) = *(int64_t *)(v4 + 616);
            l.v326 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v325, v326);
            // *v302 = 48;
            l.v327 = 0_i64;
            l.v328 = (l.v4.wrapping_add(152_i64));
            // *v328 = v313;
            // *(int64_t *)v327 = 0;
            // *(int64_t *)(v327 + 24) = 0;
            // *(int64_t *)(v327 + 32) = 8;
            // *(int64_t *)(v327 + 40) = 0;
            l.v329 = (l.v324.wrapping_add(2104_i64));
            l.v330 = (l.v324.wrapping_add(2112_i64));
            // function_cea3ff(*v329, *v330);
            // *v329 = v327;
            // *v330 = (int64_t)&g310;
            l.v310 = ((l.v326 as i64) as i128);
            l.v309 = l.v323;
            l.v308 = 0_i64;
            l.v307 = 0_i64;
            return Some(490);
        }
        451 => {
            return Some(454);
        }
        452 => {
            return Some(372);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(457);
        }
        455 => {
            l.v310 = ((l.v283 as i64) as i128);
            l.v309 = 0_i64;
            l.v308 = l.v300;
            l.v307 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v300.wrapping_rem(_d) } });
            return Some(490);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v332 = l.v331;
            // function_13130d0(v333);
            l.v334 = 0_i64;
            l.v335 = (0_i64 as u64);
            l.v336 = (0_i64 as u64);
            l.v271 = l.v332;
            l.v270 = (l.v335 as i64);
            l.v269 = (l.v336 as i64);
            l.v272 = l.v337;
            l.v273 = 8_i64;
            l.v274 = l.v333;
            return Some(if ((l.v335 as i64) > (l.v336 as i64)) { 459 } else { 463 });
        }
        459 => {
            l.v338 = 0_i64;
            l.v339 = 0_i64;
            l.v340 = (l.v339.wrapping_add(2104_i64));
            l.v341 = (l.v339.wrapping_add(2112_i64));
            l.v342 = 0_i64;
            // function_cea3ff(*v340, v342);
            // *v340 = *(int64_t *)(v4 + 96);
            // *v341 = *(int64_t *)(v4 + 72);
            return Some(if (0_i64 != 0_i64) { 460 } else { 461 });
        }
        460 => {
            // function_cf304b(v4 + 416, v342);
            return Some(461);
        }
        461 => {
            // function_d1efe9((int64_t *)(v4 + (int64_t)&g456), v342);
            // function_d1ebf8(*(int64_t *)(v4 + 144));
            // function_d1ebee(v332);
            l._ret = 0_i64;
            return None;
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(174);
        }
        464 => {
            return Some(465);
        }
        465 => {
            // function_13147d0(a2, v45);
            l.v343 = 0_i64;
            l.v344 = (0_i64 as u64);
            l.v60 = l.v95;
            l.v66 = (l.v344 as i64);
            l.v34 = 1_i64;
            l.v40 = l.a6;
            l.v18 = l.a2;
            l.v27 = l.v21;
            l.v31 = -7712911636984081446_i64;
            return Some(if ((l.v344 as i64) > l.v21) { 466 } else { 481 });
        }
        466 => {
            l.v345 = 0_i64;
            l.v346 = 0_i64;
            l.v347 = 0_i64;
            l.v348 = (l.v346.wrapping_add(2104_i64));
            // *(int64_t *)(v345 + v348) = 0;
            l.v349 = l.v347;
            return Some(if (l.v347 == 0_i64) { 467 } else { 468 });
        }
        467 => {
            l.v349 = 0_i64;
            return Some(468);
        }
        468 => {
            // function_130e130(a2, v45, v94, v95);
            l.v350 = (((l.v73 as i64) ^ -7712911636984081446_i64) | (l.v1 ^ 9210309639308256530_i64));
            l.v351 = l.v6;
            l.v352 = l.v95;
            l.v353 = l.a2;
            l.v354 = l.v86;
            l.v355 = l.v350;
            return Some(if (l.v350 == 0_i64) { 469 } else { 475 });
        }
        469 => {
            l.v357 = (l.v349.wrapping_add(24_i64));
            return Some(if (0_i64 == 0_i64) { 470 } else { 471 });
        }
        470 => {
            // *v357 = 1;
            // function_a33660(0x100000000000000 * v93 >> 56, v349);
            l.v359 = 0_i64;
            l.v360 = (0_i64 as i128);
            l.v361 = 0_i64;
            l.v362 = (0_i64 as i128);
            // __asm_ucomisd(v96, v362);
            // __asm_ucomisd_106(v96, 0x43efffffffffffff);
            // __asm_ucomisd(v96, v362);
            l.v363 = 0_i64;
            // *(int64_t *)v363 = 0;
            // *(int64_t *)(v363 + 16) = v361;
            // *(char *)(v363 + 24) = 0;
            l.v364 = l.v361;
            // *v364 = *v364 + 1;
            l.v358 = ((l.v362 as i64) as i128);
            return Some(471);
        }
        471 => {
            return Some(if (0_i64 != -1_i64) { 472 } else { 473 });
        }
        472 => {
            l.v365 = (l.v349.wrapping_add(16_i64));
            return Some(474);
        }
        473 => {
            l.v366 = 0_i64;
            l.v367 = 0_i64;
            // function_deb9fc((int64_t *)v366, v367);
            l.v368 = (l.v349.wrapping_add(16_i64));
            // *v368 = *(int64_t *)(v4 + (int64_t)&g418 + 16);
            // __asm_movupd_105(*(int128_t *)v349, __asm_movupd(*(int128_t *)v366));
            l.v365 = l.v368;
            return Some(474);
        }
        474 => {
            l.v369 = 0_i64;
            l.v354 = 0_i64;
            l.v370 = l.v354;
            // function_debd8b(v370, *(int64_t *)(v349 + 8), v369);
            l.v371 = 0_i64;
            l.v355 = 0_i64;
            // *(int64_t *)v355 = v371;
            l.v372 = l.v369;
            // *v372 = *v372 - 1;
            // *(int64_t *)(v4 - 8) = 15;
            l.v353 = 0_i64;
            // function_13144b0((int64_t *)(v4 + (int64_t)&g6), v353, &g78, 15);
            l.v373 = (l.v4.wrapping_add(1504_i64));
            // *(int64_t *)v373 = *(int64_t *)(v4 + 0x2300);
            // *(int64_t *)(v4 + 1512) = v354;
            // *(int64_t *)(v4 + 1520) = v355;
            // *(int64_t *)(v4 + 1528) = v4 + 752;
            // *(int64_t *)(v4 + 1536) = v4 + 520;
            // *(int64_t *)(v4 + 1544) = v4 + 448;
            // *(int64_t *)(v4 + 1552) = v4 + 376;
            // *(int64_t *)(v4 + 1560) = v4 + 648;
            // *(int64_t *)(v4 + 1568) = v4 + 320;
            // *(int64_t *)(v4 + 1576) = v4 + 3616;
            // function_debde8(v4 + 0x1260, v373, (int64_t)&g78);
            // function_dee544(*v370, *(int64_t *)(v4 + (int64_t)&g400 + 8));
            l.v351 = (l.v353.wrapping_add(72_i64));
            l.v356 = ((l.v358 as i64) as i128);
            l.v352 = 15_i64;
            return Some(475);
        }
        475 => {
            // function_13130d0(v353);
            l.v374 = 0_i64;
            l.v375 = (0_i64 as u64);
            l.v376 = ((l.v356 as i64) as i128);
            l.v60 = l.v352;
            l.v66 = (l.v375 as i64);
            l.v34 = 1_i64;
            l.v40 = l.a6;
            l.v18 = l.v354;
            l.v27 = l.v21;
            l.v31 = l.v355;
            return Some(if ((l.v375 as i64) > l.v21) { 476 } else { 480 });
        }
        476 => {
            l.v377 = 0_i64;
            l.v378 = (l.v377.wrapping_add(l.v348));
            l.v379 = (l.v346.wrapping_add((2112_i64.wrapping_add(l.v377))));
            l.v380 = 0_i64;
            // function_cea3ff(*v378, v380);
            // *v378 = v349;
            // *v379 = *(int64_t *)(v4 + 128);
            return Some(if (0_i64 != 0_i64) { 477 } else { 478 });
        }
        477 => {
            // function_cf304b(v4 + (int64_t)&g452, v380);
            return Some(478);
        }
        478 => {
            // function_d1f313(*(int64_t *)(v4 + 648));
            // function_d1ebf8(*(int64_t *)(v4 + 752));
            // function_d1ebee(*(int64_t *)(v4 + 520));
            l._ret = 0_i64;
            return None;
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part12(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(439);
        }
        482 => {
            return Some(483);
        }
        483 => {
            l.v812 = l.v563;
            // function_13130d0(v567);
            l.v813 = 0_i64;
            l.v814 = (0_i64 as u64);
            l.v815 = (0_i64 as u64);
            l.v271 = l.v812;
            l.v270 = (l.v814 as i64);
            l.v269 = (l.v815 as i64);
            l.v272 = l.v564;
            l.v273 = l.v566;
            l.v274 = l.v567;
            return Some(if ((l.v814 as i64) > (l.v815 as i64)) { 484 } else { 488 });
        }
        484 => {
            l.v816 = 0_i64;
            l.v817 = 0_i64;
            l.v818 = 0_i64;
            l.v819 = 0_i64;
            // function_cea3ff(*v817, v819);
            // *v817 = *v534;
            // *v818 = v565;
            return Some(if (0_i64 != 0_i64) { 485 } else { 486 });
        }
        485 => {
            // function_cf304b(v4 + 376, v819);
            return Some(486);
        }
        486 => {
            // function_d1efe9((int64_t *)(v4 + (int64_t)&g456), v819);
            // function_de7691(v434);
            // function_d1ebf8(*(int64_t *)(v4 + 192));
            // function_d1ebee(*(int64_t *)(v4 + 176));
            l._ret = 0_i64;
            return None;
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(174);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v820 = l.v307;
            l.v821 = l.v308;
            l.v822 = 0_i64;
            // function_13147d0(v822, v821);
            l.v823 = 0_i64;
            l.v824 = (0_i64 as u64);
            l.v315 = ((l.v286 as i64) as i128);
            l.v316 = l.v309;
            l.v317 = (l.v824 as i64);
            l.v318 = 1_i64;
            l.v319 = l.v276;
            l.v320 = l.v275;
            l.v321 = l.v822;
            l.v322 = l.v820;
            return Some(if ((l.v824 as i64) > l.v820) { 491 } else { 530 });
        }
        491 => {
            l.v870 = ((l.v310 as i64) as i128);
            l.v857 = (l.v4.wrapping_add(152_i64));
            // *v857 = v820;
            l.v871 = 0_i64;
            l.v872 = 0_i64;
            l.v873 = (l.v872.wrapping_add(2104_i64));
            l.v874 = 0_i64;
            l.v858 = (l.v4.wrapping_add(176_i64));
            // *v858 = v871;
            // *v873 = 0;
            l.v875 = l.v874;
            l.v876 = 0_i64;
            return Some(if (l.v874 == 0_i64) { 492 } else { 493 });
        }
        492 => {
            // *v302 = 1;
            l.v875 = 0_i64;
            l.v876 = 0_i64;
            return Some(493);
        }
        493 => {
            l.v877 = l.v875;
            l.v878 = 0_i64;
            // function_130e130(v878, v821, v300, v871);
            l.v859 = (l.v4.wrapping_add(1504_i64));
            l.v860 = (l.v4.wrapping_add(32_i64));
            // *v860 = v877;
            l.v861 = (l.v4.wrapping_add(192_i64));
            // *v861 = v876;
            l.v862 = (l.v4.wrapping_add(1512_i64));
            l.v863 = l.v859;
            l.v879 = 0_i64;
            l.v869 = ((l.v286 as i64) as i128);
            l.v832 = l.v879;
            l.v829 = 1_i64;
            l.v830 = l.v276;
            l.v825 = l.v877;
            l.v826 = l.v878;
            l.v828 = 0_i64;
            return Some(if (l.v879 != 0_i64) { 494 } else { 496 });
        }
        494 => {
            return Some(568);
        }
        495 => {
            return Some(529);
        }
        496 => {
            l.v864 = (l.v4.wrapping_add(128_i64));
            // *v864 = v275 + v277;
            l.v880 = 0_i64;
            l.v881 = 0_i64;
            l.v882 = (l.v880.wrapping_add(40_i64));
            l.v883 = ((l.v870 as i64) as i128);
            l.v884 = l.v881;
            return Some(if (0_i64 != l.v881) { 497 } else { 498 });
        }
        497 => {
            l.v885 = (l.v880.wrapping_add(24_i64));
            // *v863 = -2;
            l.v886 = (l.v4.wrapping_add(4704_i64));
            // function_de96c5(v886, v863, v881, v879);
            // function_de97af(v885);
            // *v882 = *(int64_t *)(v4 + 0x1270);
            l.v884 = 0_i64;
            l.v883 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v885, v883);
            return Some(498);
        }
        498 => {
            l.v887 = ((l.v883 as i64) as i128);
            l.v865 = (l.v4.wrapping_add(352_i64));
            // function_de97f5(v865, v884);
            l.v888 = l.v877;
            return Some(if (l.v295 != 0_i64) { 499 } else { 507 });
        }
        499 => {
            l.v889 = 0_i64;
            l.v890 = l.v859;
            l.v891 = 0_i64;
            l.v892 = 0_i64;
            // function_de9818(v889, *(int64_t *)(v4 + 88), v4 + 3616, *v297 + v891);
            // function_de9fce(v859, v889);
            l.v893 = l.v889;
            return Some(if (0_i64 != -2_i64) { 500 } else { 501 });
        }
        500 => {
            l.v894 = 0_i64;
            l.v895 = 0_i64;
            l.v896 = 0_i64;
            l.v893 = 0_i64;
            // function_de9fe0(v893);
            // *v302 = 80;
            // __asm_rep_movsb_memcpy((char *)v893, v890, 80);
            return Some(501);
        }
        501 => {
            // function_dea01f(v865, v889);
            // v891 += 72;
            l.v897 = (l.v892.wrapping_add(1_i64));
            l.v888 = l.v893;
            return Some(502);
        }
        502 => {
            return Some(if (l.v295 != l.v891) { 503 } else { 506 });
        }
        503 => {
            l.v892 = l.v897;
            // function_de9818(v889, *(int64_t *)(v4 + 88), v4 + 3616, *v297 + v891);
            // function_de9fce(v859, v889);
            l.v893 = l.v889;
            return Some(if (0_i64 != -2_i64) { 504 } else { 505 });
        }
        504 => {
            l.v894 = 0_i64;
            l.v895 = 0_i64;
            l.v896 = 0_i64;
            l.v893 = 0_i64;
            // function_de9fe0(v893);
            // *v302 = 80;
            // __asm_rep_movsb_memcpy((char *)v893, v890, 80);
            return Some(505);
        }
        505 => {
            // function_dea01f(v865, v889);
            // v891 += 72;
            l.v897 = (l.v892.wrapping_add(1_i64));
            l.v888 = l.v893;
            return Some(502);
        }
        506 => {
            return Some(507);
        }
        507 => {
            // *v302 = 14;
            l.v898 = 0_i64;
            l.v866 = (l.v4.wrapping_add(752_i64));
            // function_13144b0(v866, v898, &g258, 14);
            // function_13120b0(v866, v898);
            // *(char *)(v4 + 812) = 1;
            l.v899 = (0_i64 as u32);
            l.v867 = (l.v4.wrapping_add(784_i64));
            l.v900 = 0_i64;
            // function_130e130(v900, (int64_t)v899, (int64_t)&g258, 14);
            // *v302 = 25;
            // function_13144b0(v863, v900, &g234, 25);
            l.v901 = 0_i64;
            l.v868 = (l.v4.wrapping_add(72_i64));
            l.v902 = 0_i64;
            l.v903 = l.v902;
            l.v904 = 0_i64;
            // *v903 = v904;
            l.v594 = ((l.v286 as i64) as i128);
            l.v43 = l.v901;
            l.v57 = 25_i64;
            l.v35 = 1_i64;
            l.v36 = l.v276;
            l.v10 = l.v295;
            l.v14 = l.v888;
            l.v22 = l.v900;
            return Some(if (l.v904 == 0_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(244);
        }
        509 => {
            return Some(528);
        }
        510 => {
            // *v302 = 24;
            l.v905 = 0_i64;
            // *(int64_t *)v905 = 1;
            // *(int64_t *)(v905 + 8) = 1;
            // *(int64_t *)(v905 + 16) = v902;
            // *v302 = 20;
            // function_1321770(v900, &g235, 20, v905, &g331);
            // *v302 = 32;
            l.v833 = (l.v4.wrapping_add(96_i64));
            // *v833 = v900;
            l.v834 = (l.v4.wrapping_add(648_i64));
            // function_13144b0(v834, v900, (int64_t *)".inspect-popup__character-holder.customization-screen__blue-blur.customization-screen__stat-text...
            // function_13120b0(v834, v900);
            // *(char *)(v4 + 708) = 1;
            l.v906 = (0_i64 as u32);
            l.v835 = (l.v4.wrapping_add(680_i64));
            l.v907 = 0_i64;
            l.v836 = (l.v4.wrapping_add(184_i64));
            // *v836 = v907;
            // function_130e130(v907, (int64_t)v906, (int64_t)".inspect-popup__character-holder.customization-screen__blue-blur.customization-screen__st...
            l.v908 = (l.v4.wrapping_add(520_i64));
            l.v837 = (l.v4.wrapping_add(48_i64));
            l.v838 = l.v837;
            // function_ced4cc((char *)v908, *v838);
            // __asm_movupd_105(*(int128_t *)(v4 + 727), __asm_xorpd(v887, v887));
            l.v909 = (l.v4.wrapping_add(624_i64));
            // *v909 = 0x101010101010101;
            l.v910 = (l.v4.wrapping_add(632_i64));
            // *v910 = 0x1010101;
            l.v911 = (l.v4.wrapping_add(248_i64));
            // *v911 = 0;
            l.v912 = (l.v4.wrapping_add(252_i64));
            // *v912 = 0;
            l.v839 = (l.v4.wrapping_add(4160_i64));
            l.v840 = (l.v4.wrapping_add(8960_i64));
            l.v913 = 0_i64;
            l.v841 = l.v839;
            // function_ddcdc9(v841, v913, (int64_t)".inspect-popup__character-holder.customization-screen__blue-blur.customization-screen__stat-text.st...
            l.v842 = l.v908;
            l.v914 = 0_i64;
            l.v915 = 0_i64;
            l.v916 = l.v915;
            l.v917 = 0_i64;
            // *v916 = v917;
            l.v918 = 0_i64;
            l.v594 = ((l.v286 as i64) as i128);
            l.v43 = l.v914;
            l.v57 = 32_i64;
            l.v35 = 0_i64;
            l.v36 = l.v276;
            l.v10 = l.v295;
            l.v14 = l.v918;
            l.v22 = l.v839;
            return Some(if (l.v917 == 0_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(244);
        }
        512 => {
            return Some(527);
        }
        513 => {
            l.v919 = l.v918;
            l.v920 = 0_i64;
            // *v919 = v920;
            l.v594 = ((l.v286 as i64) as i128);
            l.v43 = l.v914;
            l.v57 = 32_i64;
            l.v35 = 0_i64;
            l.v36 = l.v276;
            l.v10 = l.v295;
            l.v14 = l.v918;
            l.v22 = l.v839;
            return Some(if (l.v920 == 0_i64) { 514 } else { 516 });
        }
        514 => {
            return Some(244);
        }
        515 => {
            return Some(526);
        }
        516 => {
            l.v921 = (l.v4.wrapping_add(320_i64));
            // *(int64_t *)v921 = -1;
            // *v302 = 1;
            // function_cd54fd(v4 + 0x15c8, 1, 0, 32);
            l.v843 = (l.v4.wrapping_add(448_i64));
            l.v922 = (l.v4.wrapping_add(471_i64));
            // *v922 = -2;
            l.v923 = (l.v4.wrapping_add(5624_i64));
            // __asm_rep_movsb_memcpy((char *)v923, (char *)v839, 544);
            l.v844 = 0_i64;
            l.v924 = (l.v923.wrapping_add(l.v844));
            // *(int64_t *)(v4 + 0x1818) = v918;
            l.v845 = (l.v4.wrapping_add(4704_i64));
            l.v846 = l.v845;
            // *v846 = 0;
            l.v847 = (l.v4.wrapping_add(4712_i64));
            // *v847 = 8;
            l.v848 = (l.v4.wrapping_add(4720_i64));
            // *v848 = 0;
            l.v849 = (l.v4.wrapping_add(4728_i64));
            // *v849 = -1;
            // *(int64_t *)(v4 + 0x12c8) = -1;
            // *(int32_t *)(v4 + 0x1328) = 0;
            // *(int32_t *)(v4 + 0x1330) = 0;
            // *(int32_t *)(v4 + 0x1338) = 0;
            // *(int32_t *)(v4 + 0x1358) = 0;
            // *(char *)(v4 + 0x1360) = 2;
            // *(int64_t *)(v4 + 0x1368) = 1;
            // *(int64_t *)(v4 + 0x1370) = -1;
            // *(char *)(v4 + 0x1380) = 2;
            // *(int64_t *)(v4 + 0x1388) = 1;
            // *(int64_t *)(v4 + 0x1390) = -1;
            // *(char *)(v4 + 0x13a0) = 2;
            // *(int64_t *)(v4 + 0x13a8) = 1;
            // *(int64_t *)(v4 + 0x13b0) = -1;
            // *(char *)(v4 + 0x13c0) = 2;
            // *(int64_t *)(v4 + 0x13c8) = 1;
            // *(int64_t *)(v4 + 0x13d0) = -1;
            // *(char *)(v4 + 0x13e0) = 2;
            // *(int64_t *)(v4 + 0x13e8) = 1;
            // *(int64_t *)(v4 + 0x13f0) = -1;
            // *(char *)(v4 + 0x1400) = 2;
            // *(int64_t *)(v4 + 0x1408) = 1;
            // *(int64_t *)(v4 + 0x1410) = -1;
            // *(char *)(v4 + 0x1420) = 2;
            // *(int64_t *)(v4 + 0x1428) = 1;
            // *(int64_t *)(v4 + 0x1430) = -1;
            // *(char *)(v4 + 0x1440) = 2;
            // *(int64_t *)(v4 + 0x1448) = 1;
            // *(int64_t *)(v4 + 0x1450) = -1;
            // *(char *)(v4 + 0x1460) = 2;
            // *(int64_t *)(v4 + 0x1468) = 1;
            // *(int64_t *)(v4 + 0x1470) = -1;
            // *(char *)(v4 + 0x1480) = 2;
            // *(int64_t *)(v4 + 0x1488) = 1;
            // *(int64_t *)(v4 + 0x1490) = -1;
            // *(char *)(v4 + 0x14a0) = 2;
            // *(int64_t *)(v4 + 0x14a8) = 1;
            // *(int64_t *)(v4 + 0x14b0) = -1;
            // *(char *)(v4 + 0x14c0) = 2;
            // *(int64_t *)(v4 + 0x14c8) = 1;
            // *(int64_t *)(v4 + 0x14d0) = -1;
            // *(char *)(v4 + 0x14e0) = 2;
            // *(int64_t *)(v4 + 0x14e8) = 1;
            // *(int64_t *)(v4 + 0x14f0) = -1;
            // *(char *)(v4 + 0x1500) = 2;
            // *(int64_t *)(v4 + 0x1508) = 1;
            // *(int64_t *)(v4 + 0x1510) = -1;
            // *(char *)(v4 + 0x1520) = 2;
            // *(int64_t *)(v4 + 0x1528) = 0;
            // *(int64_t *)(v4 + 0x1530) = 2;
            // *(char *)(v4 + 0x1540) = 2;
            // *(int64_t *)(v4 + 0x1550) = *(int64_t *)(v4 + 735);
            l.v925 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v4 + 0x1541), v925);
            // *(char *)(v4 + 0x1560) = 2;
            // *(int64_t *)(v4 + 0x1568) = 1;
            // *(int64_t *)(v4 + 0x1570) = -1;
            l.v926 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v4 + 0x1580), v926);
            // *(int64_t *)(v4 + 0x1590) = 0;
            // *(int64_t *)(v4 + 0x15a0) = 0;
            // *(int32_t *)(v4 + 0x15a8) = 0x3f8ccccd;
            // *(int64_t *)(v4 + 0x15ac) = *v909;
            // *(int32_t *)(v4 + 0x15b4) = *v910;
            // *(int32_t *)(v4 + 0x15b8) = *v911;
            // *(char *)(v4 + 0x15bc) = *v912;
            // *(char *)(v4 + 0x15bd) = 1;
            // *(int32_t *)(v4 + 0x15be) = 0;
            // *(char *)(v4 + 0x15c2) = 0;
            // *(int64_t *)(v4 + 0x1820) = v915;
            l.v927 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)(v4 + 0x15e0), v927);
            // *(int64_t *)(v4 + 0x15f0) = *(int64_t *)(v4 + 336);
            // *(int64_t *)(v4 + 0x1828) = 0;
            // function_1315470(v924, v924);
            l.v850 = 0_i64;
            l.v928 = 0_i64;
            // *v301 = 0x3a709d136d6d6701;
            l.v3 = 8247134988376243369_i64;
            // *v302 = 14;
            l.v929 = 0_i64;
            l.v930 = 0_i64;
            l.v851 = 0_i64;
            l.v852 = (l.v930 as i32);
            return Some(if ((l.v852 as i64) != 1_i64) { 517 } else { 523 });
        }
        517 => {
            // *v302 = 14;
            l.v931 = (0_i64 as u64);
            l.v932 = 0_i64;
            l.v933 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v931 as i64).wrapping_rem(_d) } });
            l.v934 = (0_i64 as u64);
            l.v770 = ((l.v286 as i64) as i128);
            l.v58 = l.v928;
            l.v48 = l.v933;
            l.v64 = (l.v934 as i64);
            l.v32 = 1_i64;
            l.v38 = l.v276;
            l.v11 = l.v295;
            l.v16 = l.v851;
            l.v25 = l.v850;
            l.v29 = 1_i64;
            return Some(if ((l.v934 as i64) > l.v933) { 518 } else { 520 });
        }
        518 => {
            l.v853 = 0_i64;
            l.v935 = 0_i64;
            l.v854 = (l.v935.wrapping_add(1864_i64));
            // function_cf304b(v854, v934);
            // *(int64_t *)(v935 + 1880) = *(int64_t *)(v4 + 464);
            l.v855 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v854, v855);
            // *v302 = 8;
            l.v936 = 0_i64;
            // *(char *)v936 = -1;
            // *(char *)(v936 + 544) = -1;
            l.v937 = (l.v935.wrapping_add(2104_i64));
            l.v938 = (l.v935.wrapping_add(2112_i64));
            // function_cea3ff(*v937, *v938);
            // *v937 = v936;
            // *v938 = (int64_t)&g313;
            l.v856 = 0_i64;
            l.v831 = 0_i64;
            l.v827 = l.v933;
            return Some(755);
        }
        519 => {
            return Some(522);
        }
        _ => None,
    }
}

// split-helper 14/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part13(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(281);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(525);
        }
        523 => {
            l.v855 = ((l.v927 as i64) as i128);
            l.v853 = l.v928;
            l.v831 = l.v850;
            l.v856 = l.v929;
            l.v854 = l.v850;
            l.v827 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v850.wrapping_rem(_d) } });
            return Some(755);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(532);
        }
        530 => {
            return Some(372);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            l.v939 = l.v774;
            l.v940 = l.v775;
            l.v941 = l.v773;
            // function_13147d0(v2, v940);
            l.v942 = 0_i64;
            l.v943 = (0_i64 as u64);
            l.v58 = l.v778;
            l.v48 = l.v939;
            l.v64 = (l.v943 as i64);
            l.v32 = 1_i64;
            l.v38 = l.a6;
            l.v25 = l.v779;
            l.v29 = l.v780;
            return Some(if ((l.v943 as i64) > l.v939) { 534 } else { 565 });
        }
        534 => {
            l.v954 = 0_i64;
            l.v955 = 0_i64;
            l.v956 = (l.v954.wrapping_add(l.v955));
            l.v957 = 0_i64;
            // *(int64_t *)(v956 + 2104) = 0;
            l.v958 = 0_i64;
            l.v959 = l.v957;
            return Some(if (l.v957 == 0_i64) { 535 } else { 536 });
        }
        535 => {
            l.v959 = 0_i64;
            l.v958 = 0_i64;
            return Some(536);
        }
        536 => {
            l.v960 = l.v959;
            // function_130e130(v2, v940, v954, v955);
            l.v961 = (((l.v73 as i64) ^ 5475447888602963662_i64) | (l.v1 ^ -4211038433054396171_i64));
            l.v944 = l.v941;
            l.v952 = ((l.v781 as i64) as i128);
            l.v951 = l.v961;
            l.v950 = l.v939;
            l.v949 = 1_i64;
            l.v947 = l.v960;
            l.v948 = l.v958;
            return Some(if (l.v961 != 0_i64) { 537 } else { 539 });
        }
        537 => {
            return Some(596);
        }
        538 => {
            return Some(564);
        }
        539 => {
            // __asm_rep_movsb_memcpy((char *)&v73, (char *)&v776, 136);
            l.v962 = (0_i64 as u64);
            // function_1314490(*(int64_t *)(v2 + 8), *(int64_t *)(v2 + 16));
            // function_13144b0((int64_t *)&v67, v2, &g79, 23);
            l.v963 = ((({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v85 as i64).wrapping_rem(_d) } }) ^ 1_i64) as u32);
            // function_1315340(&v76, (int64_t *)&v67, v963, &g80, 20);
            // function_13120b0(&v76, v777);
            l.v964 = (l.v85 as i64);
            // function_130e130(v964, (int64_t)v85, (int64_t)v963, (int64_t)&g80);
            return Some(if (l.v1 == (0_i64.wrapping_neg())) { 540 } else { 541 });
        }
        540 => {
            l.v967 = 0_i64;
            l.v966 = 0_i64;
            l.v965 = 1_i64;
            return Some(542);
        }
        541 => {
            l.v968 = 0_i64;
            l.v969 = 0_i64;
            // function_30da80(&v967, *(int64_t *)(v968 + 8), v969, 0, 20);
            return Some(542);
        }
        542 => {
            l.v970 = l.v965;
            // function_13144b0((int64_t *)&v67, v964, &g84, 12);
            // function_1314cd0(&v74, (int64_t *)&v67, (int64_t *)v970, v966);
            l.v971 = (0_i64 as i128);
            l.v972 = (0_i64 as i128);
            // __asm_movapd_98(__asm_movupd((int128_t)a7));
            // __asm_movapd_98(v972);
            l.v67 = (0_i64 as i128);
            // function_dee9e8(&v74, &v67);
            // function_13144b0(&v70, v964, &g85, 22);
            // function_13120b0(&v70, v964);
            l.v973 = (l.v69 as i64);
            // function_130e130(v973, (int64_t)v85, (int64_t)&g85, 22);
            // function_13144b0((int64_t *)&v67, v973, &g86, 22);
            // function_1310d10((int64_t *)&v67);
            l.v67 = (0_i64 as i128);
            // function_30d440(&v974, &g63, &v67);
            // function_13144b0(&v68, v973, (int64_t *)v1, v1);
            // function_13120b0(&v68, v973);
            // function_130e130(v1, (int64_t)v85, v1, v1);
            l.v975 = 0_i64;
            return Some(if (l.v975 == 0_i64) { 543 } else { 546 });
        }
        543 => {
            l.v977 = 0_i64;
            l.v976 = (l.v4.wrapping_add(88_i64));
            l.v981 = ((l.v971 as i64) as i128);
            l.v980 = 20_i64;
            l.v978 = l.v973;
            l.v979 = 22_i64;
            return Some(544);
        }
        544 => {
            // function_13130d0(*v976);
            // function_cf3407((int64_t *)(v4 + (int64_t)&g1));
            // function_3f795d(*(int64_t *)(v4 + 352), *(int64_t *)(v4 + 744));
            // function_13130d0(*(int64_t *)(v4 + 408));
            // function_cf3407((int64_t *)(v4 + (int64_t)&g456));
            // function_3f795d(*(int64_t *)(v4 + 600), *(int64_t *)(v4 + 296));
            // function_13130d0(*(int64_t *)(v4 + 256));
            // function_cf3407((int64_t *)(v4 + 648));
            // function_176ed0d(v4 + (int64_t)&g418);
            // function_cda3f6(v4 + (int64_t)&g421);
            // function_dee968(v977);
            l.v982 = 0_i64;
            l.v944 = (l.v982.wrapping_add(72_i64));
            l.v952 = ((l.v981 as i64) as i128);
            l.v953 = ((l.v972 as i64) as i128);
            l.v951 = 0_i64;
            l.v950 = 0_i64;
            l.v949 = l.v980;
            l.v945 = 0_i64;
            l.v946 = l.v982;
            l.v947 = l.v978;
            l.v948 = l.v979;
            return Some(596);
        }
        545 => {
            return Some(563);
        }
        546 => {
            l.v983 = 0_i64;
            l.v984 = 0_i64;
            l.v985 = (l.v4.wrapping_add(96_i64));
            l.v986 = (l.v4.wrapping_sub(8_i64));
            l.v987 = (l.v4.wrapping_add(48_i64));
            l.v988 = 0_i64;
            l.v989 = (l.v4.wrapping_add(88_i64));
            l.v990 = l.v988;
            l.v991 = (l.v4.wrapping_add(992_i64));
            l.v992 = (l.v4.wrapping_add(1016_i64));
            l.v993 = (l.v4.wrapping_add(128_i64));
            l.v994 = (l.v4.wrapping_add(32_i64));
            l.v995 = (l.v4.wrapping_add(3008_i64));
            l.v996 = l.v995;
            l.v997 = 0_i64;
            l.v998 = l.v995;
            l.v999 = 0_i64;
            l.v1000 = 20_i64;
            l.v1001 = 0_i64;
            l.v1002 = l.v975;
            l.v1003 = ((l.v971 as i64) as i128);
            return Some(547);
        }
        547 => {
            return Some(if true { 548 } else { 561 });
        }
        548 => {
            l.v1004 = ((l.v1003 as i64) as i128);
            l.v1005 = l.v1002;
            l.v1006 = l.v1001;
            l.v1007 = l.v1000;
            l.v1008 = l.v999;
            l.v1009 = 0_i64;
            // *v985 = v1005;
            return Some(if (l.v1009 == 0_i64) { 549 } else { 550 });
        }
        549 => {
            // *v987 = (int128_t)__asm_movapd_98(__asm_xorpd(v1004, v1004));
            // *v986 = 8;
            return Some(554);
        }
        550 => {
            l.v1010 = l.v1009;
            l.v1011 = 0_i64;
            // *v1010 = v1011;
            // *v986 = 8;
            l.v594 = ((l.v972 as i64) as i128);
            l.v43 = l.v1009;
            l.v57 = l.v1005;
            l.v35 = l.v1007;
            l.v36 = l.a6;
            l.v10 = l.v1008;
            l.v14 = l.v983;
            l.v22 = 8_i64;
            return Some(if (l.v1011 == 0_i64) { 551 } else { 553 });
        }
        551 => {
            return Some(561);
        }
        552 => {
            return Some(553);
        }
        553 => {
            // *v987 = (int128_t)__asm_movapd_98(__asm_movupd(*(int128_t *)(v4 + 1616)));
            return Some(554);
        }
        554 => {
            // *v986 = 16;
            // function_13144b0(v990, *v989, &g42, 16);
            l.v1012 = 0_i64;
            l.v1013 = 0_i64;
            // function_1315340(&v74, v990, (int32_t)v1013, &g53, 8);
            // function_1314360(&v74, v988);
            l.v1014 = 0_i64;
            l.v1015 = 0_i64;
            l.v1016 = (0_i64 as u64);
            l.v271 = l.v1006;
            l.v270 = (l.v1016 as i64);
            l.v269 = l.v1015;
            l.v272 = l.a6;
            l.v273 = l.v983;
            l.v274 = 8_i64;
            return Some(if ((l.v1016 as i64) <= l.v1015) { 555 } else { 557 });
        }
        555 => {
            return Some(174);
        }
        556 => {
            return Some(557);
        }
        557 => {
            // *v993 = v1017 + 24;
            l.v1018 = 0_i64;
            l.v1019 = 0_i64;
            // *v994 = v1017;
            // *v986 = 48;
            l.v1020 = 0_i64;
            // *v986 = 1;
            // *(int64_t *)v1020 = 1;
            // *(int64_t *)(v1020 + 8) = 1;
            l.v1003 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)(v1020 + 16), v1003);
            // *(int64_t *)(v1020 + 32) = v1008;
            // *(int32_t *)(v1020 + 40) = *(int32_t *)(v4 + 144);
            // *(char *)(v4 + 0x1260) = 0;
            // *(int64_t *)(v4 + 0x1268) = v1020;
            // *(int64_t *)(v4 + 0x1270) = (int64_t)&g316;
            // function_cfb9fe(v1019 + 2016 + v1018, v990);
            // *v986 = 72;
            // __asm_rep_movsb_memcpy(v996, (char *)&v74, 72);
            // function_13120b0(v998, v997);
            // *(char *)(v4 + 3068) = 1;
            l.v1021 = 0_i64;
            // function_130e130(v1021, (int64_t)*(int32_t *)(v4 + 3064), v1013, 0);
            // *v986 = 25;
            // function_13144b0(&v74, v1021, &g87, 25);
            // function_13120b0(&v74, v1021);
            // *(char *)(v4 + 1020) = 1;
            l.v1022 = 0_i64;
            // function_130e130(v1022, (int64_t)*v992, (int64_t)&g87, 25);
            // function_13144b0(v990, v1022, (int64_t *)".tabTextshirtColplumbingMissionsrepNPass.ripple1.ripple2.ripple3SETTINGS.ripplesREGISTERWelcome...
            l.v1023 = 0_i64;
            // function_cf36ee(v988, *(int64_t *)(v1023 + 8), *(int64_t *)(v1023 + 16));
            // function_13130d0(v1022);
            // function_cf3407(&v74);
            // function_13130d0(v1021);
            // function_cf3407(v998);
            l.v1002 = 0_i64;
            l.v999 = (l.v1008.wrapping_add(1_i64));
            l.v1000 = 8_i64;
            l.v1001 = 8_i64;
            l.v1017 = 0_i64;
            l.v977 = l.v984;
            l.v976 = l.v989;
            l.v981 = ((l.v1003 as i64) as i128);
            l.v980 = 8_i64;
            l.v978 = l.v983;
            l.v979 = l.v1022;
            return Some(if (l.v1002 == 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(544);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part14(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(547);
        }
        561 => {
            return Some(244);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(567);
        }
        565 => {
            return Some(281);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(568);
        }
        568 => {
            // function_13130d0(v826);
            l.v1024 = 0_i64;
            l.v1025 = (0_i64 as u64);
            l.v315 = ((l.v869 as i64) as i128);
            l.v316 = l.v832;
            l.v317 = (l.v1025 as i64);
            l.v318 = l.v829;
            l.v319 = l.v830;
            l.v320 = l.v825;
            l.v321 = l.v826;
            l.v322 = l.v828;
            return Some(if ((l.v1025 as i64) > l.v828) { 569 } else { 573 });
        }
        569 => {
            l.v1026 = 0_i64;
            l.v1027 = 0_i64;
            l.v1028 = 0_i64;
            // function_cea3ff(*v1027, *v1028);
            // *v1027 = *v860;
            // *v1028 = *v861;
            return Some(if (0_i64 != 0_i64) { 570 } else { 571 });
        }
        570 => {
            // function_cf304b(v4 + 600, v1029);
            return Some(571);
        }
        571 => {
            // *v302 = 72;
            l.v1030 = 0_i64;
            // function_3f6ca1(*v299, v1030, 8, 72);
            l.v52 = 0_i64;
            l.v63 = l.v1030;
            l.v23 = 0_i64;
            l.v28 = 0_i64;
            return Some(441);
        }
        572 => {
            return Some(575);
        }
        573 => {
            return Some(372);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(576);
        }
        576 => {
            l.v1031 = l.v628;
            l.v1032 = l.v627;
            l.v1033 = l.v626;
            l.v1034 = l.v629;
            l.v1035 = l.v625;
            // function_13147d0(v648, v1033);
            l.v1036 = 0_i64;
            l.v1037 = (0_i64 as u64);
            l.v316 = l.v1034;
            l.v317 = (l.v1037 as i64);
            l.v318 = 1_i64;
            l.v319 = l.a6;
            l.v320 = l.v1032;
            l.v321 = l.v648;
            l.v322 = l.v1031;
            return Some(if ((l.v1037 as i64) > l.v1031) { 577 } else { 593 });
        }
        577 => {
            l.v1054 = 0_i64;
            l.v1040 = (l.v4.wrapping_add(120_i64));
            // *v1040 = v1031;
            l.v1041 = 0_i64;
            l.v1042 = (l.v1041.wrapping_add(2104_i64));
            l.v1055 = (l.v1054.wrapping_add(l.v1042));
            l.v1056 = 0_i64;
            l.v1043 = (l.v1041.wrapping_add(2112_i64));
            l.v1057 = 0_i64;
            // *v1055 = 0;
            l.v1058 = l.v1057;
            l.v1059 = l.v1056;
            return Some(if (l.v1056 == 0_i64) { 578 } else { 579 });
        }
        578 => {
            // *v634 = 1;
            l.v1060 = 0_i64;
            l.v1058 = 0_i64;
            l.v1059 = l.v1060;
            return Some(579);
        }
        579 => {
            l.v1061 = l.v1059;
            l.v1062 = l.v1058;
            // function_130e130(v648, v1033, v630, v1062);
            l.v1044 = (l.v4.wrapping_add(48_i64));
            l.v1045 = l.v1044;
            // *v1045 = v1061;
            l.v1046 = (l.v4.wrapping_add(160_i64));
            // *v1046 = v1062;
            l.v1047 = (l.v4.wrapping_add(1512_i64));
            l.v1063 = 0_i64;
            l.v1064 = 0_i64;
            l.v1065 = ((l.v1064 ^ 8247134988376243369_i64) | (l.v1063 ^ 4211038358357239553_i64));
            l.v1066 = 0_i64;
            l.v1038 = l.v636;
            return Some(if (l.v1065 != 0_i64) { 580 } else { 582 });
        }
        580 => {
            return Some(634);
        }
        581 => {
            return Some(592);
        }
        582 => {
            l.v1048 = (l.v4.wrapping_add(176_i64));
            // *v1048 = (char)(v1065 == 0);
            // __asm_rep_movsb_memcpy(v639, (char *)v652, (int64_t)&g417);
            l.v1049 = 0_i64;
            l.v1050 = l.v1049;
            l.v1067 = (0_i64 as i8);
            l.v1068 = 0_i64;
            l.v1051 = (l.v4.wrapping_add(2424_i64));
            l.v1052 = l.v1051;
            l.v1053 = (l.v1049.wrapping_add(544_i64));
            return Some(if (0_i64 != 0_i64) { 583 } else { 585 });
        }
        583 => {
            return Some(689);
        }
        584 => {
            return Some(591);
        }
        585 => {
            l.v1069 = (0_i64 as i8);
            l.v1039 = l.v1066;
            return Some(if ((l.v1069 as i64) != -1_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(745);
        }
        587 => {
            return Some(590);
        }
        588 => {
            return Some(689);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(595);
        }
        593 => {
            return Some(372);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(596);
        }
        596 => {
            l.v1070 = l.v946;
            l.v1071 = l.v945;
            l.v1072 = ((l.v953 as i64) as i128);
            // function_13130d0(v1070);
            l.v1073 = 0_i64;
            l.v1074 = (0_i64 as u64);
            l.v770 = ((l.v1072 as i64) as i128);
            l.v58 = l.v951;
            l.v48 = l.v950;
            l.v64 = (l.v1074 as i64);
            l.v32 = l.v949;
            l.v38 = l.a6;
            l.v11 = l.v1071;
            l.v16 = l.v1070;
            l.v25 = l.v947;
            l.v29 = l.v948;
            return Some(if ((l.v1074 as i64) > l.v950) { 597 } else { 611 });
        }
        597 => {
            l.v1083 = 0_i64;
            l.v1084 = 0_i64;
            l.v1085 = 0_i64;
            l.v1086 = 0_i64;
            l.v1087 = 0_i64;
            // function_cea3ff(*v1085, v1087);
            // *v1085 = *(int64_t *)(v4 + 176);
            // *v1086 = *(int64_t *)(v4 + 184);
            l.v1088 = l.v1083;
            return Some(if (0_i64 == 0_i64) { 598 } else { 599 });
        }
        598 => {
            l.v1088 = 0_i64;
            // function_176ed0d(v4 + 824);
            // function_cda3f6(v4 + (int64_t)"/lib64/ld-linux-x86-64.so.2");
            // function_dee968(v1088);
            return Some(599);
        }
        599 => {
            l.v1089 = l.v1088;
            return Some(if (0_i64 != 0_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part15(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            // function_cf304b(v4 + 720, v1087);
            return Some(601);
        }
        601 => {
            // function_13130d0(v1070);
            l.v1090 = (l.v4.wrapping_add(752_i64));
            // function_cf3407((int64_t *)v1090);
            // *(char *)(v4 + (int64_t)&g459) = -2;
            // function_1315470(v1090, v1087);
            l.v1078 = 0_i64;
            l.v1079 = (l.v4.wrapping_sub(8_i64));
            // *v1079 = 14;
            l.v1091 = 0_i64;
            l.v1080 = 0_i64;
            l.v1081 = (l.v1091 as i32);
            l.v1082 = ((l.v952 as i64) as i128);
            l.v1077 = 0_i64;
            l.v1076 = l.v1078;
            l.v1075 = l.v1089;
            return Some(if ((l.v1081 as i64) != 1_i64) { 602 } else { 608 });
        }
        602 => {
            // *v1079 = 14;
            l.v1092 = (0_i64 as u64);
            l.v1093 = 0_i64;
            l.v1094 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1092 as i64).wrapping_rem(_d) } }) as u64);
            l.v1095 = (0_i64 as u64);
            l.v271 = l.v1078;
            l.v270 = (l.v1095 as i64);
            l.v269 = (l.v1094 as i64);
            l.v272 = l.a6;
            l.v273 = l.v1080;
            l.v274 = l.v1089;
            return Some(if ((l.v1095 as i64) > (l.v1094 as i64)) { 603 } else { 605 });
        }
        603 => {
            l.v1096 = 0_i64;
            l.v1097 = 0_i64;
            l.v1098 = (l.v1097.wrapping_add(1864_i64));
            // function_cf304b(v1098, v1095);
            // *(int64_t *)(v1097 + 1880) = *(int64_t *)(v4 + 3632);
            l.v1099 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v1098, v1099);
            l.v1082 = ((l.v1099 as i64) as i128);
            l.v1077 = l.v1096;
            l.v1076 = 0_i64;
            l.v1075 = l.v1098;
            return Some(667);
        }
        604 => {
            return Some(607);
        }
        605 => {
            return Some(174);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(610);
        }
        608 => {
            return Some(667);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(613);
        }
        611 => {
            return Some(281);
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(614);
        }
        614 => {
            l.v1100 = l.v529;
            l.v1101 = l.v530;
            l.v1102 = l.v546;
            // function_13147d0(v545, v1101);
            l.v1103 = 0_i64;
            l.v1104 = (0_i64 as u64);
            l.v376 = ((l.v427 as i64) as i128);
            l.v60 = l.v1102;
            l.v66 = (l.v1104 as i64);
            l.v34 = 1_i64;
            l.v40 = l.v425;
            l.v18 = l.v548;
            l.v27 = l.v1100;
            l.v31 = l.v547;
            return Some(if ((l.v1104 as i64) > l.v1100) { 615 } else { 631 });
        }
        615 => {
            l.v1116 = 0_i64;
            l.v1117 = 0_i64;
            l.v1118 = 0_i64;
            // *(int64_t *)(v1117 + 2104) = 0;
            l.v1119 = 0_i64;
            l.v1120 = l.v1118;
            return Some(if (l.v1118 == 0_i64) { 616 } else { 617 });
        }
        616 => {
            // *v428 = 1;
            l.v1120 = 0_i64;
            l.v1119 = 0_i64;
            return Some(617);
        }
        617 => {
            l.v1106 = l.v1120;
            l.v1105 = l.v1119;
            // function_130e130(*v595, v1101, v544, v1102);
            l.v1121 = 0_i64;
            l.v1111 = l.v538;
            // *v1111 = (char)(v1121 == 0);
            l.v1109 = l.v1121;
            l.v1107 = 1_i64;
            l.v1108 = l.v425;
            return Some(if (l.v1121 != 0_i64) { 618 } else { 620 });
        }
        618 => {
            return Some(693);
        }
        619 => {
            return Some(630);
        }
        620 => {
            l.v1112 = l.v559;
            // __asm_rep_movsb_memcpy(v1112, (char *)v543, (int64_t)&g417);
            l.v1113 = l.v1106;
            l.v1114 = (l.v4.wrapping_add(2424_i64));
            l.v1115 = l.v1114;
            return Some(if (0_i64 != 0_i64) { 621 } else { 623 });
        }
        621 => {
            return Some(750);
        }
        622 => {
            return Some(629);
        }
        623 => {
            l.v1122 = (l.v1106.wrapping_add(544_i64));
            l.v1110 = l.v1122;
            return Some(if (0_i64 != -1_i64) { 624 } else { 626 });
        }
        624 => {
            return Some(775);
        }
        625 => {
            return Some(628);
        }
        626 => {
            return Some(750);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(633);
        }
        631 => {
            return Some(439);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v337 = l.v1123;
            l.v1125 = l.v1124;
            // function_13130d0(v648);
            l.v1126 = 0_i64;
            l.v1127 = (0_i64 as u64);
            l.v316 = l.v1128;
            l.v317 = (l.v1127 as i64);
            l.v318 = l.v1125;
            l.v319 = l.v337;
            l.v320 = l.v1041;
            l.v321 = l.v648;
            l.v322 = l.v1039;
            return Some(if ((l.v1127 as i64) > l.v1039) { 635 } else { 664 });
        }
        635 => {
            l.v1140 = 0_i64;
            l.v1141 = (l.v1140.wrapping_add(l.v1042));
            l.v1142 = (l.v1140.wrapping_add(l.v1043));
            l.v1143 = 0_i64;
            // function_cea3ff(*v1141, v1143);
            // *v1141 = *v1045;
            // *v1142 = *v1046;
            return Some(if (0_i64 == 0_i64) { 636 } else { 637 });
        }
        636 => {
            // function_de83b7(v653);
            return Some(637);
        }
        637 => {
            return Some(if (0_i64 != 0_i64) { 638 } else { 639 });
        }
        638 => {
            // function_cf304b(v650, v1143);
            return Some(639);
        }
        639 => {
            // function_13130d0(*v647);
            // function_cf3407(v646);
            // *v634 = 35;
            // function_13144b0(v645, v643, &g244, 35);
            // function_13120b0(v645, v643);
            l.v1144 = (l.v4.wrapping_add(1564_i64));
            // *v1144 = 1;
            l.v1145 = (l.v4.wrapping_add(1560_i64));
            l.v1146 = (l.v4.wrapping_add(1536_i64));
            l.v1130 = l.v1146;
            l.v1147 = 0_i64;
            l.v1148 = 0_i64;
            l.v1131 = (l.v4.wrapping_add(128_i64));
            l.v1149 = 0_i64;
            l.v1150 = l.v1149;
            l.v1151 = 0_i64;
            // *v1150 = v1151;
            l.v43 = l.v1148;
            l.v57 = 35_i64;
            l.v35 = l.v1125;
            l.v36 = l.v337;
            l.v10 = l.v1038;
            l.v14 = l.v1149;
            l.v22 = l.v1147;
            return Some(if (l.v1151 == 0_i64) { 640 } else { 642 });
        }
        _ => None,
    }
}

// split-helper 17/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part16(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            return Some(244);
        }
        641 => {
            return Some(663);
        }
        642 => {
            l.v1132 = (l.v4.wrapping_add(960_i64));
            // *v634 = 17;
            l.v1133 = l.v1132;
            // function_dd3c6f(v1133, &g201, 17, 35);
            l.v1152 = (l.v4.wrapping_add(968_i64));
            l.v1153 = 0_i64;
            // *v634 = 24;
            l.v1154 = 0_i64;
            // *v634 = 1;
            // *(int64_t *)v1154 = 1;
            // *(int64_t *)(v1154 + 8) = 1;
            // *(int64_t *)(v1154 + 16) = v1149;
            // *v653 = v1153;
            // *v654 = *(int64_t *)(v4 + 976);
            // *v655 = v1154;
            // *v656 = (int64_t)&g330;
            l.v1134 = (l.v4.wrapping_add(4736_i64));
            // *v1134 = 0;
            // *(int16_t *)(v4 + 0x1290) = 0;
            l.v1155 = l.v652;
            // function_de7dd3(v1147, v1155);
            // function_3f795d(*v1133, v1153);
            // function_13130d0(v1147);
            // function_cf3407(v645);
            // function_de7955(v643, 0);
            // *v634 = 14;
            l.v1135 = (l.v643.wrapping_add(72_i64));
            l.v1156 = (l.v4.wrapping_add(3008_i64));
            l.v1136 = l.v1156;
            l.v1157 = l.v1146;
            l.v1137 = (l.v4.wrapping_add(1552_i64));
            l.v1138 = (l.v4.wrapping_add(88_i64));
            l.v1158 = 0_i64;
            l.v1159 = 0_i64;
            l.v1160 = l.v643;
            l.v1161 = 0_i64;
            return Some(643);
        }
        643 => {
            return Some(if true { 644 } else { 661 });
        }
        644 => {
            l.v1167 = l.v1159;
            l.v1162 = l.v1158;
            // *v653 = v1167;
            // *(char *)(v4 + 0x1277) = -1;
            // function_1315470(v1160, v1161);
            l.v1168 = 0_i64;
            l.v1163 = (0_i64 as u64);
            l.v1169 = l.v652;
            l.v1170 = l.v1168;
            return Some(if ((l.v1163 as i64) != 1_i64) { 645 } else { 649 });
        }
        645 => {
            l.v1171 = (0_i64 as u64);
            l.v1164 = 0_i64;
            l.v1172 = 0_i64;
            l.v1165 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1171 as i64).wrapping_rem(_d) } }) as u64);
            l.v1166 = (0_i64 as u64);
            return Some(if ((l.v1166 as i64) <= (l.v1165 as i64)) { 646 } else { 648 });
        }
        646 => {
            return Some(661);
        }
        647 => {
            return Some(648);
        }
        648 => {
            l.v1169 = 0_i64;
            l.v1173 = 0_i64;
            l.v1174 = (l.v1173.wrapping_add(1864_i64));
            // function_cf304b(v1174, v1166);
            // *(int64_t *)(v1173 + 1880) = *v655;
            // __asm_movupd_105(*(int128_t *)v1174, __asm_movupd(*v1155));
            l.v1170 = l.v1164;
            return Some(649);
        }
        649 => {
            // function_13147d0(v643, v1170);
            // function_130e130(v643, v1170, v1168, v1169);
            l.v1175 = 0_i64;
            l.v1176 = 0_i64;
            l.v1177 = 0_i64;
            l.v1178 = l.v1176;
            return Some(if (0_i64 != -2_i64) { 650 } else { 651 });
        }
        650 => {
            l.v1179 = 0_i64;
            l.v1180 = 0_i64;
            // *v1045 = v1180;
            l.v1181 = 0_i64;
            // *v634 = 9;
            l.v1182 = 0_i64;
            // *v1136 = v1179 == 0 ? (int64_t)&g288 : v1179;
            // *(int64_t *)(v4 + 3016) = v1182;
            // *v1133 = v1156;
            // *v1152 = 0x17011ca;
            // function_cd549c(v639, &g67, v1133, v1182);
            l.v1183 = (0_i64 as i32);
            l.v1184 = (0_i64 as i128);
            l.v1185 = (0_i64 as i32);
            l.v1186 = (0_i64 as i128);
            l.v1187 = (0_i64 as i32);
            l.v1188 = (0_i64 as i128);
            // *(int64_t *)(v4 + 1544) = *v1045;
            // *v1145 = (int32_t)__asm_movss(v1184);
            // *(int32_t *)(v4 + 1528) = *(int32_t *)v1180;
            // *(int32_t *)(v4 + 1532) = (int32_t)__asm_movss(v1186);
            // *v1157 = *(int32_t *)(v1162 + (int64_t)&g349 + 8);
            // *(int32_t *)(v4 + 1540) = (int32_t)__asm_movss(v1188);
            // *v1137 = v1177;
            // *v1144 = 1;
            // *(char *)(v4 + 1565) = *v1138;
            l.v1178 = 0_i64;
            // function_deab94(v643, v1178, *v644, v636);
            return Some(651);
        }
        651 => {
            l.v1189 = l.v1178;
            // function_13130d0(v643);
            l.v1190 = l.v643;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v1163 as i64).wrapping_rem(_d) } }) != 0_i64) { 652 } else { 653 });
        }
        652 => {
            // function_cf304b(v652, v1189);
            l.v1190 = l.v652;
            return Some(653);
        }
        653 => {
            l.v1160 = l.v1190;
            l.v1158 = (l.v1162.wrapping_add(72_i64));
            // *v634 = 14;
            l.v1159 = (l.v1167.wrapping_add(1_i64));
            l.v1161 = l.v1189;
            return Some(if (l.v1158 == 648_i64) { 654 } else { 660 });
        }
        654 => {
            l.v1191 = 0_i64;
            // *v634 = 9;
            // function_dea058(v636, &g349, 9, *(int64_t *)(v4 + 328), v1191, v337);
            l.v1139 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 655 } else { 657 });
        }
        655 => {
            l.v1129 = (l.v1139.wrapping_add(16_i64));
            return Some(837);
        }
        656 => {
            return Some(659);
        }
        657 => {
            l.v1192 = (l.v1139.wrapping_add(16_i64));
            // *v1192 = *(int64_t *)(v4 + 1520);
            // __asm_movupd_105(*(int128_t *)v1139, __asm_movupd(*(int128_t *)v636));
            l.v1129 = l.v1192;
            return Some(837);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(643);
        }
        661 => {
            l.v271 = 0_i64;
            l.v270 = (l.v1166 as i64);
            l.v269 = (l.v1165 as i64);
            l.v272 = l.v337;
            l.v273 = l.v1164;
            l.v274 = l.v1162;
            return Some(174);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(666);
        }
        664 => {
            return Some(372);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(667);
        }
        667 => {
            // function_13147d0(v1071, v1076);
            // function_130e130(v1071, v1076, v1078, v1077);
            l.v1193 = l.v1076;
            l.v1194 = l.a6;
            l.v1195 = l.v1071;
            l.v1196 = l.v1080;
            l.v1197 = l.v1075;
            return Some(if (0_i64 == 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(741);
        }
        669 => {
            return Some(688);
        }
        670 => {
            l.v1219 = ((l.v1082 as i64) as i128);
            l.v1200 = (l.v4.wrapping_add(96_i64));
            // *v1200 = v1081;
            l.v1220 = (l.v4.wrapping_add(416_i64));
            return Some(if (0_i64 == -1_i64) { 671 } else { 673 });
        }
        671 => {
            panic!("runtime panic");
            l.v271 = l.v1078;
            l.v270 = l.v1221;
            l.v269 = 0_i64;
            l.v272 = l.a6;
            l.v273 = l.v1080;
            l.v274 = l.v1222;
            return Some(174);
        }
        672 => {
            return Some(687);
        }
        673 => {
            l.v1223 = 0_i64;
            // *v1079 = 34;
            l.v1224 = l.v1223;
            // function_13144b0(v1224, v1071, &g143, 34);
            // function_1310d10(v1224);
            l.v1201 = (l.v4.wrapping_add(960_i64));
            // *v1079 = 23;
            l.v1202 = l.v1201;
            // function_13144b0(v1202, v1071, &g144, 23);
            // function_13120b0(v1202, v1071);
            // *(char *)(v4 + 1020) = 1;
            l.v1225 = (0_i64 as u32);
            l.v1226 = (l.v4.wrapping_add(992_i64));
            l.v1227 = 0_i64;
            l.v1228 = (l.v4.wrapping_add(48_i64));
            // *v1228 = v1227;
            // function_130e130(v1227, (int64_t)v1225, (int64_t)&g144, 23);
            // *(int64_t *)(v4 + (int64_t)&g418 + 24) = -1;
            l.v1229 = (l.v4.wrapping_add(1760_i64));
            l.v1230 = l.v1229;
            // *v1230 = 2;
            // *v1079 = 1;
            l.v1203 = (l.v4.wrapping_add(1768_i64));
            // *v1203 = 1;
            l.v1231 = (l.v4.wrapping_add(1776_i64));
            // *v1231 = -1;
            // *(char *)(v4 + 1792) = 2;
            l.v1204 = (l.v4.wrapping_add(1800_i64));
            // *(int64_t *)v1204 = 1;
            // *(int64_t *)(v4 + 1808) = -1;
            l.v1232 = (l.v4.wrapping_add(1824_i64));
            l.v1233 = l.v1232;
            // *v1233 = 2;
            l.v1234 = (l.v4.wrapping_add(1832_i64));
            // *v1234 = 1;
            l.v1235 = (l.v4.wrapping_add(1840_i64));
            // *v1235 = -1;
            l.v1236 = (l.v4.wrapping_add(1856_i64));
            l.v1237 = l.v1236;
            // *v1237 = 2;
            l.v1238 = (l.v4.wrapping_add(1864_i64));
            // *v1238 = 1;
            l.v1239 = (l.v4.wrapping_add(1872_i64));
            // *v1239 = -1;
            l.v1240 = (l.v4.wrapping_add(1888_i64));
            l.v1241 = l.v1240;
            // *v1241 = 2;
            l.v1242 = (l.v4.wrapping_add(1896_i64));
            // *v1242 = 1;
            l.v1243 = (l.v4.wrapping_add(1904_i64));
            // *v1243 = -1;
            // *(char *)(v4 + 1920) = 2;
            // *(int64_t *)(v4 + 1928) = 1;
            // *(int64_t *)(v4 + 1936) = -1;
            l.v1244 = (l.v4.wrapping_add(1952_i64));
            l.v1245 = l.v1244;
            // *v1245 = 2;
            l.v1246 = (l.v4.wrapping_add(1960_i64));
            // *v1246 = 1;
            l.v1247 = (l.v4.wrapping_add(1968_i64));
            // *v1247 = -1;
            // *(char *)(v4 + 1984) = 2;
            // *(int64_t *)(v4 + 1992) = 1;
            // *(int64_t *)(v4 + 2000) = -1;
            l.v1248 = (l.v4.wrapping_add(2016_i64));
            l.v1249 = l.v1248;
            // *v1249 = 2;
            l.v1250 = (l.v4.wrapping_add(2024_i64));
            // *v1250 = 1;
            l.v1251 = (l.v4.wrapping_add(2032_i64));
            // *v1251 = -1;
            l.v1252 = (l.v4.wrapping_add(2048_i64));
            l.v1253 = l.v1252;
            // *v1253 = 2;
            l.v1254 = (l.v4.wrapping_add(2056_i64));
            // *v1254 = 1;
            l.v1255 = (l.v4.wrapping_add(2064_i64));
            // *v1255 = -1;
            // *(char *)(v4 + 2080) = 2;
            // *(int64_t *)(v4 + 2088) = 1;
            // *(int64_t *)(v4 + 2096) = -1;
            // *(char *)(v4 + 2112) = 2;
            // *(int64_t *)(v4 + 2120) = 1;
            // *(int64_t *)(v4 + 2128) = -1;
            // *(char *)(v4 + 2144) = 2;
            // *(int64_t *)(v4 + 2152) = 1;
            // *(int64_t *)(v4 + 2160) = -1;
            l.v1256 = (l.v4.wrapping_add(2176_i64));
            l.v1257 = l.v1256;
            // *v1257 = 2;
            l.v1258 = (l.v4.wrapping_add(2184_i64));
            // *v1258 = 1;
            l.v1259 = (l.v4.wrapping_add(2192_i64));
            // *v1259 = -1;
            // *(char *)(v4 + 2208) = 2;
            // *(int64_t *)(v4 + 2216) = 0;
            // *(int64_t *)(v4 + 2224) = 2;
            l.v1260 = (l.v4.wrapping_add(2240_i64));
            l.v1261 = l.v1260;
            // *v1261 = 2;
            l.v1262 = (0_i64 as i128);
            l.v1263 = (l.v4.wrapping_add(2248_i64));
            // __asm_movupd_105(*(int128_t *)v1263, v1262);
            // *(char *)(v4 + 2272) = 2;
            // *(int64_t *)(v4 + 2280) = 1;
            // *(int64_t *)(v4 + 2288) = -1;
            // *(int64_t *)(v4 + 2353) = 0x101010101010101;
            // *(int64_t *)(v4 + 2348) = 0x101010101010101;
            // *v1224 = 0;
            l.v1264 = 0_i64;
            // *v1264 = 8;
            l.v1265 = 0_i64;
            // *v1265 = 0;
            // __asm_movupd_105(*(int128_t *)(v4 + 2304), __asm_movhpd(v1262, -0x4010000000000000));
            // *(char *)(v4 + 2370) = 0;
            // *(int32_t *)(v4 + 2361) = 0;
            // *(char *)(v4 + 2365) = 1;
            // *(int32_t *)(v4 + 2344) = 0x3f800000;
            // *(int32_t *)(v4 + 1704) = 0;
            l.v1205 = (l.v4.wrapping_add(1712_i64));
            // *(int32_t *)v1205 = 0;
            // *(int32_t *)(v4 + 1720) = 0;
            l.v1206 = (l.v4.wrapping_add(1752_i64));
            // *(int32_t *)v1206 = 0;
            // *(int64_t *)(v4 + 2320) = 0;
            // *(int64_t *)(v4 + 2336) = 0;
            // *(int32_t *)(v4 + 2366) = 0;
            // *(char *)(v4 + 3031) = -2;
            // *(int64_t *)(v4 + (int64_t)&g418 + 104) = -1;
            // function_cd6a26((int64_t *)v1260, v1223);
            // *v1261 = 2;
            // *(int64_t *)v1263 = 0;
            // *v1079 = 1;
            // *(int64_t *)(v4 + 2256) = 1;
            l.v1207 = l.v1229;
            // function_cd6a26(v1207, v1223);
            // *v1230 = 2;
            // *v1203 = 0;
            // *v1231 = (int64_t)&g15;
            // *v1079 = 8;
            l.v1266 = 0_i64;
            // *(int64_t *)v1266 = 0x40b4f50000000000;
            l.v1267 = 0_i64;
            // function_eab610(*v1224, v1267);
            // *v1079 = 1;
            // *v1224 = 1;
            // *v1264 = v1266;
            // *v1265 = 1;
            // function_cd6a26((int64_t *)v1232, v1267);
            // *v1233 = 2;
            // *v1234 = 0;
            // *v1235 = (int64_t)&g14;
            // function_cd6a26((int64_t *)v1240, v1267);
            // *v1241 = 2;
            // *v1242 = 0;
            // *v1243 = (int64_t)&g12;
            // function_cd6a26((int64_t *)v1244, v1267);
            // *v1245 = 2;
            // *v1246 = 0;
            // *v1247 = (int64_t)&g13;
            // function_cd6a26((int64_t *)v1256, v1267);
            // *v1257 = 2;
            // *v1258 = 0;
            // *v1259 = (int64_t)&g21;
            // function_cd6a26((int64_t *)v1236, v1267);
            // *v1237 = 2;
            // *v1238 = 1;
            // *v1239 = -1;
            // *(int64_t *)(v4 + 2312) = -0x4010000000000000;
            // function_cd6a26((int64_t *)v1248, v1267);
            // *v1249 = 2;
            // *v1250 = 1;
            // *v1251 = -1;
            // function_cd6a26((int64_t *)v1252, v1267);
            // *v1253 = 2;
            // *v1254 = 1;
            // *v1255 = -1;
            l.v1208 = (l.v4.wrapping_add(1504_i64));
            l.v1268 = (l.v4.wrapping_add(4704_i64));
            l.v1269 = l.v1208;
            // __asm_rep_movsb_memcpy((char *)v1268, v1269, (int64_t)"o.2");
            // *(int64_t *)(v4 + 8) = v1268;
            // *(int64_t *)(v4 + 16) = 0;
            l.v3 = 0_i64;
            l.v1270 = (l.v4.wrapping_add(3008_i64));
            l.v1209 = l.v1270;
            // function_dd40ee(*v1228, *(int64_t *)(v4 + 224), v1209, 0);
            // function_13130d0(*v1226);
            // function_cf3407(v1202);
            // *v1079 = 28;
            l.v1210 = (l.v4.wrapping_add(160_i64));
            l.v1271 = 0_i64;
            l.v1211 = l.v1268;
            // function_13144b0(v1211, v1271, &g145, 28);
            // function_13120b0(v1211, v1271);
            // *(char *)(v4 + 0x129c) = 1;
            l.v1272 = (0_i64 as u32);
            l.v1212 = 0_i64;
            // function_130e130(v1212, (int64_t)v1272, (int64_t)&g145, 28);
            // *v1079 = 9;
            l.v1273 = 0_i64;
            l.v1213 = (l.v4.wrapping_add(4160_i64));
            // function_a06f70(v1213, v1273 != 0 ? v1273 : (int64_t)&g280);
            l.v1214 = l.v1208;
            // function_13144b0(v1214, v1212, &g112, 28);
            l.v1215 = 0_i64;
            // *v1209 = v1215;
            l.v1216 = (l.v4.wrapping_add(3016_i64));
            // *v1216 = *(int64_t *)(v4 + 0x1050);
            // *v1079 = 21;
            // function_a59070(v1201, &g113, 21, v1270, 1);
            // function_cf5b55(v1214, v1202);
            // *v1079 = 2;
            // function_ef6286(v1202, function_177ccd0((char *)&g295, 2, v1220));
            // *v1269 = 0;
            l.v1217 = (l.v4.wrapping_add(3552_i64));
            l.v1274 = 0_i64;
            l.v1218 = 0_i64;
            l.v1275 = l.v1218;
            l.v1276 = 0_i64;
            // *v1275 = v1276;
            l.v594 = ((l.v1072 as i64) as i128);
            l.v43 = l.v1274;
            l.v57 = l.v1270;
            l.v35 = 1_i64;
            l.v36 = 1_i64;
            l.v10 = l.v1218;
            l.v14 = l.v1201;
            l.v22 = 1_i64;
            return Some(if (l.v1276 == 0_i64) { 674 } else { 676 });
        }
        674 => {
            return Some(244);
        }
        675 => {
            return Some(686);
        }
        676 => {
            return Some(if (0_i64 != 0_i64) { 677 } else { 679 });
        }
        677 => {
            l.v1199 = 6_i64;
            l.v1198 = 0_i64;
            return Some(825);
        }
        678 => {
            return Some(685);
        }
        679 => {
            l.v1199 = 7_i64;
            l.v1198 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 680 } else { 682 });
        }
        _ => None,
    }
}

// split-helper 18/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part17(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            l.v1199 = 6_i64;
            l.v1198 = 0_i64;
            return Some(825);
        }
        681 => {
            return Some(684);
        }
        682 => {
            return Some(825);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(687);
        }
        687 => {
            return Some(688);
        }
        688 => {
            return Some(689);
        }
        689 => {
            l.v1277 = 0_i64;
            l.v1278 = (l.v4.wrapping_add(3008_i64));
            // function_ddd0be((int64_t *)v1278, v1277, v1052);
            l.v1279 = l.v1278;
            l.v1280 = (0_i64 as i8);
            return Some(if ((l.v1280 as i64) != -1_i64) { 690 } else { 691 });
        }
        690 => {
            l.v1281 = (l.v4.wrapping_add(960_i64));
            // function_dd55d0((int64_t *)v1281, v1052);
            // function_ddd910(v1049, v1051);
            // __asm_rep_movsb_memcpy(v1050, (char *)v1281, 544);
            // function_ddd910(v1053, v1049 + v651);
            // __asm_rep_movsb_memcpy((char *)v1053, v1279, 544);
            return Some(691);
        }
        691 => {
            l.v1282 = 0_i64;
            l.v1039 = l.v1282;
            return Some(745);
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v1320 = l.v1108;
            l.v1321 = l.v1107;
            l.v1322 = 0_i64;
            // function_13130d0(v1322);
            l.v1323 = 0_i64;
            l.v1324 = (0_i64 as u64);
            l.v1325 = 0_i64;
            l.v1326 = 0_i64;
            l.v376 = ((l.v427 as i64) as i128);
            l.v60 = l.v1109;
            l.v66 = (l.v1324 as i64);
            l.v34 = l.v1321;
            l.v40 = l.v1320;
            l.v18 = l.v1106;
            l.v27 = l.v1100;
            l.v31 = l.v1325;
            return Some(if ((l.v1324 as i64) > l.v1100) { 694 } else { 738 });
        }
        694 => {
            l.v1327 = 0_i64;
            l.v1328 = (l.v1327.wrapping_add(2104_i64));
            l.v1329 = (l.v1327.wrapping_add(2112_i64));
            l.v1330 = 0_i64;
            // function_cea3ff(*v1328, v1330);
            // *v1328 = v1106;
            // *v1329 = v1105;
            return Some(if (0_i64 == 0_i64) { 695 } else { 696 });
        }
        695 => {
            // function_de83b7(v607);
            return Some(696);
        }
        696 => {
            // *v428 = 1;
            l.v1331 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 697 } else { 698 });
        }
        697 => {
            // function_cf304b(v541, v1330);
            return Some(698);
        }
        698 => {
            // function_13130d0(*v537);
            // function_cf3407(v577);
            // *v428 = 29;
            // function_13144b0(v561, v1331, &g210, 29);
            // function_13120b0(v561, v1331);
            // *(char *)(v4 + 1564) = 1;
            l.v1332 = (0_i64 as u32);
            l.v1333 = 0_i64;
            // function_130e130(v1333, (int64_t)v1332, (int64_t)&g210, 29);
            l.v1334 = l.v1326;
            l.v1335 = 0_i64;
            l.v1336 = (l.v1335.wrapping_add(1_i64));
            // *v1334 = v1336;
            l.v594 = ((l.v427 as i64) as i128);
            l.v43 = -1_i64;
            l.v57 = 0_i64;
            l.v35 = l.v1321;
            l.v36 = l.v1320;
            l.v10 = 1_i64;
            l.v14 = l.v1331;
            l.v22 = l.v1326;
            return Some(if (l.v1336 == 0_i64) { 699 } else { 701 });
        }
        699 => {
            return Some(244);
        }
        700 => {
            return Some(737);
        }
        701 => {
            l.v1337 = (l.v1335.wrapping_add(2_i64));
            // *v1334 = v1337;
            l.v594 = ((l.v427 as i64) as i128);
            l.v43 = 0_i64;
            l.v57 = -1_i64;
            l.v35 = l.v1321;
            l.v36 = l.v1320;
            l.v10 = 1_i64;
            l.v14 = l.v1331;
            l.v22 = l.v1326;
            return Some(if (l.v1337 == 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(244);
        }
        703 => {
            return Some(736);
        }
        704 => {
            l.v1338 = 0_i64;
            l.v1339 = l.v429;
            // *v1339 = (int128_t)v1338;
            // *v428 = 24;
            l.v1340 = 0_i64;
            // *(int64_t *)v1340 = 1;
            // *(int64_t *)(v1340 + 8) = 1;
            // *(int64_t *)(v1340 + 16) = v1326;
            // *v428 = 32;
            l.v1341 = 0_i64;
            // *(int64_t *)v1341 = 1;
            // *(int64_t *)(v1341 + 8) = 1;
            // *(int64_t *)(v1341 + 16) = v1326;
            // *(char *)(v1341 + 24) = *v446;
            // *v607 = 0;
            // *v609 = 0;
            l.v1342 = (l.v4.wrapping_add(4736_i64));
            // *v1342 = 0;
            // *(int16_t *)(v4 + 0x1290) = 0;
            l.v1343 = (l.v4.wrapping_add(960_i64));
            l.v1344 = (0_i64 as i128);
            l.v1345 = l.v1343;
            // __asm_movupd_105(*v1345, v1344);
            // *(int64_t *)(v4 + 976) = v1340;
            // *(int64_t *)(v4 + 984) = (int64_t)&g325;
            l.v1346 = (l.v4.wrapping_add(992_i64));
            // *v1346 = v1341;
            // *(int64_t *)(v4 + 1000) = (int64_t)&g326;
            // *(int16_t *)(v4 + 1008) = 0;
            // function_de7dd3(v1333, v1345);
            // function_de8343(v607);
            // function_13130d0(v1333);
            // function_cf3407(v561);
            // *v428 = 1;
            // function_de7955(v1331, 1);
            // *v428 = 29;
            // function_13144b0(v577, v1331, &g211, 29);
            // function_13120b0(v577, v1331);
            // *v535 = 1;
            l.v1347 = 0_i64;
            // function_130e130(v1347, (int64_t)*v536, (int64_t)&g211, 29);
            // *v428 = 27;
            l.v1348 = (l.v4.wrapping_add(296_i64));
            // *v1348 = v1347;
            // function_13144b0(v540, v1347, &g190, 27);
            // function_13120b0(v540, v1347);
            // *(char *)(v4 + 0x107c) = 1;
            l.v1349 = (0_i64 as u32);
            l.v1350 = 0_i64;
            // *v596 = v1350;
            // function_130e130(v1350, (int64_t)v1349, (int64_t)&g190, 27);
            l.v1351 = 0_i64;
            l.v1352 = (l.v1351.wrapping_add(4248_i64));
            l.v1353 = (l.v4.wrapping_add(200_i64));
            // *v1353 = v1352;
            // unsigned char v1354 = *(char *)(v1351 + 163);
            l.v1355 = (l.v4.wrapping_add(160_i64));
            // *v1355 = v1354;
            l.v1356 = (l.v4.wrapping_add(208_i64));
            // *v1356 = v1351 + 0x10f8;
            l.v1357 = 0_i64;
            l.v1358 = l.v1320;
            l.v1359 = l.v1331;
            l.v1360 = l.v1326;
            return Some(if (l.v1357 == 0_i64) { 705 } else { 707 });
        }
        705 => {
            return Some(178);
        }
        706 => {
            return Some(735);
        }
        707 => {
            l.v1361 = l.v445;
            l.v1362 = l.v429;
            l.v1363 = l.v541;
            l.v1364 = l.v436;
            l.v1365 = 0_i64;
            l.v1366 = 0_i64;
            l.v1367 = l.v1366;
            l.v1368 = l.v1366;
            l.v1369 = l.v539;
            l.v1370 = l.v559;
            l.v1371 = (l.v4.wrapping_add(1520_i64));
            l.v1372 = (l.v4.wrapping_add(3008_i64));
            l.v1373 = l.v1372;
            l.v1374 = 0_i64;
            l.v1375 = l.v1372;
            l.v1376 = l.v1343;
            l.v1377 = l.v543;
            l.v1378 = (l.v4.wrapping_add(456_i64));
            l.v1379 = l.v579;
            l.v1380 = l.v559;
            l.v1381 = (l.v4.wrapping_add(528_i64));
            l.v1382 = l.v543;
            l.v1383 = l.v538;
            l.v1384 = l.v1365;
            l.v1385 = l.v1326;
            l.v1386 = 0_i64;
            l.v1387 = l.v1331;
            l.v1388 = l.v1320;
            l.v1389 = l.v1321;
            l.v1390 = l.v543;
            l.v1391 = 0_i64;
            l.v1392 = l.v1357;
            l.v1393 = ((l.v427 as i64) as i128);
            l.v1394 = ((l.v1344 as i64) as i128);
            return Some(708);
        }
        708 => {
            return Some(if true { 709 } else { 733 });
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v1399 = ((l.v1394 as i64) as i128);
            l.v1400 = ((l.v1393 as i64) as i128);
            l.v1397 = l.v1391;
            l.v1401 = l.v1390;
            l.v1395 = l.v1389;
            l.v1402 = l.v1388;
            l.v1403 = l.v1387;
            l.v1404 = l.v1386;
            l.v1405 = l.v1385;
            // *v1361 = v1392;
            l.v1406 = (0_i64 as i8);
            // unsigned char v1407 = *v441;
            // *v1362 = (int32_t)v1407;
            return Some(if ((l.v1406 as i64) == 0_i64) { 711 } else { 717 });
        }
        711 => {
            // *v1364 = 0;
            l.v1414 = 0_i64;
            l.v1415 = (l.v1404.wrapping_add(24_i64));
            return Some(if (0_i64 == -1_i64) { 712 } else { 713 });
        }
        712 => {
            // function_a32770((int64_t *)v1414);
            l.v1420 = (0_i64 as i128);
            // __asm_ucomisd(v1420, v1399);
            l.v1419 = ((l.v1420 as i64) as i128);
            l.v1418 = l.v1401;
            l.v1416 = l.v1405;
            l.v1417 = 0_i64;
            return Some(716);
        }
        713 => {
            l.v1421 = l.v1414;
            l.v1422 = 0_i64;
            // function_a32770(v1421);
            l.v1423 = 0_i64;
            l.v1419 = ((l.v1400 as i64) as i128);
            l.v1418 = l.v1365;
            l.v1416 = l.v1423;
            l.v1417 = 0_i64;
            return Some(if (l.v1422 == 0_i64) { 714 } else { 715 });
        }
        714 => {
            l.v1424 = (0_i64 as i128);
            // __asm_ucomisd(v1424, v1399);
            l.v1419 = ((l.v1424 as i64) as i128);
            l.v1418 = l.v1365;
            l.v1416 = l.v1423;
            l.v1417 = 0_i64;
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v1425 = 0_i64;
            l.v1413 = ((l.v1419 as i64) as i128);
            l.v1411 = 0_i64;
            l.v1412 = l.v1418;
            l.v1408 = (0_i64 as i8);
            l.v1409 = l.v1417;
            l.v1410 = l.v1416;
            return Some(720);
        }
        717 => {
            l.v1426 = (l.v1404.wrapping_add(24_i64));
            l.v1427 = 0_i64;
            // *v437 = __asm_movsd_95(v1399);
            l.v1428 = 0_i64;
            l.v1429 = ((l.v1400 as i64) as i128);
            l.v1430 = 0_i64;
            return Some(if (l.v1427 == 1_i64) { 718 } else { 719 });
        }
        718 => {
            l.v1431 = (0_i64 as i128);
            l.v1432 = (0_i64 as i128);
            l.v1429 = (0_i64 as i128);
            l.v1430 = 0_i64;
            return Some(719);
        }
        719 => {
            // *v1363 = -1;
            l.v1413 = ((l.v1429 as i64) as i128);
            l.v1411 = l.v1428;
            l.v1412 = l.v1401;
            l.v1408 = ((l.v1406 as i64) as i8);
            l.v1409 = l.v1430;
            l.v1410 = l.v1405;
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part18(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l.v1433 = l.v1410;
            l.v1434 = l.v1409;
            // v1435 = v1408;
            l.v1436 = l.v1412;
            l.v1396 = l.v1411;
            l.v1398 = ((l.v1413 as i64) as i128);
            l.v1437 = l.v1433;
            l.v1438 = 0_i64;
            // *v1437 = v1438;
            return Some(if (l.v1438 == 0_i64) { 721 } else { 723 });
        }
        721 => {
            return Some(733);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l.v1439 = l.v1436;
            // function_cedf24(v1439, *v435 + 88);
            // *(int64_t *)(v4 + (int64_t)&g419) = 1;
            // *(int64_t *)(v4 + (int64_t)&g420) = -1;
            // *v1367 = 2;
            // function_cebbd7((int64_t *)(v4 + (int64_t)&g455), v1439, v1368);
            return Some(if (0_i64 == 0_i64) { 724 } else { 730 });
        }
        724 => {
            l.v1440 = 0_i64;
            return Some(if (l.v1440 == 0_i64) { 725 } else { 727 });
        }
        725 => {
            // *v595 = 0;
            return Some(180);
        }
        726 => {
            return Some(729);
        }
        727 => {
            // *v595 = *(int64_t *)(v1440 + 64);
            // *v1369 = __asm_movsd_95(__asm_movsd(*(int64_t *)(v1440 + 72)));
            return Some(180);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(732);
        }
        730 => {
            // *v595 = 0;
            return Some(180);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(708);
        }
        733 => {
            l.v594 = ((l.v1398 as i64) as i128);
            l.v43 = l.v1396;
            l.v57 = l.v1397;
            l.v35 = l.v1395;
            l.v36 = l.v1402;
            l.v10 = 0_i64;
            l.v14 = l.v1434;
            l.v22 = l.v1433;
            return Some(244);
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
            return Some(740);
        }
        738 => {
            return Some(439);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            // function_13130d0(v1195);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v1196.wrapping_rem(_d) } }) != 0_i64) { 742 } else { 743 });
        }
        742 => {
            // function_cf304b(v4 + (int64_t)&g456, v1193);
            return Some(743);
        }
        743 => {
            // function_13130d0(*(int64_t *)(v4 + 552));
            // function_cf3407((int64_t *)(v4 + 520));
            // function_13130d0(*(int64_t *)(v4 + 480));
            // function_cf3407((int64_t *)(v4 + 448));
            l.v1441 = 0_i64;
            l.v471 = (l.v1441.wrapping_add(72_i64));
            l.v469 = l.v1441;
            l.v474 = l.v1194;
            l.v475 = l.v1196;
            l.v476 = l.v1197;
            return Some(374);
        }
        744 => {
            return Some(745);
        }
        745 => {
            l.v1283 = (l.v4.wrapping_add(960_i64));
            l.v1284 = l.v1283;
            // function_ddd0b1(v1284, v1053);
            l.v1285 = l.v1283;
            return Some(if (0_i64 == -1_i64) { 746 } else { 747 });
        }
        746 => {
            // function_de83b7(v645);
            l.v1128 = 0_i64;
            l.v1124 = 1_i64;
            l.v1123 = l.a6;
            l.v1286 = l.v1283;
            return Some(748);
        }
        747 => {
            l.v1287 = (l.v4.wrapping_add(3008_i64));
            // __asm_rep_movsb_memcpy(v1287, v1285, 544);
            l.v1288 = (l.v4.wrapping_add(6288_i64));
            // __asm_rep_movsb_memcpy((char *)v1288, v639, (int64_t)"o.2");
            l.v1289 = 0_i64;
            l.v1290 = (l.v4.wrapping_add(6544_i64));
            // function_d1efe9((int64_t *)v1290, v1288 + v1289);
            // __asm_rep_movsb_memcpy((char *)v1290, v1287, 544);
            // *(char *)(v4 + 983) = -2;
            l.v1291 = 0_i64;
            l.v1292 = (l.v4.wrapping_add(216_i64));
            // *v1292 = v1291;
            l.v1293 = 0_i64;
            l.v1294 = (l.v4.wrapping_add(192_i64));
            // *v1294 = v1293;
            l.v1295 = 0_i64;
            l.v1296 = 0_i64;
            l.v1297 = (l.v4.wrapping_add(184_i64));
            // *v1297 = v1296;
            l.v1298 = (0_i64 as i128);
            l.v1299 = 0_i64;
            // __asm_movupd_105(*(int128_t *)(v4 + 16), v1298);
            // *v631 = v1288;
            l.v3 = 0_i64;
            // function_dd40ee(v648, v1299, v1284, v1295);
            // function_d1efe9(v1052, v1299);
            // function_d1ebee(*(int64_t *)(v4 + 2968));
            // function_d1ebf8(v1299);
            // function_cf5237(*v1292, *v1294);
            // function_3f795d(*(int64_t *)(v4 + 2376), *v1297);
            l.v1128 = l.v1295;
            l.v1124 = 0_i64;
            l.v1123 = l.v1296;
            l.v1286 = l.v636;
            return Some(748);
        }
        748 => {
            l.v1038 = l.v1286;
            return Some(634);
        }
        749 => {
            return Some(750);
        }
        750 => {
            l.v1300 = (l.v4.wrapping_add(3008_i64));
            // function_ddd0be((int64_t *)v1300, *(int64_t *)(v4 + 2968), v1115);
            l.v1301 = l.v1300;
            return Some(if (0_i64 == -1_i64) { 751 } else { 752 });
        }
        751 => {
            l.v1110 = (l.v1106.wrapping_add(544_i64));
            return Some(753);
        }
        752 => {
            l.v1302 = (l.v4.wrapping_add(960_i64));
            // function_dd55d0((int64_t *)v1302, v1115);
            // function_ddd910(v1106, v1114);
            // __asm_rep_movsb_memcpy(v1113, (char *)v1302, 544);
            l.v1303 = (l.v1106.wrapping_add(544_i64));
            // function_ddd910(v1303, v1106 + v542);
            // __asm_rep_movsb_memcpy((char *)v1303, v1301, 544);
            l.v1110 = l.v1303;
            return Some(753);
        }
        753 => {
            return Some(775);
        }
        754 => {
            return Some(755);
        }
        755 => {
            l.v1620 = l.v827;
            l.v1446 = l.v856;
            l.v1621 = l.v831;
            l.v1622 = l.v853;
            l.v1557 = ((l.v855 as i64) as i128);
            // *(int32_t *)v837 = v852;
            // function_13147d0(v1446, v1621);
            l.v1448 = (l.v1446.wrapping_add(72_i64));
            l.v1623 = 0_i64;
            l.v1624 = (0_i64 as u64);
            l.v315 = ((l.v286 as i64) as i128);
            l.v316 = l.v1622;
            l.v317 = (l.v1624 as i64);
            l.v318 = 1_i64;
            l.v319 = l.v276;
            l.v320 = l.v851;
            l.v321 = l.v854;
            l.v322 = l.v1620;
            return Some(if ((l.v1624 as i64) > l.v1620) { 756 } else { 772 });
        }
        756 => {
            l.v1451 = (l.v4.wrapping_add(312_i64));
            // *v1451 = v1620;
            l.v1456 = 0_i64;
            l.v1625 = 0_i64;
            l.v1626 = 0_i64;
            // *(int64_t *)(v1625 + 2104) = 0;
            l.v1627 = l.v1626;
            l.v1628 = 0_i64;
            return Some(if (l.v1626 == 0_i64) { 757 } else { 758 });
        }
        757 => {
            // *v302 = 1;
            l.v1627 = 0_i64;
            l.v1628 = 0_i64;
            return Some(758);
        }
        758 => {
            l.v1452 = l.v1627;
            // function_130e130(v1446, v1621, v850, v1622);
            l.v1460 = (l.v4.wrapping_add(256_i64));
            // *v1460 = v1628;
            l.v1629 = 0_i64;
            l.v1630 = 0_i64;
            l.v1631 = 0_i64;
            l.v1454 = ((l.v1557 as i64) as i128);
            l.v1445 = l.v276;
            l.v1443 = l.v1631;
            return Some(if (l.v1629 == 0_i64) { 759 } else { 761 });
        }
        759 => {
            return Some(780);
        }
        _ => None,
    }
}

// split-helper 20/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part19(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(771);
        }
        761 => {
            l.v1571 = (l.v4.wrapping_add(208_i64));
            // *v1571 = (char)(v1629 == 0x3a709d136d6d6701 == v1630 == 0x7273b593a4dc7ca9);
            l.v1560 = l.v859;
            // __asm_rep_movsb_memcpy(v1560, (char *)v845, (int64_t)&g417);
            l.v1549 = l.v1452;
            l.v1547 = (l.v4.wrapping_add(2424_i64));
            l.v1543 = l.v1547;
            return Some(if (0_i64 != 0_i64) { 762 } else { 764 });
        }
        762 => {
            return Some(827);
        }
        763 => {
            return Some(770);
        }
        764 => {
            l.v1632 = (l.v1452.wrapping_add(544_i64));
            l.v1545 = l.v1632;
            l.v1546 = l.v1631;
            return Some(if (0_i64 != -1_i64) { 765 } else { 767 });
        }
        765 => {
            return Some(832);
        }
        766 => {
            return Some(769);
        }
        767 => {
            return Some(827);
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
            return Some(774);
        }
        772 => {
            return Some(372);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(775);
        }
        775 => {
            l.v1304 = (l.v4.wrapping_add(960_i64));
            l.v1305 = l.v1304;
            // function_ddd0b1(v1305, v1110);
            l.v1306 = l.v1304;
            return Some(if (0_i64 == -1_i64) { 776 } else { 777 });
        }
        776 => {
            // function_de83b7(v561);
            l.v1109 = 0_i64;
            l.v1107 = 1_i64;
            l.v1108 = l.v425;
            return Some(778);
        }
        777 => {
            l.v1307 = (l.v4.wrapping_add(3008_i64));
            // __asm_rep_movsb_memcpy(v1307, v1306, 544);
            l.v1308 = (l.v4.wrapping_add(8032_i64));
            // __asm_rep_movsb_memcpy((char *)v1308, v1112, (int64_t)"o.2");
            l.v1309 = 0_i64;
            l.v1310 = (l.v4.wrapping_add(8288_i64));
            // function_d1efe9((int64_t *)v1310, v1308 + v1309);
            // __asm_rep_movsb_memcpy((char *)v1310, v1307, 544);
            // *(char *)(v4 + 983) = -2;
            l.v1311 = 0_i64;
            l.v1312 = (l.v4.wrapping_add(160_i64));
            // *v1312 = v1311;
            l.v1313 = 0_i64;
            l.v1314 = (l.v4.wrapping_add(200_i64));
            // *v1314 = v1313;
            l.v1315 = 0_i64;
            l.v1316 = 0_i64;
            l.v1317 = (l.v4.wrapping_add(208_i64));
            // *v1317 = v1316;
            l.v1318 = (0_i64 as i128);
            l.v1319 = 0_i64;
            // *(int128_t *)(v4 + 16) = (int128_t)__asm_movdqu_93(v1318);
            // *v448 = v1308;
            l.v3 = 0_i64;
            // function_dd40ee(*v595, v1319, v1305, v1315);
            // function_d1efe9(v1115, v1319);
            // function_d1ebee(*(int64_t *)(v4 + 2968));
            // function_d1ebf8(v1319);
            // function_cf5237(*v1312, *v1314);
            // function_3f795d(*(int64_t *)(v4 + 2376), *v1317);
            l.v1109 = l.v1315;
            l.v1107 = 0_i64;
            l.v1108 = l.v1316;
            return Some(778);
        }
        778 => {
            return Some(693);
        }
        779 => {
            return Some(780);
        }
        780 => {
            l.v1442 = l.v1443;
            l.v1444 = l.v1445;
            // function_13130d0(v1446);
            l.v1447 = 0_i64;
            l.v1449 = (0_i64 as u64);
            l.v1450 = (0_i64 as u64);
            l.v271 = l.v1446;
            l.v270 = (l.v1449 as i64);
            l.v269 = (l.v1450 as i64);
            l.v272 = l.v1444;
            l.v273 = l.v1452;
            l.v274 = l.v1442;
            return Some(if ((l.v1449 as i64) > (l.v1450 as i64)) { 781 } else { 822 });
        }
        781 => {
            l.v1453 = ((l.v1454 as i64) as i128);
            l.v1455 = 0_i64;
            l.v1457 = (l.v1455.wrapping_add(2104_i64));
            l.v1458 = (l.v1455.wrapping_add(2112_i64));
            l.v1459 = 0_i64;
            // function_cea3ff(*v1457, v1459);
            // *v1457 = v1452;
            // *v1458 = *v1460;
            return Some(if (l.v1442 == 0_i64) { 782 } else { 783 });
        }
        782 => {
            // function_de83b7(v846);
            return Some(783);
        }
        783 => {
            l.v1461 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 784 } else { 785 });
        }
        784 => {
            // function_cf304b(v843, v1459);
            return Some(785);
        }
        785 => {
            // function_cd6a26(v842, v1459);
            // function_13130d0(*v835);
            // function_cf3407(v834);
            // *v302 = 36;
            // function_13144b0(v863, v1461, &g236, 36);
            // function_1310d10(v863);
            // *v302 = 33;
            // function_13144b0(v841, v1461, &g237, 33);
            // function_13120b0(v841, v1461);
            // *(char *)(v4 + 0x107c) = 1;
            l.v1462 = (0_i64 as u32);
            l.v1463 = 0_i64;
            // function_130e130(v1463, (int64_t)v1462, (int64_t)&g237, 33);
            // *v302 = 31;
            // *v838 = v1463;
            // function_13144b0(v863, v1463, &g198, 31);
            l.v1464 = 0_i64;
            // function_cf36ee(v859, *(int64_t *)(v1464 + 24), *(int64_t *)(v1464 + 32));
            l.v1465 = (l.v4.wrapping_add(3008_i64));
            // *v302 = 24;
            l.v1466 = l.v1465;
            // function_13144b0(v1466, v1463, &g199, 24);
            // function_13120b0(v1466, v1463);
            // *(char *)(v4 + 3068) = 1;
            l.v1467 = (0_i64 as u32);
            l.v1468 = 0_i64;
            // function_130e130(v1468, (int64_t)v1467, (int64_t)&g199, 24);
            // *v302 = 13;
            // function_dd3c6f(v846, &g135, 13, 24);
            l.v1469 = (l.v4.wrapping_add(120_i64));
            // *v863 = v845;
            // *v862 = 0x15ebab2;
            l.v1470 = (l.v4.wrapping_add(1520_i64));
            // *v1470 = *v1469 + 24;
            l.v1471 = (l.v4.wrapping_add(1528_i64));
            // *(int64_t *)v1471 = 0x15ebab2;
            l.v1472 = (l.v4.wrapping_add(960_i64));
            // function_cd549c((char *)v1472, &g61, v863, 0x15ebab2);
            // function_3f795d(*v846, *v847);
            l.v1473 = l.v1472;
            // function_cf5b9a(v1468, v1473);
            // *v302 = 24;
            // function_13144b0(v1473, v1468, &g166, 24);
            // *v1469 = *(int64_t *)(v1464 + 72);
            // *v836 = *(int64_t *)(v1464 + 80);
            // function_13120b0(v1473, v1468);
            // *(char *)(v4 + 1020) = 1;
            l.v1474 = (0_i64 as u32);
            l.v1475 = (l.v4.wrapping_add(992_i64));
            l.v1476 = l.v1475;
            l.v1477 = 0_i64;
            // function_130e130(v1477, (int64_t)v1474, (int64_t)&g166, 24);
            // *v302 = 32;
            // function_13144b0(v863, v1477, (int64_t *)"img.frvr-main-menu-trophies-icon./img/frvr-ui/ticket-outline.svg.frvr-lboard-end-screen__conten...
            // *v302 = 24;
            // function_1314c60(v845, v859, &g131, 24);
            // function_1310d10(v846);
            // *v302 = 33;
            // function_13144b0(v863, v1477, &g132, 33);
            l.v1478 = 0_i64;
            // function_cf36ee(v859, v1478, *v836);
            // function_13130d0(v1477);
            // function_cf3407(v1473);
            // function_13130d0(v1468);
            // function_cf3407(v1466);
            // function_13130d0(*v838);
            // function_cf3407(v841);
            // *v302 = 14;
            l.v1479 = ((l.v1453 as i64) as i128);
            return Some(if (l.v295 != 0_i64) { 786 } else { 808 });
        }
        786 => {
            l.v1480 = l.v845;
            l.v1481 = l.v1471;
            l.v1482 = 0_i64;
            l.v1483 = 0_i64;
            l.v1484 = l.v295;
            // *v838 = v1482;
            // *v846 = v1482;
            // *(char *)(v4 + 0x1277) = -1;
            // function_1315470(v839, v1478);
            l.v1485 = 0_i64;
            l.v1486 = 0_i64;
            l.v1487 = (0_i64 as u64);
            l.v1488 = ((l.v1453 as i64) as i128);
            l.v1489 = l.v845;
            l.v1490 = l.v1485;
            return Some(if ((l.v1487 as i64) != 1_i64) { 787 } else { 791 });
        }
        787 => {
            l.v1491 = (0_i64 as u64);
            l.v1492 = 0_i64;
            l.v1493 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1491 as i64).wrapping_rem(_d) } }) as u64);
            l.v1494 = (0_i64 as u64);
            l.v271 = l.v1483;
            l.v270 = (l.v1494 as i64);
            l.v269 = (l.v1493 as i64);
            l.v272 = l.v1444;
            l.v273 = l.v1484;
            l.v274 = l.v1485;
            return Some(if ((l.v1494 as i64) <= (l.v1493 as i64)) { 788 } else { 790 });
        }
        788 => {
            return Some(174);
        }
        789 => {
            return Some(790);
        }
        790 => {
            l.v1489 = 0_i64;
            l.v1495 = 0_i64;
            l.v1496 = (l.v1495.wrapping_add(1864_i64));
            // function_cf304b(v1496, v1494);
            // *(int64_t *)(v1495 + 1880) = *v848;
            l.v1488 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v1496, v1488);
            l.v1490 = 0_i64;
            return Some(791);
        }
        791 => {
            l.v1497 = 0_i64;
            // function_13147d0(v1497, v1490);
            // function_130e130(v1497, v1490, v1485, v1489);
            l.v1498 = 0_i64;
            l.v1499 = 0_i64;
            l.v1500 = 0_i64;
            l.v1501 = 0_i64;
            l.v1502 = 0_i64;
            l.v1503 = ((l.v1488 as i64) as i128);
            l.v1504 = l.v1500;
            return Some(if (0_i64 != -2_i64) { 792 } else { 793 });
        }
        792 => {
            l.v1503 = (0_i64 as i128);
            l.v1505 = (0_i64 as i128);
            l.v1506 = (0_i64 as i128);
            // *v863 = -1;
            // *(int64_t *)(v4 + 1544) = v1483;
            // *(int32_t *)(v4 + 1560) = (int32_t)__asm_movss(v1503);
            // *v1481 = *(int32_t *)v1483;
            // *(int32_t *)(v4 + 1532) = (int32_t)__asm_movss(v1505);
            // *(int32_t *)(v4 + 1536) = *(int32_t *)(v1483 + 8);
            // *(int32_t *)(v4 + 1540) = (int32_t)__asm_movss(v1506);
            // *(int64_t *)(v4 + 1552) = v1502;
            // *(char *)(v4 + 1564) = 0;
            // *(char *)(v4 + 1565) = *(char *)(*v864 + 120) + 1;
            l.v1504 = 0_i64;
            // function_deab94(v1497, v1504, *v840, v859);
            return Some(793);
        }
        793 => {
            l.v1507 = l.v1504;
            l.v1508 = ((l.v1503 as i64) as i128);
            // function_13130d0(v1497);
            l.v1509 = l.v1497;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v1487 as i64).wrapping_rem(_d) } }) != 0_i64) { 794 } else { 795 });
        }
        794 => {
            // function_cf304b(v845, v1507);
            l.v1509 = l.v845;
            return Some(795);
        }
        795 => {
            l.v1510 = l.v1509;
            l.v1511 = (l.v1484.wrapping_sub(72_i64));
            // *v302 = 14;
            l.v1482 = (l.v1501.wrapping_add(1_i64));
            l.v1512 = l.v1507;
            l.v1513 = (l.v1483.wrapping_add(72_i64));
            l.v1479 = ((l.v1508 as i64) as i128);
            return Some(796);
        }
        796 => {
            return Some(if (l.v1511 != 0_i64) { 797 } else { 807 });
        }
        797 => {
            l.v1483 = l.v1513;
            l.v1484 = l.v1511;
            // *v838 = v1482;
            // *v846 = v1482;
            // *(char *)(v4 + 0x1277) = -1;
            // function_1315470(v1510, v1512);
            l.v1485 = 0_i64;
            l.v1486 = 0_i64;
            l.v1487 = (0_i64 as u64);
            l.v1488 = ((l.v1508 as i64) as i128);
            l.v1489 = l.v845;
            l.v1490 = l.v1485;
            return Some(if ((l.v1487 as i64) != 1_i64) { 798 } else { 802 });
        }
        798 => {
            l.v1491 = (0_i64 as u64);
            l.v1492 = 0_i64;
            l.v1493 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1491 as i64).wrapping_rem(_d) } }) as u64);
            l.v1494 = (0_i64 as u64);
            l.v271 = l.v1483;
            l.v270 = (l.v1494 as i64);
            l.v269 = (l.v1493 as i64);
            l.v272 = l.v1444;
            l.v273 = l.v1484;
            l.v274 = l.v1485;
            return Some(if ((l.v1494 as i64) <= (l.v1493 as i64)) { 799 } else { 801 });
        }
        799 => {
            return Some(174);
        }
        _ => None,
    }
}

// split-helper 21/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part20(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            l.v1489 = 0_i64;
            l.v1495 = 0_i64;
            l.v1496 = (l.v1495.wrapping_add(1864_i64));
            // function_cf304b(v1496, v1494);
            // *(int64_t *)(v1495 + 1880) = *v848;
            l.v1488 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v1496, v1488);
            l.v1490 = 0_i64;
            return Some(802);
        }
        802 => {
            l.v1497 = 0_i64;
            // function_13147d0(v1497, v1490);
            // function_130e130(v1497, v1490, v1485, v1489);
            l.v1498 = 0_i64;
            l.v1499 = 0_i64;
            l.v1500 = 0_i64;
            l.v1501 = 0_i64;
            l.v1502 = 0_i64;
            l.v1503 = ((l.v1488 as i64) as i128);
            l.v1504 = l.v1500;
            return Some(if (0_i64 != -2_i64) { 803 } else { 804 });
        }
        803 => {
            l.v1503 = (0_i64 as i128);
            l.v1505 = (0_i64 as i128);
            l.v1506 = (0_i64 as i128);
            // *v863 = -1;
            // *(int64_t *)(v4 + 1544) = v1483;
            // *(int32_t *)(v4 + 1560) = (int32_t)__asm_movss(v1503);
            // *v1481 = *(int32_t *)v1483;
            // *(int32_t *)(v4 + 1532) = (int32_t)__asm_movss(v1505);
            // *(int32_t *)(v4 + 1536) = *(int32_t *)(v1483 + 8);
            // *(int32_t *)(v4 + 1540) = (int32_t)__asm_movss(v1506);
            // *(int64_t *)(v4 + 1552) = v1502;
            // *(char *)(v4 + 1564) = 0;
            // *(char *)(v4 + 1565) = *(char *)(*v864 + 120) + 1;
            l.v1504 = 0_i64;
            // function_deab94(v1497, v1504, *v840, v859);
            return Some(804);
        }
        804 => {
            l.v1507 = l.v1504;
            l.v1508 = ((l.v1503 as i64) as i128);
            // function_13130d0(v1497);
            l.v1509 = l.v1497;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v1487 as i64).wrapping_rem(_d) } }) != 0_i64) { 805 } else { 806 });
        }
        805 => {
            // function_cf304b(v845, v1507);
            l.v1509 = l.v845;
            return Some(806);
        }
        806 => {
            l.v1510 = l.v1509;
            l.v1511 = (l.v1484.wrapping_sub(72_i64));
            // *v302 = 14;
            l.v1482 = (l.v1501.wrapping_add(1_i64));
            l.v1512 = l.v1507;
            l.v1513 = (l.v1483.wrapping_add(72_i64));
            l.v1479 = ((l.v1508 as i64) as i128);
            return Some(796);
        }
        807 => {
            return Some(808);
        }
        808 => {
            l.v1514 = 0_i64;
            l.v1515 = 0_i64;
            // function_dea058(v859, (int64_t *)*v297, *v278, v1514, v1515, v1444);
            l.v1516 = 0_i64;
            l.v1517 = ((l.v1479 as i64) as i128);
            return Some(if (0_i64 == 1_i64) { 809 } else { 810 });
        }
        809 => {
            // *(int64_t *)(v1516 + 16) = *v1470;
            l.v1517 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)v1516, v1517);
            return Some(810);
        }
        810 => {
            l.v1518 = ((l.v1517 as i64) as i128);
            // unsigned char v1519 = *(char *)v1516;
            l.v1520 = 0_i64;
            // *v302 = -1;
            l.v1521 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 811 } else { 812 });
        }
        811 => {
            // *v864 = __asm_movsd_95(__asm_movsd(*(int64_t *)(v1516 + 16)));
            l.v1522 = (0_i64 as i128);
            return Some(813);
        }
        812 => {
            // *v864 = __asm_movsd_95(__asm_xorpd(v1518, v1518));
            l.v1522 = (0_i64 as i128);
            return Some(813);
        }
        813 => {
            l.v1523 = 0_i64;
            // *v838 = v1523;
            // function_dea2db(__asm_movsd(v1523));
            l.v1524 = 0_i64;
            // *v838 = v1524;
            l.v1525 = (0_i64 as i128);
            // *v838 = __asm_movsd_95(v1525);
            // __asm_ucomisd(__asm_movsd(*v838), __asm_xorpd(v1525, v1525));
            l.v1526 = (0_i64 as i128);
            l.v1527 = -1_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 814 } else { 815 });
        }
        814 => {
            // *v302 = 1;
            // function_a53cb0(v859, 1, v1526);
            // *v846 = v859;
            // *v847 = 0x15ebab2;
            l.v1528 = (l.v4.wrapping_add(416_i64));
            // function_cd549c((char *)v1528, &g64, v846, v1516);
            // function_3f795d(*v863, *v862);
            l.v1527 = 0_i64;
            return Some(815);
        }
        815 => {
            l.v1529 = (l.v4.wrapping_add(984_i64));
            // function_cf5237(*v1529, *v1476);
            // *v1529 = v1527;
            // __asm_movups_92(*(int128_t *)v1475, __asm_movups(*(int128_t *)(v4 + 424)));
            l.v1530 = (0_i64 as i128);
            // function_dea43c(v1530);
            l.v1531 = (0_i64 as i128);
            // __asm_ucomisd(v1531, __asm_xorpd(v1530, v1530));
            l.v1532 = -1_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 816 } else { 817 });
        }
        816 => {
            l.v1533 = (0_i64 as i128);
            // *v302 = 1;
            // function_a53cb0(v859, 1, v1533);
            // *v1466 = v859;
            // *(int64_t *)(v4 + 3016) = 0x15ebab2;
            l.v1534 = (l.v4.wrapping_add(376_i64));
            // function_cd549c((char *)v1534, &g64, v1466, v1516);
            // function_3f795d(*v863, *v862);
            l.v1532 = 0_i64;
            return Some(817);
        }
        817 => {
            l.v1535 = (l.v4.wrapping_add(4736_i64));
            // function_cf5237(*v849, *(int64_t *)v1535);
            // *v849 = v1532;
            // __asm_movupd_105(*(int128_t *)v1535, __asm_movupd(*(int128_t *)(v4 + 384)));
            // function_dea52a(v859, v1521);
            l.v1536 = 0_i64;
            // function_dea59f(v1536, *(char *)(*v840 + 162), v1472, v845, v859);
            // function_dea806(v859);
            // *v302 = 26;
            // function_13144b0(v863, v1536, &g238, 26);
            // function_30da80(v1466, *(int64_t *)(v1521 + 40), *(int64_t *)(v1521 + 48), 26, v859);
            return Some(if (0_i64 == -1_i64) { 818 } else { 819 });
        }
        818 => {
            // *v841 = 0;
            // *(int64_t *)(v4 + 0x1048) = 1;
            // *(int64_t *)(v4 + 0x1050) = 0;
            return Some(820);
        }
        819 => {
            // *(int64_t *)(v4 + 0x1050) = *(int64_t *)(v4 + 3024);
            l.v1537 = 0_i64;
            // *(int128_t *)v839 = (int128_t)v1537;
            return Some(820);
        }
        820 => {
            // function_cf5b55(v863, v841);
            // function_dea806(v845);
            // function_dea806(v1472);
            // function_13130d0(*v867);
            // function_cf3407(v866);
            // function_de97af(v865);
            l.v869 = ((l.v1531 as i64) as i128);
            l.v832 = 26_i64;
            l.v829 = l.v859;
            l.v830 = l.v1444;
            l.v825 = l.v1520;
            l.v826 = l.v1520;
            l.v828 = 0_i64;
            return Some(568);
        }
        821 => {
            return Some(824);
        }
        822 => {
            return Some(174);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            // *v1202 = (int64_t)&g291;
            // *(int64_t *)(v4 + 968) = 10;
            // *(int64_t *)(v4 + 976) = v1198;
            // *(int64_t *)(v4 + 984) = v1199;
            // *v1079 = 56;
            l.v1538 = 0_i64;
            // *v1079 = 1;
            // *(int64_t *)v1538 = 1;
            // *(int64_t *)(v1538 + 8) = 1;
            l.v1539 = (0_i64 as i128);
            l.v1540 = (0_i64 as i128);
            // __asm_movupd_105(*(int128_t *)(v1538 + 16), v1539);
            // __asm_movupd_105(*(int128_t *)(v1538 + 32), v1540);
            // *(int64_t *)(v1538 + 48) = v1218;
            // *(int64_t *)(v4 + 1728) = (int64_t)&g115;
            // *(int64_t *)(v4 + 1736) = 20;
            // *v1214 = (int64_t)&g114;
            // *(int64_t *)(v4 + 1512) = 9;
            // *(int64_t *)(v4 + 1520) = 0;
            // *(int64_t *)(v4 + 1536) = 0;
            // *(int64_t *)(v4 + 1552) = 0;
            // *(int64_t *)(v4 + 1568) = 0;
            // *(int64_t *)(v4 + 1584) = 0;
            // *(int32_t *)v1204 = 0;
            // *(int64_t *)(v4 + 1600) = 0;
            // *(int64_t *)(v4 + 1616) = 0;
            // *(int64_t *)(v4 + 1632) = 0;
            // *(int64_t *)(v4 + 1744) = 8;
            // *(int64_t *)v1206 = 0;
            // *(int64_t *)(v4 + 1648) = v1538;
            // *(int64_t *)(v4 + 1656) = (int64_t)&g322;
            // *(int64_t *)(v4 + 1664) = 0;
            // *(int64_t *)(v4 + 1680) = 0;
            // *(int64_t *)(v4 + 1696) = 0;
            // *(int64_t *)v1205 = 0;
            // *v1207 = v1201;
            // *v1203 = 1;
            // *(char *)(v4 + 1799) = -2;
            // *v1079 = 21;
            // function_dd3c6f(v1209, &g116, 21, (int64_t)&g114);
            l.v1541 = 0_i64;
            // function_1319e80(v1212, v1208, v1541, *(int64_t *)(v4 + 3024));
            // function_3f795d(*v1209, v1541);
            // function_3f795d(*(int64_t *)v1213, v1215);
            // function_13130d0(v1212);
            // function_cf3407(v1211);
            l.v1193 = l.v1215;
            l.v1194 = 1_i64;
            l.v1195 = 0_i64;
            l.v1196 = 0_i64;
            l.v1197 = 1_i64;
            return Some(741);
        }
        826 => {
            return Some(827);
        }
        827 => {
            l.v1542 = (l.v4.wrapping_add(3008_i64));
            // function_ddd0be((int64_t *)v1542, *(int64_t *)(v4 + 2968), v1543);
            l.v1544 = l.v1542;
            return Some(if (0_i64 == -1_i64) { 828 } else { 829 });
        }
        828 => {
            l.v1545 = (l.v1452.wrapping_add(544_i64));
            l.v1546 = l.v1547;
            return Some(830);
        }
        829 => {
            l.v1548 = (l.v4.wrapping_add(960_i64));
            // function_dd55d0((int64_t *)v1548, v1543);
            // function_ddd910(v1452, v1547);
            // __asm_rep_movsb_memcpy(v1549, (char *)v1548, 544);
            l.v1550 = (l.v1452.wrapping_add(544_i64));
            // function_ddd910(v1550, v1452 + v844);
            // __asm_rep_movsb_memcpy((char *)v1550, v1544, 544);
            l.v1545 = l.v1550;
            l.v1546 = l.v1547;
            return Some(830);
        }
        830 => {
            return Some(832);
        }
        831 => {
            return Some(832);
        }
        832 => {
            l.v1551 = (l.v4.wrapping_add(960_i64));
            l.v1552 = l.v1551;
            // function_ddd0b1(v1552, v1545);
            l.v1553 = l.v1551;
            return Some(if (0_i64 == -1_i64) { 833 } else { 834 });
        }
        833 => {
            // function_de83b7(v863);
            l.v1556 = ((l.v1557 as i64) as i128);
            l.v1555 = l.v276;
            l.v1554 = l.v1546;
            return Some(835);
        }
        834 => {
            l.v1558 = (l.v4.wrapping_add(3008_i64));
            // __asm_rep_movsb_memcpy(v1558, v1553, 544);
            l.v1559 = (l.v4.wrapping_add(7160_i64));
            // __asm_rep_movsb_memcpy((char *)v1559, v1560, (int64_t)"o.2");
            l.v1561 = 0_i64;
            l.v1562 = (l.v4.wrapping_add(7416_i64));
            // function_d1efe9((int64_t *)v1562, v1559 + v1561);
            // __asm_rep_movsb_memcpy((char *)v1562, v1558, 544);
            // *(char *)(v4 + 983) = -2;
            l.v1563 = 0_i64;
            l.v1564 = (l.v4.wrapping_add(304_i64));
            // *v1564 = v1563;
            l.v1565 = 0_i64;
            l.v1566 = (l.v4.wrapping_add(296_i64));
            // *v1566 = v1565;
            l.v1567 = 0_i64;
            l.v1568 = (l.v4.wrapping_add(408_i64));
            // *v1568 = v1567;
            l.v1569 = (0_i64 as i128);
            l.v1570 = 0_i64;
            // __asm_movupd_105(*(int128_t *)(v4 + 16), v1569);
            // *v301 = v1559;
            l.v3 = 0_i64;
            // function_dd40ee(v1446, v1570, v1552, v1563 != -1 ? v1565 : 0);
            // function_d1efe9(v1543, v1570);
            // function_d1ebee(*(int64_t *)(v4 + 2968));
            // function_d1ebf8(v1570);
            // function_cf5237(*v1564, *v1566);
            // function_3f795d(*(int64_t *)(v4 + 2376), *v1568);
            l.v1556 = ((l.v1569 as i64) as i128);
            l.v1555 = l.v1567;
            l.v1554 = l.v859;
            return Some(835);
        }
        835 => {
            l.v1454 = ((l.v1556 as i64) as i128);
            l.v1445 = l.v1555;
            l.v1443 = 0_i64;
            return Some(780);
        }
        836 => {
            return Some(837);
        }
        837 => {
            // *v1040 = __asm_movsd_95(__asm_movsd(*(int64_t *)(v1139 + 8)));
            l.v1572 = (0_i64 as i128);
            // *v1045 = __asm_movsd_95(v1572);
            l.v1573 = (0_i64 as u64);
            l.v1574 = (0_i64 as u64);
            l.v1575 = l.v632;
            // *v1575 = v1574;
            l.v1576 = 0_i64;
            return Some(if ((l.v1573 as i64) >= (l.v1574 as i64)) { 838 } else { 840 });
        }
        838 => {
            return Some(843);
        }
        839 => {
            return Some(842);
        }
        _ => None,
    }
}

// split-helper 22/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part21(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            l.v1576 = 0_i64;
            return Some(843);
        }
        841 => {
            return Some(842);
        }
        842 => {
            return Some(843);
        }
        843 => {
            l.v1577 = l.v1576;
            l.v1578 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 844 } else { 846 });
        }
        844 => {
            return Some(849);
        }
        845 => {
            return Some(848);
        }
        846 => {
            l.v1579 = (0_i64 as i128);
            // *v1045 = __asm_movsd_95(__asm_xorps(v1572, v1572));
            l.v1578 = ((l.v1579 as i64) as i128);
            return Some(849);
        }
        847 => {
            return Some(848);
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v1580 = ((l.v1578 as i64) as i128);
            // *v1040 = v1573;
            // function_dea2db(__asm_movapd(v1580));
            // function_dea43c(__asm_movq(*v1045));
            // function_dea52a(v636, v1577);
            // unsigned char v1581 = *(char *)(*v644 + 162);
            // function_dea59f(v643, v1581, v1132, v652, v636);
            // function_dea806(v636);
            // function_dea806(v652);
            // function_dea806(v1132);
            // *(char *)(v4 + 0x1057) = -2;
            // function_1315470(v1132, (int64_t)v1581);
            l.v1582 = 0_i64;
            // *v634 = 14;
            l.v1583 = (0_i64 as i32);
            // *(int32_t *)v1044 = v1583;
            l.v1584 = 0_i64;
            l.v1585 = l.v1582;
            return Some(if ((l.v1583 as i64) != 1_i64) { 850 } else { 856 });
        }
        850 => {
            // *v634 = 14;
            l.v1586 = (0_i64 as u64);
            l.v1587 = 0_i64;
            l.v1588 = 0_i64;
            l.v1589 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1586 as i64).wrapping_rem(_d) } }) as u64);
            l.v1590 = (0_i64 as u64);
            l.v271 = l.v1587;
            l.v270 = (l.v1590 as i64);
            l.v269 = (l.v1589 as i64);
            l.v272 = l.v337;
            l.v273 = l.v652;
            l.v274 = l.v1577;
            return Some(if ((l.v1590 as i64) > (l.v1589 as i64)) { 851 } else { 853 });
        }
        851 => {
            l.v1591 = 0_i64;
            l.v1592 = 0_i64;
            l.v1593 = (l.v1592.wrapping_add(1864_i64));
            // function_cf304b(v1593, v1590);
            // *(int64_t *)(v1592 + 1880) = *(int64_t *)(v4 + 0x1050);
            // *(int128_t *)v1593 = (int128_t)__asm_movdqu_93(__asm_movdqu(*(int128_t *)v649));
            l.v1584 = l.v1591;
            l.v1585 = l.v1587;
            return Some(859);
        }
        852 => {
            return Some(855);
        }
        853 => {
            return Some(174);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(858);
        }
        856 => {
            return Some(859);
        }
        857 => {
            return Some(858);
        }
        858 => {
            return Some(859);
        }
        859 => {
            // function_13147d0(v643, v1585);
            // function_130e130(v643, v1585, v1582, v1584);
            // *v634 = 38;
            // function_13144b0(v1133, v643, &g200, 38);
            // function_13120b0(v1133, v643);
            // *(char *)(v4 + 1020) = 1;
            l.v1594 = (0_i64 as u32);
            l.v1595 = 0_i64;
            // function_130e130(v1595, (int64_t)v1594, (int64_t)&g200, 38);
            // *v634 = 43;
            // function_13144b0(v653, v1595, &g167, 43);
            // function_13120b0(v653, v1595);
            // *(char *)(v4 + 0x129c) = 1;
            l.v1596 = (0_i64 as u32);
            l.v1597 = 0_i64;
            // function_130e130(v1597, (int64_t)v1596, (int64_t)&g167, 43);
            // *v634 = 4;
            // function_13144b0(v645, v1597, &g58, 4);
            // *v634 = 20;
            // function_dd3c6f(v1136, &g133, 20, 4);
            // function_cf5b55(v645, v1136);
            // function_13130d0(v1597);
            l.v1598 = 0_i64;
            l.v1599 = (0_i64 as u64);
            return Some(if ((l.v1599 as i64) >= 0_i64) { 860 } else { 862 });
        }
        860 => {
            // *v1040 = 0;
            l.v1601 = l.v1598;
            l.v1603 = (l.v1599 as i64);
            l.v1604 = 20_i64;
            l.v1602 = 0_i64;
            l.v1600 = 0_i64;
            return Some(869);
        }
        861 => {
            return Some(868);
        }
        862 => {
            l.v1605 = 0_i64;
            l.v1606 = 0_i64;
            l.v1607 = 0_i64;
            l.v1608 = 0_i64;
            l.v1609 = 0_i64;
            l.v1610 = 0_i64;
            return Some(if (l.v1609 == -1_i64) { 863 } else { 865 });
        }
        863 => {
            // *v1040 = 0;
            l.v1601 = l.v1608;
            l.v1603 = l.v1605;
            l.v1604 = l.v1607;
            l.v1602 = l.v1610;
            l.v1600 = 0_i64;
            return Some(869);
        }
        864 => {
            return Some(867);
        }
        865 => {
            // *(int64_t *)(v4 + 272) = *v1047;
            l.v1611 = 0_i64;
            // *v1040 = v1611;
            l.v1601 = l.v1611;
            l.v1603 = l.v1605;
            l.v1604 = l.v1607;
            l.v1602 = l.v1610;
            l.v1600 = l.v1609;
            return Some(869);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(869);
        }
        869 => {
            l.v1612 = l.v1600;
            l.v331 = l.v1602;
            l.v1613 = l.v1604;
            l.v1614 = l.v1603;
            l.v1615 = 0_i64;
            l.v1616 = l.v1615;
            l.v1617 = 0_i64;
            // *v1616 = v1617;
            l.v594 = ((l.v1580 as i64) as i128);
            l.v43 = l.v1601;
            l.v57 = l.v1614;
            l.v35 = 0_i64;
            l.v36 = l.v337;
            l.v10 = l.v1595;
            l.v14 = l.v652;
            l.v22 = l.v1615;
            return Some(if (l.v1617 == 0_i64) { 870 } else { 872 });
        }
        870 => {
            return Some(244);
        }
        871 => {
            return Some(878);
        }
        872 => {
            // *v634 = 8;
            l.v1618 = 0_i64;
            // *v634 = 1;
            // *(int64_t *)v1618 = 1;
            // *(int64_t *)(v1618 + 8) = 1;
            // *(int64_t *)(v1618 + 16) = v1615;
            // *(char *)(v1618 + 24) = *v1138;
            // *(int64_t *)(v4 + 1728) = (int64_t)&g169;
            // *(int64_t *)(v4 + 1736) = 61;
            // *v645 = 0;
            // *(int64_t *)(v4 + 1520) = 0;
            // *v1130 = 0;
            // *v1137 = 0;
            // *(int64_t *)(v4 + 1568) = (int64_t)&g168;
            // *(int64_t *)(v4 + 1576) = 25;
            // *(int64_t *)(v4 + 1584) = 0;
            // *(char *)(v4 + 1803) = 0;
            // *(int64_t *)(v4 + 1600) = 0;
            // *(int64_t *)(v4 + 1616) = 0;
            // *(int64_t *)(v4 + 1632) = 0;
            // *(int64_t *)(v4 + 1744) = 8;
            // *(int64_t *)(v4 + 1752) = 0;
            // *(int64_t *)(v4 + 1648) = v1618;
            // *(int64_t *)(v4 + 1656) = (int64_t)&g324;
            // *(int64_t *)(v4 + 1664) = 0;
            // *(int64_t *)(v4 + 1680) = 0;
            // *(int64_t *)(v4 + 1696) = 0;
            // *(int64_t *)(v4 + 1712) = 0;
            // *(int64_t *)(v4 + 1760) = 8;
            // *(int64_t *)(v4 + 1768) = 0;
            // *(int32_t *)(v4 + 1799) = 254;
            l.v1619 = 0_i64;
            // function_1319e80(v1595, v636, v1619, *v1040);
            // function_3f795d(v1612, v1619);
            // function_13130d0(v1595);
            // function_cf3407(v1133);
            // function_13130d0(v643);
            return Some(if (0_i64 == 0_i64) { 873 } else { 875 });
        }
        873 => {
            return Some(879);
        }
        874 => {
            return Some(877);
        }
        875 => {
            // function_cf304b(v649, v1619);
            return Some(879);
        }
        876 => {
            return Some(877);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(879);
        }
        879 => {
            // function_13130d0(*v642);
            // function_cf3407(v641);
            // function_de97af(v633);
            // function_4e0e74(*(int64_t *)(v4 + 376), *(int64_t *)(v4 + 384));
            l.v333 = 0_i64;
            return Some(458);
        }
        _ => None,
    }
}

// split-helper 23/23 | addr=0xde050a | source=crates/kr-screens/src/progression/customize.rs:324 | blocks=880..881
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_de050a_part22(l: &mut LocalsDE050A, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xde050a | size=29063B | source=crates/kr-screens/src/progression/customize.rs:324
// attributed_module=kr_screens::progression::item_selection | attr_crate=kr-screens | attr_source=crates/kr-screens/src/progression/item_selection.rs:87 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_de050a(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut l = LocalsDE050A {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i32,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i128,
        v1000: 0_i64,
        v1001: 0_i64,
        v1002: 0_i64,
        v1003: 0_i128,
        v1004: 0_i128,
        v1005: 0_i64,
        v1006: 0_i64,
        v1007: 0_i64,
        v1008: 0_i64,
        v1009: 0_i64,
        v101: 0_i128,
        v1010: 0_i64,
        v1011: 0_i64,
        v1012: 0_i64,
        v1013: 0_i64,
        v1014: 0_i64,
        v1015: 0_i64,
        v1016: 0_u64,
        v1017: 0_i64,
        v1018: 0_i64,
        v1019: 0_i64,
        v102: 0_i128,
        v1020: 0_i64,
        v1021: 0_i64,
        v1022: 0_i64,
        v1023: 0_i64,
        v1024: 0_i64,
        v1025: 0_u64,
        v1026: 0_i64,
        v1027: 0_i64,
        v1028: 0_i64,
        v1029: 0_i64,
        v103: 0_i64,
        v1030: 0_i64,
        v1031: 0_i64,
        v1032: 0_i64,
        v1033: 0_i64,
        v1034: 0_i64,
        v1035: 0_i64,
        v1036: 0_i64,
        v1037: 0_u64,
        v1038: 0_i64,
        v1039: 0_i64,
        v104: 0_i128,
        v1040: 0_i64,
        v1041: 0_i64,
        v1042: 0_i64,
        v1043: 0_i64,
        v1044: 0_i64,
        v1045: 0_i64,
        v1046: 0_i64,
        v1047: 0_i64,
        v1048: 0_i64,
        v1049: 0_i64,
        v105: 0_i32,
        v1050: 0_i64,
        v1051: 0_i64,
        v1052: 0_i64,
        v1053: 0_i64,
        v1054: 0_i64,
        v1055: 0_i64,
        v1056: 0_i64,
        v1057: 0_i64,
        v1058: 0_i64,
        v1059: 0_i64,
        v106: 0_i64,
        v1060: 0_i64,
        v1061: 0_i64,
        v1062: 0_i64,
        v1063: 0_i64,
        v1064: 0_i64,
        v1065: 0_i64,
        v1066: 0_i64,
        v1067: 0_i8,
        v1068: 0_i64,
        v1069: 0_i8,
        v107: 0_i64,
        v1070: 0_i64,
        v1071: 0_i64,
        v1072: 0_i128,
        v1073: 0_i64,
        v1074: 0_u64,
        v1075: 0_i64,
        v1076: 0_i64,
        v1077: 0_i64,
        v1078: 0_i64,
        v1079: 0_i64,
        v108: 0_i64,
        v1080: 0_i64,
        v1081: 0_i32,
        v1082: 0_i128,
        v1083: 0_i64,
        v1084: 0_i64,
        v1085: 0_i64,
        v1086: 0_i64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0_i64,
        v109: 0_i64,
        v1090: 0_i64,
        v1091: 0_i64,
        v1092: 0_u64,
        v1093: 0_i64,
        v1094: 0_u64,
        v1095: 0_u64,
        v1096: 0_i64,
        v1097: 0_i64,
        v1098: 0_i64,
        v1099: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_i64,
        v1101: 0_i64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_u64,
        v1105: 0_i64,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: 0_i64,
        v1110: 0_i64,
        v1111: 0_i64,
        v1112: 0_i64,
        v1113: 0_i64,
        v1114: 0_i64,
        v1115: 0_i64,
        v1116: 0_i64,
        v1117: 0_i64,
        v1118: 0_i64,
        v1119: 0_i64,
        v112: 0_i64,
        v1120: 0_i64,
        v1121: 0_i64,
        v1122: 0_i64,
        v1123: 0_i64,
        v1124: 0_i64,
        v1125: 0_i64,
        v1126: 0_i64,
        v1127: 0_u64,
        v1128: 0_i64,
        v1129: 0_i64,
        v113: 0_i64,
        v1130: 0_i64,
        v1131: 0_i64,
        v1132: 0_i64,
        v1133: 0_i64,
        v1134: 0_i64,
        v1135: 0_i64,
        v1136: 0_i64,
        v1137: 0_i64,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i64,
        v1140: 0_i64,
        v1141: 0_i64,
        v1142: 0_i64,
        v1143: 0_i64,
        v1144: 0_i64,
        v1145: 0_i64,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i64,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i64,
        v1153: 0_i64,
        v1154: 0_i64,
        v1155: 0_i64,
        v1156: 0_i64,
        v1157: 0_i64,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i64,
        v1160: 0_i64,
        v1161: 0_i64,
        v1162: 0_i64,
        v1163: 0_u64,
        v1164: 0_i64,
        v1165: 0_u64,
        v1166: 0_u64,
        v1167: 0_i64,
        v1168: 0_i64,
        v1169: 0_i64,
        v117: 0_i64,
        v1170: 0_i64,
        v1171: 0_u64,
        v1172: 0_i64,
        v1173: 0_i64,
        v1174: 0_i64,
        v1175: 0_i64,
        v1176: 0_i64,
        v1177: 0_i64,
        v1178: 0_i64,
        v1179: 0_i64,
        v118: 0_i64,
        v1180: 0_i64,
        v1181: 0_i64,
        v1182: 0_i64,
        v1183: 0_i32,
        v1184: 0_i128,
        v1185: 0_i32,
        v1186: 0_i128,
        v1187: 0_i32,
        v1188: 0_i128,
        v1189: 0_i64,
        v119: 0_i64,
        v1190: 0_i64,
        v1191: 0_i64,
        v1192: 0_i64,
        v1193: 0_i64,
        v1194: 0_i64,
        v1195: 0_i64,
        v1196: 0_i64,
        v1197: 0_i64,
        v1198: 0_i64,
        v1199: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v1200: 0_i64,
        v1201: 0_i64,
        v1202: 0_i64,
        v1203: 0_i64,
        v1204: 0_i64,
        v1205: 0_i64,
        v1206: 0_i64,
        v1207: 0_i64,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_i64,
        v1210: 0_i64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_i64,
        v1215: 0_i64,
        v1216: 0_i64,
        v1217: 0_i64,
        v1218: 0_i64,
        v1219: 0_i128,
        v122: 0_i64,
        v1220: 0_i64,
        v1221: 0_i64,
        v1222: 0_i64,
        v1223: 0_i64,
        v1224: 0_i64,
        v1225: 0_u32,
        v1226: 0_i64,
        v1227: 0_i64,
        v1228: 0_i64,
        v1229: 0_i64,
        v123: 0_i64,
        v1230: 0_i64,
        v1231: 0_i64,
        v1232: 0_i64,
        v1233: 0_i64,
        v1234: 0_i64,
        v1235: 0_i64,
        v1236: 0_i64,
        v1237: 0_i64,
        v1238: 0_i64,
        v1239: 0_i64,
        v124: 0_i64,
        v1240: 0_i64,
        v1241: 0_i64,
        v1242: 0_i64,
        v1243: 0_i64,
        v1244: 0_i64,
        v1245: 0_i64,
        v1246: 0_i64,
        v1247: 0_i64,
        v1248: 0_i64,
        v1249: 0_i64,
        v125: 0_i64,
        v1250: 0_i64,
        v1251: 0_i64,
        v1252: 0_i64,
        v1253: 0_i64,
        v1254: 0_i64,
        v1255: 0_i64,
        v1256: 0_i64,
        v1257: 0_i64,
        v1258: 0_i64,
        v1259: 0_i64,
        v126: 0_i64,
        v1260: 0_i64,
        v1261: 0_i64,
        v1262: 0_i128,
        v1263: 0_i64,
        v1264: 0_i64,
        v1265: 0_i64,
        v1266: 0_i64,
        v1267: 0_i64,
        v1268: 0_i64,
        v1269: 0_i64,
        v127: 0_i64,
        v1270: 0_i64,
        v1271: 0_i64,
        v1272: 0_u32,
        v1273: 0_i64,
        v1274: 0_i64,
        v1275: 0_i64,
        v1276: 0_i64,
        v1277: 0_i64,
        v1278: 0_i64,
        v1279: 0_i64,
        v128: 0_i64,
        v1280: 0_i8,
        v1281: 0_i64,
        v1282: 0_i64,
        v1283: 0_i64,
        v1284: 0_i64,
        v1285: 0_i64,
        v1286: 0_i64,
        v1287: 0_i64,
        v1288: 0_i64,
        v1289: 0_i64,
        v129: 0_i64,
        v1290: 0_i64,
        v1291: 0_i64,
        v1292: 0_i64,
        v1293: 0_i64,
        v1294: 0_i64,
        v1295: 0_i64,
        v1296: 0_i64,
        v1297: 0_i64,
        v1298: 0_i128,
        v1299: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v1300: 0_i64,
        v1301: 0_i64,
        v1302: 0_i64,
        v1303: 0_i64,
        v1304: 0_i64,
        v1305: 0_i64,
        v1306: 0_i64,
        v1307: 0_i64,
        v1308: 0_i64,
        v1309: 0_i64,
        v131: 0_i64,
        v1310: 0_i64,
        v1311: 0_i64,
        v1312: 0_i64,
        v1313: 0_i64,
        v1314: 0_i64,
        v1315: 0_i64,
        v1316: 0_i64,
        v1317: 0_i64,
        v1318: 0_i128,
        v1319: 0_i64,
        v132: 0_i64,
        v1320: 0_i64,
        v1321: 0_i64,
        v1322: 0_i64,
        v1323: 0_i64,
        v1324: 0_u64,
        v1325: 0_i64,
        v1326: 0_i64,
        v1327: 0_i64,
        v1328: 0_i64,
        v1329: 0_i64,
        v133: 0_i64,
        v1330: 0_i64,
        v1331: 0_i64,
        v1332: 0_u32,
        v1333: 0_i64,
        v1334: 0_i64,
        v1335: 0_i64,
        v1336: 0_i64,
        v1337: 0_i64,
        v1338: 0_i64,
        v1339: 0_i64,
        v134: 0_i64,
        v1340: 0_i64,
        v1341: 0_i64,
        v1342: 0_i64,
        v1343: 0_i64,
        v1344: 0_i128,
        v1345: 0_i64,
        v1346: 0_i64,
        v1347: 0_i64,
        v1348: 0_i64,
        v1349: 0_u32,
        v135: 0_i64,
        v1350: 0_i64,
        v1351: 0_i64,
        v1352: 0_i64,
        v1353: 0_i64,
        v1355: 0_i64,
        v1356: 0_i64,
        v1357: 0_i64,
        v1358: 0_i64,
        v1359: 0_i64,
        v136: 0_i128,
        v1360: 0_i64,
        v1361: 0_i64,
        v1362: 0_i64,
        v1363: 0_i64,
        v1364: 0_i64,
        v1365: 0_i64,
        v1366: 0_i64,
        v1367: 0_i64,
        v1368: 0_i64,
        v1369: 0_i64,
        v137: 0_i64,
        v1370: 0_i64,
        v1371: 0_i64,
        v1372: 0_i64,
        v1373: 0_i64,
        v1374: 0_i64,
        v1375: 0_i64,
        v1376: 0_i64,
        v1377: 0_i64,
        v1378: 0_i64,
        v1379: 0_i64,
        v138: 0_i128,
        v1380: 0_i64,
        v1381: 0_i64,
        v1382: 0_i64,
        v1383: 0_i64,
        v1384: 0_i64,
        v1385: 0_i64,
        v1386: 0_i64,
        v1387: 0_i64,
        v1388: 0_i64,
        v1389: 0_i64,
        v139: 0_i64,
        v1390: 0_i64,
        v1391: 0_i64,
        v1392: 0_i64,
        v1393: 0_i128,
        v1394: 0_i128,
        v1395: 0_i64,
        v1396: 0_i64,
        v1397: 0_i64,
        v1398: 0_i128,
        v1399: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v1400: 0_i128,
        v1401: 0_i64,
        v1402: 0_i64,
        v1403: 0_i64,
        v1404: 0_i64,
        v1405: 0_i64,
        v1406: 0_i8,
        v1408: 0_i8,
        v1409: 0_i64,
        v141: 0_i128,
        v1410: 0_i64,
        v1411: 0_i64,
        v1412: 0_i64,
        v1413: 0_i128,
        v1414: 0_i64,
        v1415: 0_i64,
        v1416: 0_i64,
        v1417: 0_i64,
        v1418: 0_i64,
        v1419: 0_i128,
        v142: 0_i32,
        v1420: 0_i128,
        v1421: 0_i64,
        v1422: 0_i64,
        v1423: 0_i64,
        v1424: 0_i128,
        v1425: 0_i64,
        v1426: 0_i64,
        v1427: 0_i64,
        v1428: 0_i64,
        v1429: 0_i128,
        v143: 0_i8,
        v1430: 0_i64,
        v1431: 0_i128,
        v1432: 0_i128,
        v1433: 0_i64,
        v1434: 0_i64,
        v1436: 0_i64,
        v1437: 0_i64,
        v1438: 0_i64,
        v1439: 0_i64,
        v144: 0_i64,
        v1440: 0_i64,
        v1441: 0_i64,
        v1442: 0_i64,
        v1443: 0_i64,
        v1444: 0_i64,
        v1445: 0_i64,
        v1446: 0_i64,
        v1447: 0_i64,
        v1448: 0_i64,
        v1449: 0_u64,
        v145: 0_i64,
        v1450: 0_u64,
        v1451: 0_i64,
        v1452: 0_i64,
        v1453: 0_i128,
        v1454: 0_i128,
        v1455: 0_i64,
        v1456: 0_i64,
        v1457: 0_i64,
        v1458: 0_i64,
        v1459: 0_i64,
        v146: 0_i64,
        v1460: 0_i64,
        v1461: 0_i64,
        v1462: 0_u32,
        v1463: 0_i64,
        v1464: 0_i64,
        v1465: 0_i64,
        v1466: 0_i64,
        v1467: 0_u32,
        v1468: 0_i64,
        v1469: 0_i64,
        v147: 0_i64,
        v1470: 0_i64,
        v1471: 0_i64,
        v1472: 0_i64,
        v1473: 0_i64,
        v1474: 0_u32,
        v1475: 0_i64,
        v1476: 0_i64,
        v1477: 0_i64,
        v1478: 0_i64,
        v1479: 0_i128,
        v148: 0_i64,
        v1480: 0_i64,
        v1481: 0_i64,
        v1482: 0_i64,
        v1483: 0_i64,
        v1484: 0_i64,
        v1485: 0_i64,
        v1486: 0_i64,
        v1487: 0_u64,
        v1488: 0_i128,
        v1489: 0_i64,
        v149: 0_i64,
        v1490: 0_i64,
        v1491: 0_u64,
        v1492: 0_i64,
        v1493: 0_u64,
        v1494: 0_u64,
        v1495: 0_i64,
        v1496: 0_i64,
        v1497: 0_i64,
        v1498: 0_i64,
        v1499: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v1500: 0_i64,
        v1501: 0_i64,
        v1502: 0_i64,
        v1503: 0_i128,
        v1504: 0_i64,
        v1505: 0_i128,
        v1506: 0_i128,
        v1507: 0_i64,
        v1508: 0_i128,
        v1509: 0_i64,
        v151: 0_i64,
        v1510: 0_i64,
        v1511: 0_i64,
        v1512: 0_i64,
        v1513: 0_i64,
        v1514: 0_i64,
        v1515: 0_i64,
        v1516: 0_i64,
        v1517: 0_i128,
        v1518: 0_i128,
        v152: 0_i64,
        v1520: 0_i64,
        v1521: 0_i64,
        v1522: 0_i128,
        v1523: 0_i64,
        v1524: 0_i64,
        v1525: 0_i128,
        v1526: 0_i128,
        v1527: 0_i64,
        v1528: 0_i64,
        v1529: 0_i64,
        v153: 0_i64,
        v1530: 0_i128,
        v1531: 0_i128,
        v1532: 0_i64,
        v1533: 0_i128,
        v1534: 0_i64,
        v1535: 0_i64,
        v1536: 0_i64,
        v1537: 0_i64,
        v1538: 0_i64,
        v1539: 0_i128,
        v154: 0_i64,
        v1540: 0_i128,
        v1541: 0_i64,
        v1542: 0_i64,
        v1543: 0_i64,
        v1544: 0_i64,
        v1545: 0_i64,
        v1546: 0_i64,
        v1547: 0_i64,
        v1548: 0_i64,
        v1549: 0_i64,
        v155: 0_u64,
        v1550: 0_i64,
        v1551: 0_i64,
        v1552: 0_i64,
        v1553: 0_i64,
        v1554: 0_i64,
        v1555: 0_i64,
        v1556: 0_i128,
        v1557: 0_i128,
        v1558: 0_i64,
        v1559: 0_i64,
        v156: 0_i64,
        v1560: 0_i64,
        v1561: 0_i64,
        v1562: 0_i64,
        v1563: 0_i64,
        v1564: 0_i64,
        v1565: 0_i64,
        v1566: 0_i64,
        v1567: 0_i64,
        v1568: 0_i64,
        v1569: 0_i128,
        v157: 0_i64,
        v1570: 0_i64,
        v1571: 0_i64,
        v1572: 0_i128,
        v1573: 0_u64,
        v1574: 0_u64,
        v1575: 0_i64,
        v1576: 0_i64,
        v1577: 0_i64,
        v1578: 0_i128,
        v1579: 0_i128,
        v158: 0_i64,
        v1580: 0_i128,
        v1582: 0_i64,
        v1583: 0_i32,
        v1584: 0_i64,
        v1585: 0_i64,
        v1586: 0_u64,
        v1587: 0_i64,
        v1588: 0_i64,
        v1589: 0_u64,
        v159: 0_u64,
        v1590: 0_u64,
        v1591: 0_i64,
        v1592: 0_i64,
        v1593: 0_i64,
        v1594: 0_u32,
        v1595: 0_i64,
        v1596: 0_u32,
        v1597: 0_i64,
        v1598: 0_i64,
        v1599: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v1600: 0_i64,
        v1601: 0_i64,
        v1602: 0_i64,
        v1603: 0_i64,
        v1604: 0_i64,
        v1605: 0_i64,
        v1606: 0_i64,
        v1607: 0_i64,
        v1608: 0_i64,
        v1609: 0_i64,
        v161: 0_i64,
        v1610: 0_i64,
        v1611: 0_i64,
        v1612: 0_i64,
        v1613: 0_i64,
        v1614: 0_i64,
        v1615: 0_i64,
        v1616: 0_i64,
        v1617: 0_i64,
        v1618: 0_i64,
        v1619: 0_i64,
        v162: 0_i64,
        v1620: 0_i64,
        v1621: 0_i64,
        v1622: 0_i64,
        v1623: 0_i64,
        v1624: 0_u64,
        v1625: 0_i64,
        v1626: 0_i64,
        v1627: 0_i64,
        v1628: 0_i64,
        v1629: 0_i64,
        v163: 0_i64,
        v1630: 0_i64,
        v1631: 0_i64,
        v1632: 0_i64,
        v1633: 0_i64,
        v1634: 0_i64,
        v1635: 0_i64,
        v1636: 0_i64,
        v1637: 0_i64,
        v1638: 0_i64,
        v1639: 0_i64,
        v164: 0_i64,
        v1640: 0_u64,
        v1641: 0_i64,
        v1642: 0_i64,
        v1643: 0_u64,
        v1644: 0_i64,
        v1645: 0_i64,
        v1646: 0_i64,
        v1647: 0_i128,
        v1648: 0_i128,
        v1649: 0_i64,
        v165: 0_i128,
        v1650: 0_u32,
        v1651: 0_i64,
        v1652: 0_i64,
        v1653: 0_i64,
        v1654: 0_i64,
        v1655: 0_i64,
        v1656: 0_i64,
        v1657: 0_i128,
        v1658: 0_i128,
        v1659: 0_i128,
        v166: 0_i64,
        v1660: 0_i64,
        v1661: 0_i32,
        v1663: 0_i128,
        v1664: 0_i64,
        v1665: 0_i128,
        v1666: 0_i128,
        v1667: 0_i64,
        v1668: 0_i64,
        v1669: 0_i64,
        v167: 0_i64,
        v1670: 0_i64,
        v1671: 0_u64,
        v1672: 0_i128,
        v1673: 0_i64,
        v1674: 0_i64,
        v1675: 0_u64,
        v1676: 0_i64,
        v1677: 0_i64,
        v1678: 0_u64,
        v1679: 0_u64,
        v168: 0_i64,
        v1680: 0_i64,
        v1681: 0_i64,
        v1682: 0_i64,
        v1683: 0_i128,
        v1684: 0_i128,
        v1685: 0_i64,
        v1686: 0_i64,
        v1687: 0_i64,
        v1688: 0_i64,
        v1689: 0_i64,
        v169: 0_i64,
        v1690: 0_i64,
        v1691: 0_i128,
        v1692: 0_i64,
        v1693: 0_i64,
        v1694: 0_i64,
        v1695: 0_i128,
        v1696: 0_i128,
        v1697: 0_i64,
        v1698: 0_i64,
        v1699: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v1700: 0_i64,
        v1701: 0_u32,
        v1702: 0_i64,
        v1704: 0_i64,
        v1705: 0_i64,
        v1706: 0_i64,
        v1707: 0_i64,
        v1708: 0_i64,
        v1709: 0_i64,
        v171: 0_i64,
        v1710: 0_i128,
        v1711: 0_i64,
        v1712: 0_i64,
        v1713: 0_i64,
        v1714: 0_i64,
        v1715: 0_i128,
        v1716: 0_i64,
        v1717: 0_i64,
        v1718: 0_i64,
        v1719: 0_i64,
        v172: 0_i64,
        v1720: 0_i64,
        v1721: 0_i64,
        v1722: 0_i64,
        v1723: 0_i64,
        v1724: 0_i64,
        v1725: 0_i64,
        v1726: 0_i128,
        v1727: 0_i128,
        v1728: 0_i64,
        v1729: 0_i64,
        v173: 0_i64,
        v1730: 0_i64,
        v1731: 0_i64,
        v1732: 0_i64,
        v1733: 0_i64,
        v1734: 0_i64,
        v1735: 0_u64,
        v1736: 0_i64,
        v1737: 0_i64,
        v1738: 0_i64,
        v1739: 0_i64,
        v174: 0_i64,
        v1740: 0_i64,
        v1741: 0_i64,
        v1742: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i128,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: false,
        v19: 0_i64,
        v190: false,
        v191: false,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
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
        v210: 0_u64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i8,
        v225: 0_i128,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i32,
        v283: 0_i128,
        v284: 0_i32,
        v285: 0_i32,
        v286: 0_i128,
        v287: 0_u32,
        v288: 0_i32,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i64,
        v294: 0_u32,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i32,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i128,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_u64,
        v314: 0_u64,
        v315: 0_i128,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i128,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_u64,
        v336: 0_u64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_u64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i128,
        v357: 0_i64,
        v358: 0_i128,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i128,
        v361: 0_i64,
        v362: 0_i128,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_u64,
        v376: 0_i128,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i128,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i128,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i128,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i8,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i32,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_u64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_u64,
        v461: 0_i128,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_u64,
        v473: 0_u64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i128,
        v505: 0_i128,
        v508: 0_i128,
        v509: 0_i128,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i128,
        v517: 0_i128,
        v518: 0_i8,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i128,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_u64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: false,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i8,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_u32,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i128,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_i128,
        v611: 0_i128,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i32,
        v616: 0_u64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_u64,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_i64,
        v624: 0_u64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i128,
        v658: 0_i128,
        v659: 0_i64,
        v66: 0_i64,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i128,
        v670: 0_i64,
        v671: 0_i128,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i8,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i128,
        v682: 0_i128,
        v683: 0_i64,
        v684: 0_i128,
        v685: 0_i64,
        v686: 0_i128,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i8,
        v690: 0_i64,
        v691: 0_i128,
        v692: 0_i64,
        v693: 0_i128,
        v694: 0_i128,
        v695: 0_i64,
        v696: 0_i128,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i16,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_i64,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0_u32,
        v719: 0_i64,
        v72: 0_i128,
        v720: 0_u32,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i128,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_i64,
        v735: false,
        v736: 0_i64,
        v737: 0_i128,
        v738: 0_i64,
        v739: 0_i128,
        v74: 0_i64,
        v740: 0_i128,
        v741: 0_i32,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_i128,
        v745: 0_i128,
        v746: 0_i128,
        v747: 0_i64,
        v748: 0_u32,
        v749: 0_i8,
        v75: 0_i64,
        v750: 0_i64,
        v751: 0_i32,
        v752: 0_u64,
        v753: 0_i64,
        v754: 0_i64,
        v755: 0_i64,
        v756: 0_u64,
        v757: 0_i64,
        v758: 0_i64,
        v759: 0_i64,
        v76: 0_i64,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i128,
        v763: 0_i128,
        v764: 0_i128,
        v765: 0_i64,
        v766: 0_i64,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i64,
        v77: 0_i64,
        v770: 0_i128,
        v771: 0_i64,
        v772: 0_u64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0_i8,
        v780: 0_i64,
        v781: 0_i128,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_i64,
        v787: 0_i64,
        v788: 0_i64,
        v789: 0_i64,
        v79: 0_i128,
        v790: 0_i64,
        v791: 0_i64,
        v792: 0_i64,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_i64,
        v798: 0_i64,
        v799: 0_i64,
        v8: 0_i64,
        v80: 0_i8,
        v800: 0_i64,
        v801: 0_i128,
        v802: 0_i64,
        v803: 0_u64,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i64,
        v807: 0_u64,
        v808: 0_i64,
        v809: 0_i128,
        v81: 0_i8,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_i64,
        v813: 0_i64,
        v814: 0_u64,
        v815: 0_u64,
        v816: 0_i64,
        v817: 0_i64,
        v818: 0_i64,
        v819: 0_i64,
        v82: 0_i64,
        v820: 0_i64,
        v821: 0_i64,
        v822: 0_i64,
        v823: 0_i64,
        v824: 0_u64,
        v825: 0_i64,
        v826: 0_i64,
        v827: 0_i64,
        v828: 0_i64,
        v829: 0_i64,
        v83: 0_i64,
        v830: 0_i64,
        v831: 0_i64,
        v832: 0_i64,
        v833: 0_i64,
        v834: 0_i64,
        v835: 0_i64,
        v836: 0_i64,
        v837: 0_i64,
        v838: 0_i64,
        v839: 0_i64,
        v84: 0_i64,
        v840: 0_i64,
        v841: 0_i64,
        v842: 0_i64,
        v843: 0_i64,
        v844: 0_i64,
        v845: 0_i64,
        v846: 0_i64,
        v847: 0_i64,
        v848: 0_i64,
        v849: 0_i64,
        v85: 0_i32,
        v850: 0_i64,
        v851: 0_i64,
        v852: 0_i32,
        v853: 0_i64,
        v854: 0_i64,
        v855: 0_i128,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_i64,
        v862: 0_i64,
        v863: 0_i64,
        v864: 0_i64,
        v865: 0_i64,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_i128,
        v87: 0_i128,
        v870: 0_i128,
        v871: 0_i64,
        v872: 0_i64,
        v873: 0_i64,
        v874: 0_i64,
        v875: 0_i64,
        v876: 0_i64,
        v877: 0_i64,
        v878: 0_i64,
        v879: 0_i64,
        v880: 0_i64,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i128,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_i128,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i64,
        v893: 0_i64,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i64,
        v897: 0_i64,
        v898: 0_i64,
        v899: 0_u32,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0_i64,
        v903: 0_i64,
        v904: 0_i64,
        v905: 0_i64,
        v906: 0_u32,
        v907: 0_i64,
        v908: 0_i64,
        v909: 0_i64,
        v91: 0_i64,
        v910: 0_i64,
        v911: 0_i64,
        v912: 0_i64,
        v913: 0_i64,
        v914: 0_i64,
        v915: 0_i64,
        v916: 0_i64,
        v917: 0_i64,
        v918: 0_i64,
        v919: 0_i64,
        v92: 0_i64,
        v920: 0_i64,
        v921: 0_i64,
        v922: 0_i64,
        v923: 0_i64,
        v924: 0_i64,
        v925: 0_i128,
        v926: 0_i128,
        v927: 0_i128,
        v928: 0_i64,
        v929: 0_i64,
        v93: 0_i64,
        v930: 0_i64,
        v931: 0_u64,
        v932: 0_i64,
        v933: 0_i64,
        v934: 0_u64,
        v935: 0_i64,
        v936: 0_i64,
        v937: 0_i64,
        v938: 0_i64,
        v939: 0_i64,
        v94: 0_i64,
        v940: 0_i64,
        v941: 0_i64,
        v942: 0_i64,
        v943: 0_u64,
        v944: 0_i64,
        v945: 0_i64,
        v946: 0_i64,
        v947: 0_i64,
        v948: 0_i64,
        v949: 0_i64,
        v95: 0_i64,
        v950: 0_i64,
        v951: 0_i64,
        v952: 0_i128,
        v953: 0_i128,
        v954: 0_i64,
        v955: 0_i64,
        v956: 0_i64,
        v957: 0_i64,
        v958: 0_i64,
        v959: 0_i64,
        v96: 0_i128,
        v960: 0_i64,
        v961: 0_i64,
        v962: 0_u64,
        v963: 0_u32,
        v964: 0_i64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0_i64,
        v970: 0_i64,
        v971: 0_i128,
        v972: 0_i128,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_i64,
        v980: 0_i64,
        v981: 0_i128,
        v982: 0_i64,
        v983: 0_i64,
        v984: 0_i64,
        v985: 0_i64,
        v986: 0_i64,
        v987: 0_i64,
        v988: 0_i64,
        v989: 0_i64,
        v99: 0_i128,
        v990: 0_i64,
        v991: 0_i64,
        v992: 0_i64,
        v993: 0_i64,
        v994: 0_i64,
        v995: 0_i64,
        v996: 0_i64,
        v997: 0_i64,
        v998: 0_i64,
        v999: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_de050a_part0(&mut l, _pc),
            1 => sub_de050a_part1(&mut l, _pc),
            2 => sub_de050a_part2(&mut l, _pc),
            3 => sub_de050a_part3(&mut l, _pc),
            4 => sub_de050a_part4(&mut l, _pc),
            5 => sub_de050a_part5(&mut l, _pc),
            6 => sub_de050a_part6(&mut l, _pc),
            7 => sub_de050a_part7(&mut l, _pc),
            8 => sub_de050a_part8(&mut l, _pc),
            9 => sub_de050a_part9(&mut l, _pc),
            10 => sub_de050a_part10(&mut l, _pc),
            11 => sub_de050a_part11(&mut l, _pc),
            12 => sub_de050a_part12(&mut l, _pc),
            13 => sub_de050a_part13(&mut l, _pc),
            14 => sub_de050a_part14(&mut l, _pc),
            15 => sub_de050a_part15(&mut l, _pc),
            16 => sub_de050a_part16(&mut l, _pc),
            17 => sub_de050a_part17(&mut l, _pc),
            18 => sub_de050a_part18(&mut l, _pc),
            19 => sub_de050a_part19(&mut l, _pc),
            20 => sub_de050a_part20(&mut l, _pc),
            21 => sub_de050a_part21(&mut l, _pc),
            22 => sub_de050a_part22(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-neighbor | addr=0xde9fce | size=18B | source=crates/kr-screens/src/progression/customize.rs:? | panic_locs=0
pub fn sub_de9fce() {
    todo!()
}

// evidence=native-neighbor | addr=0xde9fe0 | size=63B | source=crates/kr-screens/src/progression/customize.rs:? | panic_locs=0
pub fn sub_de9fe0() {
    todo!()
}

// evidence=native-neighbor | addr=0xdea01f | size=57B | source=crates/kr-screens/src/progression/customize.rs:? | panic_locs=0
pub fn sub_dea01f() {
    todo!()
}
