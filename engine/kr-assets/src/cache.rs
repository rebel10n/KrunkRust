// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/cache.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x5ea650 | size=296B | source=crates/kr-assets/src/cache.rs:58
// attributed_module=kr_assets::cache | attr_crate=kr-assets | attr_source=crates/kr-assets/src/cache.rs:58 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5ea650(mut a1: i64, mut a2: i64) -> i8 {
    let mut p_ptr: i64 = 0_i64;
    let mut ptr: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (((a2.wrapping_add(16_i64)) & 1_i64) != 0_i64) {
        let _ = sub_1728f0(&[0_i64]);
    }
    v4 = a2;
    v5 = ((a2.wrapping_add(8_i64)) as u64);
    p_ptr = (((((p_ptr as i64) >> 8) << 8) | (((sub_906540(&[0_i64, 7_i64, a2]) ^ 1_i64) as u8) as i64)));
    v7 = -1_i64;
    if ((p_ptr | (if ((v5 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) == 0_i64) {
        p_ptr = (((((p_ptr as i64) >> 32) << 32) | ((bcmp(&[0_i64, v4, 7_i64]) as u32) as i64)));
        if ((p_ptr == 0_i64) || (((v5 as i64) != 7_i64) && ({ let _ = ({ let _ = ((p_ptr as u8) as i64); 104_i64 }); (v4 == 3400000511170344040_i64) }))) {
            p_ptr = (((((p_ptr as i64) >> 8) << 8) | ((sub_906a10(&[v11, v4, (v5 as i64)]) as u8) as i64)));
            v8 = v11;
            if (v11 != -1_i64) {
                v9 = (ptr as i64);
                let _ = sub_1847e60(&[v11, (ptr as i64), ((ptr as i64).wrapping_add(1_i64))]);
                if (v8 != 0_i64) {
                    let _ = free(&[v9]);
                }
                v7 = v11;
                if (v11 == -1_i64) {
                    p_ptr = (((((p_ptr as i64) >> 8) << 8) | (((ptr as i64) as u8) as i64)));
                    if (((((ptr as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((ptr as i64) & 3_i64) != 0_i64)) {
                        p_ptr = (((((p_ptr as i64) >> 8) << 8) | ((((ptr as i64).wrapping_sub(1_i64)) as u8) as i64)));
                    }
                } else {
                    p_ptr = (ptr as i64);
                    v13 = ((ptr as i64) as i128);
                }
            }
        }
    }
    let _ = (a1, v7);
    let _ = ((a1.wrapping_add(8_i64)), (v13 as i64));
    let _ = ((a2.wrapping_add(16_i64)), 1_i64);
    return (p_ptr as i8);
    0_i8
}

// evidence=ida-playable | addr=0x12e71c0 | size=635B | source=crates/kr-assets/src/cache.rs:66
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_12e71c0(mut a1: i64) {
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v26: i16 = 0_i16;
    let mut v27: bool = false;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: bool = false;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: bool = false;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let getpid = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1815f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18163b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1836750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __pid_t v22;
                _pc = if (((a1.wrapping_add(32_i64)) & 1_i64) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                v2 = a1;
                v3 = ((a1.wrapping_add(8_i64)) as u64);
                v4 = (a1.wrapping_add(16_i64));
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                v5 = ((a1.wrapping_add(24_i64)) as u64);
                _pc = if (((sub_906540(&[0_i64, 0_i64, 0_i64]) ^ 1_i64) | (if ((v3 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 3 } else { 50 };
            }
            3 => {
                _pc = if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 4 } else { 11 };
            }
            4 => {
                _pc = if ((v3 as i64) == 7_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 51;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v6 = ((if (v2 == 3400000511170344040_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v5 as i64) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 51;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 15;
            }
            11 => {
                v6 = (1_i64 != 0_i64);
                _pc = if ((v5 as i64) == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 51;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (!((v6 as i64) != 0_i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 51;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_906a10(&[0_i64, 0_i64, 0_i64]);
                _pc = if (v23 == -1_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 51;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v28 = v23;
                v7 = ptr;
                v8 = ((n as i64) as u64);
                v9 = ((if (((n as i64) != 0_i64) && (ptr == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v23 = ptr;
                ptr = (n as i64);
                n = ((((((n as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u64);
                v27 = ((v9 as i64) != 0_i64);
                v26 = (513_i64 as i16);
                let _ = sub_1815f90(&[0_i64, 0_i64]);
                v21 = v7;
                _pc = if (((((v29.wrapping_add(0_i64)) as u8) as i64).wrapping_sub(7_i64)) < 248_i64) { 22 } else { 27 };
            }
            22 => {
                v10 = sub_18163b0(&[0_i64]);
                _pc = if (v10 != 0_i64) { 23 } else { 26 };
            }
            23 => {
                v23 = (((((v23 as i64) >> 32) << 32) | ((511_i64 as u32) as i64)));
                let _ = (((((v23 as u64) >> 32) as u8) as i64), 1_i64);
                v12 = sub_1836750(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v12 != 0_i64) && ((((v12 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((v12 & 3_i64) != 0_i64))) { 24 } else { 25 };
            }
            24 => {
                let _ = (0_i64.wrapping_sub(1_i64));
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (0_i64, getpid(&[]));
                let _ = ((v29.wrapping_add(0_i64)), 0_i64);
                let _ = ((v29.wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
                v13 = v23;
                v14 = ptr;
                let _ = sub_18354c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (v13 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[0_i64]);
                _pc = 29;
            }
            29 => {
                v15 = ptr;
                v16 = ((n as i64) as u64);
                v17 = sub_1848220(&[0_i64, (n as i64), 0_i64, 0_i64]);
                _pc = if (v17 != 0_i64) { 30 } else { 39 };
            }
            30 => {
                v18 = (v17 & 3_i64);
                v19 = v21;
                _pc = if ((v18.wrapping_sub(2_i64)) < 2_i64) { 31 } else { 38 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (v23 != 0_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = free(&[0_i64]);
                _pc = 34;
            }
            34 => {
                _pc = if (v28 != 0_i64) { 35 } else { 36 };
            }
            35 => {
                let _ = free(&[0_i64]);
                _pc = 36;
            }
            36 => {
                _pc = 51;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 46;
            }
            39 => {
                v20 = ((v16 as i64) as u64);
                v19 = v21;
                v17 = sub_1842a70(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (v17 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 32;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v18 = (v17 & 3_i64);
                _pc = if ((v18.wrapping_sub(2_i64)) < 2_i64) { 43 } else { 45 };
            }
            43 => {
                _pc = 32;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = if (v18 != 0_i64) { 47 } else { 48 };
            }
            47 => {
                let _ = (0_i64.wrapping_sub(1_i64));
                _pc = 48;
            }
            48 => {
                _pc = 32;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = ((a1.wrapping_add(32_i64)), 1_i64);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x5ec070 | size=635B | source=crates/kr-assets/src/cache.rs:66
// attributed_module=kr_assets::cache | attr_crate=kr-assets | attr_source=crates/kr-assets/src/cache.rs:66 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5ec070(mut a1: i64) {
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v26: i16 = 0_i16;
    let mut v27: bool = false;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: bool = false;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: bool = false;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let getpid = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1815f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18163b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1836750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __pid_t v22;
                _pc = if (((a1.wrapping_add(32_i64)) & 1_i64) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                v2 = a1;
                v3 = ((a1.wrapping_add(8_i64)) as u64);
                v4 = (a1.wrapping_add(16_i64));
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                v5 = ((a1.wrapping_add(24_i64)) as u64);
                _pc = if (((sub_906540(&[0_i64, 7_i64, a1]) ^ 1_i64) | (if ((v3 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 3 } else { 50 };
            }
            3 => {
                _pc = if (bcmp(&[0_i64, v2, 7_i64]) != 0_i64) { 4 } else { 11 };
            }
            4 => {
                _pc = if ((v3 as i64) == 7_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 51;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v6 = ((if (v2 == 3400000511170344040_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v5 as i64) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 51;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 15;
            }
            11 => {
                v6 = (1_i64 != 0_i64);
                _pc = if ((v5 as i64) == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 51;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (!((v6 as i64) != 0_i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 51;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_906a10(&[v23, v2, (v3 as i64)]);
                _pc = if (v23 == -1_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 51;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v28 = v23;
                v7 = ptr;
                v8 = ((n as i64) as u64);
                v9 = ((if (((n as i64) != 0_i64) && (ptr == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v23 = ptr;
                ptr = (n as i64);
                n = ((((((n as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u64);
                v27 = ((v9 as i64) != 0_i64);
                v26 = (513_i64 as i16);
                let _ = sub_1815f90(&[v29, v23]);
                v21 = v7;
                _pc = if (((((v29.wrapping_add(0_i64)) as u8) as i64).wrapping_sub(7_i64)) < 248_i64) { 22 } else { 27 };
            }
            22 => {
                v10 = sub_18163b0(&[v23]);
                _pc = if (v10 != 0_i64) { 23 } else { 26 };
            }
            23 => {
                v23 = (((((v23 as i64) >> 32) << 32) | ((511_i64 as u32) as i64)));
                let _ = (((((v23 as u64) >> 32) as u8) as i64), 1_i64);
                v12 = sub_1836750(&[v23, v10, v11]);
                _pc = if ((v12 != 0_i64) && ((((v12 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((v12 & 3_i64) != 0_i64))) { 24 } else { 25 };
            }
            24 => {
                let _ = (v12.wrapping_sub(1_i64));
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (0_i64, getpid(&[]));
                let _ = ((v29.wrapping_add(0_i64)), 0_i64);
                let _ = ((v29.wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[v23, 0_i64, v29]);
                v13 = v23;
                v14 = ptr;
                let _ = sub_18354c0(&[v23, v21, (v8 as i64), ptr, (n as i64)]);
                _pc = if (v13 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[v14]);
                _pc = 29;
            }
            29 => {
                v15 = ptr;
                v16 = ((n as i64) as u64);
                v17 = sub_1848220(&[ptr, (n as i64), v4, (v5 as i64)]);
                _pc = if (v17 != 0_i64) { 30 } else { 39 };
            }
            30 => {
                v18 = (v17 & 3_i64);
                v19 = v21;
                _pc = if ((v18.wrapping_sub(2_i64)) < 2_i64) { 31 } else { 38 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (v23 != 0_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = free(&[v15]);
                _pc = 34;
            }
            34 => {
                _pc = if (v28 != 0_i64) { 35 } else { 36 };
            }
            35 => {
                let _ = free(&[v19]);
                _pc = 36;
            }
            36 => {
                _pc = 51;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 46;
            }
            39 => {
                v20 = ((v16 as i64) as u64);
                v19 = v21;
                v17 = sub_1842a70(&[v15, (v20 as i64), v21, (v8 as i64)]);
                _pc = if (v17 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 32;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v18 = (v17 & 3_i64);
                _pc = if ((v18.wrapping_sub(2_i64)) < 2_i64) { 43 } else { 45 };
            }
            43 => {
                _pc = 32;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = if (v18 != 0_i64) { 47 } else { 48 };
            }
            47 => {
                let _ = (v17.wrapping_sub(1_i64));
                _pc = 48;
            }
            48 => {
                _pc = 32;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = ((a1.wrapping_add(32_i64)), 1_i64);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x90ae80 | size=638B | source=crates/kr-assets/src/cache.rs:66
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_90ae80(mut a1: i64) {
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: bool = false;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v27: i16 = 0_i16;
    let mut v28: bool = false;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i8 = 0_i8;
    let mut v7: i32 = 0_i32;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let getpid = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1815f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18163b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1836750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __pid_t v23;
                _pc = if (((a1.wrapping_add(32_i64)) & 1_i64) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                v2 = a1;
                v3 = ((a1.wrapping_add(8_i64)) as u64);
                v4 = (a1.wrapping_add(16_i64));
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                v5 = ((a1.wrapping_add(24_i64)) as u64);
                v6 = (sub_906540(&[0_i64, 7_i64, a1]) as i8);
                _pc = if (((v3 as i64) >= 7_i64) && ((v6 as i64) != 0_i64)) { 3 } else { 50 };
            }
            3 => {
                _pc = if (bcmp(&[0_i64, v2, 7_i64]) != 0_i64) { 4 } else { 14 };
            }
            4 => {
                _pc = if ((v3 as i64) == 7_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 51;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v7 = (0_i64 as i32);
                _pc = if ((v5 as i64) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 51;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v7 = ((((((v7 as i64) >> 8) << 8) | (((if (v2 != 3400000511170344040_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
                _pc = if ((v7 as i64) != 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 51;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 18;
            }
            14 => {
                _pc = if ((v5 as i64) == 0_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 51;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_906a10(&[v24, v2, (v3 as i64)]);
                _pc = if (v24 == -1_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 51;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v29 = v24;
                v8 = ptr;
                v9 = ((n as i64) as u64);
                v10 = ((if (((n as i64) != 0_i64) && (ptr == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v24 = ptr;
                ptr = (n as i64);
                n = ((((((n as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u64);
                v28 = ((v10 as i64) != 0_i64);
                v27 = (513_i64 as i16);
                let _ = sub_1815f90(&[v30, v24]);
                v22 = v8;
                _pc = if (((((v30.wrapping_add(0_i64)) as u8) as i64).wrapping_sub(7_i64)) < 248_i64) { 22 } else { 27 };
            }
            22 => {
                v11 = sub_18163b0(&[v24]);
                _pc = if (v11 != 0_i64) { 23 } else { 26 };
            }
            23 => {
                v24 = (((((v24 as i64) >> 32) << 32) | ((511_i64 as u32) as i64)));
                let _ = (((((v24 as u64) >> 32) as u8) as i64), 1_i64);
                v13 = sub_1836750(&[v24, v11, v12]);
                _pc = if ((v13 != 0_i64) && ((((v13 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((v13 & 3_i64) != 0_i64))) { 24 } else { 25 };
            }
            24 => {
                let _ = (v13.wrapping_sub(1_i64));
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (0_i64, getpid(&[]));
                let _ = ((v30.wrapping_add(0_i64)), 0_i64);
                let _ = ((v30.wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[v24, 0_i64, v30]);
                v14 = v24;
                v15 = ptr;
                let _ = sub_18354c0(&[v24, v22, (v9 as i64), ptr, (n as i64)]);
                _pc = if (v14 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[v15]);
                _pc = 29;
            }
            29 => {
                v16 = ptr;
                v17 = ((n as i64) as u64);
                v18 = sub_1848220(&[ptr, (n as i64), v4, (v5 as i64)]);
                _pc = if (v18 != 0_i64) { 30 } else { 39 };
            }
            30 => {
                v19 = (v18 & 3_i64);
                v20 = v22;
                _pc = if ((v19.wrapping_sub(2_i64)) < 2_i64) { 31 } else { 38 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (v24 != 0_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = free(&[v16]);
                _pc = 34;
            }
            34 => {
                _pc = if (v29 != 0_i64) { 35 } else { 36 };
            }
            35 => {
                let _ = free(&[v20]);
                _pc = 36;
            }
            36 => {
                _pc = 51;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 46;
            }
            39 => {
                v21 = ((v17 as i64) as u64);
                v20 = v22;
                v18 = sub_1842a70(&[v16, (v21 as i64), v22, (v9 as i64)]);
                _pc = if (v18 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 32;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v19 = (v18 & 3_i64);
                _pc = if ((v19.wrapping_sub(2_i64)) < 2_i64) { 43 } else { 45 };
            }
            43 => {
                _pc = 32;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = if (v19 != 0_i64) { 47 } else { 48 };
            }
            47 => {
                let _ = (v18.wrapping_sub(1_i64));
                _pc = 48;
            }
            48 => {
                _pc = 32;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = ((a1.wrapping_add(32_i64)), 1_i64);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x98eb40 | source=crates/kr-assets/src/cache.rs:80 | blocks=107 | chunks=3
#[allow(dead_code)]
struct Locals98EB40 {
    a1: i64,
    dest: i64,
    n: u64,
    ptr: i64,
    s1: i64,
    s2: i64,
    src: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: u64,
    v19: u64,
    v2: i64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: i32,
    v38: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i8,
    v46: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: i64,
}

// split-helper 1/3 | addr=0x98eb40 | source=crates/kr-assets/src/cache.rs:80 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98eb40_part0(l: &mut Locals98EB40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18427d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842fb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9108c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_910ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v1 = l.a1;
            return Some(if (l.a1 != 0_i64) { 1 } else { 7 });
        }
        1 => {
            return Some(if (l.a1 != 3_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(35);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if (((l.a1.wrapping_add(1_i64)) & 1_i64) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(6);
        }
        6 => {
            return Some(8);
        }
        7 => {
            let _ = ((l.a1.wrapping_add(1_i64)), 0_i64);
            return Some(8);
        }
        8 => {
            let _ = sub_9108c0(&[0_i64]);
            l.v2 = l.dest;
            return Some(if (l.dest == -1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(106);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v3 = l.s1;
            l.v4 = l.v46;
            let _ = sub_910ab0(&[0_i64]);
            let _ = sub_1842fb0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.s1 == 2_i64) { 12 } else { 21 });
        }
        12 => {
            return Some(if ((((l.dest & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.dest & 3_i64) != 0_i64)) { 13 } else { 14 });
        }
        13 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(14);
        }
        14 => {
            return Some(if (l.v31 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[l.ptr]);
            return Some(16);
        }
        16 => {
            return Some(if (l.v2 != 0_i64) { 17 } else { 19 });
        }
        17 => {
            l.v5 = l.v3;
            return Some(104);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(106);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v27 = l.v2;
            l.v28 = l.v3;
            l.v29 = l.v1;
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v41.wrapping_add(6_i64)), 0_i64);
            l.v42 = l.dest;
            l.v43 = (l.s1 as i8);
            l.s2 = l.ptr;
            l.n = ((l.v33 as i64) as u64);
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 95 });
        }
        23 => {
            let _ = sub_18427d0(&[0_i64, 0_i64]);
            return Some(if ((l.v37 as i64) != 1_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(95);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v6 = l.v38;
            l.v7 = l.src;
            return Some(if (l.v38 == 0_i64) { 27 } else { 31 });
        }
        27 => {
            return Some(if ((((l.src & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.src & 3_i64) != 0_i64)) { 28 } else { 29 });
        }
        28 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(29);
        }
        29 => {
            return Some(91);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v30 = l.v40;
            l.v8 = ((l.v40.wrapping_sub(1_i64)) as u64);
            return Some(if (l.v40 == 1_i64) { 32 } else { 33 });
        }
        32 => {
            l.v10 = (0_i64.wrapping_add(1_i64));
            return Some(37);
        }
        33 => {
            l.v9 = malloc(&[(0_i64.wrapping_sub(1_i64))]);
            return Some(if (l.v9 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(35);
        }
        35 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(36);
        }
        36 => {
            l.v10 = l.v9;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(37);
        }
        37 => {
            let _ = sub_30b8b0(&[0_i64, 0_i64, 0_i64]);
            l.v11 = l.s1;
            return Some(if ((l.v46 == (l.n as i64)) && (bcmp(&[l.s1, l.s2, (l.n as i64)]) == 0_i64)) { 38 } else { 44 });
        }
        38 => {
            return Some(if (l.dest > 0_i64) { 39 } else { 40 });
        }
        39 => {
            let _ = free(&[0_i64]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x98eb40 | source=crates/kr-assets/src/cache.rs:80 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98eb40_part1(l: &mut Locals98EB40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v8 as i64) != 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = free(&[0_i64]);
            return Some(42);
        }
        42 => {
            return Some(86);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if (l.dest > 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = free(&[0_i64]);
            return Some(46);
        }
        46 => {
            return Some(if ((l.v8 as i64) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = free(&[0_i64]);
            return Some(48);
        }
        48 => {
            let _ = sub_1835770(&[0_i64, (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
            l.v12 = l.v35;
            l.v13 = ((l.v36 as i64) as u64);
            return Some(if ((l.v36 as i64) > 383_i64) { 49 } else { 51 });
        }
        49 => {
            l.v22 = sub_225050(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(77);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = memcpy(&[l.dest, 0_i64, 0_i64]);
            let _ = ((l.dest.wrapping_add((l.v13 as i64))), 0_i64);
            l.v17 = (((l.v13 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v13 as i64) > 14_i64) { 52 } else { 68 });
        }
        52 => {
            l.v18 = (((l.v13 as i64).wrapping_sub(15_i64)) as u64);
            l.v19 = (0_i64 as u64);
            l.v16 = (-9187201950435737472_i64 as u64);
            return Some(53);
        }
        53 => {
            l.v14 = (((l.s1.wrapping_add((l.v19 as i64))) | (72340172838076672_i64.wrapping_sub((l.s1.wrapping_add((l.v19 as i64)))))) as u64);
            l.v15 = (((l.v14 as i64) & (((l.dest.wrapping_add((l.v19 as i64))) | (72340172838076672_i64.wrapping_sub((l.dest.wrapping_add((l.v19 as i64)))))) & -9187201950435737472_i64)) as u64);
            return Some(if ((l.v15 as i64) != -9187201950435737472_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(57);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v19 = ((l.v19 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v19 as i64) <= (l.v18 as i64)) { 53 } else { 57 });
        }
        57 => {
            l.v20 = 0_i64;
            l.v21 = (((l.v17 as i64).wrapping_sub((l.v19 as i64))) as u64);
            return Some(if ((l.v21 as i64) == 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(79);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v14 = ((l.dest.wrapping_add((l.v19 as i64))) as u64);
            l.v18 = (0_i64 as u64);
            return Some(61);
        }
        61 => {
            return Some(if (((l.v14 as i64).wrapping_add((l.v18 as i64))) != 0_i64) { 62 } else { 67 });
        }
        62 => {
            return Some(if ((l.v21 as i64) == 0_i64) { 63 } else { 66 });
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v20 = 0_i64;
            return Some(79);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(61);
        }
        67 => {
            l.v18 = ((l.v18 as i64).wrapping_add((l.v19 as i64)) as u64);
            return Some(75);
        }
        68 => {
            l.v18 = (0_i64 as u64);
            return Some(69);
        }
        69 => {
            return Some(if ((l.dest.wrapping_add((l.v18 as i64))) != 0_i64) { 70 } else { 74 });
        }
        70 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(64);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(69);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v20 = 0_i64;
            return Some(if ((l.v18 as i64) == (l.v13 as i64)) { 76 } else { 78 });
        }
        76 => {
            l.v22 = sub_1842220(&[0_i64]);
            return Some(77);
        }
        77 => {
            l.v20 = l.v22;
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if (l.v34 != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x98eb40 | source=crates/kr-assets/src/cache.rs:80 | blocks=80..107
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98eb40_part2(l: &mut Locals98EB40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1840960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f5f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[0_i64]);
            return Some(81);
        }
        81 => {
            return Some(if (l.v20 != 0_i64) { 82 } else { 85 });
        }
        82 => {
            l.v23 = ((l.v20 & 3_i64).wrapping_sub(2_i64));
            return Some(if ((l.v23 >= 2_i64) && ((l.v20 & 3_i64) != 0_i64)) { 83 } else { 84 });
        }
        83 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(-1_i64)).wrapping_add(7_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) });
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if (_InterlockedDecrement64(&[l.v6]) == 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_1840960(&[0_i64]);
            return Some(88);
        }
        88 => {
            let _ = (l.v7, 0_i64);
            return Some(if (l.v30 != 0_i64) { 89 } else { 90 });
        }
        89 => {
            let _ = free(&[0_i64]);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(if ((l.v43 as i64) == 2_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(100);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(22);
        }
        95 => {
            return Some(if ((l.v43 as i64) != 2_i64) { 96 } else { 99 });
        }
        96 => {
            l.v24 = l.v42;
            return Some(if (_InterlockedDecrement64(&[l.v42]) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_1840960(&[0_i64]);
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v43 = (2_i64 as i8);
            return Some(100);
        }
        100 => {
            let _ = sub_3f5f00(&[0_i64]);
            return Some(if (l.v31 != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = free(&[0_i64]);
            return Some(102);
        }
        102 => {
            l.v1 = l.v29;
            l.v5 = l.v28;
            return Some(if (l.v27 != 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = free(&[0_i64]);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = (l.v1, 257_i64);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x98eb40 | size=1295B | source=crates/kr-assets/src/cache.rs:80
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_98eb40(mut a1: i64) {
    let mut l = Locals98EB40 {
        a1,
        dest: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        s1: 0_i64,
        s2: 0_i64,
        src: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i32,
        v38: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i8,
        v46: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_98eb40_part0(&mut l, _pc),
            1 => sub_98eb40_part1(&mut l, _pc),
            2 => sub_98eb40_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x90ab20 | size=87B | source=crates/kr-assets/src/cache.rs:292
// attributed_module=kr_assets::cache | attr_crate=kr-assets | attr_source=crates/kr-assets/src/cache.rs:292 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_90ab20(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ((v5.wrapping_add(0_i64)), a1);
    let _ = ((v5.wrapping_add(1_i64)), a2);
    result = 0_i64;
    if (0_i64 != 0_i64) {
        v3 = v5;
        v4 = v3;
        return sub_225270(&[0_i64, 0_i64, v4, 0_i64, 0_i64]);
    }
    return result;
    0_i64
}

// split-locals | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=172 | chunks=5
#[allow(dead_code)]
struct Locals12E6170 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    result: i8,
    v10: i64,
    v100: f64,
    v101: f64,
    v102: i64,
    v103: i64,
    v104: i128,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v113: u128,
    v114: i64,
    v115: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: f64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v26: i64,
    v27: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v38: u128,
    v39: i64,
    v4: i32,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: f64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: f64,
    v52: i64,
    v53: i64,
    v54: i8,
    v55: f64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i128,
    v84: f64,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: f64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: u128,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/5 | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e6170_part0(l: &mut Locals12E6170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_907360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v4 = ((l.a2.wrapping_add(1610_i64)) as i32);
            l.v102 = l.a1;
            return Some(if ((l.v4 as i64) == 0_i64) { 1 } else { 48 });
        }
        1 => {
            l.v6 = l.a3;
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            l.v7 = (l.a2.wrapping_add(180_i64));
            l.v8 = (l.a2.wrapping_add(181_i64));
            let _ = (l.a2, l.v7);
            let _ = ((l.a2.wrapping_add(1_i64)), l.v8);
            let _ = sub_906a10(&[0_i64, 0_i64, 0_i64]);
            l.v11 = l.v111;
            return Some(if (l.v111 == -1_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = ((l.a2.wrapping_add(182_i64)), -1_i64);
            l.v13 = (l.a2.wrapping_add(185_i64));
            return Some(43);
        }
        3 => {
            l.v12 = l.ptr;
            let _ = sub_18354c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v11 != 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = free(&[0_i64]);
            return Some(5);
        }
        5 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.a2.wrapping_add(184_i64)), (l.v96 as i64));
            let _ = ((l.a2.wrapping_add(91_i64)), l.v95);
            l.v13 = (l.a2.wrapping_add(185_i64));
            return Some(if ((l.a2.wrapping_add(182_i64)) != -1_i64) { 6 } else { 42 });
        }
        6 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = sub_907360(&[(0_i64.wrapping_add(1480_i64)), ({ let _ = (0_i64, [(l.a2.wrapping_add(183_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(184_i64))]); 0_i64 }), 0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(1_i64))]); 0_i64 })]);
            let _ = ((l.a2.wrapping_add(804_i64)), 257_i64);
            l.v16 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((l.a2.wrapping_add(185_i64)) == -1_i64) { 7 } else { 11 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((l.a2.wrapping_add(198_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(199_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(200_i64)), 0_i64);
            l.v17 = 8_i64;
            l.v18 = 0_i64;
            l.a3 = l.v6;
            l.v5 = l.v102;
            return Some(9);
        }
        9 => {
            l.v36 = (l.a2 as i128);
            let _ = ((l.a2.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(7_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(4_i64)), (l.v36 as i64));
            let _ = ((l.a2.wrapping_add(10_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(11_i64)), l.v18);
            let _ = ((l.a2.wrapping_add(120_i64)), 0_i64);
            return Some(51);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.a2.wrapping_add(194_i64)) > (l.v16 as i64)) { 13 } else { 27 });
        }
        13 => {
            let _ = sub_908990(&[0_i64, 0_i64]);
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            l.v19 = (l.a2.wrapping_add(185_i64));
            return Some(if (l.v19 == -1_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(24);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v20 = (l.a2.wrapping_add(188_i64));
            l.v21 = (l.a2.wrapping_add(189_i64));
            l.v22 = (l.a2.wrapping_add(191_i64));
            l.v23 = (l.a2.wrapping_add(192_i64));
            l.v24 = (l.a2.wrapping_add(195_i64));
            l.v75 = (l.a2.wrapping_add(196_i64));
            let _ = (0_i64, (l.a2.wrapping_add(197_i64)));
            return Some(if (l.v19 != 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v80 = (l.a2.wrapping_add(195_i64));
            l.v26 = (l.a2.wrapping_add(192_i64));
            l.v27 = (l.a2.wrapping_add(189_i64));
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(186_i64))]); 0_i64 })]);
            l.v21 = l.v27;
            l.v23 = l.v26;
            l.v24 = l.v80;
            return Some(18);
        }
        18 => {
            return Some(if (l.v20 > 0_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = free(&[0_i64]);
            return Some(20);
        }
        20 => {
            let _ = (0_i64, 0_i64);
            return Some(if (l.v22 > 0_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = free(&[0_i64]);
            return Some(22);
        }
        22 => {
            l.v29 = l.v75;
            return Some(if (l.v24 == -1_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v29 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v24 = 0_i64;
            return Some(25);
        }
        25 => {
            l.v30 = (l.v123.wrapping_add(0_i64));
            l.v104 = ((l.v123.wrapping_add(1_i64)) as i128);
            return Some(105);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = ((l.a2.wrapping_add(198_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(199_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(200_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(188_i64)) == -1_i64) { 28 } else { 29 });
        }
        28 => {
            l.a3 = l.v6;
            l.v31 = 0_i64;
            l.v18 = 0_i64;
            return Some(30);
        }
        29 => {
            l.v83 = ((l.a2.wrapping_add(1512_i64)) as i128);
            let _ = sub_1dc630(&[(0_i64.wrapping_add(99_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.a3 = l.v6;
            l.v69 = (l.a2.wrapping_add(199_i64));
            l.v70 = (l.a2.wrapping_add(200_i64));
            l.v71 = (32_i64.wrapping_mul(l.v70));
            let _ = ((l.v69.wrapping_add(l.v71)), 0_i64);
            let _ = ((l.v69.wrapping_add((l.v71.wrapping_add(8_i64)))), 13_i64);
            let _ = ((l.v69.wrapping_add((l.v71.wrapping_add(16_i64)))), (l.v83 as i64));
            l.v18 = (l.v70.wrapping_add(1_i64));
            l.v31 = (l.a2.wrapping_add(198_i64));
            return Some(30);
        }
        30 => {
            let _ = ((l.a2.wrapping_add(200_i64)), l.v18);
            l.v32 = (l.a2.wrapping_add(191_i64));
            l.v33 = (l.a2.wrapping_add(192_i64));
            l.v34 = (l.a2.wrapping_add(193_i64));
            return Some(if ((l.v31.wrapping_sub(l.v18)) < (if (l.v32 != -1_i64) { 1_i64 } else { 0_i64 })) { 31 } else { 35 });
        }
        31 => {
            let _ = sub_1dc630(&[(0_i64.wrapping_add(99_i64)), 0_i64, (if (0_i64 != -1_i64) { 1_i64 } else { 0_i64 }), 0_i64, 0_i64]);
            l.a3 = l.v6;
            l.v18 = (l.a2.wrapping_add(200_i64));
            l.v17 = (l.a2.wrapping_add(199_i64));
            l.v5 = l.v102;
            return Some(if (l.v32 == -1_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(37);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(40);
        }
        35 => {
            l.v17 = (l.a2.wrapping_add(199_i64));
            l.v5 = l.v102;
            return Some(if (l.v32 == -1_i64) { 36 } else { 39 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = ((l.a2.wrapping_add(200_i64)), l.v18);
            return Some(9);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e6170_part1(l: &mut Locals12E6170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e7440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18358f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f17f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v35 = (32_i64.wrapping_mul(l.v18));
            let _ = ((l.v17.wrapping_add(l.v35)), 0_i64);
            let _ = ((l.v17.wrapping_add((l.v35.wrapping_add(8_i64)))), 17_i64);
            let _ = ((l.v17.wrapping_add((l.v35.wrapping_add(16_i64)))), l.v33);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v17.wrapping_add((l.v35.wrapping_add(24_i64)))), l.v34);
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as i64;
            l.v17 = (l.a2.wrapping_add(199_i64));
            return Some(37);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (l.v13, -1_i64);
            let _ = ((l.a2.wrapping_add(804_i64)), 257_i64);
            l.v16 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((l.a2.wrapping_add(185_i64)) == -1_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(8);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(12);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.v4 as i64) != 3_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(50);
        }
        50 => {
            l.v5 = l.a1;
            return Some(51);
        }
        51 => {
            let _ = sub_12e7440(&[0_i64, (0_i64.wrapping_add(1_i64)), l.a3]);
            l.v24 = (l.v95.wrapping_add(0_i64));
            return Some(if ((l.v95.wrapping_add(0_i64)) == -2_i64) { 52 } else { 55 });
        }
        52 => {
            let _ = (l.v5, -2_i64);
            l.result = (3_i64 as i8);
            return Some(53);
        }
        53 => {
            let _ = ((l.a2.wrapping_add(1610_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v29 = (l.v95.wrapping_add(1_i64));
            l.v38 = ((l.v96 as i64) as u128);
            let _ = qmemcpy(&[l.v122, l.v97, 24_i64]);
            let _ = sub_132c610(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v24 == -1_i64) { 56 } else { 61 });
        }
        56 => {
            l.v24 = -1_i64;
            l.v30 = ((l.v38 as i64).wrapping_shr((64_i64 as u32)));
            let _ = (0_i64, (l.v38 as i64));
            return Some(if ((l.a2.wrapping_add(198_i64)) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(105);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(103);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = qmemcpy(&[l.v114, l.v122, 0_i64]);
            l.v111 = l.v24;
            l.ptr = l.v29;
            l.v113 = ((l.v38 as i64) as u128);
            l.v101 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((((l.v114.wrapping_add(2_i64)) as u16) as i64) != 304_i64) { 62 } else { 122 });
        }
        62 => {
            return Some(if (((((l.v114.wrapping_add(2_i64)) as u16) as i64).wrapping_sub(200_i64)) < 100_i64) { 63 } else { 88 });
        }
        63 => {
            l.v77 = l.v29;
            l.v52 = (l.v114.wrapping_add(0_i64));
            l.v53 = (l.v114.wrapping_add(1_i64));
            l.v54 = (sub_909b50(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]) as i8);
            l.v56 = (l.a2.wrapping_add(182_i64));
            return Some(if ((l.v56 == -1_i64) || (((l.v54 as i64) & 1_i64) == 0_i64)) { 64 } else { 69 });
        }
        64 => {
            l.v30 = ((l.v38 as i64).wrapping_add(1_i64));
            return Some(if (l.v56 != -1_i64) { 65 } else { 68 });
        }
        65 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v60 = sub_1842010(&[({ let _ = (0_i64, [(l.a2.wrapping_add(183_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(184_i64))]); 0_i64 })]);
            return Some(if ((l.v60 != 0_i64) && ((((l.v60 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v60 & 3_i64) != 0_i64))) { 66 } else { 67 });
        }
        66 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(81);
        }
        69 => {
            l.v88 = ((l.v55 as i64) as f64);
            let _ = sub_9097f0(&[0_i64, 0_i64, 0_i64]);
            l.v57 = (l.v95.wrapping_add(0_i64));
            l.v58 = (l.v95.wrapping_add(1_i64));
            return Some(if (((l.v38 as i64).wrapping_sub(67108865_i64)) >= -67108864_i64) { 70 } else { 75 });
        }
        70 => {
            l.v30 = ((l.v38 as i64).wrapping_add(1_i64));
            return Some(if (((l.v95.wrapping_add(0_i64)) != -1_i64) || ((((l.v96 as i64).wrapping_add(1_i64)) != -1_i64) || ((l.v88 as i64) > ((0.0_f64).to_bits() as i64)))) { 71 } else { 74 });
        }
        71 => {
            let _ = (l.v105, (l.v96 as i64));
            l.v90 = (l.v97.wrapping_add(1_i64));
            l.v92 = (l.v97.wrapping_add(0_i64));
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v66 = sub_18358f0(&[({ let _ = (0_i64, [(l.a2.wrapping_add(183_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(184_i64))]); 0_i64 })]);
            return Some(if (l.v66 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_90ab20(&[0_i64, 0_i64]);
            return Some(73);
        }
        73 => {
            l.v94 = (l.a2.wrapping_add(183_i64));
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v86 = ((l.a2.wrapping_add(184_i64)) as u64);
            let _ = sub_5f17f0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(1_i64))]); 0_i64 })]);
            let _ = (((l.v96 as i64).wrapping_add(1_i64)), l.v57);
            let _ = ((l.v97.wrapping_add(0_i64)), l.v58);
            let _ = ((l.v97.wrapping_add(1_i64)), l.v105);
            l.v98 = l.v92;
            l.v99 = l.v90;
            l.v100 = (((l.v101 as i64).wrapping_add(((l.v88 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))) as f64);
            let _ = sub_90a510(&[0_i64, 0_i64]);
            let _ = sub_90ab80(&[0_i64]);
            return Some(74);
        }
        74 => {
            return Some(80);
        }
        75 => {
            l.v30 = ((l.v38 as i64).wrapping_add(1_i64));
            return Some(if ((((l.v96 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64)) <= -3_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(77);
        }
        77 => {
            return Some(if ((l.v57.wrapping_sub(1_i64)) <= -3_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = free(&[0_i64]);
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e6170_part2(l: &mut Locals12E6170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v104 = (l.v122 as i128);
            return Some(if ((l.a2.wrapping_add(198_i64)) != 0_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(199_i64))]); 0_i64 })]);
            return Some(83);
        }
        83 => {
            l.v65 = (l.a2.wrapping_add(185_i64));
            l.v29 = l.v77;
            let _ = (0_i64, (l.v38 as i64));
            return Some(if (l.v65 == -1_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(107);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(112);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = ((l.v95.wrapping_add(0_i64)), (l.v114.wrapping_add(2_i64)));
            let _ = ((l.v95.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v96 as i64), l.a2);
            let _ = (((l.v96 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v59 = l.v115;
            let _ = (0_i64, 0_i64);
            l.v82 = l.v117;
            l.v87 = -1_i64;
            l.v24 = l.v111;
            return Some(89);
        }
        89 => {
            l.v78 = l.v59;
            return Some(if (l.v24 != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[l.ptr]);
            return Some(91);
        }
        91 => {
            l.v62 = (l.v114.wrapping_add(0_i64));
            l.v63 = (l.v114.wrapping_add(1_i64));
            return Some(if ((l.v114.wrapping_add(1_i64)) != 0_i64) { 92 } else { 99 });
        }
        92 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v64 = ((l.v114.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(93);
        }
        93 => {
            return Some(if ((l.v64.wrapping_sub(4_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v64.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(95);
        }
        95 => {
            return Some(if ((l.v64.wrapping_sub(1_i64)) != 0_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = free(&[0_i64]);
            return Some(97);
        }
        97 => {
            l.v64 = (l.v64 as i64).wrapping_add(6_i64);
            l.v63 = (l.v63 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v63 != 0_i64) { 93 } else { 98 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (((l.v113 as i64).wrapping_add(1_i64)) != 0_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = free(&[0_i64]);
            return Some(101);
        }
        101 => {
            l.v29 = l.v78;
            let _ = (0_i64, 0_i64);
            l.v24 = l.v87;
            l.v30 = l.v82;
            return Some(if ((l.a2.wrapping_add(198_i64)) != 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(199_i64))]); 0_i64 })]);
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (((l.a2.wrapping_add(1608_i64)) == 0_i64) || ((({ l.v65 = (l.a2.wrapping_add(185_i64)); (l.v65 as i64) }) == -1_i64) || ((l.a2.wrapping_add(1609_i64)) != 1_i64))) { 106 } else { 111 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(182_i64)) > 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(183_i64))]); 0_i64 })]);
            return Some(109);
        }
        109 => {
            l.v68 = l.v102;
            let _ = (l.v102, l.v24);
            let _ = ((l.v68.wrapping_add(1_i64)), l.v29);
            let _ = ((l.v68.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v68.wrapping_add(3_i64)), l.v30);
            let _ = ((l.v68.wrapping_add(2_i64)), (l.v104 as i64));
            l.result = (1_i64 as i8);
            return Some(53);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (l.v65 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(186_i64))]); 0_i64 })]);
            return Some(114);
        }
        114 => {
            return Some(if ((l.a2.wrapping_add(188_i64)) > 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(189_i64))]); 0_i64 })]);
            return Some(116);
        }
        116 => {
            return Some(if ((l.a2.wrapping_add(191_i64)) > 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(192_i64))]); 0_i64 })]);
            return Some(118);
        }
        118 => {
            return Some(if ((l.a2.wrapping_add(195_i64)) != 0_i64) { 119 } else { 120 });
        }
        119 => {
            let _ = free(&[({ let _ = (0_i64, [(l.a2.wrapping_add(196_i64))]); 0_i64 })]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e6170_part3(l: &mut Locals12E6170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(107);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v41 = (l.a2.wrapping_add(185_i64));
            return Some(if (l.v41 == -1_i64) { 123 } else { 125 });
        }
        123 => {
            l.v115 = l.a2;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v59 = (l.v95.wrapping_add(0_i64));
            let _ = (0_i64, (l.v95.wrapping_add(1_i64)));
            l.v82 = (l.v96 as i64);
            l.v87 = -1_i64;
            return Some(89);
        }
        124 => {
            return Some(125);
        }
        125 => {
            let _ = ((l.a2.wrapping_add(1609_i64)), 0_i64);
            l.v120 = (l.a2.wrapping_add(186_i64));
            l.v42 = (l.a2.wrapping_add(188_i64));
            l.v107 = (l.a2.wrapping_add(189_i64));
            l.v118 = (l.a2.wrapping_add(190_i64));
            l.v109 = (l.a2.wrapping_add(191_i64));
            l.v108 = (l.a2.wrapping_add(192_i64));
            l.v119 = (l.a2.wrapping_add(193_i64));
            l.v87 = (l.a2.wrapping_add(195_i64));
            l.v76 = (l.a2.wrapping_add(196_i64));
            let _ = (0_i64, (l.a2.wrapping_add(197_i64)));
            l.v43 = (l.v114.wrapping_add(0_i64));
            l.v44 = (l.v114.wrapping_add(1_i64));
            let _ = sub_9097f0(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v91 = (l.v95.wrapping_add(0_i64));
            l.v93 = (l.v95.wrapping_add(1_i64));
            l.v81 = ((l.v96 as i64).wrapping_add(1_i64));
            l.v110 = (l.v96 as i64);
            let _ = ((l.v105.wrapping_add(0_i64)), (l.v97.wrapping_add(0_i64)));
            l.v106 = (l.v97.wrapping_add(1_i64));
            l.v121 = sub_909b50(&[0_i64, 0_i64]);
            l.v46 = (l.a2.wrapping_add(1_i64));
            l.v84 = ((l.v45 as i64) as f64);
            return Some(if (l.v46 == 0_i64) { 126 } else { 164 });
        }
        126 => {
            l.v89 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v91 != -1_i64) { 127 } else { 158 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if (l.v42 > 0_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = free(&[0_i64]);
            l.v45 = ((l.v84 as i64) as f64);
            return Some(130);
        }
        130 => {
            l.v49 = l.v89;
            return Some(if (l.v81 != -1_i64) { 131 } else { 139 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if (l.v109 > 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = free(&[0_i64]);
            l.v45 = ((l.v84 as i64) as f64);
            l.v49 = l.v89;
            return Some(134);
        }
        134 => {
            l.v50 = l.v106;
            return Some(if ((l.v121 & 1_i64) == 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(142);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(156);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v81 = l.v109;
            let _ = ((l.v105.wrapping_add(0_i64)), l.v108);
            l.v50 = l.v119;
            return Some(if ((l.v121 & 1_i64) == 0_i64) { 141 } else { 155 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v51 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(143);
        }
        143 => {
            l.v85 = l.v41;
            let _ = ((l.v95.wrapping_add(0_i64)), l.v46);
            let _ = ((l.v95.wrapping_add(1_i64)), l.v49);
            let _ = ((l.v96 as i64), l.v46);
            let _ = (((l.v96 as i64).wrapping_add(1_i64)), l.v91);
            let _ = ((l.v97.wrapping_add(0_i64)), l.v93);
            let _ = ((l.v97.wrapping_add(1_i64)), l.v110);
            let _ = ((l.v97.wrapping_add(2_i64)), l.v81);
            l.v98 = (l.v105.wrapping_add(0_i64));
            l.v99 = l.v50;
            l.v100 = (((l.v51 as i64).wrapping_add((l.v101 as i64))) as f64);
            return Some(if ((l.a2.wrapping_add(182_i64)) != -1_i64) { 144 } else { 145 });
        }
        144 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = sub_90a510(&[({ let _ = (0_i64, [(l.a2.wrapping_add(183_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(184_i64))]); 0_i64 })]);
            return Some(145);
        }
        145 => {
            let _ = sub_908990(&[0_i64, 0_i64]);
            l.v61 = l.v103;
            return Some(if (l.v46 != 0_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = free(&[0_i64]);
            return Some(147);
        }
        147 => {
            l.v59 = l.v76;
            return Some(if (l.v91 > 0_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = free(&[0_i64]);
            return Some(149);
        }
        149 => {
            return Some(if (l.v81 > 0_i64) { 150 } else { 151 });
        }
        150 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(151);
        }
        151 => {
            l.v82 = l.v61;
            return Some(if (l.v85 != 0_i64) { 152 } else { 153 });
        }
        152 => {
            let _ = free(&[0_i64]);
            return Some(153);
        }
        153 => {
            return Some(89);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v51 = (((l.v45 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(143);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v91 = l.v42;
            l.v93 = l.v107;
            l.v110 = l.v118;
            l.v49 = l.v89;
            return Some(if (l.v81 != -1_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x12e6170 | source=crates/kr-assets/src/cache.rs:312 | blocks=160..172
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e6170_part4(l: &mut Locals12E6170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e6f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        160 => {
            return Some(132);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(140);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v47 = l.a2;
            l.v48 = malloc(&[0_i64]);
            return Some(if (l.v48 != 0_i64) { 165 } else { 170 });
        }
        165 => {
            l.v89 = l.v48;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v45 = ((l.v84 as i64) as f64);
            return Some(if (l.v91 != -1_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(128);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(159);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = (sub_12e6f00(&[0_i64, 0_i64, 0_i64]) as i8);
            return None;
        }
        171 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12e6170 | size=3459B | source=crates/kr-assets/src/cache.rs:312
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_12e6170(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals12E6170 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v100: 0.0_f64,
        v101: 0.0_f64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v113: 0_u128,
        v114: 0_i64,
        v115: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0.0_f64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v38: 0_u128,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0.0_f64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0.0_f64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i8,
        v55: 0.0_f64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i128,
        v84: 0.0_f64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0.0_f64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_u128,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12e6170_part0(&mut l, _pc),
            1 => sub_12e6170_part1(&mut l, _pc),
            2 => sub_12e6170_part2(&mut l, _pc),
            3 => sub_12e6170_part3(&mut l, _pc),
            4 => sub_12e6170_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=198 | chunks=5
#[allow(dead_code)]
struct Locals5EA780 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    result: i8,
    v10: i64,
    v100: f64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: f64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: u128,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: f64,
    v115: i64,
    v116: i64,
    v117: i64,
    v119: u128,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: f64,
    v123: i64,
    v124: u128,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: f64,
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
    v32: bool,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i64,
    v45: i64,
    v46: u128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: f64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: f64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i8,
    v73: f64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/5 | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ea780_part0(l: &mut Locals5EA780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_907360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a2.wrapping_add(1610_i64)) == 0_i64) { 1 } else { 65 });
        }
        1 => {
            l.v5 = l.a3;
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            l.v6 = (l.a2.wrapping_add(180_i64));
            l.v7 = (l.a2.wrapping_add(181_i64));
            let _ = (l.a2, l.v6);
            let _ = ((l.a2.wrapping_add(1_i64)), l.v7);
            let _ = sub_906a10(&[l.v117, l.v6, l.v7]);
            l.v13 = l.v117;
            return Some(if (l.v117 == -1_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = ((l.a2.wrapping_add(182_i64)), -1_i64);
            l.v15 = (l.a2.wrapping_add(185_i64));
            return Some(60);
        }
        3 => {
            l.v14 = l.ptr;
            let _ = sub_18354c0(&[l.v109, l.ptr, (l.v119 as i64), 0_i64, 2_i64]);
            return Some(if (l.v13 != 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = free(&[l.v14]);
            return Some(5);
        }
        5 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.a2.wrapping_add(184_i64)), (l.v110 as i64));
            let _ = ((l.a2.wrapping_add(91_i64)), l.v109);
            l.v15 = (l.a2.wrapping_add(185_i64));
            return Some(if ((l.a2.wrapping_add(182_i64)) != -1_i64) { 6 } else { 59 });
        }
        6 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = sub_907360(&[(l.a2.wrapping_add(1480_i64)), (l.a2.wrapping_add(183_i64)), (l.a2.wrapping_add(184_i64)), l.a2, (l.a2.wrapping_add(1_i64))]);
            let _ = ((l.a2.wrapping_add(804_i64)), 257_i64);
            l.v21 = (sub_b68290(&[l.v18, l.v19, l.v16, l.v17, l.v20]) as f64);
            return Some(if ((l.a2.wrapping_add(185_i64)) == -1_i64) { 7 } else { 11 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((l.a2.wrapping_add(198_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(199_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(200_i64)), 0_i64);
            l.v22 = 8_i64;
            l.v23 = 0_i64;
            l.a3 = l.v5;
            return Some(9);
        }
        9 => {
            l.v42 = (l.a2 as i128);
            let _ = ((l.a2.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(7_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(4_i64)), (l.v42 as i64));
            let _ = ((l.a2.wrapping_add(10_i64)), l.v22);
            let _ = ((l.a2.wrapping_add(11_i64)), l.v23);
            let _ = ((l.a2.wrapping_add(120_i64)), 0_i64);
            return Some(68);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.a2.wrapping_add(194_i64)) > (l.v21 as i64)) { 13 } else { 44 });
        }
        13 => {
            let _ = sub_908990(&[l.v140, l.v15]);
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            l.v24 = (l.a2.wrapping_add(185_i64));
            return Some(if (l.v24 == -1_i64) { 14 } else { 21 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v30 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v34 = 0_i64;
            return Some(16);
        }
        16 => {
            l.v35 = (l.v140.wrapping_add(0_i64));
            l.v138 = ((l.v140.wrapping_add(1_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(1608_i64)) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(160);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(158);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v107 = l.a1;
            l.v25 = (l.a2.wrapping_add(188_i64));
            l.v26 = (l.a2.wrapping_add(189_i64));
            l.v27 = (l.a2.wrapping_add(191_i64));
            l.v102 = (l.a2.wrapping_add(192_i64));
            l.v28 = (l.a2.wrapping_add(195_i64));
            l.v29 = (l.a2.wrapping_add(196_i64));
            let _ = ((l.v124 as i64), (l.a2.wrapping_add(197_i64)));
            return Some(if (l.v24 != 0_i64) { 22 } else { 30 });
        }
        22 => {
            let _ = free(&[(l.a2.wrapping_add(186_i64))]);
            return Some(if ((l.v25.wrapping_sub(1_i64)) > -3_i64) { 23 } else { 29 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v30 = l.v29;
            return Some(if ((l.v27.wrapping_sub(1_i64)) > -3_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(36);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(42);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(34);
        }
        30 => {
            return Some(if ((l.v25.wrapping_sub(1_i64)) > -3_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(24);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = free(&[l.v26]);
            l.v30 = l.v29;
            return Some(if ((l.v27.wrapping_sub(1_i64)) > -3_i64) { 35 } else { 41 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v31 = l.v28;
            l.v32 = ((if (l.v28 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = l.v107;
            let _ = (0_i64, (l.v124 as i64));
            l.v34 = l.v31;
            return Some(if (!((l.v32 as i64) != 0_i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(16);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(15);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ea780_part1(l: &mut Locals5EA780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = free(&[l.v102]);
            return Some(36);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = ((l.a2.wrapping_add(198_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(199_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(200_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(188_i64)) == -1_i64) { 45 } else { 46 });
        }
        45 => {
            l.a3 = l.v5;
            l.v36 = l.a1;
            l.v37 = 0_i64;
            l.v23 = 0_i64;
            return Some(47);
        }
        46 => {
            l.v36 = l.a1;
            let _ = (l.v105, (l.a2.wrapping_add(1512_i64)));
            let _ = sub_18ae00(&[(l.a2.wrapping_add(99_i64)), 0_i64, 1_i64, 8_i64, 32_i64]);
            l.a3 = l.v5;
            l.v91 = (l.a2.wrapping_add(199_i64));
            l.v92 = (l.a2.wrapping_add(200_i64));
            l.v93 = (32_i64.wrapping_mul(l.v92));
            let _ = ((l.v91.wrapping_add(l.v93)), 0_i64);
            let _ = ((l.v91.wrapping_add((l.v93.wrapping_add(8_i64)))), 13_i64);
            let _ = ((l.v91.wrapping_add((l.v93.wrapping_add(16_i64)))), l.v105);
            l.v23 = (l.v92.wrapping_add(1_i64));
            l.v37 = (l.a2.wrapping_add(198_i64));
            return Some(47);
        }
        47 => {
            let _ = ((l.a2.wrapping_add(200_i64)), l.v23);
            l.v38 = (l.a2.wrapping_add(191_i64));
            l.v39 = (l.a2.wrapping_add(192_i64));
            l.v40 = (l.a2.wrapping_add(193_i64));
            return Some(if ((l.v37.wrapping_sub(l.v23)) < (if (l.v38 != -1_i64) { 1_i64 } else { 0_i64 })) { 48 } else { 52 });
        }
        48 => {
            let _ = sub_18ae00(&[(l.a2.wrapping_add(99_i64)), l.v23, (if (l.v38 != -1_i64) { 1_i64 } else { 0_i64 }), 8_i64, 32_i64]);
            l.a3 = l.v5;
            l.v23 = (l.a2.wrapping_add(200_i64));
            l.v22 = (l.a2.wrapping_add(199_i64));
            return Some(if (l.v38 == -1_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(54);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(57);
        }
        52 => {
            l.v22 = (l.a2.wrapping_add(199_i64));
            return Some(if (l.v38 == -1_i64) { 53 } else { 56 });
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.a1 = l.v36;
            let _ = ((l.a2.wrapping_add(200_i64)), l.v23);
            return Some(9);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v41 = (32_i64.wrapping_mul(l.v23));
            let _ = ((l.v22.wrapping_add(l.v41)), 0_i64);
            let _ = ((l.v22.wrapping_add((l.v41.wrapping_add(8_i64)))), 17_i64);
            let _ = ((l.v22.wrapping_add((l.v41.wrapping_add(16_i64)))), l.v39);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v22.wrapping_add((l.v41.wrapping_add(24_i64)))), l.v40);
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v22 = (l.a2.wrapping_add(199_i64));
            return Some(54);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = (l.v15, -1_i64);
            let _ = ((l.a2.wrapping_add(804_i64)), 257_i64);
            l.v21 = (sub_b68290(&[l.v10, l.v11, l.v8, l.v9, l.v12]) as f64);
            return Some(if ((l.a2.wrapping_add(185_i64)) == -1_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(8);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(12);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.a2.wrapping_add(1610_i64)) != 3_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = sub_5eb560(&[l.v109, (l.a2.wrapping_add(1_i64)), l.a3]);
            l.v43 = (l.v109.wrapping_add(0_i64));
            return Some(if ((l.v109.wrapping_add(0_i64)) == -2_i64) { 69 } else { 72 });
        }
        69 => {
            let _ = (l.a1, -2_i64);
            l.result = (3_i64 as i8);
            return Some(70);
        }
        70 => {
            let _ = ((l.a2.wrapping_add(1610_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v108 = l.a1;
            l.v45 = (l.v109.wrapping_add(1_i64));
            l.v46 = ((l.v110 as i64) as u128);
            let _ = qmemcpy(&[l.v139, l.v111, 24_i64]);
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(1_i64))]);
            return Some(if (l.v43 == -1_i64) { 73 } else { 78 });
        }
        73 => {
            l.v103 = l.v45;
            l.v34 = -1_i64;
            l.v35 = ((l.v46 as i64).wrapping_shr((64_i64 as u32)));
            let _ = (0_i64, (l.v46 as i64));
            return Some(if ((l.a2.wrapping_add(198_i64)) != 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(154);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(176);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = qmemcpy(&[l.v120, l.v139, 0_i64]);
            l.v117 = l.v43;
            l.ptr = l.v45;
            l.v119 = ((l.v46 as i64) as u128);
            l.v100 = (sub_b68290(&[l.v49, l.v50, l.v47, l.v48, l.v51]) as f64);
            return Some(if ((((l.v120.wrapping_add(2_i64)) as u16) as i64) != 304_i64) { 79 } else { 107 });
        }
        79 => {
            return Some(if (((((l.v120.wrapping_add(2_i64)) as u16) as i64).wrapping_sub(200_i64)) < 100_i64) { 80 } else { 105 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ea780_part2(l: &mut Locals5EA780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18358f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f17f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f1860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (0_i64, (l.v46 as i64));
            l.v70 = (l.v120.wrapping_add(0_i64));
            l.v71 = (l.v120.wrapping_add(1_i64));
            l.v72 = (sub_909b50(&[(l.v120.wrapping_add(0_i64)), (l.v120.wrapping_add(1_i64))]) as i8);
            l.v74 = (l.a2.wrapping_add(182_i64));
            return Some(if ((l.v74 == -1_i64) || (((l.v72 as i64) & 1_i64) == 0_i64)) { 81 } else { 86 });
        }
        81 => {
            return Some(if (l.v74 != -1_i64) { 82 } else { 85 });
        }
        82 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v80 = sub_1842010(&[(l.a2.wrapping_add(183_i64)), (l.a2.wrapping_add(184_i64))]);
            return Some(if ((l.v80 != 0_i64) && ((((l.v80 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v80 & 3_i64) != 0_i64))) { 83 } else { 84 });
        }
        83 => {
            let _ = (l.v80.wrapping_sub(1_i64));
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(98);
        }
        86 => {
            l.v104 = ((l.v73 as i64) as f64);
            let _ = sub_9097f0(&[l.v109, l.v70, l.v71]);
            l.v75 = (l.v109.wrapping_add(0_i64));
            l.v76 = (l.v109.wrapping_add(1_i64));
            l.v77 = (l.v111.wrapping_add(0_i64));
            let _ = (0_i64, (l.v119 as i64));
            return Some(if (((l.v119 as i64).wrapping_sub(67108865_i64)) >= -67108864_i64) { 87 } else { 92 });
        }
        87 => {
            return Some(if (((l.v109.wrapping_add(0_i64)) != -1_i64) || ((((l.v110 as i64).wrapping_add(1_i64)) != -1_i64) || ((l.v104 as i64) > ((0.0_f64).to_bits() as i64)))) { 88 } else { 91 });
        }
        88 => {
            l.v124 = ((l.v110 as i64) as u128);
            l.v99 = (l.v111.wrapping_add(1_i64));
            l.v85 = (l.v109.wrapping_add(1_i64));
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v86 = sub_18358f0(&[(l.a2.wrapping_add(183_i64)), (l.a2.wrapping_add(184_i64))]);
            return Some(if (l.v86 != 0_i64) { 89 } else { 90 });
        }
        89 => {
            let _ = sub_90ab20(&[l.v86, l.v87]);
            return Some(90);
        }
        90 => {
            l.v88 = (l.a2.wrapping_add(183_i64));
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v89 = ((l.a2.wrapping_add(184_i64)) as u64);
            let _ = sub_5f17f0(&[l.v109, l.a2, (l.a2.wrapping_add(1_i64))]);
            let _ = (((l.v110 as i64).wrapping_add(1_i64)), l.v75);
            let _ = ((l.v111.wrapping_add(0_i64)), l.v85);
            let _ = ((l.v111.wrapping_add(1_i64)), (l.v124 as i64));
            l.v112 = l.v77;
            l.v113 = l.v99;
            l.v114 = (((l.v100 as i64).wrapping_add(((l.v104 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))) as f64);
            let _ = sub_90a510(&[l.v88, (l.v89 as i64)]);
            let _ = sub_5f1860(&[l.v109]);
            let _ = (0_i64, (l.v119 as i64));
            return Some(91);
        }
        91 => {
            return Some(97);
        }
        92 => {
            return Some(if ((((l.v110 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64)) <= -3_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = free(&[(l.v111.wrapping_add(0_i64))]);
            return Some(94);
        }
        94 => {
            return Some(if ((l.v75.wrapping_sub(1_i64)) <= -3_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[l.v76]);
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v34 = l.v117;
            l.v30 = l.ptr;
            l.v90 = ((l.v119 as i64).wrapping_add(1_i64));
            l.v138 = (l.v120 as i128);
            return Some(if ((l.a2.wrapping_add(198_i64)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = free(&[(l.a2.wrapping_add(199_i64))]);
            return Some(100);
        }
        100 => {
            l.v84 = (l.a2.wrapping_add(185_i64));
            l.v35 = l.v90;
            l.a1 = l.v108;
            return Some(if (l.v84 == -1_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(160);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(165);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = ((l.v109.wrapping_add(0_i64)), (l.v120.wrapping_add(2_i64)));
            let _ = ((l.v109.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v110 as i64), l.a2);
            let _ = (((l.v110 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v129, 0_i64, l.v109]);
            l.v103 = l.v129;
            let _ = (0_i64, 0_i64);
            l.v79 = l.v131;
            return Some(109);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v52 = (l.a2.wrapping_add(185_i64));
            return Some(if (l.v52 == -1_i64) { 108 } else { 111 });
        }
        108 => {
            l.v129 = l.a2;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v109, 0_i64, l.v129]);
            l.v103 = (l.v109.wrapping_add(0_i64));
            let _ = (0_i64, (l.v109.wrapping_add(1_i64)));
            l.v79 = (l.v110 as i64);
            return Some(109);
        }
        109 => {
            l.v101 = l.v79;
            l.v62 = -1_i64;
            return Some(140);
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = ((l.a2.wrapping_add(1609_i64)), 0_i64);
            l.v135 = (l.a2.wrapping_add(186_i64));
            l.v53 = (l.a2.wrapping_add(188_i64));
            l.v54 = (l.a2.wrapping_add(189_i64));
            l.v133 = (l.a2.wrapping_add(190_i64));
            l.v128 = (l.a2.wrapping_add(191_i64));
            l.v127 = (l.a2.wrapping_add(192_i64));
            l.v134 = (l.a2.wrapping_add(193_i64));
            l.v97 = (l.a2.wrapping_add(195_i64));
            l.v55 = (l.a2.wrapping_add(196_i64));
            let _ = ((l.v124 as i64), (l.a2.wrapping_add(197_i64)));
            let _ = sub_9097f0(&[l.v109, (l.v120.wrapping_add(0_i64)), (l.v120.wrapping_add(1_i64))]);
            l.v115 = (l.v109.wrapping_add(0_i64));
            l.v123 = (l.v109.wrapping_add(1_i64));
            l.v116 = ((l.v110 as i64).wrapping_add(1_i64));
            l.v126 = (l.v110 as i64);
            l.v121 = (l.v111.wrapping_add(0_i64));
            l.v125 = (l.v111.wrapping_add(1_i64));
            l.v136 = sub_909b50(&[(l.v120.wrapping_add(0_i64)), (l.v120.wrapping_add(1_i64))]);
            l.v57 = (l.a2.wrapping_add(1_i64));
            l.v122 = ((l.v56 as i64) as f64);
            return Some(if (l.v57 == 0_i64) { 112 } else { 190 });
        }
        112 => {
            l.v106 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v115 != -1_i64) { 113 } else { 184 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if ((l.v53.wrapping_sub(1_i64)) <= -3_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[l.v54]);
            l.v56 = ((l.v122 as i64) as f64);
            return Some(116);
        }
        116 => {
            l.v62 = l.v97;
            l.v63 = l.v121;
            l.v64 = l.v106;
            l.v65 = l.v126;
            l.v103 = l.v55;
            return Some(if (l.v116 != -1_i64) { 117 } else { 125 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(if ((l.v128.wrapping_sub(1_i64)) <= -3_i64) { 119 } else { 120 });
        }
        119 => {
            l.v66 = l.v63;
            l.v67 = l.v65;
            let _ = free(&[l.v127]);
            l.v56 = ((l.v122 as i64) as f64);
            l.v65 = l.v67;
            l.v63 = l.v66;
            l.v64 = l.v106;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ea780_part3(l: &mut Locals5EA780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v68 = l.v125;
            return Some(if ((l.v136 & 1_i64) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(128);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(182);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v116 = l.v128;
            l.v63 = l.v127;
            l.v68 = l.v134;
            return Some(if ((l.v136 & 1_i64) == 0_i64) { 127 } else { 181 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v69 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(129);
        }
        129 => {
            let _ = ((l.v109.wrapping_add(0_i64)), l.v57);
            let _ = ((l.v109.wrapping_add(1_i64)), l.v64);
            let _ = ((l.v110 as i64), l.v57);
            let _ = (((l.v110 as i64).wrapping_add(1_i64)), l.v115);
            let _ = ((l.v111.wrapping_add(0_i64)), l.v123);
            let _ = ((l.v111.wrapping_add(1_i64)), l.v65);
            let _ = ((l.v111.wrapping_add(2_i64)), l.v116);
            l.v112 = l.v63;
            l.v113 = l.v68;
            l.v114 = (((l.v69 as i64).wrapping_add((l.v100 as i64))) as f64);
            return Some(if ((l.a2.wrapping_add(182_i64)) != -1_i64) { 130 } else { 131 });
        }
        130 => {
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = sub_90a510(&[(l.a2.wrapping_add(183_i64)), (l.a2.wrapping_add(184_i64))]);
            return Some(131);
        }
        131 => {
            let _ = sub_908990(&[l.v137, l.v109]);
            l.v101 = l.v137;
            return Some(if (l.v57 != 0_i64) { 132 } else { 133 });
        }
        132 => {
            let _ = free(&[l.v106]);
            return Some(133);
        }
        133 => {
            return Some(if ((l.v115.wrapping_sub(1_i64)) <= -3_i64) { 134 } else { 135 });
        }
        134 => {
            let _ = free(&[l.v123]);
            return Some(135);
        }
        135 => {
            let _ = (0_i64, (l.v124 as i64));
            return Some(if ((l.v116.wrapping_sub(1_i64)) <= -3_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = free(&[l.v63]);
            return Some(137);
        }
        137 => {
            return Some(if (l.v52 != 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = free(&[l.v135]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v98 = l.v62;
            return Some(if (l.v117 != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[l.ptr]);
            return Some(142);
        }
        142 => {
            l.v81 = (l.v120.wrapping_add(0_i64));
            l.v82 = (l.v120.wrapping_add(1_i64));
            return Some(if ((l.v120.wrapping_add(1_i64)) != 0_i64) { 143 } else { 150 });
        }
        143 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v83 = ((l.v120.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(144);
        }
        144 => {
            return Some(if ((l.v83.wrapping_sub(4_i64)) != 0_i64) { 145 } else { 146 });
        }
        145 => {
            let _ = free(&[(l.v83.wrapping_sub(3_i64))]);
            return Some(146);
        }
        146 => {
            return Some(if ((l.v83.wrapping_sub(1_i64)) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v83 = (l.v83 as i64).wrapping_add(6_i64);
            l.v82 = (l.v82 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v82 != 0_i64) { 144 } else { 149 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (((l.v119 as i64).wrapping_add(1_i64)) != 0_i64) { 151 } else { 152 });
        }
        151 => {
            let _ = free(&[l.v81]);
            return Some(152);
        }
        152 => {
            l.a1 = l.v108;
            l.v34 = l.v98;
            let _ = (0_i64, 0_i64);
            l.v35 = l.v101;
            return Some(if ((l.a2.wrapping_add(198_i64)) != 0_i64) { 153 } else { 175 });
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = free(&[(l.a2.wrapping_add(199_i64))]);
            l.v30 = l.v103;
            return Some(if ((l.a2.wrapping_add(1608_i64)) == 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(160);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v84 = (l.a2.wrapping_add(185_i64));
            return Some(if ((l.v84 == -1_i64) || ((l.a2.wrapping_add(1609_i64)) != 1_i64)) { 159 } else { 164 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x5ea780 | source=crates/kr-assets/src/cache.rs:312 | blocks=160..198
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ea780_part4(l: &mut Locals5EA780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = ((l.a2.wrapping_add(804_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(182_i64)) > 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = free(&[(l.a2.wrapping_add(183_i64))]);
            return Some(162);
        }
        162 => {
            let _ = (l.a1, l.v34);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v30);
            let _ = ((l.a1.wrapping_add(16_i64)), 0_i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v35);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v138 as i64));
            l.result = (1_i64 as i8);
            return Some(70);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if (l.v84 != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[(l.a2.wrapping_add(186_i64))]);
            return Some(167);
        }
        167 => {
            return Some(if ((l.a2.wrapping_add(188_i64)) > 0_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = free(&[(l.a2.wrapping_add(189_i64))]);
            return Some(169);
        }
        169 => {
            return Some(if ((l.a2.wrapping_add(191_i64)) > 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = free(&[(l.a2.wrapping_add(192_i64))]);
            return Some(171);
        }
        171 => {
            return Some(if ((l.a2.wrapping_add(195_i64)) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[(l.a2.wrapping_add(196_i64))]);
            return Some(173);
        }
        173 => {
            return Some(160);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v30 = l.v103;
            return Some(if ((l.a2.wrapping_add(1608_i64)) == 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(160);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(158);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v69 = (((l.v56 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(129);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v115 = l.v53;
            l.v123 = l.v54;
            l.v65 = l.v133;
            l.v62 = l.v97;
            l.v63 = l.v121;
            l.v64 = l.v106;
            l.v103 = l.v55;
            return Some(if (l.v116 != -1_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(118);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(126);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v132 = l.v54;
            l.v58 = l.v52;
            l.v59 = l.v55;
            l.v60 = l.a2;
            l.v61 = malloc(&[l.v57]);
            return Some(if (l.v61 != 0_i64) { 191 } else { 196 });
        }
        191 => {
            l.v106 = l.v61;
            let _ = memcpy(&[l.v61, l.v60, l.v57]);
            l.v55 = l.v59;
            l.v52 = l.v58;
            l.v56 = ((l.v122 as i64) as f64);
            l.v54 = l.v132;
            return Some(if (l.v115 != -1_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(114);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(185);
        }
        195 => {
            return Some(196);
        }
        196 => {
            let _ = sub_16c973(&[1_i64, l.v57]);
            l._ret = (sub_5eb560(&[l.v95, l.v96, l.v94]) as i8);
            return None;
        }
        197 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5ea780 | size=3537B | source=crates/kr-assets/src/cache.rs:312
// attributed_module=kr_assets::cache | attr_crate=kr-assets | attr_source=crates/kr-assets/src/cache.rs:312 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5ea780(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals5EA780 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v100: 0.0_f64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0.0_f64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_u128,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0.0_f64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v119: 0_u128,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: 0_i64,
        v124: 0_u128,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0.0_f64,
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
        v32: false,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v45: 0_i64,
        v46: 0_u128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0.0_f64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0.0_f64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i8,
        v73: 0.0_f64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5ea780_part0(&mut l, _pc),
            1 => sub_5ea780_part1(&mut l, _pc),
            2 => sub_5ea780_part2(&mut l, _pc),
            3 => sub_5ea780_part3(&mut l, _pc),
            4 => sub_5ea780_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=277 | chunks=7
#[allow(dead_code)]
struct Locals12E52A0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: f64,
    ptr: i64,
    result: i8,
    v10: i64,
    v101: i64,
    v103: i64,
    v105: i64,
    v107: i64,
    v11: u64,
    v12: i128,
    v13: f64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v20: i8,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u64,
    v30: u64,
    v31: bool,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i8,
    v38: u64,
    v39: i64,
    v40: i32,
    v41: u64,
    v44: i64,
    v45: bool,
    v46: i64,
    v47: i32,
    v48: u32,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i32,
    v55: i128,
    v56: i64,
    v57: u32,
    v58: i64,
    v59: i64,
    v60: i32,
    v61: f64,
    v62: i64,
    v63: i64,
    v65: i64,
    v66: f64,
    v67: u64,
    v68: i64,
    v69: i8,
    v71: u32,
    v72: u32,
    v73: i16,
    v74: u32,
    v75: i128,
    v76: i128,
    v77: i64,
    v78: f64,
    v79: i64,
    v8: i64,
    v80: f64,
    v82: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part0(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_194040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_900500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v42;
            // _BOOL8 v43;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, ({ let _ = __int64(&[0_i64]); 0_i64 })]); 0_i64 });
            // _BOOL8 v70;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v8 = l.a2;
            return Some(if ((l.a1.wrapping_add(2016_i64)) == 0_i64) { 1 } else { 102 });
        }
        1 => {
            l.v10 = (l.a1.wrapping_add(8_i64));
            l.v11 = ((l.a1.wrapping_add(16_i64)) as u64);
            let _ = ((l.a1.wrapping_add(248_i64)), l.v10);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a1.wrapping_add(256_i64)), (l.v11 as i64));
            let _ = ((l.a1.wrapping_add(368_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(384_i64)), 6_i64);
            let _ = ((l.a1.wrapping_add(388_i64)), 1_i64);
            l.v94 = (l.a1.wrapping_add(397_i64));
            let _ = ((l.a1.wrapping_add(397_i64)), 0_i64);
            l.v82 = (l.a1.wrapping_add(40_i64));
            return Some(2);
        }
        2 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            l.v12 = ((l.a1.wrapping_add(368_i64)) as i128);
            let _ = ((l.a1.wrapping_add(264_i64)), (l.v12 as i64));
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.a1.wrapping_add(280_i64)), (l.a1.wrapping_add(384_i64)));
            return Some(if (0_i64 != 0_i64) { 3 } else { 11 });
        }
        3 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 4 } else { 10 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (0_i64 == -1_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(36);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(19);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(15);
        }
        11 => {
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(5);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (0_i64 == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(36);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (0_i64 < 4096_i64) { 20 } else { 35 });
        }
        20 => {
            l.v13 = (sub_b68380(&[l.a1, l.a2, l.a3, l.a4, l.a5, l.a6, 0_i64, (l.a8 as i64)]) as f64);
            return Some(if ((l.v11 as i64) != 0_i64) { 21 } else { 28 });
        }
        21 => {
            l.v78 = ((l.v13 as i64) as f64);
            l.v14 = malloc(&[0_i64]);
            return Some(if (l.v14 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(100);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v15 = l.v14;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v13 = ((l.v78 as i64) as f64);
            l.v16 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(30);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(33);
        }
        28 => {
            l.v15 = 1_i64;
            l.v16 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 29 } else { 32 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v17 = 0_i64;
            l.v18 = (32_i64.wrapping_mul(l.v16));
            let _ = ((0_i64.wrapping_add(l.v18)), (l.v13 as i64));
            let _ = ((l.v17.wrapping_add((l.v18.wrapping_add(8_i64)))), (l.v11 as i64));
            let _ = ((l.v17.wrapping_add((l.v18.wrapping_add(16_i64)))), l.v15);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v17.wrapping_add((l.v18.wrapping_add(24_i64)))), (l.v11 as i64));
            let _ = (0_i64, (l.v16.wrapping_add(1_i64)));
            return Some(36);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v80 = ((l.v13 as i64) as f64);
            let _ = sub_194040(&[]);
            l.v13 = ((l.v80 as i64) as f64);
            return Some(30);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 37 } else { 82 });
        }
        37 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if ((l.v11 as i64) < 5_i64) { 38 } else { 81 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_905aa0(&[(0_i64.wrapping_add(72_i64)), l.a2, l.a3]);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_900500(&[(0_i64.wrapping_add(288_i64)), (0_i64.wrapping_add(72_i64)), 0_i64, 0_i64]);
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 40 } else { 73 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part1(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e6170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ea650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9019a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9070e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9072e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_992250 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(416_i64)), 0_i64);
            return Some(41);
        }
        41 => {
            let _ = sub_5ea650(&[0_i64, (0_i64.wrapping_add(400_i64))]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -2_i64) { 42 } else { 45 });
        }
        42 => {
            l.v20 = (3_i64 as i8);
            return Some(43);
        }
        43 => {
            let _ = (l.v94, (l.v20 as i64));
            l.v36 = (3_i64 as i8);
            l.result = (1_i64 as i8);
            return Some(275);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (0_i64 != -1_i64) { 46 } else { 48 });
        }
        46 => {
            l.v79 = (l.ptr.wrapping_add(0_i64));
            l.v21 = (l.ptr.wrapping_add(1_i64));
            l.v22 = 0_i64;
            return Some(267);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (((l.a1.wrapping_add(285_i64)) != 0_i64) && ((sub_9070e0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]) != 0_i64) && (sub_9072e0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]) == 0_i64))) { 49 } else { 72 });
        }
        49 => {
            let _ = ((l.a1.wrapping_add(1840_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(2010_i64)), 0_i64);
            return Some(50);
        }
        50 => {
            let _ = sub_12e6170(&[0_i64, (0_i64.wrapping_add(400_i64)), 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -2_i64) { 51 } else { 53 });
        }
        51 => {
            l.v20 = (4_i64 as i8);
            return Some(43);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v79 = (l.ptr.wrapping_add(0_i64));
            l.v25 = (l.ptr.wrapping_add(1_i64));
            l.v21 = (l.ptr.wrapping_add(2_i64));
            l.v93 = l.v85;
            l.v26 = l.v86;
            let _ = sub_9019a0(&[(0_i64.wrapping_add(400_i64))]);
            return Some(if (0_i64 != -1_i64) { 54 } else { 66 });
        }
        54 => {
            return Some(if (l.v26 != 0_i64) { 55 } else { 62 });
        }
        55 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v27 = (l.v93.wrapping_add(32_i64));
            return Some(56);
        }
        56 => {
            return Some(if ((l.v27.wrapping_sub(4_i64)) != 0_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v27.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(58);
        }
        58 => {
            return Some(if ((l.v27.wrapping_sub(1_i64)) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[0_i64]);
            return Some(60);
        }
        60 => {
            l.v27 = (l.v27 as i64).wrapping_add(6_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v26 != 0_i64) { 56 } else { 61 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (l.v21 != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[0_i64]);
            return Some(64);
        }
        64 => {
            l.v22 = 0_i64;
            l.v21 = l.v25;
            return Some(267);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (sub_992250(&[0_i64]) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            l.v22 = 1_i64;
            let _ = (0_i64, l.v79);
            l.v79 = l.v25;
            return Some(267);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if (l.v79 != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[0_i64]);
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((l.a1.wrapping_add(284_i64)) != 0_i64) { 74 } else { 78 });
        }
        74 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v29 = ((l.a1.wrapping_add(88_i64)) as u64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v30 = ((l.a1.wrapping_add(304_i64)) as u64);
            l.v31 = ((if ((l.v30 as i64) < (l.v29 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, ((l.v30 as i64).wrapping_sub((l.v29 as i64))));
            return Some(if (((l.v31 as i64) != 0_i64) || ({ let _ = ({ l.v33 = (l.a1.wrapping_add(296_i64)); (l.v33 as i64) }); (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(80_i64))]); 0_i64 }), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(88_i64))]); 0_i64 })]) != 0_i64) })) { 75 } else { 76 });
        }
        75 => {
            let _ = ((l.a1.wrapping_add(312_i64)), -1_i64);
            return Some(77);
        }
        76 => {
            let _ = (0_i64, (l.v33.wrapping_add((l.v29 as i64))));
            let _ = (0_i64, 0_i64);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = (0_i64, (l.a1.wrapping_add(96_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[(0_i64.wrapping_add(312_i64)), 0_i64, 0_i64]);
            return Some(77);
        }
        77 => {
            return Some(79);
        }
        78 => {
            let _ = ((l.a1.wrapping_add(312_i64)), -1_i64);
            return Some(79);
        }
        79 => {
            let _ = ((l.a1.wrapping_add(336_i64)), (l.a1.wrapping_add(264_i64)));
            let _ = ((l.a1.wrapping_add(392_i64)), 0_i64);
            return Some(149);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part2(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(86);
        }
        82 => {
            return Some(if ((l.v11 as i64) < 5_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(39);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(39);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = sub_905e70(&[0_i64, 0_i64, 0_i64]);
            return Some(if (0_i64 != -1_i64) { 90 } else { 96 });
        }
        90 => {
            return Some(if (0_i64 != 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(92);
        }
        92 => {
            let _ = (0_i64, (l.ptr.wrapping_add(2_i64)));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != -1_i64) { 93 } else { 95 });
        }
        93 => {
            l.v79 = l.v85;
            l.v21 = l.v86;
            l.v22 = 0_i64;
            return Some(270);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            let _ = (0_i64, (0_i64.wrapping_add(3_i64)));
            l.v23 = malloc(&[0_i64]);
            return Some(if (l.v23 != 0_i64) { 97 } else { 99 });
        }
        97 => {
            let _ = qmemcpy(&[l.v23, ("bad data uri".as_ptr() as i64), 12_i64]);
            l.v79 = l.v23;
            l.v22 = 1_i64;
            l.v21 = (0_i64.wrapping_add(3_i64));
            return Some(270);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(101);
        }
        101 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(102);
        }
        102 => {
            return Some(if ((l.a1.wrapping_add(2016_i64)) != 3_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(104);
        }
        104 => {
            l.v94 = (l.a1.wrapping_add(397_i64));
            l.a4 = (l.a1.wrapping_add(40_i64));
            l.v82 = (l.a1.wrapping_add(40_i64));
            return Some(match (l.a1.wrapping_add(397_i64)) {
                0_i64 => 106, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 108, /* serde enum PrefabGen::Geo */
                2_i64 => 110, /* serde enum PrefabGen::LoadObj */
                3_i64 => 111, /* serde enum PrefabGen::Sprite */
                4_i64 => 113, /* serde enum PrefabGen::Unknown */
                5_i64 => 115, /* unrecovered variant at 0x12e52a0 */
                6_i64 => 117, /* unrecovered variant at 0x12e52a0 */
                7_i64 => 119, /* unrecovered variant at 0x12e52a0 */
                8_i64 => 121, /* unrecovered variant at 0x12e52a0 */
                9_i64 => 123, /* unrecovered variant at 0x12e52a0 */
                _ => 130, /* unrecovered default arm at 0x12e52a0 */
            });
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v10 = (l.a1.wrapping_add(248_i64));
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v11 = ((l.a1.wrapping_add(256_i64)) as u64);
            return Some(2);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(101);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = BUG(&[]);
            return Some(111);
        }
        111 => {
            return Some(41);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(50);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(150);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(262);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part3(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e6f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(168);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v24 = (l.a1.wrapping_add(512_i64));
            return Some(if ((l.a1.wrapping_add(512_i64)) == 0_i64) { 124 } else { 126 });
        }
        124 => {
            l.v28 = ((l.a1.wrapping_add(400_i64)) as u64);
            return Some(241);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if ((l.a1.wrapping_add(512_i64)) != 3_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(128);
        }
        128 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if true { 132 } else { 260 });
        }
        132 => {
            return Some(if (sub_19d1480(&[(0_i64.wrapping_add(408_i64)), 0_i64, l.a3]) != 0_i64) { 133 } else { 135 });
        }
        133 => {
            let _ = (l.v24, 3_i64);
            l.v20 = (9_i64 as i8);
            return Some(43);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = sub_19d3120(&[(0_i64.wrapping_add(408_i64))]);
            return Some(if ((l.a1.wrapping_add(408_i64)) != 0_i64) { 136 } else { 139 });
        }
        136 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(416_i64))]) == 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_19bfb10(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(416_i64))]); 0_i64 })]);
            return Some(138);
        }
        138 => {
            return Some(142);
        }
        139 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(416_i64))]) == 0_i64) { 140 } else { 141 });
        }
        140 => {
            let _ = sub_19bf9c0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(416_i64))]); 0_i64 })]);
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if ((l.a1.wrapping_add(424_i64)) != 0_i64) { 143 } else { 146 });
        }
        143 => {
            l.v53 = (l.a1.wrapping_add(464_i64));
            return Some(if (l.v53 != 0_i64) { 144 } else { 145 });
        }
        144 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(472_i64))]); 0_i64 });
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = ((l.a1.wrapping_add(512_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(336_i64)), ((l.a1.wrapping_add(272_i64)).wrapping_mul((l.a1.wrapping_add(336_i64)))));
            return Some(if ((l.a1.wrapping_add(344_i64)) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(352_i64))]); 0_i64 })]);
            return Some(148);
        }
        148 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            return Some(149);
        }
        149 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(1856_i64)), 0_i64);
            return Some(150);
        }
        150 => {
            let _ = sub_12e6f00(&[0_i64, (0_i64.wrapping_add(400_i64)), 0_i64]);
            l.v54 = (0_i64 as i32);
            return Some(if (0_i64 == (0_i64.wrapping_add(2_i64))) { 151 } else { 153 });
        }
        151 => {
            l.v20 = (5_i64 as i8);
            return Some(43);
        }
        152 => {
            return Some(153);
        }
        153 => {
            let _ = qmemcpy(&[l.v95, l.ptr, 24_i64]);
            return Some(if ((l.a1.wrapping_add(1856_i64)) == 3_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_132c610(&[(0_i64.wrapping_add(432_i64))]);
            return Some(155);
        }
        155 => {
            return Some(if ((l.v54 as i64) != 1_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(260);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 1_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(344_i64)), l.v95, 24_i64]);
            return Some(if ((l.a1.wrapping_add(312_i64)) != -1_i64) { 159 } else { 191 });
        }
        159 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.a1.wrapping_add(320_i64)));
            let _ = ((l.a1.wrapping_add(1856_i64)), 0_i64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part4(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e6f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_12e6f00(&[0_i64, (0_i64.wrapping_add(400_i64)), 0_i64]);
            return Some(if ((((l.v107.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 161 } else { 163 });
        }
        161 => {
            l.v20 = (7_i64 as i8);
            return Some(43);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v55 = (l.v107 as i128);
            let _ = ((l.v82.wrapping_add(1_i64)), (l.v107.wrapping_add(2_i64)));
            let _ = (l.v82, (l.v55 as i64));
            return Some(if ((l.a1.wrapping_add(1856_i64)) == 3_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = sub_132c610(&[(0_i64.wrapping_add(432_i64))]);
            return Some(165);
        }
        165 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v56 = (l.a1.wrapping_add(48_i64));
            return Some(if ((l.a1.wrapping_add(40_i64)) == 0_i64) { 166 } else { 188 });
        }
        166 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(416_i64)), (l.a1.wrapping_add(64_i64)));
            let _ = ((l.a1.wrapping_add(400_i64)), l.v56);
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 167 } else { 177 });
        }
        167 => {
            l.v76 = ((l.a1.wrapping_add(408_i64)) as i128);
            let _ = ((l.a1.wrapping_add(424_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v76 as i64));
            let _ = ((l.a1.wrapping_add(456_i64)), 0_i64);
            return Some(168);
        }
        168 => {
            let _ = sub_12e71c0(&[(0_i64.wrapping_add(424_i64))]);
            let _ = (0_i64, (l.a1.wrapping_add(400_i64)));
            l.v21 = (l.a1.wrapping_add(416_i64));
            l.v79 = (l.a1.wrapping_add(408_i64));
            return Some(if (((l.a1.wrapping_add(40_i64)) != 0_i64) && ((l.a1.wrapping_add(48_i64)) != 0_i64)) { 169 } else { 170 });
        }
        169 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(56_i64))]); 0_i64 })]);
            return Some(170);
        }
        170 => {
            l.v22 = 0_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) == 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(182);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(if ((l.a1.wrapping_add(344_i64)) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(352_i64))]); 0_i64 })]);
            return Some(176);
        }
        176 => {
            return Some(181);
        }
        177 => {
            let _ = (0_i64, (l.a1.wrapping_add(400_i64)));
            l.v79 = (l.a1.wrapping_add(408_i64));
            l.v21 = (l.a1.wrapping_add(416_i64));
            l.v22 = 0_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) != 0_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(174);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(312_i64)) <= 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(267);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(320_i64))]); 0_i64 })]);
            return Some(267);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(if (l.v56 != 0_i64) { 189 } else { 190 });
        }
        189 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(56_i64))]); 0_i64 })]);
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v57 = ((l.a1.wrapping_add(392_i64)) as u32);
            return Some(if ((l.v57 as i64) >= (l.a1.wrapping_add(280_i64))) { 192 } else { 198 });
        }
        192 => {
            // field: Geometry::flags (u32 @ +352)
            l.v79 = (l.a1.wrapping_add(352_i64));
            l.v21 = (l.a1.wrapping_add(360_i64));
            return Some(193);
        }
        193 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            let _ = (0_i64, (l.a1.wrapping_add(344_i64)));
            l.v22 = 1_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) != 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(174);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(182);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v58 = (l.a1.wrapping_add(344_i64));
            l.v21 = (l.a1.wrapping_add(360_i64));
            return Some(if (l.v21 >= 5_i64) { 199 } else { 225 });
        }
        199 => {
            // field: Geometry::flags (u32 @ +352)
            l.v59 = (l.a1.wrapping_add(352_i64));
            l.v60 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v58 = (l.a1.wrapping_add(344_i64));
            return Some(if ((l.v60 as i64) == 0_i64) { 200 } else { 224 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part5(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        200 => {
            l.v79 = l.v59;
            return Some(if ((l.v21.wrapping_sub(5_i64)) <= 3_i64) { 201 } else { 205 });
        }
        201 => {
            l.v68 = l.v59;
            return Some(if (l.v21 != 0_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(226);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(209);
        }
        205 => {
            l.v68 = l.v59;
            return Some(if ((l.v59.wrapping_add(8_i64)) < -64_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(226);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v69 = ((l.v68.wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v69 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v71 = (((l.v68.wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v71 as i64) > 9_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(226);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v72 = (((l.v68.wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v72 as i64) > 9_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(226);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v73 = (((l.v72 as i64).wrapping_add((10_i64.wrapping_mul((l.v71 as i64))))) as i16);
            return Some(if ((l.v69 as i64) != 43_i64) { 216 } else { 220 });
        }
        216 => {
            l.v74 = (((l.v59.wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v74 as i64) > 9_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(226);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v73 = (((l.v74 as i64).wrapping_add((10_i64.wrapping_mul((l.v73 as i64))))) as i16);
            return Some(220);
        }
        220 => {
            return Some(if ((((l.v73 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v73 as i64) != 429_i64) && ((l.v73 as i64) != 408_i64))) { 221 } else { 223 });
        }
        221 => {
            return Some(193);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            let _ = ((l.a1.wrapping_add(392_i64)), ((l.v57 as i64).wrapping_add(1_i64)));
            return Some(if (0_i64 > 1_i64) { 227 } else { 236 });
        }
        227 => {
            l.v61 = ((l.a1.wrapping_add(336_i64)) as f64);
            l.v62 = 0_i64;
            return Some(if ((l.v61 as i64) >= ((0.0_f64).to_bits() as i64)) { 228 } else { 229 });
        }
        228 => {
            l.v62 = (l.v61 as i64);
            return Some(229);
        }
        229 => {
            l.v63 = -1_i64;
            return Some(if ((l.v61 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 230 } else { 231 });
        }
        230 => {
            l.v63 = l.v62;
            return Some(231);
        }
        231 => {
            l.v96 = l.v63;
            let _ = (0_i64, (l.a1.wrapping_add(392_i64)));
            let _ = (0_i64, 0_i64);
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            l.v99 = (l.a1.wrapping_add(280_i64));
            let _ = (0_i64, 0_i64);
            l.v101 = l.v96;
            let _ = (0_i64, 0_i64);
            l.v103 = (l.a1.wrapping_add(288_i64));
            let _ = (0_i64, 0_i64);
            l.v105 = l.v58;
            let _ = (0_i64, 0_i64);
            l.v87 = 2_i64;
            l.v88 = 0_i64;
            l.v89 = 18_i64;
            l.v91 = 0_i64;
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            l.v85 = 0_i64;
            l.v86 = 31_i64;
            l.v90 = 1378684502017_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 232 } else { 233 });
        }
        232 => {
            let _ = (0_i64, 0_i64);
            return Some(233);
        }
        233 => {
            l.v65 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 234 } else { 235 });
        }
        234 => {
            l.v65 = 0_i64;
            return Some(235);
        }
        235 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(236);
        }
        236 => {
            l.v66 = (fmax(&[(l.a1.wrapping_add(336_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v67 = (0_i64 as u64);
            return Some(if ((l.v66 as i64) >= ((0.0_f64).to_bits() as i64)) { 237 } else { 238 });
        }
        237 => {
            l.v67 = ((l.v66 as i64) as u64);
            return Some(238);
        }
        238 => {
            l.v28 = (-1_i64 as u64);
            return Some(if ((l.v66 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 239 } else { 240 });
        }
        239 => {
            l.v28 = ((l.v67 as i64) as u64);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x12e52a0 | source=crates/kr-assets/src/cache.rs:358 | blocks=240..277
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_12e52a0_part6(l: &mut Locals12E52A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.v28 as i64));
            l.v24 = (l.a1.wrapping_add(512_i64));
            let _ = ((l.a1.wrapping_add(512_i64)), 0_i64);
            return Some(241);
        }
        241 => {
            l.v38 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v28 as i64).wrapping_div(_d) } }) as u64);
            l.v39 = sub_18308d0(&[0_i64]);
            l.v41 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v28 as i64).wrapping_rem(_d) } }) as u64);
            let _ = (0_i64, (if ((l.v28 as i64) != (1000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v28 as i64).wrapping_div(_d) } })))) { 1_i64 } else { 0_i64 }));
            let _ = (0_i64, (if ((l.v28 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (((l.v28 as i64).wrapping_sub(946080000000_i64)) >= 1000_i64) { 242 } else { 243 });
        }
        242 => {
            let _ = (0_i64, (if ((l.v28 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(243);
        }
        243 => {
            l.v44 = 946080000_i64;
            return Some(if (!(0_i64 != 0_i64)) { 244 } else { 245 });
        }
        244 => {
            l.v44 = (l.v38 as i64);
            return Some(245);
        }
        245 => {
            l.v45 = ((if (l.v39).overflowing_add(l.v44).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v46 = (l.v39.wrapping_add(l.v44));
            return Some(if ((l.v45 as i64) != 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(248);
        }
        248 => {
            l.v47 = (0_i64 as i32);
            return Some(if (!(0_i64 != 0_i64)) { 249 } else { 250 });
        }
        249 => {
            l.v47 = ((1000000_i64.wrapping_mul((l.v41 as i64))) as i32);
            return Some(250);
        }
        250 => {
            l.v48 = (((l.v40 as i64).wrapping_add((l.v47 as i64))) as u32);
            return Some(if ((l.v48 as i64) >= 1000000000_i64) { 251 } else { 255 });
        }
        251 => {
            l.v45 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v45 as i64) != 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(247);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v48 = ((l.v48 as i64).wrapping_sub(1000000000_i64) as u32);
            return Some(255);
        }
        255 => {
            l.v49 = sub_19c3080(&[0_i64]);
            l.v52 = (l.a3.wrapping_add(720_i64));
            return Some(if ((l.v49 & 1_i64) != 0_i64) { 256 } else { 257 });
        }
        256 => {
            l.v52 = (l.a3.wrapping_add(968_i64));
            return Some(257);
        }
        257 => {
            l.v8 = l.a2;
            return Some(if (l.v52 == -1_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(259);
        }
        259 => {
            let _ = ((l.a1.wrapping_add(408_i64)), l.v49);
            let _ = ((l.a1.wrapping_add(416_i64)), l.a3);
            let _ = ((l.a1.wrapping_add(424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(496_i64)), l.v46);
            let _ = ((l.a1.wrapping_add(504_i64)), (l.v48 as i64));
            return Some(131);
        }
        260 => {
            let _ = qmemcpy(&[(l.a1.wrapping_add(400_i64)), l.v95, 24_i64]);
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 261 } else { 263 });
        }
        261 => {
            l.v75 = ((l.a1.wrapping_add(408_i64)) as i128);
            let _ = ((l.a1.wrapping_add(424_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v75 as i64));
            let _ = ((l.a1.wrapping_add(456_i64)), 0_i64);
            return Some(262);
        }
        262 => {
            let _ = sub_12e71c0(&[(0_i64.wrapping_add(424_i64))]);
            return Some(263);
        }
        263 => {
            let _ = (0_i64, (l.a1.wrapping_add(400_i64)));
            l.v79 = (l.a1.wrapping_add(408_i64));
            l.v21 = (l.a1.wrapping_add(416_i64));
            l.v22 = 0_i64;
            return Some(if ((l.a1.wrapping_add(312_i64)) > 0_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(186);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if ((l.a1.wrapping_add(288_i64)) != 0_i64) { 268 } else { 269 });
        }
        268 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]);
            return Some(269);
        }
        269 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_901a60(&[(0_i64.wrapping_add(72_i64))]);
            return Some(270);
        }
        270 => {
            let _ = ((l.a1.wrapping_add(397_i64)), 1_i64);
            let _ = sub_901800(&[0_i64]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v34 = (l.a1.wrapping_add(24_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v35 = (l.a1.wrapping_add(32_i64));
            let _ = (0_i64, l.v22);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v79);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v21);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v35.wrapping_add(8_i64)) != 0_i64) { 271 } else { 272 });
        }
        271 => {
            let _ = free(&[0_i64]);
            return Some(272);
        }
        272 => {
            l.v36 = (1_i64 as i8);
            return Some(if (l.a1 != 0_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(274);
        }
        274 => {
            l.result = (0_i64 as i8);
            return Some(275);
        }
        275 => {
            let _ = ((l.a1.wrapping_add(2016_i64)), (l.v36 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        276 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12e52a0 | size=3785B | source=crates/kr-assets/src/cache.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_12e52a0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: f64) -> i8 {
    let mut l = Locals12E52A0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v101: 0_i64,
        v103: 0_i64,
        v105: 0_i64,
        v107: 0_i64,
        v11: 0_u64,
        v12: 0_i128,
        v13: 0.0_f64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v20: 0_i8,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v30: 0_u64,
        v31: false,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i8,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i32,
        v41: 0_u64,
        v44: 0_i64,
        v45: false,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_u32,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i32,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_u32,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i32,
        v61: 0.0_f64,
        v62: 0_i64,
        v63: 0_i64,
        v65: 0_i64,
        v66: 0.0_f64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i8,
        v71: 0_u32,
        v72: 0_u32,
        v73: 0_i16,
        v74: 0_u32,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0.0_f64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0.0_f64,
        v82: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12e52a0_part0(&mut l, _pc),
            1 => sub_12e52a0_part1(&mut l, _pc),
            2 => sub_12e52a0_part2(&mut l, _pc),
            3 => sub_12e52a0_part3(&mut l, _pc),
            4 => sub_12e52a0_part4(&mut l, _pc),
            5 => sub_12e52a0_part5(&mut l, _pc),
            6 => sub_12e52a0_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x5f6fb0 | size=446B | source=crates/kr-assets/src/cache.rs:358
// attributed_module=kr_assets::cache | attr_crate=kr-assets | attr_source=crates/kr-assets/src/cache.rs:358 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5f6fb0(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: bool = false;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: u32 = 0_u32;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: i8 = 0_i8;
    let mut v21: u32 = 0_u32;
    let mut v22: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v6: i32 = 0_i32;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // _BOOL8 v7;
                // _BOOL8 v8;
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
                _pc = 22;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v2 = (a1 as u64);
                v3 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { a1.wrapping_div(_d) } }) as u64);
                v4 = sub_18308d0(&[1_i64]);
                v6 = (((v2 as i64).wrapping_sub((1000_i64.wrapping_mul((v3 as i64))))) as i32);
                let _ = (0_i64, (if ((v2 as i64) != (1000_i64.wrapping_mul((v3 as i64)))) { 1_i64 } else { 0_i64 }));
                let _ = (0_i64, (if ((v2 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
                _pc = if (((v2 as i64).wrapping_sub(946080000000_i64)) >= 1000_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = (0_i64, (if ((v2 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
                _pc = 7;
            }
            7 => {
                v9 = 946080000_i64;
                _pc = if (!(0_i64 != 0_i64)) { 8 } else { 9 };
            }
            8 => {
                v9 = (v3 as i64);
                _pc = 9;
            }
            9 => {
                v10 = ((if (v4).overflowing_add(v9).1 { 1_i64 } else { 0_i64 }) != 0_i64);
                v11 = (v4.wrapping_add(v9));
                _pc = if (!((v10 as i64) != 0_i64)) { 10 } else { 38 };
            }
            10 => {
                v12 = (0_i64 as i32);
                _pc = if (!(0_i64 != 0_i64)) { 11 } else { 12 };
            }
            11 => {
                v12 = ((1000000_i64.wrapping_mul((v6 as i64))) as i32);
                _pc = 12;
            }
            12 => {
                v13 = (((v5 as i64).wrapping_add((v12 as i64))) as u32);
                _pc = if ((v13 as i64) < 1000000000_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 17;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v10 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (!((v10 as i64) != 0_i64)) { 16 } else { 37 };
            }
            16 => {
                v13 = ((v13 as i64).wrapping_sub(1000000000_i64) as u32);
                _pc = 17;
            }
            17 => {
                v14 = sub_19c3080(&[0_i64]);
                v18 = (v15.wrapping_add(720_i64));
                _pc = if ((v14 & 1_i64) != 0_i64) { 18 } else { 19 };
            }
            18 => {
                v18 = (v15.wrapping_add(968_i64));
                _pc = 19;
            }
            19 => {
                _pc = if (v18 == -1_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = sub_172730(&[0_i64, 115_i64, 0_i64, v18, v16, v17]);
                _pc = 21;
            }
            21 => {
                let _ = ((a1.wrapping_add(8_i64)), v14);
                let _ = ((a1.wrapping_add(16_i64)), v15);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((a1.wrapping_add(24_i64)), 0_i64);
                // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
                let _ = ((a1.wrapping_add(96_i64)), v11);
                // field: Geometry::skin_weights_len (usize @ +104)
                let _ = ((a1.wrapping_add(104_i64)), (v13 as i64));
                _pc = 22;
            }
            22 => {
                result = sub_19d1480(&[(a1.wrapping_add(8_i64))]);
                v20 = (3_i64 as i8);
                _pc = if (result == 0_i64) { 23 } else { 35 };
            }
            23 => {
                v21 = (result as u32);
                let _ = sub_19d3120(&[(a1.wrapping_add(8_i64))]);
                _pc = if ((a1.wrapping_add(8_i64)) != 0_i64) { 24 } else { 27 };
            }
            24 => {
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(16_i64))]) == 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = sub_19bfb10(&[(a1.wrapping_add(16_i64))]);
                _pc = 26;
            }
            26 => {
                _pc = 30;
            }
            27 => {
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(16_i64))]) == 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_19bf9c0(&[(a1.wrapping_add(16_i64))]);
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v20 = (1_i64 as i8);
                result = (v21 as i64);
                _pc = if ((a1.wrapping_add(24_i64)) != 0_i64) { 31 } else { 34 };
            }
            31 => {
                // field: Geometry::skin_indices_cap (usize @ +64)
                v22 = (a1.wrapping_add(64_i64));
                _pc = if (v22 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = (a1.wrapping_add(72_i64));
                result = (v21 as i64);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = ((a1.wrapping_add(112_i64)), (v20 as i64));
                return result;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, 0_i64, 946080000999_i64, 0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=454 | chunks=12
#[allow(dead_code)]
struct Locals902200 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i8,
    s2: i64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i8,
    v104: u32,
    v105: u32,
    v106: i16,
    v107: u32,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i32,
    v111: u64,
    v114: i64,
    v115: bool,
    v116: i64,
    v117: i32,
    v118: u32,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i32,
    v126: i128,
    v127: i64,
    v128: u32,
    v129: i64,
    v13: u64,
    v130: f64,
    v131: i64,
    v132: i64,
    v134: i64,
    v135: f64,
    v136: u64,
    v137: i8,
    v139: u32,
    v14: i64,
    v140: u32,
    v141: i16,
    v142: u32,
    v143: i128,
    v144: i128,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: f64,
    v15: i64,
    v150: i64,
    v151: f64,
    v152: i64,
    v153: i128,
    v154: f64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: f64,
    v161: i64,
    v163: i64,
    v164: f64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i128,
    v17: i64,
    v170: i64,
    v171: i128,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i128,
    v184: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v20: i64,
    v21: i64,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: f64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i64,
    v58: i64,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i128,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: f64,
    v72: i64,
    v73: i8,
    v74: f64,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: f64,
    v80: i64,
    v81: i64,
    v82: f64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v93: i64,
    v94: u64,
    v95: u64,
    v96: bool,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part0(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_194040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v56;
            // _BOOL8 v103;
            // _BOOL8 v112;
            // _BOOL8 v113;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // _BOOL8 v138;
            // __m256i ptr;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v3 = l.a3;
            l.v167 = l.a1;
            l.v5 = (l.a2.wrapping_add(357_i64));
            l.v165 = l.a3;
            return Some(match l.v5 {
                0_i64 => 2, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 424, /* serde enum PrefabGen::Geo */
                2_i64 => 425, /* serde enum PrefabGen::LoadObj */
                3_i64 => 427, /* serde enum PrefabGen::Sprite */
                4_i64 => 431, /* serde enum PrefabGen::Unknown */
                5_i64 => 438, /* unrecovered variant at 0x902200 */
                6_i64 => 440, /* unrecovered variant at 0x902200 */
                7_i64 => 442, /* unrecovered variant at 0x902200 */
                8_i64 => 444, /* unrecovered variant at 0x902200 */
                9_i64 => 446, /* unrecovered variant at 0x902200 */
                _ => 453, /* unrecovered default arm at 0x902200 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v6 = (l.a2.wrapping_add(208_i64));
            l.v7 = ((l.a2.wrapping_add(216_i64)) as u64);
            // field: Geometry::morph_targets (Vec<MorphTarget> @ +328)
            let _ = ((l.a2.wrapping_add(224_i64)), (l.a2.wrapping_add(328_i64)));
            let _ = ((l.a2.wrapping_add(240_i64)), (l.a2.wrapping_add(344_i64)));
            return Some(if (0_i64 != 0_i64) { 3 } else { 11 });
        }
        3 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 4 } else { 10 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (0_i64 == -1_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(31);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(19);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(5);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (0_i64 == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(31);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (0_i64 < 4096_i64) { 20 } else { 30 });
        }
        20 => {
            l.v8 = (sub_b68380(&[l.a1]) as f64);
            return Some(if ((l.v7 as i64) != 0_i64) { 21 } else { 26 });
        }
        21 => {
            l.v149 = ((l.v8 as i64) as f64);
            l.v9 = malloc(&[(l.v7 as i64)]);
            return Some(if (l.v9 == 0_i64) { 22 } else { 25 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_16c973(&[1_i64, (l.v7 as i64)]);
            return Some(52);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v10 = l.v9;
            let _ = memcpy(&[l.v9, l.v6, (l.v7 as i64)]);
            l.v8 = ((l.v149 as i64) as f64);
            return Some(27);
        }
        26 => {
            l.v10 = 1_i64;
            return Some(27);
        }
        27 => {
            l.v19 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 28 } else { 29 });
        }
        28 => {
            l.v151 = ((l.v8 as i64) as f64);
            let _ = sub_194040(&[]);
            l.v8 = ((l.v151 as i64) as f64);
            return Some(29);
        }
        29 => {
            l.v20 = 0_i64;
            l.v21 = (32_i64.wrapping_mul(l.v19));
            let _ = ((0_i64.wrapping_add(l.v21)), (l.v8 as i64));
            let _ = ((l.v20.wrapping_add((l.v21.wrapping_add(8_i64)))), (l.v7 as i64));
            let _ = ((l.v20.wrapping_add((l.v21.wrapping_add(16_i64)))), l.v10);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v20.wrapping_add((l.v21.wrapping_add(24_i64)))), (l.v7 as i64));
            let _ = (0_i64, (l.v19.wrapping_add(1_i64)));
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 32 } else { 36 });
        }
        32 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if ((l.v7 as i64) < 5_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(55);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(40);
        }
        36 => {
            return Some(if ((l.v7 as i64) < 5_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(55);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part1(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_900500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9070e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (bcmp(&[0_i64, l.v6, 5_i64]) == 0_i64) { 41 } else { 54 });
        }
        41 => {
            let _ = sub_905e70(&[0_i64, l.v6, (l.v7 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(44);
        }
        44 => {
            l.v25 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != -1_i64) { 45 } else { 47 });
        }
        45 => {
            l.v26 = (l.v157.wrapping_add(0_i64));
            l.v27 = (l.v157.wrapping_add(1_i64));
            l.v28 = 0_i64;
            return Some(421);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v25 = 12_i64;
            l.v29 = malloc(&[12_i64]);
            return Some(if (l.v29 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            l.v26 = l.v29;
            let _ = qmemcpy(&[l.v29, ("bad data uri".as_ptr() as i64), 12_i64]);
            l.v28 = 1_i64;
            l.v27 = (0_i64.wrapping_add(3_i64));
            return Some(421);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(53);
        }
        53 => {
            let _ = BUG(&[]);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_905aa0(&[(l.a2.wrapping_add(32_i64))]);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_900500(&[(l.a2.wrapping_add(248_i64)), (l.a2.wrapping_add(32_i64)), l.v6, (l.v7 as i64)]);
            return Some(if ((l.a2.wrapping_add(245_i64)) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(276);
        }
        57 => {
            return Some(58);
        }
        58 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v12 = (l.a2.wrapping_add(256_i64));
            l.v13 = ((l.a2.wrapping_add(264_i64)) as u64);
            let _ = ((l.a2.wrapping_add(360_i64)), l.v12);
            let _ = ((l.a2.wrapping_add(368_i64)), (l.v13 as i64));
            let _ = ((l.a2.wrapping_add(376_i64)), 0_i64);
            return Some(59);
        }
        59 => {
            l.v22 = (sub_906540(&[0_i64, 7_i64, l.v12]) as i8);
            return Some(if (((l.v13 as i64) >= 7_i64) && (((l.v22 as i64) != 0_i64) && ((bcmp(&[0_i64, l.v12, 7_i64]) == 0_i64) || (((l.v13 as i64) != 7_i64) && (l.v12 == 3400000511170344040_i64))))) { 60 } else { 70 });
        }
        60 => {
            let _ = sub_906a10(&[0_i64, l.v12, (l.v13 as i64)]);
            l.v23 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 61 } else { 69 });
        }
        61 => {
            l.v24 = (0_i64.wrapping_add(1_i64));
            let _ = sub_1847e60(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v23 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[l.v24]);
            return Some(63);
        }
        63 => {
            l.v25 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 64 } else { 66 });
        }
        64 => {
            l.v27 = (0_i64.wrapping_add(2_i64));
            l.v26 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.a2.wrapping_add(376_i64)), 1_i64);
            l.v28 = 0_i64;
            return Some(418);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (((((0_i64.wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((0_i64.wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 67 } else { 68 });
        }
        67 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = ((l.a2.wrapping_add(376_i64)), 1_i64);
            return Some(if ((l.a2.wrapping_add(245_i64)) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(276);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (sub_9070e0(&[(l.a2.wrapping_add(256_i64))]) == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(276);
        }
        75 => {
            return Some(76);
        }
        76 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v30 = (l.a2.wrapping_add(256_i64));
            l.v31 = ((l.a2.wrapping_add(264_i64)) as u64);
            return Some(if ((((sub_906540(&[0_i64, 7_i64, l.v30]) ^ 1_i64) | (if ((l.v31 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) == 0_i64) && ((bcmp(&[0_i64, l.v30, 7_i64]) == 0_i64) || (((l.v31 as i64) != 7_i64) && (l.v30 == 3400000511170344040_i64)))) { 77 } else { 79 });
        }
        77 => {
            return Some(276);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v15 = (l.a2.wrapping_add(360_i64));
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v17 = (l.a2.wrapping_add(256_i64));
            l.v18 = (l.a2.wrapping_add(264_i64));
            let _ = ((l.a2.wrapping_add(1800_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(1808_i64)), l.v18);
            l.v14 = (l.a2.wrapping_add(1970_i64));
            let _ = ((l.a2.wrapping_add(1970_i64)), 0_i64);
            l.v164 = (l.v193 as f64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part2(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_907360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.a2.wrapping_add(1968_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(360_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(368_i64)), l.v18);
            let _ = sub_906a10(&[0_i64, l.v17, l.v18]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -1_i64) { 81 } else { 83 });
        }
        81 => {
            let _ = ((l.a2.wrapping_add(1816_i64)), -1_i64);
            l.v39 = (l.a2.wrapping_add(1840_i64));
            l.v3 = l.v165;
            return Some(87);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v38 = l.v170;
            let _ = sub_18354c0(&[0_i64, l.v170, (l.v170.wrapping_add(8_i64)), 0_i64, 2_i64]);
            return Some(if (0_i64 != 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = free(&[l.v38]);
            return Some(85);
        }
        85 => {
            let _ = ((l.a2.wrapping_add(1832_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(1816_i64)), 0_i64);
            l.v39 = (l.a2.wrapping_add(1840_i64));
            l.v3 = l.v165;
            return Some(if ((l.a2.wrapping_add(1816_i64)) == -1_i64) { 86 } else { 92 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = (l.v39, -1_i64);
            let _ = ((l.a2.wrapping_add(1968_i64)), 257_i64);
            l.v45 = (sub_b68290(&[l.v34, l.v35, l.v32, l.v33, l.v36]) as f64);
            return Some(if ((l.a2.wrapping_add(1840_i64)) == -1_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(94);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(97);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = sub_907360(&[(l.a2.wrapping_add(1840_i64)), (l.a2.wrapping_add(1824_i64)), (l.a2.wrapping_add(1832_i64)), (l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(368_i64))]);
            let _ = ((l.a2.wrapping_add(1968_i64)), 257_i64);
            l.v45 = (sub_b68290(&[l.v42, l.v43, l.v40, l.v41, l.v44]) as f64);
            return Some(if ((l.a2.wrapping_add(1840_i64)) == -1_i64) { 93 } else { 96 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = ((l.a2.wrapping_add(1944_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(1952_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(1960_i64)), 0_i64);
            l.v46 = 8_i64;
            l.v47 = 0_i64;
            return Some(133);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v150 = l.v14;
            return Some(if ((l.a2.wrapping_add(1912_i64)) > (l.v45 as i64)) { 98 } else { 119 });
        }
        98 => {
            let _ = ((l.v168 as i64), l.v15);
            let _ = sub_908990(&[l.v192, l.v39]);
            let _ = ((l.a2.wrapping_add(1968_i64)), 0_i64);
            l.v48 = (l.a2.wrapping_add(1840_i64));
            return Some(if (l.v48 == -1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(109);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v49 = (l.a2.wrapping_add(1864_i64));
            l.v50 = (l.a2.wrapping_add(1872_i64));
            l.v51 = (l.a2.wrapping_add(1888_i64));
            l.v146 = (l.a2.wrapping_add(1896_i64));
            l.v25 = (l.a2.wrapping_add(1920_i64));
            l.v153 = ((l.a2.wrapping_add(1928_i64)) as i128);
            return Some(if (l.v48 != 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[(l.a2.wrapping_add(1848_i64))]);
            return Some(103);
        }
        103 => {
            return Some(if (l.v49 > 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = free(&[l.v50]);
            return Some(105);
        }
        105 => {
            return Some(if (l.v51 > 0_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = free(&[l.v146]);
            return Some(107);
        }
        107 => {
            return Some(if (l.v25 == -1_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v153 = (1_i64 as i128);
            l.v25 = 0_i64;
            return Some(110);
        }
        110 => {
            l.v27 = l.v192;
            l.v180 = ((l.v164 as i64) as i128);
            l.v52 = (l.v168 as i64);
            return Some(111);
        }
        111 => {
            return Some(if ((l.a2.wrapping_add(1968_i64)) == 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(228);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v85 = (l.a2.wrapping_add(1840_i64));
            return Some(if ((l.v85 == -1_i64) || ((l.a2.wrapping_add(1969_i64)) != 1_i64)) { 115 } else { 117 });
        }
        115 => {
            return Some(228);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(218);
        }
        118 => {
            return Some(119);
        }
        119 => {
            let _ = ((l.a2.wrapping_add(1944_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(1952_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(1960_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(1864_i64)) == -1_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part3(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v53 = 0_i64;
            l.v47 = 0_i64;
            return Some(122);
        }
        121 => {
            l.v168 = ((l.a2.wrapping_add(1872_i64)) as i128);
            let _ = sub_1925a0(&[(l.a2.wrapping_add(1944_i64)), 0_i64, 1_i64, 8_i64, 32_i64]);
            l.v99 = (l.a2.wrapping_add(1952_i64));
            l.v100 = (l.a2.wrapping_add(1960_i64));
            l.v101 = (32_i64.wrapping_mul(l.v100));
            let _ = ((l.v99.wrapping_add(l.v101)), 0_i64);
            let _ = ((l.v99.wrapping_add((l.v101.wrapping_add(8_i64)))), 13_i64);
            let _ = ((l.v99.wrapping_add((l.v101.wrapping_add(16_i64)))), (l.v168 as i64));
            l.v47 = (l.v100.wrapping_add(1_i64));
            l.v53 = (l.a2.wrapping_add(1944_i64));
            return Some(122);
        }
        122 => {
            let _ = ((l.a2.wrapping_add(1960_i64)), l.v47);
            l.v54 = (l.a2.wrapping_add(1888_i64));
            l.v55 = (l.a2.wrapping_add(1896_i64));
            let _ = (0_i64, (if (l.v54 != -1_i64) { 1_i64 } else { 0_i64 }));
            l.v57 = (l.a2.wrapping_add(1904_i64));
            return Some(if ((l.v53.wrapping_sub(l.v47)) < 0_i64) { 123 } else { 128 });
        }
        123 => {
            let _ = sub_1925a0(&[(l.a2.wrapping_add(1944_i64)), l.v47, 0_i64, 8_i64, 32_i64]);
            l.v47 = (l.a2.wrapping_add(1960_i64));
            l.v46 = (l.a2.wrapping_add(1952_i64));
            return Some(if (l.v54 == -1_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(132);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(130);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v46 = (l.a2.wrapping_add(1952_i64));
            return Some(if (l.v54 != -1_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v58 = (32_i64.wrapping_mul(l.v47));
            let _ = ((l.v46.wrapping_add(l.v58)), 0_i64);
            let _ = ((l.v46.wrapping_add((l.v58.wrapping_add(8_i64)))), 17_i64);
            let _ = ((l.v46.wrapping_add((l.v58.wrapping_add(16_i64)))), l.v55);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v46.wrapping_add((l.v58.wrapping_add(24_i64)))), l.v57);
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as i64;
            l.v46 = (l.a2.wrapping_add(1952_i64));
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v3 = l.v165;
            l.v14 = l.v150;
            let _ = ((l.a2.wrapping_add(1960_i64)), l.v47);
            return Some(133);
        }
        133 => {
            l.v59 = ((l.a2.wrapping_add(360_i64)) as i128);
            let _ = ((l.a2.wrapping_add(376_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(400_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(416_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(424_i64)), (l.v59 as i64));
            let _ = ((l.a2.wrapping_add(440_i64)), l.v46);
            let _ = ((l.a2.wrapping_add(448_i64)), l.v47);
            let _ = ((l.a2.wrapping_add(480_i64)), 0_i64);
            return Some(134);
        }
        134 => {
            let _ = sub_908ce0(&[0_i64, (l.a2.wrapping_add(376_i64)), l.v3]);
            l.v60 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 135 } else { 138 });
        }
        135 => {
            let _ = (l.v14, 3_i64);
            return Some(136);
        }
        136 => {
            let _ = (l.v167, 2_i64);
            l.result = (4_i64 as i8);
            return Some(422);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v150 = l.v14;
            let _ = ((l.v168 as i64), l.v15);
            l.v61 = (0_i64.wrapping_add(1_i64));
            l.v62 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = qmemcpy(&[l.v191, l.v157, 24_i64]);
            let _ = sub_132c610(&[(l.a2.wrapping_add(376_i64))]);
            return Some(if (l.v60 == -1_i64) { 139 } else { 144 });
        }
        139 => {
            let _ = (((l.v153 as i64).wrapping_add(1_i64)), (l.v62 as i64));
            let _ = ((l.v153 as i64), l.v61);
            l.v27 = ((l.v62 as i64).wrapping_add(1_i64));
            l.v52 = (l.v168 as i64);
            l.v25 = -1_i64;
            return Some(140);
        }
        140 => {
            return Some(if ((l.a2.wrapping_add(1944_i64)) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[(l.a2.wrapping_add(1952_i64))]);
            return Some(142);
        }
        142 => {
            return Some(111);
        }
        143 => {
            return Some(144);
        }
        144 => {
            let _ = ((l.v172.wrapping_add(0_i64)), (l.v191.wrapping_add(2_i64)));
            l.v171 = (l.v191 as i128);
            let _ = (0_i64, l.v60);
            let _ = (l.v170, l.v61);
            let _ = ((l.v170.wrapping_add(8_i64)), (l.v62 as i64));
            l.v164 = (sub_b68290(&[l.v65, l.v66, l.v63, l.v64, l.v67]) as f64);
            return Some(if ((((l.v172.wrapping_add(0_i64)) as u16) as i64) == 304_i64) { 145 } else { 193 });
        }
        145 => {
            return Some(if ((l.a2.wrapping_add(1840_i64)) != -1_i64) { 146 } else { 178 });
        }
        146 => {
            l.v190 = (l.a2.wrapping_add(1840_i64));
            let _ = ((l.a2.wrapping_add(1969_i64)), 0_i64);
            l.v188 = (l.a2.wrapping_add(1848_i64));
            l.v68 = (l.a2.wrapping_add(1864_i64));
            l.v176 = (l.a2.wrapping_add(1872_i64));
            l.v186 = (l.a2.wrapping_add(1880_i64));
            l.v178 = (l.a2.wrapping_add(1888_i64));
            l.v177 = (l.a2.wrapping_add(1896_i64));
            l.v187 = (l.a2.wrapping_add(1904_i64));
            l.v25 = (l.a2.wrapping_add(1920_i64));
            l.v153 = ((l.a2.wrapping_add(1928_i64)) as i128);
            let _ = sub_9097f0(&[0_i64, (l.v171 as i64), ((l.v171 as i64).wrapping_add(1_i64))]);
            l.v173 = (0_i64.wrapping_add(1_i64));
            l.v147 = (0_i64.wrapping_add(0_i64));
            l.v70 = (0_i64.wrapping_add(3_i64));
            l.v69 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v174.wrapping_add(0_i64)), (l.v157.wrapping_add(0_i64)));
            l.v175 = (l.v157.wrapping_add(1_i64));
            l.v189 = sub_909b50(&[(l.v171 as i64), ((l.v171 as i64).wrapping_add(1_i64))]);
            l.v7 = ((l.a2.wrapping_add(368_i64)) as u64);
            let _ = (l.v166, (l.v71 as i64));
            return Some(if ((l.v7 as i64) == 0_i64) { 147 } else { 149 });
        }
        147 => {
            l.v163 = (0_i64.wrapping_add(1_i64));
            return Some(151);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.src = (l.a2.wrapping_add(360_i64));
            l.v72 = sub_308640(&[(l.v7 as i64), 1_i64]);
            return Some(if (l.v72 != 0_i64) { 150 } else { 176 });
        }
        150 => {
            l.v163 = l.v72;
            let _ = memcpy(&[l.v72, l.src, (l.v7 as i64)]);
            l.v71 = (l.v166 as f64);
            return Some(151);
        }
        151 => {
            return Some(if (l.v147 == -1_i64) { 152 } else { 153 });
        }
        152 => {
            l.v147 = l.v68;
            l.v173 = l.v176;
            l.v79 = l.v186;
            return Some(156);
        }
        153 => {
            return Some(if (l.v68 > 0_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = free(&[l.v176]);
            l.v71 = (l.v166 as f64);
            return Some(155);
        }
        155 => {
            l.v79 = l.v69;
            return Some(156);
        }
        156 => {
            l.v80 = l.v163;
            return Some(if (l.v70 == -1_i64) { 157 } else { 158 });
        }
        157 => {
            l.v70 = l.v178;
            let _ = ((l.v174.wrapping_add(0_i64)), l.v177);
            l.v81 = l.v187;
            return Some(161);
        }
        158 => {
            return Some(if (l.v178 > 0_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = free(&[l.v177]);
            l.v71 = (l.v166 as f64);
            l.v80 = l.v163;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part4(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v81 = l.v175;
            return Some(161);
        }
        161 => {
            return Some(if ((l.v189 & 1_i64) != 0_i64) { 162 } else { 163 });
        }
        162 => {
            l.v82 = (((l.v71 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(164);
        }
        163 => {
            l.v82 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(164);
        }
        164 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v7 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v80);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v7 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v147);
            let _ = ((l.v157.wrapping_add(0_i64)), l.v173);
            let _ = ((l.v157.wrapping_add(1_i64)), l.v79);
            l.v166 = l.v70;
            let _ = ((l.v157.wrapping_add(2_i64)), l.v70);
            l.v158 = (l.v174.wrapping_add(0_i64));
            l.v159 = l.v81;
            l.v160 = (((l.v82 as i64).wrapping_add((l.v164 as i64))) as f64);
            return Some(if ((l.a2.wrapping_add(1816_i64)) != -1_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = sub_90a510(&[(l.a2.wrapping_add(1824_i64)), (l.a2.wrapping_add(1832_i64))]);
            return Some(166);
        }
        166 => {
            let _ = sub_908990(&[l.v179, 0_i64]);
            l.v27 = l.v179;
            return Some(if ((l.v7 as i64) != 0_i64) { 167 } else { 168 });
        }
        167 => {
            let _ = free(&[l.v163]);
            return Some(168);
        }
        168 => {
            return Some(if (l.v147 > 0_i64) { 169 } else { 170 });
        }
        169 => {
            let _ = free(&[l.v173]);
            return Some(170);
        }
        170 => {
            return Some(if (l.v166 > 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = free(&[(l.v174.wrapping_add(0_i64))]);
            return Some(172);
        }
        172 => {
            return Some(if (l.v190 != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = free(&[l.v188]);
            return Some(174);
        }
        174 => {
            return Some(179);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(23);
        }
        177 => {
            return Some(178);
        }
        178 => {
            let _ = ((l.v181 as i64), (l.v168 as i64));
            let _ = (((l.v181 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, (l.v181 as i64)]);
            l.v153 = (0_i64 as i128);
            l.v27 = (0_i64.wrapping_add(2_i64));
            l.v25 = -1_i64;
            return Some(179);
        }
        179 => {
            return Some(if (0_i64 != 0_i64) { 180 } else { 181 });
        }
        180 => {
            let _ = free(&[l.v170]);
            return Some(181);
        }
        181 => {
            l.v83 = ((l.v171 as i64).wrapping_add(1_i64));
            l.v148 = (l.v171 as i64);
            return Some(if (((l.v171 as i64).wrapping_add(1_i64)) != 0_i64) { 182 } else { 189 });
        }
        182 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v84 = ((l.v171 as i64).wrapping_add(32_i64));
            return Some(183);
        }
        183 => {
            return Some(if ((l.v84.wrapping_sub(4_i64)) != 0_i64) { 184 } else { 185 });
        }
        184 => {
            let _ = free(&[(l.v84.wrapping_sub(3_i64))]);
            return Some(185);
        }
        185 => {
            return Some(if ((l.v84.wrapping_sub(1_i64)) != 0_i64) { 186 } else { 187 });
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v84 = (l.v84 as i64).wrapping_add(6_i64);
            l.v83 = (l.v83 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v83 != 0_i64) { 183 } else { 188 });
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(if ((l.v170.wrapping_add(16_i64)) != 0_i64) { 190 } else { 191 });
        }
        190 => {
            let _ = free(&[l.v148]);
            return Some(191);
        }
        191 => {
            l.v52 = (l.v168 as i64);
            return Some(140);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v52 = (l.v168 as i64);
            return Some(if (((((l.v172.wrapping_add(0_i64)) as u16) as i64).wrapping_sub(200_i64)) >= 100_i64) { 194 } else { 196 });
        }
        194 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v172);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v168 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v181 as i64), 0_i64, 0_i64]);
            l.v153 = ((l.v181 as i64) as i128);
            l.v27 = l.v182;
            l.v25 = -1_i64;
            return Some(179);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v73 = (sub_909b50(&[(l.v171 as i64), ((l.v171 as i64).wrapping_add(1_i64))]) as i8);
            l.v75 = (l.a2.wrapping_add(1816_i64));
            return Some(if ((l.v75 == -1_i64) || (((l.v73 as i64) & 1_i64) == 0_i64)) { 197 } else { 202 });
        }
        197 => {
            return Some(if (l.v75 != -1_i64) { 198 } else { 201 });
        }
        198 => {
            l.v78 = sub_1842010(&[(l.a2.wrapping_add(1824_i64)), (l.a2.wrapping_add(1832_i64))]);
            return Some(if ((l.v78 != 0_i64) && ((((l.v78 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v78 & 3_i64) != 0_i64))) { 199 } else { 200 });
        }
        199 => {
            let _ = (l.v78.wrapping_sub(1_i64));
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part5(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18358f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f17f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9019a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(214);
        }
        202 => {
            l.v154 = ((l.v74 as i64) as f64);
            let _ = sub_9097f0(&[0_i64, (l.v171 as i64), ((l.v171 as i64).wrapping_add(1_i64))]);
            l.v76 = (0_i64 as i128);
            l.v77 = (l.v157.wrapping_add(0_i64));
            return Some(if (((l.v170.wrapping_add(8_i64)).wrapping_sub(67108865_i64)) >= -67108864_i64) { 203 } else { 208 });
        }
        203 => {
            return Some(if (((0_i64.wrapping_add(0_i64)) != -1_i64) || (((0_i64.wrapping_add(3_i64)) != -1_i64) || ((l.v154 as i64) > ((0.0_f64).to_bits() as i64)))) { 204 } else { 207 });
        }
        204 => {
            let _ = (l.v174, (0_i64.wrapping_add(2_i64)));
            l.v163 = (l.v157.wrapping_add(1_i64));
            l.s2 = (0_i64.wrapping_add(1_i64));
            l.v86 = sub_18358f0(&[(l.a2.wrapping_add(1824_i64)), (l.a2.wrapping_add(1832_i64))]);
            return Some(if (l.v86 != 0_i64) { 205 } else { 206 });
        }
        205 => {
            let _ = sub_90ab20(&[l.v86, l.v87]);
            return Some(206);
        }
        206 => {
            l.v88 = (l.a2.wrapping_add(1824_i64));
            l.v89 = ((l.a2.wrapping_add(1832_i64)) as u64);
            let _ = sub_5f17f0(&[0_i64, (l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(368_i64))]);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v76 as i64));
            let _ = ((l.v157.wrapping_add(0_i64)), l.s2);
            let _ = ((l.v157.wrapping_add(1_i64)), l.v174);
            l.v158 = l.v77;
            l.v159 = l.v163;
            l.v160 = (((l.v164 as i64).wrapping_add(((l.v154 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))) as f64);
            let _ = sub_90a510(&[l.v88, (l.v89 as i64)]);
            let _ = sub_90ab80(&[0_i64]);
            return Some(207);
        }
        207 => {
            return Some(213);
        }
        208 => {
            return Some(if (((0_i64.wrapping_add(3_i64)).wrapping_sub(1_i64)) <= -3_i64) { 209 } else { 210 });
        }
        209 => {
            let _ = free(&[(l.v157.wrapping_add(0_i64))]);
            return Some(210);
        }
        210 => {
            return Some(if (((l.v76 as i64).wrapping_sub(1_i64)) <= -3_i64) { 211 } else { 212 });
        }
        211 => {
            let _ = free(&[((l.v76 as i64).wrapping_add(1_i64))]);
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v25 = 0_i64;
            l.v153 = (l.v170 as i128);
            l.v27 = (l.v170.wrapping_add(16_i64));
            l.v180 = ((l.v171 as i64) as i128);
            return Some(if ((l.a2.wrapping_add(1944_i64)) != 0_i64) { 215 } else { 216 });
        }
        215 => {
            let _ = free(&[(l.a2.wrapping_add(1952_i64))]);
            return Some(216);
        }
        216 => {
            l.v85 = (l.a2.wrapping_add(1840_i64));
            return Some(if (l.v85 != -1_i64) { 217 } else { 227 });
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if (l.v85 != 0_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = free(&[(l.a2.wrapping_add(1848_i64))]);
            return Some(220);
        }
        220 => {
            return Some(if ((l.a2.wrapping_add(1864_i64)) > 0_i64) { 221 } else { 222 });
        }
        221 => {
            let _ = free(&[(l.a2.wrapping_add(1872_i64))]);
            return Some(222);
        }
        222 => {
            return Some(if ((l.a2.wrapping_add(1888_i64)) > 0_i64) { 223 } else { 224 });
        }
        223 => {
            let _ = free(&[(l.a2.wrapping_add(1896_i64))]);
            return Some(224);
        }
        224 => {
            return Some(if ((l.a2.wrapping_add(1920_i64)) != 0_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = free(&[(l.a2.wrapping_add(1928_i64))]);
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = ((l.a2.wrapping_add(1968_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(1816_i64)) > 0_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = free(&[(l.a2.wrapping_add(1824_i64))]);
            return Some(230);
        }
        230 => {
            l.v91 = ((l.v180 as i64).wrapping_add(1_i64));
            l.v90 = (l.v180 as i64);
            let _ = (l.v150, 1_i64);
            return Some(if (l.v25 == -2_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(136);
        }
        232 => {
            return Some(233);
        }
        233 => {
            let _ = sub_9019a0(&[l.v52]);
            return Some(if (l.v25 != -1_i64) { 234 } else { 246 });
        }
        234 => {
            return Some(if (l.v91 != 0_i64) { 235 } else { 242 });
        }
        235 => {
            l.v93 = (l.v90.wrapping_add(4_i64));
            return Some(236);
        }
        236 => {
            return Some(if ((l.v93.wrapping_sub(4_i64)) != 0_i64) { 237 } else { 238 });
        }
        237 => {
            let _ = free(&[(l.v93.wrapping_sub(3_i64))]);
            return Some(238);
        }
        238 => {
            return Some(if ((l.v93.wrapping_sub(1_i64)) != 0_i64) { 239 } else { 240 });
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part6(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v93 = (l.v93 as i64).wrapping_add(6_i64);
            l.v91 = (l.v91 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v91 != 0_i64) { 236 } else { 241 });
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(if (l.v27 != 0_i64) { 243 } else { 244 });
        }
        243 => {
            let _ = free(&[l.v90]);
            return Some(244);
        }
        244 => {
            l.v28 = 0_i64;
            l.v27 = ((l.v153 as i64).wrapping_add(1_i64));
            l.v26 = (l.v153 as i64);
            return Some(418);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v3 = l.v165;
            l.v26 = ((l.v153 as i64).wrapping_add(1_i64));
            l.v25 = (l.v153 as i64);
            return Some(if ((l.v27 < 5_i64) || (bcmp(&[0_i64, ((l.v153 as i64).wrapping_add(1_i64)), 5_i64]) != 0_i64)) { 247 } else { 249 });
        }
        247 => {
            return Some(273);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(if ((l.v27.wrapping_sub(5_i64)) <= 3_i64) { 250 } else { 254 });
        }
        250 => {
            return Some(if (l.v27 != 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(273);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(258);
        }
        254 => {
            return Some(if ((((l.v153 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)) < -64_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(273);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v102 = ((((l.v153 as i64).wrapping_add(1_i64)).wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v102 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v104 = (((((l.v153 as i64).wrapping_add(1_i64)).wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v104 as i64) <= 9_i64) { 259 } else { 272 });
        }
        259 => {
            l.v105 = (((((l.v153 as i64).wrapping_add(1_i64)).wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v105 as i64) <= 9_i64) { 260 } else { 271 });
        }
        260 => {
            l.v106 = (((l.v105 as i64).wrapping_add((10_i64.wrapping_mul((l.v104 as i64))))) as i16);
            return Some(if ((l.v102 as i64) == 43_i64) { 261 } else { 267 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if ((((l.v106 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v106 as i64) != 408_i64) && ((l.v106 as i64) != 429_i64))) { 263 } else { 265 });
        }
        263 => {
            l.v28 = 1_i64;
            return Some(418);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(273);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v107 = (((((l.v153 as i64).wrapping_add(1_i64)).wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v107 as i64) <= 9_i64) { 268 } else { 270 });
        }
        268 => {
            l.v106 = (((l.v107 as i64).wrapping_add((10_i64.wrapping_mul((l.v106 as i64))))) as i16);
            return Some(262);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if ((l.v153 as i64) != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[((l.v153 as i64).wrapping_add(1_i64))]);
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(if ((l.a2.wrapping_add(244_i64)) != 0_i64) { 277 } else { 281 });
        }
        277 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v94 = ((l.a2.wrapping_add(48_i64)) as u64);
            l.v95 = ((l.a2.wrapping_add(264_i64)) as u64);
            l.v96 = ((if ((l.v95 as i64) < (l.v94 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v97 = (((l.v95 as i64).wrapping_sub((l.v94 as i64))) as u64);
            return Some(if (((l.v96 as i64) != 0_i64) || ({ let _ = ({ l.v98 = (l.a2.wrapping_add(256_i64)); (l.v98 as i64) }); (bcmp(&[(l.a2.wrapping_add(40_i64)), l.v98, (l.a2.wrapping_add(48_i64))]) != 0_i64) })) { 278 } else { 279 });
        }
        278 => {
            let _ = ((l.a2.wrapping_add(272_i64)), -1_i64);
            return Some(280);
        }
        279 => {
            let _ = (0_i64, (l.v98.wrapping_add((l.v94 as i64))));
            let _ = (l.v170, (l.v97 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a2.wrapping_add(56_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.a2.wrapping_add(272_i64)), 0_i64, 0_i64]);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part7(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90abc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ae80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(282);
        }
        281 => {
            let _ = ((l.a2.wrapping_add(272_i64)), -1_i64);
            return Some(282);
        }
        282 => {
            let _ = ((l.a2.wrapping_add(296_i64)), (l.a2.wrapping_add(224_i64)));
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a2.wrapping_add(352_i64)), 0_i64);
            return Some(283);
        }
        283 => {
            return Some(if true { 284 } else { 411 });
        }
        284 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(1816_i64)), 0_i64);
            return Some(285);
        }
        285 => {
            let _ = sub_90abc0(&[0_i64, (l.a2.wrapping_add(360_i64)), l.v3]);
            l.v125 = ((0_i64.wrapping_add(0_i64)) as i32);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 2_i64) { 286 } else { 288 });
        }
        286 => {
            let _ = (l.v167, 2_i64);
            l.result = (5_i64 as i8);
            return Some(422);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v184 = (0_i64.wrapping_add(3_i64));
            l.v183 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(1816_i64)) == 3_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_132c610(&[(l.a2.wrapping_add(392_i64))]);
            return Some(290);
        }
        290 => {
            return Some(if ((l.v125 as i64) != 1_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(411);
        }
        292 => {
            return Some(293);
        }
        293 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 1_i64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = ((l.a2.wrapping_add(304_i64)), (l.v183 as i64));
            let _ = ((l.a2.wrapping_add(320_i64)), l.v184);
            return Some(if ((l.a2.wrapping_add(272_i64)) != -1_i64) { 294 } else { 325 });
        }
        294 => {
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.a2.wrapping_add(360_i64)), (l.a2.wrapping_add(280_i64)));
            let _ = ((l.a2.wrapping_add(1816_i64)), 0_i64);
            return Some(295);
        }
        295 => {
            let _ = sub_90abc0(&[l.v194, (l.a2.wrapping_add(360_i64)), l.v3]);
            return Some(if ((((l.v194.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 296 } else { 298 });
        }
        296 => {
            let _ = (l.v167, 2_i64);
            l.result = (7_i64 as i8);
            return Some(422);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v126 = (l.v194 as i128);
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v194.wrapping_add(2_i64)));
            let _ = (l.a2, (l.v126 as i64));
            return Some(if ((l.a2.wrapping_add(1816_i64)) == 3_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = sub_132c610(&[(l.a2.wrapping_add(392_i64))]);
            return Some(300);
        }
        300 => {
            l.v127 = (l.a2.wrapping_add(8_i64));
            return Some(if (l.a2 == 0_i64) { 301 } else { 322 });
        }
        301 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a2.wrapping_add(376_i64)), (l.a2.wrapping_add(24_i64)));
            let _ = ((l.a2.wrapping_add(360_i64)), l.v127);
            return Some(if ((l.a2.wrapping_add(245_i64)) != 0_i64) { 302 } else { 311 });
        }
        302 => {
            l.v144 = ((l.a2.wrapping_add(368_i64)) as i128);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v144 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), 0_i64);
            return Some(303);
        }
        303 => {
            let _ = sub_90ae80(&[(l.a2.wrapping_add(384_i64))]);
            l.v25 = (l.a2.wrapping_add(360_i64));
            l.v26 = (l.a2.wrapping_add(368_i64));
            l.v27 = (l.a2.wrapping_add(376_i64));
            return Some(if ((l.a2 != 0_i64) && ((l.a2.wrapping_add(8_i64)) != 0_i64)) { 304 } else { 305 });
        }
        304 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(305);
        }
        305 => {
            l.v28 = 0_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 306 } else { 310 });
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if ((l.a2.wrapping_add(304_i64)) != 0_i64) { 308 } else { 309 });
        }
        308 => {
            let _ = free(&[(l.a2.wrapping_add(312_i64))]);
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(315);
        }
        311 => {
            l.v25 = (l.a2.wrapping_add(360_i64));
            l.v26 = (l.a2.wrapping_add(368_i64));
            l.v27 = (l.a2.wrapping_add(376_i64));
            l.v28 = 0_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(307);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(272_i64)) <= 0_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(418);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part8(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = free(&[(l.a2.wrapping_add(280_i64))]);
            return Some(418);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if (l.v127 != 0_i64) { 323 } else { 324 });
        }
        323 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            // field: Geometry::flags (u32 @ +352)
            l.v128 = ((l.a2.wrapping_add(352_i64)) as u32);
            return Some(if ((l.v128 as i64) >= (l.a2.wrapping_add(240_i64))) { 326 } else { 332 });
        }
        326 => {
            l.v26 = (l.a2.wrapping_add(312_i64));
            l.v27 = (l.a2.wrapping_add(320_i64));
            return Some(327);
        }
        327 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v25 = (l.a2.wrapping_add(304_i64));
            l.v28 = 1_i64;
            return Some(if ((l.a2.wrapping_add(356_i64)) != 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(307);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(316);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v152 = (l.a2.wrapping_add(320_i64));
            return Some(if (l.v152 >= 5_i64) { 333 } else { 359 });
        }
        333 => {
            l.v129 = (l.a2.wrapping_add(312_i64));
            return Some(if (bcmp(&[0_i64, l.v129, 5_i64]) == 0_i64) { 334 } else { 358 });
        }
        334 => {
            return Some(if ((l.v152.wrapping_sub(5_i64)) <= 3_i64) { 335 } else { 339 });
        }
        335 => {
            return Some(if (l.v152 != 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(360);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(343);
        }
        339 => {
            return Some(if ((l.v129.wrapping_add(8_i64)) < -64_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(360);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v137 = ((l.v129.wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v137 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v139 = (((l.v129.wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v139 as i64) > 9_i64) { 344 } else { 346 });
        }
        344 => {
            return Some(360);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v140 = (((l.v129.wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v140 as i64) > 9_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(360);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v141 = (((l.v140 as i64).wrapping_add((10_i64.wrapping_mul((l.v139 as i64))))) as i16);
            return Some(if ((l.v137 as i64) != 43_i64) { 350 } else { 354 });
        }
        350 => {
            l.v142 = (((l.v129.wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v142 as i64) > 9_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(360);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v141 = (((l.v142 as i64).wrapping_add((10_i64.wrapping_mul((l.v141 as i64))))) as i16);
            return Some(354);
        }
        354 => {
            return Some(if ((((l.v141 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v141 as i64) != 429_i64) && ((l.v141 as i64) != 408_i64))) { 355 } else { 357 });
        }
        355 => {
            l.v26 = l.v129;
            l.v27 = l.v152;
            return Some(327);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part9(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.a2.wrapping_add(352_i64)), ((l.v128 as i64).wrapping_add(1_i64)));
            return Some(if (0_i64 > 1_i64) { 361 } else { 370 });
        }
        361 => {
            l.v130 = ((l.a2.wrapping_add(296_i64)) as f64);
            l.v131 = 0_i64;
            return Some(if ((l.v130 as i64) >= ((0.0_f64).to_bits() as i64)) { 362 } else { 363 });
        }
        362 => {
            l.v131 = (l.v130 as i64);
            return Some(363);
        }
        363 => {
            l.v132 = -1_i64;
            return Some(if ((l.v130 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 364 } else { 365 });
        }
        364 => {
            l.v132 = l.v131;
            return Some(365);
        }
        365 => {
            l.v179 = l.v132;
            // field: Geometry::flags (u32 @ +352)
            let _ = (0_i64, (l.a2.wrapping_add(352_i64)));
            let _ = (l.v170, 0_i64);
            let _ = ((l.v170.wrapping_add(8_i64)), (l.a2.wrapping_add(240_i64)));
            let _ = ((l.v170.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v171 as i64), l.v179);
            let _ = (((l.v171 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v172.wrapping_add(0_i64)), (l.a2.wrapping_add(248_i64)));
            let _ = ((l.v172.wrapping_add(1_i64)), 0_i64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            let _ = ((l.v172.wrapping_add(2_i64)), (l.a2.wrapping_add(304_i64)));
            let _ = ((l.v172.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v157.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            l.v161 = 0_i64;
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 18_i64);
            let _ = ((l.v157.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v157.wrapping_add(1_i64)), (0_i64.wrapping_add(7_i64)));
            let _ = ((l.v160 as i64), 1378684502017_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = (0_i64, 0_i64);
            return Some(367);
        }
        367 => {
            l.v134 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 368 } else { 369 });
        }
        368 => {
            l.v134 = 0_i64;
            return Some(369);
        }
        369 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v134, 0_i64]); 0_i64 });
            return Some(370);
        }
        370 => {
            l.v135 = (fmax(&[(l.a2.wrapping_add(296_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v136 = (0_i64 as u64);
            return Some(if ((l.v135 as i64) >= ((0.0_f64).to_bits() as i64)) { 371 } else { 372 });
        }
        371 => {
            l.v136 = ((l.v135 as i64) as u64);
            return Some(372);
        }
        372 => {
            l.v16 = (-1_i64 as u64);
            return Some(if ((l.v135 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 373 } else { 374 });
        }
        373 => {
            l.v16 = ((l.v136 as i64) as u64);
            return Some(374);
        }
        374 => {
            let _ = ((l.a2.wrapping_add(360_i64)), (l.v16 as i64));
            l.v11 = (l.a2.wrapping_add(472_i64));
            let _ = ((l.a2.wrapping_add(472_i64)), 0_i64);
            return Some(375);
        }
        375 => {
            l.v108 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v16 as i64).wrapping_div(_d) } }) as u64);
            l.v109 = sub_18308d0(&[1_i64]);
            l.v111 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v16 as i64).wrapping_rem(_d) } }) as u64);
            let _ = (0_i64, (if ((l.v16 as i64) != (1000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v16 as i64).wrapping_div(_d) } })))) { 1_i64 } else { 0_i64 }));
            let _ = (0_i64, (if ((l.v16 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (((l.v16 as i64).wrapping_sub(946080000000_i64)) >= 1000_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = (0_i64, (if ((l.v16 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(377);
        }
        377 => {
            l.v114 = 946080000_i64;
            return Some(if (!(0_i64 != 0_i64)) { 378 } else { 379 });
        }
        378 => {
            l.v114 = (l.v108 as i64);
            return Some(379);
        }
        379 => {
            l.v115 = ((if (l.v109).overflowing_add(l.v114).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v116 = (l.v109.wrapping_add(l.v114));
            return Some(if ((l.v115 as i64) != 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(381);
        }
        381 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, 0_i64, 946080000999_i64, 0_i64]);
            return Some(382);
        }
        382 => {
            l.v117 = (0_i64 as i32);
            return Some(if (!(0_i64 != 0_i64)) { 383 } else { 384 });
        }
        383 => {
            l.v117 = ((1000000_i64.wrapping_mul((l.v111 as i64))) as i32);
            return Some(384);
        }
        384 => {
            l.v118 = (((l.v110 as i64).wrapping_add((l.v117 as i64))) as u32);
            return Some(if ((l.v118 as i64) >= 1000000000_i64) { 385 } else { 389 });
        }
        385 => {
            l.v115 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v115 as i64) != 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(381);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v118 = ((l.v118 as i64).wrapping_sub(1000000000_i64) as u32);
            return Some(389);
        }
        389 => {
            l.v119 = sub_19c3080(&[0_i64]);
            l.v123 = (l.v120.wrapping_add(720_i64));
            return Some(if ((l.v119 & 1_i64) != 0_i64) { 390 } else { 391 });
        }
        390 => {
            l.v123 = (l.v120.wrapping_add(968_i64));
            return Some(391);
        }
        391 => {
            return Some(if (l.v123 == -1_i64) { 392 } else { 393 });
        }
        392 => {
            let _ = sub_172730(&[0_i64, 115_i64, 0_i64, l.v123, l.v121, l.v122]);
            return Some(393);
        }
        393 => {
            let _ = ((l.a2.wrapping_add(368_i64)), l.v119);
            let _ = ((l.a2.wrapping_add(376_i64)), l.v120);
            let _ = ((l.a2.wrapping_add(384_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(456_i64)), l.v116);
            let _ = ((l.a2.wrapping_add(464_i64)), (l.v118 as i64));
            l.v3 = l.v165;
            return Some(394);
        }
        394 => {
            return Some(if (sub_19d1480(&[(l.a2.wrapping_add(368_i64))]) != 0_i64) { 395 } else { 397 });
        }
        395 => {
            let _ = (l.v11, 3_i64);
            let _ = (l.v167, 2_i64);
            l.result = (9_i64 as i8);
            return Some(422);
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = sub_19d3120(&[(l.a2.wrapping_add(368_i64))]);
            return Some(if ((l.a2.wrapping_add(368_i64)) != 0_i64) { 398 } else { 401 });
        }
        398 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(376_i64))]) == 0_i64) { 399 } else { 400 });
        }
        399 => {
            let _ = sub_19bfb10(&[(l.a2.wrapping_add(376_i64))]);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part10(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ae80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(404);
        }
        401 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(376_i64))]) == 0_i64) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_19bf9c0(&[(l.a2.wrapping_add(376_i64))]);
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if ((l.a2.wrapping_add(384_i64)) != 0_i64) { 405 } else { 408 });
        }
        405 => {
            l.v124 = (l.a2.wrapping_add(424_i64));
            return Some(if (l.v124 != 0_i64) { 406 } else { 407 });
        }
        406 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (l.a2.wrapping_add(432_i64));
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            let _ = ((l.a2.wrapping_add(472_i64)), 1_i64);
            // field: Geometry::vertices (Vec<GeometryVertex> @ +232)
            let _ = ((l.a2.wrapping_add(296_i64)), ((l.a2.wrapping_add(232_i64)).wrapping_mul((l.a2.wrapping_add(296_i64)))));
            return Some(if ((l.a2.wrapping_add(304_i64)) != 0_i64) { 409 } else { 410 });
        }
        409 => {
            let _ = free(&[(l.a2.wrapping_add(312_i64))]);
            return Some(410);
        }
        410 => {
            // field: Geometry::double_sided (bool @ +356)
            let _ = ((l.a2.wrapping_add(356_i64)), 0_i64);
            return Some(283);
        }
        411 => {
            let _ = ((l.a2.wrapping_add(376_i64)), l.v184);
            let _ = ((l.a2.wrapping_add(360_i64)), (l.v183 as i64));
            return Some(if ((l.a2.wrapping_add(245_i64)) != 0_i64) { 412 } else { 414 });
        }
        412 => {
            l.v143 = ((l.a2.wrapping_add(368_i64)) as i128);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v143 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), 0_i64);
            return Some(413);
        }
        413 => {
            let _ = sub_90ae80(&[(l.a2.wrapping_add(384_i64))]);
            return Some(414);
        }
        414 => {
            l.v25 = (l.a2.wrapping_add(360_i64));
            l.v26 = (l.a2.wrapping_add(368_i64));
            l.v27 = (l.a2.wrapping_add(376_i64));
            l.v28 = 0_i64;
            return Some(if ((l.a2.wrapping_add(272_i64)) > 0_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(320);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(if ((l.a2.wrapping_add(248_i64)) != 0_i64) { 419 } else { 420 });
        }
        419 => {
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = free(&[(l.a2.wrapping_add(256_i64))]);
            return Some(420);
        }
        420 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = sub_901a60(&[(l.a2.wrapping_add(32_i64))]);
            return Some(421);
        }
        421 => {
            l.v145 = l.v167;
            let _ = (l.v167, l.v28);
            let _ = ((l.v145.wrapping_add(1_i64)), l.v25);
            let _ = ((l.v145.wrapping_add(2_i64)), l.v26);
            let _ = ((l.v145.wrapping_add(3_i64)), l.v27);
            l.result = (1_i64 as i8);
            return Some(422);
        }
        422 => {
            let _ = ((l.a2.wrapping_add(357_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(425);
        }
        425 => {
            return Some(53);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(if (((l.a2.wrapping_add(376_i64)) & 1_i64) != 0_i64) { 428 } else { 429 });
        }
        428 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(429);
        }
        429 => {
            l.v12 = (l.a2.wrapping_add(360_i64));
            l.v13 = ((l.a2.wrapping_add(368_i64)) as u64);
            return Some(59);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v14 = (l.a2.wrapping_add(1970_i64));
            l.v15 = (l.a2.wrapping_add(360_i64));
            return Some(if ((l.a2.wrapping_add(1970_i64)) == 0_i64) { 432 } else { 434 });
        }
        432 => {
            l.v164 = (l.v193 as f64);
            l.v17 = (l.a2.wrapping_add(1800_i64));
            l.v18 = (l.a2.wrapping_add(1808_i64));
            return Some(80);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(if ((l.a2.wrapping_add(1970_i64)) != 3_i64) { 435 } else { 436 });
        }
        435 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(436);
        }
        436 => {
            return Some(134);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(285);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x902200 | source=crates/kr-assets/src/cache.rs:358 | blocks=440..454
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_902200_part11(l: &mut Locals902200, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(413);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(295);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(303);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v11 = (l.a2.wrapping_add(472_i64));
            return Some(if ((l.a2.wrapping_add(472_i64)) == 0_i64) { 447 } else { 449 });
        }
        447 => {
            l.v16 = ((l.a2.wrapping_add(360_i64)) as u64);
            return Some(375);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(if ((l.a2.wrapping_add(472_i64)) != 3_i64) { 450 } else { 451 });
        }
        450 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(451);
        }
        451 => {
            return Some(394);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x902200 | size=7502B | source=crates/kr-assets/src/cache.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_902200(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals902200 {
        a1,
        a2,
        a3,
        result: 0_i8,
        s2: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i8,
        v104: 0_u32,
        v105: 0_u32,
        v106: 0_i16,
        v107: 0_u32,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_u64,
        v114: 0_i64,
        v115: false,
        v116: 0_i64,
        v117: 0_i32,
        v118: 0_u32,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i32,
        v126: 0_i128,
        v127: 0_i64,
        v128: 0_u32,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0.0_f64,
        v131: 0_i64,
        v132: 0_i64,
        v134: 0_i64,
        v135: 0.0_f64,
        v136: 0_u64,
        v137: 0_i8,
        v139: 0_u32,
        v14: 0_i64,
        v140: 0_u32,
        v141: 0_i16,
        v142: 0_u32,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0.0_f64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0.0_f64,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0.0_f64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0.0_f64,
        v161: 0_i64,
        v163: 0_i64,
        v164: 0.0_f64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i128,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i128,
        v184: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0.0_f64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0.0_f64,
        v72: 0_i64,
        v73: 0_i8,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0.0_f64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0.0_f64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_u64,
        v96: false,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_902200_part0(&mut l, _pc),
            1 => sub_902200_part1(&mut l, _pc),
            2 => sub_902200_part2(&mut l, _pc),
            3 => sub_902200_part3(&mut l, _pc),
            4 => sub_902200_part4(&mut l, _pc),
            5 => sub_902200_part5(&mut l, _pc),
            6 => sub_902200_part6(&mut l, _pc),
            7 => sub_902200_part7(&mut l, _pc),
            8 => sub_902200_part8(&mut l, _pc),
            9 => sub_902200_part9(&mut l, _pc),
            10 => sub_902200_part10(&mut l, _pc),
            11 => sub_902200_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=448 | chunks=12
#[allow(dead_code)]
struct Locals9BB9F0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: i128,
    result: i8,
    s2: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i8,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: u64,
    v11: i64,
    v111: i64,
    v112: bool,
    v113: i64,
    v114: i32,
    v115: u32,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i32,
    v122: i128,
    v123: i64,
    v124: i64,
    v125: u32,
    v126: i64,
    v127: f64,
    v128: i64,
    v129: i64,
    v13: i128,
    v131: i64,
    v132: f64,
    v133: u64,
    v134: i8,
    v136: u32,
    v137: u32,
    v138: i16,
    v139: u32,
    v14: i128,
    v140: i128,
    v141: i128,
    v142: i64,
    v143: i128,
    v144: f64,
    v146: f64,
    v147: f64,
    v148: f64,
    v149: i64,
    v15: f64,
    v150: i64,
    v151: i64,
    v152: u64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: u64,
    v167: i64,
    v168: i128,
    v169: i64,
    v17: i64,
    v170: f64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i64,
    v182: i128,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i128,
    v192: i64,
    v194: i128,
    v195: i128,
    v196: i128,
    v197: i64,
    v198: i64,
    v199: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v21: i64,
    v22: u64,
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
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: f64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i64,
    v58: i64,
    v59: i128,
    v60: i64,
    v61: i8,
    v62: i64,
    v63: i128,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: f64,
    v70: u64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: u64,
    v76: bool,
    v77: u64,
    v78: i64,
    v79: i8,
    v8: i64,
    v80: f64,
    v81: i64,
    v82: i128,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: f64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part0(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v56;
            // _BOOL8 v109;
            // _BOOL8 v110;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // _BOOL8 v135;
            // __m256i ptr;
            // __m256i v159;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v193;
            l.v8 = l.a2;
            return Some(if ((l.a1.wrapping_add(2016_i64)) != 0_i64) { 1 } else { 38 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(2016_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.a3 = (l.a1.wrapping_add(397_i64));
            l.v10 = (l.a1.wrapping_add(397_i64));
            l.a4 = (l.a1.wrapping_add(40_i64));
            l.v171 = (l.a1.wrapping_add(40_i64));
            return Some(match l.v10 {
                0_i64 => 5, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 7, /* serde enum PrefabGen::Geo */
                2_i64 => 9, /* serde enum PrefabGen::LoadObj */
                3_i64 => 11, /* serde enum PrefabGen::Sprite */
                4_i64 => 15, /* serde enum PrefabGen::Unknown */
                5_i64 => 22, /* unrecovered variant at 0x9bb9f0 */
                6_i64 => 24, /* unrecovered variant at 0x9bb9f0 */
                7_i64 => 26, /* unrecovered variant at 0x9bb9f0 */
                8_i64 => 28, /* unrecovered variant at 0x9bb9f0 */
                9_i64 => 30, /* unrecovered variant at 0x9bb9f0 */
                _ => 37, /* unrecovered default arm at 0x9bb9f0 */
            });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v155 = (l.a1.wrapping_add(397_i64));
            l.v11 = (l.a1.wrapping_add(248_i64));
            // field: Geometry::indices (Vec<u32> @ +256)
            l.v12 = ((l.a1.wrapping_add(256_i64)) as u64);
            return Some(39);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(447);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(116);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v155 = (l.a1.wrapping_add(397_i64));
            return Some(if (((l.a1.wrapping_add(416_i64)) & 1_i64) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(13);
        }
        13 => {
            l.v21 = (l.a1.wrapping_add(400_i64));
            l.v22 = ((l.a1.wrapping_add(408_i64)) as u64);
            return Some(82);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v31 = (l.a1.wrapping_add(2010_i64));
            l.v32 = (l.a1.wrapping_add(400_i64));
            l.v33 = (l.v179 as i64);
            l.v155 = (l.a1.wrapping_add(397_i64));
            return Some(if ((l.a1.wrapping_add(2010_i64)) == 0_i64) { 16 } else { 18 });
        }
        16 => {
            l.v35 = (l.a1.wrapping_add(1840_i64));
            l.v36 = (l.a1.wrapping_add(1848_i64));
            return Some(96);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if ((l.a1.wrapping_add(2010_i64)) != 3_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(20);
        }
        20 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v155 = (l.a1.wrapping_add(397_i64));
            return Some(285);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(414);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v155 = (l.a1.wrapping_add(397_i64));
            return Some(295);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(303);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v155 = (l.a1.wrapping_add(397_i64));
            l.v30 = (l.a1.wrapping_add(512_i64));
            return Some(if ((l.a1.wrapping_add(512_i64)) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v34 = ((l.a1.wrapping_add(400_i64)) as u64);
            return Some(376);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if ((l.a1.wrapping_add(512_i64)) != 3_i64) { 34 } else { 35 });
        }
        34 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(35);
        }
        35 => {
            return Some(395);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v11 = (l.a1.wrapping_add(24_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v12 = ((l.a1.wrapping_add(32_i64)) as u64);
            let _ = ((l.v162.wrapping_add(8_i64)), 0_i64);
            l.v163 = 1103806595078_i64;
            l.v191 = (0_i64 as i128);
            let _ = (l.v192, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            l.v194 = ((l.v160 as i64) as i128);
            l.v195 = ((l.v161 as i64) as i128);
            l.v196 = (l.v162 as i128);
            l.v197 = 4611686018427387904_i64;
            l.v198 = 1103806595078_i64;
            let _ = ((l.a1.wrapping_add(248_i64)), l.v11);
            // field: Geometry::indices (Vec<u32> @ +256)
            let _ = ((l.a1.wrapping_add(256_i64)), (l.v12 as i64));
            l.a8 = (l.v192 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.a1.wrapping_add(264_i64)), (l.v191 as i64));
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.a1.wrapping_add(280_i64)), (l.a8 as i64));
            let _ = ((l.a1.wrapping_add(296_i64)), (l.v13 as i64));
            let _ = ((l.a1.wrapping_add(312_i64)), (l.v14 as i64));
            // field: Geometry::morph_targets (Vec<MorphTarget> @ +328)
            let _ = ((l.a1.wrapping_add(328_i64)), (l.v194 as i64));
            let _ = ((l.a1.wrapping_add(344_i64)), (l.v195 as i64));
            l.a7 = ((l.v196 as i64) as f64);
            let _ = ((l.a1.wrapping_add(360_i64)), (l.v196 as i64));
            let _ = ((l.a1.wrapping_add(376_i64)), l.v197);
            let _ = ((l.a1.wrapping_add(384_i64)), l.v198);
            l.v155 = (l.a1.wrapping_add(397_i64));
            let _ = ((l.a1.wrapping_add(397_i64)), 0_i64);
            l.v171 = (l.a1.wrapping_add(40_i64));
            return Some(39);
        }
        39 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(264_i64)), (l.a1.wrapping_add(368_i64)));
            let _ = ((l.a1.wrapping_add(272_i64)), (l.a1.wrapping_add(376_i64)));
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.a1.wrapping_add(280_i64)), (l.a1.wrapping_add(384_i64)));
            return Some(if (0_i64 != 0_i64) { 40 } else { 65 });
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part1(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_194040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 41 } else { 64 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if (0_i64 == -1_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(73);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (0_i64 >= 4096_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(73);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v15 = (sub_b68380(&[l.a1, l.a2, l.a3, l.a4, l.a5, l.a6, (l.a7 as i64), 0_i64]) as f64);
            return Some(if ((l.v12 as i64) != 0_i64) { 50 } else { 57 });
        }
        50 => {
            l.v146 = ((l.v15 as i64) as f64);
            l.v16 = malloc(&[0_i64]);
            return Some(if (l.v16 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(446);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v17 = l.v16;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v15 = ((l.v146 as i64) as f64);
            l.v18 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(59);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(62);
        }
        57 => {
            l.v17 = 1_i64;
            l.v18 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 58 } else { 61 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v19 = 0_i64;
            l.v20 = (32_i64.wrapping_mul(l.v18));
            let _ = ((0_i64.wrapping_add(l.v20)), (l.v15 as i64));
            let _ = ((l.v19.wrapping_add((l.v20.wrapping_add(8_i64)))), (l.v12 as i64));
            let _ = ((l.v19.wrapping_add((l.v20.wrapping_add(16_i64)))), l.v17);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v19.wrapping_add((l.v20.wrapping_add(24_i64)))), (l.v12 as i64));
            let _ = (0_i64, (l.v18.wrapping_add(1_i64)));
            return Some(73);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v147 = ((l.v15 as i64) as f64);
            let _ = sub_194040(&[]);
            l.v15 = ((l.v147 as i64) as f64);
            return Some(59);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(69);
        }
        65 => {
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(42);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (0_i64 != -1_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(46);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 74 } else { 78 });
        }
        74 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if ((l.v12 as i64) < 5_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(80);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(432);
        }
        78 => {
            return Some(if ((l.v12 as i64) < 5_i64) { 79 } else { 431 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part2(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_900500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9070e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_907360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9bd900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_905aa0(&[(0_i64.wrapping_add(72_i64)), l.a2, l.a3]);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_900500(&[(0_i64.wrapping_add(288_i64)), (0_i64.wrapping_add(72_i64)), 0_i64, 0_i64]);
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 81 } else { 275 });
        }
        81 => {
            l.v21 = (l.a1.wrapping_add(296_i64));
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v22 = ((l.a1.wrapping_add(304_i64)) as u64);
            let _ = ((l.a1.wrapping_add(400_i64)), l.v21);
            let _ = ((l.a1.wrapping_add(408_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(416_i64)), 0_i64);
            return Some(82);
        }
        82 => {
            return Some(if ((((sub_906540(&[0_i64, 0_i64, 0_i64]) ^ 1_i64) | (if ((l.v22 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) == 0_i64) && ((bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) || (((l.v22 as i64) != 7_i64) && (l.v21 == 3400000511170344040_i64)))) { 83 } else { 93 });
        }
        83 => {
            let _ = sub_906a10(&[0_i64, 0_i64, 0_i64]);
            l.v28 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 84 } else { 92 });
        }
        84 => {
            l.v29 = (0_i64.wrapping_add(1_i64));
            let _ = sub_1847e60(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v28 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = free(&[0_i64]);
            return Some(86);
        }
        86 => {
            l.v23 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 87 } else { 89 });
        }
        87 => {
            l.v24 = (0_i64.wrapping_add(2_i64));
            l.v25 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(416_i64)), 1_i64);
            l.v26 = 0_i64;
            return Some(419);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(if (((((0_i64.wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((0_i64.wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 90 } else { 91 });
        }
        90 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = ((l.a1.wrapping_add(416_i64)), 1_i64);
            return Some(if (((l.a1.wrapping_add(285_i64)) != 0_i64) && (sub_9070e0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]) != 0_i64)) { 94 } else { 274 });
        }
        94 => {
            l.v37 = (l.a1.wrapping_add(296_i64));
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v38 = ((l.a1.wrapping_add(304_i64)) as u64);
            return Some(if ((((sub_906540(&[0_i64, 0_i64, 0_i64]) ^ 1_i64) | (if ((l.v38 as i64) < 7_i64) { 1_i64 } else { 0_i64 })) != 0_i64) || ((bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) && (((l.v38 as i64) == 7_i64) || (l.v37 != 3400000511170344040_i64)))) { 95 } else { 273 });
        }
        95 => {
            l.v32 = (l.a1.wrapping_add(400_i64));
            l.v35 = (l.a1.wrapping_add(296_i64));
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v36 = (l.a1.wrapping_add(304_i64));
            let _ = ((l.a1.wrapping_add(1840_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(1848_i64)), l.v36);
            l.v31 = (l.a1.wrapping_add(2010_i64));
            let _ = ((l.a1.wrapping_add(2010_i64)), 0_i64);
            return Some(96);
        }
        96 => {
            let _ = ((l.a1.wrapping_add(2008_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(400_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(408_i64)), l.v36);
            let _ = sub_906a10(&[0_i64, 0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -1_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = ((l.a1.wrapping_add(1856_i64)), -1_i64);
            l.v43 = (l.a1.wrapping_add(1880_i64));
            l.v8 = l.a2;
            return Some(268);
        }
        98 => {
            l.v42 = l.v167;
            let _ = sub_18354c0(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = free(&[0_i64]);
            return Some(100);
        }
        100 => {
            let _ = ((l.a1.wrapping_add(1872_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(1856_i64)), 0_i64);
            l.v43 = (l.a1.wrapping_add(1880_i64));
            l.v8 = l.a2;
            return Some(if ((l.a1.wrapping_add(1856_i64)) != -1_i64) { 101 } else { 267 });
        }
        101 => {
            let _ = sub_907360(&[(0_i64.wrapping_add(1880_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1864_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1872_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(400_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(408_i64))]); 0_i64 })]);
            let _ = ((l.a1.wrapping_add(2008_i64)), 257_i64);
            l.v46 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((l.a1.wrapping_add(1880_i64)) == -1_i64) { 102 } else { 236 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = ((l.a1.wrapping_add(1984_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(1992_i64)), 8_i64);
            let _ = ((l.a1.wrapping_add(2000_i64)), 0_i64);
            l.v47 = 8_i64;
            l.v48 = 0_i64;
            return Some(104);
        }
        104 => {
            l.v59 = ((l.a1.wrapping_add(400_i64)) as i128);
            let _ = ((l.a1.wrapping_add(416_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(440_i64)), 0_i64);
            l.v33 = 72340172838076673_i64;
            let _ = ((l.a1.wrapping_add(456_i64)), 72340172838076673_i64);
            let _ = ((l.a1.wrapping_add(464_i64)), (l.v59 as i64));
            let _ = ((l.a1.wrapping_add(480_i64)), l.v47);
            let _ = ((l.a1.wrapping_add(488_i64)), l.v48);
            let _ = ((l.a1.wrapping_add(520_i64)), 0_i64);
            let _ = sub_9bd900(&[0_i64, (0_i64.wrapping_add(416_i64)), 0_i64, 0_i64]);
            l.v60 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 105 } else { 108 });
        }
        105 => {
            let _ = (l.v31, 3_i64);
            l.v61 = (4_i64 as i8);
            return Some(106);
        }
        106 => {
            let _ = (l.v155, (l.v61 as i64));
            l.v103 = (3_i64 as i8);
            l.result = (1_i64 as i8);
            return Some(429);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v157 = l.v32;
            l.v177 = l.v31;
            l.v62 = (0_i64.wrapping_add(1_i64));
            l.v63 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v199 = (0_i64 as i128);
            l.v200 = (0_i64.wrapping_add(2_i64));
            let _ = sub_132c610(&[(0_i64.wrapping_add(416_i64))]);
            return Some(if (l.v60 == -1_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = (((l.v143 as i64).wrapping_add(1_i64)), (l.v63 as i64));
            let _ = ((l.v143 as i64), l.v62);
            l.v23 = -1_i64;
            l.v24 = ((l.v63 as i64).wrapping_add(1_i64));
            return Some(216);
        }
        110 => {
            let _ = ((l.v169.wrapping_add(0_i64)), l.v200);
            l.v168 = ((l.v199 as i64) as i128);
            let _ = (0_i64, l.v60);
            let _ = (l.v167, l.v62);
            let _ = ((l.v167.wrapping_add(8_i64)), (l.v63 as i64));
            l.v148 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((((l.v169.wrapping_add(0_i64)) as u16) as i64) == 304_i64) { 111 } else { 144 });
        }
        111 => {
            return Some(if ((l.a1.wrapping_add(1880_i64)) == -1_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = ((l.v180 as i64), l.v32);
            let _ = (((l.v180 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v143 = (0_i64 as i128);
            l.v24 = (0_i64.wrapping_add(2_i64));
            l.v23 = -1_i64;
            return Some(143);
        }
        113 => {
            l.v190 = (l.a1.wrapping_add(1880_i64));
            let _ = ((l.a1.wrapping_add(2009_i64)), 0_i64);
            l.v187 = (l.a1.wrapping_add(1888_i64));
            l.v175 = (l.a1.wrapping_add(1904_i64));
            l.v174 = (l.a1.wrapping_add(1912_i64));
            l.v185 = (l.a1.wrapping_add(1920_i64));
            l.v176 = (l.a1.wrapping_add(1928_i64));
            l.v66 = (l.a1.wrapping_add(1936_i64));
            l.v186 = (l.a1.wrapping_add(1944_i64));
            l.v23 = (l.a1.wrapping_add(1960_i64));
            l.v143 = ((l.a1.wrapping_add(1968_i64)) as i128);
            let _ = sub_9097f0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v168 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            let _ = ((l.v172.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v154 = (0_i64.wrapping_add(0_i64));
            l.v67 = (0_i64.wrapping_add(3_i64));
            l.v68 = (0_i64.wrapping_add(2_i64));
            l.v173 = (0_i64.wrapping_add(1_i64));
            l.v189 = (0_i64.wrapping_add(0_i64));
            l.v188 = sub_909b50(&[0_i64, ({ let _ = (0_i64, [((l.v168 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v165 = ((l.a1.wrapping_add(408_i64)) as u64);
            l.v70 = ((l.v165 as i64) as u64);
            l.v170 = ((l.v69 as i64) as f64);
            return Some(if ((l.v165 as i64) != 0_i64) { 114 } else { 118 });
        }
        114 => {
            l.v184 = l.v66;
            l.v71 = l.v67;
            l.v72 = (l.a1.wrapping_add(400_i64));
            l.v73 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v73 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(116);
        }
        116 => {
            let _ = BUG(&[]);
            return Some(117);
        }
        117 => {
            l.v164 = l.v73;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v67 = l.v71;
            l.v69 = ((l.v170 as i64) as f64);
            l.v66 = l.v184;
            return Some(119);
        }
        118 => {
            l.v164 = (0_i64.wrapping_add(1_i64));
            return Some(119);
        }
        119 => {
            return Some(if (l.v154 == -1_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part3(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18358f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f17f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9097f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_909b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90a510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_90ab80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v154 = l.v175;
            let _ = ((l.v172.wrapping_add(0_i64)), l.v174);
            l.v85 = l.v185;
            return Some(124);
        }
        121 => {
            l.v85 = l.v68;
            return Some(if (l.v175 > 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = free(&[0_i64]);
            l.v69 = ((l.v170 as i64) as f64);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v86 = l.v189;
            l.v87 = (l.v165 as i64);
            return Some(if (l.v67 == -1_i64) { 125 } else { 126 });
        }
        125 => {
            l.v67 = l.v176;
            l.v86 = l.v66;
            l.v88 = l.v186;
            return Some(129);
        }
        126 => {
            return Some(if (l.v176 > 0_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = free(&[0_i64]);
            l.v69 = ((l.v170 as i64) as f64);
            l.v87 = (l.v165 as i64);
            return Some(128);
        }
        128 => {
            l.v88 = l.v173;
            return Some(129);
        }
        129 => {
            return Some(if ((l.v188 & 1_i64) != 0_i64) { 130 } else { 131 });
        }
        130 => {
            l.v89 = (((l.v69 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(132);
        }
        131 => {
            l.v89 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(132);
        }
        132 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v87);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v164);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v87);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v154);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v172.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v85);
            l.v90 = l.v67;
            let _ = ((0_i64.wrapping_add(2_i64)), l.v67);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v86);
            let _ = ((l.v160 as i64), l.v88);
            let _ = (((l.v160 as i64).wrapping_add(1_i64)), ((l.v89 as i64).wrapping_add((l.v148 as i64))));
            return Some(if ((l.a1.wrapping_add(1856_i64)) != -1_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_90a510(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1864_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1872_i64))]); 0_i64 })]);
            return Some(134);
        }
        134 => {
            let _ = sub_908990(&[0_i64, 0_i64]);
            l.v24 = l.v178;
            return Some(if ((l.v165 as i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = free(&[0_i64]);
            return Some(136);
        }
        136 => {
            return Some(if (l.v154 > 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(138);
        }
        138 => {
            return Some(if (l.v90 > 0_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = free(&[0_i64]);
            return Some(140);
        }
        140 => {
            return Some(if (l.v190 != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[0_i64]);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(203);
        }
        144 => {
            return Some(if (((((l.v169.wrapping_add(0_i64)) as u16) as i64).wrapping_sub(200_i64)) < 100_i64) { 145 } else { 202 });
        }
        145 => {
            l.v79 = (sub_909b50(&[0_i64, ({ let _ = (0_i64, [((l.v168 as i64).wrapping_add(1_i64))]); 0_i64 })]) as i8);
            l.v81 = (l.a1.wrapping_add(1856_i64));
            return Some(if ((l.v81 == -1_i64) || (((l.v79 as i64) & 1_i64) == 0_i64)) { 146 } else { 151 });
        }
        146 => {
            return Some(if (l.v81 != -1_i64) { 147 } else { 150 });
        }
        147 => {
            l.v84 = sub_1842010(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1864_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1872_i64))]); 0_i64 })]);
            return Some(if ((l.v84 != 0_i64) && ((((l.v84 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v84 & 3_i64) != 0_i64))) { 148 } else { 149 });
        }
        148 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(163);
        }
        151 => {
            l.v144 = ((l.v80 as i64) as f64);
            let _ = sub_9097f0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v168 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v82 = (0_i64 as i128);
            l.v83 = (0_i64.wrapping_add(0_i64));
            return Some(if (((l.v167.wrapping_add(8_i64)).wrapping_sub(67108865_i64)) >= -67108864_i64) { 152 } else { 157 });
        }
        152 => {
            return Some(if (((0_i64.wrapping_add(0_i64)) != -1_i64) || (((0_i64.wrapping_add(3_i64)) != -1_i64) || ((l.v144 as i64) > ((0.0_f64).to_bits() as i64)))) { 153 } else { 156 });
        }
        153 => {
            let _ = (l.v172, (0_i64.wrapping_add(2_i64)));
            l.v165 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.s2 = (0_i64.wrapping_add(1_i64));
            l.v96 = sub_18358f0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1864_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1872_i64))]); 0_i64 })]);
            return Some(if (l.v96 != 0_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_90ab20(&[0_i64, 0_i64]);
            return Some(155);
        }
        155 => {
            l.v98 = (l.a1.wrapping_add(1864_i64));
            l.v164 = (l.a1.wrapping_add(1872_i64));
            let _ = sub_5f17f0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(400_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(408_i64))]); 0_i64 })]);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v82 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.s2);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v172);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v83);
            let _ = ((l.v160 as i64), (l.v165 as i64));
            let _ = (((l.v160 as i64).wrapping_add(1_i64)), ((l.v148 as i64).wrapping_add(((l.v144 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))));
            let _ = sub_90a510(&[0_i64, 0_i64]);
            let _ = sub_90ab80(&[0_i64]);
            return Some(156);
        }
        156 => {
            return Some(162);
        }
        157 => {
            return Some(if (((0_i64.wrapping_add(3_i64)).wrapping_sub(1_i64)) <= -3_i64) { 158 } else { 159 });
        }
        158 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(159);
        }
        159 => {
            return Some(if (((l.v82 as i64).wrapping_sub(1_i64)) <= -3_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part4(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9019a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_992250 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[({ let _ = (0_i64, [((l.v82 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v23 = 0_i64;
            l.v143 = (l.v167 as i128);
            l.v24 = (l.v167.wrapping_add(16_i64));
            l.v179 = ((l.v168 as i64) as i128);
            return Some(if ((l.a1.wrapping_add(1984_i64)) != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1992_i64))]); 0_i64 })]);
            return Some(165);
        }
        165 => {
            l.v99 = (l.a1.wrapping_add(1880_i64));
            return Some(if (l.v99 != -1_i64) { 166 } else { 175 });
        }
        166 => {
            return Some(if (l.v99 != 0_i64) { 167 } else { 168 });
        }
        167 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1888_i64))]); 0_i64 })]);
            return Some(168);
        }
        168 => {
            return Some(if ((l.a1.wrapping_add(1904_i64)) > 0_i64) { 169 } else { 170 });
        }
        169 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1912_i64))]); 0_i64 })]);
            return Some(170);
        }
        170 => {
            return Some(if ((l.a1.wrapping_add(1928_i64)) > 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1936_i64))]); 0_i64 })]);
            return Some(172);
        }
        172 => {
            return Some(if ((l.a1.wrapping_add(1960_i64)) != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1968_i64))]); 0_i64 })]);
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = ((l.a1.wrapping_add(2008_i64)), 0_i64);
            l.v8 = l.a2;
            return Some(if ((l.a1.wrapping_add(1856_i64)) > 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1864_i64))]); 0_i64 })]);
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v94 = ((l.v179 as i64).wrapping_add(1_i64));
            l.v150 = (l.v179 as i64);
            let _ = (l.v177, 1_i64);
            l.v61 = (4_i64 as i8);
            return Some(if (l.v23 == -2_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(106);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = sub_9019a0(&[0_i64]);
            return Some(if (l.v23 != -1_i64) { 183 } else { 195 });
        }
        183 => {
            return Some(if (l.v94 != 0_i64) { 184 } else { 191 });
        }
        184 => {
            l.v95 = (l.v150.wrapping_add(4_i64));
            return Some(185);
        }
        185 => {
            return Some(if ((l.v95.wrapping_sub(4_i64)) != 0_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v95.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(187);
        }
        187 => {
            return Some(if ((l.v95.wrapping_sub(1_i64)) != 0_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[0_i64]);
            return Some(189);
        }
        189 => {
            l.v95 = (l.v95 as i64).wrapping_add(6_i64);
            l.v94 = (l.v94 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v94 != 0_i64) { 185 } else { 190 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(if (l.v24 != 0_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[0_i64]);
            return Some(193);
        }
        193 => {
            l.v26 = 0_i64;
            l.v24 = ((l.v143 as i64).wrapping_add(1_i64));
            l.v25 = (l.v143 as i64);
            return Some(419);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v25 = ((l.v143 as i64).wrapping_add(1_i64));
            l.v23 = (l.v143 as i64);
            return Some(if (sub_992250(&[({ let _ = (0_i64, [((l.v143 as i64).wrapping_add(1_i64))]); 0_i64 })]) != 0_i64) { 196 } else { 198 });
        }
        196 => {
            l.v26 = 1_i64;
            return Some(419);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.v143 as i64) != 0_i64) { 199 } else { 200 });
        }
        199 => {
            let _ = free(&[({ let _ = (0_i64, [((l.v143 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part5(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_908990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(276);
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v169);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v32);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v143 = ((l.v180 as i64) as i128);
            l.v24 = l.v181;
            l.v23 = -1_i64;
            return Some(203);
        }
        203 => {
            return Some(if (0_i64 != 0_i64) { 204 } else { 205 });
        }
        204 => {
            let _ = free(&[0_i64]);
            return Some(205);
        }
        205 => {
            l.v91 = ((l.v168 as i64).wrapping_add(1_i64));
            l.v149 = (l.v168 as i64);
            return Some(if (((l.v168 as i64).wrapping_add(1_i64)) != 0_i64) { 206 } else { 213 });
        }
        206 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v92 = ((l.v168 as i64).wrapping_add(32_i64));
            return Some(207);
        }
        207 => {
            return Some(if ((l.v92.wrapping_sub(4_i64)) != 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v92.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(209);
        }
        209 => {
            return Some(if ((l.v92.wrapping_sub(1_i64)) != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = free(&[0_i64]);
            return Some(211);
        }
        211 => {
            l.v92 = (l.v92 as i64).wrapping_add(6_i64);
            l.v91 = (l.v91 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v91 != 0_i64) { 207 } else { 212 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(if ((l.v167.wrapping_add(16_i64)) != 0_i64) { 214 } else { 215 });
        }
        214 => {
            let _ = free(&[0_i64]);
            return Some(215);
        }
        215 => {
            l.v8 = l.a2;
            return Some(216);
        }
        216 => {
            return Some(if ((l.a1.wrapping_add(1984_i64)) != 0_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1992_i64))]); 0_i64 })]);
            return Some(218);
        }
        218 => {
            l.v32 = l.v157;
            return Some(219);
        }
        219 => {
            return Some(if ((l.a1.wrapping_add(2008_i64)) != 0_i64) { 220 } else { 231 });
        }
        220 => {
            l.v93 = (l.a1.wrapping_add(1880_i64));
            return Some(if ((l.v93 != -1_i64) && ((l.a1.wrapping_add(2009_i64)) == 1_i64)) { 221 } else { 230 });
        }
        221 => {
            return Some(if (l.v93 != 0_i64) { 222 } else { 223 });
        }
        222 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1888_i64))]); 0_i64 })]);
            return Some(223);
        }
        223 => {
            return Some(if ((l.a1.wrapping_add(1904_i64)) > 0_i64) { 224 } else { 225 });
        }
        224 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1912_i64))]); 0_i64 })]);
            return Some(225);
        }
        225 => {
            return Some(if ((l.a1.wrapping_add(1928_i64)) > 0_i64) { 226 } else { 227 });
        }
        226 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1936_i64))]); 0_i64 })]);
            return Some(227);
        }
        227 => {
            return Some(if ((l.a1.wrapping_add(1960_i64)) != 0_i64) { 228 } else { 229 });
        }
        228 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1968_i64))]); 0_i64 })]);
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = ((l.a1.wrapping_add(2008_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(1856_i64)) <= 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(179);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(177);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(if ((l.a1.wrapping_add(1952_i64)) > (l.v46 as i64)) { 238 } else { 252 });
        }
        238 => {
            l.v177 = l.v31;
            let _ = sub_908990(&[0_i64, 0_i64]);
            let _ = ((l.a1.wrapping_add(2008_i64)), 0_i64);
            l.v49 = (l.a1.wrapping_add(1880_i64));
            return Some(if (l.v49 == -1_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(249);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part6(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_197dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v50 = (l.a1.wrapping_add(1904_i64));
            l.v51 = (l.a1.wrapping_add(1912_i64));
            l.v52 = (l.a1.wrapping_add(1928_i64));
            l.v156 = (l.a1.wrapping_add(1936_i64));
            l.v23 = (l.a1.wrapping_add(1960_i64));
            l.v143 = ((l.a1.wrapping_add(1968_i64)) as i128);
            return Some(if (l.v49 != 0_i64) { 242 } else { 243 });
        }
        242 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1888_i64))]); 0_i64 })]);
            return Some(243);
        }
        243 => {
            return Some(if (l.v50 > 0_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[0_i64]);
            return Some(245);
        }
        245 => {
            l.v8 = l.a2;
            return Some(if (l.v52 > 0_i64) { 246 } else { 247 });
        }
        246 => {
            let _ = free(&[0_i64]);
            return Some(247);
        }
        247 => {
            return Some(if (l.v23 == -1_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v143 = (1_i64 as i128);
            l.v23 = 0_i64;
            return Some(250);
        }
        250 => {
            l.v24 = (l.v201.wrapping_add(0_i64));
            l.v179 = ((l.v201.wrapping_add(1_i64)) as i128);
            return Some(219);
        }
        251 => {
            return Some(252);
        }
        252 => {
            let _ = ((l.a1.wrapping_add(1984_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(1992_i64)), 8_i64);
            let _ = ((l.a1.wrapping_add(2000_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(1904_i64)) == -1_i64) { 253 } else { 254 });
        }
        253 => {
            l.v53 = 0_i64;
            l.v48 = 0_i64;
            return Some(255);
        }
        254 => {
            let _ = (l.v151, (l.a1.wrapping_add(1912_i64)));
            let _ = sub_197dd0(&[(0_i64.wrapping_add(1984_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v100 = (l.a1.wrapping_add(1992_i64));
            l.v101 = (l.a1.wrapping_add(2000_i64));
            l.v102 = (32_i64.wrapping_mul(l.v101));
            let _ = ((l.v100.wrapping_add(l.v102)), 0_i64);
            let _ = ((l.v100.wrapping_add((l.v102.wrapping_add(8_i64)))), 13_i64);
            let _ = ((l.v100.wrapping_add((l.v102.wrapping_add(16_i64)))), l.v151);
            l.v48 = (l.v101.wrapping_add(1_i64));
            l.v53 = (l.a1.wrapping_add(1984_i64));
            return Some(255);
        }
        255 => {
            let _ = ((l.a1.wrapping_add(2000_i64)), l.v48);
            l.v54 = (l.a1.wrapping_add(1928_i64));
            l.v55 = (l.a1.wrapping_add(1936_i64));
            let _ = (0_i64, (if (l.v54 != -1_i64) { 1_i64 } else { 0_i64 }));
            l.v57 = (l.a1.wrapping_add(1944_i64));
            return Some(if ((l.v53.wrapping_sub(l.v48)) < 0_i64) { 256 } else { 260 });
        }
        256 => {
            let _ = sub_197dd0(&[(0_i64.wrapping_add(1984_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v48 = (l.a1.wrapping_add(2000_i64));
            l.v47 = (l.a1.wrapping_add(1992_i64));
            return Some(if (l.v54 == -1_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(262);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(265);
        }
        260 => {
            l.v47 = (l.a1.wrapping_add(1992_i64));
            return Some(if (l.v54 == -1_i64) { 261 } else { 264 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v8 = l.a2;
            let _ = ((l.a1.wrapping_add(2000_i64)), l.v48);
            return Some(104);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v58 = (32_i64.wrapping_mul(l.v48));
            let _ = ((l.v47.wrapping_add(l.v58)), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v58.wrapping_add(8_i64)))), 17_i64);
            let _ = ((l.v47.wrapping_add((l.v58.wrapping_add(16_i64)))), l.v55);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v47.wrapping_add((l.v58.wrapping_add(24_i64)))), l.v57);
            l.v48 = (l.v48 as i64).wrapping_add(1_i64) as i64;
            l.v47 = (l.a1.wrapping_add(1992_i64));
            return Some(262);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            let _ = (l.v43, -1_i64);
            let _ = ((l.a1.wrapping_add(2008_i64)), 257_i64);
            l.v46 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(if ((l.a1.wrapping_add(1880_i64)) == -1_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(103);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(237);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v8 = l.a2;
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(if ((l.a1.wrapping_add(284_i64)) != 0_i64) { 277 } else { 281 });
        }
        277 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v74 = ((l.a1.wrapping_add(88_i64)) as u64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.v75 = ((l.a1.wrapping_add(304_i64)) as u64);
            l.v76 = ((if ((l.v75 as i64) < (l.v74 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v77 = (((l.v75 as i64).wrapping_sub((l.v74 as i64))) as u64);
            return Some(if (((l.v76 as i64) != 0_i64) || ({ let _ = ({ l.v78 = (l.a1.wrapping_add(296_i64)); (l.v78 as i64) }); (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(80_i64))]); 0_i64 }), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(88_i64))]); 0_i64 })]) != 0_i64) })) { 278 } else { 279 });
        }
        278 => {
            let _ = ((l.a1.wrapping_add(312_i64)), -1_i64);
            return Some(280);
        }
        279 => {
            let _ = (0_i64, (l.v78.wrapping_add((l.v74 as i64))));
            let _ = (l.v167, (l.v77 as i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(96_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(0_i64.wrapping_add(312_i64)), 0_i64, 0_i64]);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part7(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_132c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9be410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(282);
        }
        281 => {
            let _ = ((l.a1.wrapping_add(312_i64)), -1_i64);
            return Some(282);
        }
        282 => {
            let _ = ((l.a1.wrapping_add(336_i64)), (l.a1.wrapping_add(264_i64)));
            let _ = ((l.a1.wrapping_add(392_i64)), 0_i64);
            return Some(283);
        }
        283 => {
            return Some(if true { 284 } else { 412 });
        }
        284 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(1856_i64)), 0_i64);
            return Some(285);
        }
        285 => {
            let _ = sub_9be410(&[0_i64, (0_i64.wrapping_add(400_i64)), 0_i64]);
            l.v121 = ((0_i64.wrapping_add(0_i64)) as i32);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 2_i64) { 286 } else { 288 });
        }
        286 => {
            l.v61 = (5_i64 as i8);
            return Some(106);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v183 = (0_i64.wrapping_add(3_i64));
            l.v182 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(if ((l.a1.wrapping_add(1856_i64)) == 3_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_132c610(&[(0_i64.wrapping_add(432_i64))]);
            return Some(290);
        }
        290 => {
            return Some(if ((l.v121 as i64) != 1_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(412);
        }
        292 => {
            return Some(293);
        }
        293 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(344_i64)), (l.v182 as i64));
            let _ = ((l.a1.wrapping_add(360_i64)), l.v183);
            return Some(if ((l.a1.wrapping_add(312_i64)) != -1_i64) { 294 } else { 326 });
        }
        294 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.a1.wrapping_add(320_i64)));
            let _ = ((l.a1.wrapping_add(1856_i64)), 0_i64);
            return Some(295);
        }
        295 => {
            let _ = sub_9be410(&[0_i64, (0_i64.wrapping_add(400_i64)), 0_i64]);
            return Some(if ((((l.v202.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 296 } else { 298 });
        }
        296 => {
            l.v61 = (7_i64 as i8);
            return Some(106);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v122 = (l.v202 as i128);
            l.v123 = l.v171;
            let _ = ((l.v171.wrapping_add(1_i64)), (l.v202.wrapping_add(2_i64)));
            let _ = (l.v123, (l.v122 as i64));
            return Some(if ((l.a1.wrapping_add(1856_i64)) == 3_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = sub_132c610(&[(0_i64.wrapping_add(432_i64))]);
            return Some(300);
        }
        300 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v124 = (l.a1.wrapping_add(48_i64));
            return Some(if ((l.a1.wrapping_add(40_i64)) == 0_i64) { 301 } else { 323 });
        }
        301 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(416_i64)), (l.a1.wrapping_add(64_i64)));
            let _ = ((l.a1.wrapping_add(400_i64)), l.v124);
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 302 } else { 312 });
        }
        302 => {
            l.v141 = ((l.a1.wrapping_add(408_i64)) as i128);
            let _ = ((l.a1.wrapping_add(424_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v141 as i64));
            let _ = ((l.a1.wrapping_add(456_i64)), 0_i64);
            return Some(303);
        }
        303 => {
            let _ = sub_12e71c0(&[(0_i64.wrapping_add(424_i64))]);
            l.v23 = (l.a1.wrapping_add(400_i64));
            l.v25 = (l.a1.wrapping_add(408_i64));
            l.v24 = (l.a1.wrapping_add(416_i64));
            return Some(if (((l.a1.wrapping_add(40_i64)) != 0_i64) && ((l.a1.wrapping_add(48_i64)) != 0_i64)) { 304 } else { 305 });
        }
        304 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(56_i64))]); 0_i64 })]);
            return Some(305);
        }
        305 => {
            l.v26 = 0_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) == 0_i64) { 306 } else { 308 });
        }
        306 => {
            return Some(317);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(if ((l.a1.wrapping_add(344_i64)) != 0_i64) { 310 } else { 311 });
        }
        310 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(352_i64))]); 0_i64 })]);
            return Some(311);
        }
        311 => {
            return Some(316);
        }
        312 => {
            l.v23 = (l.a1.wrapping_add(400_i64));
            l.v25 = (l.a1.wrapping_add(408_i64));
            l.v24 = (l.a1.wrapping_add(416_i64));
            l.v26 = 0_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) != 0_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(309);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(312_i64)) <= 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(419);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part8(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(320_i64))]); 0_i64 })]);
            return Some(419);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if (l.v124 != 0_i64) { 324 } else { 325 });
        }
        324 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(56_i64))]); 0_i64 })]);
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v125 = ((l.a1.wrapping_add(392_i64)) as u32);
            return Some(if ((l.v125 as i64) >= (l.a1.wrapping_add(280_i64))) { 327 } else { 333 });
        }
        327 => {
            // field: Geometry::flags (u32 @ +352)
            l.v25 = (l.a1.wrapping_add(352_i64));
            l.v24 = (l.a1.wrapping_add(360_i64));
            return Some(328);
        }
        328 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            l.v23 = (l.a1.wrapping_add(344_i64));
            l.v26 = 1_i64;
            return Some(if ((l.a1.wrapping_add(396_i64)) != 0_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(309);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(317);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v152 = ((l.a1.wrapping_add(360_i64)) as u64);
            return Some(if ((l.v152 as i64) >= 5_i64) { 334 } else { 360 });
        }
        334 => {
            // field: Geometry::flags (u32 @ +352)
            l.v126 = (l.a1.wrapping_add(352_i64));
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 335 } else { 359 });
        }
        335 => {
            return Some(if (((l.v152 as i64).wrapping_sub(5_i64)) <= 3_i64) { 336 } else { 340 });
        }
        336 => {
            return Some(if ((l.v152 as i64) != 8_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(361);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(344);
        }
        340 => {
            return Some(if ((l.v126.wrapping_add(8_i64)) < -64_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(361);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v134 = ((l.v126.wrapping_add(5_i64)) as i8);
            let _ = (0_i64, (if ((l.v134 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v136 = (((l.v126.wrapping_add((0_i64.wrapping_add(5_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v136 as i64) > 9_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(361);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v137 = (((l.v126.wrapping_add((0_i64.wrapping_add(6_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v137 as i64) > 9_i64) { 348 } else { 350 });
        }
        348 => {
            return Some(361);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v138 = (((l.v137 as i64).wrapping_add((10_i64.wrapping_mul((l.v136 as i64))))) as i16);
            return Some(if ((l.v134 as i64) != 43_i64) { 351 } else { 355 });
        }
        351 => {
            l.v139 = (((l.v126.wrapping_add((0_i64.wrapping_add(7_i64)))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v139 as i64) > 9_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(361);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v138 = (((l.v139 as i64).wrapping_add((10_i64.wrapping_mul((l.v138 as i64))))) as i16);
            return Some(355);
        }
        355 => {
            return Some(if ((((l.v138 as i64).wrapping_sub(400_i64)) <= 99_i64) && (((l.v138 as i64) != 429_i64) && ((l.v138 as i64) != 408_i64))) { 356 } else { 358 });
        }
        356 => {
            l.v25 = l.v126;
            l.v24 = (l.v152 as i64);
            return Some(328);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part9(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19c3080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            let _ = ((l.a1.wrapping_add(392_i64)), ((l.v125 as i64).wrapping_add(1_i64)));
            return Some(if (0_i64 > 1_i64) { 362 } else { 371 });
        }
        362 => {
            l.v127 = ((l.a1.wrapping_add(336_i64)) as f64);
            l.v128 = 0_i64;
            return Some(if ((l.v127 as i64) >= ((0.0_f64).to_bits() as i64)) { 363 } else { 364 });
        }
        363 => {
            l.v128 = (l.v127 as i64);
            return Some(364);
        }
        364 => {
            l.v129 = -1_i64;
            return Some(if ((l.v127 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 365 } else { 366 });
        }
        365 => {
            l.v129 = l.v128;
            return Some(366);
        }
        366 => {
            l.v178 = l.v129;
            let _ = (0_i64, (l.a1.wrapping_add(392_i64)));
            let _ = (l.v167, 0_i64);
            // field: Geometry::groups (Vec<DrawGroup> @ +280)
            let _ = ((l.v167.wrapping_add(8_i64)), (l.a1.wrapping_add(280_i64)));
            let _ = ((l.v167.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v168 as i64), l.v178);
            let _ = (((l.v168 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v169.wrapping_add(0_i64)), (l.a1.wrapping_add(288_i64)));
            let _ = ((l.v169.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v169.wrapping_add(2_i64)), (l.a1.wrapping_add(344_i64)));
            let _ = ((l.v169.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v160 as i64), 18_i64);
            let _ = ((l.v161 as i64), 0_i64);
            let _ = (((l.v161 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 31_i64);
            let _ = (((l.v160 as i64).wrapping_add(1_i64)), 1378684502017_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = (0_i64, 0_i64);
            return Some(368);
        }
        368 => {
            l.v131 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 369 } else { 370 });
        }
        369 => {
            l.v131 = 0_i64;
            return Some(370);
        }
        370 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(371);
        }
        371 => {
            l.v132 = (fmax(&[(l.a1.wrapping_add(336_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v133 = (0_i64 as u64);
            return Some(if ((l.v132 as i64) >= ((0.0_f64).to_bits() as i64)) { 372 } else { 373 });
        }
        372 => {
            l.v133 = ((l.v132 as i64) as u64);
            return Some(373);
        }
        373 => {
            l.v34 = (-1_i64 as u64);
            return Some(if ((l.v132 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 374 } else { 375 });
        }
        374 => {
            l.v34 = ((l.v133 as i64) as u64);
            return Some(375);
        }
        375 => {
            let _ = ((l.a1.wrapping_add(400_i64)), (l.v34 as i64));
            l.v30 = (l.a1.wrapping_add(512_i64));
            let _ = ((l.a1.wrapping_add(512_i64)), 0_i64);
            return Some(376);
        }
        376 => {
            l.v105 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v34 as i64).wrapping_div(_d) } }) as u64);
            l.v106 = sub_18308d0(&[0_i64]);
            l.v108 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v34 as i64).wrapping_rem(_d) } }) as u64);
            let _ = (0_i64, (if ((l.v34 as i64) != (1000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v34 as i64).wrapping_div(_d) } })))) { 1_i64 } else { 0_i64 }));
            let _ = (0_i64, (if ((l.v34 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (((l.v34 as i64).wrapping_sub(946080000000_i64)) >= 1000_i64) { 377 } else { 378 });
        }
        377 => {
            let _ = (0_i64, (if ((l.v34 as i64) > 946080000999_i64) { 1_i64 } else { 0_i64 }));
            return Some(378);
        }
        378 => {
            l.v111 = 946080000_i64;
            return Some(if (!(0_i64 != 0_i64)) { 379 } else { 380 });
        }
        379 => {
            l.v111 = (l.v105 as i64);
            return Some(380);
        }
        380 => {
            l.v112 = ((if (l.v106).overflowing_add(l.v111).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v113 = (l.v106.wrapping_add(l.v111));
            return Some(if ((l.v112 as i64) != 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(383);
        }
        383 => {
            l.v114 = (0_i64 as i32);
            return Some(if (!(0_i64 != 0_i64)) { 384 } else { 385 });
        }
        384 => {
            l.v114 = ((1000000_i64.wrapping_mul((l.v108 as i64))) as i32);
            return Some(385);
        }
        385 => {
            l.v115 = (((l.v107 as i64).wrapping_add((l.v114 as i64))) as u32);
            return Some(if ((l.v115 as i64) >= 1000000000_i64) { 386 } else { 390 });
        }
        386 => {
            l.v112 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(382);
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v115 = ((l.v115 as i64).wrapping_sub(1000000000_i64) as u32);
            return Some(390);
        }
        390 => {
            l.v116 = sub_19c3080(&[0_i64]);
            l.v119 = (l.a3.wrapping_add(720_i64));
            return Some(if ((l.v116 & 1_i64) != 0_i64) { 391 } else { 392 });
        }
        391 => {
            l.v119 = (l.a3.wrapping_add(968_i64));
            return Some(392);
        }
        392 => {
            l.v8 = l.a2;
            return Some(if (l.v119 == -1_i64) { 393 } else { 394 });
        }
        393 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(394);
        }
        394 => {
            let _ = ((l.a1.wrapping_add(408_i64)), l.v116);
            let _ = ((l.a1.wrapping_add(416_i64)), l.a3);
            let _ = ((l.a1.wrapping_add(424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(496_i64)), l.v113);
            let _ = ((l.a1.wrapping_add(504_i64)), (l.v115 as i64));
            return Some(395);
        }
        395 => {
            return Some(if (sub_19d1480(&[(0_i64.wrapping_add(408_i64)), 0_i64, l.a3]) != 0_i64) { 396 } else { 398 });
        }
        396 => {
            let _ = (l.v30, 3_i64);
            l.v61 = (9_i64 as i8);
            return Some(106);
        }
        397 => {
            return Some(398);
        }
        398 => {
            let _ = sub_19d3120(&[(0_i64.wrapping_add(408_i64))]);
            return Some(if ((l.a1.wrapping_add(408_i64)) != 0_i64) { 399 } else { 402 });
        }
        399 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(416_i64))]) == 0_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part10(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12e71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_901a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9bb6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9be6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_19bfb10(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(416_i64))]); 0_i64 })]);
            return Some(401);
        }
        401 => {
            return Some(405);
        }
        402 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(416_i64))]) == 0_i64) { 403 } else { 404 });
        }
        403 => {
            let _ = sub_19bf9c0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(416_i64))]); 0_i64 })]);
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if ((l.a1.wrapping_add(424_i64)) != 0_i64) { 406 } else { 409 });
        }
        406 => {
            l.v120 = (l.a1.wrapping_add(464_i64));
            return Some(if (l.v120 != 0_i64) { 407 } else { 408 });
        }
        407 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(472_i64))]); 0_i64 });
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            let _ = ((l.a1.wrapping_add(512_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(336_i64)), ((l.a1.wrapping_add(272_i64)).wrapping_mul((l.a1.wrapping_add(336_i64)))));
            return Some(if ((l.a1.wrapping_add(344_i64)) != 0_i64) { 410 } else { 411 });
        }
        410 => {
            // field: Geometry::flags (u32 @ +352)
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(352_i64))]); 0_i64 })]);
            return Some(411);
        }
        411 => {
            let _ = ((l.a1.wrapping_add(396_i64)), 0_i64);
            return Some(283);
        }
        412 => {
            let _ = ((l.a1.wrapping_add(416_i64)), l.v183);
            let _ = ((l.a1.wrapping_add(400_i64)), (l.v182 as i64));
            return Some(if ((l.a1.wrapping_add(285_i64)) != 0_i64) { 413 } else { 415 });
        }
        413 => {
            l.v140 = ((l.a1.wrapping_add(408_i64)) as i128);
            let _ = ((l.a1.wrapping_add(424_i64)), (l.a1.wrapping_add(296_i64)));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v140 as i64));
            let _ = ((l.a1.wrapping_add(456_i64)), 0_i64);
            return Some(414);
        }
        414 => {
            let _ = sub_12e71c0(&[(0_i64.wrapping_add(424_i64))]);
            return Some(415);
        }
        415 => {
            l.v23 = (l.a1.wrapping_add(400_i64));
            l.v25 = (l.a1.wrapping_add(408_i64));
            l.v24 = (l.a1.wrapping_add(416_i64));
            l.v26 = 0_i64;
            return Some(if ((l.a1.wrapping_add(312_i64)) > 0_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(321);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(if ((l.a1.wrapping_add(288_i64)) != 0_i64) { 420 } else { 421 });
        }
        420 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]);
            return Some(421);
        }
        421 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_901a60(&[(0_i64.wrapping_add(72_i64))]);
            return Some(422);
        }
        422 => {
            let _ = ((l.a1.wrapping_add(397_i64)), 1_i64);
            let _ = sub_901800(&[0_i64]);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1.wrapping_add(32_i64)));
            let _ = (0_i64, (l.a1.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v26);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v25);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v24);
            let _ = sub_9be6d0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
            return Some(if ((l.v191 as i64) != 2_i64) { 423 } else { 428 });
        }
        423 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 424 } else { 425 });
        }
        424 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(425);
        }
        425 => {
            return Some(if (((l.v191 as i64).wrapping_add(1_i64)) != 0_i64) { 426 } else { 427 });
        }
        426 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            let _ = sub_9bb6e0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(8_i64))]); 0_i64 })]);
            l.v103 = (1_i64 as i8);
            l.result = (0_i64 as i8);
            return Some(429);
        }
        429 => {
            let _ = ((l.a1.wrapping_add(2016_i64)), (l.v103 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(80);
        }
        434 => {
            return Some(435);
        }
        435 => {
            let _ = sub_905e70(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 436 } else { 442 });
        }
        436 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 437 } else { 438 });
        }
        437 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(438);
        }
        438 => {
            l.v23 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != -1_i64) { 439 } else { 441 });
        }
        439 => {
            l.v24 = (0_i64.wrapping_add(1_i64));
            l.v25 = (0_i64.wrapping_add(0_i64));
            l.v26 = 0_i64;
            return Some(422);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x9bb9f0 | source=crates/kr-assets/src/cache.rs:358 | blocks=440..448
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9bb9f0_part11(l: &mut Locals9BB9F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v23 = 12_i64;
            l.v27 = malloc(&[0_i64]);
            return Some(if (l.v27 != 0_i64) { 443 } else { 445 });
        }
        443 => {
            l.v25 = l.v27;
            let _ = qmemcpy(&[l.v27, ("bad data uri".as_ptr() as i64), 12_i64]);
            l.v26 = 1_i64;
            l.v24 = 12_i64;
            return Some(422);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(447);
        }
        447 => {
            let _ = sub_1728f0(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9bb9f0 | size=7941B | source=crates/kr-assets/src/cache.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9bb9f0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: i128) -> i8 {
    let mut l = Locals9BB9F0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        result: 0_i8,
        s2: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i8,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_u64,
        v11: 0_i64,
        v111: 0_i64,
        v112: false,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_u32,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i32,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u32,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i128,
        v131: 0_i64,
        v132: 0.0_f64,
        v133: 0_u64,
        v134: 0_i8,
        v136: 0_u32,
        v137: 0_u32,
        v138: 0_i16,
        v139: 0_u32,
        v14: 0_i128,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0.0_f64,
        v146: 0.0_f64,
        v147: 0.0_f64,
        v148: 0.0_f64,
        v149: 0_i64,
        v15: 0.0_f64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u64,
        v167: 0_i64,
        v168: 0_i128,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0.0_f64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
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
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i128,
        v60: 0_i64,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0.0_f64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_u64,
        v76: false,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_i64,
        v80: 0.0_f64,
        v81: 0_i64,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9bb9f0_part0(&mut l, _pc),
            1 => sub_9bb9f0_part1(&mut l, _pc),
            2 => sub_9bb9f0_part2(&mut l, _pc),
            3 => sub_9bb9f0_part3(&mut l, _pc),
            4 => sub_9bb9f0_part4(&mut l, _pc),
            5 => sub_9bb9f0_part5(&mut l, _pc),
            6 => sub_9bb9f0_part6(&mut l, _pc),
            7 => sub_9bb9f0_part7(&mut l, _pc),
            8 => sub_9bb9f0_part8(&mut l, _pc),
            9 => sub_9bb9f0_part9(&mut l, _pc),
            10 => sub_9bb9f0_part10(&mut l, _pc),
            11 => sub_9bb9f0_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
