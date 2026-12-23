// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/share.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x894280 | size=585B | source=crates/kr-app/src/play/share.rs:50
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_894280(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut ptr: i64 = 0_i64;
    let mut result: i8 = 0_i8;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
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
    let mut v32: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e6390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f6cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f8180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a2.wrapping_add(1520_i64)) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(1520_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 32;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v25 = a3;
                v7 = (a2.wrapping_add(16_i64));
                v8 = ((a2.wrapping_add(24_i64)) as u64);
                let _ = sub_351dc0(&[v29, v7, (v8 as i64), 0_i64, 2_i64]);
                v9 = v22;
                _pc = 6;
            }
            6 => {
                let _ = sub_5f8180(&[v22, v29]);
                _pc = if (v22 == 0_i64) { 6 } else { 7 };
            }
            7 => {
                _pc = if (v22 == 1_i64) { 8 } else { 12 };
            }
            8 => {
                v10 = (v23 as u64);
                _pc = if ((v8 as i64) < 4_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 14;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 27;
            }
            12 => {
                v10 = ((v8 as i64) as u64);
                _pc = if ((v8 as i64) < 4_i64) { 13 } else { 26 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v14 = (((v8 as i64).wrapping_sub((v10 as i64))) as u64);
                v15 = (v7.wrapping_add((v10 as i64)));
                let _ = sub_5e6390(&[v29]);
                v16 = v30;
                let _ = sub_1835770(&[v22, v30, ptr, v15, (v14 as i64)]);
                v17 = v23;
                let _ = sub_1847e60(&[v26, v23, v24]);
                _pc = if (v22 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = free(&[v17]);
                _pc = 16;
            }
            16 => {
                v13 = v26;
                v12 = v27;
                _pc = if (v26 == -1_i64) { 17 } else { 20 };
            }
            17 => {
                _pc = if ((((v27 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((v27 & 3_i64) != 0_i64)) { 18 } else { 19 };
            }
            18 => {
                let _ = (v27.wrapping_sub(1_i64));
                _pc = 19;
            }
            19 => {
                _pc = 21;
            }
            20 => {
                v9 = v28;
                _pc = 21;
            }
            21 => {
                _pc = if (v29 == 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 47;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v18 = v16;
                _pc = 51;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = if (v7 != 1886680168_i64) { 28 } else { 30 };
            }
            28 => {
                _pc = 14;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v19 = malloc(&[(v8 as i64)]);
                _pc = if (v19 != 0_i64) { 31 } else { 53 };
            }
            31 => {
                v20 = v19;
                let _ = memcpy(&[v19, v7, (v8 as i64)]);
                let _ = ((a2.wrapping_add(32_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(40_i64)), v20);
                let _ = ((a2.wrapping_add(48_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(56_i64)), v20);
                let _ = ((a2.wrapping_add(64_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(1512_i64)), 0_i64);
                _pc = 32;
            }
            32 => {
                let _ = sub_5f6cf0(&[v29, (a2.wrapping_add(56_i64))]);
                v5 = (v29 as i32);
                _pc = if (v29 == 2_i64) { 33 } else { 36 };
            }
            33 => {
                let _ = (a1, -2_i64);
                result = (3_i64 as i8);
                _pc = 34;
            }
            34 => {
                let _ = ((a2.wrapping_add(1520_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v11 = v30;
                v12 = ptr;
                v9 = v32;
                _pc = if ((a2.wrapping_add(1512_i64)) == 3_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = sub_5e8e10(&[(a2.wrapping_add(88_i64))]);
                _pc = 38;
            }
            38 => {
                _pc = if ((v5 as i64) == 1_i64) { 39 } else { 45 };
            }
            39 => {
                v13 = -1_i64;
                _pc = if (v11 != 0_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = free(&[v12]);
                _pc = 41;
            }
            41 => {
                _pc = if ((a2.wrapping_add(32_i64)) == 0_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 47;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 50;
            }
            45 => {
                v13 = v11;
                _pc = if ((a2.wrapping_add(32_i64)) == 0_i64) { 46 } else { 49 };
            }
            46 => {
                _pc = 47;
            }
            47 => {
                let _ = (a1, v13);
                let _ = ((a1.wrapping_add(1_i64)), v12);
                let _ = ((a1.wrapping_add(2_i64)), v9);
                result = (1_i64 as i8);
                _pc = 34;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                v18 = (a2.wrapping_add(40_i64));
                _pc = 51;
            }
            51 => {
                let _ = free(&[v18]);
                _pc = 47;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                let _ = sub_16c973(&[1_i64, (v8 as i64)]);
                return (sub_8944d0(&[v21]) as i8);
            }
            54 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0x894010 | source=crates/kr-app/src/play/share.rs:95 | blocks=62 | chunks=2
#[allow(dead_code)]
struct Locals894010 {
    a1: i64,
    a2: i64,
    result: i8,
    v10: i64,
    v11: i128,
    v12: i128,
    v13: i128,
    v14: i64,
    v15: i128,
    v16: i64,
    v17: i128,
    v18: i64,
    v19: i128,
    v4: i128,
    v6: i8,
    v7: i128,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/2 | addr=0x894010 | source=crates/kr-app/src/play/share.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_894010_part0(l: &mut Locals894010, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_894280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v20;
            return Some(match (l.a1.wrapping_add(104_i64)) {
                0_i64 => 2, /* unrecovered variant at 0x894010 */
                1_i64 => 4, /* unrecovered variant at 0x894010 */
                2_i64 => 5, /* unrecovered variant at 0x894010 */
                3_i64 => 6, /* unrecovered variant at 0x894010 */
                4_i64 => 59, /* unrecovered variant at 0x894010 */
                _ => 61, /* unrecovered default arm at 0x894010 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v4 = ((l.a1.wrapping_add(32_i64)) as i128);
            let _ = ((l.a1.wrapping_add(112_i64)), (l.a1.wrapping_add(8_i64)));
            let _ = ((l.a1.wrapping_add(128_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(1632_i64)), 0_i64);
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(5);
        }
        5 => {
            let _ = BUG(&[]);
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_894280(&[(l.v15 as i64), (l.a1.wrapping_add(112_i64)), l.a2]);
            return Some(if ((l.v15 as i64) == -2_i64) { 8 } else { 10 });
        }
        8 => {
            l.result = (1_i64 as i8);
            l.v6 = (3_i64 as i8);
            return Some(57);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = ((l.a1.wrapping_add(96_i64)), l.v16);
            let _ = ((l.a1.wrapping_add(80_i64)), (l.v15 as i64));
            return Some(if ((l.a1.wrapping_add(1632_i64)) == 3_i64) { 11 } else { 16 });
        }
        11 => {
            return Some(if ((l.a1.wrapping_add(1624_i64)) == 3_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = sub_5e8e10(&[(l.a1.wrapping_add(200_i64))]);
            return Some(13);
        }
        13 => {
            return Some(if ((l.a1.wrapping_add(144_i64)) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = free(&[(l.a1.wrapping_add(152_i64))]);
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v7 = ((l.a1.wrapping_add(56_i64)) as i128);
            let _ = ((l.a1.wrapping_add(112_i64)), (l.a1.wrapping_add(8_i64)));
            let _ = ((l.a1.wrapping_add(128_i64)), (l.v7 as i64));
            let _ = ((l.a1.wrapping_add(1632_i64)), 0_i64);
            return Some(17);
        }
        17 => {
            let _ = sub_894280(&[(l.v17 as i64), (l.a1.wrapping_add(112_i64)), l.a2]);
            return Some(if ((l.v17 as i64) == -2_i64) { 18 } else { 20 });
        }
        18 => {
            l.result = (1_i64 as i8);
            l.v6 = (4_i64 as i8);
            return Some(57);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v14 = l.v18;
            l.v13 = ((l.v17 as i64) as i128);
            return Some(if ((l.a1.wrapping_add(1632_i64)) == 3_i64) { 21 } else { 26 });
        }
        21 => {
            return Some(if ((l.a1.wrapping_add(1624_i64)) == 3_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_5e8e10(&[(l.a1.wrapping_add(200_i64))]);
            return Some(23);
        }
        23 => {
            return Some(if ((l.a1.wrapping_add(144_i64)) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = free(&[(l.a1.wrapping_add(152_i64))]);
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(96_i64)));
            l.v19 = ((l.a1.wrapping_add(80_i64)) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v13 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v14);
            l.v8 = (l.a1.wrapping_add(72_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v8.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 27 } else { 31 });
        }
        27 => {
            let _ = sub_209230(&[(l.v8.wrapping_add(16_i64))]);
            l.v9 = (l.v8.wrapping_add(24_i64));
            l.v10 = (l.v8.wrapping_add(24_i64));
            return Some(if (l.v10 == -2_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(40);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(35);
        }
        31 => {
            l.v9 = (l.v8.wrapping_add(24_i64));
            l.v10 = (l.v8.wrapping_add(24_i64));
            return Some(if (l.v10 == -2_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(40);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if (l.v10 > 0_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = free(&[(l.v8.wrapping_add(32_i64))]);
            return Some(37);
        }
        37 => {
            return Some(if ((l.v8.wrapping_add(48_i64)) > 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = free(&[(l.v8.wrapping_add(56_i64))]);
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x894010 | source=crates/kr-app/src/play/share.rs:95 | blocks=40..62
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_894010_part1(l: &mut Locals894010, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75edc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v11 = ((l.v19 as i64) as i128);
            l.v12 = (0_i64 as i128);
            let _ = ((l.v9.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v9.wrapping_add(1_i64)), (l.v12 as i64));
            let _ = (l.v9, (l.v11 as i64));
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v8.wrapping_add(16_i64)), 255_i64]) & 2_i64) == 0_i64) { 41 } else { 46 });
        }
        41 => {
            return Some(if (l.a1 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(50);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(48);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_208fc0(&[(l.v8.wrapping_add(16_i64))]);
            return Some(if (l.a1 != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.a1.wrapping_add(24_i64)) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = free(&[(l.a1.wrapping_add(32_i64))]);
            return Some(52);
        }
        52 => {
            return Some(if ((l.a1.wrapping_add(48_i64)) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = free(&[(l.a1.wrapping_add(56_i64))]);
            return Some(54);
        }
        54 => {
            l.v6 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(72_i64))]) == 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_75edc0(&[(l.a1.wrapping_add(72_i64))]);
            return Some(56);
        }
        56 => {
            l.result = (0_i64 as i8);
            return Some(57);
        }
        57 => {
            let _ = ((l.a1.wrapping_add(104_i64)), (l.v6 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(17);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x894010 | size=613B | source=crates/kr-app/src/play/share.rs:95
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_894010(mut a1: i64, mut a2: i64) -> i8 {
    let mut l = Locals894010 {
        a1,
        a2,
        result: 0_i8,
        v10: 0_i64,
        v11: 0_i128,
        v12: 0_i128,
        v13: 0_i128,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0_i128,
        v4: 0_i128,
        v6: 0_i8,
        v7: 0_i128,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_894010_part0(&mut l, _pc),
            1 => sub_894010_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x8d8020 | size=801B | source=crates/kr-app/src/play/share.rs:165
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8d8020(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_736e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
                // __m256i v22;
                // __m256i v25;
                v5 = a3;
                let _ = ({ let _ = (v24 as i64); a3 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v24 as i64)]), 0_i64])]) == 65535_i64) { 1 } else { 28 };
            }
            1 => {
                v23 = (a1.wrapping_add(48_i64));
                v7 = ((a1.wrapping_add(16_i64)) as i128);
                v8 = ((a1.wrapping_add(32_i64)) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (v8 as i64));
                let _ = (0_i64, (v7 as i64));
                let _ = (v21, _mm_loadu_si128(&[a1]));
                _pc = if (v5 == -1_i64) { 2 } else { 9 };
            }
            2 => {
                _pc = if ((v21.wrapping_add(0_i64)) != 0_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = free(&[(v21.wrapping_add(1_i64))]);
                _pc = 4;
            }
            4 => {
                v20 = v23;
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_736e30(&[v20]);
                _pc = 6;
            }
            6 => {
                _pc = if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = free(&[(0_i64.wrapping_add(2_i64))]);
                _pc = 8;
            }
            8 => {
                _pc = 26;
            }
            9 => {
                v32 = v5;
                v9 = ((v5.wrapping_add(24_i64)) as i128);
                let _ = (v33, (v5.wrapping_add(8_i64)));
                let _ = (ptr, (v9 as i64));
                v35 = (v5.wrapping_add(5_i64));
                _pc = if (0_i64 > 2_i64) { 10 } else { 15 };
            }
            10 => {
                let _ = ((v36.wrapping_add(0_i64)), v32);
                let _ = ((v36.wrapping_add(1_i64)), 0_i64);
                let _ = ((v36.wrapping_add(2_i64)), v21);
                let _ = ((v36.wrapping_add(3_i64)), 0_i64);
                v26 = 3_i64;
                v27 = 0_i64;
                v28 = 19_i64;
                v30 = 0_i64;
                v31 = v36;
                let _ = (((v24 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = (0_i64, 19_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 31_i64);
                v29 = 704374636545_i64;
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 2_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = (0_i64, 0_i64);
                _pc = 12;
            }
            12 => {
                v11 = 0_i64;
                _pc = if (0_i64 == 2_i64) { 13 } else { 14 };
            }
            13 => {
                v11 = 0_i64;
                _pc = 14;
            }
            14 => {
                let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [v11, (v24 as i64)]); 0_i64 });
                _pc = 15;
            }
            15 => {
                v12 = v23;
                _pc = if ((v23.wrapping_add(2_i64)) != 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 17;
            }
            17 => {
                let _ = ((v23.wrapping_add(2_i64)), -1_i64);
                let _ = (0_i64, 0_i64);
                v24 = (v21 as i128);
                v13 = (v12.wrapping_add(5_i64));
                _pc = if (v13 == (v12.wrapping_add(3_i64))) { 18 } else { 19 };
            }
            18 => {
                let _ = sub_18d620(&[(v12.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)), (v9 as i64), (v8 as i64)]);
                _pc = 19;
            }
            19 => {
                v14 = (v12.wrapping_add(4_i64));
                v15 = (48_i64.wrapping_mul(v13));
                v16 = (_mm_load_si128(&[(v24 as i64)]) as i128);
                v17 = (0_i64 as i128);
                let _ = ((v14.wrapping_add((v15.wrapping_add(32_i64)))), (0_i64.wrapping_add(2_i64)));
                let _ = ((v14.wrapping_add((v15.wrapping_add(16_i64)))), (v17 as i64));
                let _ = ((v14.wrapping_add(v15)), (v16 as i64));
                let _ = ((v12.wrapping_add(5_i64)), (v13.wrapping_add(1_i64)));
                let _ = (0_i64.wrapping_add(2_i64));
                _pc = if ((ptr.wrapping_add(0_i64)) > 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[(ptr.wrapping_add(1_i64))]);
                _pc = 21;
            }
            21 => {
                _pc = if (v32 != 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = free(&[(v33.wrapping_add(0_i64))]);
                _pc = 23;
            }
            23 => {
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_736e30(&[v23]);
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 38;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if (a4 != 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = v5;
                _pc = 30;
            }
            30 => {
                _pc = if ((a4.wrapping_add(8_i64)) != 0_i64) { 31 } else { 32 };
            }
            31 => {
                let _ = free(&[v5]);
                _pc = 32;
            }
            32 => {
                _pc = if (a1 != 0_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = free(&[(a1.wrapping_add(8_i64))]);
                _pc = 34;
            }
            34 => {
                v19 = (a1.wrapping_add(48_i64));
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 35 } else { 36 };
            }
            35 => {
                let _ = sub_736e30(&[(a1.wrapping_add(48_i64))]);
                _pc = 36;
            }
            36 => {
                _pc = if ((a1.wrapping_add(24_i64)) != 0_i64) { 37 } else { 39 };
            }
            37 => {
                v5 = (a1.wrapping_add(32_i64));
                _pc = 38;
            }
            38 => {
                let _ = free(&[v5]);
                _pc = 39;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=219 | chunks=6
#[allow(dead_code)]
struct Locals79A4D0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    fd: i64,
    n: u64,
    na: u64,
    ptr: i64,
    si128: i128,
    src: i64,
    srca: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v11: i64,
    v113: i64,
    v114: i64,
    v116: i128,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i128,
    v123: u64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i32,
    v13: i32,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i128,
    v25: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v30: u64,
    v31: u64,
    v32: u64,
    v33: u64,
    v34: u64,
    v35: u64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: u64,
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
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: u64,
    v56: i128,
    v57: i128,
    v59: i64,
    v60: u64,
    v61: i128,
    v63: i64,
    v64: i32,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i128,
    v7: u64,
    v71: i8,
    v73: i64,
    v74: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: u64,
    v87: i64,
    v88: f64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i32,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: bool,
    v96: i64,
    v97: i64,
    v98: i64,
}

// split-helper 1/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part0(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182d630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182d780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2205d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b5d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b5ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v141 = l.a4;
            let _ = sub_3b5d00(&[(l.v122 as i64)]);
            l.v117 = l.a1;
            return Some(if (((l.v122 as i64).wrapping_add(0_i64)) == -1_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_3b5d00(&[l.fd]);
            return Some(116);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.src = ((l.v122 as i64).wrapping_add(1_i64));
            l.v140 = ((l.v122 as i64).wrapping_add(0_i64));
            l.v7 = ((l.v123 as i64) as u64);
            let _ = sub_18468f0(&[l.ptr, 0_i64, 15_i64]);
            l.v8 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(10);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v9 = (l.ptr.wrapping_add(1_i64));
            l.v10 = ((l.v130 as i64).wrapping_add(0_i64));
            return Some(if ((((l.v130 as i64).wrapping_add(0_i64)) == 0_i64) || ((l.ptr.wrapping_add(1_i64)) != 47_i64)) { 7 } else { 11 });
        }
        7 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = sub_1835770(&[l.ptr, l.src, (l.v7 as i64), 0_i64, 7_i64]);
            l.v8 = (l.ptr.wrapping_add(0_i64));
            l.v9 = (l.ptr.wrapping_add(1_i64));
            l.v10 = ((l.v130 as i64).wrapping_add(0_i64));
            return Some(11);
        }
        11 => {
            let _ = sub_1835770(&[l.v124, l.v9, l.v10, 0_i64, 14_i64]);
            return Some(if (l.v8 != 0_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = free(&[l.v9]);
            return Some(13);
        }
        13 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 1881195675648_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.v139 = l.v125;
            let _ = sub_18406f0(&[l.fd, l.ptr, l.v125, l.v126]);
            l.v137 = ((l.a3 as i64) as u64);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 1_i64) { 14 } else { 16 });
        }
        14 => {
            l.v11 = l.v113;
            return Some(43);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v12 = l.a2;
            l.v13 = ((l.fd.wrapping_add(1_i64)) as i32);
            let _ = ((((l.v119.wrapping_add(0_i64)) as u32) as i64), (l.fd.wrapping_add(1_i64)));
            l.v14 = malloc(&[1024_i64]);
            return Some(if (l.v14 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(138);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v15 = l.v14;
            let _ = (l.fd, 1024_i64);
            l.v113 = l.v14;
            l.v114 = 0_i64;
            l.v16 = sub_182d630(&[(l.v13 as i64)]);
            l.v18 = ((l.v17 as i64) as u64);
            l.v19 = (0_i64 as u64);
            return Some(if ((l.v16 & 1_i64) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            l.v19 = ((l.v17 as i64) as u64);
            return Some(21);
        }
        21 => {
            return Some(if ((l.v19 as i64) >= 1025_i64) { 22 } else { 29 });
        }
        22 => {
            l.v104 = l.v16;
            l.v105 = 2048_i64;
            return Some(if ((l.v19 as i64) >= 2049_i64) { 23 } else { 24 });
        }
        23 => {
            l.v105 = (l.v19 as i64);
            return Some(24);
        }
        24 => {
            l.v106 = l.v15;
            l.v107 = l.v105;
            let _ = sub_2205d0(&[l.ptr, 1024_i64, l.v106, l.v105, 1_i64, 1_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 25 } else { 28 });
        }
        25 => {
            l.v11 = 163208757251_i64;
            l.a2 = l.v12;
            return Some(26);
        }
        26 => {
            let _ = free(&[l.v113]);
            return Some(41);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v113 = (l.ptr.wrapping_add(1_i64));
            let _ = (l.fd, l.v107);
            l.v16 = l.v104;
            return Some(29);
        }
        29 => {
            l.v20 = sub_182d780(&[l.v119, l.fd, l.v16, (l.v18 as i64)]);
            l.v22 = l.fd;
            return Some(if (l.v20 != 1_i64) { 30 } else { 37 });
        }
        30 => {
            l.v11 = l.v113;
            l.v23 = l.v114;
            let _ = close(&[(l.v13 as i64)]);
            return Some(if (l.v22 != -1_i64) { 31 } else { 35 });
        }
        31 => {
            let _ = sub_3b5ef0(&[l.fd, l.src, (l.v7 as i64), l.v11, l.v23]);
            l.a2 = l.v12;
            l.a1 = l.v117;
            return Some(if (l.v22 != 0_i64) { 32 } else { 33 });
        }
        32 => {
            let _ = free(&[l.v11]);
            return Some(33);
        }
        33 => {
            return Some(46);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.a2 = l.v12;
            return Some(42);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v11 = l.v21;
            l.a2 = l.v12;
            return Some(if (l.fd != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(26);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part1(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b5ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = close(&[(l.v13 as i64)]);
            return Some(42);
        }
        42 => {
            l.a1 = l.v117;
            return Some(43);
        }
        43 => {
            return Some(if ((((l.v11 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v11 & 3_i64) != 0_i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = (l.v11.wrapping_sub(1_i64));
            return Some(45);
        }
        45 => {
            let _ = sub_3b5ef0(&[l.fd, l.src, (l.v7 as i64), 1_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            l.v24 = (_mm_loadu_si128(&[(l.v116 as i64)]) as i128);
            let _ = (l.ptr, _mm_xor_si128(&[_mm_shuffle_epi32(&[(l.v24 as i64), 68_i64]), 0_i64]));
            l.v130 = (_mm_xor_si128(&[_mm_shuffle_epi32(&[(l.v24 as i64), 238_i64]), 0_i64]) as i128);
            l.v131 = ((l.v24 as i64) as i128);
            l.v132 = (0_i64 as i128);
            l.v133 = 0_i64;
            l.v25 = l.ptr;
            let _ = sub_1cb7710(&[l.ptr, 0_i64, 8_i64]);
            let _ = ((((l.v119.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_1cb7710(&[l.ptr, l.v119, 1_i64]);
            l.v27 = (((l.v132 as i64).wrapping_add(1_i64)) | ((l.v132 as i64).wrapping_shl((56_i64 as u32))));
            l.v28 = (((l.ptr.wrapping_add(1_i64)).wrapping_add((l.v27 ^ ((l.v130 as i64).wrapping_add(1_i64))))) as u64);
            l.v29 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(((l.v130 as i64).wrapping_add(0_i64)))) ^ ((((l.v130 as i64).wrapping_add(0_i64)) as u64).rotate_left(13_i64 as u32) as i64));
            l.v30 = (((l.v28 as i64) ^ (((l.v27 ^ ((l.v130 as i64).wrapping_add(1_i64))) as u64).rotate_left(16_i64 as u32) as i64)) as u64);
            l.v31 = ((l.v29.wrapping_add((l.v28 as i64))) as u64);
            l.v32 = (((l.v30 as i64).wrapping_add(((((l.ptr.wrapping_add(0_i64)).wrapping_add(((l.v130 as i64).wrapping_add(0_i64)))) as u64).rotate_left(32_i64 as u32) as i64))) as u64);
            l.v33 = (((l.v31 as i64) ^ ((l.v29 as u64).rotate_left(17_i64 as u32) as i64)) as u64);
            l.v34 = (((l.v32 as i64) ^ (((l.v30 as i64) as u64).rotate_left(21_i64 as u32) as i64)) as u64);
            l.v35 = (((l.v33 as i64).wrapping_add((l.v27 ^ (l.v32 as i64)))) as u64);
            l.v36 = (((l.v34 as i64).wrapping_add(((((l.v31 as i64) as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64))) as u64);
            l.v37 = ((l.v35 as i64) ^ (((l.v33 as i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v38 = ((l.v36 as i64) ^ (((l.v34 as i64) as u64).rotate_left(16_i64 as u32) as i64));
            l.v39 = ((l.v37.wrapping_add((l.v36 as i64))) as u64);
            l.v40 = (l.v38.wrapping_add((((l.v35 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v41 = ((l.v39 as i64) ^ ((l.v37 as u64).rotate_left(17_i64 as u32) as i64));
            l.v42 = (l.v40 ^ ((l.v38 as u64).rotate_left(21_i64 as u32) as i64));
            l.v43 = (l.v41.wrapping_add(l.v40));
            l.v44 = (l.v42.wrapping_add((((l.v39 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v45 = (l.v43 ^ ((l.v41 as u64).rotate_left(13_i64 as u32) as i64));
            l.v46 = (l.v44 ^ ((l.v42 as u64).rotate_left(16_i64 as u32) as i64));
            l.v47 = (l.v45.wrapping_add(l.v44));
            l.v48 = (l.v46.wrapping_add(((l.v43 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v49 = (l.v47 ^ ((l.v45 as u64).rotate_left(17_i64 as u32) as i64));
            l.v50 = (l.v48 ^ ((l.v46 as u64).rotate_left(21_i64 as u32) as i64));
            l.v51 = (l.v50.wrapping_add(((l.v47 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v52 = ((l.v49.wrapping_add(l.v48)) ^ ((l.v49 as u64).rotate_left(13_i64 as u32) as i64));
            l.v53 = (((l.v52.wrapping_add(l.v51)) ^ ((((l.v51 ^ ((l.v50 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v52 as u64).rotate_left(17_i64 as u32) as i64) ^ (((l.v52.wrapping_add(l.v51)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v54 = l.fd;
            l.v55 = (l.v113 as u64);
            l.v56 = (_mm_cvtsi32_si128(&[((l.v53 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v57 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v56 as i64), (l.v56 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.a3 = ((l.v137 as i64) as u64);
            l.v127 = l.fd;
            l.n = (l.v113 as u64);
            l.v59 = -1_i64;
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 56 });
        }
        48 => {
            l.v60 = (((l.v55 as i64) & (l.v53 as i64)) as u64);
            l.v61 = (_mm_loadu_si128(&[(l.v54.wrapping_add((l.v60 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v61 as i64), (l.v57 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(56);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v61 as i64), -1_i64])]) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(73);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v53 = ((0_i64.wrapping_add(((l.v60 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (0_i64, 16_i64);
            l.v54 = l.v127;
            l.v55 = (l.v113 as u64);
            return Some(47);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if true { 58 } else { 67 });
        }
        58 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v55 as i64) & ((l.v60 as i64).wrapping_add(0_i64))));
            return Some(if (((l.v54.wrapping_add(((-3_i64.wrapping_mul(0_i64)).wrapping_sub(2_i64)))).wrapping_add(0_i64)) == 8_i64) { 59 } else { 63 });
        }
        59 => {
            l.v63 = (l.v54.wrapping_add((-3_i64.wrapping_mul(0_i64))));
            return Some(if (((l.v63.wrapping_add(-3_i64)).wrapping_add(1_i64)) == 4918299457215745860_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(67);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v64 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v64 = ((((((l.v64 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v64 as i64));
            return Some(if ((l.v64 as i64) == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(52);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(57);
        }
        67 => {
            l.v65 = (16_i64.wrapping_mul(0_i64));
            l.v66 = ((-6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v65)).wrapping_shr((4_i64 as u32))))) as u64);
            l.v67 = ((l.v55 as i64) & ((l.v66 as i64).wrapping_sub(16_i64)));
            l.v68 = (_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v54.wrapping_sub((6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v65)).wrapping_shr((4_i64 as u32)))))))]); -1_i64 })]) as i128);
            let _ = _BitScanReverse(&[l.v65, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v54.wrapping_add(l.v67))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[(l.v68 as i64)]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v71 = (128_i64 as i8);
            return Some(if (((l.v65 ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 68 } else { 69 });
        }
        68 => {
            l.v114 = (l.v114.wrapping_add(1_i64));
            l.v71 = (-1_i64 as i8);
            return Some(69);
        }
        69 => {
            let _ = ((l.v54.wrapping_add((l.v66 as i64))), (l.v71 as i64));
            let _ = (((l.v54.wrapping_add(1_i64)).wrapping_add(l.v67)), (l.v71 as i64));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (0_i64, ((l.v63.wrapping_add(-3_i64)).wrapping_add(0_i64)));
            return Some(if (0_i64 != -1_i64) { 70 } else { 78 });
        }
        70 => {
            l.v59 = ((l.v63.wrapping_add(-2_i64)).wrapping_add(1_i64));
            l.v25 = ((l.v63.wrapping_add(-1_i64)).wrapping_add(0_i64));
            l.v118 = ((l.v63.wrapping_add(-1_i64)).wrapping_add(1_i64));
            return Some(if (0_i64 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[((l.v63.wrapping_add(-3_i64)).wrapping_add(1_i64))]);
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((l.n as i64) == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(97);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(82);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v59 = -1_i64;
            return Some(if ((l.n as i64) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(97);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part2(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18168c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b5d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v121 = l.v25;
            l.v120 = l.v59;
            l.v138 = l.a2;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 83 } else { 94 });
        }
        83 => {
            l.v73 = l.v127;
            l.v74 = (l.v127.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v127])])));
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(if (0_i64 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            l.si128 = (_mm_load_si128(&[l.v74]) as i128);
            l.v73 = (l.v73 as i64).wrapping_sub(48_i64);
            l.v74 = (l.v74 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(85);
        }
        87 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(85);
        }
        88 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v77 = (l.v73.wrapping_add((-3_i64.wrapping_mul(0_i64))));
            return Some(if (((l.v77.wrapping_add(-3_i64)).wrapping_add(0_i64)) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            let _ = free(&[((l.v77.wrapping_add(-3_i64)).wrapping_add(1_i64))]);
            return Some(90);
        }
        90 => {
            return Some(if (((l.v77.wrapping_add(-2_i64)).wrapping_add(1_i64)) != 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = free(&[((l.v77.wrapping_add(-1_i64)).wrapping_add(0_i64))]);
            return Some(92);
        }
        92 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (0_i64 != 0_i64) { 84 } else { 93 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.a1 = l.v117;
            l.a2 = l.v138;
            l.a3 = ((l.v137 as i64) as u64);
            l.v59 = l.v120;
            l.v25 = l.v121;
            return Some(if ((49_i64.wrapping_mul((l.n as i64))) != -65_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[(l.v127.wrapping_add(((-3_i64.wrapping_mul((l.n as i64))).wrapping_sub(3_i64))))]);
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if (l.v124 != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = free(&[l.v139]);
            return Some(99);
        }
        99 => {
            return Some(if (l.v140 != 0_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = free(&[l.src]);
            return Some(101);
        }
        101 => {
            let _ = sub_3b5d00(&[l.fd]);
            return Some(if (l.v59 != -1_i64) { 102 } else { 115 });
        }
        102 => {
            let _ = sub_18168c0(&[l.ptr]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 103 } else { 106 });
        }
        103 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(105);
        }
        105 => {
            return Some(112);
        }
        106 => {
            return Some(if ((WORD4(&[(l.v132 as i64)]) & 61440_i64) == 16384_i64) { 107 } else { 111 });
        }
        107 => {
            return Some(if (l.fd > 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[l.v113]);
            return Some(109);
        }
        109 => {
            l.v78 = l.v118;
            return Some(141);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (l.v59 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[l.v25]);
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v79 = l.fd;
            return Some(if (l.fd == -1_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(134);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v80 = l.v113;
            let _ = sub_1835770(&[l.ptr, l.v113, l.v114, 0_i64, 9_i64]);
            return Some(if (l.v79 != 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part3(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18168c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = free(&[l.v80]);
            return Some(121);
        }
        121 => {
            l.v59 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(134);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v25 = (l.ptr.wrapping_add(1_i64));
            l.v81 = ((l.v130 as i64).wrapping_add(0_i64));
            let _ = sub_18168c0(&[l.ptr]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 125 } else { 129 });
        }
        125 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 126 } else { 127 });
        }
        126 => {
            let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(127);
        }
        127 => {
            return Some(131);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(if ((WORD4(&[(l.v132 as i64)]) & 61440_i64) != 16384_i64) { 130 } else { 140 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if (l.v59 != 0_i64) { 132 } else { 133 });
        }
        132 => {
            let _ = free(&[l.v25]);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v59 = 1_i64;
            l.v82 = malloc(&[1_i64]);
            return Some(if (l.v82 != 0_i64) { 135 } else { 137 });
        }
        135 => {
            l.v25 = l.v82;
            let _ = (l.v82, 46_i64);
            l.v78 = 1_i64;
            return Some(141);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(138);
        }
        138 => {
            l.v88 = (sub_16c973(&[1_i64, 1024_i64]) as f64);
            return Some(166);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v78 = l.v81;
            return Some(141);
        }
        141 => {
            l.v118 = l.v78;
            let _ = sub_1835770(&[(l.v122 as i64), l.v25, l.v78, l.a2, (l.a3 as i64)]);
            l.srca = ((l.v122 as i64).wrapping_add(1_i64));
            l.na = ((l.v123 as i64) as u64);
            let _ = sub_18168c0(&[l.ptr]);
            l.v120 = l.v59;
            l.v121 = l.v25;
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 142 } else { 149 });
        }
        142 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) { 143 } else { 146 });
        }
        143 => {
            l.v83 = l.srca;
            l.v84 = (l.na as i64);
            return Some(if (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(145);
        }
        145 => {
            return Some(147);
        }
        146 => {
            l.v83 = l.srca;
            l.v84 = (l.na as i64);
            return Some(147);
        }
        147 => {
            return Some(191);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v85 = (0_i64 as u64);
            l.v86 = ((l.a3 as i64) as u64);
            return Some(150);
        }
        150 => {
            return Some(if true { 151 } else { 161 });
        }
        151 => {
            l.v87 = sub_352d40(&[46_i64, l.a2, (l.v86 as i64)]);
            l.v86 = ((l.v89 as i64) as u64);
            l.v90 = 1_i64;
            return Some(if (l.v87 != 1_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(168);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(if ((l.a2.wrapping_add((l.v86 as i64))) == 46_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(161);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if ((l.a3 as i64) < (l.v86 as i64)) { 158 } else { 160 });
        }
        158 => {
            return Some(168);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part4(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18168c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(150);
        }
        161 => {
            return Some(if ((l.v86 as i64) == 0_i64) { 162 } else { 164 });
        }
        162 => {
            l.v85 = (0_i64 as u64);
            return Some(168);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v85 = (((l.a3 as i64).wrapping_sub((l.v86 as i64))) as u64);
            return Some(if ((l.a3 as i64) < (l.v86 as i64)) { 165 } else { 167 });
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = sub_1726a0(&[l.a2, (l.a3 as i64), 0_i64, (l.v86 as i64), 0_i64, (l.v88 as i64)]);
            return Some(167);
        }
        167 => {
            l.v90 = ((l.v86 as i64).wrapping_add(l.a2));
            l.a3 = ((l.v86 as i64) as u64);
            return Some(168);
        }
        168 => {
            let _ = ((l.v142.wrapping_add(0_i64)), l.a2);
            let _ = ((l.v142.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((l.v119.wrapping_add(0_i64)), l.v90);
            let _ = ((l.v119.wrapping_add(1_i64)), (l.v85 as i64));
            l.v91 = (1_i64 as i32);
            return Some(169);
        }
        169 => {
            return Some(if true { 170 } else { 187 });
        }
        170 => {
            l.v128 = ((l.v91 as i64) as i32);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v142);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v130 as i64).wrapping_add(0_i64)), (l.v128 as i64));
            let _ = (((l.v130 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), l.v119);
            let _ = (((l.v131 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.fd, 0_i64, l.ptr]);
            l.v92 = l.v113;
            let _ = sub_1835770(&[l.v124, l.v121, l.v118, l.v113, l.v114]);
            return Some(if (l.fd != 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = free(&[l.v92]);
            return Some(172);
        }
        172 => {
            l.v93 = l.v124;
            l.v83 = l.v125;
            l.v94 = l.v126;
            let _ = sub_18168c0(&[l.ptr]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) != 2_i64) { 173 } else { 177 });
        }
        173 => {
            return Some(if (l.v93 != 0_i64) { 174 } else { 175 });
        }
        174 => {
            let _ = free(&[l.v83]);
            return Some(175);
        }
        175 => {
            return Some(183);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 178 } else { 179 });
        }
        178 => {
            let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(179);
        }
        179 => {
            return Some(if (l.v93 != -1_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(187);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(if (0_i64 == 1000_i64) { 184 } else { 186 });
        }
        184 => {
            l.v94 = (l.na as i64);
            l.v83 = l.srca;
            l.a1 = l.v117;
            return Some(190);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(169);
        }
        187 => {
            l.v95 = ((if (((l.v122 as i64).wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.v122 as i64).wrapping_add(0_i64)), l.v93);
            let _ = (((l.v122 as i64).wrapping_add(1_i64)), l.v83);
            l.v123 = (l.v94 as u64);
            l.a1 = l.v117;
            return Some(if (!((l.v95 as i64) != 0_i64)) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[l.srca]);
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v84 = l.v94;
            return Some(191);
        }
        191 => {
            l.v96 = l.v141;
            l.v97 = (l.v141.wrapping_add(1_i64));
            l.v98 = sub_1848220(&[l.v83, l.v84, l.v97, (l.v141.wrapping_add(2_i64))]);
            return Some(if (l.v96 != 0_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[l.v97]);
            return Some(193);
        }
        193 => {
            return Some(if (l.v98 != 0_i64) { 194 } else { 208 });
        }
        194 => {
            let _ = ((l.v119.wrapping_add(0_i64)), l.v98);
            return Some(if (0_i64 != 0_i64) { 195 } else { 200 });
        }
        195 => {
            l.v124 = l.v83;
            l.v125 = l.v84;
            let _ = (l.fd, l.v124);
            l.v113 = 0_i64;
            l.v114 = l.v119;
            let _ = (0_i64, 0_i64);
            let _ = ((l.v132 as i64), 1_i64);
            let _ = (((l.v132 as i64).wrapping_add(1_i64)), 0_i64);
            l.v133 = 19_i64;
            l.v135 = 0_i64;
            l.v136 = l.fd;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v130 = (0_i64 as i128);
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v131 as i64).wrapping_add(1_i64)), 31_i64);
            l.v134 = 1202590842881_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = (0_i64, 0_i64);
            return Some(197);
        }
        197 => {
            l.v100 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 198 } else { 199 });
        }
        198 => {
            l.v100 = 0_i64;
            return Some(199);
        }
        199 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v100, l.ptr]); 0_i64 });
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x79a4d0 | source=crates/kr-app/src/play/share.rs:264 | blocks=200..219
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79a4d0_part5(l: &mut Locals79A4D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (l.fd, l.v83);
            l.v113 = l.v84;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.fd);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v130 as i64).wrapping_add(0_i64)), l.v119);
            let _ = (((l.v130 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.a1.wrapping_add(8_i64)), 0_i64, l.ptr]);
            let _ = (l.a1, 1_i64);
            l.v101 = l.v120;
            return Some(if (((((l.v119.wrapping_add(0_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v119.wrapping_add(0_i64)) & 3_i64) != 0_i64)) { 201 } else { 202 });
        }
        201 => {
            let _ = ((l.v119.wrapping_add(0_i64)).wrapping_sub(1_i64));
            return Some(202);
        }
        202 => {
            return Some(if (((l.v122 as i64).wrapping_add(0_i64)) != 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = free(&[l.v83]);
            return Some(204);
        }
        204 => {
            return Some(if (l.v101 != 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(216);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(218);
        }
        208 => {
            return Some(if (0_i64 >= 3_i64) { 209 } else { 214 });
        }
        209 => {
            l.v124 = l.v83;
            l.v125 = l.v84;
            let _ = (l.fd, l.v124);
            l.v113 = 0_i64;
            let _ = ((l.v132 as i64), 3_i64);
            let _ = (((l.v132 as i64).wrapping_add(1_i64)), 0_i64);
            l.v133 = 19_i64;
            l.v135 = 0_i64;
            l.v136 = l.fd;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v130 = (0_i64 as i128);
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v131 as i64).wrapping_add(1_i64)), 31_i64);
            l.v134 = 1185410973697_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = (0_i64, 0_i64);
            return Some(211);
        }
        211 => {
            l.v103 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 212 } else { 213 });
        }
        212 => {
            l.v103 = 0_i64;
            return Some(213);
        }
        213 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v103, l.ptr]); 0_i64 });
            return Some(214);
        }
        214 => {
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v123 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v122 as i64)]));
            let _ = (l.a1, 0_i64);
            return Some(if (l.v120 != 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(216);
        }
        216 => {
            let _ = free(&[l.v121]);
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x79a4d0 | size=3860B | source=crates/kr-app/src/play/share.rs:264
// attributed_module=kr_app::play::share | attr_crate=kr-app | attr_source=crates/kr-app/src/play/share.rs:264 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79a4d0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64) {
    let mut l = Locals79A4D0 {
        a1,
        a2,
        a3,
        a4,
        fd: 0_i64,
        n: 0_u64,
        na: 0_u64,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        srca: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v11: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v116: 0_i128,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i128,
        v123: 0_u64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i32,
        v13: 0_i32,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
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
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i128,
        v57: 0_i128,
        v59: 0_i64,
        v60: 0_u64,
        v61: 0_i128,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i128,
        v7: 0_u64,
        v71: 0_i8,
        v73: 0_i64,
        v74: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0.0_f64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i32,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: false,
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
            0 => sub_79a4d0_part0(&mut l, _pc),
            1 => sub_79a4d0_part1(&mut l, _pc),
            2 => sub_79a4d0_part2(&mut l, _pc),
            3 => sub_79a4d0_part3(&mut l, _pc),
            4 => sub_79a4d0_part4(&mut l, _pc),
            5 => sub_79a4d0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
