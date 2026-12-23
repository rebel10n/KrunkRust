// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/settings_apply.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x79a0e0 | size=329B | source=crates/kr-app/src/play/settings_apply.rs:47
// attributed_module=kr_app::play::settings_apply | attr_crate=kr-app | attr_source=crates/kr-app/src/play/settings_apply.rs:47 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79a0e0(mut a1: i64, mut a2: u64, mut a3: f32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: f32 = 0.0_f32;
    let mut v3: u64 = 0_u64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = ((a1.wrapping_add(2_i64)) as u64);
                v4 = (((a2 as i64).wrapping_sub((v3 as i64))) as u64);
                _pc = if ((a2 as i64) >= (v3 as i64)) { 1 } else { 26 };
            }
            1 => {
                v5 = (((a2 as i64).wrapping_add(1_i64)) as u64);
                v6 = (((a2 as i64).wrapping_add((1_i64.wrapping_sub((v3 as i64))))) as u64);
                _pc = if (((a2 as i64).wrapping_add(1_i64)) <= (v3 as i64)) { 2 } else { 5 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = ((a1.wrapping_add(2_i64)), (v5 as i64));
                v3 = ((v5 as i64) as u64);
                _pc = 27;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v7 = (a1.wrapping_add(2_i64));
                _pc = if ((v6 as i64) > (a1.wrapping_sub((v3 as i64)))) { 6 } else { 20 };
            }
            6 => {
                v16 = a1;
                v17 = ((a2 as i64) as u64);
                v18 = ((a3 as i64) as f32);
                let _ = sub_18ae00(&[a1, (a1.wrapping_add(2_i64)), (v6 as i64), 4_i64, 4_i64]);
                a3 = ((v18 as i64) as f32);
                a1 = v16;
                a2 = ((v17 as i64) as u64);
                v7 = (v16.wrapping_add(2_i64));
                v8 = (v16.wrapping_add(1_i64));
                v9 = (v8.wrapping_add((4_i64.wrapping_mul(v7))));
                _pc = if ((v6 as i64) >= 2_i64) { 7 } else { 19 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v10 = (1_i64 as u64);
                _pc = if ((v4 as i64) < 8_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 15;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v11 = (((v4 as i64) & -8_i64) as u64);
                v9 = (v9 as i64).wrapping_add(((v4 as i64) & -8_i64));
                v10 = ((((v4 as i64) & -8_i64).wrapping_add(1_i64)) as u64);
                v12 = (v8.wrapping_add(((4_i64.wrapping_mul(v7)).wrapping_add(16_i64))));
                v13 = 0_i64;
                _pc = 12;
            }
            12 => {
                let _ = ((v12.wrapping_add(((4_i64.wrapping_mul(v13)).wrapping_sub(16_i64)))), 0_i64);
                let _ = ((v12.wrapping_add((4_i64.wrapping_mul(v13)))), 0_i64);
                v13 = (v13 as i64).wrapping_add(8_i64);
                _pc = if ((v11 as i64) != v13) { 12 } else { 13 };
            }
            13 => {
                _pc = if ((v4 as i64) != (v11 as i64)) { 14 } else { 18 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v14 = (((v3 as i64).wrapping_add(((v10 as i64).wrapping_add((!(a2 as i64)))))) as u64);
                _pc = 16;
            }
            16 => {
                let _ = (0_i64, 2143289344_i64);
                v14 = (v14 as i64).wrapping_add(1_i64) as u64;
                _pc = if ((v14 as i64) != 0_i64) { 16 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v7 = ((v6 as i64).wrapping_add((v7.wrapping_sub(1_i64))));
                _pc = 19;
            }
            19 => {
                _pc = 24;
            }
            20 => {
                v8 = (a1.wrapping_add(1_i64));
                v9 = (v8.wrapping_add((4_i64.wrapping_mul((v3 as i64)))));
                _pc = if ((v6 as i64) >= 2_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 8;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = (v9, 2143289344_i64);
                v5 = ((v7.wrapping_add(1_i64)) as u64);
                _pc = 3;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = if ((a2 as i64) >= (v3 as i64)) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_172658(&[(a2 as i64), (v3 as i64), 0_i64]);
                _pc = 29;
            }
            29 => {
                result = (a1.wrapping_add(1_i64));
                let _ = ((result.wrapping_add((4_i64.wrapping_mul((a2 as i64))))), (a3 as i64));
                return result;
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x79a230 | size=226B | source=crates/kr-app/src/play/settings_apply.rs:47
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79a230(mut a1: i64, mut a2: u64, mut a3: i8) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i8 = 0_i8;
    let mut v3: u64 = 0_u64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((v3 as i64) <= (a2 as i64)) { 1 } else { 17 };
            }
            1 => {
                v4 = (((a2 as i64).wrapping_add(1_i64)) as u64);
                v5 = (((a2 as i64).wrapping_add((1_i64.wrapping_sub((v3 as i64))))) as u64);
                _pc = if (((a2 as i64).wrapping_add(1_i64)) <= (v3 as i64)) { 2 } else { 5 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = ((a1.wrapping_add(2_i64)), (v4 as i64));
                v3 = ((v4 as i64) as u64);
                _pc = 18;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if ((v5 as i64) > (a1.wrapping_sub((v3 as i64)))) { 6 } else { 10 };
            }
            6 => {
                v12 = a1;
                v13 = ((a2 as i64) as u64);
                v14 = ((a3 as i64) as i8);
                let _ = sub_18ae00(&[a1, (a1.wrapping_add(2_i64)), (v5 as i64), 1_i64, 1_i64]);
                a1 = v12;
                a3 = ((v14 as i64) as i8);
                a2 = ((v13 as i64) as u64);
                v3 = ((v12.wrapping_add(2_i64)) as u64);
                v6 = (v12.wrapping_add(1_i64));
                v7 = (v6.wrapping_add((v3 as i64)));
                _pc = if ((v5 as i64) < 2_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 12;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 15;
            }
            10 => {
                v6 = (a1.wrapping_add(1_i64));
                v7 = (v6.wrapping_add((v3 as i64)));
                _pc = if ((v5 as i64) < 2_i64) { 11 } else { 14 };
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = (v7, 0_i64);
                v4 = (((v3 as i64).wrapping_add(1_i64)) as u64);
                _pc = 3;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v8 = a1;
                v9 = ((a2 as i64) as u64);
                v10 = ((a3 as i64) as i8);
                let _ = memset(&[v7, 0_i64, ((v5 as i64).wrapping_sub(1_i64))]);
                a1 = v8;
                a3 = ((v10 as i64) as i8);
                a2 = ((v9 as i64) as u64);
                v3 = (((v5 as i64).wrapping_add(((v3 as i64).wrapping_sub(1_i64)))) as u64);
                v7 = ((v3 as i64).wrapping_add(v6));
                _pc = 12;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if ((a2 as i64) >= (v3 as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_172658(&[(a2 as i64), (v3 as i64), 0_i64]);
                _pc = 20;
            }
            20 => {
                result = (a1.wrapping_add(1_i64));
                let _ = ((result.wrapping_add((a2 as i64))), (a3 as i64));
                return result;
            }
            21 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
