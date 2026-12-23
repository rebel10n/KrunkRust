// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/config.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xb08ed0 | source=crates/kr-net/src/config.rs:371 | blocks=89 | chunks=3
#[allow(dead_code)]
struct LocalsB08ED0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    ptr: i64,
    size: u64,
    src: i64,
    v10: u64,
    v11: u32,
    v12: i32,
    v14: u64,
    v15: i64,
    v16: u32,
    v17: i64,
    v18: u8,
    v19: u32,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: i64,
    v26: u64,
    v28: i64,
    v31: i64,
    v32: u64,
    v4: i64,
    v5: u64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0xb08ed0 | source=crates/kr-net/src/config.rs:371 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b08ed0_part0(l: &mut LocalsB08ED0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v13;
            return Some(if (l.a3 < 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(3);
        }
        3 => {
            l.v4 = l.a1;
            return Some(if (l.a3 != 0_i64) { 4 } else { 68 });
        }
        4 => {
            l.v5 = (l.a3 as u64);
            l.v31 = l.a1;
            l.v7 = malloc(&[l.a3]);
            return Some(if (l.v7 != 0_i64) { 5 } else { 66 });
        }
        5 => {
            l.v8 = l.v7;
            l.v26 = ((l.v5 as i64) as u64);
            l.ptr = l.v7;
            l.v28 = 0_i64;
            l.v9 = 0_i64;
            l.v10 = (0_i64 as u64);
            return Some(6);
        }
        6 => {
            return Some(if true { 7 } else { 22 });
        }
        7 => {
            l.v11 = ((l.a2.wrapping_add((l.v10 as i64))) as u32);
            return Some(if ((l.v11 as i64) != 37_i64) { 8 } else { 12 });
        }
        8 => {
            return Some(if ((l.v11 as i64) == 43_i64) { 9 } else { 10 });
        }
        9 => {
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((32_i64 as u8) as i64))) as u32);
            return Some(10);
        }
        10 => {
            return Some(16);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.a4 = (((l.v10 as i64).wrapping_add(2_i64)) as u64);
            return Some(if (((l.v10 as i64).wrapping_add(2_i64)) < (l.v5 as i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(22);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (l.v9 == (l.v26 as i64)) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_16cac0(&[(l.v26 as i64)]);
            l.v8 = l.ptr;
            return Some(18);
        }
        18 => {
            let _ = ((l.v8.wrapping_add(0_i64)), (l.v11 as i64));
            l.v28 = l.v9;
            return Some(if (0_i64 >= (l.v5 as i64)) { 19 } else { 21 });
        }
        19 => {
            l.v20 = l.ptr;
            l.v4 = l.v31;
            return Some(69);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(6);
        }
        22 => {
            return Some(if (((l.v10 as i64) > -4_i64) || (((l.v10 as i64).wrapping_add(3_i64)) > (l.v5 as i64))) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_172550(&[((l.v10 as i64).wrapping_add(1_i64)), ((l.v10 as i64).wrapping_add(3_i64)), (l.v5 as i64), 0_i64]);
            return Some(24);
        }
        24 => {
            l.v32 = (((l.v10 as i64).wrapping_add(2_i64)) as u64);
            let _ = sub_34ea90(&[l.src, (l.a2.wrapping_add(((l.v10 as i64).wrapping_add(1_i64)))), 2_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 25 } else { 64 });
        }
        25 => {
            l.a4 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) != 0_i64) { 26 } else { 63 });
        }
        26 => {
            return Some(if ((l.size as i64) != 1_i64) { 27 } else { 29 });
        }
        27 => {
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((l.src.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(31);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v12 = ((l.src.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v12 as i64) != 43_i64) && ((l.v12 as i64) != 45_i64)) { 30 } else { 62 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = (0_i64, (if ((l.v12 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v14 = (((l.size as i64).wrapping_sub(0_i64)) as u64);
            l.v15 = ((l.src.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.size as i64).wrapping_sub(0_i64)) >= 3_i64) { 32 } else { 44 });
        }
        32 => {
            l.a4 = ((0_i64.wrapping_sub((l.size as i64))) as u64);
            l.v17 = 0_i64;
            l.v18 = (0_i64 as u8);
            return Some(33);
        }
        33 => {
            return Some(if ((l.v18 as i64) <= 15_i64) { 34 } else { 43 });
        }
        34 => {
            l.v19 = ((l.v15.wrapping_add(l.v17)) as u32);
            l.v11 = (((l.v19 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v19 as i64) >= 58_i64) { 35 } else { 36 });
        }
        35 => {
            l.v11 = (((((l.v19 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(36);
        }
        36 => {
            return Some(if ((l.v11 as i64) > 15_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(43);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((((16_i64.wrapping_mul((l.v18 as i64))) | (l.v11 as i64)) as u8) as i64))) as u32);
            l.v17 = (l.v17 as i64).wrapping_add(1_i64) as i64;
            l.v18 = ((l.v11 as i64) as u8);
            return Some(if ((l.v17.wrapping_add((l.a4 as i64))) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xb08ed0 | source=crates/kr-net/src/config.rs:371 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b08ed0_part1(l: &mut LocalsB08ED0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b12790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(57);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(33);
        }
        43 => {
            return Some(61);
        }
        44 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 45 } else { 47 });
        }
        45 => {
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u32);
            l.v10 = ((l.v32 as i64) as u64);
            return Some(16);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.a4 = (l.v15 as u64);
            l.v11 = (((l.a4 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.a4 as i64) >= 58_i64) { 48 } else { 49 });
        }
        48 => {
            l.v11 = (((((l.a4 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(49);
        }
        49 => {
            return Some(if ((l.v11 as i64) <= 15_i64) { 50 } else { 60 });
        }
        50 => {
            return Some(if ((l.v14 as i64) == 1_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.a4 = ((l.v15.wrapping_add(1_i64)) as u64);
            l.v16 = (((l.a4 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.a4 as i64) >= 58_i64) { 54 } else { 55 });
        }
        54 => {
            l.v16 = (((((l.a4 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(55);
        }
        55 => {
            return Some(if ((l.v16 as i64) <= 15_i64) { 56 } else { 59 });
        }
        56 => {
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((((16_i64.wrapping_mul((l.v11 as i64))) | (l.v16 as i64)) as u8) as i64))) as u32);
            return Some(57);
        }
        57 => {
            l.v10 = ((l.v32 as i64) as u64);
            return Some(16);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((37_i64 as u8) as i64))) as u32);
            return Some(16);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(76);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v26 = (0_i64 as u64);
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.v20 = (0_i64.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(69);
        }
        69 => {
            let _ = sub_30b8b0(&[l.src, l.v20, l.v9, (l.a4 as i64)]);
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 70 } else { 84 });
        }
        70 => {
            l.v5 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(2);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((l.size as i64) != 0_i64) { 74 } else { 79 });
        }
        74 => {
            l.v21 = (l.src.wrapping_add(1_i64));
            l.v22 = malloc(&[(l.size as i64)]);
            return Some(if (l.v22 == 0_i64) { 75 } else { 78 });
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v24 = (sub_16c973(&[1_i64, (l.v5 as i64)]) as f64);
            let _ = sub_b12790(&[(l.v25.wrapping_add(160_i64)), (l.v24 as i64)]);
            return None;
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v23 = l.v22;
            let _ = memcpy(&[l.v22, l.v21, (l.v5 as i64)]);
            return Some(80);
        }
        79 => {
            l.v23 = 1_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xb08ed0 | source=crates/kr-net/src/config.rs:371 | blocks=80..89
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b08ed0_part2(l: &mut LocalsB08ED0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (l.v4, (l.v5 as i64));
            let _ = ((l.v4.wrapping_add(1_i64)), l.v23);
            let _ = ((l.v4.wrapping_add(2_i64)), (l.v5 as i64));
            return Some(if ((l.v26 as i64) != 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = free(&[l.ptr]);
            return Some(83);
        }
        83 => {
            return Some(88);
        }
        84 => {
            let _ = ((l.v4.wrapping_add(2_i64)), (l.size as i64));
            let _ = (l.v4, l.src);
            return Some(if ((l.v26 as i64) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(82);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb08ed0 | size=757B | source=crates/kr-net/src/config.rs:371
// attributed_module=kr_net::config | attr_crate=kr-net | attr_source=crates/kr-net/src/config.rs:371 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b08ed0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) {
    let mut l = LocalsB08ED0 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v10: 0_u64,
        v11: 0_u32,
        v12: 0_i32,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_u32,
        v17: 0_i64,
        v18: 0_u8,
        v19: 0_u32,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_u64,
        v28: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v4: 0_i64,
        v5: 0_u64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b08ed0_part0(&mut l, _pc),
            1 => sub_b08ed0_part1(&mut l, _pc),
            2 => sub_b08ed0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
