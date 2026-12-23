// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/discord.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf21f03 | size=601B | source=crates/kr-services/src/discord.rs:31
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f21f03(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i8 = 0_i8;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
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
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eebc18 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8edf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efca63 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v18;
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v21.wrapping_add(0_i64)), a1);
    let _ = ((v21.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v24]), 0_i64])]) == 65535_i64) {
        v11 = (a3 as i8);
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        v20 = ((a3.wrapping_add(24_i64)) as i128);
        v19 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
        v12 = sub_eebc18(&[0_i64, 0_i64, 0_i64, 0_i64]);
        let _ = sub_ef8edf(&[0_i64, 0_i64, 0_i64]);
        if (((v11 as i64) & 1_i64) != 0_i64) {
            let _ = ((0_i64.wrapping_add(2_i64)), (v20 as i64));
            let _ = (0_i64, _mm_load_si128(&[(v19 as i64)]));
            if (0_i64 != 0_i64) {
                let _ = ((v22 as i64), 0_i64);
                let _ = (((v22 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(1_i64)), 20_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(1_i64)), 20_i64);
                let _ = (((v24.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v13 = sub_177ccd0(&[0_i64, 0_i64]);
            if ((v13 != 0_i64) && (sub_cf6ddb(&[0_i64]) != 0_i64)) {
                let _ = sub_efca63(&[0_i64, 0_i64]);
                let _ = sub_efcb4f(&[0_i64, ({ let _ = (0_i64, [((v22 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(5_i64)), v23);
                let _ = ((0_i64.wrapping_add(5_i64)), (v22 as i64));
                v14 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v14.wrapping_add(1_i64)));
                v15 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v15, v6);
                let _ = ((v15.wrapping_add(1_i64)), v7);
                v16 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                let _ = (((v24.wrapping_add(7_i64)).wrapping_add(1_i64)), v14);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(0_i64)), 3844_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64);
                let _ = ((v24.wrapping_add(3_i64)), _mm_loadu_si128(&[0_i64]));
                let _ = ((v24.wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(5_i64)));
                let _ = (((v24.wrapping_add(8_i64)).wrapping_add(0_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
            } else {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_ee675e(&[0_i64]);
    }
}
