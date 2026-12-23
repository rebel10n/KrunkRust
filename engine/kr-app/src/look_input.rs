// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/look_input.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=208 | chunks=6
#[allow(dead_code)]
struct Locals5FFB00 {
    a1: i64,
    a2: i64,
    a3: i32,
    ptr: i64,
    result: i64,
    v10: i32,
    v11: i64,
    v12: i8,
    v14: i64,
    v15: i64,
    v16: bool,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u128,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i32,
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
    v41: i128,
    v42: i64,
    v43: i8,
    v44: u64,
    v45: u64,
    v46: f64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i8,
    v51: i64,
    v52: i64,
    v53: f64,
    v54: i64,
    v55: bool,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i8,
    v61: i64,
    v62: i64,
    v64: i8,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part0(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ff370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v63;
            return Some(if (((l.a3 as i64) == 0_i64) || (((l.a1.wrapping_add(99_i64)) == 0_i64) || (((l.a1.wrapping_add(100_i64)) != 0_i64) || (((l.a1.wrapping_add(96_i64)) != 0_i64) || (((l.a1.wrapping_add(49_i64)) != 1_i64) || (((l.a1.wrapping_add(48_i64)) != 0_i64) || (((l.a1.wrapping_add(50_i64)) != 0_i64) || ((l.a1.wrapping_add(101_i64)) == 0_i64)))))))) { 1 } else { 3 });
        }
        1 => {
            l._ret = sub_5ff370(&[]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v3 != 0_i64) { 4 } else { 57 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v4 = (l.v3.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v3.wrapping_add(4_i64)), 1_i64, 0_i64]) != 0_i64) { 6 } else { 7 });
        }
        6 => {
            l.v48 = l.a1;
            let _ = sub_220730(&[(l.v3.wrapping_add(16_i64))]);
            l.a1 = l.v48;
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 8 } else { 15 });
        }
        8 => {
            l.v49 = l.a1;
            l.v50 = (sub_220540(&[l.a1]) as i8);
            l.v6 = ((l.v3.wrapping_add(104_i64)) as i8);
            return Some(if ((l.v50 as i64) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            l.a1 = l.v49;
            return Some(22);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v5 = (l.v3.wrapping_add(20_i64));
            l.a1 = l.v49;
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(22);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(19);
        }
        15 => {
            l.v5 = (l.v3.wrapping_add(20_i64));
            l.v6 = ((l.v3.wrapping_add(104_i64)) as i8);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(22);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v51 = l.a1;
            return Some(if (sub_220540(&[l.a1]) == 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = (l.v5, 1_i64);
            return Some(21);
        }
        21 => {
            l.a1 = l.v51;
            return Some(22);
        }
        22 => {
            l.result = _InterlockedExchange(&[l.v4, 0_i64]);
            return Some(if (l.result == 2_i64) { 23 } else { 27 });
        }
        23 => {
            l.v52 = l.a1;
            l.result = syscall(&[202_i64, l.v4, 129_i64, 1_i64]);
            l.a1 = l.v52;
            return Some(if ((l.v6 as i64) != 0_i64) { 24 } else { 26 });
        }
        24 => {
            l._ret = l.result;
            return None;
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(31);
        }
        27 => {
            return Some(if ((l.v6 as i64) != 0_i64) { 28 } else { 30 });
        }
        28 => {
            l._ret = l.result;
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v8 = l.a1;
            let _ = ((l.a1.wrapping_add(56_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v8.wrapping_add(64_i64)), (l.v10 as i64));
            l.v11 = (l.v8.wrapping_add(72_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v11.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 32 } else { 40 });
        }
        32 => {
            let _ = sub_220730(&[(l.v11.wrapping_add(16_i64))]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 33 } else { 39 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v12 = (0_i64 as i8);
            return Some(if ((l.v11.wrapping_add(106_i64)) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(46);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(50);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part1(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(34);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v12 = ((sub_220540(&[l.v9]) ^ 1_i64) as i8);
            return Some(if ((l.v11.wrapping_add(106_i64)) == 0_i64) { 45 } else { 49 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if ((l.v11.wrapping_add(104_i64)) != 1_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = ((l.v11.wrapping_add(104_i64)), 1_i64);
            let _ = _InterlockedIncrement(&[(l.v11.wrapping_add(112_i64))]);
            let _ = syscall(&[202_i64, (l.v11.wrapping_add(112_i64)), 129_i64, 2147483647_i64]);
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if (((l.v12 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v9]) == 0_i64))) { 51 } else { 52 });
        }
        51 => {
            let _ = ((l.v11.wrapping_add(20_i64)), 1_i64);
            return Some(52);
        }
        52 => {
            l.result = _InterlockedExchange(&[(l.v11.wrapping_add(16_i64)), 0_i64]);
            return Some(if (l.result == 2_i64) { 53 } else { 55 });
        }
        53 => {
            l._ret = syscall(&[202_i64, (l.v11.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            l._ret = l.result;
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v54 = l.a1;
            let _ = sub_b70a60(&[l.v59, 0_i64, 15_i64]);
            return Some(if (l.v59 == -1_i64) { 58 } else { 59 });
        }
        58 => {
            l.v16 = (0_i64 != 0_i64);
            return Some(62);
        }
        59 => {
            l.v16 = ((if ((l.v61 == (0_i64.wrapping_add(1_i64))) && (l.ptr == 48_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v59 != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = free(&[l.ptr]);
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.a1 = l.v54;
            return Some(if ((l.a2 != 0_i64) && (!((l.v16 as i64) != 0_i64))) { 63 } else { 201 });
        }
        63 => {
            l.v17 = l.a2;
            return Some(if (l.a2 != 0_i64) { 64 } else { 82 });
        }
        64 => {
            l.v18 = (l.v17.wrapping_add(88_i64));
            l.v19 = (l.v17.wrapping_add(96_i64));
            return Some(if (l.v19 == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(73);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if (_InterlockedIncrement64(&[l.v19]) > 0_i64) { 68 } else { 80 });
        }
        68 => {
            l.v20 = (l.v17.wrapping_add(96_i64));
            l.v19 = (l.v20.wrapping_add(16_i64));
            return Some(if (l.v19 == 0_i64) { 69 } else { 70 });
        }
        69 => {
            l.v18 = 0_i64;
            return Some(70);
        }
        70 => {
            return Some(if (_InterlockedDecrement64(&[l.v20]) == 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = sub_1cf6440(&[l.v20]);
            l.a1 = l.v54;
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (l.v18 == 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_172730(&[0_i64, 29_i64, 0_i64, l.v19, l.v14, l.v15]);
            return Some(75);
        }
        75 => {
            l.v3 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v3 != 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(5);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(202);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part2(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = BUG(&[]);
            return Some(82);
        }
        82 => {
            l.v21 = (((l.a2.wrapping_add(1_i64)).wrapping_add(784_i64)) as i32);
            l.v22 = malloc(&[4_i64]);
            return Some(if (l.v22 == 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(84);
        }
        84 => {
            l.v23 = l.v22;
            let _ = (l.v22, (l.v21 as i64));
            l.v24 = malloc(&[120_i64]);
            return Some(if (l.v24 == 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_16c986(&[8_i64, 120_i64]);
            return Some(86);
        }
        86 => {
            l.v3 = l.v24;
            let _ = (l.v24, 1_i64);
            let _ = ((l.v24.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v24.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(20_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(14_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(18_i64)), -1_i64);
            let _ = ((l.v24.wrapping_add(28_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(103_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v24]) <= 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(81);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = ((l.v25 as i64), malloc(&[7_i64]));
            return Some(if ((l.v25 as i64) == 0_i64) { 90 } else { 92 });
        }
        90 => {
            l.v53 = (sub_16c973(&[1_i64, 7_i64]) as f64);
            l._ret = sub_600430(&[(l.v53 as i64)]);
            return None;
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = (((l.v25 as i64).wrapping_add(3_i64)), 1802465132_i64);
            let _ = ((l.v25 as i64), 1814917739_i64);
            l.v59 = 0_i64;
            l.v61 = 0_i64;
            l.v62 = (l.v25 as i64);
            let _ = (0_i64, 0_i64);
            l.v64 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 93 } else { 147 });
        }
        93 => {
            l.v28 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(94);
        }
        94 => {
            l.v34 = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if (l.v34 == -1_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = sub_224dc0(&[l.v27, l.v61, ((l.v25 as i64).wrapping_add(1_i64)), l.v26]);
            return Some(97);
        }
        97 => {
            l.v27 = (l.v34.wrapping_add(1_i64));
            l.v35 = l.v34;
            l.v34 = _InterlockedCompareExchange64(&[0_i64, (l.v34.wrapping_add(1_i64)), l.v34]);
            return Some(if (l.v35 != l.v34) { 95 } else { 98 });
        }
        98 => {
            l.v55 = ((l.v16 as i64) != 0_i64);
            l.v36 = sub_1831930(&[l.v27, l.v61]);
            l.v56 = l.v36;
            let _ = sub_18465d0(&[l.v65, l.v56]);
            l.v37 = malloc(&[48_i64]);
            return Some(if (l.v37 == 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(100);
        }
        100 => {
            l.v38 = l.v37;
            let _ = (l.v37, 1_i64);
            let _ = ((l.v37.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v37.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v37]) <= 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(81);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v39 = malloc(&[80_i64]);
            return Some(if (l.v39 == 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = sub_16c986(&[8_i64, 80_i64]);
            return Some(105);
        }
        105 => {
            l.v40 = l.v39;
            l.v41 = (l.v65 as i128);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.v65.wrapping_add(2_i64)));
            let _ = (l.v39, (l.v41 as i64));
            let _ = ((l.v39.wrapping_add(4_i64)), l.v23);
            let _ = ((l.v39.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(6_i64)), l.v3);
            let _ = ((l.v39.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(16_i64)), 500000_i64);
            let _ = ((l.v39.wrapping_add(9_i64)), l.v38);
            return Some(if (_InterlockedIncrement64(&[l.v36]) <= 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(81);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v42 = malloc(&[24_i64]);
            return Some(if (l.v42 == 0_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(110);
        }
        110 => {
            let _ = (l.v42, l.v36);
            let _ = ((l.v42.wrapping_add(1_i64)), l.v40);
            let _ = ((l.v42.wrapping_add(2_i64)), 0_i64);
            l.v43 = (sub_1832060(&[(l.v28 as i64), l.v42]) as i8);
            l.v45 = ((l.v44 as i64) as u64);
            return Some(if (((l.v43 as i64) & 1_i64) == 0_i64) { 111 } else { 117 });
        }
        111 => {
            let _ = pthread_detach(&[(l.v44 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v36]) == 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = sub_182f2d0(&[l.v36]);
            return Some(113);
        }
        113 => {
            return Some(if (_InterlockedDecrement64(&[l.v38]) == 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_1c801d0(&[l.v38]);
            return Some(115);
        }
        115 => {
            let _ = sub_600430(&[(l.v46 as i64)]);
            l.a1 = l.v54;
            let _ = ((l.v54.wrapping_add(72_i64)), l.v3);
            return Some(5);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if (_InterlockedDecrement64(&[l.v38]) != 0_i64) { 118 } else { 126 });
        }
        118 => {
            return Some(if (_InterlockedDecrement64(&[l.v36]) != 0_i64) { 119 } else { 125 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part3(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v16 = ((l.v55 as i64) != 0_i64);
            return Some(if (_InterlockedDecrement64(&[l.v3]) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(132);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(142);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(130);
        }
        126 => {
            let _ = sub_1c801d0(&[l.v38]);
            return Some(if (_InterlockedDecrement64(&[l.v36]) != 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(120);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = sub_182f2d0(&[l.v36]);
            l.v16 = ((l.v55 as i64) != 0_i64);
            return Some(if (_InterlockedDecrement64(&[l.v3]) == 0_i64) { 131 } else { 141 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = sub_1cf6440(&[l.v3]);
            l.v56 = (l.v45 as i64);
            return Some(if (0_i64 <= 1_i64) { 133 } else { 138 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(if (((((l.v45 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v45 as i64) & 3_i64) != 0_i64)) { 135 } else { 136 });
        }
        135 => {
            let _ = ((l.v45 as i64).wrapping_sub(1_i64));
            return Some(136);
        }
        136 => {
            l.a1 = l.v54;
            return Some(202);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            let _ = ((l.v65.wrapping_add(0_i64)), l.v56);
            let _ = ((l.v65.wrapping_add(1_i64)), 0_i64);
            l.v59 = 0_i64;
            l.ptr = 0_i64;
            l.v61 = 0_i64;
            l.v62 = 18_i64;
            let _ = (0_i64, 0_i64);
            let _ = sub_600450(&[0_i64, l.v65, 2_i64, l.v59]);
            l.v45 = (l.v56 as u64);
            return Some(134);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v56 = (l.v45 as i64);
            return Some(if (0_i64 <= 1_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(134);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(139);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = sub_18468f0(&[l.v66, 0_i64, 14_i64]);
            l.v29 = l.v66;
            return Some(if (l.v66 == -1_i64) { 148 } else { 150 });
        }
        148 => {
            l.v28 = (2097152_i64 as u64);
            return Some(188);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v30 = l.v67;
            let _ = sub_34ea90(&[l.v56, l.v67, l.v68]);
            return Some(if (l.v56 != 1_i64) { 151 } else { 195 });
        }
        151 => {
            l.v26 = l.v58;
            return Some(if (l.v58 != 0_i64) { 152 } else { 194 });
        }
        152 => {
            return Some(if (l.v58 != 1_i64) { 153 } else { 190 });
        }
        153 => {
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((l.v57 as u8) as i64))) as i32);
            return Some(154);
        }
        154 => {
            l.v27 = (if ((l.v31 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            let _ = (((l.v25 as i64).wrapping_add(1_i64)), (l.v58.wrapping_sub(l.v27)));
            l.v32 = (l.v57.wrapping_add(l.v27));
            return Some(if ((l.v58.wrapping_sub(l.v27)) >= 17_i64) { 155 } else { 167 });
        }
        155 => {
            l.v26 = (l.v27.wrapping_sub(l.v58));
            l.v28 = (0_i64 as u64);
            l.v27 = 10_i64;
            l.v33 = 0_i64;
            return Some(156);
        }
        156 => {
            return Some(if ((l.v33.wrapping_add(l.v26)) != 0_i64) { 157 } else { 166 });
        }
        157 => {
            l.v25 = ((10_i64.wrapping_mul((l.v28 as i64))) as u128);
            return Some(if (is_mul_ok(&[10_i64, (l.v28 as i64)]) != 0_i64) { 158 } else { 164 });
        }
        158 => {
            let _ = (((l.v25 as i64).wrapping_add(1_i64)), ((l.v32.wrapping_add(l.v33)).wrapping_sub(48_i64)));
            l.v28 = ((((l.v25 as i64).wrapping_add(1_i64)).wrapping_add((l.v25 as i64))) as u64);
            l.v25 = ((((((l.v25 as i64) >> 8) << 8) | (((if (((l.v25 as i64).wrapping_add(1_i64)) as u64).overflowing_add((l.v25 as i64) as u64).1 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if (DWORD2(&[(l.v25 as i64)]) <= 9_i64) { 159 } else { 163 });
        }
        159 => {
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v25 as i64) == 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part4(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(156);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(196);
        }
        165 => {
            return Some(156);
        }
        166 => {
            return Some(183);
        }
        167 => {
            return Some(if (((l.v25 as i64).wrapping_add(1_i64)) == 0_i64) { 168 } else { 173 });
        }
        168 => {
            l.v28 = (0_i64 as u64);
            return Some(if (l.v29 == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(188);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(186);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v26 = (l.v27.wrapping_sub(l.v58));
            l.v28 = (0_i64 as u64);
            let _ = ((l.v25 as i64), 0_i64);
            return Some(174);
        }
        174 => {
            return Some(if true { 175 } else { 182 });
        }
        175 => {
            let _ = (((l.v25 as i64).wrapping_add(1_i64)), ((l.v32.wrapping_add((l.v25 as i64))).wrapping_sub(48_i64)));
            return Some(if (DWORD2(&[(l.v25 as i64)]) > 9_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(182);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v27 = (5_i64.wrapping_mul((l.v28 as i64)));
            l.v28 = ((DWORD2(&[(l.v25 as i64)]).wrapping_add((10_i64.wrapping_mul((l.v28 as i64))))) as u64);
            let _ = ((l.v25 as i64), ((l.v25 as i64).wrapping_add(1_i64)));
            let _ = (((l.v25 as i64).wrapping_add(1_i64)), ((l.v25 as i64).wrapping_add(l.v26)));
            return Some(if (((l.v25 as i64).wrapping_add(l.v26)) == 0_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(184);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(174);
        }
        182 => {
            l.v28 = (2097152_i64 as u64);
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(if (l.v29 != 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = free(&[l.v30]);
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            let _ = (0_i64, ((l.v28 as i64).wrapping_add(1_i64)));
            return Some(94);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v31 = (l.v57 as i32);
            return Some(if (((l.v31 as i64) != 43_i64) && ((l.v31 as i64) != 45_i64)) { 191 } else { 193 });
        }
        191 => {
            return Some(154);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v28 = (2097152_i64 as u64);
            return Some(if (l.v29 == 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(188);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(186);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x5ffb00 | source=crates/kr-app/src/look_input.rs:170 | blocks=200..208
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5ffb00_part5(l: &mut Locals5FFB00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.result = 0_i64;
            return Some(if (0_i64 > 2_i64) { 203 } else { 206 });
        }
        203 => {
            l.v47 = 0_i64;
            return Some(if ((l.v16 as i64) != 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v47 = 0_i64;
            return Some(205);
        }
        205 => {
            l.v56 = l.v47;
            l.v57 = ((8_i64.wrapping_mul((if (l.v16 as i64) == 0_i64 { 1_i64 } else { 0_i64 }))).wrapping_add(10_i64));
            let _ = ((l.v65.wrapping_add(0_i64)), l.v56);
            let _ = ((l.v65.wrapping_add(1_i64)), 0_i64);
            l.v59 = 0_i64;
            l.ptr = 0_i64;
            l.v61 = 0_i64;
            l.v62 = 18_i64;
            let _ = (0_i64, 0_i64);
            l.result = sub_600450(&[0_i64, l.v65, 3_i64, l.v59]);
            l.a1 = l.v54;
            return Some(206);
        }
        206 => {
            let _ = ((l.a1.wrapping_add(96_i64)), 1_i64);
            l._ret = l.result;
            return None;
        }
        207 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5ffb00 | size=2338B | source=crates/kr-app/src/look_input.rs:170
// attributed_module=kr_app::look_input | attr_crate=kr-app | attr_source=crates/kr-app/src/look_input.rs:170 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5ffb00(mut a1: i64, mut a2: i64, mut a3: i32) -> i64 {
    let mut l = Locals5FFB00 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0_i32,
        v11: 0_i64,
        v12: 0_i8,
        v14: 0_i64,
        v15: 0_i64,
        v16: false,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i32,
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
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i8,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i8,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0.0_f64,
        v54: 0_i64,
        v55: false,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v64: 0_i8,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5ffb00_part0(&mut l, _pc),
            1 => sub_5ffb00_part1(&mut l, _pc),
            2 => sub_5ffb00_part2(&mut l, _pc),
            3 => sub_5ffb00_part3(&mut l, _pc),
            4 => sub_5ffb00_part4(&mut l, _pc),
            5 => sub_5ffb00_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
