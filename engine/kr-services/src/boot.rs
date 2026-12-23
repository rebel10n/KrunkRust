// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/boot.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf294d7 | size=1342B | source=crates/kr-services/src/boot.rs:211
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f294d7(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: f64 = 0.0_f64;
    let mut v14: i128 = 0_i128;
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
    let mut v37: f64 = 0.0_f64;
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
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v45.wrapping_add(0_i64)), a1);
                let _ = ((v45.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v43]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v8 = ((a3.wrapping_add(8_i64)) as i8);
                _pc = if (a3 != -1_i64) { 4 } else { 8 };
            }
            4 => {
                v43 = a3;
                let _ = ((v44.wrapping_add(0_i64)), (v8 as i64));
                // field: EntrypointRequest::payload_flags (u8 @ +25)
                v9 = ((a3.wrapping_add(25_i64)) as i128);
                let _ = ((v44.wrapping_add(1_i64)), _mm_loadu_si128(&[(a3.wrapping_add(9_i64))]));
                let _ = ((v44.wrapping_add(17_i64)), (v9 as i64));
                let _ = ((v44.wrapping_add(32_i64)), (a3.wrapping_add(5_i64)));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v47.wrapping_add(0_i64)), v43);
                let _ = ((v47.wrapping_add(1_i64)), 0_i64);
                let _ = ((v46.wrapping_add(0_i64)), 0_i64);
                let _ = ((v46.wrapping_add(1_i64)), 17_i64);
                let _ = ((v46.wrapping_add(2_i64)), 0_i64);
                let _ = ((v46.wrapping_add(3_i64)), 17_i64);
                let _ = ((v46.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ebd512(&[0_i64]);
                _pc = 39;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (((v8 as i64) & 1_i64) != 0_i64) { 9 } else { 37 };
            }
            9 => {
                v35 = (a2.wrapping_add(5616_i64));
                v33 = (a2.wrapping_add(5624_i64));
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
                v12 = ((v48.wrapping_add(0_i64)) as i8);
                _pc = if ((v48.wrapping_add(0_i64)) != 255_i64) { 10 } else { 11 };
            }
            10 => {
                v37 = (sub_a32770(&[0_i64]) as f64);
                let _ = sub_cd6a26(&[0_i64]);
                _pc = 11;
            }
            11 => {
                v13 = (sub_b68290(&[0_i64, 0_i64]) as f64);
                _pc = if (((v12 as i64) != -1_i64) && (((v37 as i64) != ((0.0_f64).to_bits() as i64)) && (((v13 as i64).wrapping_sub((v37 as i64))) < ((604800000.0_f64).to_bits() as i64)))) { 12 } else { 14 };
            }
            12 => {
                let _ = ((a2.wrapping_add(5752_i64)), 1_i64);
                _pc = 38;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = sub_177cc50(&[0_i64, 0_i64]);
                _pc = if (v43 == 255_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ((v46.wrapping_add(0_i64)), v44);
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                v14 = (_mm_loadu_si128(&[v43]) as i128);
                let _ = ((v46.wrapping_add(2_i64)), (v44.wrapping_add(8_i64)));
                let _ = (v46, (v14 as i64));
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
                let _ = sub_cd6a26(&[0_i64]);
                v36 = 0_i64;
                v38 = v15;
                v16 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v16.wrapping_add(1_i64)));
                v17 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v17, v6);
                let _ = ((v17.wrapping_add(1_i64)), v7);
                v18 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v20 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(760_i64))]); 0_i64 })]);
                v34 = v21;
                let _ = sub_b56ba0(&[]);
                v22 = 0_i64;
                v23 = 0_i64;
                _pc = 17;
            }
            17 => {
                v24 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v24 == 0_i64) { 17 } else { 18 };
            }
            18 => {
                v25 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v22 == 1_i64) { 19 } else { 28 };
            }
            19 => {
                _pc = if (v25 >= 0_i64) { 20 } else { 27 };
            }
            20 => {
                v41 = sub_cd6176(&[0_i64]);
                v39 = v26;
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
                let _ = ((v27.wrapping_add(64_i64)), v34);
                let _ = ((v27.wrapping_add(72_i64)), v36);
                let _ = ((v27.wrapping_add(80_i64)), v38);
                let _ = ((v27.wrapping_add(88_i64)), v16);
                let _ = ((v27.wrapping_add(112_i64)), 0_i64);
                let _ = ((v27.wrapping_add(136_i64)), 0_i64);
                let _ = ((v27.wrapping_add(120_i64)), 0_i64);
                let _ = ((v27.wrapping_add(152_i64)), v41);
                let _ = ((v27.wrapping_add(160_i64)), v39);
                v28 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                v43 = v24;
                v29 = (v23.wrapping_add(96_i64));
                _pc = if (v29 != 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v23.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 22;
            }
            22 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 23;
            }
            23 => {
                _pc = if (_InterlockedCompareExchange64(&[v27, 132_i64, 204_i64]) != 204_i64) { 24 } else { 25 };
            }
            24 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v27 + 16) + 32LL))(a1: v27);
                _pc = 25;
            }
            25 => {
                _pc = 39;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 36;
            }
            28 => {
                _pc = if (v25 >= 0_i64) { 29 } else { 35 };
            }
            29 => {
                v42 = sub_cd279b(&[0_i64]);
                v40 = v30;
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
                let _ = ((v27.wrapping_add(64_i64)), v34);
                let _ = ((v27.wrapping_add(72_i64)), v36);
                let _ = ((v27.wrapping_add(80_i64)), v38);
                let _ = ((v27.wrapping_add(88_i64)), v16);
                let _ = ((v27.wrapping_add(112_i64)), 0_i64);
                let _ = ((v27.wrapping_add(136_i64)), 0_i64);
                let _ = ((v27.wrapping_add(120_i64)), 0_i64);
                let _ = ((v27.wrapping_add(152_i64)), v42);
                let _ = ((v27.wrapping_add(160_i64)), v40);
                v31 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                v43 = v24;
                v32 = (v23.wrapping_add(64_i64));
                _pc = if (v32 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v23.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 31;
            }
            31 => {
                _pc = if (v31 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 33;
            }
            33 => {
                _pc = 23;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = BUG(&[]);
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = 39;
            }
            39 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
