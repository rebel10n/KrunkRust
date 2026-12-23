// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/referral.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xd00c0a | size=738B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d00c0a(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00eec = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v22;
    // __m256i v28;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v10 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v11 = (v10 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v27 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = ((v11 as i64) as i128);
            v12 = (_mm_loadu_si128(&[a1]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
            let _ = (0_i64, (v12 as i64));
            v13 = 13_i64;
            if ((v26 as i64) != 3_i64) {
                v13 = ((v27 as i64).wrapping_add(1_i64));
            }
            v14 = 0_i64;
            if ((v26 as i64) != 3_i64) {
                v14 = (v27 as i64);
            }
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ({ let _ = 0_i64; ({ let _ = a2; ({ let _ = (0_i64.wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) });
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v18 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = (v10 as i128);
            v27 = ((v18 as i64) as i128);
            if ((v26 as i64) != 0_i64) {
                v19 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v25 = (0_i64.wrapping_add(2_i64));
                    v24 = (0_i64 as i128);
                }
                let _ = ((v29 as i64), 0_i64);
                v30 = 0_i64;
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v29 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v21 = (a1 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v21 as i64));
                v23 = v25;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = (0_i64, a2);
            } else {
                v20 = (_mm_loadu_si128(&[a1]) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v20 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v23 = 0_i64;
            }
            let _ = sub_d00eec(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cd6a26(&[a1]);
    }
}

// evidence=ida-playable | addr=0xd014b5 | size=738B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d014b5(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d01797 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v22;
    // __m256i v28;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v10 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v11 = (v10 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v27 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = ((v11 as i64) as i128);
            v12 = (_mm_loadu_si128(&[a1]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
            let _ = (0_i64, (v12 as i64));
            v13 = 13_i64;
            if ((v26 as i64) != 3_i64) {
                v13 = ((v27 as i64).wrapping_add(1_i64));
            }
            v14 = 0_i64;
            if ((v26 as i64) != 3_i64) {
                v14 = (v27 as i64);
            }
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ({ let _ = 0_i64; ({ let _ = a2; ({ let _ = (0_i64.wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) });
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v18 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = (v10 as i128);
            v27 = ((v18 as i64) as i128);
            if ((v26 as i64) != 0_i64) {
                v19 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v25 = (0_i64.wrapping_add(2_i64));
                    v24 = (0_i64 as i128);
                }
                let _ = ((v29 as i64), 0_i64);
                v30 = 0_i64;
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v29 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v21 = (a1 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v21 as i64));
                v23 = v25;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = (0_i64, a2);
            } else {
                v20 = (_mm_loadu_si128(&[a1]) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v20 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v23 = 0_i64;
            }
            let _ = sub_d01797(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cd6a26(&[a1]);
    }
}

// evidence=ida-playable | addr=0xd01cbf | size=738B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d01cbf(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d01fa1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v22;
    // __m256i v28;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v10 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v11 = (v10 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v27 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = ((v11 as i64) as i128);
            v12 = (_mm_loadu_si128(&[a1]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
            let _ = (0_i64, (v12 as i64));
            v13 = 13_i64;
            if ((v26 as i64) != 3_i64) {
                v13 = ((v27 as i64).wrapping_add(1_i64));
            }
            v14 = 0_i64;
            if ((v26 as i64) != 3_i64) {
                v14 = (v27 as i64);
            }
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ({ let _ = 0_i64; ({ let _ = a2; ({ let _ = (0_i64.wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) });
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v18 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = (v10 as i128);
            v27 = ((v18 as i64) as i128);
            if ((v26 as i64) != 0_i64) {
                v19 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v25 = (0_i64.wrapping_add(2_i64));
                    v24 = (0_i64 as i128);
                }
                let _ = ((v29 as i64), 0_i64);
                v30 = 0_i64;
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v29 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v21 = (a1 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v21 as i64));
                v23 = v25;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = (0_i64, a2);
            } else {
                v20 = (_mm_loadu_si128(&[a1]) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v20 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v23 = 0_i64;
            }
            let _ = sub_d01fa1(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cd6a26(&[a1]);
    }
}

// evidence=ida-playable | addr=0xd024ce | size=764B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d024ce(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d027ca = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v22;
    // __m256i v28;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v10 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v11 = (v10 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v27 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = ((v11 as i64) as i128);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            v29 = (a1.wrapping_add(32_i64));
            v12 = (_mm_loadu_si128(&[a1]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
            let _ = (0_i64, (v12 as i64));
            v13 = 13_i64;
            if ((v26 as i64) != 3_i64) {
                v13 = ((v27 as i64).wrapping_add(1_i64));
            }
            v14 = 0_i64;
            if ((v26 as i64) != 3_i64) {
                v14 = (v27 as i64);
            }
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ({ let _ = 0_i64; ({ let _ = a2; ({ let _ = (0_i64.wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) });
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v18 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = (v10 as i128);
            v27 = ((v18 as i64) as i128);
            if ((v26 as i64) != 0_i64) {
                v19 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v25 = (0_i64.wrapping_add(2_i64));
                    v24 = (0_i64 as i128);
                }
                let _ = ((v30 as i64), 0_i64);
                v31 = 0_i64;
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v30 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v31);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v29 = (a1.wrapping_add(32_i64));
                v21 = (a1 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v21 as i64));
                v23 = v25;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = (0_i64, a2);
            } else {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v29 = (a1.wrapping_add(32_i64));
                v20 = (_mm_loadu_si128(&[a1]) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v20 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v23 = 0_i64;
            }
            let _ = sub_d027ca(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cd6a26(&[a1]);
    }
}

// evidence=ida-playable | addr=0xefcf36 | size=818B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efcf36(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efd268 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efd4ca = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v21;
    // __m256i v26;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v7 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v8 = (v7 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v25 = ((a3.wrapping_add(24_i64)) as i128);
            v24 = ((v8 as i64) as i128);
            v23 = (a1.wrapping_add(48_i64));
            v9 = (_mm_loadu_si128(&[a1]) as i128);
            v10 = ((a1.wrapping_add(16_i64)) as i128);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            v22 = ((a1.wrapping_add(32_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (v10 as i64));
            let _ = (0_i64, (v9 as i64));
            v11 = 13_i64;
            if ((v24 as i64) != 3_i64) {
                v11 = ((v25 as i64).wrapping_add(1_i64));
            }
            v12 = 0_i64;
            if ((v24 as i64) != 3_i64) {
                v12 = (v25 as i64);
            }
            let _ = sub_ea90c1(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), a2);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = sub_efd268(&[0_i64, a2]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v13 = ((a3.wrapping_add(24_i64)) as i128);
            v24 = (v7 as i128);
            v25 = ((v13 as i64) as i128);
            if ((v24 as i64) != 0_i64) {
                v14 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v20 = (0_i64.wrapping_add(2_i64));
                    v19 = (0_i64 as i128);
                }
                let _ = ((v28 as i64), 0_i64);
                v29 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v28 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v29);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v23 = (a1.wrapping_add(48_i64));
                v17 = (a1 as i128);
                v18 = ((a1.wrapping_add(16_i64)) as i128);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v22 = ((a1.wrapping_add(32_i64)) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (v18 as i64));
                let _ = (0_i64, (v17 as i64));
                v27 = v20;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v19 as i64)]));
                let _ = (0_i64, a2);
            } else {
                v23 = (a1.wrapping_add(48_i64));
                v15 = (_mm_loadu_si128(&[a1]) as i128);
                v16 = ((a1.wrapping_add(16_i64)) as i128);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v22 = ((a1.wrapping_add(32_i64)) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (v16 as i64));
                let _ = (0_i64, (v15 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v27 = 0_i64;
            }
            let _ = sub_efd268(&[0_i64, a2]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_efd4ca(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf07b69 | size=738B | source=crates/kr-services/src/referral.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f07b69(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f07e4b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v22;
    // __m256i v28;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) {
        v10 = (a3.wrapping_add(8_i64));
        if (a3 == 1_i64) {
            v11 = (v10 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v27 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = ((v11 as i64) as i128);
            v12 = (_mm_loadu_si128(&[a1]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
            let _ = (0_i64, (v12 as i64));
            v13 = 13_i64;
            if ((v26 as i64) != 3_i64) {
                v13 = ((v27 as i64).wrapping_add(1_i64));
            }
            v14 = 0_i64;
            if ((v26 as i64) != 3_i64) {
                v14 = (v27 as i64);
            }
            let _ = sub_ea90c1(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ({ let _ = 0_i64; ({ let _ = a2; ({ let _ = (0_i64.wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) });
            let _ = sub_cd545e(&[0_i64]);
        } else {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v18 = ((a3.wrapping_add(24_i64)) as i128);
            v26 = (v10 as i128);
            v27 = ((v18 as i64) as i128);
            if ((v26 as i64) != 0_i64) {
                v19 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                } else {
                    v25 = (0_i64.wrapping_add(2_i64));
                    v24 = (0_i64 as i128);
                }
                let _ = ((v29 as i64), 0_i64);
                v30 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
                    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                }
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v29 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v30);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v21 = (a1 as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v21 as i64));
                v23 = v25;
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = (0_i64, a2);
            } else {
                v20 = (_mm_loadu_si128(&[a1]) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(16_i64)));
                let _ = (0_i64, (v20 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), a2);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
                v23 = 0_i64;
            }
            let _ = sub_f07e4b(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_cd6a26(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf343bd | size=1967B | source=crates/kr-services/src/referral.rs:55
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f343bd(mut a1: i64) -> i64 {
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
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f08093 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f100ce = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v24;
                // __m256i v28;
                let _ = ((v31.wrapping_add(0_i64)), 0_i64);
                let _ = ((v31.wrapping_add(2_i64)), 0_i64);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = ((v25.wrapping_add(0_i64)), (v32.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = qmemcpy(&[(v32.wrapping_add(1_i64)), v31, 24_i64]);
                let _ = ((((v32.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                v2 = (a1.wrapping_add(5616_i64));
                v3 = (a1.wrapping_add(5624_i64));
                let _ = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = ((a1.wrapping_add(4153_i64)), 0_i64);
                let _ = sub_f100ce(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v3.wrapping_add(400_i64))]); 0_i64 })]);
                let _ = ((v29 as i64), 0_i64);
                v30 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 4 } else { 41 };
            }
            4 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 5 } else { 40 };
            }
            5 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 6 } else { 39 };
            }
            6 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 7 } else { 38 };
            }
            7 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v31.wrapping_add(7_i64)), (v29 as i64));
                let _ = (((v31.wrapping_add(2_i64)).wrapping_add(7_i64)), v30);
                let _ = ((v32.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v32.wrapping_add(0_i64)) as u8) as i64), 0_i64);
                let _ = sub_ef229e(&[a1, 0_i64]);
                _pc = if (sub_a544d0(&[]) != 0_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = ((v32.wrapping_add(0_i64)), a1);
                let _ = ((((v32.wrapping_add(1_i64)) as u8) as i64), 5_i64);
                let _ = qmemcpy(&[((v32.wrapping_add(1_i64)).wrapping_add(1_i64)), v31, 31_i64]);
                return sub_f08093(&[a1]);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = ({ let _ = 0_i64; ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5616_i64))]); 0_i64 }) });
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), v31, 31_i64]);
                v5 = sub_edd1a4(&[({ let _ = (0_i64.wrapping_shr((56_i64 as u32))); ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((v31.wrapping_add(1_i64)).wrapping_add(7_i64))]); 0_i64 }); ({ let _ = 0_i64; 0_i64 }) }) })]);
                _pc = if ((v5 != 0_i64) && (v5 == 5_i64)) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                _pc = 13;
            }
            12 => {
                let _ = ((v33 as i64), 0_i64);
                v34 = 0_i64;
                _pc = 13;
            }
            13 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((((v32.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 14 } else { 16 };
            }
            14 => {
                let _ = ((v25.wrapping_add(0_i64)), (v32.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            15 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                let _ = qmemcpy(&[v25, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v32.wrapping_add(3_i64)), v34);
                let _ = ((v32.wrapping_add(1_i64)), (v33 as i64));
                let _ = ((((v32.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (v32, 0_i64);
                v6 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v6.wrapping_add(1_i64)));
                v7 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v7, v32, 32_i64]);
                v8 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v10 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(760_i64))]); 0_i64 })]);
                v12 = v11;
                let _ = sub_b56ba0(&[]);
                v13 = 0_i64;
                v14 = 0_i64;
                _pc = 17;
            }
            17 => {
                v15 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v15 == 0_i64) { 17 } else { 18 };
            }
            18 => {
                v16 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v13 != 1_i64) { 19 } else { 28 };
            }
            19 => {
                _pc = if (v16 >= 0_i64) { 20 } else { 26 };
            }
            20 => {
                v27 = sub_cd279b(&[0_i64]);
                v26 = v21;
                v18 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v18, 204_i64);
                let _ = ((v18.wrapping_add(8_i64)), 0_i64);
                let _ = ((v18.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v18.wrapping_add(32_i64)), v14);
                let _ = ((v18.wrapping_add(40_i64)), v15);
                let _ = ((v18.wrapping_add(48_i64)), 0_i64);
                let _ = ((v18.wrapping_add(56_i64)), v10);
                let _ = ((v18.wrapping_add(64_i64)), v12);
                let _ = ((v18.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v18.wrapping_add(2240_i64)), v6);
                let _ = ((v18.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4456_i64)), v27);
                let _ = ((v18.wrapping_add(4464_i64)), v26);
                v22 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v25.wrapping_add(0_i64)), v15);
                v23 = (v14.wrapping_add(64_i64));
                _pc = if (v23 != 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v14.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 22;
            }
            22 => {
                _pc = if (v22 != 0_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 24;
            }
            24 => {
                _pc = 34;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = BUG(&[]);
                _pc = 28;
            }
            28 => {
                _pc = if (v16 < 0_i64) { 29 } else { 31 };
            }
            29 => {
                _pc = 27;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v27 = sub_cd6176(&[0_i64]);
                v26 = v17;
                v18 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v18, 204_i64);
                let _ = ((v18.wrapping_add(8_i64)), 0_i64);
                let _ = ((v18.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v18.wrapping_add(32_i64)), v14);
                let _ = ((v18.wrapping_add(40_i64)), v15);
                let _ = ((v18.wrapping_add(48_i64)), 0_i64);
                let _ = ((v18.wrapping_add(56_i64)), v10);
                let _ = ((v18.wrapping_add(64_i64)), v12);
                let _ = ((v18.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v18.wrapping_add(2240_i64)), v6);
                let _ = ((v18.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v18.wrapping_add(4456_i64)), v27);
                let _ = ((v18.wrapping_add(4464_i64)), v26);
                v19 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v25.wrapping_add(0_i64)), v15);
                v20 = (v14.wrapping_add(96_i64));
                _pc = if (v20 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v14.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 33;
            }
            33 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 34;
            }
            34 => {
                _pc = if (_InterlockedCompareExchange64(&[v18, 132_i64, 204_i64]) != 204_i64) { 35 } else { 36 };
            }
            35 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v18 + 16) + 32LL))(a1: v18);
                _pc = 36;
            }
            36 => {
                return sub_ea9a73(&[0_i64]);
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                let _ = ((v25.wrapping_add(0_i64)), (v32.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            42 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xefb986 | size=1103B | source=crates/kr-services/src/referral.rs:62
// attributed_module=kr_services::referral | attr_crate=kr-services | attr_source=crates/kr-services/src/referral.rs:62 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efb986(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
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
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v31;
                // __m256i v40;
                v8 = (a1.wrapping_add(702_i64));
                v9 = (a1.wrapping_add(703_i64));
                _pc = if (0_i64 == 0_i64) { 1 } else { 6 };
            }
            1 => {
                v39 = (a2.wrapping_add(1_i64));
                let _ = sub_eba294(&[0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 2 } else { 4 };
            }
            2 => {
                let _ = ((v41.wrapping_add(0_i64)), 0_i64);
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                v26 = a2;
                return sub_3f795d(&[0_i64, 0_i64]);
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = (((v41.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v39 = (a2.wrapping_add(1_i64));
                let _ = sub_eba294(&[0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 7 } else { 9 };
            }
            7 => {
                let _ = (((v41.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = ((v41.wrapping_add(0_i64)), 0_i64);
                v38 = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
                v11 = v10;
                let _ = sub_cd6a26(&[0_i64]);
                v12 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v12.wrapping_add(1_i64)));
                v13 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v13, a3);
                let _ = ((v13.wrapping_add(1_i64)), a4);
                v14 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v16 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v37 = v17;
                let _ = sub_b56ba0(&[]);
                v18 = 0_i64;
                v19 = 0_i64;
                _pc = 10;
            }
            10 => {
                v20 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v20 == 0_i64) { 10 } else { 11 };
            }
            11 => {
                v21 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v18 != 1_i64) { 12 } else { 21 };
            }
            12 => {
                _pc = if (v21 >= 0_i64) { 13 } else { 19 };
            }
            13 => {
                v35 = sub_cd279b(&[0_i64]);
                v33 = v27;
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v23, 204_i64);
                let _ = ((v23.wrapping_add(8_i64)), 0_i64);
                let _ = ((v23.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v23.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v23.wrapping_add(32_i64)), v19);
                let _ = ((v23.wrapping_add(40_i64)), v20);
                let _ = ((v23.wrapping_add(48_i64)), 0_i64);
                let _ = ((v23.wrapping_add(56_i64)), v16);
                let _ = ((v23.wrapping_add(64_i64)), v37);
                let _ = ((v23.wrapping_add(72_i64)), v38);
                let _ = ((v23.wrapping_add(80_i64)), v11);
                let _ = ((v23.wrapping_add(88_i64)), v12);
                let _ = ((v23.wrapping_add(112_i64)), 0_i64);
                let _ = ((v23.wrapping_add(136_i64)), 0_i64);
                let _ = ((v23.wrapping_add(120_i64)), 0_i64);
                let _ = ((v23.wrapping_add(152_i64)), v35);
                let _ = ((v23.wrapping_add(160_i64)), v33);
                v28 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v20);
                v29 = (v19.wrapping_add(64_i64));
                _pc = if (v29 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v19.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 15;
            }
            15 => {
                v26 = a2;
                _pc = if (v28 != 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 17;
            }
            17 => {
                _pc = 27;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = BUG(&[]);
                _pc = 21;
            }
            21 => {
                _pc = if (v21 < 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 20;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v34 = sub_cd6176(&[0_i64]);
                v32 = v22;
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v23, 204_i64);
                let _ = ((v23.wrapping_add(8_i64)), 0_i64);
                let _ = ((v23.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v23.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v23.wrapping_add(32_i64)), v19);
                let _ = ((v23.wrapping_add(40_i64)), v20);
                let _ = ((v23.wrapping_add(48_i64)), 0_i64);
                let _ = ((v23.wrapping_add(56_i64)), v16);
                let _ = ((v23.wrapping_add(64_i64)), v37);
                let _ = ((v23.wrapping_add(72_i64)), v38);
                let _ = ((v23.wrapping_add(80_i64)), v11);
                let _ = ((v23.wrapping_add(88_i64)), v12);
                let _ = ((v23.wrapping_add(112_i64)), 0_i64);
                let _ = ((v23.wrapping_add(136_i64)), 0_i64);
                let _ = ((v23.wrapping_add(120_i64)), 0_i64);
                let _ = ((v23.wrapping_add(152_i64)), v34);
                let _ = ((v23.wrapping_add(160_i64)), v32);
                v24 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v20);
                v25 = (v19.wrapping_add(96_i64));
                _pc = if (v25 != 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v19.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 26;
            }
            26 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v26 = a2;
                _pc = 27;
            }
            27 => {
                _pc = if (_InterlockedCompareExchange64(&[v23, 132_i64, 204_i64]) != 204_i64) { 28 } else { 29 };
            }
            28 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v23 + 16) + 32LL))(a1: v23);
                _pc = 29;
            }
            29 => {
                return sub_3f795d(&[0_i64, 0_i64]);
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xefb05b | size=1956B | source=crates/kr-services/src/referral.rs:107
// attributed_module=kr_services::referral | attr_crate=kr-services | attr_source=crates/kr-services/src/referral.rs:107 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efb05b(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) {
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
    let mut v25: i8 = 0_i8;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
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
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eebc18 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efb986 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v59;
                // __m256i v63;
                _pc = if (a2 != -1_i64) { 1 } else { 50 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(4152_i64)) != 0_i64) { 2 } else { 3 };
            }
            2 => {
                v6 = sub_eebc18(&[a1, a2, a3, (a4 as i64)]);
                let _ = sub_efb986(&[a1, a2, 0_i64, 0_i64]);
                _pc = 25;
            }
            3 => {
                let _ = ((v60 as i64), 0_i64);
                v61 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if (((0_i64.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; 0_i64 }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]); ({ let _ = ({ v7 = (a2.wrapping_add(8_i64)); (v7 as i64) }); ({ let _ = ({ v8 = (a2.wrapping_add(16_i64)); (v8 as i64) }); ({ let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]); ((0_i64.wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) }) })) { 4 } else { 5 };
            }
            4 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v60 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v61);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v64.wrapping_add(2240_i64)), 0_i64);
                v9 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v9.wrapping_add(1_i64)));
                v10 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v10, a2);
                let _ = ((v10.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
                v11 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v57 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(760_i64))]); 0_i64 })]);
                v52 = v13;
                let _ = sub_b56ba0(&[]);
                v14 = 0_i64;
                v15 = 0_i64;
                _pc = 6;
            }
            6 => {
                v16 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v16 == 0_i64) { 6 } else { 7 };
            }
            7 => {
                v17 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v14 == 1_i64) { 8 } else { 14 };
            }
            8 => {
                _pc = if (v17 < 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 49;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v54 = sub_cd6176(&[0_i64]);
                v48 = v18;
                v19 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v19, 204_i64);
                let _ = ((v19.wrapping_add(8_i64)), 0_i64);
                let _ = ((v19.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v19.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v19.wrapping_add(32_i64)), v15);
                let _ = ((v19.wrapping_add(40_i64)), v16);
                let _ = ((v19.wrapping_add(48_i64)), 0_i64);
                let _ = ((v19.wrapping_add(56_i64)), v57);
                let _ = ((v19.wrapping_add(64_i64)), v52);
                let _ = qmemcpy(&[(v19.wrapping_add(72_i64)), v64, 2248_i64]);
                let _ = ((v19.wrapping_add(2320_i64)), v9);
                let _ = ((v19.wrapping_add(4576_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4600_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4616_i64)), v54);
                let _ = ((v19.wrapping_add(4624_i64)), v48);
                v20 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v16);
                v21 = (v15.wrapping_add(96_i64));
                _pc = if (v21 != 0_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v15.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 13;
            }
            13 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 22;
            }
            14 => {
                _pc = if (v17 < 0_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 49;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v55 = sub_cd279b(&[0_i64]);
                v49 = v22;
                v19 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v19, 204_i64);
                let _ = ((v19.wrapping_add(8_i64)), 0_i64);
                let _ = ((v19.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v19.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v19.wrapping_add(32_i64)), v15);
                let _ = ((v19.wrapping_add(40_i64)), v16);
                let _ = ((v19.wrapping_add(48_i64)), 0_i64);
                let _ = ((v19.wrapping_add(56_i64)), v57);
                let _ = ((v19.wrapping_add(64_i64)), v52);
                let _ = qmemcpy(&[(v19.wrapping_add(72_i64)), v64, 2248_i64]);
                let _ = ((v19.wrapping_add(2320_i64)), v9);
                let _ = ((v19.wrapping_add(4576_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4600_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4616_i64)), v55);
                let _ = ((v19.wrapping_add(4624_i64)), v49);
                v23 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v16);
                v24 = (v15.wrapping_add(64_i64));
                _pc = if (v24 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v15.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 19;
            }
            19 => {
                _pc = if (v23 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if (_InterlockedCompareExchange64(&[v19, 132_i64, 204_i64]) != 204_i64) { 23 } else { 24 };
            }
            23 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v19 + 16) + 32LL))(a1: v19);
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v25 = (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5616_i64))]); 0_i64 }) as i8);
                v26 = (a1.wrapping_add(5616_i64));
                v27 = (a1.wrapping_add(5624_i64));
                _pc = if ((v25 as i64) == 0_i64) { 26 } else { 28 };
            }
            26 => {
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
                return;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v58 = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
                v53 = v28;
                v29 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v29.wrapping_add(1_i64)));
                v30 = sub_ea9107(&[0_i64, 0_i64]);
                v31 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v33 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(760_i64))]); 0_i64 })]);
                v56 = v34;
                let _ = sub_b56ba0(&[]);
                v35 = 0_i64;
                v36 = 0_i64;
                _pc = 29;
            }
            29 => {
                v37 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v37 == 0_i64) { 29 } else { 30 };
            }
            30 => {
                v38 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v35 == 1_i64) { 31 } else { 40 };
            }
            31 => {
                _pc = if (v38 >= 0_i64) { 32 } else { 39 };
            }
            32 => {
                v39 = sub_cd6176(&[0_i64]);
                v50 = v40;
                v41 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v41, 204_i64);
                let _ = ((v41.wrapping_add(8_i64)), 0_i64);
                let _ = ((v41.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v41.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v41.wrapping_add(32_i64)), v36);
                let _ = ((v41.wrapping_add(40_i64)), v37);
                let _ = ((v41.wrapping_add(48_i64)), 0_i64);
                let _ = ((v41.wrapping_add(56_i64)), v33);
                let _ = ((v41.wrapping_add(64_i64)), v56);
                let _ = ((v41.wrapping_add(72_i64)), v58);
                let _ = ((v41.wrapping_add(80_i64)), v53);
                let _ = ((v41.wrapping_add(88_i64)), v29);
                let _ = ((v41.wrapping_add(112_i64)), 0_i64);
                let _ = ((v41.wrapping_add(136_i64)), 0_i64);
                let _ = ((v41.wrapping_add(120_i64)), 0_i64);
                let _ = ((v41.wrapping_add(152_i64)), v39);
                let _ = ((v41.wrapping_add(160_i64)), v50);
                v42 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v37);
                v43 = (v36.wrapping_add(96_i64));
                _pc = if (v43 != 0_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v36.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 34;
            }
            34 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 35;
            }
            35 => {
                _pc = if (_InterlockedCompareExchange64(&[v41, 132_i64, 204_i64]) != 204_i64) { 36 } else { 37 };
            }
            36 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v41 + 16) + 32LL))(a1: v41);
                _pc = 37;
            }
            37 => {
                return;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 48;
            }
            40 => {
                _pc = if (v38 >= 0_i64) { 41 } else { 47 };
            }
            41 => {
                v44 = sub_cd279b(&[0_i64]);
                v51 = v45;
                v41 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v41, 204_i64);
                let _ = ((v41.wrapping_add(8_i64)), 0_i64);
                let _ = ((v41.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v41.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v41.wrapping_add(32_i64)), v36);
                let _ = ((v41.wrapping_add(40_i64)), v37);
                let _ = ((v41.wrapping_add(48_i64)), 0_i64);
                let _ = ((v41.wrapping_add(56_i64)), v33);
                let _ = ((v41.wrapping_add(64_i64)), v56);
                let _ = ((v41.wrapping_add(72_i64)), v58);
                let _ = ((v41.wrapping_add(80_i64)), v53);
                let _ = ((v41.wrapping_add(88_i64)), v29);
                let _ = ((v41.wrapping_add(112_i64)), 0_i64);
                let _ = ((v41.wrapping_add(136_i64)), 0_i64);
                let _ = ((v41.wrapping_add(120_i64)), 0_i64);
                let _ = ((v41.wrapping_add(152_i64)), v44);
                let _ = ((v41.wrapping_add(160_i64)), v51);
                v46 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), v37);
                v47 = (v36.wrapping_add(64_i64));
                _pc = if (v47 != 0_i64) { 42 } else { 43 };
            }
            42 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v36.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 43;
            }
            43 => {
                _pc = if (v46 != 0_i64) { 44 } else { 45 };
            }
            44 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 45;
            }
            45 => {
                _pc = 35;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                let _ = BUG(&[]);
                _pc = 50;
            }
            50 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xefbdd5 | size=3214B | source=crates/kr-services/src/referral.rs:113
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efbdd5(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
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
    let mut v21: i64 = 0_i64;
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
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i8 = 0_i8;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v53: i128 = 0_i128;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v60: i8 = 0_i8;
    let mut v61: i128 = 0_i128;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1406 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efca63 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcc3f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v41;
                // __m256i v42;
                // __m256i v44;
                v4 = a3;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = v58; a3 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v58]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[v4]);
                let _ = sub_3f795d(&[a1, (a1.wrapping_add(1_i64))]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v7 = a1;
                v8 = (a1.wrapping_add(1_i64));
                v9 = (a1.wrapping_add(2_i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v67 = (v4.wrapping_add(32_i64));
                v10 = (_mm_loadu_si128(&[v4]) as i128);
                let _ = ((v66.wrapping_add(2_i64)), (v4.wrapping_add(16_i64)));
                let _ = (v66, (v10 as i64));
                v65 = a2;
                _pc = if (((v10 as i64).wrapping_add(0_i64)) == 0_i64) { 4 } else { 50 };
            }
            4 => {
                v11 = ((v4.wrapping_add(8_i64)) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v64.wrapping_add(2_i64)), (v4.wrapping_add(24_i64)));
                let _ = (v64, (v11 as i64));
                let _ = sub_30da80(&[v63, v8, v9]);
                let _ = ((v61 as i64), 0_i64);
                v62 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 5_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 29_i64]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 5 } else { 48 };
            }
            5 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, (v61 as i64), 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = sub_ea90c1(&[v57, 0_i64, 8_i64]);
                let _ = ((v53 as i64), 0_i64);
                v54 = 0_i64;
                let _ = sub_ea90c1(&[(v51 as i64), 0_i64, 15_i64]);
                let _ = ((v48.wrapping_add(0_i64)), 0_i64);
                let _ = ((v48.wrapping_add(2_i64)), 0_i64);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 8_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 24_i64]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 6 } else { 47 };
            }
            6 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, v48, 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 4_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 37_i64]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 7 } else { 46 };
            }
            7 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, v48, 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 3_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 12_i64]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 8 } else { 45 };
            }
            8 => {
                v50 = v9;
                v43 = v8;
                v55 = v7;
                v56 = v4;
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, v48, 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = qmemcpy(&[((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), v48, 24_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_eadb57(&[0_i64, (v53 as i64), (v51 as i64)]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), (v53 as i64));
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(3_i64)), v54);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_eadb57(&[0_i64, (v61 as i64), v57]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v48.wrapping_add(7_i64)), (v61 as i64));
                let _ = (((v48.wrapping_add(2_i64)).wrapping_add(7_i64)), v62);
                _pc = if (sub_a544d0(&[]) != 0_i64) { 9 } else { 11 };
            }
            9 => {
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(8_i64)), 5_i64);
                let _ = qmemcpy(&[(((v58.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(1_i64)), v48, 31_i64]);
                let _ = sub_efcc3f(&[v63, a2]);
                v12 = v43;
                v13 = v50;
                _pc = 27;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = ({ let _ = v57; (a2.wrapping_add(5616_i64)) });
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), v48, 31_i64]);
                v14 = sub_edd1a4(&[({ let _ = (v48.wrapping_shr((56_i64 as u32))); ({ let _ = ((v48.wrapping_add(1_i64)).wrapping_add(7_i64)); ({ let _ = 0_i64; 14_i64 }) }) })]);
                _pc = if ((v14 != 0_i64) && (v14 == 5_i64)) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_edd2e8(&[(v53 as i64), (v14.wrapping_add(8_i64))]);
                _pc = 14;
            }
            13 => {
                let _ = ((v53 as i64), 0_i64);
                v54 = 0_i64;
                _pc = 14;
            }
            14 => {
                let _ = sub_ea90c1(&[(v51 as i64), 0_i64, 9_i64]);
                let _ = sub_ef6369(&[v58, v57]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 15 } else { 17 };
            }
            15 => {
                let _ = ((0_i64.wrapping_add(0_i64)), ((v58.wrapping_add(0_i64)).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 34;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, (v53 as i64), (v51 as i64)]);
                let _ = sub_cd7806(&[v58]);
                let _ = sub_ea90c1(&[(v51 as i64), 0_i64, 14_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(3_i64)), v54);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), (v53 as i64));
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), (v51 as i64)]);
                let _ = sub_cd7806(&[0_i64]);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v58.wrapping_add(24_i64)), 0_i64);
                let _ = qmemcpy(&[v58, v63, 24_i64]);
                v15 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v15.wrapping_add(1_i64)));
                v16 = sub_ea9107(&[8_i64, 56_i64]);
                let _ = qmemcpy(&[v16, v58, 56_i64]);
                v17 = sub_ee5a44(&[(a2.wrapping_add(840_i64)), v15, v16, 0_i64]);
                let _ = sub_ee5b51(&[v17, v18]);
                v19 = sub_ee5b80(&[(a2.wrapping_add(752_i64)), (a2.wrapping_add(760_i64))]);
                v49 = v20;
                let _ = sub_b56ba0(&[]);
                v21 = 0_i64;
                v22 = 0_i64;
                _pc = 18;
            }
            18 => {
                v23 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v23 == 0_i64) { 18 } else { 19 };
            }
            19 => {
                v24 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v21 == 1_i64) { 20 } else { 36 };
            }
            20 => {
                _pc = if (v24 >= 0_i64) { 21 } else { 35 };
            }
            21 => {
                v47 = sub_cd6176(&[v22]);
                v46 = v25;
                v26 = sub_ea9107(&[128_i64, 4480_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v22);
                let _ = ((v26.wrapping_add(40_i64)), v23);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v19);
                let _ = ((v26.wrapping_add(64_i64)), v49);
                let _ = ((v26.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2240_i64)), v15);
                let _ = ((v26.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4456_i64)), v47);
                let _ = ((v26.wrapping_add(4464_i64)), v46);
                v27 = sub_15fc719(&[(v22.wrapping_add(62_i64)), v26, v26]);
                let _ = ((0_i64.wrapping_add(0_i64)), v23);
                v28 = (v22.wrapping_add(96_i64));
                _pc = if (v28 != 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = ({ let _ = (v28.wrapping_add((((((v22.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 23;
            }
            23 => {
                let _ = sub_19d2520(&[(v22.wrapping_add(16_i64)), v27]);
                v12 = v43;
                _pc = 24;
            }
            24 => {
                v32 = _InterlockedCompareExchange64(&[v26, 132_i64, 204_i64]);
                v13 = v50;
                _pc = if (v32 != 204_i64) { 25 } else { 26 };
            }
            25 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = v26;
                _pc = 26;
            }
            26 => {
                let _ = sub_ea9a73(&[v57]);
                _pc = 27;
            }
            27 => {
                let _ = ((v48.wrapping_add(0_i64)), 0_i64);
                let _ = ((v48.wrapping_add(2_i64)), 0_i64);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 7_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 7_i64]);
                _pc = if ((((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; (v58.wrapping_add(0_i64)) }); ({ let _ = sub_eadb57(&[v58, v48, 0_i64]); ({ let _ = sub_cd7806(&[v58]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 5_i64]); ({ let _ = sub_eba294(&[v58, v12, v13]); (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) }) }) }) }) })) { 28 } else { 29 };
            }
            28 => {
                let _ = ((0_i64.wrapping_add(0_i64)), ((v58.wrapping_add(0_i64)).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 33;
            }
            29 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, v48, 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = qmemcpy(&[((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), v48, 24_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(a2.wrapping_add(5616_i64)), (a2.wrapping_add(5624_i64)), 0_i64, 37_i64, v58]);
                let _ = sub_efca63(&[(v51 as i64)]);
                v33 = ((v51 as i64).wrapping_add(1_i64));
                v34 = v52;
                let _ = sub_efcb4f(&[a2, ((v51 as i64).wrapping_add(1_i64)), v52, 0_i64, 25_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775788_i64);
                let _ = sub_eef81c(&[a2, v58]);
                let _ = ((v48.wrapping_add(0_i64)), 0_i64);
                let _ = ((a2.wrapping_add(4154_i64)), 1_i64);
                let _ = ((v48.wrapping_add(2_i64)), 0_i64);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 7_i64]);
                let _ = sub_eba294(&[v58, 0_i64, 4_i64]);
                _pc = if (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 30 } else { 32 };
            }
            30 => {
                let _ = (0_i64, (v58.wrapping_add(0_i64)));
                let _ = sub_eadb57(&[v58, v48, 0_i64]);
                let _ = sub_cd7806(&[v58]);
                let _ = qmemcpy(&[((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), v48, 24_i64]);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(a2.wrapping_add(5616_i64)), (a2.wrapping_add(5624_i64)), 0_i64, 37_i64, v58]);
                let _ = sub_ef0763(&[0_i64, v33, v34]);
                v35 = sub_177ccd0(&[0_i64, 7_i64]);
                v36 = (sub_d00bc3(&[v35]) as i8);
                v45 = v52;
                let _ = ((0_i64.wrapping_add(2_i64)), (v51 as i64));
                let _ = ((0_i64.wrapping_add(24_i64)), ((v36 as i64) & 1_i64));
                v37 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v37.wrapping_add(1_i64)));
                v38 = sub_ea9107(&[8_i64, 32_i64]);
                let _ = (v38, 0_i64);
                v39 = sub_ee5a44(&[(a2.wrapping_add(888_i64)), v37, v38, 0_i64]);
                let _ = sub_ee5b51(&[v39, v40]);
                v59 = v37;
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(0_i64)), 277_i64);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v58.wrapping_add(0_i64)).wrapping_add(2_i64)), _mm_loadu_si128(&[0_i64]));
                let _ = ((v58.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
                let _ = (((v58.wrapping_add(1_i64)).wrapping_add(2_i64)), v45);
                v60 = (1_i64 as i8);
                let _ = sub_ee8961(&[(a2.wrapping_add(808_i64)), v58]);
                let _ = sub_cd6a26(&[v64]);
                v4 = v56;
                v7 = v55;
                v8 = v43;
                _pc = 51;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = ((0_i64.wrapping_add(0_i64)), ((v58.wrapping_add(0_i64)).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 35;
            }
            35 => {
                _pc = 44;
            }
            36 => {
                _pc = if (v24 >= 0_i64) { 37 } else { 43 };
            }
            37 => {
                v47 = sub_cd279b(&[v22]);
                v46 = v29;
                v26 = sub_ea9107(&[128_i64, 4480_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v22);
                let _ = ((v26.wrapping_add(40_i64)), v23);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v19);
                let _ = ((v26.wrapping_add(64_i64)), v49);
                let _ = ((v26.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2240_i64)), v15);
                let _ = ((v26.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4456_i64)), v47);
                let _ = ((v26.wrapping_add(4464_i64)), v46);
                v30 = sub_15fc719(&[(v22.wrapping_add(39_i64)), v26, v26]);
                let _ = ((0_i64.wrapping_add(0_i64)), v23);
                v31 = (v22.wrapping_add(64_i64));
                _pc = if (v31 != 0_i64) { 38 } else { 39 };
            }
            38 => {
                let _ = ({ let _ = (v31.wrapping_add((((((v22.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 39;
            }
            39 => {
                v12 = v43;
                _pc = if (v30 != 0_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_19d4920(&[v22, v30]);
                _pc = 41;
            }
            41 => {
                _pc = 24;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                let _ = BUG(&[]);
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                let _ = ((0_i64.wrapping_add(0_i64)), ((v58.wrapping_add(0_i64)).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 34;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                let _ = sub_ce1406(&[v66]);
                _pc = 51;
            }
            51 => {
                let _ = sub_3f795d(&[v7, v8]);
                let _ = free(&[v4]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xefd4e4 | size=525B | source=crates/kr-services/src/referral.rs:119
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efd4e4(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v12;
    // __m256i v18;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v16]), 0_i64])]) == 65535_i64) {
        v7 = a1;
        v8 = (a1.wrapping_add(1_i64));
        v9 = ((a3.wrapping_add(16_i64)) as i128);
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        v10 = ((a3.wrapping_add(32_i64)) as i128);
        let _ = (v17, _mm_loadu_si128(&[a3]));
        let _ = ((v17.wrapping_add(4_i64)), (v10 as i64));
        let _ = ((v17.wrapping_add(2_i64)), (v9 as i64));
        v16 = a2;
        if ((v17.wrapping_add(0_i64)) == -1_i64) {
            let _ = (((v13 as i64).wrapping_add(0_i64)), 0_i64);
            v14 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            if (((0_i64.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ v11 = (_mm_loadu_si128(&[0_i64]) as i128); (v11 as i64) }); ({ let _ = ({ let _ = (0_i64.wrapping_add(2_i64)); (0_i64.wrapping_add(2_i64)) }); ({ let _ = ({ let _ = 0_i64; (v11 as i64) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]); ((0_i64.wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) }) })) {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = (0_i64, 0_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(v13 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), v14);
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
        }
        let _ = sub_eca780(&[0_i64]);
        let _ = sub_3f795d(&[0_i64, 0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
    }
}

// evidence=ida-playable | addr=0xf0e879 | size=746B | source=crates/kr-services/src/referral.rs:144
// attributed_module=kr_services::referral | attr_crate=kr-services | attr_source=crates/kr-services/src/referral.rs:144 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e879(mut a1: i64) {
    let mut i: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: bool = false;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v30: u64 = 0_u64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d04b68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3c99 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3cc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6383 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0eb6b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a1.wrapping_add(5748_i64)) == 0_i64) && ((a1.wrapping_add(3048_i64)) == 0_i64)) { 1 } else { 17 };
            }
            1 => {
                v2 = ((a1.wrapping_add(4144_i64)) as u64);
                _pc = if ((v2 as i64) != 0_i64) { 2 } else { 11 };
            }
            2 => {
                let _ = ((v32 as i64), 0_i64);
                let _ = ((a1.wrapping_add(4152_i64)), 1_i64);
                v33 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v36.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = ((v31.wrapping_add(0_i64)), (v36.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                let _ = qmemcpy(&[v31, v36, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v36.wrapping_add(1_i64)), (v32 as i64));
                let _ = ((v36.wrapping_add(3_i64)), v33);
                let _ = ((((v36.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v27 = a1;
                v3 = (a1.wrapping_add(4136_i64));
                v4 = (sub_ea9142(&[0_i64, 0_i64, 0_i64]) as u64);
                v5 = ((v2 as i64) as u64);
                v6 = ((v4 as i64) as u64);
                v8 = v7;
                v29 = ((v4 as i64) as u64);
                v30 = ((v5 as i64) as u64);
                _pc = if ((v4 as i64) >= (v5 as i64)) { 5 } else { 6 };
            }
            5 => {
                v6 = ((v5 as i64) as u64);
                _pc = 6;
            }
            6 => {
                i = 0_i64;
                _pc = 7;
            }
            7 => {
                _pc = if (0_i64 != 0_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = sub_d04b68(&[0_i64, (0_i64.wrapping_add(i))]);
                let _ = qmemcpy(&[(v8.wrapping_add(i)), v36, 424_i64]);
                _pc = 7;
            }
            9 => {
                i = (i as i64).wrapping_add(424_i64);
                _pc = 7;
            }
            10 => {
                let _ = ((v35.wrapping_add(0_i64)), (v29 as i64));
                let _ = ((v35.wrapping_add(1_i64)), v8);
                let _ = ((v35.wrapping_add(2_i64)), (v30 as i64));
                let _ = sub_f0eb6b(&[0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            11 => {
                let _ = sub_ef3bc0(&[0_i64, 0_i64]);
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = ((v36.wrapping_add(0_i64)), 0_i64);
                let _ = ((v36.wrapping_add(1_i64)), v11);
                let _ = ((v36.wrapping_add(2_i64)), 0_i64);
                v12 = sub_ef3c99(&[0_i64]);
                v13 = sub_ef3cc3(&[0_i64]);
                v22 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (((v22 as i64) != 0_i64) || ({ let _ = ({ v23 = v13; (v23 as i64) }); ({ let _ = ({ v22 = ((if (v13 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (v22 as i64) }); ({ let _ = 0_i64; ((v22 as i64) != 0_i64) }) }) })) { 12 } else { 13 };
            }
            12 => {
                let _ = BUG(&[]);
                _pc = 13;
            }
            13 => {
                v24 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v24.wrapping_add(1_i64)));
                v28 = ((sub_b68380(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]).wrapping_add(((5000.0_f64).to_bits() as i64))) as f64);
                v25 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v25, v23);
                let _ = ((v25.wrapping_add(1_i64)), v12);
                let _ = ((v36.wrapping_add(2_i64)), v24);
                let _ = ((v36.wrapping_add(3_i64)), (v28 as i64));
                let _ = ((v36.wrapping_add(0_i64)), 0_i64);
                let _ = ((v36.wrapping_add(4_i64)), v25);
                let _ = ((v36.wrapping_add(5_i64)), 0_i64);
                let _ = ((v36.wrapping_add(6_i64)), 0_i64);
                let _ = sub_ef6383(&[(0_i64.wrapping_add(784_i64)), 0_i64]);
                _pc = if ((a1.wrapping_add(944_i64)) > (v28 as i64)) { 14 } else { 15 };
            }
            14 => {
                let _ = ((a1.wrapping_add(944_i64)), (v28 as i64));
                _pc = 15;
            }
            15 => {
                v26 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v26, v23);
                let _ = ((v26.wrapping_add(1_i64)), v12);
                let _ = ((v26.wrapping_add(2_i64)), v24);
                let _ = sub_ef3ce0(&[a1, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf0eb6b | size=1614B | source=crates/kr-services/src/referral.rs:153
// attributed_module=kr_services::referral | attr_crate=kr-services | attr_source=crates/kr-services/src/referral.rs:153 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0eb6b(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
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
    let mut v26: f64 = 0.0_f64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v8: f64 = 0.0_f64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d04b68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec48d6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4921 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0f1b9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v31;
                _pc = if (((a3 as i64) >= (a2.wrapping_add(16_i64))) || ({ let _ = sub_d04b68(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(8_i64))]); 0_i64 }).wrapping_add((424_i64.wrapping_mul((a3 as i64)))))]); ((v47.wrapping_add(0_i64)) == -1_i64) })) { 1 } else { 6 };
            }
            1 => {
                let _ = ((v43 as i64), 0_i64);
                v44 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v47.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 2 } else { 4 };
            }
            2 => {
                let _ = qmemcpy(&[v48, v47, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v47.wrapping_add(1_i64)), (v43 as i64));
                let _ = ((v47.wrapping_add(3_i64)), v44);
                let _ = ((((v47.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_f0f1b9(&[a1]);
                return sub_ec48d6(&[0_i64]);
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v30 = v48;
                let _ = ((v48.wrapping_add(0_i64)), (v47.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = qmemcpy(&[v48, v47, 424_i64]);
                let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                _pc = if ((v42.wrapping_add(2_i64)) == 0_i64) { 7 } else { 12 };
            }
            7 => {
                let _ = ((v45 as i64), 0_i64);
                v46 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v47.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = qmemcpy(&[v41, v47, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v47.wrapping_add(1_i64)), (v45 as i64));
                let _ = ((v47.wrapping_add(3_i64)), v46);
                let _ = ((((v47.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_f0f1b9(&[a1]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_ec4921(&[0_i64, 0_i64]);
                return sub_ec48d6(&[0_i64]);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v30 = v41;
                let _ = ((v41.wrapping_add(0_i64)), (v47.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = if ((((v48.wrapping_add(45_i64)) as u8) as i64) == 255_i64) { 13 } else { 14 };
            }
            13 => {
                v6 = 0_i64;
                _pc = 15;
            }
            14 => {
                v6 = sub_177ccd0(&[0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                v9 = (v47.wrapping_add(0_i64));
                v32 = (v47.wrapping_add(1_i64));
                v34 = (v47.wrapping_add(2_i64));
                let _ = qmemcpy(&[v47, v42, 24_i64]);
                let _ = ((v47.wrapping_add(3_i64)), a2);
                let _ = ((v47.wrapping_add(5_i64)), (a2.wrapping_add(16_i64)));
                v10 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v10.wrapping_add(1_i64)));
                v11 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v11, v47, 48_i64]);
                let _ = ((v11.wrapping_add(6_i64)), (a3 as i64));
                v12 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v14 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v40 = v15;
                let _ = sub_b56ba0(&[]);
                v16 = 0_i64;
                v17 = 0_i64;
                _pc = 16;
            }
            16 => {
                v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v18 == 0_i64) { 16 } else { 17 };
            }
            17 => {
                v19 = v34;
                _pc = if (v9 == -1_i64) { 18 } else { 19 };
            }
            18 => {
                v19 = 0_i64;
                _pc = 19;
            }
            19 => {
                v35 = v19;
                v20 = v32;
                _pc = if (v9 == -1_i64) { 20 } else { 21 };
            }
            20 => {
                v20 = 1_i64;
                _pc = 21;
            }
            21 => {
                v33 = v20;
                _pc = if (v9 == -1_i64) { 22 } else { 23 };
            }
            22 => {
                v9 = 0_i64;
                _pc = 23;
            }
            23 => {
                v21 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v16 != 1_i64) { 24 } else { 33 };
            }
            24 => {
                _pc = if (v21 >= 0_i64) { 25 } else { 31 };
            }
            25 => {
                v39 = sub_cd279b(&[0_i64]);
                v37 = v27;
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v23, 204_i64);
                let _ = ((v23.wrapping_add(8_i64)), 0_i64);
                let _ = ((v23.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v23.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v23.wrapping_add(32_i64)), v17);
                let _ = ((v23.wrapping_add(40_i64)), v18);
                let _ = ((v23.wrapping_add(48_i64)), 0_i64);
                let _ = ((v23.wrapping_add(56_i64)), v14);
                let _ = ((v23.wrapping_add(64_i64)), v40);
                let _ = ((v23.wrapping_add(72_i64)), v9);
                let _ = ((v23.wrapping_add(80_i64)), v33);
                let _ = ((v23.wrapping_add(88_i64)), v35);
                let _ = ((v23.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v23.wrapping_add(2240_i64)), v10);
                let _ = ((v23.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4456_i64)), v39);
                let _ = ((v23.wrapping_add(4464_i64)), v37);
                v28 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v41.wrapping_add(0_i64)), v18);
                v29 = (v17.wrapping_add(64_i64));
                _pc = if (v29 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v17.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                _pc = if (v28 != 0_i64) { 28 } else { 29 };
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
                _pc = if (v21 < 0_i64) { 34 } else { 36 };
            }
            34 => {
                _pc = 32;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v38 = sub_cd6176(&[0_i64]);
                v36 = v22;
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v23, 204_i64);
                let _ = ((v23.wrapping_add(8_i64)), 0_i64);
                let _ = ((v23.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v23.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v23.wrapping_add(32_i64)), v17);
                let _ = ((v23.wrapping_add(40_i64)), v18);
                let _ = ((v23.wrapping_add(48_i64)), 0_i64);
                let _ = ((v23.wrapping_add(56_i64)), v14);
                let _ = ((v23.wrapping_add(64_i64)), v40);
                let _ = ((v23.wrapping_add(72_i64)), v9);
                let _ = ((v23.wrapping_add(80_i64)), v33);
                let _ = ((v23.wrapping_add(88_i64)), v35);
                let _ = ((v23.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v23.wrapping_add(2240_i64)), v10);
                let _ = ((v23.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v23.wrapping_add(4456_i64)), v38);
                let _ = ((v23.wrapping_add(4464_i64)), v36);
                v24 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v41.wrapping_add(0_i64)), v18);
                v25 = (v17.wrapping_add(96_i64));
                _pc = if (v25 != 0_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v17.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 38;
            }
            38 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 39;
            }
            39 => {
                _pc = if (_InterlockedCompareExchange64(&[v23, 132_i64, 204_i64]) != 204_i64) { 40 } else { 41 };
            }
            40 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v26 = (0_i64 as f64);
                _pc = 41;
            }
            41 => {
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

// evidence=ida-playable | addr=0xf0f280 | size=2008B | source=crates/kr-services/src/referral.rs:168
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0f280(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut n: u64 = 0_u64;
    let mut s1: i64 = 0_i64;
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
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: i64 = 0_i64;
    let mut v58: i128 = 0_i128;
    let mut v59: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec8028 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0bf48 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0fa58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v55]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f0fa58(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v51 = (a1.wrapping_add(6_i64));
                v7 = (a1 as i128);
                v8 = ((a1.wrapping_add(1_i64)) as i128);
                v50 = ((a1.wrapping_add(2_i64)) as i128);
                v49 = ((v8 as i64) as i128);
                v48 = ((v7 as i64) as i128);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v54 = (a3.wrapping_add(32_i64));
                let _ = ((v53.wrapping_add(2_i64)), (a3.wrapping_add(16_i64)));
                let _ = (v53, _mm_loadu_si128(&[a3]));
                v52 = a2;
                _pc = if (((((v53.wrapping_add(0_i64)) as u8) as i64) == 0_i64) && (((((v53.wrapping_add(1_i64)) as u8) as i64).wrapping_sub(6_i64)) >= 251_i64)) { 4 } else { 35 };
            }
            4 => {
                v9 = ((a3.wrapping_add(8_i64)) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v63.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v63, (v9 as i64));
                let _ = ({ let _ = 0_i64; (0_i64.wrapping_add(702_i64)) });
                _pc = if ((sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) && ((sub_1778520(&[s1, (n as i64)]) != 0_i64) && ((({ v10 = sub_177ccd0(&[0_i64, 0_i64]); (v10 as i64) }) != 0_i64) && ((({ v11 = sub_ced1b5(&[0_i64]); (v11 as i64) }) != 0_i64) && (v12 != 0_i64))))) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 7;
            }
            6 => {
                let _ = (((v56 as i64).wrapping_add(0_i64)), -1_i64);
                _pc = 7;
            }
            7 => {
                v13 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_cf6dcd(&[0_i64, 0_i64]);
                _pc = if (((v55.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            9 => {
                v44 = ((v55.wrapping_add(1_i64)).wrapping_add(0_i64));
                v43 = ((v55.wrapping_add(0_i64)) as i128);
                _pc = 10;
            }
            10 => {
                let _ = (((v58 as i64).wrapping_add(0_i64)), 0_i64);
                v59 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if (((v55.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 11 } else { 34 };
            }
            11 => {
                v61 = ((v55.wrapping_add(1_i64)) as i128);
                v60 = ((v55.wrapping_add(0_i64)) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                v14 = ((v48 as i64).wrapping_add(1_i64));
                v35 = (v49 as i64);
                let _ = sub_eba294(&[0_i64, ({ let _ = (0_i64, [((v48 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
                _pc = if (((v55.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 12 } else { 33 };
            }
            12 => {
                v61 = ((v55.wrapping_add(1_i64)) as i128);
                v60 = ((v55.wrapping_add(0_i64)) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v55.wrapping_add(8_i64)), (v58 as i64));
                let _ = (((v55.wrapping_add(1_i64)).wrapping_add(1_i64)), v59);
                let _ = (((v55.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_f0bf48(&[0_i64, (0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64))]);
                v42 = v14;
                let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v64.wrapping_add(56_i64)), (v62 as i64));
                let _ = ((v64.wrapping_add(40_i64)), (v61 as i64));
                let _ = ((v64.wrapping_add(24_i64)), (v60 as i64));
                let _ = ((v64.wrapping_add(2360_i64)), 0_i64);
                let _ = (((v55.wrapping_add(4_i64)).wrapping_add(0_i64)), v57);
                let _ = ((v55.wrapping_add(3_i64)), (v56 as i64));
                let _ = ((v55.wrapping_add(0_i64)), (v43 as i64));
                let _ = (((v55.wrapping_add(1_i64)).wrapping_add(0_i64)), v44);
                let _ = (((v55.wrapping_add(2_i64)).wrapping_add(1_i64)), ((v50 as i64).wrapping_add(1_i64)));
                let _ = (((v55.wrapping_add(1_i64)).wrapping_add(8_i64)), _mm_loadu_si128(&[((v49 as i64).wrapping_add(8_i64))]));
                v15 = v51;
                v16 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v16.wrapping_add(1_i64)));
                v17 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v17, v55, 72_i64]);
                let _ = (((v17.wrapping_add(4_i64)).wrapping_add(1_i64)), v15);
                v18 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v20 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v36 = v21;
                let _ = sub_b56ba0(&[]);
                v22 = 0_i64;
                v23 = 0_i64;
                _pc = 13;
            }
            13 => {
                v24 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v24 == 0_i64) { 13 } else { 14 };
            }
            14 => {
                v25 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v22 == 1_i64) { 15 } else { 24 };
            }
            15 => {
                _pc = if (v25 >= 0_i64) { 16 } else { 23 };
            }
            16 => {
                v39 = sub_cd6176(&[0_i64]);
                v37 = v26;
                v27 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v27, 204_i64);
                let _ = ((v27.wrapping_add(8_i64)), 0_i64);
                let _ = ((v27.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v27.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v27.wrapping_add(32_i64)), v23);
                let _ = ((v27.wrapping_add(40_i64)), v24);
                let _ = ((v27.wrapping_add(48_i64)), 0_i64);
                let _ = ((v27.wrapping_add(56_i64)), v20);
                let _ = ((v27.wrapping_add(64_i64)), v36);
                let _ = qmemcpy(&[(v27.wrapping_add(72_i64)), v64, 2368_i64]);
                let _ = ((v27.wrapping_add(2440_i64)), v16);
                let _ = ((v27.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4856_i64)), v39);
                let _ = ((v27.wrapping_add(4864_i64)), v37);
                v28 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v41.wrapping_add(0_i64)), v24);
                v29 = (v23.wrapping_add(96_i64));
                _pc = if (v29 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v23.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 18;
            }
            18 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 19;
            }
            19 => {
                v33 = _InterlockedCompareExchange64(&[v27, 132_i64, 204_i64]);
                v34 = v42;
                _pc = if (v33 != 204_i64) { 20 } else { 21 };
            }
            20 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v27 + 16) + 32LL))(a1: v27);
                _pc = 21;
            }
            21 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                _pc = 43;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 32;
            }
            24 => {
                _pc = if (v25 >= 0_i64) { 25 } else { 31 };
            }
            25 => {
                v40 = sub_cd279b(&[0_i64]);
                v38 = v30;
                v27 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v27, 204_i64);
                let _ = ((v27.wrapping_add(8_i64)), 0_i64);
                let _ = ((v27.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v27.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v27.wrapping_add(32_i64)), v23);
                let _ = ((v27.wrapping_add(40_i64)), v24);
                let _ = ((v27.wrapping_add(48_i64)), 0_i64);
                let _ = ((v27.wrapping_add(56_i64)), v20);
                let _ = ((v27.wrapping_add(64_i64)), v36);
                let _ = qmemcpy(&[(v27.wrapping_add(72_i64)), v64, 2368_i64]);
                let _ = ((v27.wrapping_add(2440_i64)), v16);
                let _ = ((v27.wrapping_add(4816_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4840_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4824_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4856_i64)), v40);
                let _ = ((v27.wrapping_add(4864_i64)), v38);
                v31 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v41.wrapping_add(0_i64)), v24);
                v32 = (v23.wrapping_add(64_i64));
                _pc = if (v32 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v23.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                _pc = if (v31 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 29;
            }
            29 => {
                _pc = 19;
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
                _pc = 34;
            }
            34 => {
                let _ = (((v60 as i64).wrapping_add(0_i64)), ((v55.wrapping_add(0_i64)).wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 35;
            }
            35 => {
                _pc = if (0_i64 != 0_i64) { 36 } else { 37 };
            }
            36 => {
                let _ = (((v55.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v55.wrapping_add(0_i64)).wrapping_add(1_i64)), 21_i64);
                let _ = (((v55.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v55.wrapping_add(1_i64)).wrapping_add(1_i64)), 21_i64);
                let _ = (((v55.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 37;
            }
            37 => {
                _pc = if ((((v53.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 38 } else { 39 };
            }
            38 => {
                let _ = sub_ec8028(&[0_i64]);
                _pc = 42;
            }
            39 => {
                _pc = if ((((v53.wrapping_add(1_i64)) as u8) as i64) <= 5_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_cd6a26(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 41;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                let _ = sub_f0fa58(&[0_i64]);
                _pc = 43;
            }
            43 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf0fa7a | size=1188B | source=crates/kr-services/src/referral.rs:180
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0fa7a(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i8 = 0_i8;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdea6a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0ff1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v17;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v32]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f0ff1e(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v28, a1, 0_i64]);
                v7 = (_mm_loadu_si128(&[a3]) as i128);
                let _ = ((v30.wrapping_add(2_i64)), (a3.wrapping_add(16_i64)));
                let _ = (v30, (v7 as i64));
                v29 = a2;
                _pc = if (((v7 as i64).wrapping_add(0_i64)) == -1_i64) { 4 } else { 16 };
            }
            4 => {
                v23 = (a3.wrapping_add(8_i64));
                v8 = (a3.wrapping_add(16_i64));
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v9 = (a3.wrapping_add(24_i64));
                let _ = ((v24 as i64), 0_i64);
                v25 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v32.wrapping_add(0_i64)) == 255_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v31.wrapping_add(0_i64)), (v32.wrapping_add(8_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            6 => {
                let _ = qmemcpy(&[v31, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v32.wrapping_add(8_i64)), (v24 as i64));
                let _ = ((v32.wrapping_add(24_i64)), v25);
                let _ = ((v32.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_efcb4f(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = (v32, -9223372036854775788_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v20 = ((v28.wrapping_add(3_i64)).wrapping_add(0_i64));
                _pc = if (((v28.wrapping_add(3_i64)).wrapping_add(0_i64)) == -1_i64) { 7 } else { 8 };
            }
            7 => {
                v27 = ((v28.wrapping_add(1_i64)).wrapping_add(0_i64));
                v26 = (_mm_loadu_si128(&[v28]) as i128);
                _pc = 9;
            }
            8 => {
                let _ = ((v31.wrapping_add(2_i64)), ((v28.wrapping_add(4_i64)).wrapping_add(0_i64)));
                let _ = (v31, _mm_loadu_si128(&[(v28.wrapping_add(3_i64))]));
                let _ = (v32, v31);
                let _ = ((v32.wrapping_add(8_i64)), 0_i64);
                let _ = ((v32.wrapping_add(16_i64)), v28);
                let _ = ((v32.wrapping_add(24_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                _pc = 9;
            }
            9 => {
                v21 = v9;
                v22 = v8;
                let _ = ((v24 as i64), 0_i64);
                v25 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v32.wrapping_add(0_i64)) != 255_i64) { 10 } else { 14 };
            }
            10 => {
                let _ = qmemcpy(&[v31, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v32.wrapping_add(8_i64)), (v24 as i64));
                let _ = ((v32.wrapping_add(24_i64)), v25);
                let _ = ((v32.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = ((v31.wrapping_add(3_i64)), v27);
                let _ = ((v31.wrapping_add(1_i64)), (v26 as i64));
                v10 = v22;
                v11 = v21;
                let _ = sub_ef0763(&[(0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
                let _ = ((((v31.wrapping_add(0_i64)) as u16) as i64), 533_i64);
                v19 = ((v28.wrapping_add(2_i64)).wrapping_add(1_i64));
                v18 = (((v28.wrapping_add(1_i64)).wrapping_add(8_i64)) as i128);
                v12 = ((v28.wrapping_add(4_i64)).wrapping_add(1_i64));
                v13 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v13.wrapping_add(1_i64)));
                v14 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v14, v23);
                let _ = ((v14.wrapping_add(8_i64)), v10);
                let _ = ((v14.wrapping_add(16_i64)), v11);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v14.wrapping_add(24_i64)), _mm_load_si128(&[(v18 as i64)]));
                let _ = ((v14.wrapping_add(40_i64)), v19);
                let _ = ((v14.wrapping_add(48_i64)), v12);
                v15 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v33 = v13;
                let _ = qmemcpy(&[v32, v31, 0_i64]);
                v34 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
                _pc = if (v20 != -1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
                _pc = 12;
            }
            12 => {
                _pc = 17;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = ((v31.wrapping_add(0_i64)), (v32.wrapping_add(8_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 15;
            }
            15 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                let _ = sub_cdea6a(&[0_i64]);
                let _ = sub_f0ff1e(&[0_i64]);
                _pc = 17;
            }
            17 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf10100 | size=384B | source=crates/kr-services/src/referral.rs:214
// attributed_module=kr_services::referral | attr_crate=kr-services | attr_source=crates/kr-services/src/referral.rs:211 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f10100(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: f64 = 0.0_f64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v7;
                // __m256i v8;
                // __m256i v9;
                _pc = if ((a1.wrapping_add(4154_i64)) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                let _ = ((v10 as i64), 0_i64);
                v11 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 2 } else { 4 };
            }
            2 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 3;
            }
            3 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v10 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v11);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                v3 = (a1.wrapping_add(5616_i64));
                v4 = (a1.wrapping_add(5624_i64));
                let _ = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = ((a1.wrapping_add(4154_i64)), 0_i64);
                _pc = 6;
            }
            5 => {
                v3 = (a1.wrapping_add(5616_i64));
                v4 = (a1.wrapping_add(5624_i64));
                _pc = 6;
            }
            6 => {
                v5 = (sub_b68290(&[a1, a2]) as f64);
                let _ = sub_177cc50(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 7 } else { 9 };
            }
            7 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 3;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (0_i64, 0_i64);
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
                return sub_cd6a26(&[0_i64]);
            }
            10 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=381 | chunks=10
#[allow(dead_code)]
struct LocalsD87B2A {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    i: i64,
    j: u32,
    si128: i128,
    v100: i64,
    v102: u8,
    v103: i8,
    v104: i64,
    v105: u8,
    v106: i64,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: u64,
    v112: u32,
    v113: i64,
    v114: i64,
    v116: i128,
    v117: i64,
    v118: i64,
    v119: i32,
    v12: i64,
    v121: i64,
    v122: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i16,
    v133: i64,
    v134: i128,
    v135: u64,
    v136: u64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: u64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: u32,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v154: i64,
    v155: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: bool,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: f64,
    v178: f64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: u64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: u64,
    v191: u32,
    v192: i64,
    v193: i64,
    v194: i32,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i32,
    v204: i64,
    v205: i64,
    v206: u64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i128,
    v210: u64,
    v211: u32,
    v212: i64,
    v213: i64,
    v214: i128,
    v215: i64,
    v216: u64,
    v217: u64,
    v219: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i8,
    v229: i8,
    v23: i64,
    v230: i64,
    v231: i128,
    v232: i64,
    v233: i8,
    v234: i64,
    v238: f64,
    v24: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i8,
    v246: i8,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v255: i64,
    v256: i64,
    v257: i128,
    v258: i64,
    v259: i64,
    v26: u64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: f64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v28: i64,
    v29: i128,
    v30: i128,
    v32: u64,
    v33: i128,
    v35: i64,
    v36: u32,
    v37: u64,
    v39: i64,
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
    v50: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i8,
    v57: u8,
    v58: i32,
    v59: i64,
    v60: i8,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u8,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: f64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u32,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: f64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
}

// split-helper 1/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part0(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1629a97 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1bec3e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d006b4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d047ce = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2bfd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d03 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3510f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8c401 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d9008e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d916fb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eebc79 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v235;
            l.v7 = l.a5;
            l.v11 = l.a1;
            l.v12 = l.a5;
            l.v13 = 14_i64;
            return Some(if (l.a5 >= 2_i64) { 1 } else { 2 });
        }
        1 => {
            l.v13 = (l.a5.wrapping_sub(2_i64));
            return Some(2);
        }
        2 => {
            return Some(match l.v13 {
                0_i64 => 4, /* unrecovered variant at 0xd87b2a */
                1_i64 => 6, /* unrecovered variant at 0xd87b2a */
                2_i64 => 8, /* unrecovered variant at 0xd87b2a */
                3_i64 => 10, /* unrecovered variant at 0xd87b2a */
                4_i64 => 12, /* unrecovered variant at 0xd87b2a */
                5_i64 => 14, /* unrecovered variant at 0xd87b2a */
                6_i64 => 21, /* unrecovered variant at 0xd87b2a */
                7_i64 => 29, /* unrecovered variant at 0xd87b2a */
                8_i64 => 31, /* unrecovered variant at 0xd87b2a */
                9_i64 => 39, /* unrecovered variant at 0xd87b2a */
                10_i64 => 58, /* unrecovered variant at 0xd87b2a */
                11_i64 => 71, /* unrecovered variant at 0xd87b2a */
                12_i64 => 77, /* unrecovered variant at 0xd87b2a */
                13_i64 => 79, /* unrecovered variant at 0xd87b2a */
                14_i64 => 81, /* unrecovered variant at 0xd87b2a */
                15_i64 => 112, /* unrecovered variant at 0xd87b2a */
                16_i64 => 114, /* unrecovered variant at 0xd87b2a */
                17_i64 => 121, /* unrecovered variant at 0xd87b2a */
                18_i64 => 135, /* unrecovered variant at 0xd87b2a */
                19_i64 => 137, /* unrecovered variant at 0xd87b2a */
                20_i64 => 145, /* unrecovered variant at 0xd87b2a */
                21_i64 => 169, /* unrecovered variant at 0xd87b2a */
                22_i64 => 171, /* unrecovered variant at 0xd87b2a */
                23_i64 => 173, /* unrecovered variant at 0xd87b2a */
                24_i64 => 175, /* unrecovered variant at 0xd87b2a */
                25_i64 => 177, /* unrecovered variant at 0xd87b2a */
                26_i64 => 182, /* unrecovered variant at 0xd87b2a */
                27_i64 => 184, /* unrecovered variant at 0xd87b2a */
                28_i64 => 217, /* unrecovered variant at 0xd87b2a */
                29_i64 => 234, /* unrecovered variant at 0xd87b2a */
                30_i64 => 238, /* unrecovered variant at 0xd87b2a */
                31_i64 => 242, /* unrecovered variant at 0xd87b2a */
                32_i64 => 284, /* unrecovered variant at 0xd87b2a */
                33_i64 => 287, /* unrecovered variant at 0xd87b2a */
                34_i64 => 291, /* unrecovered variant at 0xd87b2a */
                35_i64 => 302, /* unrecovered variant at 0xd87b2a */
                36_i64 => 327, /* unrecovered variant at 0xd87b2a */
                37_i64 => 333, /* unrecovered variant at 0xd87b2a */
                38_i64 => 334, /* unrecovered variant at 0xd87b2a */
                39_i64 => 345, /* unrecovered variant at 0xd87b2a */
                40_i64 => 347, /* unrecovered variant at 0xd87b2a */
                41_i64 => 365, /* unrecovered variant at 0xd87b2a */
                42_i64 => 372, /* unrecovered variant at 0xd87b2a */
                _ => 380, /* unrecovered default arm at 0xd87b2a */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(355);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v86 = (l.a5.wrapping_add(8_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = sub_d34d03(&[l.a1, 0_i64]);
            let _ = sub_d8c401(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = sub_ef229e(&[0_i64, 0_i64]);
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = sub_eec73d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(8_i64))]); 0_i64 }), l.a4, l.a5, l.a6]);
            return None;
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v106 = (l.a5.wrapping_add(8_i64));
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), l.v106);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(25_i64))]);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(27_i64)), (0_i64.wrapping_add(28_i64))]);
            let _ = ((l.v269.wrapping_add(3_i64)), l.a4);
            l.v242 = l.a4;
            let _ = ((l.v271.wrapping_add(3_i64)), l.a4);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = sub_30da80(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            l.v108 = (sub_d2bfd7(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(552_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(560_i64))]); 0_i64 }), 0_i64]) as u64);
            let _ = ((l.v266.wrapping_add(0_i64)), l.v271);
            return Some(if ((l.v11.wrapping_add(536_i64)) == 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_1bec3e(&[(0_i64.wrapping_add(520_i64)), (0_i64.wrapping_add(552_i64))]);
            return Some(16);
        }
        16 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v266);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v11.wrapping_add(520_i64)));
            return Some(if ((sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(520_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(528_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) & 1_i64) != 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v110 = (l.v11.wrapping_add(520_i64));
            let _ = qmemcpy(&[l.v267, l.v271, 56_i64]);
            l.v111 = (((l.v108 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v112 = (((l.v110.wrapping_add(l.v109)) & 1_i64) as u32);
            l.v113 = ((l.v11.wrapping_add(528_i64)) & (l.v109.wrapping_sub(16_i64)));
            let _ = ((l.v110.wrapping_add(l.v109)), (l.v111 as i64));
            let _ = ((l.v110.wrapping_add((l.v113.wrapping_add(16_i64)))), (l.v111 as i64));
            let _ = ((l.v11.wrapping_add(536_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v11.wrapping_add(536_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(l.v112 as i64)]), 0_i64, 2_i64])]));
            l.v114 = (-56_i64.wrapping_mul(l.v109));
            let _ = ((l.v110.wrapping_add((l.v114.wrapping_sub(8_i64)))), ((l.v267.wrapping_add(3_i64)).wrapping_add(0_i64)));
            l.si128 = (_mm_load_si128(&[l.v267]) as i128);
            l.v116 = (_mm_load_si128(&[(l.v267.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v110.wrapping_add((l.v114.wrapping_sub(24_i64)))), _mm_load_si128(&[(l.v267.wrapping_add(2_i64))]));
            let _ = ((l.v110.wrapping_add((l.v114.wrapping_sub(40_i64)))), (l.v116 as i64));
            let _ = ((l.v110.wrapping_add((l.v114.wrapping_sub(56_i64)))), (l.si128 as i64));
            let _ = qmemcpy(&[l.v267, l.v106, 304_i64]);
            let _ = sub_d9008e(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            return Some(19);
        }
        18 => {
            let _ = sub_d047ce(&[0_i64]);
            let _ = sub_d047ce(&[0_i64]);
            let _ = sub_d006b4(&[0_i64]);
            return Some(19);
        }
        19 => {
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(if ((l.a1.wrapping_add(744_i64)) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return None;
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = ((l.a1.wrapping_add(744_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = sub_d34d03(&[l.a1, 0_i64]);
            l.v121 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(129);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v122 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v122, l.v121);
            let _ = sub_eebc79(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        28 => {
            return Some(29);
        }
        29 => {
            let _ = ((l.a1.wrapping_add(576_i64)), (l.a5.wrapping_add(8_i64)));
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v137 = (l.a5.wrapping_add(8_i64));
            l.v138 = (l.a5.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v139 = (l.a5.wrapping_add(32_i64));
            l.v140 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v140 != 0_i64) && ({ let _ = ({ l.v141 = l.v140; (l.v141 as i64) }); ((l.v140.wrapping_add(16_i64)) == 3_i64) })) { 32 } else { 36 });
        }
        32 => {
            let _ = qmemcpy(&[l.v271, (l.v7.wrapping_add(1_i64)), 24_i64]);
            l.v142 = (sub_1629a97(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v140.wrapping_add(248_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v140.wrapping_add(256_i64))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) as u64);
            let _ = ((l.v266.wrapping_add(0_i64)), l.v271);
            let _ = sub_d916fb(&[(0_i64.wrapping_add(216_i64)), (0_i64.wrapping_add(248_i64))]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v266);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v141.wrapping_add(216_i64)));
            l.v143 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v141.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v141.wrapping_add(224_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v145 = (l.v141.wrapping_add(216_i64));
            return Some(if (l.v143 == 1_i64) { 33 } else { 35 });
        }
        33 => {
            let _ = qmemcpy(&[l.v267, l.v271, 24_i64]);
            l.v146 = (((l.v142 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v147 = (((l.v145.wrapping_add(l.v144)) & 1_i64) as u32);
            l.v148 = ((l.v141.wrapping_add(224_i64)) & (l.v144.wrapping_sub(16_i64)));
            let _ = ((l.v145.wrapping_add(l.v144)), (l.v146 as i64));
            let _ = ((l.v145.wrapping_add((l.v148.wrapping_add(16_i64)))), (l.v146 as i64));
            let _ = ((l.v141.wrapping_add(232_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v141.wrapping_add(232_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(l.v147 as i64)]), 0_i64, 2_i64])]));
            l.v149 = (l.v145.wrapping_sub((32_i64.wrapping_mul(l.v144))));
            let _ = ((l.v149.wrapping_sub(16_i64)), ((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.v149.wrapping_sub(32_i64)), _mm_load_si128(&[l.v267]));
            let _ = ((l.v149.wrapping_sub(8_i64)), l.v139);
            return None;
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((l.v145.wrapping_sub(((32_i64.wrapping_mul(l.v144)).wrapping_sub(8_i64)))), l.v139);
            l.v21 = (l.v271 as i128);
            return Some(37);
        }
        36 => {
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), l.v137);
            let _ = (((l.v21 as i64).wrapping_add(1_i64)), l.v138);
            return Some(37);
        }
        37 => {
            return Some(208);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v76 = (l.a5.wrapping_add(8_i64));
            l.v77 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v77 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part1(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ef2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d17fbb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d3c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3561d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d79737 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d89e5f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8fd7b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d903fc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f32f13 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return None;
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v78 = l.v77;
            return Some(if ((l.v77.wrapping_add(16_i64)) != 2_i64) { 43 } else { 45 });
        }
        43 => {
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v79 = ((l.v77.wrapping_add(160_i64)) as u32);
            let _ = sub_11c2ea0(&[0_i64, l.a2, 0_i64]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) != 1_i64) { 46 } else { 48 });
        }
        46 => {
            return None;
        }
        47 => {
            return Some(48);
        }
        48 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v80 = ((l.v78.wrapping_add(32_i64)).wrapping_sub(16_i64));
            l.v81 = (16_i64.wrapping_mul((l.v78.wrapping_add(40_i64))));
            return Some(49);
        }
        49 => {
            return Some(if (l.v81 != 0_i64) { 50 } else { 56 });
        }
        50 => {
            l.v82 = (l.v80.wrapping_add(16_i64));
            l.v81 = (l.v81 as i64).wrapping_sub(16_i64);
            l.v17 = ((if ((l.v80.wrapping_add(16_i64)) == l.v76) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v80 = (l.v80 as i64).wrapping_add(16_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 51 } else { 55 });
        }
        51 => {
            let _ = sub_11c2ea0(&[0_i64, l.a2, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v82.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 52 } else { 53 });
        }
        52 => {
            l.v83 = (sub_d79737(&[0_i64, 0_i64]) as f64);
            let _ = sub_11ef2b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(53);
        }
        53 => {
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(49);
        }
        56 => {
            return None;
        }
        57 => {
            return Some(58);
        }
        58 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v243 = (l.a5.wrapping_add(32_i64));
            l.v124 = (l.a5.wrapping_add(8_i64));
            l.v125 = (l.a5.wrapping_add(16_i64));
            let _ = ((l.v266.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v266.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v266.wrapping_add(2_i64)), 0_i64);
            l.v126 = l.a1;
            l.v127 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v127 != 0_i64) && ({ let _ = ({ l.v128 = l.v127; (l.v128 as i64) }); ((l.v127.wrapping_add(16_i64)) == 3_i64) })) { 59 } else { 68 });
        }
        59 => {
            l.v129 = (l.v7.wrapping_add(1_i64));
            return Some(if (((l.v127.wrapping_add(24_i64)) == 0_i64) || ((l.v127.wrapping_add(32_i64)) != l.v243)) { 60 } else { 67 });
        }
        60 => {
            l.v130 = (l.v127.wrapping_add(168_i64));
            l.v131 = (l.v130.wrapping_add(((l.v127.wrapping_add(176_i64)).wrapping_add(1_i64))));
            l.v132 = (_mm_movemask_epi8(&[_mm_load_si128(&[l.v130])]) as i16);
            l.v133 = (l.v127.wrapping_add(192_i64));
            l.v134 = ((l.v127.wrapping_add(168_i64)) as i128);
            let _ = (((l.v267.wrapping_add(3_i64)).wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v127.wrapping_add(184_i64))]));
            let _ = (((l.v267.wrapping_add(2_i64)).wrapping_add(8_i64)), (l.v134 as i64));
            let _ = ((l.v127.wrapping_add(168_i64)), 0_i64);
            let _ = ((l.v127.wrapping_add(184_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v130);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v130.wrapping_add(1_i64)));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v131);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(4_i64)), (!(l.v132 as i64)));
            let _ = (((l.v267.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v133);
            let _ = (((l.v267.wrapping_add(4_i64)).wrapping_add(1_i64)), (l.v127.wrapping_add(168_i64)));
            let _ = sub_d903fc(&[0_i64]);
            let _ = sub_d8fd7b(&[0_i64]);
            let _ = qmemcpy(&[l.v266, l.v271, 24_i64]);
            return Some(if ((l.v128.wrapping_add(240_i64)) != 0_i64) { 61 } else { 66 });
        }
        61 => {
            let _ = sub_d17fbb(&[(0_i64.wrapping_add(216_i64))]);
            l.v135 = ((l.v128.wrapping_add(224_i64)) as u64);
            return Some(if ((l.v135 as i64) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = memset(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v128.wrapping_add(216_i64))]); 0_i64 }), 0_i64, (0_i64.wrapping_add(17_i64))]);
            return Some(63);
        }
        63 => {
            let _ = ((l.v128.wrapping_add(240_i64)), 0_i64);
            l.v136 = ((7_i64.wrapping_mul((((l.v135 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v135 as i64) < 8_i64) { 64 } else { 65 });
        }
        64 => {
            l.v136 = ((l.v135 as i64) as u64);
            return Some(65);
        }
        65 => {
            let _ = ((l.v128.wrapping_add(232_i64)), (l.v136 as i64));
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v128.wrapping_add(24_i64)), 1_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v128.wrapping_add(32_i64)), l.v243);
            let _ = sub_cf5237(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v128.wrapping_add(64_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v128.wrapping_add(72_i64))]); 0_i64 })]);
            let _ = ((l.v128.wrapping_add(80_i64)), ((l.v129.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.v128.wrapping_add(64_i64)), _mm_loadu_si128(&[l.v129]));
            let _ = sub_d89e5f(&[0_i64, 0_i64, 0_i64]);
            return Some(69);
        }
        68 => {
            let _ = sub_d89e5f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf5237(&[0_i64, 0_i64]);
            return Some(69);
        }
        69 => {
            return None;
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v67 = (l.a5.wrapping_add(8_i64));
            return Some(if ((l.a5.wrapping_add(56_i64)) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v68 = (l.a5.wrapping_add(32_i64));
            l.v69 = (l.a5.wrapping_add(40_i64));
            let _ = sub_eec73d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, l.a4, l.a5, l.a6]);
            let _ = sub_f32f13(&[0_i64, 0_i64]);
            let _ = sub_cf5237(&[0_i64, 0_i64]);
            return Some(75);
        }
        73 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v161 = (l.a5.wrapping_add(32_i64));
            l.v160 = 1_i64;
            l.v159 = (l.a5.wrapping_add(8_i64));
            return Some(74);
        }
        74 => {
            let _ = sub_d34d3c(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(75);
        }
        75 => {
            return None;
        }
        76 => {
            return Some(77);
        }
        77 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.a5.wrapping_add(24_i64)));
            let _ = ((l.v267.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.a5.wrapping_add(8_i64))]));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v75 = (l.a1.wrapping_add(24_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            return Some(285);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v117 = (l.a5.wrapping_add(8_i64));
            let _ = qmemcpy(&[((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v117, 336_i64]);
            l.v118 = sub_d3561d(&[]);
            let _ = ((((l.v271.wrapping_add(8_i64)) as u16) as i64), 0_i64);
            let _ = ((((((l.v271.wrapping_add(8_i64)) as u64) >> 16) as u8) as i64), 0_i64);
            let _ = ((l.v271.wrapping_add(6_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(21_i64)).wrapping_add(1_i64)), l.v118);
            let _ = ((l.v271.wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = ((l.v271.wrapping_add(3_i64)), -1_i64);
            let _ = sub_d34e60(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part2(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d008f6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d09f8b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e626 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d35f68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8fed9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8ff70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d90556 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc80b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f370be = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v250 = l.a1;
            l.v61 = (l.a5.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v62 = (l.a5.wrapping_add(24_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v63 = (l.a5.wrapping_add(32_i64));
            l.v258 = (l.a5.wrapping_add(80_i64));
            l.v257 = ((l.a5.wrapping_add(64_i64)) as i128);
            l.v265 = ((l.a5.wrapping_add(8_i64)) as f64);
            l.v245 = ((l.a5.wrapping_add(88_i64)) as i8);
            l.v246 = ((l.a5.wrapping_add(89_i64)) as i8);
            let _ = sub_f370be(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(304_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(312_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v262 = l.v62;
            l.v261 = l.v61;
            return Some(if ((((l.v271.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 82 } else { 84 });
        }
        82 => {
            l.v64 = (1_i64 as u8);
            return Some(97);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v259 = l.v63;
            let _ = qmemcpy(&[l.v267, l.v271, 576_i64]);
            l.v264 = (l.v271.wrapping_add(23_i64));
            l.v195 = (l.v271.wrapping_add(24_i64));
            l.v196 = (168_i64.wrapping_mul((l.v271.wrapping_add(25_i64))));
            l.v260 = ((l.v271.wrapping_add(24_i64)).wrapping_add((168_i64.wrapping_mul((l.v271.wrapping_add(25_i64))))));
            l.v247 = (l.v7.wrapping_add(6_i64));
            l.v256 = (l.v7.wrapping_add(7_i64));
            l.v263 = (l.v271.wrapping_add(24_i64));
            return Some(85);
        }
        85 => {
            return Some(if (2_i64 != 0_i64) { 86 } else { 110 });
        }
        86 => {
            l.v197 = l.v196;
            return Some(if (l.v196 != 0_i64) { 87 } else { 108 });
        }
        87 => {
            let _ = qmemcpy(&[l.v266, l.v195, 168_i64]);
            l.v198 = (l.v195.wrapping_add(168_i64));
            return Some(if (sub_d09f8b(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]) != 0_i64) { 88 } else { 105 });
        }
        88 => {
            return Some(if ((l.v266.wrapping_add(0_i64)) != 2_i64) { 89 } else { 104 });
        }
        89 => {
            l.v249 = (l.v266.wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v266, (l.v195.wrapping_add(8_i64)), 160_i64]);
            l.v215 = l.v260;
            return Some(90);
        }
        90 => {
            l.v216 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v215.wrapping_sub(l.v198)).wrapping_rem(_d) } }) as u64);
            l.v217 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v215.wrapping_sub(l.v198)).wrapping_div(_d) } }) as u64);
            return Some(91);
        }
        91 => {
            return Some(if (0_i64 != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_d00944(&[0_i64]);
            l.v198 = (l.v198 as i64).wrapping_add(168_i64);
            return Some(91);
        }
        93 => {
            let _ = sub_edc80b(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[((0_i64.wrapping_add(10_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(10_i64)).wrapping_add(1_i64))]);
            let _ = sub_d008f6(&[(0_i64.wrapping_add(13_i64))]);
            let _ = sub_d2e626(&[(0_i64.wrapping_add(7_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(14_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(15_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(16_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(16_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(17_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(18_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(19_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(19_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(20_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(21_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(22_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(22_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(23_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(24_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(25_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(25_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(26_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(27_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(28_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(28_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(29_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(30_i64)).wrapping_add(0_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(31_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(31_i64)).wrapping_add(1_i64))]);
            let _ = sub_cf5237(&[((0_i64.wrapping_add(32_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(33_i64)).wrapping_add(0_i64))]);
            let _ = sub_eab653(&[(0_i64.wrapping_add(34_i64))]);
            return Some(if (l.v197 != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v249);
            let _ = qmemcpy(&[((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v266, 160_i64]);
            l.v64 = (sub_cf5215(&[((0_i64.wrapping_add(3_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) as u8);
            let _ = sub_d00944(&[0_i64]);
            return Some(96);
        }
        95 => {
            l.v64 = (1_i64 as u8);
            return Some(96);
        }
        96 => {
            l.v63 = l.v259;
            return Some(97);
        }
        97 => {
            l.v219 = (l.v7.wrapping_add(5_i64));
            l.v220 = 2_i64;
            return Some(if ((l.v245 as i64) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v220 = l.v12;
            return Some(99);
        }
        99 => {
            let _ = sub_d8fed9(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v246 as i64) == 0_i64) { 100 } else { 102 });
        }
        100 => {
            l.v221 = (l.v7.wrapping_add(8_i64));
            let _ = (((l.v267.wrapping_add(11_i64)).wrapping_add(1_i64)), l.v261);
            let _ = (((l.v267.wrapping_add(12_i64)).wrapping_add(0_i64)), l.v262);
            let _ = (((l.v267.wrapping_add(12_i64)).wrapping_add(1_i64)), l.v63);
            let _ = ((l.v267.wrapping_add(13_i64)), l.v219);
            let _ = (((l.v267.wrapping_add(14_i64)).wrapping_add(0_i64)), ((l.v219.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), 4607182418800017408_i64);
            let _ = (((l.v267.wrapping_add(14_i64)).wrapping_add(8_i64)), _mm_loadu_si128(&[l.v221]));
            let _ = (((l.v267.wrapping_add(15_i64)).wrapping_add(1_i64)), ((l.v221.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = (((l.v267.wrapping_add(18_i64)).wrapping_add(8_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(18_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(16_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_d90556(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = ((l.v271.wrapping_add(0_i64)), (l.v257 as i64));
            let _ = ((l.v271.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[((0_i64.wrapping_add(14_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = (((l.v267.wrapping_add(11_i64)).wrapping_add(1_i64)), l.v261);
            let _ = (((l.v267.wrapping_add(12_i64)).wrapping_add(0_i64)), l.v262);
            let _ = (((l.v267.wrapping_add(12_i64)).wrapping_add(1_i64)), l.v63);
            let _ = ((l.v267.wrapping_add(13_i64)), l.v219);
            let _ = (((l.v267.wrapping_add(14_i64)).wrapping_add(0_i64)), (l.v7.wrapping_add(7_i64)));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), 4607182418800017408_i64);
            let _ = (((l.v267.wrapping_add(18_i64)).wrapping_add(8_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(18_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(16_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_d90556(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = ((l.v257 as i64) as i128);
            return Some(208);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(106);
        }
        105 => {
            let _ = sub_d00944(&[0_i64]);
            return Some(106);
        }
        106 => {
            l.v196 = (l.v197.wrapping_sub(168_i64));
            l.v195 = (l.v195 as i64).wrapping_add(168_i64);
            return Some(85);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(110);
        }
        109 => {
            return Some(85);
        }
        110 => {
            l.v215 = l.v260;
            l.v198 = l.v260;
            l.v249 = 2_i64;
            return Some(90);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = sub_d8ff70(&[l.a1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64]);
            return None;
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v55 = (l.a5.wrapping_add(8_i64));
            l.v56 = ((l.a5.wrapping_add(16_i64)) as i8);
            l.v57 = ((l.a5.wrapping_add(17_i64)) as u8);
            l.v58 = (l.a1 as i32);
            return Some(if (((l.v56 as i64) | ((l.v57 as i64) ^ 1_i64)) != 0_i64) { 115 } else { 118 });
        }
        115 => {
            l.v59 = 0_i64;
            return Some(if ((l.v57 as i64) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v59 = 0_i64;
            return Some(117);
        }
        117 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, (0_i64 ^ 15_i64)]);
            l.v60 = (0_i64 as i8);
            return Some(119);
        }
        118 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            l.v60 = (1_i64 as i8);
            return Some(119);
        }
        119 => {
            let _ = ((((l.v273.wrapping_add(8_i64)) as u8) as i64), 0_i64);
            let _ = ((((((l.v273.wrapping_add(8_i64)) as u64) >> 8) as u8) as i64), (l.v60 as i64));
            let _ = ((((((l.v273.wrapping_add(8_i64)) as u64) >> 16) as u8) as i64), (l.v60 as i64));
            let _ = ((l.v273.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v273.wrapping_add(3_i64)), -1_i64);
            let _ = qmemcpy(&[(l.v278.wrapping_add(288_i64)), l.v55, 656_i64]);
            let _ = sub_d35f68(&[0_i64]);
            let _ = sub_d34e60(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part3(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1629a97 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a45279 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d51f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0e010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2bc67 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d03 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d35071 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3510f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3561d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8f535 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dd3c6f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v90 = (l.a5.wrapping_add(8_i64));
            l.v91 = (l.a5.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v92 = (l.a5.wrapping_add(24_i64));
            l.v93 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v93 != 0_i64) { 122 } else { 133 });
        }
        122 => {
            l.v94 = l.v93;
            return Some(if (((l.v93.wrapping_add(16_i64)) == 3_i64) && ((l.v93.wrapping_add(192_i64)) != 0_i64)) { 123 } else { 132 });
        }
        123 => {
            l.v95 = (l.v7.wrapping_add(1_i64));
            l.v96 = sub_1629a97(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v93.wrapping_add(200_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v93.wrapping_add(208_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v97 = sub_d2bc67(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v94.wrapping_add(168_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v94.wrapping_add(176_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (l.v97 != 0_i64) { 124 } else { 131 });
        }
        124 => {
            let _ = sub_1a45279(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v97.wrapping_sub(408_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v97.wrapping_sub(400_i64))]); 0_i64 })]);
            return Some(if ((l.v268.wrapping_add(0_i64)) != -1_i64) { 125 } else { 130 });
        }
        125 => {
            l.v98 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 126 } else { 128 });
        }
        126 => {
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v98);
            let _ = (((l.v267.wrapping_add(2_i64)).wrapping_add(0_i64)), l.a4);
            let _ = ((l.v267.wrapping_add(0_i64)), _mm_loadu_si128(&[l.v95]));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v95.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = sub_d0d51f(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = BUG(&[]);
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), l.v90);
            let _ = (((l.v21 as i64).wrapping_add(1_i64)), l.v91);
            return Some(208);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v39 = (l.a5.wrapping_add(8_i64));
            l.v40 = (l.a5.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_d8f535(&[l.a1, 0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(24_i64))]); 0_i64 }), (0_i64.wrapping_add(32_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(64_i64))]); 0_i64 })]);
            return Some(331);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v157 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v157 == 0_i64) || ((l.v157.wrapping_add(16_i64)) != 4_i64)) { 138 } else { 140 });
        }
        138 => {
            return None;
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v157.wrapping_add(360_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v157.wrapping_add(368_i64))]); 0_i64 })]);
            l.v158 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(129);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = sub_d0e010(&[0_i64, 0_i64, 0_i64, l.a4]);
            return None;
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v102 = ((l.a5.wrapping_add(8_i64)) as u8);
            l.v103 = ((l.a5.wrapping_add(9_i64)) as i8);
            l.v104 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v104 != 0_i64) && ((l.v104.wrapping_add(16_i64)) == 4_i64)) { 146 } else { 154 });
        }
        146 => {
            return Some(if ((l.v103 as i64) == 0_i64) { 147 } else { 153 });
        }
        147 => {
            l.v105 = ((l.v104.wrapping_add(704_i64)) as u8);
            let _ = ((l.a3.wrapping_add(4901_i64)), 0_i64);
            let _ = ((l.v275.wrapping_add(0_i64)), 2_i64);
            let _ = sub_d34d03(&[0_i64, 0_i64]);
            return Some(if (((l.v102 as i64) & (l.v105 as i64)) == 0_i64) { 148 } else { 150 });
        }
        148 => {
            return None;
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v54 = l.v275;
            return Some(151);
        }
        151 => {
            let _ = sub_d34d03(&[0_i64, 0_i64]);
            return None;
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(158);
        }
        154 => {
            return Some(if ((l.v103 as i64) == 0_i64) { 155 } else { 157 });
        }
        155 => {
            let _ = ((l.a3.wrapping_add(4901_i64)), 0_i64);
            l.v54 = l.v275;
            return Some(356);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = sub_dd3c6f(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_dd3c6f(&[((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_dd3c6f(&[(0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
            l.v181 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v181, 22_i64);
            let _ = ((l.v181.wrapping_add(8_i64)), (l.v102 as i64));
            let _ = ((l.v181.wrapping_add(9_i64)), 0_i64);
            l.v182 = sub_d3561d(&[]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), 6_i64);
            let _ = (((l.v267.wrapping_add(5_i64)).wrapping_add(1_i64)), l.v181);
            let _ = (((l.v267.wrapping_add(21_i64)).wrapping_add(1_i64)), l.v182);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 8_i64);
            l.v183 = sub_d35071(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), l.v183);
            l.v184 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v184 == 0_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part4(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1be870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d03 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d3c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3609b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d360e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8fd21 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8ffed = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5bc4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6293 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = ((l.v184.wrapping_add(984_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), 11_i64);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v183);
            let _ = (((l.v267.wrapping_add(2_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.v267.wrapping_add(2_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = (((l.v267.wrapping_add(4_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v267.wrapping_add(5_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(6_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v267.wrapping_add(6_i64)).wrapping_add(10_i64)), 1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_d34d03(&[0_i64, 0_i64]);
            l.v185 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v185 != 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = sub_d8fd21(&[(0_i64.wrapping_add(960_i64))]);
            return Some(162);
        }
        162 => {
            let _ = ((l.v266.wrapping_add(0_i64)), l.v183);
            l.v186 = (sub_ee5bc4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(408_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(416_i64))]); 0_i64 }), 0_i64]) as u64);
            let _ = ((l.v271.wrapping_add(0_i64)), l.v266);
            return Some(if ((l.v11.wrapping_add(392_i64)) == 0_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = sub_1be870(&[(0_i64.wrapping_add(376_i64)), (0_i64.wrapping_add(408_i64))]);
            return Some(164);
        }
        164 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v271);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v11.wrapping_add(376_i64)));
            l.v187 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(376_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(384_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v189 = (l.v11.wrapping_add(376_i64));
            return Some(if (l.v187 == 1_i64) { 165 } else { 166 });
        }
        165 => {
            l.v190 = (((l.v186 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v191 = (((l.v189.wrapping_add(l.v188)) & 1_i64) as u32);
            l.v192 = ((l.v11.wrapping_add(384_i64)) & (l.v188.wrapping_sub(16_i64)));
            let _ = ((l.v189.wrapping_add(l.v188)), (l.v190 as i64));
            let _ = ((l.v189.wrapping_add((l.v192.wrapping_add(16_i64)))), (l.v190 as i64));
            let _ = ((l.v11.wrapping_add(392_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v11.wrapping_add(392_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(l.v191 as i64)]), 0_i64, 2_i64])]));
            l.v193 = (l.v188.wrapping_neg());
            let _ = ((l.v189.wrapping_sub(((16_i64.wrapping_mul(l.v188)).wrapping_sub(16_i64)))), l.v183);
            return Some(167);
        }
        166 => {
            l.v193 = (l.v188.wrapping_neg());
            return Some(167);
        }
        167 => {
            let _ = ((l.v189.wrapping_add(((16_i64.wrapping_mul(l.v193)).wrapping_sub(8_i64)))), l.a4);
            return None;
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = sub_d8ffed(&[l.a1, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(8_i64))]); 0_i64 })]);
            return None;
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v151 = (l.a5.wrapping_add(8_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = sub_d34d03(&[l.a1, 0_i64]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_d34d3c(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v159 = (l.a5.wrapping_add(8_i64));
            l.v160 = (l.a5.wrapping_add(56_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v161 = (l.a5.wrapping_add(32_i64));
            return Some(74);
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = ((l.a3.wrapping_add(4901_i64)), 0_i64);
            return Some(355);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v85 = sub_d3609b(&[l.a1, 0_i64]);
            return Some(if (l.v85 != 0_i64) { 178 } else { 180 });
        }
        178 => {
            let _ = sub_d360e1(&[0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v85.wrapping_add(88_i64))]); 0_i64 })]);
            return None;
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.a1 = l.v11;
            l.v179 = l.a3;
            l.v180 = l.a4;
            return Some(231);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v179 = l.a3;
            l.v180 = l.a4;
            return Some(231);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v43 = sub_d3609b(&[l.a1, 0_i64]);
            return Some(if (l.v43 == 0_i64) { 185 } else { 187 });
        }
        185 => {
            return None;
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v46 = l.v43;
            l.v47 = 1_i64;
            return Some(if (((l.v43.wrapping_add(48_i64)) != 0_i64) && ((({ l.v48 = (l.v43.wrapping_add(40_i64)); (l.v48 as i64) }).wrapping_add(64_i64)) != 2_i64)) { 188 } else { 192 });
        }
        188 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(80_i64))]);
            l.v49 = ((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 189 } else { 190 });
        }
        189 => {
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            l.v47 = 1_i64;
            return Some(191);
        }
        190 => {
            l.v47 = ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v50 = ((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(191);
        }
        191 => {
            return Some(193);
        }
        192 => {
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            return Some(193);
        }
        193 => {
            l.v227 = (l.v46.wrapping_add(96_i64));
            l.v251 = l.v11;
            l.v244 = l.v49;
            return Some(if (l.v227 != 0_i64) { 194 } else { 211 });
        }
        194 => {
            return Some(if (_InterlockedIncrement64(&[l.v227]) <= 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(129);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v228 = ((l.v46.wrapping_add(129_i64)) as i8);
            let _ = ((l.v46.wrapping_add(129_i64)), 1_i64);
            l.v229 = (1_i64 as i8);
            return Some(if ((l.v228 as i64) == 1_i64) { 198 } else { 210 });
        }
        198 => {
            l.v230 = l.v47;
            return Some(199);
        }
        199 => {
            let _ = sub_ef6293(&[0_i64, 0_i64]);
            l.v231 = ((l.v267.wrapping_add(0_i64)) as i128);
            l.v232 = 0_i64;
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part5(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7aa5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6fbb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a91 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3609b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d360e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0dd3d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v232 = ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(201);
        }
        201 => {
            l.v233 = (sub_cecc96(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]) as i8);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v233 as i64) != 0_i64) { 202 } else { 205 });
        }
        202 => {
            l.v234 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v234 != 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = ((l.v234.wrapping_add(992_i64)), ((l.v251.wrapping_add(712_i64)).wrapping_add(((500.0_f64).to_bits() as i64))));
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if ((l.v229 as i64) != 0_i64) { 206 } else { 207 });
        }
        206 => {
            let _ = sub_cd7a91(&[0_i64]);
            return Some(207);
        }
        207 => {
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), l.v244);
            let _ = (((l.v21 as i64).wrapping_add(1_i64)), l.v230);
            return Some(208);
        }
        208 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return None;
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v230 = l.v47;
            let _ = sub_f0dd3d(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
            let _ = sub_cd7a91(&[0_i64]);
            return Some(215);
        }
        211 => {
            l.v230 = l.v47;
            l.v227 = 0_i64;
            l.v17 = ((if ((l.v46.wrapping_add(129_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v46.wrapping_add(129_i64)), 1_i64);
            l.v229 = (0_i64 as i8);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 212 } else { 214 });
        }
        212 => {
            return Some(199);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = sub_eec73d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v229 = (0_i64 as i8);
            return Some(199);
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = sub_eec73d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, l.a4, l.a5, l.a6]);
            l.v164 = l.a4;
            l.v165 = sub_d3609b(&[0_i64, 0_i64]);
            return Some(if (l.v165 != 0_i64) { 218 } else { 227 });
        }
        218 => {
            l.v166 = (l.v165.wrapping_add(96_i64));
            return Some(if (l.v166 == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(228);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if (_InterlockedIncrement64(&[l.v166]) <= 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(129);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = sub_a32770(&[(0_i64.wrapping_add(26_i64))]);
            let _ = sub_cd7a91(&[0_i64]);
            return Some(if ((sub_a6fbb0(&[0_i64]) & 1_i64) != 0_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v168);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_3b7aa5(&[(0_i64.wrapping_add(24_i64)), 0_i64]);
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v169 = sub_d3609b(&[0_i64, 0_i64]);
            return Some(if (l.v169 != 0_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = sub_d360e1(&[0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v169.wrapping_add(88_i64))]); 0_i64 })]);
            return Some(232);
        }
        230 => {
            l.a1 = l.v11;
            l.v179 = l.a3;
            l.v180 = l.v164;
            return Some(231);
        }
        231 => {
            let _ = sub_d360e1(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(232);
        }
        232 => {
            return None;
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v170 = sub_d3609b(&[l.a1, 0_i64]);
            return Some(if (l.v170 != 0_i64) { 235 } else { 236 });
        }
        235 => {
            let _ = ((l.v170.wrapping_add(132_i64)), 1_i64);
            let _ = ((l.v170.wrapping_add(104_i64)), sub_b68380(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            return Some(236);
        }
        236 => {
            return None;
        }
        237 => {
            return Some(238);
        }
        238 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v271.wrapping_add(0_i64)), sub_d3564e(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64]));
            l.v150 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v150 != 0_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = ((l.v150.wrapping_add(984_i64)), ((l.v11.wrapping_add(712_i64)).wrapping_add(((2000.0_f64).to_bits() as i64))));
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part6(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1be684 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a67f30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ceb76e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d1e330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c4af = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3609b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5bc4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return None;
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v87 = sub_d3609b(&[l.a1, 0_i64]);
            return Some(if (l.v87 != 0_i64) { 243 } else { 244 });
        }
        243 => {
            let _ = ((l.v87.wrapping_add(133_i64)), 1_i64);
            l.v88 = l.v87;
            l.v255 = (l.v87.wrapping_add(8_i64));
            l.v89 = (l.v87.wrapping_add(112_i64));
            l.v7 = (l.v87.wrapping_add(120_i64));
            let _ = ((l.v87.wrapping_add(112_i64)), 0_i64);
            return Some(245);
        }
        244 => {
            l.v88 = 0_i64;
            l.v89 = 0_i64;
            return Some(245);
        }
        245 => {
            let _ = ((l.v266.wrapping_add(0_i64)), l.v89);
            let _ = ((l.v266.wrapping_add(1_i64)), l.v7);
            l.v248 = l.v7;
            return Some(if (sub_cf5215(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(80_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(88_i64))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64) { 246 } else { 266 });
        }
        246 => {
            l.v200 = 0_i64;
            return Some(if ((l.a3.wrapping_add(3936_i64)) != 255_i64) { 247 } else { 248 });
        }
        247 => {
            l.v200 = (l.a3.wrapping_add(3936_i64));
            return Some(248);
        }
        248 => {
            let _ = sub_a67f30(&[0_i64, 0_i64]);
            return Some(if ((l.v267.wrapping_add(0_i64)) >= ((5.0_f64).to_bits() as i64)) { 249 } else { 265 });
        }
        249 => {
            return Some(if (l.v89 != 0_i64) { 250 } else { 259 });
        }
        250 => {
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), l.a4);
            l.v206 = (sub_ee5bc4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(504_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(512_i64))]); 0_i64 }), 0_i64]) as u64);
            let _ = ((l.v271.wrapping_add(0_i64)), (l.v257 as i64));
            return Some(if ((l.v11.wrapping_add(488_i64)) == 0_i64) { 251 } else { 252 });
        }
        251 => {
            let _ = sub_1be684(&[(0_i64.wrapping_add(472_i64)), (0_i64.wrapping_add(504_i64))]);
            return Some(252);
        }
        252 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v271);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v11.wrapping_add(472_i64)));
            l.v207 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(472_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(480_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v209 = (l.v11.wrapping_add(472_i64));
            return Some(if (l.v207 == 1_i64) { 253 } else { 254 });
        }
        253 => {
            l.v210 = (((l.v206 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v211 = (((l.v209.wrapping_add(l.v208)) & 1_i64) as u32);
            l.v212 = ((l.v11.wrapping_add(480_i64)) & (l.v208.wrapping_sub(16_i64)));
            let _ = ((l.v209.wrapping_add(l.v208)), (l.v210 as i64));
            let _ = ((l.v209.wrapping_add((l.v212.wrapping_add(16_i64)))), (l.v210 as i64));
            let _ = ((l.v11.wrapping_add(488_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v11.wrapping_add(488_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(l.v211 as i64)]), 0_i64, 2_i64])]));
            l.v213 = (-24_i64.wrapping_mul(l.v208));
            let _ = ((l.v209.wrapping_add((l.v213.wrapping_sub(24_i64)))), l.a4);
            let _ = ((l.v209.wrapping_add((l.v213.wrapping_sub(16_i64)))), l.v89);
            let _ = ((l.v209.wrapping_add((l.v213.wrapping_sub(8_i64)))), l.v248);
            l.v214 = (0_i64 as i128);
            return Some(255);
        }
        254 => {
            l.v225 = (-24_i64.wrapping_mul(l.v208));
            l.v214 = (_mm_loadu_si128(&[(l.v209.wrapping_sub(((24_i64.wrapping_mul(l.v208)).wrapping_sub(16_i64))))]) as i128);
            let _ = ((l.v209.wrapping_add((l.v225.wrapping_sub(16_i64)))), l.v89);
            let _ = ((l.v209.wrapping_add((l.v225.wrapping_sub(8_i64)))), l.v248);
            return Some(255);
        }
        255 => {
            let _ = ((l.v267.wrapping_add(0_i64)), (l.v214 as i64));
            let _ = sub_ceb76e(&[0_i64]);
            l.v226 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v223 = l.v255;
            return Some(if ((l.v17 as i64) != 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(129);
        }
        257 => {
            return Some(258);
        }
        258 => {
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v226);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.a4);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v88);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v255);
            l.v224 = l.a3;
            return Some(263);
        }
        259 => {
            l.v222 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v223 = l.a4;
            return Some(if ((l.v17 as i64) != 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(129);
        }
        261 => {
            return Some(262);
        }
        262 => {
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v222);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.a4);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v88);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v255);
            l.v224 = l.a3;
            return Some(263);
        }
        263 => {
            let _ = sub_d2c4af(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v202 = 440_i64;
            return Some(if ((l.a3.wrapping_add(4120_i64)) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            l.v202 = 464_i64;
            return Some(268);
        }
        268 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a3.wrapping_add(192_i64)).wrapping_add((l.v202.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a3.wrapping_add(192_i64)).wrapping_add((l.v202.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = ((l.v271.wrapping_add(0_i64)), -1_i64);
            let _ = sub_d34d9d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((((l.v271.wrapping_add(8_i64)) as u16) as i64), 0_i64);
            let _ = ((((((l.v271.wrapping_add(8_i64)) as u64) >> 16) as u8) as i64), 0_i64);
            let _ = ((l.v271.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v271.wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = ((l.v271.wrapping_add(3_i64)), -1_i64);
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), sub_d34e60(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            l.v204 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v204 != 0_i64) { 269 } else { 280 });
        }
        269 => {
            return Some(if (l.v89 != 0_i64) { 270 } else { 274 });
        }
        270 => {
            l.v205 = (l.v204.wrapping_add(960_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v89);
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = sub_d1e330(&[(0_i64.wrapping_add(960_i64)), 0_i64]);
            return Some(if (l.v88 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return None;
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(278);
        }
        274 => {
            return Some(if (l.v88 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            return None;
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v205 = (l.v204.wrapping_add(960_i64));
            return Some(278);
        }
        278 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v255);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = sub_d1e330(&[0_i64, 0_i64]);
            return None;
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part7(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanForward = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (x as u32).trailing_zeros() as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7aa5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced24f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d34d03 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3510f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d9056b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d905ae = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5bc4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if (l.v89 != 0_i64) { 281 } else { 282 });
        }
        281 => {
            let _ = sub_ced24f(&[0_i64]);
            return Some(282);
        }
        282 => {
            return None;
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = sub_d34d03(&[l.a1, 0_i64]);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v75 = (l.v11.wrapping_add(24_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            return Some(285);
        }
        285 => {
            let _ = sub_3b7aa5(&[0_i64, 0_i64]);
            return None;
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v65 = (l.a5.wrapping_add(8_i64));
            l.v66 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v66 != 0_i64) && ((l.v66.wrapping_add(16_i64)) == 6_i64)) { 288 } else { 289 });
        }
        288 => {
            let _ = ((l.v66.wrapping_add(120_i64)), l.v65);
            return Some(289);
        }
        289 => {
            return None;
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v52 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if (l.v52 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return None;
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if ((l.v52.wrapping_add(16_i64)) != 6_i64) { 295 } else { 297 });
        }
        295 => {
            return None;
        }
        296 => {
            return Some(297);
        }
        297 => {
            let _ = ((l.v52.wrapping_add(128_i64)), 1_i64);
            l.v53 = (l.v52.wrapping_add(120_i64));
            return Some(if (l.v53 < 0_i64) { 298 } else { 300 });
        }
        298 => {
            return None;
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v53);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = sub_d9056b(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            l.v54 = l.v267;
            return Some(151);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v23 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v23 == 0_i64) || (((l.v23.wrapping_add(16_i64)) != 8_i64) || ((l.v23.wrapping_add(24_i64)) != 6_i64))) { 303 } else { 305 });
        }
        303 => {
            return Some(355);
        }
        304 => {
            return Some(305);
        }
        305 => {
            let _ = sub_d905ae(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v23.wrapping_add(104_i64))]); 0_i64 })]);
            l.v24 = l.v11;
            l.v25 = (l.v276.wrapping_add(0_i64));
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = sub_d34d03(&[0_i64, 0_i64]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v25);
            let _ = qmemcpy(&[((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v276.wrapping_add(1_i64)), 88_i64]);
            return Some(if ((l.v24.wrapping_add(50_i64)) != 0_i64) { 306 } else { 324 });
        }
        306 => {
            l.v26 = (sub_ee5bc4(&[(0_i64.wrapping_add(51_i64)), (0_i64.wrapping_add(52_i64)), 0_i64]) as u64);
            l.v27 = (l.v24.wrapping_add(47_i64));
            l.v28 = (l.v24.wrapping_add(48_i64));
            l.v29 = (_mm_cvtsi32_si128(&[((l.v26 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v30 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v29 as i64), (l.v29 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(307);
        }
        307 => {
            return Some(if true { 308 } else { 323 });
        }
        308 => {
            l.v32 = ((l.v28 & (l.v26 as i64)) as u64);
            l.v33 = (_mm_loadu_si128(&[(l.v27.wrapping_add((l.v32 as i64)))]) as i128);
            l.j = (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v33 as i64), (l.v30 as i64)])]) as u32);
            return Some(310);
        }
        309 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(307);
        }
        310 => {
            return Some(if true { 311 } else { 319 });
        }
        311 => {
            l.v35 = l.a4;
            return Some(if ((l.j as i64) == 0_i64) { 313 } else { 315 });
        }
        312 => {
            l.j = (((l.j as i64) & ((l.j as i64).wrapping_sub(1_i64))) as u32);
            return Some(310);
        }
        313 => {
            return Some(319);
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = _BitScanForward(&[(l.v36 as i64), (l.j as i64)]);
            l.v37 = ((16_i64.wrapping_mul((l.v28 & ((l.v32 as i64).wrapping_add((l.v36 as i64)))))) as u64);
            return Some(if (l.a4 == (l.v27.wrapping_sub(((l.v37 as i64).wrapping_sub(16_i64))))) { 316 } else { 318 });
        }
        316 => {
            l.v35 = (l.v27.wrapping_sub(((l.v37 as i64).wrapping_sub(8_i64))));
            return Some(325);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(310);
        }
        319 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v33 as i64), -1_i64])]) != 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part8(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3270b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3510f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d87b2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effd9b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f32f13 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(325);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v26 = ((l.i.wrapping_add(((l.v32 as i64).wrapping_add(16_i64)))) as u64);
            return Some(307);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v35 = l.a4;
            return Some(325);
        }
        325 => {
            let _ = sub_d87b2a(&[0_i64, l.a2, l.a3, 0_i64, 0_i64]);
            return None;
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v39 = (l.a5.wrapping_add(8_i64));
            l.v40 = (l.a5.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v41 = (l.a5.wrapping_add(24_i64));
            l.v42 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(129);
        }
        329 => {
            return Some(330);
        }
        330 => {
            let _ = sub_d3270b(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(331);
        }
        331 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return None;
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v14 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v14 != 0_i64) && (((l.v14.wrapping_add(16_i64)) == 8_i64) && ((l.v14.wrapping_add(24_i64)) == 5_i64))) { 335 } else { 339 });
        }
        335 => {
            l.v15 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = sub_cf6dcd(&[0_i64, 0_i64]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 336 } else { 337 });
        }
        336 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            return Some(338);
        }
        337 => {
            let _ = qmemcpy(&[l.v271, l.v267, 24_i64]);
            return Some(338);
        }
        338 => {
            return Some(340);
        }
        339 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            return Some(340);
        }
        340 => {
            l.v16 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(129);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = ((l.v266.wrapping_add(0_i64)), l.v271);
            let _ = ((l.v266.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            l.v18 = ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v19 = ((l.v267.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v20 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v20, l.v16);
            let _ = ((l.v20.wrapping_add(8_i64)), l.a4);
            let _ = ((l.v20.wrapping_add(16_i64)), (if (l.v13 == 37_i64) { 1_i64 } else { 0_i64 }));
            let _ = sub_effd9b(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64]);
            l.v21 = (l.v271 as i128);
            return Some(208);
        }
        344 => {
            return Some(345);
        }
        345 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_f32f13(&[0_i64, 0_i64]);
            return None;
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(if ((l.a3.wrapping_add(4153_i64)) != 0_i64) { 348 } else { 360 });
        }
        348 => {
            l.v71 = l.a1;
            l.v72 = (l.a3.wrapping_add(5616_i64));
            l.v73 = (l.a3.wrapping_add(5624_i64));
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(if ((l.v272.wrapping_add(0_i64)) == 255_i64) { 349 } else { 350 });
        }
        349 => {
            l.v74 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(351);
        }
        350 => {
            l.v238 = (sub_a32770(&[0_i64]) as f64);
            let _ = sub_cd6a26(&[0_i64]);
            l.v74 = (((l.v238 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(351);
        }
        351 => {
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = ((l.v271.wrapping_add(0_i64)), ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(359);
        }
        353 => {
            let _ = qmemcpy(&[l.v271, l.v267, 32_i64]);
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), 0_i64);
            l.v258 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 354 } else { 358 });
        }
        354 => {
            let _ = ((l.v271.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v267.wrapping_add(1_i64))]));
            let _ = (l.v271, (l.v267.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v267.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v257 as i64)]));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v258);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v11 = l.v71;
            return Some(355);
        }
        355 => {
            l.v54 = l.v267;
            return Some(356);
        }
        356 => {
            let _ = ((l.v54.wrapping_add(0_i64)), 2_i64);
            return Some(151);
        }
        357 => {
            return Some(358);
        }
        358 => {
            let _ = ((l.v271.wrapping_add(0_i64)), ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(359);
        }
        359 => {
            return Some(364);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xd87b2a | source=crates/kr-services/src/referral.rs:258 | blocks=360..381
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d87b2a_part9(l: &mut LocalsD87B2A, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cffd0f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d031ca = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d04b68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d3510f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d9056b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f343bd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = (((l.v257 as i64).wrapping_add(0_i64)), 0_i64);
            l.v258 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 361 } else { 363 });
        }
        361 => {
            let _ = ((l.v271.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v267.wrapping_add(1_i64))]));
            let _ = (l.v271, (l.v267.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v267.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v257 as i64)]));
            let _ = (((l.v267.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v258);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(355);
        }
        362 => {
            return Some(363);
        }
        363 => {
            let _ = ((l.v271.wrapping_add(0_i64)), ((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(364);
        }
        364 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(365);
        }
        365 => {
            l.v100 = sub_d3510f(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v100 != 0_i64) && ((l.v100.wrapping_add(16_i64)) == 11_i64)) { 366 } else { 370 });
        }
        366 => {
            return Some(if ((l.v100.wrapping_add(48_i64)) != 0_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_d9056b(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(369);
        }
        368 => {
            let _ = sub_f343bd(&[0_i64]);
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return None;
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v154 = sub_d2c461(&[(0_i64.wrapping_add(184_i64))]);
            return Some(if ((l.v154 == 0_i64) || (((l.v154.wrapping_add(16_i64)) != 12_i64) || ((l.v154.wrapping_add(448_i64)) != 0_i64))) { 373 } else { 375 });
        }
        373 => {
            return None;
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = ((l.v154.wrapping_add(448_i64)), 1_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_d04b68(&[0_i64, (0_i64.wrapping_add(24_i64))]);
            let _ = (((l.v267.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v277.wrapping_add(0_i64)));
            let _ = qmemcpy(&[((l.v267.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v277.wrapping_add(1_i64)), 416_i64]);
            l.v155 = (l.v11.wrapping_add(176_i64));
            l.v17 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(129);
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = sub_cffd0f(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            let _ = sub_d031ca(&[0_i64]);
            return None;
        }
        379 => {
            return Some(380);
        }
        380 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd87b2a | size=9013B | source=crates/kr-services/src/referral.rs:258
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d87b2a(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64) {
    let mut l = LocalsD87B2A {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        i: 0_i64,
        j: 0_u32,
        si128: 0_i128,
        v100: 0_i64,
        v102: 0_u8,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0_u8,
        v106: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_u32,
        v113: 0_i64,
        v114: 0_i64,
        v116: 0_i128,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i32,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i16,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_u64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u32,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: false,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0.0_f64,
        v178: 0.0_f64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_u32,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i32,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i32,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i128,
        v210: 0_u64,
        v211: 0_u32,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_u64,
        v219: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i8,
        v229: 0_i8,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0_i64,
        v233: 0_i8,
        v234: 0_i64,
        v238: 0.0_f64,
        v24: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i8,
        v246: 0_i8,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0.0_f64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v30: 0_i128,
        v32: 0_u64,
        v33: 0_i128,
        v35: 0_i64,
        v36: 0_u32,
        v37: 0_u64,
        v39: 0_i64,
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
        v50: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i8,
        v57: 0_u8,
        v58: 0_i32,
        v59: 0_i64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u8,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0.0_f64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d87b2a_part0(&mut l, _pc),
            1 => sub_d87b2a_part1(&mut l, _pc),
            2 => sub_d87b2a_part2(&mut l, _pc),
            3 => sub_d87b2a_part3(&mut l, _pc),
            4 => sub_d87b2a_part4(&mut l, _pc),
            5 => sub_d87b2a_part5(&mut l, _pc),
            6 => sub_d87b2a_part6(&mut l, _pc),
            7 => sub_d87b2a_part7(&mut l, _pc),
            8 => sub_d87b2a_part8(&mut l, _pc),
            9 => sub_d87b2a_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xefb7ff | size=262B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efb7ff(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee664a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee9e3c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efb05b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v8;
    // __m256i v9;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = v11; a3 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v11]), 0_i64])]) == 65535_i64) {
        v6 = (a3 as i128);
        v7 = ((a3.wrapping_add(1_i64)) as i128);
        let _ = (((v11.wrapping_add(2_i64)).wrapping_add(8_i64)), (a3.wrapping_add(2_i64)));
        let _ = (((v11.wrapping_add(1_i64)).wrapping_add(8_i64)), (v7 as i64));
        let _ = ((v11.wrapping_add(8_i64)), (v6 as i64));
        let _ = (((v11.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
        let _ = sub_ee664a(&[0_i64]);
        if ((0_i64.wrapping_add(0_i64)) == -2_i64) {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
        } else {
            let _ = (0_i64, 0_i64);
        }
        let _ = sub_ee9e3c(&[v10, 0_i64]);
        if ((v10.wrapping_add(0_i64)) == 255_i64) {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
        } else {
            let _ = sub_a06f70(&[0_i64, v10]);
            let _ = sub_cd6a26(&[v10]);
        }
        let _ = ((0_i64.wrapping_add(0_i64)), a2);
        let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[0_i64]));
        let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)));
        let _ = sub_efb05b(&[a2]);
        let _ = free(&[a3]);
    } else {
        let _ = sub_cfd355(&[a3]);
    }
}

// evidence=ida-playable | addr=0xefb905 | size=129B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efb905(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = v13; a3 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v13]), 0_i64])]) == 65535_i64) {
        v11 = (_mm_loadu_si128(&[a3]) as i128);
        v12 = ((a3.wrapping_add(1_i64)) as i128);
        let _ = ((v14.wrapping_add(2_i64)), (a3.wrapping_add(2_i64)));
        let _ = ((v14.wrapping_add(1_i64)), (v12 as i64));
        let _ = ((v14.wrapping_add(0_i64)), (v11 as i64));
        let _ = sub_eca780(&[v14, v8, v6, v7, v9, v10, a2]);
        let _ = free(&[a3]);
    } else {
        let _ = sub_cfd355(&[a3]);
    }
}

// evidence=ida-playable | addr=0xf0eb63 | size=8B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_f0eb63(mut a1: i64, mut a2: i64) -> i64 {
    sub_f0e879(a2);
    0
}

#[cfg(test)]
mod lifted_referral_tests {
    use super::{sub_f0eb63, sub_f0f27b};

    #[test]
    fn test_f0eb63_forwards_second_arg() {
        assert_eq!(sub_f0eb63(0x1234, 0), 0);
    }

    #[test]
    fn test_f0f27b_thunk_forwards_to_f0fa58() {
        let data: [i64; 6] = [0; 6];
        let _ = sub_f0f27b(data.as_ptr() as i64);
    }
}

// evidence=ida-playable | addr=0xf0f1b9 | size=194B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0f1b9(mut a1: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f100ce = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f10100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_f100ce(&[(a1.wrapping_add(5616_i64)), ((a1.wrapping_add(5624_i64)).wrapping_add(400_i64))]);
    let _ = ((a1.wrapping_add(4152_i64)), 257_i64);
    let _ = ((a1.wrapping_add(4154_i64)), 1_i64);
    let _ = sub_f10100(&[a1]);
    v2 = (a1.wrapping_add(936_i64));
    let _ = ((a1.wrapping_add(936_i64)), (v2.wrapping_add(1_i64)));
    v3 = sub_ea9107(&[1_i64, 0_i64]);
    v4 = sub_ee5a44(&[(a1.wrapping_add(888_i64)), v2, v3, 0_i64]);
    let _ = sub_ee5b51(&[v4, v5]);
    let _ = ((v7.wrapping_add(15_i64)), v2);
    let _ = ((((v7.wrapping_add(0_i64)) as u16) as i64), 21_i64);
    let _ = ((v7.wrapping_add(1_i64)), -1_i64);
    let _ = ((v7.wrapping_add(4_i64)), -1_i64);
    let _ = ((((v7.wrapping_add(16_i64)) as u8) as i64), 1_i64);
    return sub_ee8961(&[(a1.wrapping_add(808_i64)), v7]);
    0_i64
}

// evidence=ida-playable | addr=0xf0f27b | size=5B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_f0f27b(mut a1: i64) -> i64 {
    sub_f0fa58(a1)
}

// evidence=ida-playable | addr=0xf0fa58 | size=29B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0fa58(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec48d6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_3f795d(&[a1, (a1.wrapping_add(1_i64))]);
    return sub_ec48d6(&[(a1.wrapping_add(3_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf0fa75 | size=5B | source=crates/kr-services/src/referral.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0fa75() -> i64 {
    #[allow(non_snake_case)] let sub_f0ff1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_f0ff1e(&[]);
    0_i64
}
