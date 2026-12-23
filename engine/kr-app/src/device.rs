// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/device.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x604c40 | size=128B | source=crates/kr-app/src/device.rs:5
// attributed_module=kr_app::device | attr_crate=kr-app | attr_source=crates/kr-app/src/device.rs:5 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_604c40(mut a1: i64) -> i64 {
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_15bd83c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v5;
    let _ = sub_15bd83c(&[0_i64, 0_i64, 347_i64]);
    if ((0_i64.wrapping_add(0_i64)) == 0_i64) {
        v8 = ((0_i64.wrapping_add(1_i64)) as i128);
        let _ = sub_172770(&[0_i64, 5_i64, (v8 as i64), 0_i64, 0_i64]);
    }
    let _ = ((a1.wrapping_add(48_i64)), v7);
    v2 = (0_i64 as i128);
    v3 = ((0_i64.wrapping_add(2_i64)) as i128);
    let _ = ((a1.wrapping_add(32_i64)), (v6 as i64));
    let _ = ((a1.wrapping_add(16_i64)), (v3 as i64));
    let _ = (a1, (v2 as i64));
    return a1;
    0_i64
}
