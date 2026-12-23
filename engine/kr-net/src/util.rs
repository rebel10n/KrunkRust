// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/util.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x626590 | size=424B | source=crates/kr-net/src/util.rs:2
// attributed_module=kr_net::util | attr_crate=kr-net | attr_source=crates/kr-net/src/util.rs:2 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_626590(mut a1: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: bool = false;
    let mut v12: i64 = 0_i64;
    let mut v13: u32 = 0_u32;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: i8 = 0_i8;
    let mut v21: i64 = 0_i64;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: bool = false;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d20b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(112_i64)) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(112_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 26;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if (a1 <= ((0.0_f64).to_bits() as i64)) { 6 } else { 9 };
            }
            6 => {
                v20 = (1_i64 as i8);
                _pc = 7;
            }
            7 => {
                result = (0_i64 as i8);
                _pc = 41;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v2 = (sub_2d20b0(&[({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { a1.wrapping_div(_d) } })]) as u64);
                v4 = ((v3 as i64) as i32);
                v8 = sub_18308d0(&[1_i64]);
                v9 = ((if ((v2 as i64) >= 946080001_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v2 as i64) == 946080000_i64) { 10 } else { 11 };
            }
            10 => {
                v9 = ((if ((v4 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 11;
            }
            11 => {
                v10 = 946080000_i64;
                _pc = if (!((v9 as i64) != 0_i64)) { 12 } else { 13 };
            }
            12 => {
                v10 = (v2 as i64);
                _pc = 13;
            }
            13 => {
                v11 = ((if (v10).overflowing_add(v8).1 { 1_i64 } else { 0_i64 }) != 0_i64);
                v12 = (v10.wrapping_add(v8));
                v10 = (((((v10 as i64) >> 8) << 8) | ((((v11 as i64) ^ (if (v10 < 0_i64) { 1_i64 } else { 0_i64 })) as u8) as i64)));
                _pc = if (v10 == 0_i64) { 14 } else { 44 };
            }
            14 => {
                v10 = 0_i64;
                _pc = if ((v9 as i64) != 0_i64) { 15 } else { 16 };
            }
            15 => {
                v4 = (0_i64 as i32);
                _pc = 16;
            }
            16 => {
                v13 = (((v5 as i64).wrapping_add((v4 as i64))) as u32);
                _pc = if ((v13 as i64) < 1000000000_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 21;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v11 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (!((v11 as i64) != 0_i64)) { 20 } else { 43 };
            }
            20 => {
                v13 = ((v13 as i64).wrapping_sub(1000000000_i64) as u32);
                _pc = 21;
            }
            21 => {
                v14 = sub_19c3080(&[0_i64]);
                v18 = (v15.wrapping_add(720_i64));
                _pc = if ((v14 & 1_i64) != 0_i64) { 22 } else { 23 };
            }
            22 => {
                v18 = (v15.wrapping_add(968_i64));
                _pc = 23;
            }
            23 => {
                _pc = if (v18 == -1_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_172730(&[0_i64, 115_i64, 0_i64, v18, v16, v17]);
                _pc = 25;
            }
            25 => {
                let _ = ((a1.wrapping_add(8_i64)), v14);
                let _ = ((a1.wrapping_add(16_i64)), v15);
                let _ = ((a1.wrapping_add(24_i64)), 0_i64);
                let _ = ((a1.wrapping_add(96_i64)), v12);
                let _ = ((a1.wrapping_add(104_i64)), (v13 as i64));
                _pc = 26;
            }
            26 => {
                _pc = if (sub_19d1480(&[(a1.wrapping_add(8_i64))]) == 0_i64) { 27 } else { 40 };
            }
            27 => {
                let _ = sub_19d3120(&[(a1.wrapping_add(8_i64))]);
                _pc = if ((a1.wrapping_add(8_i64)) != 0_i64) { 28 } else { 31 };
            }
            28 => {
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(16_i64))]) == 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_19bfb10(&[(a1.wrapping_add(16_i64))]);
                _pc = 30;
            }
            30 => {
                _pc = 34;
            }
            31 => {
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(16_i64))]) == 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = sub_19bf9c0(&[(a1.wrapping_add(16_i64))]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                v20 = (1_i64 as i8);
                _pc = if ((a1.wrapping_add(24_i64)) != 0_i64) { 35 } else { 38 };
            }
            35 => {
                v21 = (a1.wrapping_add(64_i64));
                _pc = if (v21 != 0_i64) { 36 } else { 37 };
            }
            36 => {
                let _ = (a1.wrapping_add(72_i64));
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 7;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                result = (1_i64 as i8);
                v20 = (3_i64 as i8);
                _pc = 41;
            }
            41 => {
                let _ = ((a1.wrapping_add(112_i64)), (v20 as i64));
                return ((result as i64) as i8);
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, v10, v6, v7]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}
