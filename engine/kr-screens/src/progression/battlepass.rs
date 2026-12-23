// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/progression/battlepass.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xdf5056 | size=287B | source=crates/kr-screens/src/progression/battlepass.rs:189
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_df5056(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = ((v1 as i64) as i128);
    v3 = (0_i64 as i128);
    v4 = (0_i64 as i128);
    // __asm_ucomisd(v3, v4);
    if (0_i64 <= 40_i64) {
        // __asm_ucomisd(__asm_movsd(*(int64_t *)(a2 + 24)), v4);
        // __asm_ucomisd(__asm_movsd(*(int64_t *)(a2 + 48)), v4);
        // __asm_ucomisd(__asm_movsd(*(int64_t *)(a2 + 40)), v4);
        // *(int64_t *)a1 = -1;
        return result;
    }
    v6 = (a3.wrapping_add(16_i64));
    v7 = 0_i64;
    v8 = 0_i64;
    // function_a53c60((int64_t)&v9, __asm_movsd(v7));
    v11 = 0_i64;
    v12 = 0_i64;
    v13 = v6;
    // *v13 = *v13 + 1;
    v14 = 0_i64;
    if (v14 == 1_i64) {
        // function_cd7810(a1, v10 + 152);
        return 0_i64;
    }
    // *(int64_t *)a1 = -1;
    return 0_i64;
    0_i64
}
