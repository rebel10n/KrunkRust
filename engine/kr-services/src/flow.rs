// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/flow.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xef20ee | size=81B | source=crates/kr-services/src/flow.rs:36
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef20ee(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebf2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = a1;
    if ((a1.wrapping_add(16_i64)) != 0_i64) {
        let _ = sub_1726d0(&[0_i64]);
    }
    v4 = (v2.wrapping_add(40_i64));
    if ((v4 == 0_i64) || ({ let _ = ({ v5 = (v4.wrapping_sub(1_i64)); (v5 as i64) }); ({ let _ = ({ let _ = (v2.wrapping_add(40_i64)); v5 }); (v5 == 0_i64) }) })) {
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        v6 = (v2.wrapping_add(24_i64));
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        v7 = (v2.wrapping_add(32_i64));
        let _ = ((v2.wrapping_add(16_i64)), 0_i64);
        if (v6 != 0_i64) {
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
        }
    }
    return sub_eeebf2(&[0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xf0c513 | size=386B | source=crates/kr-services/src/flow.rs:113
// attributed_module=kr_services::flow | attr_crate=kr-services | attr_source=crates/kr-services/src/flow.rs:113 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0c513(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_ced24f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec48d6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ((v20.wrapping_add(0_i64)), a3);
    let _ = ((v20.wrapping_add(1_i64)), a4);
    v8 = (a2.wrapping_add(16_i64));
    if (v8 != 0_i64) {
        v11 = (a2.wrapping_add(8_i64));
        v12 = v11;
        let _ = qmemcpy(&[v21, (v11.wrapping_add(1_i64)), 416_i64]);
        let _ = memmove(&[0_i64, (0_i64.wrapping_add(53_i64)), ((0_i64.wrapping_mul(v8)).wrapping_sub(424_i64))]);
        v13 = (v8.wrapping_sub(1_i64));
        let _ = ((a2.wrapping_add(16_i64)), v13);
        if (v12 == -1_i64) {
            let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = qmemcpy(&[v25, v21, 416_i64]);
        if (0_i64 == -1_i64) {
            let _ = BUG(&[]);
        }
        v15 = ((a3.wrapping_add(((((a4.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) as u64);
        v16 = sub_ea9107(&[0_i64, 0_i64]);
        let _ = (v16, a2);
        let _ = ((v16.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        let _ = ((v16.wrapping_add(24_i64)), a3);
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        let _ = ((v16.wrapping_add(32_i64)), a4);
        let _ = ((v16.wrapping_add(40_i64)), a5);
        let _ = ((v16.wrapping_add(48_i64)), a6);
        v22 = a1;
        let _ = (v21, v12);
        let _ = qmemcpy(&[(v21.wrapping_add(8_i64)), v25, 416_i64]);
        v23 = v16;
        let _ = (0_i64, 0_i64);
        let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
        return sub_ced24f(&[0_i64]);
    } else {
        let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
        let _ = sub_ced24f(&[0_i64]);
        return sub_ec48d6(&[0_i64]);
    }
    0_i64
}
