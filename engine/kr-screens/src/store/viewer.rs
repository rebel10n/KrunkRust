// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/viewer.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd9e2e3 | size=305B | source=crates/kr-screens/src/store/viewer.rs:24
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d9e2e3(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    v1 = (a1.wrapping_add(16_i64));
    v2 = v1;
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v2 = -1;
    v3 = (a1.wrapping_add(24_i64));
    // __asm_ucomiss(__asm_movss(*v3), v4);
    // *v3 = (int32_t)__asm_movss_95(v4);
    // *(int32_t *)(a1 + 28) = (int32_t)__asm_movss_95(v4);
    // __asm_ucomisd(__asm_movsd(*(int64_t *)(a1 + 8)), 0x4000000000000000);
    v5 = 0_i64;
    v6 = 0_i64;
    v7 = (0_i64 as i128);
    v8 = (0_i64 as i128);
    // __asm_unpckhpd(__asm_movapd_98(v8), v8);
    // __asm_unpckhpd(__asm_movapd_98(v7), v7);
    // function_d8d676((int64_t)&v9, 50);
    v10 = (a1.wrapping_add(32_i64));
    // function_f278d1(*(int64_t *)v10, *(int64_t *)(a1 + 40));
    // __asm_movups_92(*(int128_t *)v10, __asm_movups(0));
    v11 = (0_i64 as i128);
    v12 = (0_i64 as i128);
    // *(int32_t *)(a2 + 452) = (int32_t)__asm_movss_95(v12);
    // *(int32_t *)(a2 + 456) = (int32_t)__asm_movss_95(v11);
    result = 0_i64;
    v13 = 0_i64;
    v14 = 0_i64;
    v15 = v14;
    if (v14 == 0_i64) {
        // *v2 = *v2 + 1;
        return result;
    }
    v16 = (0_i64 as i128);
    // v15 -= 56;
    result2 = 0_i64;
    while (v15 != 0_i64) {
        v16 = (0_i64 as i128);
        // v15 -= 56;
        result2 = 0_i64;
    }
    // *v2 = *v2 + 1;
    return result2;
    0_i64
}
