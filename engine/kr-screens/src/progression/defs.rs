// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/progression/defs.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xdd37cf | size=476B | source=crates/kr-screens/src/progression/defs.rs:176
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dd37cf(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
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
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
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
                v1 = a3;
                _pc = if (0_i64 != 0_i64) { 1 } else { 3 };
            }
            1 => {
                // function_cfd355(a3, a4);
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v3 = 0_i64;
                v2 = 0_i64;
                v5 = 0_i64;
                v6 = 0_i64;
                // __asm_movdqu_93(__asm_movdqu(*(int128_t *)&v1));
                v7 = 0_i64;
                v4 = (v5 as i128);
                v2 = 0_i64;
                v8 = 0_i64;
                _pc = if (v6 == 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v9 = v8;
                v10 = 0_i64;
                _pc = 13;
            }
            6 => {
                v11 = (v3.wrapping_add(112_i64));
                v12 = (v3.wrapping_add(48_i64));
                v13 = 0_i64;
                v14 = v6;
                v15 = v5;
                v16 = (v15.wrapping_add(24_i64));
                v17 = 0_i64;
                v9 = v13;
                v10 = v16;
                _pc = 7;
            }
            7 => {
                _pc = if (v17 != -1_i64) { 8 } else { 12 };
            }
            8 => {
                v18 = 0_i64;
                // *(int128_t *)(v3 + 120) = (int128_t)v18;
                // *(int64_t *)v11 = v17;
                v20 = 0_i64;
                // v13++;
                // *(int64_t *)(v3 - 8) = 1;
                v1 = 1_i64;
                // *v12 = function_dd3631(v7 + 96, v11, 1, v20);
                // *(int64_t *)(v3 + 56) = 1;
                // function_dd376a(v12);
                // v14 -= 24;
                // v19 += 8;
                v8 = v13;
                _pc = if (v14 == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 5;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v15 = v16;
                v16 = (v15.wrapping_add(24_i64));
                v17 = 0_i64;
                v9 = v13;
                v10 = v16;
                _pc = 7;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // *(int64_t *)(v3 + 72) = v10;
                // *(int64_t *)(v3 + 96) = v9;
                // function_3b7aeb(v3 + 64);
                v21 = 0_i64;
                // *(char *)(v21 + 16) = 1;
                // __writefsbyte(-1912, 1);
                v22 = 0_i64;
                // *v22 = *v22 + 1;
                // function_cd6905(v3 + 144);
                // function_d1ebee(*(int64_t *)(v3 + 24));
                // function_d1f313(v21);
                // free((int64_t *)*(int64_t *)(v3 + 40));
                return 0_i64;
            }
            14 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xdd354a | size=231B | source=crates/kr-screens/src/progression/defs.rs:190
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dd354a(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i32 = 0_i32;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    v1 = (0_i64 as i32);
    if ((v1 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        result = 0_i64;
    } else {
        v2 = 0_i64;
        v3 = 0_i64;
        v4 = 0_i64;
        v6 = (0_i64 as i128);
        v7 = 0_i64;
        // function_dd376a(&v7);
        v8 = a3;
        // *v8 = 2;
        // *(char *)(v3 + 16) = 1;
        // __writefsbyte(-1912, 1);
        // function_d1ebee(v2);
        // function_d1f313(v3);
        // free(v8);
        result = 0_i64;
    }
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xdd31ee | size=381B | source=crates/kr-screens/src/progression/defs.rs:201
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dd31ee(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    if (0_i64 != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v1 = 0_i64;
    v2 = 0_i64;
    if (a3 == 0_i64) {
        v3 = -1_i64;
    } else {
        // function_a50350((int64_t *)&v4, a3 + 16);
        // function_cd86f3(a3);
        v3 = -1_i64;
        if ((v4 as i64) != -1_i64) {
            // __asm_movups_92(v5, __asm_movups(0));
            // __asm_movdqu_93(__asm_movdqu(0));
            v3 = 3_i64;
        }
    }
    v6 = 0_i64;
    v7 = v3;
    v4 = (2_i64 as i128);
    // function_cebbd7((int64_t *)&v8, &v7, v6);
    v9 = 0_i64;
    v7 = 0_i64;
    // function_dd336b(v6, v9 + 192, &v7, (int64_t *)&v8);
    // function_dd34cc(v6);
    v4 = (((v4 as i64).wrapping_add(1_i64)) as i128);
    // *(char *)(v2 + 16) = 1;
    // __writefsbyte(-1912, 1);
    // function_d1ebee(v1);
    // function_d1f313(v2);
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xdd3107 | size=208B | source=crates/kr-screens/src/progression/defs.rs:222
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dd3107(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i32 = 0_i32;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    v1 = a3;
    v2 = 0_i64;
    v3 = (0_i64 as i32);
    if ((v3 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        result = 0_i64;
    } else {
        v4 = (0_i64 as i128);
        v5 = 0_i64;
        v6 = (v4 as i64);
        v7 = 0_i64;
        v8 = (v7.wrapping_add(72_i64));
        // function_d1f577(v8);
        // *(int64_t *)(v7 + 88) = *(int64_t *)(a3 + 16);
        // *(int128_t *)v8 = (int128_t)__asm_movdqu_99(__asm_movdqa((int128_t)v5));
        // *(int64_t *)v6 = v1 + 1;
        // *(char *)(v2 + 16) = 1;
        // __writefsbyte(-1912, 1);
        // function_dd31d7(a1, v2);
        // free((int64_t *)a3);
        result = 0_i64;
    }
    return result;
    0_i64
}

// evidence=native-neighbor | addr=0xdd31d7 | size=18B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd31d7() {
    todo!()
}

// evidence=ida-playable | addr=0xdd31e9 | size=5B | source=crates/kr-screens/src/progression/defs.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_dd31e9() {
    sub_dd34d6();
}

#[cfg(test)]
mod lifted_progression_defs_tests {
    use super::sub_dd31e9;

    #[test]
    #[should_panic(expected = "not yet implemented")]
    fn test_dd31e9_forwards_to_dd34d6() {
        sub_dd31e9();
    }
}

// evidence=native-neighbor | addr=0xdd336b | size=353B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd336b() {
    todo!()
}

// evidence=native-neighbor | addr=0xdd34cc | size=10B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd34cc() {
    todo!()
}

// evidence=native-neighbor | addr=0xdd34d6 | size=35B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd34d6() {
    todo!()
}

// evidence=native-neighbor | addr=0xdd34f9 | size=43B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd34f9() {
    todo!()
}

// evidence=native-neighbor | addr=0xdd3524 | size=38B | source=crates/kr-screens/src/progression/defs.rs:? | panic_locs=0
pub fn sub_dd3524() {
    todo!()
}
