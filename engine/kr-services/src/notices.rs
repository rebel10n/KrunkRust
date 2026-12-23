// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/notices.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `AcknowledgeNoticeResponse` (`kr-services::notices`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xedb515
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xedb515
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct AcknowledgeNoticeResponse {
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Notice` (`kr-services::notices`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Notice {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf0312c | size=434B | source=crates/kr-services/src/notices.rs:28
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0312c(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: u8 = 0_u8;
    let mut v14: u64 = 0_u64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6286 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f030fe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v27;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v19]), 0_i64])]) == 65535_i64) {
        v7 = a1;
        v8 = (a1.wrapping_add(1_i64));
        v9 = ((a3.wrapping_add(8_i64)) as i8);
        v10 = (a3.wrapping_add(9_i64));
        if (a3 == -1_i64) {
            v18 = a1;
            v13 = (1_i64 as u8);
            if ((v9 as i64) != -1_i64) {
                v14 = ((a1.wrapping_add(2_i64)) as u64);
                let _ = ((v19.wrapping_add(0_i64)), (a3.wrapping_add(8_i64)));
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v15 = ((a3.wrapping_add(24_i64)) as i128);
                let _ = ((v19.wrapping_add(1_i64)), _mm_loadu_si128(&[v10]));
                let _ = ((v19.wrapping_add(16_i64)), (v15 as i64));
                v16 = sub_1778520(&[0_i64, 0_i64]);
                let _ = sub_ef6286(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                if ((v22.wrapping_add(0_i64)) != 255_i64) {
                    v17 = (sub_cf6ddb(&[0_i64]) as i8);
                    let _ = sub_cd6a26(&[0_i64]);
                    v13 = (((v17 as i64) ^ 1_i64) as u8);
                }
            }
            let _ = sub_f030fe(&[0_i64, 0_i64]);
            v7 = v18;
        } else {
            v11 = (a3.wrapping_add(5_i64));
            let _ = (v19, a3);
            let _ = ((v19.wrapping_add(8_i64)), (v9 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v12 = ((a3.wrapping_add(24_i64)) as i128);
            let _ = ((v19.wrapping_add(9_i64)), _mm_loadu_si128(&[v10]));
            let _ = ((v19.wrapping_add(24_i64)), (v12 as i64));
            v20 = v11;
            if (0_i64 != 0_i64) {
                let _ = ((v21.wrapping_add(0_i64)), v19);
                let _ = ((v21.wrapping_add(1_i64)), 0_i64);
                v23 = 0_i64;
                v24 = 20_i64;
                v25 = 0_i64;
                v26 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_ebd512(&[0_i64]);
        }
        let _ = sub_3f795d(&[0_i64, 0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
    }
}

// evidence=ida-playable | addr=0xf05d57 | size=479B | source=crates/kr-services/src/notices.rs:28
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f05d57(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: u8 = 0_u8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6286 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05f36 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f06049 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v27;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v17]), 0_i64])]) == 65535_i64) {
        v7 = a1;
        v8 = (a1.wrapping_add(1_i64));
        v9 = ((a1.wrapping_add(2_i64)) as u64);
        v20 = (a1.wrapping_add(9_i64));
        let _ = ((v19.wrapping_add(4_i64)), (a1.wrapping_add(7_i64)));
        let _ = ((v19.wrapping_add(2_i64)), (a1.wrapping_add(5_i64)));
        let _ = (v19, _mm_loadu_si128(&[(a1.wrapping_add(3_i64))]));
        v10 = ((a3.wrapping_add(8_i64)) as i8);
        v11 = (a3.wrapping_add(9_i64));
        if (a3 == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            if (((v10 as i64) == -1_i64) || ({ let _ = ({ let _ = (v17.wrapping_add(0_i64)); (a3.wrapping_add(8_i64)) }); ({ let _ = ({ v14 = ((a3.wrapping_add(24_i64)) as i128); (v14 as i64) }); ({ let _ = ({ let _ = (v17.wrapping_add(1_i64)); _mm_loadu_si128(&[v11]) }); ({ let _ = ({ let _ = (v17.wrapping_add(16_i64)); (v14 as i64) }); ({ let _ = ({ v15 = sub_1778520(&[0_i64, 0_i64]); (v15 as i64) }); ({ let _ = sub_ef6286(&[0_i64, 0_i64]); ({ let _ = sub_cd6a26(&[0_i64]); ((v22.wrapping_add(0_i64)) == 255_i64) }) }) }) }) }) }) })) {
                v16 = (0_i64 as u8);
            } else {
                v16 = (sub_cf6ddb(&[0_i64]) as u8);
                let _ = sub_cd6a26(&[0_i64]);
            }
            let _ = sub_f05f36(&[0_i64, a2, 0_i64]);
        } else {
            v12 = (a3.wrapping_add(5_i64));
            let _ = (v17, a3);
            let _ = ((v17.wrapping_add(8_i64)), (v10 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v13 = ((a3.wrapping_add(24_i64)) as i128);
            let _ = ((v17.wrapping_add(9_i64)), _mm_loadu_si128(&[v11]));
            let _ = ((v17.wrapping_add(24_i64)), (v13 as i64));
            v18 = v12;
            if (0_i64 != 0_i64) {
                let _ = ((v21.wrapping_add(0_i64)), v17);
                let _ = ((v21.wrapping_add(1_i64)), 0_i64);
                v23 = 0_i64;
                v24 = 20_i64;
                v25 = 0_i64;
                v26 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_f05f36(&[0_i64, a2, 0_i64]);
            let _ = sub_ebd512(&[0_i64]);
        }
        let _ = sub_3f795d(&[0_i64, 0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_f06049(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf06578 | size=479B | source=crates/kr-services/src/notices.rs:28
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f06578(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: u8 = 0_u8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6286 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f06049 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f06757 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v27;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v17]), 0_i64])]) == 65535_i64) {
        v7 = a1;
        v8 = (a1.wrapping_add(1_i64));
        v9 = ((a1.wrapping_add(2_i64)) as u64);
        v20 = (a1.wrapping_add(9_i64));
        let _ = ((v19.wrapping_add(4_i64)), (a1.wrapping_add(7_i64)));
        let _ = ((v19.wrapping_add(2_i64)), (a1.wrapping_add(5_i64)));
        let _ = (v19, _mm_loadu_si128(&[(a1.wrapping_add(3_i64))]));
        v10 = ((a3.wrapping_add(8_i64)) as i8);
        v11 = (a3.wrapping_add(9_i64));
        if (a3 == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            if (((v10 as i64) == -1_i64) || ({ let _ = ({ let _ = (v17.wrapping_add(0_i64)); (a3.wrapping_add(8_i64)) }); ({ let _ = ({ v14 = ((a3.wrapping_add(24_i64)) as i128); (v14 as i64) }); ({ let _ = ({ let _ = (v17.wrapping_add(1_i64)); _mm_loadu_si128(&[v11]) }); ({ let _ = ({ let _ = (v17.wrapping_add(16_i64)); (v14 as i64) }); ({ let _ = ({ v15 = sub_1778520(&[0_i64, 0_i64]); (v15 as i64) }); ({ let _ = sub_ef6286(&[0_i64, 0_i64]); ({ let _ = sub_cd6a26(&[0_i64]); ((v22.wrapping_add(0_i64)) == 255_i64) }) }) }) }) }) }) })) {
                v16 = (0_i64 as u8);
            } else {
                v16 = (sub_cf6ddb(&[0_i64]) as u8);
                let _ = sub_cd6a26(&[0_i64]);
            }
            let _ = sub_f06757(&[0_i64, a2, 0_i64]);
        } else {
            v12 = (a3.wrapping_add(5_i64));
            let _ = (v17, a3);
            let _ = ((v17.wrapping_add(8_i64)), (v10 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v13 = ((a3.wrapping_add(24_i64)) as i128);
            let _ = ((v17.wrapping_add(9_i64)), _mm_loadu_si128(&[v11]));
            let _ = ((v17.wrapping_add(24_i64)), (v13 as i64));
            v18 = v12;
            if (0_i64 != 0_i64) {
                let _ = ((v21.wrapping_add(0_i64)), v17);
                let _ = ((v21.wrapping_add(1_i64)), 0_i64);
                v23 = 0_i64;
                v24 = 20_i64;
                v25 = 0_i64;
                v26 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_f06757(&[0_i64, a2, 0_i64]);
            let _ = sub_ebd512(&[0_i64]);
        }
        let _ = sub_3f795d(&[0_i64, 0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_f06049(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf0c392 | size=385B | source=crates/kr-services/src/notices.rs:72
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0c392(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0c513 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v18;
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v11.wrapping_add(0_i64)), a1);
    let _ = ((v11.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v15 as i64)]), 0_i64])]) == 65535_i64) {
        v8 = (a3.wrapping_add(1_i64));
        if (a3 == -1_i64) {
            v16 = (a3.wrapping_add(3_i64));
            v15 = (_mm_loadu_si128(&[v8]) as i128);
            v9 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (v9, 1_i64);
            let _ = ((v9.wrapping_add(1_i64)), 1_i64);
            v10 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (v10, v6);
            let _ = ((v10.wrapping_add(1_i64)), v7);
            let _ = sub_f0c513(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
        } else {
            v12 = a3;
            v13 = (_mm_loadu_si128(&[v8]) as i128);
            v14 = (a3.wrapping_add(3_i64));
            if (0_i64 != 0_i64) {
                let _ = ((v19.wrapping_add(0_i64)), v12);
                let _ = ((v19.wrapping_add(1_i64)), 0_i64);
                let _ = (((v15 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v15 as i64).wrapping_add(1_i64)), 20_i64);
                v16 = 0_i64;
                v17 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_ee675e(&[0_i64]);
    }
}

// evidence=ida-playable | addr=0xf0cbcb | size=1869B | source=crates/kr-services/src/notices.rs:164
// attributed_module=kr_services::notices | attr_crate=kr-services | attr_source=crates/kr-services/src/notices.rs:164 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0cbcb(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) -> i64 {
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
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4921 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec6c2b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0bf48 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v9 = (a3.wrapping_add(4_i64));
                v10 = (a3.wrapping_add(5_i64));
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v11, a3, 424_i64]);
                v12 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v12.wrapping_add(1_i64)));
                v13 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v13, a4);
                let _ = ((v13.wrapping_add(1_i64)), a5);
                v14 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v16 = (a2.wrapping_add(101_i64));
                let _ = ((v61.wrapping_add(15_i64)), v12);
                let _ = ((((v61.wrapping_add(0_i64)) as u8) as i64), 15_i64);
                _pc = 2;
            }
            2 => {
                let _ = ((v61.wrapping_add(1_i64)), v11);
                let _ = ((((v61.wrapping_add(16_i64)) as u8) as i64), 1_i64);
                return sub_ee8961(&[0_i64]);
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 5 } else { 7 };
            }
            5 => {
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v11, a3, 424_i64]);
                v17 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v17.wrapping_add(1_i64)));
                v18 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v18, a4);
                let _ = ((v18.wrapping_add(1_i64)), a5);
                v19 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v16 = (a2.wrapping_add(101_i64));
                let _ = ((v61.wrapping_add(15_i64)), v17);
                let _ = ((((v61.wrapping_add(0_i64)) as u8) as i64), 16_i64);
                _pc = 2;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = sub_ec6c2b(&[(0_i64.wrapping_add(516_i64)), 0_i64]);
                return sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 11 } else { 13 };
            }
            11 => {
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v11, a3, 424_i64]);
                v22 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v22.wrapping_add(1_i64)));
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v23, a4);
                let _ = ((v23.wrapping_add(1_i64)), a5);
                v24 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v16 = (a2.wrapping_add(101_i64));
                let _ = ((v61.wrapping_add(15_i64)), v22);
                let _ = ((((v61.wrapping_add(0_i64)) as u8) as i64), 17_i64);
                _pc = 2;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v11, a3, 424_i64]);
                v26 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v26.wrapping_add(1_i64)));
                v27 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v27, a4);
                let _ = ((v27.wrapping_add(1_i64)), a5);
                v28 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v16 = (a2.wrapping_add(101_i64));
                let _ = ((v61.wrapping_add(15_i64)), v26);
                let _ = ((((v61.wrapping_add(0_i64)) as u8) as i64), 18_i64);
                _pc = 2;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 17 } else { 21 };
            }
            17 => {
                _pc = if (0_i64 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = ((v57 as i64), (a3.wrapping_add(3_i64)));
                let _ = (((v57 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v61.wrapping_add(0_i64)), 0_i64);
                let _ = ((v61.wrapping_add(1_i64)), 20_i64);
                let _ = ((v61.wrapping_add(2_i64)), 0_i64);
                let _ = ((v61.wrapping_add(3_i64)), 20_i64);
                let _ = ((v61.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 19;
            }
            19 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                v48 = a3;
                return sub_ec4921(&[0_i64, 0_i64]);
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = qmemcpy(&[v61, a3, 0_i64]);
                let _ = sub_f0bf48(&[0_i64, (0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64))]);
                let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(6_i64))]);
                let _ = qmemcpy(&[(v62.wrapping_add(24_i64)), v60, 48_i64]);
                let _ = ((v62.wrapping_add(2360_i64)), 0_i64);
                let _ = (BYTE8(&[(v59 as i64)]), ((v61.wrapping_add(52_i64)) & 1_i64));
                let _ = (((v58 as i64).wrapping_add(1_i64)), a4);
                let _ = ((v59 as i64), a5);
                v30 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v30.wrapping_add(1_i64)));
                v31 = sub_ea9107(&[0_i64, 0_i64]);
                v32 = ((v58 as i64) as i128);
                v33 = ((v59 as i64) as i128);
                let _ = (v31, (v57 as i64));
                let _ = ((v31.wrapping_add(1_i64)), (v32 as i64));
                let _ = ((v31.wrapping_add(2_i64)), (v33 as i64));
                v34 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v36 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v38 = v37;
                let _ = sub_b56ba0(&[]);
                v39 = 0_i64;
                v40 = 0_i64;
                _pc = 22;
            }
            22 => {
                v41 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v41 == 0_i64) { 22 } else { 23 };
            }
            23 => {
                v42 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v39 != 1_i64) { 24 } else { 33 };
            }
            24 => {
                _pc = if (v42 >= 0_i64) { 25 } else { 31 };
            }
            25 => {
                v53 = sub_cd279b(&[0_i64]);
                v55 = v49;
                v44 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v44, 204_i64);
                let _ = ((v44.wrapping_add(8_i64)), 0_i64);
                let _ = ((v44.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v44.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v44.wrapping_add(32_i64)), v40);
                let _ = ((v44.wrapping_add(40_i64)), v41);
                let _ = ((v44.wrapping_add(48_i64)), 0_i64);
                let _ = ((v44.wrapping_add(56_i64)), v36);
                let _ = ((v44.wrapping_add(64_i64)), v38);
                let _ = qmemcpy(&[(v44.wrapping_add(72_i64)), v62, 2368_i64]);
                let _ = ((v44.wrapping_add(2440_i64)), v30);
                let _ = ((v44.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4856_i64)), v53);
                let _ = ((v44.wrapping_add(4864_i64)), v55);
                v50 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                v56 = v41;
                v51 = (v40.wrapping_add(64_i64));
                _pc = if (v51 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v40.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                _pc = if (v50 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 29;
            }
            29 => {
                _pc = 39;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = BUG(&[]);
                _pc = 33;
            }
            33 => {
                _pc = if (v42 < 0_i64) { 34 } else { 36 };
            }
            34 => {
                _pc = 32;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v52 = sub_cd6176(&[0_i64]);
                v54 = v43;
                v44 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v44, 204_i64);
                let _ = ((v44.wrapping_add(8_i64)), 0_i64);
                let _ = ((v44.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v44.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v44.wrapping_add(32_i64)), v40);
                let _ = ((v44.wrapping_add(40_i64)), v41);
                let _ = ((v44.wrapping_add(48_i64)), 0_i64);
                let _ = ((v44.wrapping_add(56_i64)), v36);
                let _ = ((v44.wrapping_add(64_i64)), v38);
                let _ = qmemcpy(&[(v44.wrapping_add(72_i64)), v62, 2368_i64]);
                let _ = ((v44.wrapping_add(2440_i64)), v30);
                let _ = ((v44.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v44.wrapping_add(4856_i64)), v52);
                let _ = ((v44.wrapping_add(4864_i64)), v54);
                v45 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                v56 = v41;
                v46 = (v40.wrapping_add(96_i64));
                _pc = if (v46 != 0_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v40.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 38;
            }
            38 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 39;
            }
            39 => {
                _pc = if (_InterlockedCompareExchange64(&[v44, 132_i64, 204_i64]) != 204_i64) { 40 } else { 41 };
            }
            40 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v44 + 16) + 32LL))(a1: v44);
                _pc = 41;
            }
            41 => {
                v48 = v61;
                return sub_ec4921(&[0_i64, 0_i64]);
            }
            42 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xf0d337 | source=crates/kr-services/src/notices.rs:197 | blocks=62 | chunks=2
#[allow(dead_code)]
struct LocalsF0D337 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    v10: i64,
    v11: i128,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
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
    v50: i128,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i128,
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
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i128,
    v79: i128,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0xf0d337 | source=crates/kr-services/src/notices.rs:197 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f0d337_part0(l: &mut LocalsF0D337, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0adb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0dc73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v51;
            l.v4 = l.a3;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[l.v81]), 0_i64])]) != 65535_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_cfd355(&[0_i64]);
            let _ = sub_f0dc73(&[l.a1]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v7 = (l.a1 as i128);
            l.v8 = ((l.a1.wrapping_add(1_i64)) as i128);
            l.v73 = ((l.a1.wrapping_add(2_i64)) as i128);
            l.v72 = ((l.v8 as i64) as i128);
            l.v71 = ((l.v7 as i64) as i128);
            l.v9 = l.v4;
            l.v10 = (l.v4.wrapping_add(1_i64));
            l.v80 = (l.v4.wrapping_add(5_i64));
            l.v79 = ((l.v4.wrapping_add(3_i64)) as i128);
            l.v78 = ((l.v4.wrapping_add(1_i64)) as i128);
            return Some(if (l.v9 != -1_i64) { 4 } else { 55 });
        }
        4 => {
            let _ = (l.v74, l.v9);
            l.v11 = ((l.v4.wrapping_add(3_i64)) as i128);
            let _ = ((l.v74.wrapping_add(8_i64)), l.v10);
            let _ = ((l.v74.wrapping_add(24_i64)), (l.v11 as i64));
            l.v75 = (l.v4.wrapping_add(5_i64));
            l.v76 = ((l.v4.wrapping_add(3_i64)) as i128);
            l.v12 = (l.v4.wrapping_add(8_i64));
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), 0_i64);
            l.v77 = l.v12;
            l.v62 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_ef6369(&[0_i64, 0_i64]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 5 } else { 53 });
        }
        5 => {
            let _ = qmemcpy(&[l.v82, l.v81, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v81.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v61 as i64)]));
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v62);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v74.wrapping_add(24_i64)) != -1_i64) { 6 } else { 51 });
        }
        6 => {
            l.v70 = l.v9;
            l.v61 = (_mm_load_si128(&[(l.v79 as i64)]) as i128);
            l.v13 = l.v80;
            l.v14 = 0_i64;
            return Some(if ((l.v71 as i64) != -1_i64) { 7 } else { 8 });
        }
        7 => {
            l.v14 = ((l.v71 as i64).wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            l.v15 = 9_i64;
            return Some(if ((l.v71 as i64) != -1_i64) { 9 } else { 10 });
        }
        9 => {
            l.v15 = (l.v72 as i64);
            return Some(10);
        }
        10 => {
            l.v62 = l.v80;
            l.v16 = ((l.v61 as i64).wrapping_add(1_i64));
            l.v52 = l.v14;
            l.v53 = l.v15;
            let _ = ((l.v82.wrapping_add(0_i64)), l.v52);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = sub_eacd58(&[0_i64, 0_i64]);
            l.v17 = ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_efcb4f(&[0_i64, 0_i64, 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64]);
            return Some(if (BYTE8(&[(l.v73 as i64)]) != 0_i64) { 11 } else { 50 });
        }
        11 => {
            l.v18 = (l.v16.wrapping_add((344_i64.wrapping_mul(l.v13))));
            l.v68 = (l.a2.wrapping_add(105_i64));
            l.v69 = l.v4;
            l.v63 = l.a2;
            l.v67 = l.v18;
            return Some(12);
        }
        12 => {
            return Some(if (l.v16 != l.v18) { 13 } else { 49 });
        }
        13 => {
            l.v19 = l.v16;
            l.v16 = (l.v16 as i64).wrapping_add(344_i64);
            return Some(if (((l.v19.wrapping_add(216_i64)) == 4_i64) && (((l.v19.wrapping_add(208_i64)) == 1835365481_i64) && ((l.v19.wrapping_add(64_i64)) != 2_i64))) { 14 } else { 48 });
        }
        14 => {
            let _ = sub_ef0adb(&[0_i64, (0_i64.wrapping_add(64_i64))]);
            return Some(if ((l.v82.wrapping_add(0_i64)) != 2_i64) { 15 } else { 47 });
        }
        15 => {
            let _ = qmemcpy(&[l.v81, l.v82, 136_i64]);
            let _ = sub_cd7810(&[0_i64, ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64))]);
            l.v55 = l.v52;
            l.v56 = l.v53;
            l.v57 = l.v54;
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            l.v20 = l.a2;
            l.v21 = l.v52;
            return Some(if (l.v52 == -1_i64) { 16 } else { 17 });
        }
        16 => {
            l.v21 = 0_i64;
            return Some(17);
        }
        17 => {
            l.v22 = l.v53;
            return Some(if (l.v52 == -1_i64) { 18 } else { 19 });
        }
        18 => {
            l.v22 = 1_i64;
            return Some(19);
        }
        19 => {
            l.v23 = l.v54;
            return Some(if (l.v52 == -1_i64) { 20 } else { 21 });
        }
        20 => {
            l.v23 = 0_i64;
            return Some(21);
        }
        21 => {
            l.v24 = (l.v20.wrapping_add(117_i64));
            let _ = ((l.v20.wrapping_add(117_i64)), (l.v24.wrapping_add(1_i64)));
            l.v25 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (l.v25, l.v21);
            let _ = ((l.v25.wrapping_add(1_i64)), l.v22);
            let _ = ((l.v25.wrapping_add(2_i64)), l.v23);
            l.v66 = l.v24;
            l.v26 = sub_ee5a44(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_ee5b51(&[0_i64, 0_i64]);
            l.v64 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v65 = l.v28;
            let _ = sub_b56ba0(&[]);
            l.v29 = 0_i64;
            l.v30 = 0_i64;
            return Some(22);
        }
        22 => {
            l.v31 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v31 == 0_i64) { 22 } else { 23 });
        }
        23 => {
            l.v32 = l.v55;
            l.v33 = l.v57;
            return Some(if (l.v55 == -1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v33 = 0_i64;
            return Some(25);
        }
        25 => {
            l.v57 = l.v33;
            l.v34 = l.v56;
            return Some(if (l.v55 == -1_i64) { 26 } else { 27 });
        }
        26 => {
            l.v34 = 1_i64;
            return Some(27);
        }
        27 => {
            l.v56 = l.v34;
            return Some(if (l.v55 == -1_i64) { 28 } else { 29 });
        }
        28 => {
            l.v32 = 0_i64;
            return Some(29);
        }
        29 => {
            l.v55 = l.v32;
            l.v35 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            l.v4 = l.v69;
            l.v36 = l.v30;
            l.v18 = l.v67;
            return Some(if (l.v29 == 1_i64) { 30 } else { 36 });
        }
        30 => {
            return Some(if (l.v35 < 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(38);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v60 = (l.v30.wrapping_add(496_i64));
            l.v59 = sub_cd6176(&[0_i64]);
            l.v58 = l.v37;
            l.v38 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (l.v38, 204_i64);
            let _ = ((l.v38.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v38.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v38.wrapping_add(32_i64)), l.v36);
            let _ = ((l.v38.wrapping_add(40_i64)), l.v31);
            let _ = ((l.v38.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(56_i64)), l.v64);
            let _ = ((l.v38.wrapping_add(64_i64)), l.v65);
            let _ = ((l.v38.wrapping_add(72_i64)), l.v55);
            let _ = ((l.v38.wrapping_add(80_i64)), l.v56);
            let _ = ((l.v38.wrapping_add(88_i64)), l.v57);
            let _ = ((l.v38.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(2872_i64)), l.v66);
            let _ = ((l.v38.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5720_i64)), l.v59);
            let _ = ((l.v38.wrapping_add(5728_i64)), l.v58);
            l.v39 = sub_15fc719(&[0_i64, 0_i64, 0_i64]);
            l.v40 = l.v36;
            l.v41 = l.v39;
            l.v52 = l.v31;
            l.v42 = (l.v36.wrapping_add(96_i64));
            return Some(if (l.v42 != 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v43 = l.v41;
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v36.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            l.v41 = l.v43;
            l.v40 = l.v36;
            return Some(35);
        }
        35 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            l.a2 = l.v63;
            return Some(44);
        }
        36 => {
            return Some(if (l.v35 < 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = BUG(&[]);
            return Some(39);
        }
        39 => {
            l.v60 = (l.v30.wrapping_add(312_i64));
            l.v59 = sub_cd279b(&[0_i64]);
            l.v58 = l.v44;
            l.v38 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (l.v38, 204_i64);
            let _ = ((l.v38.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v38.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v38.wrapping_add(32_i64)), l.v36);
            let _ = ((l.v38.wrapping_add(40_i64)), l.v31);
            let _ = ((l.v38.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(56_i64)), l.v64);
            let _ = ((l.v38.wrapping_add(64_i64)), l.v65);
            let _ = ((l.v38.wrapping_add(72_i64)), l.v55);
            let _ = ((l.v38.wrapping_add(80_i64)), l.v56);
            let _ = ((l.v38.wrapping_add(88_i64)), l.v57);
            let _ = ((l.v38.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(2872_i64)), l.v66);
            let _ = ((l.v38.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v38.wrapping_add(5720_i64)), l.v59);
            let _ = ((l.v38.wrapping_add(5728_i64)), l.v58);
            l.v45 = sub_15fc719(&[0_i64, 0_i64, 0_i64]);
            l.v46 = l.v36;
            l.v47 = l.v45;
            l.v52 = l.v31;
            l.v48 = (l.v36.wrapping_add(64_i64));
            return Some(if (l.v48 != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xf0d337 | source=crates/kr-services/src/notices.rs:197 | blocks=40..62
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f0d337_part1(l: &mut LocalsF0D337, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdea8a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebf2f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v49 = l.v47;
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v36.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            l.v47 = l.v49;
            l.v46 = l.v36;
            return Some(41);
        }
        41 => {
            l.a2 = l.v63;
            return Some(if (l.v47 != 0_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v38, 132_i64, 204_i64]) != 204_i64) { 45 } else { 46 });
        }
        45 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v38 + 16) + 32LL))(a1: v38);
            return Some(46);
        }
        46 => {
            let _ = sub_ebf2f9(&[0_i64]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(12);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = sub_cdea8a(&[0_i64]);
            l.v9 = l.v70;
            return Some(51);
        }
        51 => {
            let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_eab653(&[0_i64]);
            return Some(61);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = ((l.v82.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(54);
        }
        54 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(55);
        }
        55 => {
            l.v50 = (l.v10 as i128);
            let _ = ((l.v74.wrapping_add(16_i64)), (l.v4.wrapping_add(3_i64)));
            let _ = (l.v74, (l.v50 as i64));
            return Some(if (0_i64 != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = ((l.v82.wrapping_add(0_i64)), l.v74);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), 20_i64);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(1_i64)), 20_i64);
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(57);
        }
        57 => {
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), 0_i64);
            l.v62 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_ef6369(&[0_i64, 0_i64]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 58 } else { 60 });
        }
        58 => {
            let _ = ((l.v82.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(54);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = qmemcpy(&[l.v82, l.v81, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v81.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v61 as i64)]));
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v62);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(61);
        }
        61 => {
            let _ = sub_ee893f(&[({ let _ = (0_i64, [((l.v72 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = sub_ea9a73(&[0_i64]);
            let _ = free(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf0d337 | size=2364B | source=crates/kr-services/src/notices.rs:197
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0d337(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = LocalsF0D337 {
        a1,
        a2,
        a3,
        a4,
        v10: 0_i64,
        v11: 0_i128,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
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
        v50: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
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
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f0d337_part0(&mut l, _pc),
            1 => sub_f0d337_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf28fe9 | size=1240B | source=crates/kr-services/src/notices.rs:227
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f28fe9(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i8 = 0_i8;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f294c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v23;
                // __m256i v32;
                // __m256i v35;
                // core::panic::Location *v36;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f294c1(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v26 = (a1.wrapping_add(4_i64));
                v7 = (a1 as i128);
                v25 = ((a1.wrapping_add(1_i64)) as i128);
                v24 = ((v7 as i64) as i128);
                v8 = a3;
                v9 = (a3.wrapping_add(1_i64));
                _pc = if (a3 != -1_i64) { 4 } else { 16 };
            }
            4 => {
                let _ = (v33, a3);
                v10 = ((a3.wrapping_add(3_i64)) as i128);
                let _ = ((v33.wrapping_add(8_i64)), v9);
                let _ = ((v33.wrapping_add(24_i64)), (v10 as i64));
                v11 = ((a3.wrapping_add(7_i64)) as i128);
                let _ = (v34, (a3.wrapping_add(5_i64)));
                let _ = (((v29 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = ((v34.wrapping_add(2_i64)), (v11 as i64));
                v30 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 5 } else { 14 };
            }
            5 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(v29 as i64)]));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                _pc = if ((v33.wrapping_add(24_i64)) == -1_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = ((0_i64.wrapping_add(0_i64)), 257_i64);
                let _ = sub_ef229e(&[0_i64, 0_i64]);
                let _ = sub_ee893f(&[({ let _ = (0_i64, [((v25 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
                _pc = 12;
            }
            7 => {
                v28 = (v33.wrapping_add(24_i64));
                v12 = 0_i64;
                _pc = if ((v24 as i64) != -1_i64) { 8 } else { 9 };
            }
            8 => {
                v12 = ((v24 as i64).wrapping_add(1_i64));
                _pc = 9;
            }
            9 => {
                v13 = 9_i64;
                _pc = if ((v24 as i64) != -1_i64) { 10 } else { 11 };
            }
            10 => {
                v13 = (v25 as i64);
                _pc = 11;
            }
            11 => {
                v14 = (v33.wrapping_add(32_i64));
                v27 = v8;
                v15 = (v34.wrapping_add(0_i64));
                let _ = ((v31.wrapping_add(0_i64)), v12);
                let _ = ((v31.wrapping_add(1_i64)), v13);
                let _ = ((0_i64.wrapping_add(0_i64)), v31);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                v16 = (0_i64.wrapping_add(1_i64));
                let _ = sub_efcb4f(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
                v17 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v17.wrapping_add(1_i64)));
                v18 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v18, _mm_loadu_si128(&[((v25 as i64).wrapping_add(8_i64))]));
                v19 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v37 = v17;
                let _ = ((0_i64.wrapping_add(0_i64)), 4100_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), v28);
                let _ = ((0_i64.wrapping_add(2_i64)), v14);
                let _ = ((0_i64.wrapping_add(3_i64)), v15);
                v8 = v27;
                v38 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
                _pc = 12;
            }
            12 => {
                let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 22;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v22 = 0_i64;
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            15 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                v21 = (v9 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a3.wrapping_add(3_i64)));
                let _ = (0_i64, (v21 as i64));
                _pc = if (0_i64 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = (v33, 0_i64);
                let _ = ((v33.wrapping_add(8_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 20_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 20_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = (((v29 as i64).wrapping_add(0_i64)), 0_i64);
                v30 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 19 } else { 21 };
            }
            19 => {
                v22 = v33;
                let _ = (v33, (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = (v33, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(v29 as i64)]));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), 257_i64);
                let _ = sub_ef229e(&[0_i64, 0_i64]);
                let _ = sub_ee893f(&[({ let _ = (0_i64, [((v25 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
                let _ = sub_cd545e(&[0_i64]);
                _pc = 22;
            }
            22 => {
                let _ = sub_ea9a73(&[0_i64]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xcffa0c | size=689B | source=crates/kr-services/src/notices.rs:246
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cffa0c(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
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
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdea8a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea6c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ceab3e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6d5f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfdfd5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v30;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v27 as i64)]), 0_i64])]) == 65535_i64) {
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        v24 = (a1.wrapping_add(32_i64));
        v7 = (a1 as i128);
        v23 = ((a1.wrapping_add(16_i64)) as i128);
        v22 = ((v7 as i64) as i128);
        v8 = a3;
        v9 = (a3.wrapping_add(1_i64));
        if (a3 == -1_i64) {
            v25 = (v9 as i128);
            v26 = (a3.wrapping_add(3_i64));
            let _ = sub_efcb4f(&[0_i64, ({ let _ = (0_i64, [((v25 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, ({ let _ = (0_i64, [((v23 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            let _ = (((v27 as i64).wrapping_add(0_i64)), ((v23 as i64).wrapping_add(8_i64)));
            let _ = (((v27 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            v11 = (v20 as i64);
            let _ = (((v27 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, ({ let _ = (0_i64, [((v20 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            v12 = v11;
            v8 = -1_i64;
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cdea8a(&[0_i64]);
        } else {
            v19 = a3;
            v20 = (v9 as i128);
            v21 = (a3.wrapping_add(3_i64));
            if (0_i64 != 0_i64) {
                let _ = ((v25 as i64), v19);
                let _ = (((v25 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = (((v27 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v27 as i64).wrapping_add(1_i64)), 20_i64);
                v28 = 0_i64;
                v29 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = (((v27 as i64).wrapping_add(0_i64)), ((v23 as i64).wrapping_add(8_i64)));
            let _ = (((v27 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            v10 = ((v25 as i64).wrapping_add(1_i64));
            let _ = (((v27 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), ({ let _ = (0_i64, [((v25 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = (((v27 as i64).wrapping_add(0_i64)), 257_i64);
        let _ = sub_ef229e(&[0_i64, 0_i64]);
        v28 = (v23 as i64);
        v27 = (_mm_load_si128(&[(v22 as i64)]) as i128);
        let _ = sub_cea6c5(&[0_i64]);
        v14 = sub_cfdfd5(&[0_i64]);
        if (v14 == 0_i64) {
            let _ = sub_225610(&[0_i64]);
        }
        v15 = sub_cf6d5f(&[0_i64, 0_i64]);
        v17 = v16;
        v18 = sub_cd27c1(&[0_i64, 0_i64]);
        let _ = (v18, (if (v8 == -1_i64) { 1_i64 } else { 0_i64 }));
        let _ = sub_ceab3e(&[0_i64, 0_i64, 0_i64]);
        // ++*v17;
        let _ = __writefsbyte(&[4294965384_i64, 1_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cea6c5(&[a1]);
    }
}

// evidence=ida-playable | addr=0xd00067 | size=617B | source=crates/kr-services/src/notices.rs:246
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d00067(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdea8a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d002d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v24;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v21 as i64)]), 0_i64])]) == 65535_i64) {
        v7 = (a1 as i128);
        v15 = ((a1.wrapping_add(1_i64)) as i128);
        v14 = ((v7 as i64) as i128);
        v8 = a3;
        v9 = (a3.wrapping_add(1_i64));
        if (a3 == -1_i64) {
            v19 = (_mm_loadu_si128(&[v9]) as i128);
            v20 = (a3.wrapping_add(3_i64));
            let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, ({ let _ = (0_i64, [((v14 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            let _ = (((v21 as i64).wrapping_add(0_i64)), (v14 as i64));
            let _ = (((v21 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            v11 = ((v17 as i64).wrapping_add(0_i64));
            let _ = (((v21 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), 0_i64]);
            v12 = v11;
            v8 = -1_i64;
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cdea8a(&[0_i64]);
        } else {
            v16 = a3;
            v17 = (_mm_loadu_si128(&[v9]) as i128);
            v18 = (a3.wrapping_add(3_i64));
            if (0_i64 != 0_i64) {
                let _ = (((v19 as i64).wrapping_add(0_i64)), v16);
                let _ = (((v19 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = (((v21 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v21 as i64).wrapping_add(1_i64)), 20_i64);
                v22 = 0_i64;
                v23 = 20_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = (((v21 as i64).wrapping_add(0_i64)), (v14 as i64));
            let _ = (((v21 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            v10 = ((v19 as i64).wrapping_add(1_i64));
            let _ = (((v21 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = (((v21 as i64).wrapping_add(0_i64)), 257_i64);
        let _ = sub_ef229e(&[0_i64, 0_i64]);
        v13 = (v15 as i64);
        let _ = (((v21 as i64).wrapping_add(0_i64)), 17_i64);
        let _ = (((v21 as i64).wrapping_add(1_i64)), ((v15 as i64).wrapping_add(1_i64)));
        v22 = (((((v22 as i64) >> 8) << 8) | (((if (v8 == -1_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
        let _ = sub_d002d0(&[0_i64, 0_i64]);
        let _ = sub_d0032d(&[0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d0032d(&[({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 })]);
    }
}

// evidence=ida-playable | addr=0xcffcbd | size=82B | source=crates/kr-services/src/notices.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cffcbd(mut a1: i64, mut a2: i64) -> i64 {
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_ceb501 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a1 == 1_i64) {
        let _ = ((v4.wrapping_add(1_i64)), 0_i64);
        let _ = ((v4.wrapping_add(2_i64)), 7_i64);
        let _ = ((((v4.wrapping_add(3_i64)) as u32) as i64), 1036831949_i64);
        let _ = ((v4.wrapping_add(0_i64)), -9223372036854775792_i64);
        let _ = ({ let _ = (a2.wrapping_add(8_i64)); v4 });
    }
    return sub_ceb501(&[a2]);
    0_i64
}

// evidence=ida-playable | addr=0xcffd0f | size=847B | source=crates/kr-services/src/notices.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cffd0f(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) -> i64 {
    let mut result: i64 = 0_i64;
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
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0bf48 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_f0bf48(&[v33, (a1.wrapping_add(702_i64)), (a1.wrapping_add(703_i64))]);
                let _ = sub_30da80(&[v34, a2, a3]);
                let _ = qmemcpy(&[(v34.wrapping_add(24_i64)), v33, 48_i64]);
                let _ = ((v34.wrapping_add(2360_i64)), 0_i64);
                v9 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v9.wrapping_add(1_i64)));
                v10 = sub_cd27c1(&[8_i64, 32_i64]);
                let _ = (v10, 0_i64);
                let _ = ((v10.wrapping_add(1_i64)), 20_i64);
                let _ = ((v10.wrapping_add(2_i64)), a4);
                let _ = ((v10.wrapping_add(3_i64)), a5);
                v11 = sub_ee5a44(&[(a1.wrapping_add(105_i64)), v9, v10, 0_i64]);
                let _ = sub_cea3ff(&[v11]);
                v12 = sub_ee5b80(&[(a1.wrapping_add(94_i64)), (a1.wrapping_add(95_i64))]);
                v14 = v13;
                let _ = sub_b56ba0(&[]);
                v15 = 0_i64;
                v16 = 0_i64;
                _pc = 1;
            }
            1 => {
                v17 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v17 == 0_i64) { 1 } else { 2 };
            }
            2 => {
                v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v15 == 1_i64) { 3 } else { 10 };
            }
            3 => {
                _pc = if (v18 >= 0_i64) { 4 } else { 8 };
            }
            4 => {
                v28 = sub_cd6176(&[v16]);
                v30 = v19;
                v20 = sub_cd27c1(&[128_i64, 4992_i64]);
                let _ = (v20, 204_i64);
                let _ = ((v20.wrapping_add(8_i64)), 0_i64);
                let _ = ((v20.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v20.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v20.wrapping_add(32_i64)), v16);
                let _ = ((v20.wrapping_add(40_i64)), v17);
                let _ = ((v20.wrapping_add(48_i64)), 0_i64);
                let _ = ((v20.wrapping_add(56_i64)), v12);
                let _ = ((v20.wrapping_add(64_i64)), v14);
                let _ = qmemcpy(&[(v20.wrapping_add(72_i64)), v34, 2368_i64]);
                let _ = ((v20.wrapping_add(2440_i64)), v9);
                let _ = ((v20.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4856_i64)), v28);
                let _ = ((v20.wrapping_add(4864_i64)), v30);
                v21 = sub_15fc719(&[(v16.wrapping_add(62_i64)), v20, v20]);
                v32 = v17;
                v22 = (v16.wrapping_add(96_i64));
                _pc = if (v22 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ({ let _ = (v22.wrapping_add((((((v16.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v32 });
                _pc = 6;
            }
            6 => {
                let _ = sub_19d2520(&[(v16.wrapping_add(16_i64)), v21]);
                _pc = 18;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = BUG(&[]);
                _pc = 10;
            }
            10 => {
                _pc = if (v18 < 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 9;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v29 = sub_cd279b(&[v16]);
                v31 = v23;
                v20 = sub_cd27c1(&[128_i64, 4992_i64]);
                let _ = (v20, 204_i64);
                let _ = ((v20.wrapping_add(8_i64)), 0_i64);
                let _ = ((v20.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v20.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v20.wrapping_add(32_i64)), v16);
                let _ = ((v20.wrapping_add(40_i64)), v17);
                let _ = ((v20.wrapping_add(48_i64)), 0_i64);
                let _ = ((v20.wrapping_add(56_i64)), v12);
                let _ = ((v20.wrapping_add(64_i64)), v14);
                let _ = qmemcpy(&[(v20.wrapping_add(72_i64)), v34, 2368_i64]);
                let _ = ((v20.wrapping_add(2440_i64)), v9);
                let _ = ((v20.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4856_i64)), v29);
                let _ = ((v20.wrapping_add(4864_i64)), v31);
                v24 = sub_15fc719(&[(v16.wrapping_add(39_i64)), v20, v20]);
                v32 = v17;
                v25 = (v16.wrapping_add(64_i64));
                _pc = if (v25 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = ({ let _ = (v25.wrapping_add((((((v16.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v32 });
                _pc = 15;
            }
            15 => {
                _pc = if (v24 != 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_19d4920(&[v16, v24]);
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                result = _InterlockedCompareExchange64(&[v20, 132_i64, 204_i64]);
                _pc = if (result != 204_i64) { 19 } else { 21 };
            }
            19 => {
                return v20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                return result;
            }
            22 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xd0005e | size=9B | source=crates/kr-services/src/notices.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0005e(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d0032d(&[(a1.wrapping_add(16_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf0d318 | size=26B | source=crates/kr-services/src/notices.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0d318(mut a1: i64, mut a2: i64) -> i64 {
    #[allow(non_snake_case)] let sub_357be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_357be0(&[(a1.wrapping_add(8_i64)), (a1.wrapping_add(16_i64)), a2, (a2.wrapping_add(1_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf0d332 | size=5B | source=crates/kr-services/src/notices.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0d332() -> i64 {
    #[allow(non_snake_case)] let sub_f0dc73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_f0dc73(&[]);
    0_i64
}
