// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/auth.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xb3fd30 | size=41B | source=crates/kr-net/src/auth.rs:70
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b3fd30(mut a1: i64, mut a2: i64) -> i64 {
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (((a2.wrapping_add(24_i64)) & 1_i64) != 0_i64) {
        let _ = sub_1728f0(&[0_i64]);
    }
    let _ = ((a1.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
    let _ = (a1, a2);
    let _ = ((a2.wrapping_add(24_i64)), 1_i64);
    return a1;
    0_i64
}
