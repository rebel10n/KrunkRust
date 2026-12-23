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

#[inline(always)]
fn trim_start_js(s: &str) -> &str {
    s.trim_start()
}

#[inline(never)]
fn panic_utf8_slice_b74ee0(start: usize, end: usize, len: usize) -> ! {
    panic!("byte index {}..{} is out of bounds or not a char boundary of len {}", start, end, len);
}

#[inline(always)]
fn parse_f64_bytes(bytes: &[u8]) -> (u8, f64) {
    match core::str::from_utf8(bytes).ok().and_then(|s| s.parse::<f64>().ok()) {
        Some(v) => (0, v),
        None => (1, f64::NAN),
    }
}

// evidence=ida-playable | addr=0xb74ee0 | size=502B | source=crates/kr-protocol/src/js.rs:199
// attributed_module=kr_protocol::js | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/js.rs:170 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b74ee0(input: &str) -> f64 {
    use self::panic_utf8_slice_b74ee0 as sub_1726A0;
    use self::parse_f64_bytes as sub_35B2C0;
    use self::trim_start_js as sub_C44BD0;

    let trimmed = sub_C44BD0(input);
    let b = trimmed.as_bytes();
    let v3: usize = b.len();
    let mut v4: usize;

    if v3 != 0 {
        if (b[0].wrapping_sub(43) & 0xfd) != 0 {
            v4 = 0;
        } else {
            v4 = 1;
            if v3 != 1 && (b[1] as i8) <= -65 {
                sub_1726A0(1, v3, v3);
            }
        }
        if v3.wrapping_sub(v4) > 7 {
            let mut word = [0u8; 8];
            word.copy_from_slice(&b[v4..v4 + 8]);
            if u64::from_le_bytes(word) == 0x7974_696e_6966_6e49_u64 {
                if b[0] == 45 {
                    return f64::NEG_INFINITY;
                } else {
                    return f64::INFINITY;
                }
            }
        }
    } else {
        v4 = 0;
    }

    let result: f64 = f64::NAN;
    if v3 <= v4 {
        return result;
    }

    let mut v6: u8 = 0;
    let mut v7: u8 = 0;
    let mut v8: u8 = 0;
    let mut v9: usize = 0;

    loop {
        let v12 = b[v4];
        let mut v11: usize = 0;
        if v12.wrapping_sub(48) < 10 {
            let v10 = v4 + 1;
            v6 = 1;
            v9 = v10;
            v11 = v10;
        } else if ((v12 != 46) as u8 | ((v8 | v7) & 1)) == 0 {
            let v10 = v4 + 1;
            if (v6 & 1) != 0 {
                v9 = v10;
            }
            v7 = 1;
            v8 = 0;
            v11 = v10;
        } else if v12 == 101 {
            if v6 == 0 {
                return result;
            }
            if (v8 & 1) != 0 {
                break;
            }
            let next_idx = v4 + 1;
            v8 = 1;
            if next_idx < v3 {
                let v13 = b[next_idx];
                if v13 == 45 || v13 == 43 {
                    v11 = v4 + 2;
                } else {
                    v11 = next_idx;
                }
            } else {
                v11 = next_idx;
            }
        } else if ((v12 != 69) as u8 | (v8 & 1) | (((v6 & 1) == 0) as u8)) != 0 {
            if (v6 & 1) == 0 {
                return result;
            }
            break;
        } else {
            let next_idx = v4 + 1;
            v8 = 1;
            if next_idx < v3 {
                let v13 = b[next_idx];
                if v13 == 45 || v13 == 43 {
                    v11 = v4 + 2;
                } else {
                    v11 = next_idx;
                }
            } else {
                v11 = next_idx;
            }
        }
        v4 = v11;
        if v11 >= v3 {
            if v6 != 1 {
                return result;
            }
            break;
        }
    }

    let v14: usize;
    if v9 != 0 {
        if v9 >= v3 {
            if v9 != v3 {
                sub_1726A0(0, v9, v3);
            }
        } else if (b[v9] as i8) < -64 {
            sub_1726A0(0, v9, v3);
        }
        v14 = v9 - ((b[v9 - 1] == 46) as usize);
    } else {
        v14 = 0;
    }

    let (err, val) = sub_35B2C0(&b[..v14]);
    if err != 0 {
        f64::NAN
    } else {
        val
    }
}

#[cfg(test)]
mod lifted_js_tests {
    use super::sub_b74ee0;

    #[test]
    fn test_b74ee0_parses_js_floats_and_infinity() {
        assert_eq!(sub_b74ee0("  42.5px"), 42.5);
        assert_eq!(sub_b74ee0("-3.14e2"), -314.0);
        assert_eq!(sub_b74ee0("+123.foo"), 123.0);
        assert_eq!(sub_b74ee0(".5"), 0.5);
        assert_eq!(sub_b74ee0("1e+2"), 100.0);
        assert_eq!(sub_b74ee0("1E-1"), 0.1);
        assert_eq!(sub_b74ee0("Infinity"), f64::INFINITY);
        assert_eq!(sub_b74ee0("-Infinity"), f64::NEG_INFINITY);
        assert_eq!(sub_b74ee0("+InfinityExtra"), f64::INFINITY);
        assert!(sub_b74ee0("").is_nan());
        assert!(sub_b74ee0("   ").is_nan());
        assert!(sub_b74ee0("abc").is_nan());
        assert!(sub_b74ee0(".").is_nan());
    }
}
