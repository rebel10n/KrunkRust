// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/demo.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x60b100 | source=crates/kr-app/src/play/demo.rs:55 | blocks=71 | chunks=2
#[allow(dead_code)]
struct Locals60B100 {
    a1: i64,
    a2: i64,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i8,
    v22: i64,
    v24: i64,
    v25: i8,
    v26: i64,
    v27: i8,
    v28: i64,
    v29: i64,
    v3: i128,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v38: i64,
    v39: i64,
    v4: i128,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v5: i64,
    v6: i8,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: bool,
}

// split-helper 1/2 | addr=0x60b100 | source=crates/kr-app/src/play/demo.rs:55 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60b100_part0(l: &mut Locals60B100, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(1512_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(1512_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            l.v3 = ((l.a1.wrapping_add(8_i64)) as i128);
            l.v4 = ((l.a1.wrapping_add(32_i64)) as i128);
            let _ = ((l.a1.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(64_i64)), 13_i64);
            let _ = ((l.a1.wrapping_add(72_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(88_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(112_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 72340172838076673_i64);
            let _ = ((l.a1.wrapping_add(136_i64)), (l.v3 as i64));
            let _ = ((l.a1.wrapping_add(152_i64)), (l.a1.wrapping_add(56_i64)));
            let _ = ((l.a1.wrapping_add(160_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(192_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            let _ = sub_5eb560(&[l.v36, (l.a1.wrapping_add(88_i64)), l.a2]);
            l.v5 = l.v36;
            return Some(if (l.v36 == -2_i64) { 6 } else { 8 });
        }
        6 => {
            l.v6 = (3_i64 as i8);
            return Some(66);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v7 = l.ptr;
            l.v8 = l.v38;
            l.v34 = l.v39;
            l.v28 = l.v40;
            l.v9 = l.v41;
            l.v43 = l.v42;
            let _ = sub_5e8e10(&[(l.a1.wrapping_add(88_i64))]);
            return Some(if (l.v5 == -1_i64) { 9 } else { 10 });
        }
        9 => {
            l.v33 = 1_i64;
            l.v29 = l.v7;
            l.v14 = l.v8;
            l.v11 = l.v34;
            l.v5 = -1_i64;
            return Some(36);
        }
        10 => {
            l.v30 = l.v7;
            return Some(if ((l.v43.wrapping_sub(200_i64)) >= 100_i64) { 11 } else { 24 });
        }
        11 => {
            l.v33 = 1_i64;
            l.v36 = l.v5;
            l.ptr = l.v7;
            l.v38 = l.v8;
            l.v39 = l.v34;
            l.v40 = l.v28;
            l.v41 = l.v9;
            l.v42 = l.v43;
            let _ = ((l.v44.wrapping_add(0_i64)), l.v42);
            let _ = ((l.v44.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v45, 0_i64, l.v44]);
            l.v29 = (l.v45.wrapping_add(0_i64));
            l.v31 = (l.v45.wrapping_add(1_i64));
            l.v35 = (l.v45.wrapping_add(2_i64));
            return Some(if (l.v36 != 0_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = free(&[l.ptr]);
            return Some(13);
        }
        13 => {
            l.v15 = l.v40;
            l.v16 = l.v41;
            return Some(if (l.v41 != 0_i64) { 14 } else { 21 });
        }
        14 => {
            l.v17 = (l.v40.wrapping_add(32_i64));
            return Some(15);
        }
        15 => {
            return Some(if ((l.v17.wrapping_sub(4_i64)) != 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = free(&[(l.v17.wrapping_sub(3_i64))]);
            return Some(17);
        }
        17 => {
            return Some(if ((l.v17.wrapping_sub(1_i64)) != 0_i64) { 18 } else { 19 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v17 = (l.v17 as i64).wrapping_add(6_i64);
            l.v16 = (l.v16 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v16 != 0_i64) { 15 } else { 20 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(if (l.v39 != 0_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = free(&[l.v15]);
            return Some(23);
        }
        23 => {
            l.v14 = l.v31;
            l.v11 = l.v35;
            return Some(35);
        }
        24 => {
            l.v11 = l.v8;
            l.v12 = l.v34;
            return Some(if (l.v9 != 0_i64) { 25 } else { 32 });
        }
        25 => {
            l.v13 = (l.v28.wrapping_add(4_i64));
            return Some(26);
        }
        26 => {
            return Some(if ((l.v13.wrapping_sub(4_i64)) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = free(&[(l.v13.wrapping_sub(3_i64))]);
            l.v12 = l.v34;
            return Some(28);
        }
        28 => {
            return Some(if ((l.v13.wrapping_sub(1_i64)) != 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v12 = l.v34;
            return Some(30);
        }
        30 => {
            l.v13 = (l.v13 as i64).wrapping_add(6_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v9 != 0_i64) { 26 } else { 31 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (l.v12 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = free(&[l.v28]);
            return Some(34);
        }
        34 => {
            l.v33 = 0_i64;
            l.v29 = l.v5;
            l.v14 = l.v30;
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v18 = (l.a1.wrapping_add(48_i64));
            l.v19 = (l.v18.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v18.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_220730(&[(l.v18.wrapping_add(16_i64))]);
            l.v19 = (l.v18.wrapping_add(16_i64));
            return Some(38);
        }
        38 => {
            l.v20 = l.v11;
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 39 } else { 44 });
        }
        39 => {
            l.v24 = l.v19;
            l.v25 = (sub_220540(&[l.v10]) as i8);
            l.v19 = l.v24;
            l.v21 = (((l.v25 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v18.wrapping_add(20_i64)) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x60b100 | source=crates/kr-app/src/play/demo.rs:55 | blocks=40..71
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60b100_part1(l: &mut Locals60B100, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d1aef5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(48);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v36 = l.v19;
            l.ptr = (((((l.ptr as i64) >> 8) << 8) | (((l.v21 as i64) as u8) as i64)));
            let _ = sub_172770(&[0_i64, 43_i64, l.v36, 0_i64, 0_i64]);
            return Some(44);
        }
        44 => {
            l.v21 = (0_i64 as i8);
            return Some(if ((l.v18.wrapping_add(20_i64)) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(43);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (((l.v18.wrapping_add(24_i64)) != 2_i64) && ((l.v18.wrapping_add(32_i64)) != 0_i64)) { 49 } else { 50 });
        }
        49 => {
            l.v32 = l.v14;
            l.v22 = l.v19;
            let _ = free(&[(l.v18.wrapping_add(40_i64))]);
            l.v19 = l.v22;
            l.v14 = l.v32;
            return Some(50);
        }
        50 => {
            let _ = ((l.v18.wrapping_add(24_i64)), l.v33);
            let _ = ((l.v18.wrapping_add(32_i64)), l.v29);
            let _ = ((l.v18.wrapping_add(40_i64)), l.v14);
            let _ = ((l.v18.wrapping_add(48_i64)), l.v20);
            return Some(if (((l.v21 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 51 } else { 54 });
        }
        51 => {
            l.v26 = l.v19;
            l.v27 = (sub_220540(&[l.v10]) as i8);
            l.v19 = l.v26;
            return Some(if ((l.v27 as i64) == 0_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = ((l.v18.wrapping_add(20_i64)), 1_i64);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if (_InterlockedExchange(&[l.v19, 0_i64]) == 2_i64) { 55 } else { 59 });
        }
        55 => {
            let _ = syscall(&[202_i64, l.v19, 129_i64, 1_i64]);
            return Some(if (l.a1 == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(61);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(69);
        }
        59 => {
            return Some(if (l.a1 == 0_i64) { 60 } else { 68 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if ((l.a1.wrapping_add(24_i64)) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[(l.a1.wrapping_add(32_i64))]);
            return Some(63);
        }
        63 => {
            l.v6 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(48_i64))]) == 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_d1aef5(&[(l.a1.wrapping_add(48_i64))]);
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = ((l.a1.wrapping_add(1512_i64)), (l.v6 as i64));
            l._ret = ((if (l.v5 == -2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return None;
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(61);
        }
        70 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x60b100 | size=1137B | source=crates/kr-app/src/play/demo.rs:55
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_60b100(mut a1: i64, mut a2: i64) -> bool {
    let mut l = Locals60B100 {
        a1,
        a2,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i64,
        v24: 0_i64,
        v25: 0_i8,
        v26: 0_i64,
        v27: 0_i8,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i128,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v5: 0_i64,
        v6: 0_i8,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: false,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_60b100_part0(&mut l, _pc),
            1 => sub_60b100_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
