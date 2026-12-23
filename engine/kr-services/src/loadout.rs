// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/loadout.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf0e514 | size=293B | source=crates/kr-services/src/loadout.rs:317
// attributed_module=kr_services::loadout | attr_crate=kr-services | attr_source=crates/kr-services/src/loadout.rs:317 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e514(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v18;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v12]), 0_i64])]) == 65535_i64) {
        v10 = (a1.wrapping_add(2_i64));
        v9 = (a1 as i128);
        v7 = ((a3.wrapping_add(1_i64)) as i128);
        v8 = ((a3.wrapping_add(2_i64)) as i128);
        let _ = ((v13.wrapping_add(0_i64)), _mm_loadu_si128(&[a3]));
        let _ = ((v13.wrapping_add(2_i64)), (v8 as i64));
        let _ = ((v13.wrapping_add(1_i64)), (v7 as i64));
        v12 = a2;
        if ((((v13.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) && (0_i64 != 0_i64)) {
            let _ = ((v11.wrapping_add(0_i64)), (v9 as i64));
            let _ = ((v11.wrapping_add(1_i64)), 0_i64);
            v14 = 0_i64;
            v15 = 20_i64;
            v16 = 0_i64;
            v17 = 20_i64;
            let _ = (0_i64, 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = sub_eca780(&[0_i64]);
        let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v9 as i64).wrapping_add(1_i64))]); 0_i64 })]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
    }
}

// evidence=ida-playable | addr=0xf0dd3d | size=903B | source=crates/kr-services/src/loadout.rs:415
// attributed_module=kr_services::loadout | attr_crate=kr-services | attr_source=crates/kr-services/src/loadout.rs:409 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0dd3d(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v5: f64 = 0.0_f64;
    let mut v6: u64 = 0_u64;
    let mut v9: u8 = 0_u8;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a70e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e0c4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e0de = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e143 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e4c3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v19;
                v5 = ((a4.wrapping_add(8_i64)) as f64);
                v6 = (9223372036854775807_i64 as u64);
                _pc = if ((v5 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 1 } else { 2 };
            }
            1 => {
                v6 = ((v5 as i64) as u64);
                _pc = 2;
            }
            2 => {
                _pc = if ((v5 as i64) == ((0.0_f64).to_bits() as i64)) { 3 } else { 4 };
            }
            3 => {
                v6 = (0_i64 as u64);
                _pc = 4;
            }
            4 => {
                _pc = if (a4 == 0_i64) { 5 } else { 6 };
            }
            5 => {
                v6 = (0_i64 as u64);
                _pc = 6;
            }
            6 => {
                _pc = if ((v6 as i64) <= 15_i64) { 7 } else { 33 };
            }
            7 => {
                _pc = if ((v6 as i64) == 0_i64) { 8 } else { 23 };
            }
            8 => {
                _pc = if ((a4.wrapping_add(48_i64)) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                v14 = ((a4.wrapping_add(56_i64)) as i128);
                _pc = 11;
            }
            10 => {
                v14 = (0_i64 as i128);
                _pc = 11;
            }
            11 => {
                v15 = 0_i64;
                _pc = if ((v14 as i64) >= ((0.0_f64).to_bits() as i64)) { 12 } else { 13 };
            }
            12 => {
                v15 = (v14 as i64);
                _pc = 13;
            }
            13 => {
                v22 = ((v14 as i64) as i128);
                v16 = -1_i64;
                _pc = if ((v14 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 14 } else { 15 };
            }
            14 => {
                v16 = v15;
                _pc = 15;
            }
            15 => {
                let _ = sub_a70e60(&[0_i64]);
                let _ = sub_a53c60(&[0_i64]);
                let _ = sub_eba294(&[0_i64, a2, a3]);
                _pc = if ((v24 as i64) == 255_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = ((v20 as i64), ((v24 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 21;
            }
            17 => {
                v21 = ((v25 as i64) as i128);
                v20 = ((v24 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(4728_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_edd2e8(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(4728_i64))]);
                v24 = ((((((v24 as i64) >> 8) << 8) | ((5_i64 as u8) as i64))) as i128);
                let _ = sub_f0e0de(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                v17 = (v23.wrapping_add(1_i64));
                let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                _pc = if ((v24 as i64) != 255_i64) { 18 } else { 20 };
            }
            18 => {
                v21 = ((v25 as i64) as i128);
                v20 = ((v24 as i64) as i128);
                let _ = sub_f0e143(&[a1, 0_i64, 0_i64, 0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
                _pc = 34;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = ((v20 as i64), ((v24 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 21;
            }
            21 => {
                _pc = 31;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v9 = (sub_f0e0c4(&[({ let _ = (0_i64, [(0_i64.wrapping_add((v6 as i64)))]); 0_i64 })]) as u8);
                _pc = if ((v9 as i64) != 255_i64) { 24 } else { 32 };
            }
            24 => {
                v10 = ((v9 as i64) as i32);
                let _ = sub_f0e4c3(&[0_i64, 0_i64]);
                v11 = (v23.wrapping_add(1_i64));
                let _ = ((v22 as i64), (v23.wrapping_add(2_i64)));
                let _ = sub_eba294(&[0_i64, a2, a3]);
                _pc = if ((v24 as i64) == 255_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = ((v20 as i64), ((v24 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 30;
            }
            26 => {
                v21 = ((v25 as i64) as i128);
                v20 = ((v24 as i64) as i128);
                let _ = sub_f0e143(&[a1, 0_i64, 0_i64, 0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
                let _ = sub_eba294(&[0_i64, a2, a3]);
                _pc = if ((v24 as i64) != 255_i64) { 27 } else { 29 };
            }
            27 => {
                v21 = ((v25 as i64) as i128);
                v20 = ((v24 as i64) as i128);
                v12 = (32_i64.wrapping_mul((v10 as i64)));
                let _ = sub_cd6a26(&[(0_i64.wrapping_add((v12.wrapping_add(4248_i64))))]);
                v13 = ((v20 as i64) as i128);
                let _ = ((a1.wrapping_add((v12.wrapping_add(4264_i64)))), (v21 as i64));
                let _ = ((a1.wrapping_add((v12.wrapping_add(4248_i64)))), (v13 as i64));
                _pc = 34;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = ((v20 as i64), ((v24 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = ((v24 as i64), -9223372036854775795_i64);
                return sub_eef81c(&[a1, 0_i64]);
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf377c8 | size=318B | source=crates/kr-services/src/loadout.rs:431
// attributed_module=kr_services::loadout | attr_crate=kr-services | attr_source=crates/kr-services/src/loadout.rs:431 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f377c8(mut a1: i64, mut a2: f64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e143 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v5;
                let _ = sub_177cc50(&[0_i64, (a2 as i64)]);
                _pc = if ((v9 as i64) == 255_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = ((v7 as i64), ((v9 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v8 = ((v10 as i64) as i128);
                v7 = ((v9 as i64) as i128);
                let _ = sub_f0e143(&[a1, 0_i64, 0_i64, 0_i64]);
                let _ = sub_177cc50(&[0_i64, (a2 as i64)]);
                _pc = if ((v9 as i64) == 255_i64) { 4 } else { 6 };
            }
            4 => {
                let _ = ((v7 as i64), ((v9 as i64).wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v8 = ((v10 as i64) as i128);
                v7 = ((v9 as i64) as i128);
                let _ = sub_cd6a26(&[(0_i64.wrapping_add(4696_i64))]);
                v3 = ((v7 as i64) as i128);
                let _ = ((a1.wrapping_add(4712_i64)), (v8 as i64));
                let _ = ((a1.wrapping_add(4696_i64)), (v3 as i64));
                let _ = ((v9 as i64), -9223372036854775795_i64);
                let _ = sub_eef81c(&[a1, 0_i64]);
                let _ = (((v9 as i64).wrapping_add(1_i64)), (a2 as i64));
                let _ = ((v9 as i64), -9223372036854775794_i64);
                return sub_eef81c(&[a1, 0_i64]);
            }
            7 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf0e0c4 | size=26B | source=crates/kr-services/src/loadout.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e0c4(mut a1: i8) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v1: u8 = 0_u8;
    v1 = (((a1 as i64).wrapping_sub(1_i64)) as u8);
    result = (-1_i64 as i8);
    if ((v1 as i64) <= 13_i64) {
        return ((0_i64.wrapping_add((v1 as i64))) as i8);
    }
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xf0e0de | size=101B | source=crates/kr-services/src/loadout.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e0de(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v3: u8 = 0_u8;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab845 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ((v5 as i64), 0_i64);
    let _ = (((v5 as i64).wrapping_add(1_i64)), 1_i64);
    v6 = 0_i64;
    let _ = ((v7.wrapping_add(2_i64)), 1610612768_i64);
    let _ = ((v7.wrapping_add(0_i64)), (v5 as i64));
    let _ = ((v7.wrapping_add(1_i64)), 0_i64);
    v3 = (sub_17799b0(&[a2, v7]) as u8);
    let _ = sub_eab845(&[(v3 as i64)]);
    result = v6;
    let _ = ((a1.wrapping_add(16_i64)), v6);
    let _ = (a1, (v5 as i64));
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xf0e143 | size=896B | source=crates/kr-services/src/loadout.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e143(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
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
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v8 = (a1.wrapping_add(702_i64));
                v9 = (a1.wrapping_add(703_i64));
                _pc = if (v8 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 24;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v36 = ({ let _ = v8; ({ let _ = a2; ({ let _ = a3; a4 }) }) });
                v37 = v10;
                v38 = a2;
                let _ = sub_ea90c1(&[v40, a2, a3]);
                v11 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v11.wrapping_add(1_i64)));
                v12 = sub_ea9107(&[8_i64, 24_i64]);
                let _ = qmemcpy(&[v12, v40, 24_i64]);
                v13 = sub_ee5a44(&[(a1.wrapping_add(105_i64)), v11, v12, 0_i64]);
                let _ = sub_ee5b51(&[v13, v14]);
                v34 = sub_ee5b80(&[(a1.wrapping_add(94_i64)), (a1.wrapping_add(95_i64))]);
                v35 = v15;
                let _ = sub_b56ba0(&[]);
                v16 = 0_i64;
                v17 = 0_i64;
                _pc = 4;
            }
            4 => {
                v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v18 == 0_i64) { 4 } else { 5 };
            }
            5 => {
                v19 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                v39 = a3;
                _pc = if (v16 != 1_i64) { 6 } else { 15 };
            }
            6 => {
                _pc = if (v19 >= 0_i64) { 7 } else { 13 };
            }
            7 => {
                v32 = sub_cd279b(&[v17]);
                v30 = v24;
                v21 = sub_ea9107(&[128_i64, 256_i64]);
                let _ = (v21, 204_i64);
                let _ = ((v21.wrapping_add(8_i64)), 0_i64);
                let _ = ((v21.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v21.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v21.wrapping_add(32_i64)), v17);
                let _ = ((v21.wrapping_add(40_i64)), v18);
                let _ = ((v21.wrapping_add(48_i64)), 0_i64);
                let _ = ((v21.wrapping_add(56_i64)), v34);
                let _ = ((v21.wrapping_add(64_i64)), v35);
                let _ = ((v21.wrapping_add(72_i64)), v36);
                let _ = ((v21.wrapping_add(80_i64)), v37);
                let _ = ((v21.wrapping_add(88_i64)), v11);
                let _ = ((v21.wrapping_add(112_i64)), 0_i64);
                let _ = ((v21.wrapping_add(136_i64)), 0_i64);
                let _ = ((v21.wrapping_add(120_i64)), 0_i64);
                let _ = ((v21.wrapping_add(152_i64)), v32);
                let _ = ((v21.wrapping_add(160_i64)), v30);
                v25 = sub_15fc719(&[(v17.wrapping_add(39_i64)), v21, v21]);
                v33 = v18;
                v26 = (v17.wrapping_add(64_i64));
                _pc = if (v26 != 0_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = ({ let _ = (v26.wrapping_add((((((v17.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v33 });
                _pc = 9;
            }
            9 => {
                _pc = if (v25 != 0_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_19d4920(&[v17, v25]);
                _pc = 11;
            }
            11 => {
                _pc = 21;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = BUG(&[]);
                _pc = 15;
            }
            15 => {
                _pc = if (v19 < 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 14;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v31 = sub_cd6176(&[v17]);
                v29 = v20;
                v21 = sub_ea9107(&[128_i64, 256_i64]);
                let _ = (v21, 204_i64);
                let _ = ((v21.wrapping_add(8_i64)), 0_i64);
                let _ = ((v21.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v21.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v21.wrapping_add(32_i64)), v17);
                let _ = ((v21.wrapping_add(40_i64)), v18);
                let _ = ((v21.wrapping_add(48_i64)), 0_i64);
                let _ = ((v21.wrapping_add(56_i64)), v34);
                let _ = ((v21.wrapping_add(64_i64)), v35);
                let _ = ((v21.wrapping_add(72_i64)), v36);
                let _ = ((v21.wrapping_add(80_i64)), v37);
                let _ = ((v21.wrapping_add(88_i64)), v11);
                let _ = ((v21.wrapping_add(112_i64)), 0_i64);
                let _ = ((v21.wrapping_add(136_i64)), 0_i64);
                let _ = ((v21.wrapping_add(120_i64)), 0_i64);
                let _ = ((v21.wrapping_add(152_i64)), v31);
                let _ = ((v21.wrapping_add(160_i64)), v29);
                v22 = sub_15fc719(&[(v17.wrapping_add(62_i64)), v21, v21]);
                v33 = v18;
                v23 = (v17.wrapping_add(96_i64));
                _pc = if (v23 != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = ({ let _ = (v23.wrapping_add((((((v17.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v33 });
                _pc = 20;
            }
            20 => {
                let _ = sub_19d2520(&[(v17.wrapping_add(16_i64)), v22]);
                _pc = 21;
            }
            21 => {
                v27 = _InterlockedCompareExchange64(&[v21, 132_i64, 204_i64]);
                a2 = v38;
                _pc = if (v27 != 204_i64) { 22 } else { 23 };
            }
            22 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = v21;
                _pc = 23;
            }
            23 => {
                v8 = (a1.wrapping_add(702_i64));
                v9 = (a1.wrapping_add(703_i64));
                a3 = v39;
                _pc = 24;
            }
            24 => {
                let _ = ({ let _ = v8; ({ let _ = a2; ({ let _ = a3; a4 }) }) });
                return sub_cd6a26(&[a4]);
            }
            25 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf0e4c3 | size=81B | source=crates/kr-services/src/loadout.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f0e4c3(mut a1: i64, mut a2: u8) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = (0_i64.wrapping_add((a2 as i64)));
    let _ = ((v4.wrapping_add(0_i64)), (0_i64.wrapping_add((0_i64.wrapping_add((a2 as i64))))));
    let _ = ((v4.wrapping_add(1_i64)), v2);
    let _ = ((v4.wrapping_add(2_i64)), v4);
    let _ = ((v4.wrapping_add(3_i64)), 0_i64);
    return sub_eacd58(&[a1, 0_i64]);
    0_i64
}
