// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/chatbot.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0x1bdebe | size=172B | source=crates/kr-screens/src/social/chatbot.rs:82
// attributed_module=kr_screens::social::chatbot | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/chatbot.rs:82 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1bdebe(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    v1 = a2;
    v2 = 0_i64;
    if (v2 == 0_i64) {
        // function_ceb76e((int64_t)&v1);
        return 0_i64;
    }
    v3 = 0_i64;
    // function_ceb76e(v3);
    // *(int64_t *)v3 = a2;
    // *(int64_t *)(v3 + 8) = (int64_t)&g294;
    // *(int64_t *)a3 = a3 + 1;
    v4 = 0_i64;
    v5 = 0_i64;
    // function_d34c14(*(int64_t *)(v4 + (int64_t)&g90), v5);
    v1 = 0_i64;
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xcf6cd6 | size=137B | source=crates/kr-screens/src/social/chatbot.rs:97
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cf6cd6(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    // function_ceb5d6(a2, &g218, 5);
    v1 = 0_i64;
    if (v1 == 0_i64) {
        return 0_i64;
    }
    v2 = 0_i64;
    v3 = v2;
    v4 = 0_i64;
    // *v3 = 0;
    // *(int64_t *)5 = *(int64_t *)5 + 1;
    result = v2;
    if (v4 != 0_i64) {
        v5 = v4;
        result = 0_i64;
    }
    return result;
    0_i64
}
