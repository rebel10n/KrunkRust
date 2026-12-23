// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/script.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x10699e0 | source=crates/kr-sim/src/script.rs:1620 | blocks=113 | chunks=3
#[allow(dead_code)]
struct Locals10699E0 {
    a1: i64,
    ptr: i64,
    result: f64,
    v1: u64,
    v10: i32,
    v11: u32,
    v12: i64,
    v13: i8,
    v14: f64,
    v16: i64,
    v17: i32,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i32,
    v22: i64,
    v23: i32,
    v24: i32,
    v25: i32,
    v26: i8,
    v27: i32,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: f64,
    v31: f64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: f64,
    v36: i64,
    v37: f64,
    v38: i64,
    v4: i64,
    v40: i64,
    v5: i8,
    v6: i64,
    v7: u32,
    v8: i32,
    v9: i32,
    _ret: f64,
}

// split-helper 1/3 | addr=0x10699e0 | source=crates/kr-sim/src/script.rs:1620 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10699e0_part0(l: &mut Locals10699E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6c6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_e6c6f0(&[0_i64, 0_i64]);
            let _ = ((l.v1 as i64), ((1.0_f64).to_bits() as i64));
            return Some(if (l.v40 == 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v35 = ((l.v1 as i64) as f64);
            let _ = sub_35b2c0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v13 = ((l.v36.wrapping_add(0_i64)) as i8);
            l.v14 = ((l.v37 as i64) as f64);
            return Some(106);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v2 = (l.v40.wrapping_add(l.ptr));
            l.v3 = 0_i64;
            l.v4 = l.ptr;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 57 });
        }
        6 => {
            l.v6 = l.v4;
            l.v7 = (l.v4 as u32);
            return Some(if (((l.v7 as i64) & 128_i64) != 0_i64) { 7 } else { 23 });
        }
        7 => {
            l.v8 = (((l.v7 as i64) & 31_i64) as i32);
            l.v9 = (((l.v4.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v7 as i64) <= 223_i64) { 8 } else { 12 });
        }
        8 => {
            l.v4 = (l.v4 as i64).wrapping_add(2_i64);
            l.v7 = (((l.v9 as i64) | ((l.v8 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(if (((l.v7 as i64).wrapping_sub(9_i64)) < 5_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(53);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(22);
        }
        12 => {
            l.v10 = ((((l.v9 as i64).wrapping_shl((6_i64 as u32))) | ((l.v4.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v7 as i64) < 240_i64) { 13 } else { 17 });
        }
        13 => {
            l.v4 = (l.v4 as i64).wrapping_add(3_i64);
            l.v7 = ((((l.v8 as i64).wrapping_shl((12_i64 as u32))) | (l.v10 as i64)) as u32);
            return Some(if (((l.v7 as i64).wrapping_sub(9_i64)) < 5_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(53);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(21);
        }
        17 => {
            l.v4 = (l.v4 as i64).wrapping_add(4_i64);
            l.v7 = (((((l.v7 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v10 as i64).wrapping_shl((6_i64 as u32))) | ((l.v6.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(if (((l.v7 as i64).wrapping_sub(9_i64)) < 5_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(53);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(27);
        }
        23 => {
            l.v4 = (l.v4 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v7 as i64).wrapping_sub(9_i64)) < 5_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(53);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.v7 as i64) == 32_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(53);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v7 as i64) < 133_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(57);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v11 = (((l.v7 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v7 as i64).wrapping_shr((8_i64 as u32))) <= 31_i64) { 34 } else { 42 });
        }
        34 => {
            return Some(if ((l.v11 as i64) != 0_i64) { 35 } else { 39 });
        }
        35 => {
            return Some(if ((l.v11 as i64) != 22_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(57);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v5 = ((if ((l.v7 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(40);
        }
        39 => {
            l.v5 = ((0_i64.wrapping_add((l.v7 as i64))) as i8);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x10699e0 | source=crates/kr-sim/src/script.rs:1620 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10699e0_part1(l: &mut Locals10699E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if ((l.v11 as i64) == 32_i64) { 43 } else { 45 });
        }
        43 => {
            l.v5 = (((0_i64.wrapping_add((l.v7 as i64))).wrapping_shr((1_i64 as u32))) as i8);
            return Some(49);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.v11 as i64) != 48_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(57);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v5 = ((if ((l.v7 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(49);
        }
        49 => {
            return Some(if (((l.v5 as i64) & 1_i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(57);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v3 = (l.v4.wrapping_add((l.v3.wrapping_sub(l.v6))));
            return Some(if (l.v4 == l.v2) { 54 } else { 56 });
        }
        54 => {
            return Some(2);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(5);
        }
        57 => {
            l.v12 = (l.v40.wrapping_sub(l.v3));
            return Some(if (l.v40 == l.v3) { 58 } else { 60 });
        }
        58 => {
            return Some(2);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v16 = (l.ptr.wrapping_add(l.v3));
            l.v17 = ((l.ptr.wrapping_add(l.v3)) as i32);
            return Some(if ((l.v17 as i64) == 43_i64) { 61 } else { 68 });
        }
        61 => {
            return Some(if (l.v12 != 1_i64) { 62 } else { 66 });
        }
        62 => {
            return Some(if ((l.v16.wrapping_add(1_i64)) <= -65_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            let _ = ((l.v18 as i64), ((1.0_f64).to_bits() as i64));
            return Some(75);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(2);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if ((l.v17 as i64) == 45_i64) { 69 } else { 76 });
        }
        69 => {
            return Some(if (l.v12 == 1_i64) { 70 } else { 72 });
        }
        70 => {
            let _ = ((l.v1 as i64), ((-1.0_f64).to_bits() as i64));
            return Some(2);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.v16.wrapping_add(1_i64)) <= -65_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(74);
        }
        74 => {
            let _ = ((l.v18 as i64), ((-1.0_f64).to_bits() as i64));
            return Some(75);
        }
        75 => {
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            l.v32 = 0_i64;
            l.v33 = (0_i64.wrapping_add(1_i64));
            l.v34 = 0_i64;
            return Some(77);
        }
        76 => {
            l.v32 = 0_i64;
            l.v33 = (0_i64.wrapping_add(1_i64));
            l.v34 = 0_i64;
            let _ = ((l.v18 as i64), ((1.0_f64).to_bits() as i64));
            return Some(77);
        }
        77 => {
            l.v19 = (0_i64.wrapping_add(1_i64));
            l.v20 = 0_i64;
            l.v35 = ((l.v18 as i64) as f64);
            return Some(78);
        }
        78 => {
            l.v21 = (l.v16 as i32);
            return Some(if (((l.v21 as i64) & 128_i64) != 0_i64) { 79 } else { 95 });
        }
        79 => {
            l.v23 = (((l.v21 as i64) & 31_i64) as i32);
            l.v24 = (((l.v16.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v21 as i64) <= 223_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x10699e0 | source=crates/kr-sim/src/script.rs:1620 | blocks=80..113
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10699e0_part2(l: &mut Locals10699E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v16 = (l.v16 as i64).wrapping_add(2_i64);
            l.v21 = (((l.v24 as i64) | ((l.v23 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            l.v22 = l.v32;
            return Some(if (((l.v21 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(103);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(94);
        }
        84 => {
            l.v25 = ((((l.v24 as i64).wrapping_shl((6_i64 as u32))) | ((l.v16.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v21 as i64) < 240_i64) { 85 } else { 89 });
        }
        85 => {
            l.v16 = (l.v16 as i64).wrapping_add(3_i64);
            l.v27 = ((((l.v23 as i64).wrapping_shl((12_i64 as u32))) | (l.v25 as i64)) as i32);
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | (((l.v27 as i64) as u8) as i64))) as i32);
            l.v22 = l.v32;
            return Some(if (((l.v27 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(103);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(93);
        }
        89 => {
            l.v26 = ((l.v16.wrapping_add(3_i64)) as i8);
            l.v16 = (l.v16 as i64).wrapping_add(4_i64);
            l.v21 = (((((l.v23 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v26 as i64) & 63_i64))) as i32);
            l.v22 = l.v32;
            return Some(if (((l.v21 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(103);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            l.v22 = l.v32;
            return Some(if (((l.v21 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(103);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (l.v20 == l.v22) { 100 } else { 101 });
        }
        100 => {
            l.v28 = l.v20;
            let _ = sub_1c9350(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v20 = l.v28;
            l.v19 = l.v33;
            return Some(101);
        }
        101 => {
            let _ = ((l.v19.wrapping_add(0_i64)), (l.v21 as i64));
            l.v34 = l.v20;
            return Some(if (l.v16 != l.v2) { 78 } else { 102 });
        }
        102 => {
            l.v22 = l.v32;
            return Some(103);
        }
        103 => {
            l.v29 = l.v33;
            let _ = sub_35b2c0(&[0_i64, 0_i64, 0_i64]);
            l.v13 = ((l.v36.wrapping_add(0_i64)) as i8);
            l.v14 = ((l.v37 as i64) as f64);
            return Some(if (l.v22 != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v31 = ((l.v37 as i64) as f64);
            let _ = free(&[0_i64]);
            l.v14 = ((l.v31 as i64) as f64);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(if (l.v38 != 0_i64) { 107 } else { 108 });
        }
        107 => {
            l.v30 = ((l.v14 as i64) as f64);
            let _ = free(&[l.ptr]);
            l.v14 = ((l.v30 as i64) as f64);
            return Some(108);
        }
        108 => {
            l.result = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v13 as i64) == 0_i64) { 109 } else { 111 });
        }
        109 => {
            l._ret = (((l.v35 as i64).wrapping_mul((l.v14 as i64))) as f64);
            return None;
        }
        110 => {
            return Some(111);
        }
        111 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        112 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x10699e0 | size=1063B | source=crates/kr-sim/src/script.rs:1620
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_10699e0(mut a1: i64) -> f64 {
    let mut l = Locals10699E0 {
        a1,
        ptr: 0_i64,
        result: 0.0_f64,
        v1: 0_u64,
        v10: 0_i32,
        v11: 0_u32,
        v12: 0_i64,
        v13: 0_i8,
        v14: 0.0_f64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i32,
        v24: 0_i32,
        v25: 0_i32,
        v26: 0_i8,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0.0_f64,
        v31: 0.0_f64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v5: 0_i8,
        v6: 0_i64,
        v7: 0_u32,
        v8: 0_i32,
        v9: 0_i32,
        _ret: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_10699e0_part0(&mut l, _pc),
            1 => sub_10699e0_part1(&mut l, _pc),
            2 => sub_10699e0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
