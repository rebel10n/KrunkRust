// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/ftue.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd170fb | size=1215B | source=crates/kr-screens/src/social/ftue.rs:414
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d170fb(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    v1 = 0_i64;
    v2 = 0_i64;
    v3 = (a2.wrapping_add(96_i64));
    // unsigned char v4 = *v3;
    result2 = 0_i64;
    if (v2 == 0_i64) {
        if (0_i64 == 0_i64) {
            // *a1 = -1;
            result = result2;
        } else {
            result = 0_i64;
        }
        // *v3 = 0;
        return result;
    }
    if (0_i64 == 0_i64) {
        // *a1 = -1;
        return result2;
    }
    v5 = (0_i64 as i128);
    v6 = (0_i64 as i128);
    v7 = 0_i64;
    // function_a59020();
    // __asm_ucomisd(__asm_movsd(g231), __asm_movapd((int128_t)v7));
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd58de8 | size=238B | source=crates/kr-screens/src/social/ftue.rs:482
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d58de8(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    // function_cd54fd(&v1, function_1302cc0(*(int64_t *)(a2 + 24)), a3, v2);
    v3 = 0_i64;
    // function_cd54fd((int64_t *)&v4, v5, v5, v2);
    v6 = (v3.wrapping_add(24_i64));
    // function_3f795d(*(int64_t *)v6, *(int64_t *)(v3 + 32), v5, v5);
    v7 = (0_i64 as i128);
    // __asm_movups_97(*(int128_t *)v6, v7);
    // function_cd54fd((int64_t *)&v4, v5, v5, v7);
    v8 = (v3.wrapping_add(48_i64));
    // function_3f795d(*(int64_t *)v8, *(int64_t *)(v3 + 56), v5, v5);
    // __asm_movups_97(*(int128_t *)v8, __asm_movups(0));
    // function_d170fb((int64_t *)&v4, v3);
    // function_cf5237((int64_t)v4, v5);
    // *(int64_t *)a3 = v5 + 1;
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd58c7b | size=206B | source=crates/kr-screens/src/social/ftue.rs:497
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d58c7b(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    // function_a504b0(&v1);
    v2 = 0_i64;
    // function_30da80((int64_t *)&v3, result, result, result);
    // function_3f795d(*(int64_t *)v2, *(int64_t *)(v2 + 8), result, result);
    // __asm_movups_97(*(int128_t *)v2, __asm_movups(0));
    // function_30da80((int64_t *)&v3, result, result, result);
    v4 = (v2.wrapping_add(48_i64));
    // function_3f795d(*(int64_t *)v4, *(int64_t *)(v2 + 56), result, result);
    // __asm_movups_97(*(int128_t *)v4, __asm_movups(0));
    v5 = (v2.wrapping_add(24_i64));
    // function_3f795d(*(int64_t *)v5, *(int64_t *)(v2 + 32), result, result);
    // __asm_movups_97(*(int128_t *)v5, __asm_movups(0));
    // *(int64_t *)a3 = result + 1;
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xd58b89 | size=204B | source=crates/kr-screens/src/social/ftue.rs:515
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d58b89(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    v2 = ((v1 as i64) as i128);
    v3 = 0_i64;
    v4 = (v3.wrapping_add(72_i64));
    result = 0_i64;
    // *v4 = -1;
    // *(char *)(v3 + 96) = 1;
    // *(int64_t *)a3 = a3 + 1;
    v5 = 0_i64;
    v6 = (a1.wrapping_add(8_i64));
    v7 = 0_i64;
    // *v6 = v7;
    if (v7 == 0_i64) {
        return result;
    }
    v8 = 0_i64;
    // *v8 = *v8 + 1;
    v9 = (0_i64 as i128);
    v10 = 0_i64;
    v11 = 0_i64;
    v13 = 0_i64;
    // *(int64_t *)v13 = 1;
    // *(int64_t *)(v13 + 8) = 1;
    // *(int64_t *)(v13 + 16) = a1;
    // __asm_movsd(__asm_movsd_92(v11));
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd16f64 | size=407B | source=crates/kr-screens/src/social/ftue.rs:520
// attributed_module=kr_screens::social::ftue | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/ftue.rs:520 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d16f64(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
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
                _pc = match a1 {
                    _ => 6, /* unrecovered default arm at 0xd16f64 */
                };
            }
            1 => {
                return result;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                return 0_i64;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                // *(int64_t *)a1 = a1 + 1;
                v1 = a1;
                v2 = (a1.wrapping_add(16_i64));
                v3 = 0_i64;
                v4 = 0_i64;
                // function_cd54fd((int64_t *)&v5, v4, a3);
                // *(int64_t *)a3 = a3 - 1;
                // function_30da80((int64_t *)&v6, v7, v7, v7);
                v8 = 0_i64;
                v9 = (v8.wrapping_add(24_i64));
                // function_3f795d(*(int64_t *)v9, *(int64_t *)(v8 + 32));
                // __asm_movups_92(*(int128_t *)v9, __asm_movups(0));
                v10 = v7;
                // *v10 = *v10 + 1;
                v11 = 0_i64;
                // function_d170fb((int64_t *)&v6, v11, v7, v7, v7);
                // *v10 = *v10 + 1;
                v12 = 0_i64;
                // *v12 = 1;
                v13 = (v6 as i64);
                _pc = if (v13 != -1_i64) { 7 } else { 9 };
            }
            7 => {
                // function_cf5237(v13, v7);
                // function_3f795d((int64_t)v5, v7);
                return 0_i64;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                result2 = 0_i64;
                v14 = (a1.wrapping_add(8_i64));
                v15 = 0_i64;
                // *v14 = v15;
                _pc = if (v15 == 0_i64) { 10 } else { 12 };
            }
            10 => {
                return result2;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v16 = 0_i64;
                v17 = 0_i64;
                // __asm_movups_92(*(int128_t *)v17, __asm_movups(0));
                // *(int64_t *)(v17 + 24) = result2;
                // *(int64_t *)(v17 + 32) = a1;
                // function_ceab3e(v16, v17, &g123);
                // *v12 = 1;
                // function_cf5237(-1, v7);
                return 0_i64;
            }
            13 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=native-neighbor | addr=0xd58c55 | size=38B | source=crates/kr-screens/src/social/ftue.rs:? | panic_locs=0
pub fn sub_d58c55() {
    todo!()
}
