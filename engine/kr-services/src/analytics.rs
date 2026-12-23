// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/analytics.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xef8a5c | size=863B | source=crates/kr-services/src/analytics.rs:251
// attributed_module=kr_services::analytics | attr_crate=kr-services | attr_source=crates/kr-services/src/analytics.rs:251 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef8a5c(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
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
    let mut v5: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a62d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e15 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e62 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v23 = a5;
                v22 = a4;
                v5 = 0_i64;
                _pc = if ((a1.wrapping_add(3936_i64)) != 255_i64) { 1 } else { 2 };
            }
            1 => {
                v5 = (a1.wrapping_add(3936_i64));
                _pc = 2;
            }
            2 => {
                v21 = v5;
                v20 = (a1.wrapping_add(5616_i64));
                result = (a1.wrapping_add(5624_i64));
                v19 = result;
                v7 = (a2.wrapping_add(248_i64));
                i = (344_i64.wrapping_mul(a3));
                _pc = 3;
            }
            3 => {
                _pc = if (i != 0_i64) { 4 } else { 26 };
            }
            4 => {
                _pc = if ((v7.wrapping_sub(32_i64)) == 8_i64) { 6 } else { 25 };
            }
            5 => {
                i = (i as i64).wrapping_sub(344_i64);
                _pc = 3;
            }
            6 => {
                result = (v7.wrapping_sub(40_i64));
                _pc = if (result == 8746956283274491235_i64) { 7 } else { 24 };
            }
            7 => {
                v9 = sub_cd54ad(&[0_i64]);
                v11 = v10;
                _pc = if (v9 == 0_i64) { 8 } else { 9 };
            }
            8 => {
                v11 = 0_i64;
                v9 = 1_i64;
                _pc = 9;
            }
            9 => {
                result = sub_ef8e15(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (result == 0_i64) { 10 } else { 23 };
            }
            10 => {
                let _ = ((v17 as i64), 0_i64);
                v18 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                v24 = v9;
                v25 = v11;
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v13 as i64) == 255_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 21;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v16 = ((v14 as i64) as i128);
                v15 = ((v13 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v13 as i64) == 255_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 21;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v16 = ((v14 as i64) as i128);
                v15 = ((v13 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef8e62(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v7.wrapping_sub(248_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v7.wrapping_sub(240_i64))]); 0_i64 })]);
                _pc = if ((v13 as i64) == 255_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 21;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v16 = ((v14 as i64) as i128);
                v15 = ((v13 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if (((v13 as i64) == 255_i64) || ({ let _ = ({ v16 = ((v14 as i64) as i128); (v16 as i64) }); ({ let _ = ({ v15 = ((v13 as i64) as i128); (v15 as i64) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]); ({ let _ = ({ v12 = (sub_a62d20(&[0_i64, 0_i64, 0_i64]) as f64); (v12 as i64) }); ({ let _ = sub_177cc50(&[0_i64, 0_i64]); ((v13 as i64) == 255_i64) }) }) }) }) }) }) })) { 20 } else { 22 };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = ((v15 as i64), ((v13 as i64).wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 22;
            }
            22 => {
                v16 = ((v14 as i64) as i128);
                v15 = ((v13 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v26.wrapping_add(3_i64)), v18);
                let _ = ((v26.wrapping_add(1_i64)), (v17 as i64));
                let _ = ((((v26.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                result = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v7 = (v7 as i64).wrapping_add(344_i64);
                _pc = 3;
            }
            26 => {
                return result;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf181dc | size=679B | source=crates/kr-services/src/analytics.rs:266
// attributed_module=kr_services::analytics | attr_crate=kr-services | attr_source=crates/kr-services/src/analytics.rs:266 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f181dc(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: f64) -> i64 {
    let mut v15: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v14;
    // __m256i v16;
    v20 = ((a8 as i64) as f64);
    v21 = ((a7 as i64) as f64);
    v19 = a2;
    let _ = ((v17 as i64), 0_i64);
    v18 = 0_i64;
    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
    let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
    if ((0_i64.wrapping_add(0_i64)) != -1_i64) {
        let _ = (0_i64, 0_i64);
        let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
        let _ = sub_cd7806(&[0_i64]);
        let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
        let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
        if ((0_i64.wrapping_add(0_i64)) != -1_i64) {
            let _ = (0_i64, 0_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            if ((0_i64.wrapping_add(0_i64)) != -1_i64) {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                if ((0_i64.wrapping_add(0_i64)) != -1_i64) {
                    let _ = (0_i64, 0_i64);
                    let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                    let _ = sub_cd7806(&[0_i64]);
                    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                    let _ = sub_177cc50(&[0_i64, 0_i64]);
                    if ((0_i64.wrapping_add(0_i64)) != -1_i64) {
                        let _ = (0_i64, 0_i64);
                        let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                        let _ = sub_cd7806(&[0_i64]);
                        let _ = ((0_i64.wrapping_add(1_i64)), (v17 as i64));
                        let _ = ((0_i64.wrapping_add(3_i64)), v18);
                        let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                        return sub_ef8e70(&[a1, 0_i64, 0_i64, 0_i64, 0_i64]);
                    }
                }
            }
        }
    }
    let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
    let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xf33e7c | size=407B | source=crates/kr-services/src/analytics.rs:311
// attributed_module=kr_services::analytics | attr_crate=kr-services | attr_source=crates/kr-services/src/analytics.rs:309 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f33e7c(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v4: f64 = 0.0_f64;
    let mut v5: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2d297 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v7;
                // __m256i v8;
                // __m256i v12;
                _pc = if ((a1.wrapping_add(3328_i64)) == 1_i64) { 1 } else { 13 };
            }
            1 => {
                let _ = ((v9 as i64), 0_i64);
                v10 = 0_i64;
                let _ = ((a1.wrapping_add(3328_i64)), 0_i64);
                _pc = if ((a1.wrapping_add(3968_i64)) != 0_i64) { 2 } else { 6 };
            }
            2 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                v4 = (sub_f2d297(&[a1]) as f64);
                let _ = sub_177cc50(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3 } else { 5 };
            }
            3 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 12;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                v5 = 0_i64;
                _pc = if (a2 != 0_i64) { 7 } else { 8 };
            }
            7 => {
                v5 = a2;
                _pc = 8;
            }
            8 => {
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 9 } else { 11 };
            }
            9 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(3_i64)), v10);
                let _ = ((0_i64.wrapping_add(1_i64)), (v9 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                return sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 12;
            }
            12 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 13;
            }
            13 => {
                return result;
            }
            14 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
