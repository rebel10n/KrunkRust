// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/play_with_friends.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd66f28 | size=328B | source=crates/kr-screens/src/social/play_with_friends.rs:173
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d66f28(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    result = 0_i64;
    v3 = (v1 as i64);
    if (v3 == -1_i64) {
        return result;
    }
    if (0_i64 == 0_i64) {
        v4 = 0_i64;
        return 0_i64;
    }
    v6 = (v5 as i64);
    v7 = 0_i64;
    // function_30da80((int64_t *)&v1, v2, v6, v2);
    // function_cf8341(v7 + 16, (int64_t *)&v1);
    // *(int64_t *)a3 = v6 + 1;
    v8 = 0_i64;
    // function_30da80(&v9, *(int64_t *)(a1 + 8), v8, v2);
    v1 = (v3 as i128);
    v10 = 0_i64;
    v11 = 0_i64;
    v12 = 0_i64;
    v13 = (0_i64 as i128);
    v14 = (0_i64 as i128);
    v15 = (0_i64 as i128);
    // __asm_movups_97(*(int128_t *)v12, v13);
    // __asm_movups_97(*(int128_t *)(v12 + 16), v14);
    // __asm_movups_97(*(int128_t *)(v12 + 32), v15);
    result2 = 0_i64;
    // *(char *)(v10 + (int64_t)&g18) = 1;
    return result2;
    0_i64
}

// evidence=retdec-exact | addr=0xd16e67 | size=161B | source=crates/kr-screens/src/social/play_with_friends.rs:207
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d16e67(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    v1 = 0_i64;
    if (v1 == -1_i64) {
        return result;
    }
    v2 = v1;
    v3 = 0_i64;
    if (v3 == 0_i64) {
        return 0_i64;
    }
    v4 = (v3.wrapping_add(1_i64));
    // *v2 = v4;
    result2 = 0_i64;
    if (v4 != 0_i64) {
        v5 = v1;
        v6 = 0_i64;
        v7 = 0_i64;
        // function_cedf31((int64_t *)&v8, *(int64_t *)(a1 + 8), v7);
        // function_cec556(v6);
        // __asm_movups_92(*(int128_t *)v6, __asm_movups(0));
        // *(char *)(v6 + 24) = 1;
        // *(char *)(a2 + (int64_t)&g14) = 1;
        // *(int64_t *)a3 = v7 + 1;
        result2 = 0_i64;
    }
    return result2;
    0_i64
}

// evidence=retdec-exact | addr=0xd66b2f | size=113B | source=crates/kr-screens/src/social/play_with_friends.rs:254
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d66b2f(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    result = 0_i64;
    v1 = 0_i64;
    v2 = 0_i64;
    if (v2 == 0_i64) {
        // *(int64_t *)a3 = a3 + 1;
        return result;
    }
    v3 = v2;
    v4 = 0_i64;
    v5 = 0_i64;
    v6 = 0_i64;
    result3 = 0_i64;
    while (result3 == 0_i64) {
        // v3 -= 104;
        result2 = result3;
        if (v3 == 0_i64) {
            // *(int64_t *)a3 = v1 + 1;
            return result2;
        }
        // v4 += 104;
        v5 = 0_i64;
        v6 = 0_i64;
        result3 = 0_i64;
    }
    // *(char *)(v4 + 200) = 1;
    // *(int64_t *)a3 = v1 + 1;
    return result3;
    0_i64
}

// evidence=retdec-exact | addr=0xdcc71a | size=3932B | source=crates/kr-screens/src/social/play_with_friends.rs:440
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dcc71a(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: u64 = 0_u64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    // function_cf2e6f(&v1, a3);
    v2 = (7308604897286778740_i64 as i128);
    // function_1315470();
    v3 = 0_i64;
    v4 = -4204486636465203050_i64;
    v5 = 0_i64;
    if (0_i64 != 1_i64) {
        v9 = (0_i64 as u64);
        v10 = (a2.wrapping_add(72_i64));
        v11 = 0_i64;
        v12 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v9 as i64).wrapping_rem(_d) } });
        v13 = (0_i64 as u64);
        if ((v13 as i64) <= v12) {
            panic!("index out of bounds");
        }
        v14 = 0_i64;
        v15 = 0_i64;
        v16 = (v15.wrapping_add(1864_i64));
        // function_cf304b(v16, v13);
        // *(int64_t *)(v15 + 1880) = -0x288c8b938a8c9a8e;
        v17 = (0_i64 as i128);
        // __asm_movupd_97(*(int128_t *)v16, v17);
        v18 = 0_i64;
        // *(int64_t *)v18 = 1;
        // *(int64_t *)(v18 + 8) = 1;
        // __asm_movupd_97(*(int128_t *)(v18 + 16), __asm_xorpd(v17, v17));
        // *(int64_t *)(v18 + 32) = 8;
        // *(int64_t *)(v18 + 40) = 0;
        // *(int64_t *)(v18 + 48) = -1;
        // *(char *)(v18 + 72) = -1;
        // *(int64_t *)(v18 + 104) = 0;
        // *(char *)(v18 + 112) = 0;
        v19 = 0_i64;
        // *(int64_t *)v19 = v18;
        v20 = (v15.wrapping_add(2104_i64));
        v21 = (v15.wrapping_add(2112_i64));
        // function_cea3ff(*v20, *v21);
        // *v20 = v19;
        // *v21 = (int64_t)&g405;
        v6 = v10;
        v8 = v12;
        v7 = 0_i64;
    } else {
        v6 = (a2.wrapping_add(72_i64));
        v8 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { v3.wrapping_rem(_d) } });
        v7 = v3;
    }
    // function_13147d0(a2, v7);
    v22 = 0_i64;
    v23 = (0_i64 as u64);
    if ((v23 as i64) <= v8) {
        panic!("index out of bounds");
    }
    v24 = 0_i64;
    v25 = 0_i64;
    v26 = (v24.wrapping_add(v25));
    v27 = 0_i64;
    // *(int64_t *)(v26 + 2104) = 0;
    v28 = v27;
    if (v27 == 0_i64) {
        v28 = 0_i64;
    }
    v29 = 0_i64;
    // function_130e130(a2, v7, v24, v25);
    // function_13130d0(a2);
    v30 = 0_i64;
    v31 = (0_i64 as u64);
    v32 = (0_i64 as u64);
    if ((v31 as i64) <= (v32 as i64)) {
        panic!("index out of bounds");
        panic!("index out of bounds");
    }
    v33 = 0_i64;
    v34 = 0_i64;
    v35 = 0_i64;
    v36 = 0_i64;
    v37 = 0_i64;
    // function_cea3ff(*v35, v37);
    // *v35 = *(int64_t *)(v29 + 112);
    // *v36 = *(int64_t *)(v29 + 200);
    if (0_i64 != 0_i64) {
        // function_cf304b(v29 + 472, v37);
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xdce5eb | size=211B | source=crates/kr-screens/src/social/play_with_friends.rs:458
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dce5eb(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = (0_i64 as i128);
    v3 = 0_i64;
    v4 = (0_i64 as i128);
    v5 = 0_i64;
    v6 = 0_i64;
    if (v6 == 0_i64) {
        return 0_i64;
    }
    v7 = v6;
    v8 = 0_i64;
    v9 = (v8.wrapping_add(48_i64));
    v10 = (0_i64 as i8);
    v11 = 0_i64;
    // __asm_movups_92(v12, __asm_movups(*(int128_t *)(v8 + 64)));
    // *v9 = -1;
    // *(int64_t *)a3 = a3 + 1;
    if ((v10 as i64) != -1_i64) {
        v13 = (v10 as i64);
        // __asm_movups_92(v12, __asm_movaps((int128_t)v11));
        // __asm_movups_92(v12, __asm_movups(v12));
        // function_dcdcf7(v5, v6, (int64_t)&v13, v14, (int128_t)v3);
    }
    // __writefsbyte(-1912, 1);
    // function_dcd6ff((int64_t)&v7);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xdcdb12 | size=455B | source=crates/kr-screens/src/social/play_with_friends.rs:475
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dcdb12(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i8 = 0_i8;
    let mut v15: i128 = 0_i128;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v2: i32 = 0_i32;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    v2 = (0_i64 as i32);
    if ((v2 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v4 = (0_i64 as i128);
    v5 = (0_i64 as i128);
    v6 = 0_i64;
    v7 = 0_i64;
    v8 = (0_i64 as i128);
    v10 = (0_i64 as i128);
    v11 = (0_i64 as i128);
    // __asm_movups_92(v12, __asm_movups(*(int128_t *)(a3 + 32)));
    // __asm_movups_92(v12, v11);
    // __asm_movups_92(0, v10);
    // function_cfe184((int64_t *)&v13);
    v14 = (-1_i64 as i8);
    if ((v13 as i64) != -2_i64) {
        v15 = (0_i64 as i128);
        // __asm_movaps_94(__asm_movups(v12));
        v14 = (0_i64 as i8);
    }
    v16 = ((v14 as i64) as i8);
    v17 = 0_i64;
    v13 = (0_i64 as i128);
    v18 = 0_i64;
    v20 = 0_i64;
    // function_cebbd7(v20, v18, v17);
    v21 = 0_i64;
    // function_ced4cc(v17, v20);
    // function_cd7806(v21);
    v22 = (0_i64 as i128);
    // __asm_movups_92(*(int128_t *)(v21 + 16), __asm_movups(v12));
    // *(int128_t *)v21 = (int128_t)__asm_movdqu_99(v22);
    // function_b68290();
    // __asm_movq_102(*(int64_t *)(v21 + 32), v22);
    v13 = (((v13 as i64).wrapping_add(1_i64)) as i128);
    v23 = 0_i64;
    if (v23 == 0_i64) {
        // __writefsbyte(-1912, 1);
        // function_cd6a26((int64_t *)&v19, v22);
    } else {
        v16 = (v23 as i8);
        v24 = (0_i64 as i128);
        // __asm_movaps_94(__asm_movups(v12));
        v13 = (0_i64 as i128);
        // function_dcdcf7(a2, v23, v17, v1, (int128_t)v7);
        // function_dcd6ff(v18);
        // __writefsbyte(-1912, 1);
    }
    // function_dce55a((int64_t)&v8);
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// split-locals | addr=0xdcdcf7 | source=crates/kr-screens/src/social/play_with_friends.rs:526 | blocks=80 | chunks=2
#[allow(dead_code)]
struct LocalsDCDCF7 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i128,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i64,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: bool,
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
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: i64,
    v87: i64,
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

// split-helper 1/2 | addr=0xdcdcf7 | source=crates/kr-screens/src/social/play_with_friends.rs:526 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dcdcf7_part0(l: &mut LocalsDCDCF7, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = 8_i64;
            l.v3 = 0_i64;
            l.v4 = l.a4;
            return Some(if (l.v1 != 0_i64) { 1 } else { 4 });
        }
        1 => {
            l.v6 = (l.v1.wrapping_add(8_i64));
            // function_ee666b((int64_t *)&v7, *(char *)v1 == 4 ? v6 : 0);
            l.v2 = 8_i64;
            l.v3 = 0_i64;
            l.v4 = l.v6;
            return Some(if ((l.v7 as i64) != -1_i64) { 2 } else { 3 });
        }
        2 => {
            // __asm_movaps_94(__asm_movups(0));
            l.v3 = 0_i64;
            l.v4 = l.v6;
            return Some(3);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v9 = 0_i64;
            return Some(if (l.v5 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            l.v14 = (l.v9.wrapping_add(72_i64));
            l.v13 = (l.v9.wrapping_add(80_i64));
            l.v12 = (l.v9.wrapping_add(56_i64));
            l.v11 = (l.v9.wrapping_sub(8_i64));
            return Some(29);
        }
        6 => {
            return Some(20);
        }
        7 => {
            // function_d00bc3((int32_t)function_177ccd0((char *)&g388, 2, a3));
            l.v10 = (l.v9.wrapping_sub(8_i64));
            l.v17 = -1_i64;
            return Some(if (l.v3 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(47);
        }
        9 => {
            return Some(19);
        }
        10 => {
            l.v19 = 0_i64;
            l.v20 = l.v2;
            l.v21 = 0_i64;
            l.v22 = l.v3;
            // *v10 = 2;
            l.v23 = 0_i64;
            l.v24 = 0_i64;
            l.v25 = 0_i64;
            // v22 -= 32;
            // v20 += 32;
            l.v26 = l.v25;
            // v21++;
            return Some(11);
        }
        11 => {
            return Some(if (l.v22 != 0_i64) { 12 } else { 13 });
        }
        12 => {
            // *v10 = 2;
            l.v23 = 0_i64;
            l.v24 = 0_i64;
            l.v25 = 0_i64;
            // v22 -= 32;
            // v20 += 32;
            l.v26 = l.v25;
            // v21++;
            return Some(11);
        }
        13 => {
            l.v17 = l.v25;
            return Some(if (l.v25 < 4_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(47);
        }
        15 => {
            return Some(18);
        }
        16 => {
            l.v27 = 0_i64;
            // function_ef6286(v9 + 224, v25 < *(int64_t *)(v9 + 136) ? v27 : 0);
            l.v15 = (0_i64 != 0_i64);
            l.v16 = l.v25;
            l.v18 = l.v27;
            return Some(49);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            // function_dce599(v29, function_177ccd0("namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustc...
            // function_dce599(v9 + 368, function_177ccd0("scorelvlpghnhcfbxglbghost_0fTransnoFogidl", 5, v28));
            // *v30 = *(int64_t *)(v9 + 304);
            // *v32 = (int128_t)__asm_movaps_94(__asm_movups(*(int128_t *)v31));
            // *(int64_t *)(v9 + 408) = *(int64_t *)(v9 + 176);
            // __asm_movups_92(*(int128_t *)(v9 + 392), __asm_movups(*(int128_t *)v33));
            // *(int64_t *)(v9 + 432) = *(int64_t *)(v9 + 272);
            // __asm_movups_92(*(int128_t *)(v9 + 416), __asm_movups(*(int128_t *)v34));
            l.v36 = 0_i64;
            return Some(if (l.v38 != 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v37 = 0_i64;
            return Some(24);
        }
        23 => {
            // function_44f477(v40);
            l.v43 = 0_i64;
            // *v39 = v43;
            l.v37 = l.v43;
            return Some(24);
        }
        24 => {
            l.v46 = 0_i64;
            l.v47 = (l.v38.wrapping_add(1_i64));
            // *v11 = 120;
            // __asm_rep_movsb_memcpy((char *)(v37 + v36), (char *)v48, 120);
            // *v49 = v47;
            l.v51 = 0_i64;
            l.v52 = l.v51;
            l.v38 = l.v47;
            l.v44 = l.v46;
            l.v53 = (l.v36.wrapping_add(120_i64));
            l.v54 = (l.v28.wrapping_add(32_i64));
            l.v55 = 0_i64;
            l.v56 = l.v32;
            l.v57 = l.v30;
            l.v58 = l.v48;
            l.v59 = l.v46;
            return Some(if (l.v51 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(46);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(34);
        }
        28 => {
            return Some(29);
        }
        29 => {
            // *v11 = 8;
            l.v39 = (l.v9.wrapping_add(24_i64));
            // *v39 = 8;
            l.v40 = (l.v9.wrapping_add(96_i64));
            l.v41 = l.v40;
            // *v41 = 0;
            l.v42 = (l.v9.wrapping_add(104_i64));
            // *v42 = 8;
            l.v49 = (l.v9.wrapping_add(112_i64));
            // *v49 = 0;
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            // *v12 = v65;
            // *v13 = *(int64_t *)(v9 + 240);
            // *(int64_t *)(v9 + 64) = v66;
            l.v67 = 0_i64;
            // *v14 = v67;
            l.v68 = 0_i64;
            // *v11 = 5;
            return Some(if (l.v68 == 0_i64) { 30 } else { 31 });
        }
        30 => {
            l.v69 = (l.v9.wrapping_add(320_i64));
            l.v56 = l.v69;
            l.v57 = (l.v9.wrapping_add(336_i64));
            l.v58 = l.v69;
            l.v59 = -1_i64;
            return Some(45);
        }
        31 => {
            l.v35 = (l.v9.wrapping_add(16_i64));
            l.v50 = (l.v9.wrapping_add(88_i64));
            l.v34 = (l.v9.wrapping_add(256_i64));
            l.v31 = (l.v9.wrapping_add(288_i64));
            l.v33 = (l.v9.wrapping_add(160_i64));
            l.v63 = l.v33;
            l.v29 = (l.v9.wrapping_add(344_i64));
            l.v30 = (l.v9.wrapping_add(336_i64));
            l.v48 = (l.v9.wrapping_add(320_i64));
            l.v32 = l.v48;
            l.v52 = l.v68;
            l.v38 = 0_i64;
            l.v44 = -1_i64;
            l.v53 = 0_i64;
            l.v54 = 0_i64;
            l.v55 = l.v67;
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 44 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v60 = l.v55;
            l.v28 = l.v54;
            // *v35 = v53;
            // *v50 = v52;
            // *v11 = 2;
            // function_cf6dcd((int64_t *)v34, function_177ccd0((char *)&g388, 2, v28));
            l.v61 = 0_i64;
            l.v45 = 0_i64;
            // function_dce599(v31, function_177ccd0((char *)&g77, 4, v28));
            l.v62 = 0_i64;
            return Some(if (l.v62 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            // *v63 = -1;
            return Some(21);
        }
        36 => {
            return Some(43);
        }
        37 => {
            l.v64 = 0_i64;
            return Some(if (l.v64 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            // *v63 = -1;
            return Some(21);
        }
        39 => {
            return Some(42);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xdcdcf7 | source=crates/kr-screens/src/social/play_with_friends.rs:526 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dcdcf7_part1(l: &mut LocalsDCDCF7, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            // function_cd54fd(v33, (int64_t *)v64, v28, v60);
            return Some(21);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(32);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v70 = 0_i64;
            // *v11 = 5;
            l.v71 = 0_i64;
            // function_dce599(v58, v71);
            l.v72 = (l.v70.wrapping_add(24_i64));
            // function_cf5237(*(int64_t *)v72, *(int64_t *)(v70 + 32));
            // *(int64_t *)(v70 + 40) = *v57;
            // __asm_movups_92(*(int128_t *)v72, __asm_movups(*v56));
            // *(int64_t *)(v70 + 80) = v59;
            // function_dcd676(v70);
            // *(int64_t *)(v70 + 16) = *v49;
            // __asm_movups_92(*(int128_t *)v70, __asm_movups(*(int128_t *)v40));
            // abort();
            return Some(47);
        }
        47 => {
            // *(char *)(v9 + 224) = -1;
            l.v15 = (1_i64 != 0_i64);
            l.v16 = l.v17;
            l.v18 = l.v4;
            return Some(49);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v73 = (l.v9.wrapping_add(56_i64));
            l.v74 = 0_i64;
            l.v75 = (l.v9.wrapping_add(32_i64));
            // *v10 = 4;
            // function_dce5c2(v75, 4);
            return Some(if (l.v16 == -1_i64) { 50 } else { 67 });
        }
        50 => {
            l.v77 = (l.v74.wrapping_add(624_i64));
            l.v78 = 0_i64;
            return Some(if (0_i64 != -1_i64) { 51 } else { 52 });
        }
        51 => {
            l.v78 = 0_i64;
            return Some(52);
        }
        52 => {
            l.v79 = (l.v9.wrapping_add(256_i64));
            // function_ef6286(v79, v78);
            return Some(if (0_i64 == -1_i64) { 53 } else { 64 });
        }
        53 => {
            return Some(if (0_i64 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            // function_cd7806(v9 + 224);
            return Some(78);
        }
        55 => {
            return Some(63);
        }
        56 => {
            l.v80 = (l.v9.wrapping_add(160_i64));
            l.v81 = l.v80;
            // function_cedf24(v81, v74 + (int64_t)&g615);
            l.v82 = (l.v9.wrapping_add(320_i64));
            // *(char *)v82 = 0;
            l.v83 = (l.v9.wrapping_add(288_i64));
            // function_cebbd7(v83, v80, v82);
            // *v10 = 8;
            l.v84 = 0_i64;
            l.v85 = (0_i64 as u64);
            l.v86 = 0_i64;
            l.v87 = 0_i64;
            l.v88 = 0_i64;
            return Some(if (l.v87 != 0_i64) { 57 } else { 58 });
        }
        57 => {
            l.v88 = 0_i64;
            return Some(58);
        }
        58 => {
            l.v89 = l.v88;
            // *v10 = 1;
            l.v90 = 0_i64;
            l.v91 = (l.v9.wrapping_add(504_i64));
            l.v92 = 0_i64;
            // function_cd54fd(v91, v92, v90, v18);
            return Some(if (0_i64 == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v98 = (l.v9.wrapping_add(192_i64));
            // *v10 = 1;
            // function_cd54fd(v98, &g380, 1, v18);
            l.v97 = 1_i64;
            l.v96 = (l.v9.wrapping_add(336_i64));
            l.v95 = l.v82;
            l.v94 = (l.v9.wrapping_add(208_i64));
            l.v93 = l.v98;
            return Some(61);
        }
        60 => {
            l.v99 = (l.v9.wrapping_add(336_i64));
            l.v100 = (l.v9.wrapping_add(208_i64));
            // *v100 = *(int64_t *)v99;
            l.v101 = l.v82;
            l.v102 = 0_i64;
            l.v103 = (l.v9.wrapping_add(192_i64));
            // *v103 = (int128_t)v102;
            l.v97 = l.v90;
            l.v96 = l.v99;
            l.v95 = l.v101;
            l.v94 = l.v100;
            l.v93 = l.v103;
            return Some(61);
        }
        61 => {
            // *v10 = 8;
            l.v104 = 0_i64;
            // __asm_movups_92(*(int128_t *)(v9 + 449), __asm_movaps(*v93));
            // *(int64_t *)(v9 + 465) = *v94;
            // __asm_movups_92(*(int128_t *)(v9 + 480), __asm_movups(*(int128_t *)v91));
            // *(int64_t *)(v9 + 496) = *(int64_t *)(v9 + 520);
            // function_cec460(v80, *(int64_t *)(v9 + 120), *(int64_t *)(v9 + 128));
            // *v10 = 1;
            // function_cec460(v82, (int64_t)"?internal error: no layout entry found with binding slotVulkan requires raw-window-handle's Win32::hinstan...
            // *(int64_t *)v104 = (int64_t)&g388;
            // *(int64_t *)(v104 + 8) = 2;
            // *(char *)(v104 + 16) = 3;
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v104 + 17), v105);
            // __asm_movups_92(*(int128_t *)(v104 + 32), v106);
            // *(int64_t *)(v104 + 48) = (int64_t)"namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:I...
            // *v10 = 4;
            // *(int64_t *)(v104 + 56) = 4;
            // *(char *)(v104 + 64) = 3;
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v104 + 65), v107);
            // __asm_movups_92(*(int128_t *)(v104 + 80), v108);
            // *(int64_t *)(v104 + 96) = (int64_t)"photoInvalid Item Def Id/Item Def with that id does not exist/v1/players/me/itemsFailed to get itemsi...
            // *v10 = 5;
            // *(int64_t *)(v104 + 104) = 5;
            l.v109 = (0_i64 as i128);
            l.v110 = (l.v9.wrapping_add(176_i64));
            l.v111 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v104 + 112), v109);
            // __asm_movups_92(*(int128_t *)(v104 + 128), v111);
            // *(int64_t *)(v104 + 144) = (int64_t)&g77;
            // *(int64_t *)(v104 + 152) = 4;
            l.v112 = (0_i64 as i128);
            l.v113 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v104 + 160), v112);
            // __asm_movups_92(*(int128_t *)(v104 + 176), v113);
            // *(int64_t *)(v104 + 192) = (int64_t)"scorelvlpghnhcfbxglbghost_0fTransnoFogidl";
            // *(int64_t *)(v104 + 200) = 5;
            // *(char *)(v104 + 208) = 2;
            l.v114 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v104 + 216), v114);
            // *v81 = 5;
            // *(int64_t *)(v9 + 168) = v104;
            // *(int64_t *)v110 = 5;
            // function_cebaa3(v82, v80);
            // function_cd6a26((int64_t *)v83, v114);
            l.v76 = l.v82;
            return Some(76);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(66);
        }
        64 => {
            // *v10 = 3;
            // function_dce5c2(v75, 3);
            l.v76 = l.v79;
            return Some(76);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(75);
        }
        67 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 68 } else { 72 });
        }
        68 => {
            return Some(if (l.v16 != 3_i64) { 69 } else { 70 });
        }
        69 => {
            // *v10 = 3;
            // function_dce5c2(v75, 3);
            return Some(70);
        }
        70 => {
            // function_cd7806(v9 + 224);
            return Some(78);
        }
        71 => {
            return Some(74);
        }
        72 => {
            // *v10 = 3;
            // function_dce5c2(v75, 3);
            l.v115 = (l.v9.wrapping_add(320_i64));
            // *(char *)v115 = 0;
            l.v116 = (l.v9.wrapping_add(160_i64));
            // function_cebbd7(v116, v9 + 224, v115);
            // function_d4dcdb(v75, v116);
            return Some(78);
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
            // function_d4dcdb(v75, v76);
            // function_cd7806(v9 + 224);
            return Some(78);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v117 = (l.v9.wrapping_add(80_i64));
            l.v118 = (l.v9.wrapping_add(72_i64));
            // function_cf5237(*v117, *v118);
            l.v14 = l.v118;
            l.v13 = l.v117;
            l.v12 = l.v73;
            l.v11 = l.v10;
            return Some(29);
        }
        79 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xdcdcf7 | size=2147B | source=crates/kr-screens/src/social/play_with_friends.rs:526
// attributed_module=kr_screens::social::play_with_friends | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/play_with_friends.rs:526 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dcdcf7(a1: i64, a2: i64, a3: i64, a4: i64, a5: i128) -> i64 {
    let mut l = LocalsDCDCF7 {
        a1,
        a2,
        a3,
        a4,
        a5,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: false,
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
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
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
            0 => sub_dcdcf7_part0(&mut l, _pc),
            1 => sub_dcdcf7_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

#[cold]
#[inline(never)]
fn panic_rc_overflow_bug() -> ! {
    panic!("Rc strong count overflow");
}

unsafe extern "C" {
    fn free(ptr: *mut core::ffi::c_void);
}

// evidence=ida-playable | addr=0xdcdcd9 | size=30B | source=crates/kr-screens/src/social/play_with_friends.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_dcdcd9(mut a1: i64) -> i64 {
    use self::panic_rc_overflow_bug as BUG;
    unsafe {
        if a1 == -(1_i64) {
            return 0;
        }
        let ptr = a1 as *mut i64;
        if *ptr == 0 {
            return 0;
        }
        let v1 = (*ptr).wrapping_add(1);
        *ptr = v1;
        if v1 == 0 {
            BUG();
        }
        a1
    }
}

// evidence=native-neighbor | addr=0xdce55a | size=44B | source=crates/kr-screens/src/social/play_with_friends.rs:? | panic_locs=0
pub fn sub_dce55a() {
    todo!()
}

// evidence=ida-playable | addr=0xdce586 | size=19B | source=crates/kr-screens/src/social/play_with_friends.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_dce586(mut a1: i64) {
    unsafe {
        if a1 != -1_i64 {
            let ptr = a1 as *mut u64;
            let prev = *ptr.add(1);
            *ptr.add(1) = prev.wrapping_sub(1);
            if prev == 1 {
                free(a1 as *mut core::ffi::c_void);
            }
        }
    }
}

#[cfg(test)]
mod lifted_play_with_friends_tests {
    use super::{sub_dcdcd9, sub_dce586};

    unsafe extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
    }

    #[test]
    fn test_dcdcd9_increments_nonzero_and_skips_sentinel() {
        assert_eq!(sub_dcdcd9(-1), 0);
        let mut zero_rc: i64 = 0;
        assert_eq!(sub_dcdcd9(&mut zero_rc as *mut i64 as i64), 0);
        assert_eq!(zero_rc, 0);
        let mut rc: i64 = 2;
        let ptr = &mut rc as *mut i64 as i64;
        assert_eq!(sub_dcdcd9(ptr), ptr);
        assert_eq!(rc, 3);
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn test_dcdcd9_overflow_panics() {
        let mut rc: i64 = -1;
        let _ = sub_dcdcd9(&mut rc as *mut i64 as i64);
    }

    #[test]
    fn test_dce586_decrements_and_frees_at_one() {
        sub_dce586(-1);
        let mut pair: [u64; 2] = [0, 3];
        sub_dce586(pair.as_mut_ptr() as i64);
        assert_eq!(pair[1], 2);
        unsafe {
            let raw = malloc(16) as *mut u64;
            assert!(!raw.is_null());
            *raw.add(0) = 0;
            *raw.add(1) = 1;
            sub_dce586(raw as i64);
        }
    }
}

// evidence=native-neighbor | addr=0xdce599 | size=41B | source=crates/kr-screens/src/social/play_with_friends.rs:? | panic_locs=0
pub fn sub_dce599() {
    todo!()
}

// evidence=native-neighbor | addr=0xdce5c2 | size=36B | source=crates/kr-screens/src/social/play_with_friends.rs:? | panic_locs=0
pub fn sub_dce5c2() {
    todo!()
}

// evidence=native-neighbor | addr=0xdce5e6 | size=5B | source=crates/kr-screens/src/social/play_with_friends.rs:? | panic_locs=0
pub fn sub_dce5e6() {
    todo!()
}
