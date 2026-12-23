// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-protocol/src/js.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xb76c10 | source=crates/kr-protocol/src/js.rs:124 | blocks=102 | chunks=3
#[allow(dead_code)]
struct LocalsB76C10 {
    a1: i64,
    a2: i128,
    i: i64,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: u64,
    v20: u64,
    v21: i8,
    v22: i64,
    v23: f64,
    v24: i8,
    v25: i64,
    v26: i64,
    v28: i64,
    v3: i64,
    v30: i64,
    v32: i128,
    v33: u64,
    v34: i64,
    v35: i128,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: f64,
    v8: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0xb76c10 | source=crates/kr-protocol/src/js.rs:124 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b76c10_part0(l: &mut LocalsB76C10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b772b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v33 = (((l.a2 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (fabs(&[((l.a2 as i64).wrapping_add(0_i64))]) == 0_i64) { 1 } else { 14 });
        }
        1 => {
            return Some(if (((l.a2 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 2 } else { 8 });
        }
        2 => {
            l.v5 = malloc(&[0_i64]);
            return Some(if (l.v5 != 0_i64) { 3 } else { 5 });
        }
        3 => {
            let _ = (l.v5, 8388357179923384621_i64);
            let _ = ((l.v5.wrapping_add(8_i64)), 121_i64);
            let _ = (l.a1, 9_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v5);
            let _ = ((l.a1.wrapping_add(2_i64)), 9_i64);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v7 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(89);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v3 = malloc(&[0_i64]);
            return Some(if (l.v3 != 0_i64) { 9 } else { 11 });
        }
        9 => {
            let _ = (l.v3, 8751735898823355977_i64);
            let _ = (l.a1, 8_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v3);
            let _ = ((l.a1.wrapping_add(2_i64)), 8_i64);
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(6);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (((l.a2 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 15 } else { 20 });
        }
        15 => {
            l.v4 = malloc(&[0_i64]);
            return Some(if (l.v4 != 0_i64) { 16 } else { 18 });
        }
        16 => {
            let _ = (l.v4, 48_i64);
            let _ = (l.a1, 1_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v4);
            let _ = ((l.a1.wrapping_add(2_i64)), 1_i64);
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(12);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v35 = (_mm_and_pd(&[0_i64, (l.a2 as i64)]) as i128);
            l.v32 = ((l.a2 as i64) as i128);
            return Some(if ((sub_1fa2550(&[l.a1, (0_i64.wrapping_add(0_i64))]) == ((l.a2 as i64).wrapping_add(0_i64))) && (((l.v35 as i64).wrapping_add(0_i64)) <= ((9.007199254740991e15_f64).to_bits() as i64))) { 21 } else { 25 });
        }
        21 => {
            l.v6 = ((l.v32 as i64).wrapping_add(0_i64));
            return Some(if (((l.v32 as i64).wrapping_add(0_i64)) > ((9.223372036854775e18_f64).to_bits() as i64)) { 22 } else { 23 });
        }
        22 => {
            l.v6 = 9223372036854775807_i64;
            return Some(23);
        }
        23 => {
            let _ = sub_b772b0(&[l.a1, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64))]);
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((((l.v35 as i64).wrapping_add(0_i64)) < ((1.0e21_f64).to_bits() as i64)) && (((l.v35 as i64).wrapping_add(0_i64)) >= ((0.000001_f64).to_bits() as i64))) { 26 } else { 28 });
        }
        26 => {
            l.v28 = (l.v33 as i64);
            l.ptr = 0_i64;
            let _ = sub_30d440(&[l.a1, 0_i64, 0_i64]);
            return None;
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v26 = (l.v33 as i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.v32 as i64).wrapping_add(0_i64)), l.v28);
            l.v8 = l.ptr;
            l.v9 = l.v30;
            l.v10 = 0_i64;
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if true { 31 } else { 79 });
        }
        31 => {
            l.v11 = (l.v30.wrapping_sub(l.v10));
            l.v12 = (l.v10.wrapping_add(l.ptr));
            return Some(if ((l.v30.wrapping_sub(l.v10)) <= 15_i64) { 32 } else { 43 });
        }
        32 => {
            return Some(if (l.v30 == l.v10) { 33 } else { 35 });
        }
        33 => {
            return Some(100);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.i = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if ((l.v12.wrapping_add(l.i)) != 101_i64) { 37 } else { 41 });
        }
        37 => {
            return Some(if (l.v11 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(100);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xb76c10 | source=crates/kr-protocol/src/js.rs:124 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b76c10_part1(l: &mut LocalsB76C10, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(36);
        }
        41 => {
            return Some(72);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v14 = ((((l.v12.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v12)) as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 44 } else { 55 });
        }
        44 => {
            l.i = 0_i64;
            return Some(45);
        }
        45 => {
            return Some(if (l.i != (l.v14 as i64)) { 46 } else { 51 });
        }
        46 => {
            return Some(if ((l.v12.wrapping_add(l.i)) == 101_i64) { 48 } else { 50 });
        }
        47 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(45);
        }
        48 => {
            return Some(72);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(45);
        }
        51 => {
            l.v15 = ((l.v11.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v14 as i64) > (l.v11.wrapping_sub(16_i64))) { 52 } else { 54 });
        }
        52 => {
            return Some(62);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(56);
        }
        55 => {
            l.v15 = ((l.v11.wrapping_sub(16_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (((((l.v10.wrapping_add((l.ptr.wrapping_add((8_i64.wrapping_add((l.v14 as i64))))))) ^ 7306357456645743973_i64) | (72340172838076672_i64.wrapping_sub(((l.v10.wrapping_add((l.ptr.wrapping_add((8_i64.wrapping_add((l.v14 as i64))))))) ^ 7306357456645743973_i64)))) & (((l.v10.wrapping_add((l.ptr.wrapping_add((l.v14 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v10.wrapping_add((l.ptr.wrapping_add((l.v14 as i64))))) ^ 7306357456645743973_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(61);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v14 = ((l.v14 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v14 as i64) <= (l.v15 as i64)) { 57 } else { 61 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (l.v11 == (l.v14 as i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(100);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v16 = (l.v12.wrapping_add((l.v14 as i64)));
            l.v17 = 0_i64;
            return Some(66);
        }
        66 => {
            return Some(if ((l.v16.wrapping_add(l.v17)) != 101_i64) { 67 } else { 71 });
        }
        67 => {
            return Some(if ((l.v30.wrapping_sub(((l.v14 as i64).wrapping_sub(l.v10)))) == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(100);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(66);
        }
        71 => {
            l.i = ((l.v14 as i64).wrapping_add(l.v17));
            return Some(72);
        }
        72 => {
            l.v18 = ((l.v10.wrapping_add((l.i.wrapping_add(1_i64)))) as u64);
            l.v19 = ((l.v10.wrapping_add(l.i)) as u64);
            l.v20 = ((l.v30.wrapping_sub((l.v19 as i64))) as u64);
            return Some(if (l.v30 > (l.v19 as i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(79);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v10 = (l.v18 as i64);
            return Some(if ((l.v18 as i64) > l.v30) { 76 } else { 78 });
        }
        76 => {
            return Some(100);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(30);
        }
        79 => {
            l.v21 = ((l.ptr.wrapping_add((l.v19 as i64))) as i8);
            return Some(if ((l.v18 as i64) > l.v30) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xb76c10 | source=crates/kr-protocol/src/js.rs:124 | blocks=80..102
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b76c10_part2(l: &mut LocalsB76C10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v10 = (l.v18 as i64);
            return Some(if ((l.v21 as i64) != 101_i64) { 29 } else { 83 });
        }
        83 => {
            return Some(if ((l.v21 as i64) == 101_i64) { 84 } else { 99 });
        }
        84 => {
            l.v22 = (l.ptr.wrapping_add((l.v19 as i64)));
            let _ = ((l.v34.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v34.wrapping_add(1_i64)), (l.v19 as i64));
            return Some(if ((l.v20 as i64) < 2_i64) { 85 } else { 90 });
        }
        85 => {
            return Some(if ((l.v20 as i64) == 1_i64) { 86 } else { 88 });
        }
        86 => {
            l.v26 = (l.v22.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v23 = (((l.v32 as i64).wrapping_add(0_i64)) as f64);
            return Some(95);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(90);
        }
        90 => {
            l.v24 = ((l.v22.wrapping_add(1_i64)) as i8);
            return Some(if ((l.v24 as i64) <= -65_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(92);
        }
        92 => {
            l.v26 = (l.v22.wrapping_add(1_i64));
            let _ = (0_i64, ((l.v20 as i64).wrapping_sub(1_i64)));
            l.v23 = (((l.v32 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v24 as i64) == 45_i64) { 93 } else { 94 });
        }
        93 => {
            l.v28 = l.v34;
            l.ptr = 0_i64;
            l.v30 = l.v26;
            let _ = (0_i64, 0_i64);
            l.v25 = 0_i64;
            return Some(96);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v28 = l.v34;
            l.ptr = 0_i64;
            l.v30 = l.v26;
            let _ = (0_i64, 0_i64);
            l.v25 = 0_i64;
            return Some(96);
        }
        96 => {
            let _ = sub_30d440(&[l.a1, 0_i64, 0_i64]);
            return Some(if ((l.v23 as i64) != ((0.0_f64).to_bits() as i64)) { 97 } else { 98 });
        }
        97 => {
            let _ = free(&[0_i64]);
            return Some(98);
        }
        98 => {
            return Some(101);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = (l.a1, ((l.v32 as i64).wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v9);
            return Some(101);
        }
        101 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb76c10 | size=1201B | source=crates/kr-protocol/src/js.rs:124
// attributed_module=kr_protocol::js | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/js.rs:124 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b76c10(mut a1: i64, mut a2: i128) {
    let mut l = LocalsB76C10 {
        a1,
        a2,
        i: 0_i64,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0.0_f64,
        v24: 0_i8,
        v25: 0_i64,
        v26: 0_i64,
        v28: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v32: 0_i128,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i128,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0.0_f64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b76c10_part0(&mut l, _pc),
            1 => sub_b76c10_part1(&mut l, _pc),
            2 => sub_b76c10_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb74ee0 | source=crates/kr-protocol/src/js.rs:199 | blocks=77 | chunks=2
#[allow(dead_code)]
struct LocalsB74EE0 {
    result: f64,
    v0: i64,
    v1: f64,
    v10: u64,
    v11: u64,
    v12: i8,
    v13: i32,
    v14: i64,
    v15: i64,
    v16: f64,
    v2: u64,
    v3: u64,
    v4: u64,
    v6: i8,
    v7: i8,
    v8: i8,
    v9: u64,
    _ret: f64,
}

// split-helper 1/2 | addr=0xb74ee0 | source=crates/kr-protocol/src/js.rs:199 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b74ee0_part0(l: &mut LocalsB74EE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c44bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v0 = sub_c44bd0(&[]);
            l.v3 = ((l.v2 as i64) as u64);
            return Some(if ((l.v2 as i64) != 0_i64) { 1 } else { 14 });
        }
        1 => {
            return Some(if (((l.v0.wrapping_sub(43_i64)) & 253_i64) != 0_i64) { 2 } else { 3 });
        }
        2 => {
            l.v4 = (0_i64 as u64);
            return Some(6);
        }
        3 => {
            l.v4 = (1_i64 as u64);
            return Some(if (((l.v3 as i64) != 1_i64) && ((l.v0.wrapping_add(1_i64)) <= -65_i64)) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((((l.v3 as i64).wrapping_sub((l.v4 as i64))) > 7_i64) && (((l.v4 as i64).wrapping_add(l.v0)) == 8751735898823355977_i64)) { 7 } else { 13 });
        }
        7 => {
            return Some(if (l.v0 == 45_i64) { 8 } else { 10 });
        }
        8 => {
            l._ret = ((0_i64.wrapping_neg()) as f64);
            return None;
        }
        9 => {
            return Some(12);
        }
        10 => {
            l._ret = (0_i64 as f64);
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(15);
        }
        14 => {
            l.v4 = (0_i64 as u64);
            return Some(15);
        }
        15 => {
            l.result = (0_i64 as f64);
            return Some(if ((l.v3 as i64) <= (l.v4 as i64)) { 16 } else { 18 });
        }
        16 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v6 = (0_i64 as i8);
            l.v7 = (0_i64 as i8);
            l.v8 = (0_i64 as i8);
            l.v9 = (0_i64 as u64);
            return Some(19);
        }
        19 => {
            return Some(if true { 20 } else { 55 });
        }
        20 => {
            l.v12 = ((l.v0.wrapping_add((l.v4 as i64))) as i8);
            return Some(if (((l.v12 as i64).wrapping_sub(48_i64)) < 10_i64) { 21 } else { 23 });
        }
        21 => {
            l.v10 = (((l.v4 as i64).wrapping_add(1_i64)) as u64);
            l.v6 = (1_i64 as i8);
            l.v9 = ((l.v10 as i64) as u64);
            return Some(46);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if (((if ((l.v12 as i64) != 46_i64) { 1_i64 } else { 0_i64 }) | (((l.v8 as i64) | (l.v7 as i64)) & 1_i64)) == 0_i64) { 24 } else { 28 });
        }
        24 => {
            l.v10 = (((l.v4 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v6 as i64) & 1_i64) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v9 = ((l.v10 as i64) as u64);
            return Some(26);
        }
        26 => {
            l.v7 = (1_i64 as i8);
            l.v8 = (0_i64 as i8);
            return Some(46);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if ((l.v12 as i64) == 101_i64) { 29 } else { 37 });
        }
        29 => {
            return Some(if ((l.v6 as i64) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (((l.v8 as i64) & 1_i64) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(59);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(41);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if (((if ((l.v12 as i64) != 69_i64) { 1_i64 } else { 0_i64 }) | (((l.v8 as i64) & 1_i64) | (if (((l.v6 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }))) != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(55);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xb74ee0 | source=crates/kr-protocol/src/js.rs:199 | blocks=40..77
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b74ee0_part1(l: &mut LocalsB74EE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v11 = (((l.v4 as i64).wrapping_add(1_i64)) as u64);
            l.v8 = (1_i64 as i8);
            return Some(if (((l.v4 as i64).wrapping_add(1_i64)) < (l.v3 as i64)) { 42 } else { 47 });
        }
        42 => {
            l.v13 = ((l.v0.wrapping_add((l.v11 as i64))) as i32);
            return Some(if (((l.v13 as i64) != 45_i64) && ((l.v13 as i64) != 43_i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(48);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v10 = (((l.v4 as i64).wrapping_add(2_i64)) as u64);
            return Some(46);
        }
        46 => {
            l.v11 = ((l.v10 as i64) as u64);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v4 = ((l.v11 as i64) as u64);
            return Some(if ((l.v11 as i64) >= (l.v3 as i64)) { 49 } else { 54 });
        }
        49 => {
            return Some(if ((l.v6 as i64) != 1_i64) { 50 } else { 52 });
        }
        50 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(59);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(19);
        }
        55 => {
            return Some(if (((l.v6 as i64) & 1_i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.v9 as i64) != 0_i64) { 60 } else { 70 });
        }
        60 => {
            return Some(if ((l.v9 as i64) >= (l.v3 as i64)) { 61 } else { 65 });
        }
        61 => {
            return Some(if ((l.v9 as i64) != (l.v3 as i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            return Some(69);
        }
        65 => {
            return Some(if ((l.v0.wrapping_add((l.v9 as i64))) < -64_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(63);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v14 = ((l.v9 as i64).wrapping_sub((if ((l.v0.wrapping_add(((l.v9 as i64).wrapping_sub(1_i64)))) == 46_i64) { 1_i64 } else { 0_i64 })));
            return Some(71);
        }
        70 => {
            l.v14 = 0_i64;
            return Some(71);
        }
        71 => {
            let _ = sub_35b2c0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v15.wrapping_add(0_i64)) != 0_i64) { 72 } else { 74 });
        }
        72 => {
            l._ret = (0_i64 as f64);
            return None;
        }
        73 => {
            return Some(76);
        }
        74 => {
            l._ret = ((l.v16 as i64) as f64);
            return None;
        }
        75 => {
            return Some(76);
        }
        76 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb74ee0 | size=502B | source=crates/kr-protocol/src/js.rs:199
// attributed_module=kr_protocol::js | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/js.rs:170 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b74ee0() -> f64 {
    let mut l = LocalsB74EE0 {
        result: 0.0_f64,
        v0: 0_i64,
        v1: 0.0_f64,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i8,
        v13: 0_i32,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0.0_f64,
        v2: 0_u64,
        v3: 0_u64,
        v4: 0_u64,
        v6: 0_i8,
        v7: 0_i8,
        v8: 0_i8,
        v9: 0_u64,
        _ret: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b74ee0_part0(&mut l, _pc),
            1 => sub_b74ee0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
