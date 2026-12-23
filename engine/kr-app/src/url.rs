// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/url.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x602050 | source=crates/kr-app/src/url.rs:25 | blocks=86 | chunks=3
#[allow(dead_code)]
struct Locals602050 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    ptr: i64,
    size: u64,
    src: i64,
    v10: i32,
    v11: u64,
    v12: u64,
    v13: i8,
    v14: i8,
    v15: bool,
    v16: i8,
    v17: i8,
    v18: u64,
    v19: i8,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v4: i64,
    v5: u64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: i64,
}

// split-helper 1/3 | addr=0x602050 | source=crates/kr-app/src/url.rs:25 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_602050_part0(l: &mut Locals602050, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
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
            return Some(if (l.a3 != 0_i64) { 4 } else { 65 });
        }
        4 => {
            l.v5 = (l.a3 as u64);
            l.v28 = l.a2;
            l.v29 = l.a1;
            l.v6 = malloc(&[l.a3]);
            return Some(if (l.v6 != 0_i64) { 5 } else { 63 });
        }
        5 => {
            l.v25 = ((l.v5 as i64) as u64);
            l.ptr = l.v6;
            l.v27 = 0_i64;
            l.v7 = 0_i64;
            l.v8 = (0_i64 as u64);
            l.v9 = l.v28;
            return Some(6);
        }
        6 => {
            return Some(if true { 7 } else { 22 });
        }
        7 => {
            l.v10 = ((l.v9.wrapping_add((l.v8 as i64))) as i32);
            return Some(if ((l.v10 as i64) == 37_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(22);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if ((l.v10 as i64) != 43_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(59);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if (l.v7 == (l.v25 as i64)) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_16cac0(&[(l.v25 as i64)]);
            l.v9 = l.v28;
            return Some(15);
        }
        15 => {
            l.v6 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v7)), 32_i64);
            return Some(16);
        }
        16 => {
            l.a4 = (l.v7.wrapping_add(1_i64));
            l.v27 = (l.v7.wrapping_add(1_i64));
            l.v18 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(17);
        }
        17 => {
            l.v12 = ((l.v18 as i64) as u64);
            return Some(18);
        }
        18 => {
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v8 = ((l.v12 as i64) as u64);
            return Some(if ((l.v12 as i64) >= (l.v5 as i64)) { 19 } else { 21 });
        }
        19 => {
            l.v20 = l.ptr;
            l.v4 = l.v29;
            return Some(66);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(6);
        }
        22 => {
            l.v11 = (((l.v8 as i64).wrapping_add(2_i64)) as u64);
            return Some(if (((l.v8 as i64).wrapping_add(2_i64)) < (l.v5 as i64)) { 23 } else { 58 });
        }
        23 => {
            l.v12 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v8 as i64).wrapping_add(1_i64)) >= (l.v5 as i64)) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_172658(&[((l.v8 as i64).wrapping_add(1_i64)), (l.v5 as i64), 0_i64]);
            return Some(25);
        }
        25 => {
            l.v13 = ((l.v9.wrapping_add((l.v12 as i64))) as i8);
            l.v14 = (((l.v13 as i64).wrapping_sub(48_i64)) as i8);
            return Some(if (((l.v13 as i64).wrapping_sub(48_i64)) >= 10_i64) { 26 } else { 33 });
        }
        26 => {
            return Some(if (((l.v13 as i64).wrapping_sub(97_i64)) >= 6_i64) { 27 } else { 28 });
        }
        27 => {
            l.v15 = ((if (((l.v13 as i64).wrapping_sub(71_i64)) < 250_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v19 = (((l.v13 as i64).wrapping_sub(55_i64)) as i8);
            return Some(29);
        }
        28 => {
            l.v19 = (((l.v13 as i64).wrapping_sub(87_i64)) as i8);
            l.v15 = (0_i64 != 0_i64);
            return Some(29);
        }
        29 => {
            l.v14 = ((l.v19 as i64) as i8);
            l.v16 = ((l.v9.wrapping_add((l.v11 as i64))) as i8);
            l.v17 = (((l.v16 as i64).wrapping_sub(48_i64)) as i8);
            return Some(if (((l.v16 as i64).wrapping_sub(48_i64)) >= 10_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(35);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(50);
        }
        33 => {
            l.v15 = (0_i64 != 0_i64);
            l.v16 = ((l.v9.wrapping_add((l.v11 as i64))) as i8);
            l.v17 = (((l.v16 as i64).wrapping_sub(48_i64)) as i8);
            return Some(if (((l.v16 as i64).wrapping_sub(48_i64)) >= 10_i64) { 34 } else { 49 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if (((l.v16 as i64).wrapping_sub(97_i64)) >= 6_i64) { 36 } else { 40 });
        }
        36 => {
            return Some(if ((((l.v16 as i64).wrapping_sub(71_i64)) < 250_i64) || ((l.v15 as i64) != 0_i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(52);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v17 = (((l.v16 as i64).wrapping_sub(55_i64)) as i8);
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x602050 | source=crates/kr-app/src/url.rs:25 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_602050_part1(l: &mut Locals602050, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_602340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(52);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v17 = (((l.v16 as i64).wrapping_sub(87_i64)) as i8);
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (l.v7 == (l.v25 as i64)) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_16cac0(&[(l.v25 as i64)]);
            l.v9 = l.v28;
            l.v6 = l.ptr;
            return Some(47);
        }
        47 => {
            let _ = ((l.v6.wrapping_add(l.v7)), ((16_i64.wrapping_mul((l.v14 as i64))).wrapping_add((l.v17 as i64))));
            l.a4 = (l.v7.wrapping_add(1_i64));
            l.v27 = (l.v7.wrapping_add(1_i64));
            l.v18 = (((l.v8 as i64).wrapping_add(3_i64)) as u64);
            return Some(17);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 51 } else { 56 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (l.v7 == (l.v25 as i64)) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_16cac0(&[(l.v25 as i64)]);
            l.v9 = l.v28;
            return Some(54);
        }
        54 => {
            l.v6 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v7)), 37_i64);
            l.a4 = (l.v7.wrapping_add(1_i64));
            l.v27 = (l.v7.wrapping_add(1_i64));
            return Some(18);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(45);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if (l.v7 == (l.v25 as i64)) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_16cac0(&[(l.v25 as i64)]);
            l.v9 = l.v28;
            return Some(61);
        }
        61 => {
            l.v6 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v7)), (l.v10 as i64));
            return Some(16);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(73);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v25 = (0_i64 as u64);
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.v20 = (0_i64.wrapping_add(1_i64));
            l.v7 = 0_i64;
            return Some(66);
        }
        66 => {
            let _ = sub_30b8b0(&[l.src, l.v20, l.v7, l.a4]);
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 67 } else { 81 });
        }
        67 => {
            l.v5 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) != 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(2);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((l.size as i64) != 0_i64) { 71 } else { 76 });
        }
        71 => {
            l.v21 = (l.src.wrapping_add(1_i64));
            l.v22 = malloc(&[(l.size as i64)]);
            return Some(if (l.v22 == 0_i64) { 72 } else { 75 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v24 = (sub_16c973(&[1_i64, (l.v5 as i64)]) as f64);
            let _ = sub_602340(&[(l.v24 as i64)]);
            return None;
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v23 = l.v22;
            let _ = memcpy(&[l.v22, l.v21, (l.v5 as i64)]);
            return Some(77);
        }
        76 => {
            l.v23 = 1_i64;
            return Some(77);
        }
        77 => {
            let _ = (l.v4, (l.v5 as i64));
            let _ = ((l.v4.wrapping_add(1_i64)), l.v23);
            let _ = ((l.v4.wrapping_add(2_i64)), (l.v5 as i64));
            return Some(if ((l.v25 as i64) != 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = free(&[l.ptr]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x602050 | source=crates/kr-app/src/url.rs:25 | blocks=80..86
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_602050_part2(l: &mut Locals602050, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(85);
        }
        81 => {
            let _ = ((l.v4.wrapping_add(2_i64)), (l.size as i64));
            let _ = (l.v4, l.src);
            return Some(if ((l.v25 as i64) != 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(79);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x602050 | size=752B | source=crates/kr-app/src/url.rs:25
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:25 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_602050(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = Locals602050 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i32,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_i8,
        v14: 0_i8,
        v15: false,
        v16: 0_i8,
        v17: 0_i8,
        v18: 0_u64,
        v19: 0_i8,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v4: 0_i64,
        v5: 0_u64,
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
            0 => sub_602050_part0(&mut l, _pc),
            1 => sub_602050_part1(&mut l, _pc),
            2 => sub_602050_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x601b10 | source=crates/kr-app/src/url.rs:63 | blocks=136 | chunks=4
#[allow(dead_code)]
struct Locals601B10 {
    a1: i64,
    a2: i64,
    n: u64,
    result: i64,
    s2: i64,
    si128: i128,
    v10: u64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: u64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: i8,
    v25: u64,
    v26: u64,
    v28: u8,
    v29: i128,
    v3: i8,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: u64,
    v35: u64,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i32,
    v46: i64,
    v47: i64,
    v48: f64,
    v49: u64,
    v5: u64,
    v50: i128,
    v51: i64,
    v52: u8,
    v56: i128,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: u64,
    v62: u64,
    v63: i64,
    v64: u64,
    v65: i128,
    v66: i128,
    v67: i64,
    v7: u64,
    v8: u8,
    v9: u64,
    _ret: i64,
}

// split-helper 1/4 | addr=0x601b10 | source=crates/kr-app/src/url.rs:63 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_601b10_part0(l: &mut Locals601B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = l.a2;
            l.v3 = ((l.a2.wrapping_add(65_i64)) as i8);
            l.v4 = (l.a2 as u64);
            l.v5 = ((l.a2.wrapping_add(1_i64)) as u64);
            l.v6 = (l.a2.wrapping_add(2_i64));
            l.v7 = ((l.a2.wrapping_add(5_i64)) as u64);
            l.v8 = ((l.a2.wrapping_add(64_i64)) as u8);
            l.v64 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v7 as i64) <= (l.v64 as i64)) { 1 } else { 63 });
        }
        1 => {
            l.s2 = (l.a2.wrapping_add(6_i64));
            l.v25 = ((l.a2.wrapping_add(56_i64)) as u64);
            l.v26 = ((l.a2.wrapping_add(4_i64)) as u64);
            l.v63 = 72340172838076673_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.n = ((l.v25 as i64) as u64);
            l.v52 = ((l.v8 as i64) as u8);
            l.v61 = ((l.v7 as i64) as u64);
            return Some(2);
        }
        2 => {
            return Some(if (((l.v3 as i64) & 1_i64) == 0_i64) { 3 } else { 61 });
        }
        3 => {
            l.v11 = ((l.v4 as i64) as u64);
            return Some(if ((l.v7 as i64) >= (l.v26 as i64)) { 4 } else { 53 });
        }
        4 => {
            l.v28 = ((l.s2.wrapping_add(((l.v25 as i64).wrapping_sub(1_i64)))) as u8);
            l.v29 = (_mm_shuffle_epi32(&[(l.v63.wrapping_mul((l.v28 as i64))), 68_i64]) as i128);
            return Some(5);
        }
        5 => {
            l.v30 = (((l.v7 as i64).wrapping_sub((l.v26 as i64))) as u64);
            l.v31 = (l.v6.wrapping_add((l.v26 as i64)));
            return Some(if (((l.v7 as i64).wrapping_sub((l.v26 as i64))) > 15_i64) { 6 } else { 36 });
        }
        6 => {
            l.v33 = ((((l.v31.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v31)) as u64);
            return Some(if ((l.v33 as i64) != 0_i64) { 7 } else { 17 });
        }
        7 => {
            l.v32 = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(if ((l.v31.wrapping_add(l.v32)) != (l.v28 as i64)) { 9 } else { 16 });
        }
        9 => {
            return Some(if ((l.v33 as i64) == 0_i64) { 10 } else { 15 });
        }
        10 => {
            l.v34 = ((l.v11 as i64) as u64);
            l.v35 = (((l.v30 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v33 as i64) <= ((l.v30 as i64).wrapping_sub(16_i64))) { 11 } else { 13 });
        }
        11 => {
            return Some(19);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(24);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(8);
        }
        16 => {
            return Some(35);
        }
        17 => {
            l.v34 = ((l.v11 as i64) as u64);
            l.v35 = (((l.v30 as i64).wrapping_sub(16_i64)) as u64);
            l.v33 = (0_i64 as u64);
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v36 = (_mm_xor_si128(&[_mm_loadu_si128(&[(l.v31.wrapping_add((l.v33 as i64)))]), (l.v29 as i64)]) as i128);
            l.v37 = (_mm_or_si128(&[_mm_sub_epi64(&[(l.si128 as i64), (l.v36 as i64)]), (l.v36 as i64)]) as i128);
            return Some(if ((((l.v37 as i64).wrapping_add(0_i64)) & (-9187201950435737472_i64 & (_mm_shuffle_epi32(&[(l.v37 as i64), 238_i64]).wrapping_add(0_i64)))) != -9187201950435737472_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(23);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v33 = ((l.v33 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v33 as i64) <= (l.v35 as i64)) { 18 } else { 23 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v25 = ((l.n as i64) as u64);
            l.v11 = ((l.v34 as i64) as u64);
            return Some(if ((l.v30 as i64) == (l.v33 as i64)) { 25 } else { 28 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = ((l.v2.wrapping_add(4_i64)), (l.v7 as i64));
            l.v26 = ((l.v7 as i64) as u64);
            return Some(52);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v38 = ((l.v33 as i64).wrapping_add(l.v31));
            l.v39 = 0_i64;
            return Some(29);
        }
        29 => {
            return Some(if ((l.v38.wrapping_add(l.v39)) != (l.v28 as i64)) { 30 } else { 34 });
        }
        30 => {
            return Some(if (((l.v7 as i64).wrapping_sub(((l.v33 as i64).wrapping_sub((l.v26 as i64))))) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(26);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(29);
        }
        34 => {
            l.v32 = ((l.v33 as i64).wrapping_add(l.v39));
            return Some(35);
        }
        35 => {
            return Some(46);
        }
        36 => {
            return Some(if ((l.v7 as i64) == (l.v26 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(26);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v32 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x601b10 | source=crates/kr-app/src/url.rs:63 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_601b10_part1(l: &mut Locals601B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v31.wrapping_add(l.v32)) != (l.v28 as i64)) { 41 } else { 45 });
        }
        41 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(26);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(40);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v26 = ((l.v26 as i64).wrapping_add((l.v32.wrapping_add(1_i64))) as u64);
            let _ = ((l.v2.wrapping_add(4_i64)), (l.v26 as i64));
            l.v40 = (((l.v26 as i64).wrapping_sub((l.v25 as i64))) as u64);
            return Some(if (((l.v26 as i64) >= (l.v25 as i64)) && ((l.v26 as i64) <= (l.v64 as i64))) { 47 } else { 51 });
        }
        47 => {
            l.v62 = ((l.v11 as i64) as u64);
            l.v41 = l.v2;
            l.v42 = l.v6;
            l.v43 = ((l.v5 as i64) as u64);
            l.v65 = ((l.v29 as i64) as i128);
            l.v44 = (bcmp(&[(l.v6.wrapping_add((l.v40 as i64))), l.s2, (l.v25 as i64)]) as i32);
            l.v29 = (_mm_load_si128(&[(l.v65 as i64)]) as i128);
            l.v11 = ((l.v62 as i64) as u64);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v25 = ((l.n as i64) as u64);
            l.v5 = ((l.v43 as i64) as u64);
            l.v8 = ((l.v52 as i64) as u8);
            l.v6 = l.v42;
            l.v7 = ((l.v61 as i64) as u64);
            l.v2 = l.v41;
            return Some(if ((l.v44 as i64) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            let _ = (l.v41, (l.v26 as i64));
            l.v3 = (0_i64 as i8);
            l.v4 = ((l.v26 as i64) as u64);
            return Some(57);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v7 as i64) >= (l.v26 as i64)) { 5 } else { 52 });
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = ((l.v2.wrapping_add(65_i64)), 1_i64);
            l.v3 = (1_i64 as i8);
            l.v4 = ((l.v11 as i64) as u64);
            l.v40 = ((l.v5 as i64) as u64);
            return Some(if (((l.v8 as i64) == 0_i64) && ((l.v5 as i64) == (l.v11 as i64))) { 54 } else { 56 });
        }
        54 => {
            return Some(61);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v10 = (((l.v40 as i64).wrapping_sub((l.v11 as i64))) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(73);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(2);
        }
        61 => {
            return Some(70);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v9 = (((l.v5 as i64).wrapping_sub((l.v4 as i64))) as u64);
            return Some(if ((((if ((l.v9 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) | (l.v8 as i64)) != 1_i64) || ((l.v9 as i64) == 0_i64)) { 64 } else { 68 });
        }
        64 => {
            return Some(if (((l.v3 as i64) & 1_i64) == 0_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = ((l.a2.wrapping_add(65_i64)), 1_i64);
            return Some(66);
        }
        66 => {
            return Some(70);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if (((l.v3 as i64) & 1_i64) != 0_i64) { 69 } else { 72 });
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = ((l.a1.wrapping_add(0_i64)), -1_i64);
            l._ret = l.a1;
            return None;
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = ((l.a2.wrapping_add(65_i64)), 1_i64);
            l.v10 = ((l.v9 as i64) as u64);
            l.v11 = ((l.v4 as i64) as u64);
            return Some(73);
        }
        73 => {
            l.v12 = (l.v6.wrapping_add((l.v11 as i64)));
            l.v13 = (l.v6.wrapping_add(((l.v11 as i64).wrapping_add(8_i64))));
            l.v14 = (0_i64 as u64);
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(if true { 76 } else { 123 });
        }
        76 => {
            l.v15 = (((l.v10 as i64).wrapping_sub((l.v14 as i64))) as u64);
            l.v16 = (l.v12.wrapping_add((l.v14 as i64)));
            return Some(if (((l.v10 as i64).wrapping_sub((l.v14 as i64))) > 15_i64) { 77 } else { 106 });
        }
        77 => {
            l.v18 = ((((l.v16.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v16)) as u64);
            return Some(if ((l.v18 as i64) != 0_i64) { 78 } else { 88 });
        }
        78 => {
            l.v17 = 0_i64;
            return Some(79);
        }
        79 => {
            return Some(if ((l.v16.wrapping_add(l.v17)) != 61_i64) { 80 } else { 87 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x601b10 | source=crates/kr-app/src/url.rs:63 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_601b10_part2(l: &mut Locals601B10, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if ((l.v18 as i64) == 0_i64) { 81 } else { 86 });
        }
        81 => {
            l.v19 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v18 as i64) <= ((l.v15 as i64).wrapping_sub(16_i64))) { 82 } else { 84 });
        }
        82 => {
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(95);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(79);
        }
        87 => {
            return Some(105);
        }
        88 => {
            l.v19 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            l.v18 = (0_i64 as u64);
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if (((((l.v13.wrapping_add(((l.v14 as i64).wrapping_add((l.v18 as i64))))) ^ 4412750543122677053_i64) | (72340172838076672_i64.wrapping_sub(((l.v13.wrapping_add(((l.v14 as i64).wrapping_add((l.v18 as i64))))) ^ 4412750543122677053_i64)))) & (((l.v13.wrapping_add(((l.v14 as i64).wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub(((l.v13.wrapping_add(((l.v14 as i64).wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))))) ^ 4412750543122677053_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v18 = ((l.v18 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v18 as i64) <= (l.v19 as i64)) { 89 } else { 94 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(if ((l.v15 as i64) == (l.v18 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(129);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v20 = ((l.v18 as i64).wrapping_add(l.v16));
            l.v21 = 0_i64;
            return Some(99);
        }
        99 => {
            return Some(if ((l.v20.wrapping_add(l.v21)) != 61_i64) { 100 } else { 104 });
        }
        100 => {
            return Some(if (((l.v10 as i64).wrapping_sub(((l.v18 as i64).wrapping_sub((l.v14 as i64))))) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(129);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(99);
        }
        104 => {
            l.v17 = ((l.v18 as i64).wrapping_add(l.v21));
            return Some(105);
        }
        105 => {
            return Some(116);
        }
        106 => {
            return Some(if ((l.v10 as i64) == (l.v14 as i64)) { 107 } else { 109 });
        }
        107 => {
            return Some(129);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v17 = 0_i64;
            return Some(110);
        }
        110 => {
            return Some(if ((l.v16.wrapping_add(l.v17)) != 61_i64) { 111 } else { 115 });
        }
        111 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(129);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(110);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v22 = ((l.v17.wrapping_add(((l.v14 as i64).wrapping_add(1_i64)))) as u64);
            l.v23 = (((l.v14 as i64).wrapping_add(l.v17)) as u64);
            return Some(if ((l.v23 as i64) < (l.v10 as i64)) { 117 } else { 119 });
        }
        117 => {
            return Some(123);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v14 = ((l.v22 as i64) as u64);
            return Some(if ((l.v22 as i64) > (l.v10 as i64)) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x601b10 | source=crates/kr-app/src/url.rs:63 | blocks=120..136
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_601b10_part3(l: &mut Locals601B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_602050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(129);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(75);
        }
        123 => {
            l.v24 = ((l.v12.wrapping_add((l.v23 as i64))) as i8);
            return Some(if ((l.v22 as i64) > (l.v10 as i64)) { 124 } else { 126 });
        }
        124 => {
            return Some(127);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v14 = ((l.v22 as i64) as u64);
            return Some(if ((l.v24 as i64) != 61_i64) { 74 } else { 127 });
        }
        127 => {
            return Some(if ((l.v24 as i64) != 61_i64) { 128 } else { 131 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_602050(&[(l.v56 as i64), l.v12, (l.v10 as i64), -9187201950435737472_i64]);
            l.v58 = 0_i64;
            l.v59 = 1_i64;
            l.v60 = 0_i64;
            return Some(134);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v46 = l.v12;
            let _ = sub_602050(&[(l.v66 as i64), l.v12, (l.v23 as i64), -9187201950435737472_i64]);
            l.v49 = (((l.v23 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v10 as i64) > (l.v49 as i64)) && ((l.v46.wrapping_add((l.v49 as i64))) < -64_i64)) { 132 } else { 133 });
        }
        132 => {
            let _ = sub_1726a0(&[l.v46, (l.v10 as i64), (l.v49 as i64), (l.v10 as i64), 0_i64, (l.v48 as i64)]);
            return Some(133);
        }
        133 => {
            let _ = sub_602050(&[l.v58, ((l.v49 as i64).wrapping_add(l.v46)), ((l.v10 as i64).wrapping_sub((l.v49 as i64))), l.v47]);
            l.v57 = l.v67;
            l.v56 = (_mm_loadu_si128(&[(l.v66 as i64)]) as i128);
            return Some(134);
        }
        134 => {
            l.v50 = (_mm_load_si128(&[(l.v56 as i64)]) as i128);
            l.result = l.v57;
            l.v51 = l.v58;
            let _ = (((l.a1.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v59);
            let _ = (((l.a1.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v60);
            let _ = (((l.a1.wrapping_add(1_i64)).wrapping_add(0_i64)), l.result);
            let _ = (((l.a1.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v51);
            let _ = (l.a1, (l.v50 as i64));
            l._ret = l.result;
            return None;
        }
        135 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x601b10 | size=1331B | source=crates/kr-app/src/url.rs:63
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:63 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_601b10(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = Locals601B10 {
        a1,
        a2,
        n: 0_u64,
        result: 0_i64,
        s2: 0_i64,
        si128: 0_i128,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_u64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_i8,
        v25: 0_u64,
        v26: 0_u64,
        v28: 0_u8,
        v29: 0_i128,
        v3: 0_i8,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_u64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i32,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_u8,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i64,
        v7: 0_u64,
        v8: 0_u8,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_601b10_part0(&mut l, _pc),
            1 => sub_601b10_part1(&mut l, _pc),
            2 => sub_601b10_part2(&mut l, _pc),
            3 => sub_601b10_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x601660 | size=691B | source=crates/kr-app/src/url.rs:84
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:84 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_601660(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64) {
    let mut ptr: u64 = 0_u64;
    let mut ptra: i64 = 0_i64;
    let mut sizea: u64 = 0_u64;
    let mut srca: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_1a07e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v9 = (a1.wrapping_add(1_i64));
                ptr = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((ptr as i64) == 0_i64) { 1 } else { 23 };
            }
            1 => {
                _pc = 2;
            }
            2 => {
                v15 = malloc(&[(a3 as i64)]);
                _pc = if (v15 == 0_i64) { 3 } else { 5 };
            }
            3 => {
                let _ = sub_16c973(&[1_i64, (a3 as i64)]);
                _pc = 37;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v6 = (v15 as u64);
                let _ = memcpy(&[v15, a2, (a3 as i64)]);
                v5 = (a5 as u64);
                _pc = if (a5 < 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_16c9a0(&[v11, v12, v10]);
                _pc = 8;
            }
            8 => {
                _pc = if (a5 != 0_i64) { 9 } else { 17 };
            }
            9 => {
                v16 = malloc(&[a5]);
                _pc = if (v16 == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 37;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v17 = v16;
                let _ = memcpy(&[v16, a4, a5]);
                v18 = a1;
                _pc = if ((ptr as i64) != a1) { 13 } else { 16 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v19 = (6_i64.wrapping_mul((ptr as i64)));
                let _ = ((v9.wrapping_add(v19)), (a3 as i64));
                let _ = ((v9.wrapping_add((v19.wrapping_add(1_i64)))), (v6 as i64));
                let _ = ((v9.wrapping_add((v19.wrapping_add(2_i64)))), (a3 as i64));
                let _ = ((v9.wrapping_add((v19.wrapping_add(3_i64)))), (v5 as i64));
                let _ = ((v9.wrapping_add((v19.wrapping_add(4_i64)))), v17);
                let _ = ((v9.wrapping_add((v19.wrapping_add(5_i64)))), (v5 as i64));
                let _ = ((v18.wrapping_add(2_i64)), ((ptr as i64).wrapping_add(1_i64)));
                return;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 21;
            }
            17 => {
                v17 = 1_i64;
                v18 = a1;
                _pc = if ((ptr as i64) != a1) { 18 } else { 20 };
            }
            18 => {
                _pc = 14;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v20 = v18;
                let _ = sub_1a07e0(&[v18]);
                v18 = v20;
                v5 = (a5 as u64);
                v9 = (v20.wrapping_add(1_i64));
                _pc = 14;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v6 = (0_i64 as u64);
                v5 = (0_i64 as u64);
                _pc = 24;
            }
            24 => {
                _pc = if (((v9.wrapping_add(((v5 as i64).wrapping_add(16_i64)))) != (a3 as i64)) || (bcmp(&[(v9.wrapping_add(((v5 as i64).wrapping_add(8_i64)))), a2, (a3 as i64)]) != 0_i64)) { 25 } else { 29 };
            }
            25 => {
                v6 = (v6 as i64).wrapping_add(1_i64) as u64;
                v5 = ((v5 as i64).wrapping_add(48_i64) as u64);
                _pc = if ((48_i64.wrapping_mul((ptr as i64))) == (v5 as i64)) { 26 } else { 28 };
            }
            26 => {
                _pc = 2;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 24;
            }
            29 => {
                v5 = (a5 as u64);
                _pc = if (a5 < 0_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 7;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (a5 != 0_i64) { 33 } else { 39 };
            }
            33 => {
                v13 = malloc(&[a5]);
                _pc = if (v13 != 0_i64) { 34 } else { 36 };
            }
            34 => {
                v14 = v13;
                let _ = memcpy(&[v13, a4, a5]);
                _pc = 40;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                let _ = sub_16c973(&[1_i64, (v5 as i64)]);
                _pc = 38;
            }
            38 => {
                let _ = sub_16cbb7(&[(v6 as i64), (v5 as i64), 0_i64]);
                _pc = 39;
            }
            39 => {
                v14 = 1_i64;
                _pc = 40;
            }
            40 => {
                v21 = (v9.wrapping_add((6_i64.wrapping_mul((v6 as i64)))));
                _pc = if ((v21.wrapping_add(3_i64)) != 0_i64) { 41 } else { 42 };
            }
            41 => {
                let _ = free(&[(v21.wrapping_add(4_i64))]);
                _pc = 42;
            }
            42 => {
                let _ = ((v21.wrapping_add(3_i64)), a5);
                let _ = ((v21.wrapping_add(4_i64)), v14);
                let _ = ((v21.wrapping_add(5_i64)), a5);
                v6 = (v6 as i64).wrapping_add(1_i64) as u64;
                v5 = ((ptr as i64) as u64);
                _pc = 43;
            }
            43 => {
                _pc = if ((v6 as i64) < (v5 as i64)) { 44 } else { 55 };
            }
            44 => {
                _pc = if (((v9.wrapping_add(((6_i64.wrapping_mul((v6 as i64))).wrapping_add(2_i64)))) != (a3 as i64)) || ({ let _ = ({ v22 = (v9.wrapping_add((6_i64.wrapping_mul((v6 as i64))))); (v22 as i64) }); ({ let _ = ({ ptra = (v22.wrapping_add(1_i64)); (ptra as i64) }); (bcmp(&[ptra, a2, (a3 as i64)]) != 0_i64) }) })) { 45 } else { 46 };
            }
            45 => {
                v6 = (v6 as i64).wrapping_add(1_i64) as u64;
                _pc = 54;
            }
            46 => {
                srca = v22;
                sizea = ((v22.wrapping_add(3_i64)) as u64);
                v30 = (v22.wrapping_add(4_i64));
                let _ = memmove(&[v22, (v22.wrapping_add(6_i64)), (48_i64.wrapping_mul(((v5 as i64).wrapping_add((!(v6 as i64))))))]);
                let _ = ((a1.wrapping_add(2_i64)), (((v5 as i64).wrapping_neg()).wrapping_neg()));
                _pc = if (srca != 0_i64) { 47 } else { 51 };
            }
            47 => {
                _pc = if (srca == -1_i64) { 48 } else { 50 };
            }
            48 => {
                _pc = 38;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                let _ = free(&[ptra]);
                _pc = 51;
            }
            51 => {
                _pc = if ((sizea as i64) != 0_i64) { 52 } else { 53 };
            }
            52 => {
                let _ = free(&[v30]);
                _pc = 53;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                _pc = 43;
            }
            55 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=396 | chunks=10
#[allow(dead_code)]
struct Locals737680 {
    a1: u64,
    a2: u64,
    a3: i64,
    i: i64,
    j: i64,
    k: u64,
    ptr: i64,
    size: u64,
    sizea: u64,
    sizeb: u64,
    src: i64,
    v10: i64,
    v103: i64,
    v104: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: f64,
    v110: u64,
    v111: i64,
    v113: i64,
    v114: u64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: u64,
    v122: i64,
    v123: i64,
    v124: u64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v13: u64,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: u64,
    v134: i64,
    v135: i8,
    v136: i16,
    v14: u64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: i32,
    v19: i32,
    v20: i32,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: u64,
    v34: i64,
    v35: u64,
    v36: i64,
    v38: u64,
    v39: u64,
    v4: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: u64,
    v45: i8,
    v46: u64,
    v47: u64,
    v48: i64,
    v49: f64,
    v5: u64,
    v50: i8,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: f64,
    v55: bool,
    v56: u64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: u64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i8,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i32,
    v74: i32,
    v75: i32,
    v76: i32,
    v77: u8,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: u64,
    v81: u64,
    v82: i64,
    v84: u64,
    v86: i64,
    v87: i64,
    v88: u64,
    v89: u64,
    v9: i64,
    v90: i8,
    v91: u64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
}

// split-helper 1/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part0(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f7e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if (l.a3 < 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(80);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = (l.a3 as u64);
            l.v6 = (l.a2 as i64);
            l.v125 = (l.a1 as i64);
            return Some(if (l.a3 != 0_i64) { 4 } else { 10 });
        }
        4 => {
            l.v7 = malloc(&[l.a3]);
            return Some(if (l.v7 == 0_i64) { 5 } else { 9 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            return Some(7);
        }
        7 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(86);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v3 = l.v7;
            let _ = memcpy(&[l.v7, l.v6, (l.v5 as i64)]);
            l.v8 = ((l.v5 as i64) as u64);
            return Some(11);
        }
        10 => {
            l.v8 = (0_i64 as u64);
            l.v3 = (0_i64.wrapping_add(1_i64));
            return Some(11);
        }
        11 => {
            let _ = sub_351dc0(&[l.v128, l.v6, (l.v8 as i64), 0_i64, 3_i64]);
            let _ = sub_5f7e90(&[l.v120, l.v128]);
            return Some(if (l.v120 != 0_i64) { 12 } else { 33 });
        }
        12 => {
            l.v12 = ((l.v121 as i64) as u64);
            return Some(if ((l.v121 as i64) != 0_i64) { 13 } else { 23 });
        }
        13 => {
            return Some(if ((l.v121 as i64) >= (l.v5 as i64)) { 14 } else { 18 });
        }
        14 => {
            return Some(if ((l.v121 as i64) != (l.v5 as i64)) { 15 } else { 17 });
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = sub_1726a0(&[l.v6, (l.v5 as i64), 0_i64, (l.v121 as i64), 0_i64, (l.v11 as i64)]);
            return Some(17);
        }
        17 => {
            return Some(22);
        }
        18 => {
            return Some(if ((l.v6.wrapping_add((l.v121 as i64))) <= -65_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(16);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v120 = l.v6;
            l.v128 = l.v120;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v126, 0_i64, l.v128]);
            l.v9 = (l.v126.wrapping_add(0_i64));
            l.v14 = (((l.v12 as i64).wrapping_add(3_i64)) as u64);
            l.v13 = (((l.v5 as i64).wrapping_sub((l.v14 as i64))) as u64);
            return Some(if ((l.v5 as i64) <= (l.v14 as i64)) { 24 } else { 28 });
        }
        24 => {
            return Some(if ((l.v5 as i64) != (l.v14 as i64)) { 25 } else { 27 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_1726a0(&[l.v6, (l.v5 as i64), (l.v14 as i64), (l.v5 as i64), 0_i64, (l.v11 as i64)]);
            return Some(27);
        }
        27 => {
            return Some(32);
        }
        28 => {
            return Some(if ((l.v6.wrapping_add((l.v14 as i64))) <= -65_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(26);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v117 = (l.v126.wrapping_add(0_i64));
            l.v118 = (l.v126.wrapping_add(2_i64));
            l.v119 = (l.v126.wrapping_add(1_i64));
            l.v6 = (l.v6 as i64).wrapping_add((l.v14 as i64));
            return Some(34);
        }
        33 => {
            l.v119 = 1_i64;
            l.v118 = 0_i64;
            l.v117 = 0_i64;
            l.v13 = ((l.v5 as i64) as u64);
            return Some(34);
        }
        34 => {
            l.v15 = (l.v6.wrapping_add((l.v13 as i64)));
            l.v16 = 0_i64;
            l.v17 = (-9223231265006682112_i64 as u64);
            l.src = l.v6;
            return Some(35);
        }
        35 => {
            return Some(if (l.v6 != l.v15) { 36 } else { 51 });
        }
        36 => {
            l.v9 = l.v6;
            l.v4 = (l.v16 as u64);
            l.v10 = l.v6;
            return Some(if ((l.v10 & 128_i64) != 0_i64) { 37 } else { 44 });
        }
        37 => {
            l.v18 = ((l.v10 & 31_i64) as i32);
            l.v19 = (((l.v6.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if (l.v10 <= 223_i64) { 38 } else { 39 });
        }
        38 => {
            l.v6 = (l.v6 as i64).wrapping_add(2_i64);
            l.v10 = ((l.v19 as i64) | ((l.v18 as i64).wrapping_shl((6_i64 as u32))));
            return Some(43);
        }
        39 => {
            l.v20 = ((((l.v19 as i64).wrapping_shl((6_i64 as u32))) | ((l.v6.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if (l.v10 < 240_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part1(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6ea00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v6 = (l.v6 as i64).wrapping_add(3_i64);
            l.v10 = (((l.v18 as i64).wrapping_shl((12_i64 as u32))) | (l.v20 as i64));
            return Some(42);
        }
        41 => {
            l.v6 = (l.v6 as i64).wrapping_add(4_i64);
            l.v10 = (((l.v10 & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v20 as i64).wrapping_shl((6_i64 as u32))) | ((l.v9.wrapping_add(3_i64)) & 63_i64)));
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(45);
        }
        44 => {
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            return Some(45);
        }
        45 => {
            l.v16 = (l.v6.wrapping_add(((l.v4 as i64).wrapping_sub(l.v9))));
            return Some(if (l.v10 <= 63_i64) { 46 } else { 50 });
        }
        46 => {
            l.v9 = l.v10;
            return Some(if (_bittest64(&[(l.v17 as i64), l.v10]) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(52);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(35);
        }
        51 => {
            l.v4 = ((l.v13 as i64) as u64);
            return Some(52);
        }
        52 => {
            l.v21 = (0_i64.wrapping_add(1_i64));
            l.v22 = 1_i64;
            l.v124 = ((l.v5 as i64) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 53 } else { 75 });
        }
        53 => {
            return Some(if ((l.v13 as i64) <= (l.v4 as i64)) { 54 } else { 58 });
        }
        54 => {
            return Some(if ((l.v13 as i64) != (l.v4 as i64)) { 55 } else { 57 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = sub_1726a0(&[l.src, (l.v13 as i64), 0_i64, (l.v4 as i64), 0_i64, (l.v11 as i64)]);
            return Some(57);
        }
        57 => {
            return Some(62);
        }
        58 => {
            return Some(if ((l.src.wrapping_add((l.v4 as i64))) <= -65_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(56);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v5 = (l.v3 as u64);
            l.v23 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v23 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(7);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v22 = l.v23;
            let _ = memcpy(&[l.v23, l.src, (l.v4 as i64)]);
            return Some(if ((l.v13 as i64) <= (l.v4 as i64)) { 66 } else { 70 });
        }
        66 => {
            return Some(if ((l.v13 as i64) != (l.v4 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = sub_1726a0(&[l.src, (l.v13 as i64), (l.v4 as i64), (l.v13 as i64), 0_i64, (l.v24 as i64)]);
            return Some(69);
        }
        69 => {
            return Some(74);
        }
        70 => {
            return Some(if ((l.src.wrapping_add((l.v4 as i64))) < -64_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(68);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v123 = l.v3;
            l.v3 = (l.v13 as i64);
            l.v25 = (((l.v13 as i64).wrapping_sub((l.v4 as i64))) as u64);
            l.v108 = (l.src.wrapping_add((l.v4 as i64)));
            l.v128 = 0_i64;
            let _ = (0_i64, (l.v4 as i64));
            l.v130 = l.v22;
            l.v131 = ((l.v4 as i64) as u64);
            l.v132 = 0_i64;
            l.v133 = ((l.v4 as i64) as u64);
            l.v134 = 274877907008_i64;
            l.v135 = (1_i64 as i8);
            l.v136 = (1_i64 as i16);
            l.v26 = sub_a6ea00(&[l.v128, l.v10, l.v9, (l.v17 as i64), l.v16]);
            l.v27 = l.a3;
            return Some(if (l.v26 != 0_i64) { 76 } else { 77 });
        }
        76 => {
            l.v21 = l.v26;
            return Some(78);
        }
        77 => {
            l.v27 = 0_i64;
            return Some(78);
        }
        78 => {
            return Some(if (l.v27 < 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part2(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_16c9a0(&[(l.a1 as i64), (l.a2 as i64), l.a3]);
            return Some(81);
        }
        81 => {
            l.v103 = l.v3;
            l.size = ((l.v25 as i64) as u64);
            l.v122 = l.v22;
            return Some(if (l.v27 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            l.v3 = (0_i64.wrapping_add(1_i64));
            l.v47 = (0_i64 as u64);
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v109 = (l.a3 as u64);
            l.v28 = (l.v27 as u64);
            l.v29 = malloc(&[l.v27]);
            return Some(if (l.v29 == 0_i64) { 85 } else { 88 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_16c973(&[1_i64, (l.v109 as i64)]);
            return Some(358);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v30 = l.v29;
            let _ = memcpy(&[l.v29, l.v21, (l.v28 as i64)]);
            return Some(if (l.v30 != 91_i64) { 89 } else { 136 });
        }
        89 => {
            l.v3 = l.v30;
            l.v47 = ((l.v109 as i64) as u64);
            return Some(90);
        }
        90 => {
            l.v106 = 0_i64;
            l.v5 = ((l.v47 as i64) as u64);
            l.v48 = l.v103;
            l.v109 = ((l.v47 as i64) as u64);
            l.v46 = (1_i64 as u64);
            return Some(91);
        }
        91 => {
            return Some(if true { 92 } else { 102 });
        }
        92 => {
            l.v50 = (1_i64 as i8);
            return Some(if (sub_352d40(&[58_i64, l.v3, (l.v5 as i64)]) != 1_i64) { 93 } else { 95 });
        }
        93 => {
            l.v5 = ((l.v109 as i64) as u64);
            l.ptr = l.v3;
            l.v111 = l.v3;
            l.v110 = ((l.v109 as i64) as u64);
            return Some(222);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v5 = (l.a3 as u64);
            l.a2 = ((l.v109 as i64) as u64);
            return Some(if ((l.v3.wrapping_add(l.a3)) == 58_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(102);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if (l.a3 > (l.v109 as i64)) { 99 } else { 101 });
        }
        99 => {
            l.v5 = ((l.v109 as i64) as u64);
            l.ptr = l.v3;
            l.v111 = l.v3;
            l.v110 = ((l.v109 as i64) as u64);
            return Some(222);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(91);
        }
        102 => {
            return Some(if (l.a3 == 0_i64) { 103 } else { 125 });
        }
        103 => {
            l.ptr = l.v3;
            l.v46 = (1_i64 as u64);
            l.a1 = ((l.size as i64) as u64);
            return Some(104);
        }
        104 => {
            l.v3 = ((l.v5 as i64).wrapping_add(1_i64));
            return Some(if ((l.a2 as i64) <= ((l.v5 as i64).wrapping_add(1_i64))) { 105 } else { 109 });
        }
        105 => {
            return Some(if ((l.a2 as i64) != ((l.v5 as i64).wrapping_add(1_i64))) { 106 } else { 108 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_1726a0(&[l.ptr, (l.a2 as i64), ((l.v5 as i64).wrapping_add(1_i64)), (l.a2 as i64), 0_i64, (l.v49 as i64)]);
            return Some(108);
        }
        108 => {
            return Some(113);
        }
        109 => {
            return Some(if ((l.v3.wrapping_add(l.ptr)) < -64_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(107);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v52 = (((l.a2 as i64).wrapping_sub(l.v3)) as u64);
            return Some(if (((l.a2 as i64).wrapping_sub(l.v3)) < 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(80);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v111 = (l.v46 as i64);
            return Some(if ((l.a2 as i64) == l.v3) { 117 } else { 119 });
        }
        117 => {
            l.v46 = (1_i64 as u64);
            l.v106 = 0_i64;
            l.v110 = ((l.v5 as i64) as u64);
            l.v50 = (0_i64 as i8);
            return Some(223);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v53 = sub_308640(&[(l.v52 as i64), 1_i64]);
            return Some(if (l.v53 != 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part3(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v46 = (l.v53 as u64);
            l.v106 = (l.v52 as i64);
            let _ = memcpy(&[l.v53, (l.v3.wrapping_add(l.ptr)), (l.v52 as i64)]);
            l.v50 = (0_i64 as i8);
            l.v110 = ((l.v5 as i64) as u64);
            return Some(222);
        }
        121 => {
            return Some(122);
        }
        122 => {
            let _ = sub_16c973(&[1_i64, (l.v52 as i64)]);
            return Some(123);
        }
        123 => {
            l.v54 = (sub_16c973(&[1_i64, l.src]) as f64);
            return Some(124);
        }
        124 => {
            let _ = sub_1726a0(&[l.v3, l.v106, (l.v46 as i64), l.v106, 0_i64, (l.v54 as i64)]);
            return Some(125);
        }
        125 => {
            return Some(if (l.a3 > (l.v109 as i64)) { 126 } else { 128 });
        }
        126 => {
            return Some(360);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if (l.a3 < 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(80);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v51 = sub_308640(&[l.a3, 1_i64]);
            return Some(if (l.v51 != 0_i64) { 132 } else { 134 });
        }
        132 => {
            l.v46 = (l.v51 as u64);
            l.ptr = l.v3;
            let _ = memcpy(&[l.v51, l.v3, (l.v5 as i64)]);
            l.a1 = ((l.size as i64) as u64);
            l.a2 = ((l.v109 as i64) as u64);
            return Some(104);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(6);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v114 = ((l.v28 as i64) as u64);
            l.v106 = ((l.v28 as i64).wrapping_sub(1_i64));
            l.v3 = (l.v30.wrapping_add(1_i64));
            l.ptr = l.v30;
            l.v31 = (l.v30.wrapping_add(9_i64));
            l.v32 = (l.v106 as u64);
            l.v33 = (0_i64 as u64);
            l.v34 = (l.src.wrapping_add((l.v4 as i64)));
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if true { 139 } else { 188 });
        }
        139 => {
            l.v35 = (((l.v32 as i64).wrapping_sub((l.v33 as i64))) as u64);
            l.v36 = (l.v3.wrapping_add((l.v33 as i64)));
            return Some(if (((l.v32 as i64).wrapping_sub((l.v33 as i64))) <= 15_i64) { 140 } else { 151 });
        }
        140 => {
            return Some(if ((l.v32 as i64) == (l.v33 as i64)) { 141 } else { 143 });
        }
        141 => {
            return Some(194);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.i = 0_i64;
            return Some(144);
        }
        144 => {
            return Some(if ((l.v36.wrapping_add(l.i)) != 93_i64) { 145 } else { 149 });
        }
        145 => {
            return Some(if ((l.v35 as i64) == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(194);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(144);
        }
        149 => {
            return Some(180);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v38 = ((((l.v36.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v36)) as u64);
            return Some(if ((l.v38 as i64) != 0_i64) { 152 } else { 163 });
        }
        152 => {
            l.i = 0_i64;
            return Some(153);
        }
        153 => {
            return Some(if (l.i != (l.v38 as i64)) { 154 } else { 159 });
        }
        154 => {
            return Some(if ((l.v36.wrapping_add(l.i)) == 93_i64) { 156 } else { 158 });
        }
        155 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(153);
        }
        156 => {
            return Some(180);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(153);
        }
        159 => {
            l.v39 = ((l.v32 as i64) as u64);
            l.v40 = (((l.v35 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v38 as i64) > ((l.v35 as i64).wrapping_sub(16_i64))) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part4(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(170);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(164);
        }
        163 => {
            l.v39 = ((l.v32 as i64) as u64);
            l.v40 = (((l.v35 as i64).wrapping_sub(16_i64)) as u64);
            l.v38 = (0_i64 as u64);
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if (((((l.v31.wrapping_add(((l.v33 as i64).wrapping_add((l.v38 as i64))))) ^ 6727636073941130589_i64) | (72340172838076672_i64.wrapping_sub(((l.v31.wrapping_add(((l.v33 as i64).wrapping_add((l.v38 as i64))))) ^ 6727636073941130589_i64)))) & (((l.v31.wrapping_add((((l.v33 as i64).wrapping_sub(8_i64)).wrapping_add((l.v38 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v31.wrapping_add((((l.v33 as i64).wrapping_sub(8_i64)).wrapping_add((l.v38 as i64))))) ^ 6727636073941130589_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(169);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v38 = ((l.v38 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v38 as i64) <= (l.v40 as i64)) { 165 } else { 169 });
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(if ((l.v35 as i64) == (l.v38 as i64)) { 171 } else { 173 });
        }
        171 => {
            l.v109 = (1_i64 as u64);
            l.v106 = 0_i64;
            l.v46 = (1_i64 as u64);
            l.v5 = (0_i64 as u64);
            l.v111 = 1_i64;
            l.v110 = (0_i64 as u64);
            l.v50 = (0_i64 as i8);
            l.a1 = ((l.size as i64) as u64);
            l.v48 = l.v103;
            return Some(223);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v41 = (l.v36.wrapping_add((l.v38 as i64)));
            l.v32 = ((l.v39 as i64) as u64);
            l.v42 = 0_i64;
            l.v34 = (l.src.wrapping_add((l.v4 as i64)));
            return Some(174);
        }
        174 => {
            return Some(if ((l.v41.wrapping_add(l.v42)) != 93_i64) { 175 } else { 179 });
        }
        175 => {
            return Some(if (((l.v39 as i64).wrapping_sub(((l.v38 as i64).wrapping_sub((l.v33 as i64))))) == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(194);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(174);
        }
        179 => {
            l.i = ((l.v38 as i64).wrapping_add(l.v42));
            return Some(180);
        }
        180 => {
            l.v43 = ((l.i.wrapping_add(((l.v33 as i64).wrapping_add(1_i64)))) as u64);
            l.v44 = (((l.v33 as i64).wrapping_add(l.i)) as u64);
            return Some(if ((l.v44 as i64) < (l.v32 as i64)) { 181 } else { 183 });
        }
        181 => {
            return Some(188);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v46 = (1_i64 as u64);
            l.v5 = (0_i64 as u64);
            l.v33 = ((l.v43 as i64) as u64);
            return Some(if ((l.v43 as i64) > (l.v32 as i64)) { 184 } else { 187 });
        }
        184 => {
            l.v106 = 0_i64;
            return Some(185);
        }
        185 => {
            l.v111 = 1_i64;
            l.v110 = (0_i64 as u64);
            l.v50 = (0_i64 as i8);
            l.a1 = ((l.size as i64) as u64);
            l.v48 = l.v103;
            return Some(224);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(138);
        }
        188 => {
            l.v45 = ((l.v3.wrapping_add((l.v44 as i64))) as i8);
            return Some(if ((l.v43 as i64) > (l.v32 as i64)) { 189 } else { 191 });
        }
        189 => {
            return Some(192);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v33 = ((l.v43 as i64) as u64);
            return Some(if ((l.v45 as i64) != 93_i64) { 137 } else { 192 });
        }
        192 => {
            return Some(if ((l.v45 as i64) != 93_i64) { 193 } else { 196 });
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v109 = (1_i64 as u64);
            l.v106 = 0_i64;
            l.v46 = (1_i64 as u64);
            l.v5 = (0_i64 as u64);
            return Some(185);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v120 = l.v3;
            l.v121 = ((l.v44 as i64) as u64);
            l.v128 = l.v120;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v127, 0_i64, l.v128]);
            l.v110 = ((l.v127.wrapping_add(0_i64)) as u64);
            l.v111 = (l.v127.wrapping_add(1_i64));
            l.v5 = ((l.v127.wrapping_add(2_i64)) as u64);
            l.v46 = (((l.v44 as i64).wrapping_add(1_i64)) as u64);
            l.v55 = ((if ((l.v32 as i64) <= (l.v46 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v56 = (((l.v32 as i64).wrapping_sub((l.v46 as i64))) as u64);
            l.v48 = l.v103;
            return Some(if ((!((l.v55 as i64) != 0_i64)) && ((l.v3.wrapping_add((l.v46 as i64))) < -64_i64)) { 197 } else { 199 });
        }
        197 => {
            return Some(124);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v107 = (l.v3.wrapping_add((l.v46 as i64)));
            l.v57 = (l.v56 as i64);
            l.v58 = (((l.v56 as i64).wrapping_sub((l.ptr.wrapping_add((l.v114 as i64))))) as u64);
            l.v59 = 0_i64;
            l.a1 = ((l.size as i64) as u64);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part5(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (l.v59 != l.v57) { 201 } else { 214 });
        }
        201 => {
            l.v71 = l.v59;
            l.v72 = (l.v107.wrapping_add(l.v59));
            l.v73 = (l.v72 as i32);
            return Some(if (((l.v73 as i64) & 128_i64) == 0_i64) { 202 } else { 203 });
        }
        202 => {
            l.v70 = (l.v72.wrapping_add(1_i64));
            return Some(210);
        }
        203 => {
            l.v74 = (((l.v73 as i64) & 31_i64) as i32);
            l.v75 = (((l.v72.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v73 as i64) <= 223_i64) { 204 } else { 205 });
        }
        204 => {
            l.v70 = (l.v72.wrapping_add(2_i64));
            l.v73 = (((l.v75 as i64) | ((l.v74 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(209);
        }
        205 => {
            l.v76 = ((((l.v75 as i64).wrapping_shl((6_i64 as u32))) | ((l.v72.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v73 as i64) < 240_i64) { 206 } else { 207 });
        }
        206 => {
            l.v70 = (l.v72.wrapping_add(3_i64));
            l.v73 = ((((l.v74 as i64).wrapping_shl((12_i64 as u32))) | (l.v76 as i64)) as i32);
            return Some(208);
        }
        207 => {
            l.v77 = ((l.v72.wrapping_add(3_i64)) as u8);
            l.v70 = (l.v72.wrapping_add(4_i64));
            l.v73 = (((((l.v74 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v76 as i64).wrapping_shl((6_i64 as u32))) | ((l.v77 as i64) & 63_i64))) as i32);
            return Some(208);
        }
        208 => {
            l.a1 = ((l.size as i64) as u64);
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v59 = (l.v70.wrapping_add((l.v58 as i64)));
            return Some(if ((l.v73 as i64) != 58_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(215);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(200);
        }
        214 => {
            l.v71 = l.v57;
            return Some(215);
        }
        215 => {
            l.v3 = (l.v57.wrapping_sub(l.v71));
            return Some(if (l.v3 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            l.v106 = 0_i64;
            l.v109 = (1_i64 as u64);
            l.v46 = (1_i64 as u64);
            l.v50 = (0_i64 as i8);
            return Some(223);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v109 = (1_i64 as u64);
            l.v98 = sub_308640(&[l.v3, 1_i64]);
            return Some(if (l.v98 == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(358);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v46 = (l.v98 as u64);
            l.v99 = (l.v107.wrapping_add(l.v71));
            l.v106 = l.v3;
            let _ = memcpy(&[l.v98, l.v99, l.v3]);
            l.v50 = (0_i64 as i8);
            return Some(222);
        }
        222 => {
            l.a1 = ((l.size as i64) as u64);
            return Some(223);
        }
        223 => {
            l.v34 = (l.src.wrapping_add((l.v4 as i64)));
            return Some(224);
        }
        224 => {
            l.v115 = (l.src.wrapping_add(((l.v4 as i64).wrapping_add(8_i64))));
            l.v60 = (0_i64 as u64);
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(if true { 227 } else { 274 });
        }
        227 => {
            l.v61 = (((l.a1 as i64).wrapping_sub((l.v60 as i64))) as u64);
            l.v62 = (l.v34.wrapping_add((l.v60 as i64)));
            return Some(if (((l.a1 as i64).wrapping_sub((l.v60 as i64))) > 15_i64) { 228 } else { 257 });
        }
        228 => {
            l.v64 = ((((l.v62.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v62)) as u64);
            return Some(if ((l.v64 as i64) != 0_i64) { 229 } else { 239 });
        }
        229 => {
            l.v63 = 0_i64;
            return Some(230);
        }
        230 => {
            return Some(if ((l.v62.wrapping_add(l.v63)) != 35_i64) { 231 } else { 238 });
        }
        231 => {
            return Some(if ((l.v64 as i64) == 0_i64) { 232 } else { 237 });
        }
        232 => {
            l.v65 = (((l.v61 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v64 as i64) <= ((l.v61 as i64).wrapping_sub(16_i64))) { 233 } else { 235 });
        }
        233 => {
            return Some(241);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(246);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(230);
        }
        238 => {
            return Some(256);
        }
        239 => {
            l.v65 = (((l.v61 as i64).wrapping_sub(16_i64)) as u64);
            l.v64 = (0_i64 as u64);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part6(l: &mut Locals737680, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(if ((((((l.v60 as i64).wrapping_add((l.v115.wrapping_add((l.v64 as i64))))) ^ 2531906049332683555_i64) | (72340172838076672_i64.wrapping_sub((((l.v60 as i64).wrapping_add((l.v115.wrapping_add((l.v64 as i64))))) ^ 2531906049332683555_i64)))) & ((((l.v60 as i64).wrapping_add((l.v115.wrapping_add(((l.v64 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub((((l.v60 as i64).wrapping_add((l.v115.wrapping_add(((l.v64 as i64).wrapping_sub(8_i64)))))) ^ 2531906049332683555_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(245);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v64 = ((l.v64 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v64 as i64) <= (l.v65 as i64)) { 240 } else { 245 });
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(if ((l.v61 as i64) == (l.v64 as i64)) { 247 } else { 249 });
        }
        247 => {
            l.v104 = 1_i64;
            l.src = 0_i64;
            l.a1 = ((l.size as i64) as u64);
            l.v34 = l.v108;
            return Some(289);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v66 = (l.v62.wrapping_add((l.v64 as i64)));
            l.v67 = 0_i64;
            l.v34 = l.v108;
            return Some(250);
        }
        250 => {
            return Some(if ((l.v66.wrapping_add(l.v67)) != 35_i64) { 251 } else { 255 });
        }
        251 => {
            return Some(if ((l.v48.wrapping_add((((l.v4 as i64).wrapping_neg()).wrapping_sub(((l.v64 as i64).wrapping_sub((l.v60 as i64))))))) == 0_i64) { 252 } else { 254 });
        }
        252 => {
            l.v104 = 1_i64;
            l.src = 0_i64;
            l.a1 = ((l.size as i64) as u64);
            return Some(289);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(250);
        }
        255 => {
            l.v63 = ((l.v64 as i64).wrapping_add(l.v67));
            return Some(256);
        }
        256 => {
            l.a1 = ((l.size as i64) as u64);
            return Some(267);
        }
        257 => {
            return Some(if ((l.a1 as i64) == (l.v60 as i64)) { 258 } else { 260 });
        }
        258 => {
            return Some(288);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v63 = 0_i64;
            return Some(261);
        }
        261 => {
            return Some(if ((l.v62.wrapping_add(l.v63)) != 35_i64) { 262 } else { 266 });
        }
        262 => {
            return Some(if ((l.v61 as i64) == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(288);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(261);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v68 = (((l.v60 as i64).wrapping_add((l.v63.wrapping_add(1_i64)))) as u64);
            l.v3 = ((l.v60 as i64).wrapping_add(l.v63));
            return Some(if ((l.a1 as i64) > l.v3) { 268 } else { 270 });
        }
        268 => {
            return Some(274);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v60 = ((l.v68 as i64) as u64);
            return Some(if ((l.v68 as i64) > (l.a1 as i64)) { 271 } else { 273 });
        }
        271 => {
            return Some(288);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(226);
        }
        274 => {
            l.src = ((l.a1 as i64).wrapping_sub(l.v3));
            l.v69 = ((l.v3.wrapping_add(l.v34)) as i8);
            return Some(if ((l.v68 as i64) > (l.a1 as i64)) { 275 } else { 277 });
        }
        275 => {
            return Some(278);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v60 = ((l.v68 as i64) as u64);
            return Some(if ((l.v69 as i64) != 35_i64) { 225 } else { 278 });
        }
        278 => {
            return Some(if ((l.v69 as i64) == 35_i64) { 279 } else { 287 });
        }
        279 => {
            return Some(if (l.src < 2_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part7(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(376);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v78 = l.v34;
            l.v79 = sub_308640(&[l.src, 1_i64]);
            return Some(if (l.v79 != 0_i64) { 283 } else { 285 });
        }
        283 => {
            l.v104 = l.v79;
            let _ = memcpy(&[l.v79, (l.v3.wrapping_add(l.v78)), l.src]);
            l.v34 = l.v78;
            l.a1 = (l.v3 as u64);
            return Some(289);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(123);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v104 = 1_i64;
            l.src = 0_i64;
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(if (2_i64 != 0_i64) { 291 } else { 380 });
        }
        291 => {
            l.v80 = (0_i64 as u64);
            l.sizea = ((l.a1 as i64) as u64);
            return Some(292);
        }
        292 => {
            return Some(if (2_i64 != 0_i64) { 293 } else { 370 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if (2_i64 != 0_i64) { 295 } else { 363 });
        }
        295 => {
            l.v81 = (((l.a1 as i64).wrapping_sub((l.v80 as i64))) as u64);
            l.v82 = (l.v34.wrapping_add((l.v80 as i64)));
            return Some(if (((l.a1 as i64).wrapping_sub((l.v80 as i64))) <= 15_i64) { 296 } else { 307 });
        }
        296 => {
            return Some(if ((l.a1 as i64) == (l.v80 as i64)) { 297 } else { 299 });
        }
        297 => {
            return Some(345);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.j = 0_i64;
            return Some(300);
        }
        300 => {
            return Some(if ((l.v82.wrapping_add(l.j)) != 63_i64) { 301 } else { 305 });
        }
        301 => {
            return Some(if ((l.v81 as i64) == 0_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(345);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(300);
        }
        305 => {
            return Some(340);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v84 = ((((l.v82.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v82)) as u64);
            return Some(if ((l.v84 as i64) == 0_i64) { 308 } else { 310 });
        }
        308 => {
            l.k = (((l.v81 as i64).wrapping_sub(16_i64)) as u64);
            l.v84 = (0_i64 as u64);
            return Some(321);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.j = 0_i64;
            return Some(311);
        }
        311 => {
            return Some(if (l.j != (l.v84 as i64)) { 312 } else { 317 });
        }
        312 => {
            return Some(if ((l.v82.wrapping_add(l.j)) == 63_i64) { 314 } else { 316 });
        }
        313 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            return Some(311);
        }
        314 => {
            return Some(339);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(311);
        }
        317 => {
            l.k = (((l.v81 as i64).wrapping_sub(16_i64)) as u64);
            return Some(318);
        }
        318 => {
            return Some(if ((l.v84 as i64) <= (l.k as i64)) { 319 } else { 325 });
        }
        319 => {
            return Some(321);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part8(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        320 => {
            l.v84 = ((l.v84 as i64).wrapping_add(16_i64) as u64);
            return Some(318);
        }
        321 => {
            return Some(if ((((((l.v80 as i64).wrapping_add((l.v115.wrapping_add((l.v84 as i64))))) ^ 4557430888798830399_i64) | (72340172838076672_i64.wrapping_sub((((l.v80 as i64).wrapping_add((l.v115.wrapping_add((l.v84 as i64))))) ^ 4557430888798830399_i64)))) & ((((l.v80 as i64).wrapping_add((l.v115.wrapping_add(((l.v84 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub((((l.v80 as i64).wrapping_add((l.v115.wrapping_add(((l.v84 as i64).wrapping_sub(8_i64)))))) ^ 4557430888798830399_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(325);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(318);
        }
        325 => {
            return Some(if ((l.v81 as i64) == (l.v84 as i64)) { 326 } else { 332 });
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v113 = (0_i64.wrapping_add(1_i64));
            l.v3 = 0_i64;
            l.a1 = ((l.sizea as i64) as u64);
            return Some(if ((l.sizea as i64) == 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(349);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(384);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v86 = (l.v82.wrapping_add((l.v84 as i64)));
            l.v87 = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(if ((l.v86.wrapping_add(l.v87)) != 63_i64) { 334 } else { 338 });
        }
        334 => {
            return Some(if (((l.sizea as i64).wrapping_sub(((l.v84 as i64).wrapping_sub((l.v80 as i64))))) == 0_i64) { 335 } else { 337 });
        }
        335 => {
            return Some(327);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(333);
        }
        338 => {
            l.j = ((l.v84 as i64).wrapping_add(l.v87));
            return Some(339);
        }
        339 => {
            l.a1 = ((l.sizea as i64) as u64);
            l.v34 = l.v108;
            return Some(340);
        }
        340 => {
            l.v88 = ((l.j.wrapping_add(((l.v80 as i64).wrapping_add(1_i64)))) as u64);
            l.v89 = (((l.v80 as i64).wrapping_add(l.j)) as u64);
            l.v3 = ((l.a1 as i64).wrapping_sub((l.v89 as i64)));
            return Some(if ((l.a1 as i64) <= (l.v89 as i64)) { 341 } else { 361 });
        }
        341 => {
            l.v80 = ((l.v88 as i64) as u64);
            return Some(if ((l.v88 as i64) <= (l.a1 as i64)) { 342 } else { 344 });
        }
        342 => {
            return Some(294);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v113 = (0_i64.wrapping_add(1_i64));
            l.v3 = 0_i64;
            return Some(if ((l.a1 as i64) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(384);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.sizeb = (1_i64 as u64);
            l.v95 = malloc(&[1_i64]);
            return Some(if (l.v95 != 0_i64) { 350 } else { 359 });
        }
        350 => {
            l.v116 = l.v95;
            let _ = (l.v95, 47_i64);
            return Some(if (l.v3 <= 1_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(392);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v93 = malloc(&[l.v3]);
            return Some(if (l.v93 != 0_i64) { 355 } else { 357 });
        }
        355 => {
            l.v94 = l.v93;
            let _ = memcpy(&[l.v93, l.v113, l.v3]);
            return Some(393);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            return Some(359);
        }
        359 => {
            l.v49 = (sub_16c973(&[1_i64, 1_i64]) as f64);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x737680 | source=crates/kr-app/src/url.rs:124 | blocks=360..396
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_737680_part9(l: &mut Locals737680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_1726a0(&[l.v3, (l.a2 as i64), 0_i64, (l.v5 as i64), 0_i64, (l.v49 as i64)]);
            return Some(361);
        }
        361 => {
            return Some(363);
        }
        362 => {
            return Some(294);
        }
        363 => {
            l.v90 = ((l.v34.wrapping_add((l.v89 as i64))) as i8);
            return Some(if ((l.v88 as i64) <= (l.a1 as i64)) { 364 } else { 368 });
        }
        364 => {
            l.v80 = ((l.v88 as i64) as u64);
            return Some(if ((l.v90 as i64) != 63_i64) { 365 } else { 367 });
        }
        365 => {
            return Some(292);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(370);
        }
        369 => {
            return Some(292);
        }
        370 => {
            return Some(if ((l.v90 as i64) != 63_i64) { 371 } else { 378 });
        }
        371 => {
            l.v3 = 0_i64;
            l.v113 = (0_i64.wrapping_add(1_i64));
            l.v91 = ((l.a1 as i64) as u64);
            l.v92 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v92 != 0_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(388);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = sub_16c973(&[1_i64, (l.v91 as i64)]);
            return Some(376);
        }
        376 => {
            l.v104 = 1_i64;
            l.src = 0_i64;
            l.a1 = (l.v3 as u64);
            return Some(290);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(380);
        }
        379 => {
            return Some(290);
        }
        380 => {
            l.v113 = (l.v34.wrapping_add((l.v89 as i64)));
            l.a1 = ((l.v89 as i64) as u64);
            return Some(if ((l.v89 as i64) == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(349);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v91 = ((l.a1 as i64) as u64);
            l.v92 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v92 == 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(375);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v116 = l.v92;
            l.sizeb = ((l.v91 as i64) as u64);
            let _ = memcpy(&[l.v92, l.v108, (l.v91 as i64)]);
            return Some(if (l.v3 > 1_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(354);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v94 = 1_i64;
            l.v3 = 0_i64;
            return Some(393);
        }
        393 => {
            l.v96 = l.v125;
            l.v97 = ((l.v124 as i64) as u64);
            let _ = (l.v125, (l.v124 as i64));
            let _ = ((l.v96.wrapping_add(1_i64)), l.v123);
            let _ = ((l.v96.wrapping_add(2_i64)), (l.v97 as i64));
            let _ = ((l.v96.wrapping_add(3_i64)), l.v117);
            let _ = ((l.v96.wrapping_add(4_i64)), l.v119);
            let _ = ((l.v96.wrapping_add(5_i64)), l.v118);
            let _ = ((l.v96.wrapping_add(6_i64)), (l.v4 as i64));
            let _ = ((l.v96.wrapping_add(7_i64)), l.v122);
            let _ = ((l.v96.wrapping_add(8_i64)), (l.v4 as i64));
            let _ = ((l.v96.wrapping_add(9_i64)), (l.v110 as i64));
            let _ = ((l.v96.wrapping_add(10_i64)), l.v111);
            let _ = ((l.v96.wrapping_add(11_i64)), (l.v5 as i64));
            let _ = ((l.v96.wrapping_add(12_i64)), l.v106);
            let _ = ((l.v96.wrapping_add(13_i64)), (l.v46 as i64));
            let _ = ((l.v96.wrapping_add(14_i64)), l.v106);
            let _ = ((l.v96.wrapping_add(15_i64)), (l.sizeb as i64));
            let _ = ((l.v96.wrapping_add(16_i64)), l.v116);
            let _ = ((l.v96.wrapping_add(17_i64)), (l.sizeb as i64));
            let _ = ((l.v96.wrapping_add(18_i64)), l.v3);
            let _ = ((l.v96.wrapping_add(19_i64)), l.v94);
            let _ = ((l.v96.wrapping_add(20_i64)), l.v3);
            let _ = ((l.v96.wrapping_add(21_i64)), l.src);
            let _ = ((l.v96.wrapping_add(22_i64)), l.v104);
            let _ = ((l.v96.wrapping_add(23_i64)), l.src);
            return Some(if (((if ((l.v109 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) | (l.v50 as i64)) == 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = free(&[l.ptr]);
            return Some(395);
        }
        395 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x737680 | size=3891B | source=crates/kr-app/src/url.rs:124
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:124 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_737680(mut a1: u64, mut a2: u64, mut a3: i64) {
    let mut l = Locals737680 {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_i64,
        k: 0_u64,
        ptr: 0_i64,
        size: 0_u64,
        sizea: 0_u64,
        sizeb: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0.0_f64,
        v110: 0_u64,
        v111: 0_i64,
        v113: 0_i64,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_i64,
        v135: 0_i8,
        v136: 0_i16,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_i32,
        v19: 0_i32,
        v20: 0_i32,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v38: 0_u64,
        v39: 0_u64,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_i8,
        v46: 0_u64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0.0_f64,
        v5: 0_u64,
        v50: 0_i8,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0.0_f64,
        v55: false,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i32,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_u8,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_i64,
        v84: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i8,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_737680_part0(&mut l, _pc),
            1 => sub_737680_part1(&mut l, _pc),
            2 => sub_737680_part2(&mut l, _pc),
            3 => sub_737680_part3(&mut l, _pc),
            4 => sub_737680_part4(&mut l, _pc),
            5 => sub_737680_part5(&mut l, _pc),
            6 => sub_737680_part6(&mut l, _pc),
            7 => sub_737680_part7(&mut l, _pc),
            8 => sub_737680_part8(&mut l, _pc),
            9 => sub_737680_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x6029f0 | source=crates/kr-app/src/url.rs:169 | blocks=107 | chunks=3
#[allow(dead_code)]
struct Locals6029F0 {
    a1: i64,
    a2: i64,
    result: i64,
    v10: u64,
    v11: i64,
    v13: i64,
    v14: i64,
    v15: u32,
    v16: i64,
    v17: i64,
    v18: u32,
    v19: i64,
    v2: i64,
    v20: u64,
    v21: u32,
    v22: bool,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: u64,
    v27: u32,
    v3: u64,
    v4: f64,
    v5: u64,
    v6: i32,
    v7: u64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x6029f0 | source=crates/kr-app/src/url.rs:169 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6029f0_part0(l: &mut Locals6029F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c44bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = sub_c44bd0(&[l.a1, l.a2]);
            return Some(if ((l.v3 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = ((l.v3 as i64) as u64);
            l.v6 = (l.v2 as i32);
            return Some(if ((l.v6 as i64) == 43_i64) { 4 } else { 11 });
        }
        4 => {
            return Some(if ((l.v5 as i64) != 1_i64) { 5 } else { 9 });
        }
        5 => {
            l.v6 = ((((((l.v6 as i64) >> 8) << 8) | (((l.v2.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(if ((l.v6 as i64) <= -65_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_1726a0(&[l.v2, (l.v5 as i64), 1_i64, (l.v5 as i64), 0_i64, (l.v4 as i64)]);
            return Some(7);
        }
        7 => {
            return Some(20);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l._ret = 0_i64;
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.v6 as i64) != 45_i64) { 12 } else { 14 });
        }
        12 => {
            l.v8 = l.v2;
            l.v7 = ((l.v5 as i64) as u64);
            return Some(21);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if ((l.v5 as i64) == 1_i64) { 15 } else { 17 });
        }
        15 => {
            l._ret = 0_i64;
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v6 = ((((((l.v6 as i64) >> 8) << 8) | (((l.v2.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(if ((l.v6 as i64) <= -65_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_1726a0(&[l.v2, (l.v5 as i64), 1_i64, (l.v5 as i64), 0_i64, (l.v4 as i64)]);
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = (((l.v5 as i64).wrapping_sub(1_i64)) as u64);
            l.v8 = (l.v2.wrapping_add(1_i64));
            return Some(21);
        }
        21 => {
            l.v9 = (l.v2.wrapping_add((l.v5 as i64)));
            l.v10 = (0_i64 as u64);
            return Some(22);
        }
        22 => {
            return Some(if (((l.v8.wrapping_add((l.v10 as i64))).wrapping_sub(48_i64)) <= 9_i64) { 23 } else { 27 });
        }
        23 => {
            l.v11 = (l.v8.wrapping_add(0_i64));
            return Some(if (l.v11 == l.v9) { 24 } else { 26 });
        }
        24 => {
            l.v10 = ((l.v7 as i64) as u64);
            return Some(27);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(22);
        }
        27 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            l._ret = 0_i64;
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v10 as i64) >= (l.v7 as i64)) { 31 } else { 35 });
        }
        31 => {
            return Some(if ((l.v10 as i64) != (l.v7 as i64)) { 32 } else { 34 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = sub_1726a0(&[l.v8, (l.v7 as i64), 0_i64, (l.v10 as i64), 0_i64, (l.v4 as i64)]);
            return Some(34);
        }
        34 => {
            return Some(39);
        }
        35 => {
            return Some(if ((l.v8.wrapping_add((l.v10 as i64))) < -64_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(33);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if ((l.v10 as i64) == 1_i64) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x6029f0 | source=crates/kr-app/src/url.rs:169 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6029f0_part1(l: &mut Locals6029F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.result = 0_i64;
            return Some(if (((l.v6 as i64) == 43_i64) || ((l.v6 as i64) == 45_i64)) { 41 } else { 43 });
        }
        41 => {
            l._ret = l.result;
            return None;
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v10 = (1_i64 as u64);
            return Some(78);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.v6 as i64) == 45_i64) { 46 } else { 74 });
        }
        46 => {
            l.v16 = 1_i64;
            l.result = 0_i64;
            l.v17 = 0_i64;
            return Some(if ((l.v10 as i64) >= 17_i64) { 47 } else { 63 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if true { 49 } else { 62 });
        }
        49 => {
            l.v20 = (l.v17 as u64);
            l.v19 = (10_i64.wrapping_mul(l.v17));
            return Some(if (!(is_mul_ok(&[10_i64, (l.v20 as i64)]) != 0_i64)) { 50 } else { 52 });
        }
        50 => {
            return Some(62);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v21 = (((l.v8.wrapping_add(l.v16)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v21 as i64) > 9_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(62);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v22 = (__OFSUB__(&[l.v19, (l.v21 as i64)]) != 0_i64);
            l.v17 = (l.v19.wrapping_sub((l.v21 as i64)));
            return Some(if ((l.v22 as i64) != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(62);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            l._ret = 1_i64;
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(48);
        }
        62 => {
            return Some(73);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if true { 65 } else { 72 });
        }
        65 => {
            l.v18 = (((l.v8.wrapping_add(l.v16)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v18 as i64) > 9_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(72);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v17 = ((10_i64.wrapping_mul(l.v17)).wrapping_sub((l.v18 as i64)));
            return Some(if ((l.v10 as i64) == 0_i64) { 69 } else { 71 });
        }
        69 => {
            l._ret = 1_i64;
            return None;
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(64);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(105);
        }
        74 => {
            return Some(if ((l.v6 as i64) == 43_i64) { 75 } else { 76 });
        }
        75 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v10 = (l.v10 as i64).wrapping_sub(1_i64) as u64;
            return Some(76);
        }
        76 => {
            return Some(if ((l.v10 as i64) < 16_i64) { 77 } else { 89 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.result = 0_i64;
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            return Some(79);
        }
        79 => {
            return Some(if true { 80 } else { 87 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x6029f0 | source=crates/kr-app/src/url.rs:169 | blocks=80..107
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6029f0_part2(l: &mut Locals6029F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v15 = (((l.v8.wrapping_add(l.v13)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v15 as i64) > 9_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(87);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v14 = ((l.v15 as i64).wrapping_add((10_i64.wrapping_mul(l.v14))));
            return Some(if ((l.v10 as i64) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            l._ret = 1_i64;
            return None;
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(79);
        }
        87 => {
            l._ret = l.result;
            return None;
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.result = 0_i64;
            l.v23 = 0_i64;
            l.v24 = (0_i64 as u64);
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 104 });
        }
        91 => {
            l.v26 = ((l.v24 as i64) as u64);
            l.v25 = (10_i64.wrapping_mul((l.v24 as i64)));
            return Some(if (!(is_mul_ok(&[10_i64, (l.v26 as i64)]) != 0_i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(104);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v27 = (((l.v8.wrapping_add(l.v23)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v27 as i64) > 9_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(104);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v22 = ((if ((l.v27 as i64)).overflowing_add(l.v25).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v24 = (((l.v27 as i64).wrapping_add(l.v25)) as u64);
            return Some(if ((l.v22 as i64) != 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(104);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            l._ret = 1_i64;
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(90);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l._ret = l.result;
            return None;
        }
        106 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6029f0 | size=514B | source=crates/kr-app/src/url.rs:169
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:169 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6029f0(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = Locals6029F0 {
        a1,
        a2,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u32,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u32,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_u32,
        v22: false,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_u32,
        v3: 0_u64,
        v4: 0.0_f64,
        v5: 0_u64,
        v6: 0_i32,
        v7: 0_u64,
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
            0 => sub_6029f0_part0(&mut l, _pc),
            1 => sub_6029f0_part1(&mut l, _pc),
            2 => sub_6029f0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x75f7e0 | size=420B | source=crates/kr-app/src/url.rs:296
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:296 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_75f7e0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i32 = 0_i32;
    let mut v12: i32 = 0_i32;
    let mut v13: i32 = 0_i32;
    let mut v14: i32 = 0_i32;
    let mut v15: i64 = 0_i64;
    let mut v17: i32 = 0_i32;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: f64 = 0.0_f64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f7e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a1;
                let _ = sub_351dc0(&[v19, a1, a2, 0_i64, 3_i64]);
                let _ = sub_5f7e90(&[(v17 as i64), v19]);
                _pc = if ((v17 as i64) != 1_i64) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v5 = ((v18.wrapping_add(3_i64)) as u64);
                _pc = if (v18 != -3_i64) { 4 } else { 14 };
            }
            4 => {
                _pc = if ((v5 as i64) >= a2) { 5 } else { 9 };
            }
            5 => {
                _pc = if ((v5 as i64) != a2) { 6 } else { 8 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_1726a0(&[v3, a2, (v5 as i64), a2, 0_i64, (v4 as i64)]);
                _pc = 8;
            }
            8 => {
                _pc = 13;
            }
            9 => {
                _pc = if ((v3.wrapping_add((v5 as i64))) <= -65_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 7;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v6 = (v3.wrapping_add((v5 as i64)));
                v7 = (a2.wrapping_add(v3));
                v8 = 0_i64;
                _pc = 15;
            }
            15 => {
                v9 = v6;
                v10 = v8;
                _pc = if (v6 == v7) { 16 } else { 18 };
            }
            16 => {
                _pc = 40;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v11 = (v6 as i32);
                _pc = if (((v11 as i64) & 128_i64) != 0_i64) { 19 } else { 35 };
            }
            19 => {
                v12 = (((v11 as i64) & 31_i64) as i32);
                v13 = (((v6.wrapping_add(1_i64)) & 63_i64) as i32);
                _pc = if ((v11 as i64) <= 223_i64) { 20 } else { 24 };
            }
            20 => {
                v6 = (v6 as i64).wrapping_add(2_i64);
                v11 = (((v13 as i64) | ((v12 as i64).wrapping_shl((6_i64 as u32)))) as i32);
                _pc = if ((v11 as i64) == 35_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 40;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 34;
            }
            24 => {
                v14 = ((((v13 as i64).wrapping_shl((6_i64 as u32))) | ((v6.wrapping_add(2_i64)) & 63_i64)) as i32);
                _pc = if ((v11 as i64) < 240_i64) { 25 } else { 29 };
            }
            25 => {
                v6 = (v6 as i64).wrapping_add(3_i64);
                v11 = ((((v12 as i64).wrapping_shl((12_i64 as u32))) | (v14 as i64)) as i32);
                _pc = if ((v11 as i64) == 35_i64) { 26 } else { 28 };
            }
            26 => {
                _pc = 40;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 33;
            }
            29 => {
                v6 = (v6 as i64).wrapping_add(4_i64);
                v11 = (((((v11 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((v14 as i64).wrapping_shl((6_i64 as u32))) | ((v9.wrapping_add(3_i64)) & 63_i64))) as i32);
                _pc = if ((v11 as i64) == 35_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 40;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 39;
            }
            35 => {
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                _pc = if ((v11 as i64) == 35_i64) { 36 } else { 38 };
            }
            36 => {
                _pc = 40;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                v8 = (v6.wrapping_add((v10.wrapping_sub(v9))));
                _pc = if (((v11 as i64) & 4294967279_i64) != 47_i64) { 15 } else { 40 };
            }
            40 => {
                v15 = (v10.wrapping_add((v5 as i64)));
                _pc = if (v9 == v7) { 41 } else { 42 };
            }
            41 => {
                v15 = a2;
                _pc = 42;
            }
            42 => {
                _pc = if (v15 != 0_i64) { 43 } else { 53 };
            }
            43 => {
                _pc = if (v15 < a2) { 44 } else { 49 };
            }
            44 => {
                _pc = if ((v15.wrapping_add(v3)) > -65_i64) { 45 } else { 47 };
            }
            45 => {
                return v3;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                let _ = sub_1726a0(&[v3, a2, 0_i64, v15, 0_i64, (v4 as i64)]);
                _pc = 49;
            }
            49 => {
                _pc = if (v15 != a2) { 50 } else { 52 };
            }
            50 => {
                _pc = 48;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                return v3;
            }
            54 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x75f530 | source=crates/kr-app/src/url.rs:312 | blocks=73 | chunks=2
#[allow(dead_code)]
struct Locals75F530 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: f64,
    v18: i64,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: u64,
    v24: i32,
    v25: i64,
    v26: i32,
    v27: i32,
    v28: i32,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v5: i64,
    v8: i64,
    v9: u64,
}

// split-helper 1/2 | addr=0x75f530 | source=crates/kr-app/src/url.rs:312 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_75f530_part0(l: &mut Locals75F530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = l.a3;
            let _ = ((l.v35.wrapping_add(0_i64)), l.a2);
            let _ = ((l.v35.wrapping_add(1_i64)), l.a3);
            l.v8 = sub_75f7e0(&[l.a4, l.a5]);
            return Some(if (l.v8 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v12 = ((l.v9 as i64) as u64);
            let _ = ((l.v36.wrapping_add(0_i64)), l.v8);
            let _ = ((l.v36.wrapping_add(1_i64)), (l.v9 as i64));
            return Some(if (l.v5 == 0_i64) { 4 } else { 7 });
        }
        4 => {
            l.v13 = l.v8;
            l.v14 = (0_i64.wrapping_add(1_i64));
            return Some(5);
        }
        5 => {
            l.v32 = l.v5;
            l.ptr = l.v14;
            l.v34 = l.v5;
            return Some(16);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((l.a2 != 47_i64) || ((l.v5 != 1_i64) && (l.a2 == 12079_i64))) { 8 } else { 15 });
        }
        8 => {
            return Some(if (l.v5 < 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_16c9a0(&[l.v10, l.v11, (l.v9 as i64)]);
            return Some(10);
        }
        10 => {
            l.v13 = l.v8;
            l.v29 = sub_308640(&[l.v5, 1_i64]);
            return Some(if (l.v29 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            let _ = sub_16c973(&[1_i64, l.v5]);
            let _ = sub_75f7e0(&[l.v30, l.v31]);
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v14 = l.v29;
            let _ = memcpy(&[l.v29, l.a2, l.v5]);
            return Some(5);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v13 = l.v8;
            let _ = ((l.v37.wrapping_add(0_i64)), l.v36);
            let _ = ((l.v37.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v37.wrapping_add(2_i64)), l.v35);
            let _ = ((l.v37.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.v32, 0_i64, l.v37]);
            l.v14 = l.ptr;
            l.v5 = l.v34;
            return Some(16);
        }
        16 => {
            l.v15 = sub_75f7e0(&[l.v14, l.v5]);
            return Some(if ((l.v16 != (l.v12 as i64)) || ((l.v15 == 0_i64) || (bcmp(&[l.v15, l.v13, (l.v12 as i64)]) != 0_i64))) { 17 } else { 19 });
        }
        17 => {
            return Some(61);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 20 } else { 30 });
        }
        20 => {
            return Some(if (l.v5 <= (l.v12 as i64)) { 21 } else { 25 });
        }
        21 => {
            return Some(if (l.v5 != (l.v12 as i64)) { 22 } else { 24 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_1726a0(&[l.v14, l.v5, (l.v12 as i64), l.v5, 0_i64, (l.v17 as i64)]);
            return Some(24);
        }
        24 => {
            return Some(29);
        }
        25 => {
            return Some(if ((l.v14.wrapping_add((l.v12 as i64))) <= -65_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(23);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v19 = ((l.v5.wrapping_sub((l.v12 as i64))) as u64);
            l.v20 = (l.v14.wrapping_add((l.v12 as i64)));
            l.v21 = 0_i64;
            l.v22 = l.v20;
            return Some(31);
        }
        31 => {
            return Some(if (l.v22 != (l.v14.wrapping_add(l.v5))) { 32 } else { 57 });
        }
        32 => {
            l.v23 = (l.v21 as u64);
            l.v24 = (l.v22 as i32);
            return Some(if (((l.v24 as i64) & 128_i64) != 0_i64) { 33 } else { 49 });
        }
        33 => {
            l.v26 = (((l.v24 as i64) & 31_i64) as i32);
            l.v27 = (((l.v22.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v24 as i64) <= 223_i64) { 34 } else { 38 });
        }
        34 => {
            l.v25 = (l.v22.wrapping_add(2_i64));
            l.v24 = (((l.v27 as i64) | ((l.v26 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(if ((l.v24 as i64) == 35_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(58);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(48);
        }
        38 => {
            l.v28 = ((((l.v27 as i64).wrapping_shl((6_i64 as u32))) | ((l.v22.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v24 as i64) < 240_i64) { 39 } else { 43 });
        }
        39 => {
            l.v25 = (l.v22.wrapping_add(3_i64));
            l.v24 = ((((l.v26 as i64).wrapping_shl((12_i64 as u32))) | (l.v28 as i64)) as i32);
            return Some(if ((l.v24 as i64) == 35_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x75f530 | source=crates/kr-app/src/url.rs:312 | blocks=40..73
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_75f530_part1(l: &mut Locals75F530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(58);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(47);
        }
        43 => {
            l.v25 = (l.v22.wrapping_add(4_i64));
            l.v24 = (((((l.v24 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v28 as i64).wrapping_shl((6_i64 as u32))) | ((l.v22.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(if ((l.v24 as i64) == 35_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(58);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(53);
        }
        49 => {
            l.v25 = (l.v22.wrapping_add(1_i64));
            return Some(if ((l.v24 as i64) == 35_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(58);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v21 = (l.v25.wrapping_add(((l.v23 as i64).wrapping_sub(l.v22))));
            l.v22 = l.v25;
            return Some(if ((l.v24 as i64) == 63_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(58);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(31);
        }
        57 => {
            l.v23 = ((l.v19 as i64) as u64);
            return Some(58);
        }
        58 => {
            return Some(if ((l.v23 as i64) != 1_i64) { 59 } else { 66 });
        }
        59 => {
            return Some(if ((l.v23 as i64) != 0_i64) { 60 } else { 63 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v18 = l.v32;
            return Some(70);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v18 = l.v32;
            return Some(64);
        }
        64 => {
            let _ = (l.a1, l.v18);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v14);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v5);
            return None;
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v18 = l.v32;
            return Some(if (l.v20 == 47_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(64);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = (l.a1, -1_i64);
            return Some(if (l.v18 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v14]);
            return Some(72);
        }
        72 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x75f530 | size=678B | source=crates/kr-app/src/url.rs:312
// attributed_module=kr_app::url | attr_crate=kr-app | attr_source=crates/kr-app/src/url.rs:312 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_75f530(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = Locals75F530 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0.0_f64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_i32,
        v25: 0_i64,
        v26: 0_i32,
        v27: 0_i32,
        v28: 0_i32,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v5: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_75f530_part0(&mut l, _pc),
            1 => sub_75f530_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x601920 | size=481B | source=crates/kr-app/src/url.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_601920(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_601b10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a3 != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if (a2 == 63_i64) { 2 } else { 3 };
            }
            2 => {
                a3 = (a3 as i64).wrapping_sub(1_i64) as i64;
                a2 = (a2 as i64).wrapping_add(1_i64) as i64;
                _pc = 3;
            }
            3 => {
                _pc = 5;
            }
            4 => {
                a3 = 0_i64;
                _pc = 5;
            }
            5 => {
                let _ = (v18, 0_i64);
                let _ = ((v18.wrapping_add(8_i64)), a3);
                let _ = ((v18.wrapping_add(16_i64)), a2);
                let _ = ((v18.wrapping_add(24_i64)), a3);
                let _ = ((v18.wrapping_add(32_i64)), 0_i64);
                let _ = ((v18.wrapping_add(40_i64)), a3);
                let _ = ((v18.wrapping_add(48_i64)), 163208757286_i64);
                let _ = ((v18.wrapping_add(56_i64)), 1_i64);
                let _ = ((v18.wrapping_add(64_i64)), 1_i64);
                let _ = sub_601b10(&[v19, v18]);
                _pc = if ((v19.wrapping_add(0_i64)) == -1_i64) { 6 } else { 9 };
            }
            6 => {
                v5 = 8_i64;
                v8 = 0_i64;
                result = 0_i64;
                _pc = 7;
            }
            7 => {
                let _ = (a1, result);
                let _ = ((a1.wrapping_add(1_i64)), v5);
                let _ = ((a1.wrapping_add(2_i64)), v8);
                return result;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v4 = malloc(&[192_i64]);
                _pc = if (v4 != 0_i64) { 10 } else { 21 };
            }
            10 => {
                v5 = v4;
                v6 = (v19 as i128);
                v7 = ((v19.wrapping_add(2_i64)) as i128);
                let _ = ((v4.wrapping_add(2_i64)), (v19.wrapping_add(4_i64)));
                let _ = ((v4.wrapping_add(1_i64)), (v7 as i64));
                let _ = (v4, (v6 as i64));
                v15 = 4_i64;
                v16 = v4;
                v17 = 1_i64;
                let _ = qmemcpy(&[v21, v18, 72_i64]);
                v8 = 1_i64;
                i = 0_i64;
                _pc = 11;
            }
            11 => {
                _pc = if true { 12 } else { 19 };
            }
            12 => {
                let _ = sub_601b10(&[v20, v21]);
                _pc = if ((v20.wrapping_add(0_i64)) == -1_i64) { 14 } else { 16 };
            }
            13 => {
                i = (i as i64).wrapping_add(48_i64);
                _pc = 11;
            }
            14 => {
                _pc = 19;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (v8 == v15) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_18ae00(&[v15, v8, 1_i64, 8_i64, 48_i64]);
                v5 = v16;
                _pc = 18;
            }
            18 => {
                v10 = (v20 as i128);
                v11 = ((v20.wrapping_add(2_i64)) as i128);
                let _ = ((i.wrapping_add((v5.wrapping_add(80_i64)))), (v20.wrapping_add(4_i64)));
                let _ = ((i.wrapping_add((v5.wrapping_add(64_i64)))), (v11 as i64));
                let _ = ((i.wrapping_add((v5.wrapping_add(48_i64)))), (v10 as i64));
                v17 = 0_i64;
                _pc = 11;
            }
            19 => {
                result = v15;
                _pc = 7;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = sub_16c973(&[8_i64, 192_i64]);
                return sub_601b10(&[v13, v14]);
            }
            22 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x602340 | size=96B | source=crates/kr-app/src/url.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_602340(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v1 = (a1.wrapping_add(145_i64));
    if (v1 == (a1.wrapping_add(143_i64))) {
        v4 = a1;
        let _ = sub_18c310(&[(a1.wrapping_add(143_i64))]);
        a1 = v4;
    }
    result = (a1.wrapping_add(144_i64));
    v3 = (v1.wrapping_shl((6_i64 as u32)));
    let _ = ((result.wrapping_add(v3)), -9223372036854775808_i64);
    let _ = ((result.wrapping_add((v3.wrapping_add(8_i64)))), 0_i64);
    let _ = ((a1.wrapping_add(145_i64)), (v1.wrapping_add(1_i64)));
    return result;
    0_i64
}

// split-locals | addr=0x6023a0 | source=crates/kr-app/src/url.rs:? | blocks=78 | chunks=2
#[allow(dead_code)]
struct Locals6023A0 {
    a1: i64,
    a2: i64,
    n: u64,
    ptr: i64,
    size: u64,
    src: i64,
    v10: i8,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: i32,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i8,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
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
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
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
    v70: i128,
    v71: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0x6023a0 | source=crates/kr-app/src/url.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6023a0_part0(l: &mut Locals6023A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_601920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6029f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_603a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_603d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_603f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_603a20(&[l.v40, (l.a2.wrapping_add(19_i64)), (l.a2.wrapping_add(20_i64)), 35_i64, 0_i64, 3_i64]);
            l.v4 = l.ptr;
            let _ = sub_603a20(&[l.v61, l.ptr, (l.size as i64), 43_i64, 0_i64, 3_i64]);
            return Some(if (l.v40 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = free(&[l.v4]);
            return Some(2);
        }
        2 => {
            l.v59 = l.v62;
            let _ = sub_601920(&[l.v64, l.v62, l.v63]);
            let _ = sub_603a20(&[l.v40, (l.a2.wrapping_add(22_i64)), (l.a2.wrapping_add(23_i64)), 35_i64, 0_i64, 1_i64]);
            l.v5 = l.ptr;
            let _ = sub_601920(&[(l.v70 as i64), l.ptr, (l.size as i64)]);
            return Some(if (l.v40 != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = free(&[l.v5]);
            return Some(4);
        }
        4 => {
            l.v53 = l.v64;
            l.v6 = l.v65;
            l.v7 = l.v66;
            let _ = sub_603d50(&[l.v40, l.v65, l.v66, 0_i64, 2_i64]);
            l.v8 = l.v40;
            l.v55 = l.v7;
            return Some(if (l.v40 == -1_i64) { 5 } else { 6 });
        }
        5 => {
            l.v13 = 0_i64;
            return Some(11);
        }
        6 => {
            l.v9 = l.ptr;
            l.v10 = (sub_6029f0(&[l.ptr, (l.size as i64)]) as i8);
            l.v12 = l.v11;
            return Some(if (l.v8 != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[l.v9]);
            return Some(8);
        }
        8 => {
            l.v13 = 0_i64;
            return Some(if (((l.v10 as i64) & 1_i64) != 0_i64) { 9 } else { 10 });
        }
        9 => {
            l.v13 = l.v12;
            return Some(10);
        }
        10 => {
            l.v7 = l.v55;
            return Some(11);
        }
        11 => {
            let _ = sub_603f40(&[l.v40, l.v6, l.v7, 0_i64, 4_i64]);
            l.v14 = l.v40;
            l.src = l.ptr;
            l.v15 = ((l.size as i64) as u64);
            let _ = sub_603f40(&[l.v40, l.v6, l.v7, 0_i64, 4_i64]);
            l.v58 = l.v40;
            l.v54 = l.ptr;
            l.n = ((l.size as i64) as u64);
            l.v48 = l.v14;
            return Some(if (l.v14 == -1_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(23);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(34);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v16 = malloc(&[(l.v15 as i64)]);
            return Some(if (l.v16 == 0_i64) { 18 } else { 21 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = sub_16c973(&[1_i64, (l.v15 as i64)]);
            return Some(31);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v45 = l.v16;
            let _ = memcpy(&[l.v16, l.src, (l.v15 as i64)]);
            l.v14 = (l.v15 as i64);
            return Some(if ((l.v15 as i64) == -1_i64) { 22 } else { 35 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if (l.v58 == -1_i64) { 24 } else { 26 });
        }
        24 => {
            l.v14 = -1_i64;
            return Some(36);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v14 = (l.n as i64);
            return Some(if ((l.n as i64) != 0_i64) { 27 } else { 33 });
        }
        27 => {
            l.v17 = malloc(&[(l.n as i64)]);
            return Some(if (l.v17 != 0_i64) { 28 } else { 30 });
        }
        28 => {
            l.v45 = l.v17;
            let _ = memcpy(&[l.v17, l.v54, l.v14]);
            return Some(36);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = sub_16c973(&[1_i64, l.v14]);
            let _ = sub_6029f0(&[l.v38, l.v39]);
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v45 = 1_i64;
            l.v14 = 0_i64;
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v60 = l.v14;
            let _ = sub_603f40(&[l.v67, l.v6, l.v7, 0_i64, 8_i64]);
            l.v52 = (l.v67.wrapping_add(0_i64));
            let _ = sub_603f40(&[l.v68, l.v6, l.v7, 0_i64, 8_i64]);
            l.v51 = (l.v68.wrapping_add(0_i64));
            let _ = sub_603f40(&[l.v69, l.v6, l.v7, 0_i64, 3_i64]);
            l.v50 = (l.v69.wrapping_add(0_i64));
            return Some(if (l.v7 != 0_i64) { 37 } else { 66 });
        }
        37 => {
            l.v14 = (48_i64.wrapping_mul(l.v7));
            l.v20 = (48_i64.wrapping_mul(l.v7));
            l.v21 = l.v6;
            return Some(38);
        }
        38 => {
            return Some(if true { 39 } else { 48 });
        }
        39 => {
            return Some(if ((l.v21.wrapping_add(2_i64)) == 4_i64) { 40 } else { 44 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x6023a0 | source=crates/kr-app/src/url.rs:? | blocks=40..78
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6023a0_part1(l: &mut Locals6023A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_6029f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_603d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v22 = (l.v21.wrapping_add(1_i64));
            return Some(if (l.v22 == 1701667175_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(48);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v21 = (l.v21 as i64).wrapping_add(48_i64);
            l.v20 = (l.v20 as i64).wrapping_sub(48_i64);
            return Some(if (l.v20 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            l.v44 = -1_i64;
            return Some(57);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(38);
        }
        48 => {
            l.v23 = (l.v21.wrapping_add(5_i64));
            return Some(if (l.v23 < 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_16c9a0(&[l.v23, l.v19, l.v22]);
            return Some(50);
        }
        50 => {
            return Some(if (l.v23 != 0_i64) { 51 } else { 55 });
        }
        51 => {
            l.v46 = ((l.v15 as i64) as u64);
            l.v43 = (l.v21.wrapping_add(4_i64));
            l.v15 = (l.v23 as u64);
            l.v37 = malloc(&[l.v23]);
            return Some(if (l.v37 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(19);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v49 = l.v37;
            l.v44 = (l.v15 as i64);
            l.v21 = memcpy(&[l.v37, l.v43, (l.v15 as i64)]);
            l.v15 = ((l.v46 as i64) as u64);
            return Some(56);
        }
        55 => {
            l.v21 = (((((l.v21 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v49 = 1_i64;
            l.v44 = 0_i64;
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v47 = l.v13;
            return Some(if (((l.v15 as i64) == 0_i64) || (l.v48 == -1_i64)) { 58 } else { 65 });
        }
        58 => {
            l.v21 = 0_i64;
            return Some(59);
        }
        59 => {
            return Some(if (((l.v21.wrapping_add((l.v6.wrapping_add(16_i64)))) != 4_i64) || ((l.v21.wrapping_add((l.v6.wrapping_add(8_i64)))) != 1701667175_i64)) { 60 } else { 64 });
        }
        60 => {
            l.v21 = (l.v21 as i64).wrapping_add(48_i64);
            return Some(if (l.v14 == l.v21) { 61 } else { 63 });
        }
        61 => {
            l.v43 = (((((l.v43 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(68);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(59);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v21 = (((((l.v21 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v43 = (((((l.v43 as i64) >> 32) << 32) | ((l.v21 as u32) as i64)));
            return Some(67);
        }
        66 => {
            l.v47 = l.v13;
            l.v18 = ((((((l.v18 as i64) >> 8) << 8) | (((if ((l.v48 != -1_i64) && ((l.v15 as i64) != 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v43 = (((((l.v43 as i64) >> 32) << 32) | (((l.v18 as i64) as u32) as i64)));
            l.v44 = -1_i64;
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = sub_603d50(&[l.v40, l.v6, l.v7, 0_i64, 3_i64]);
            l.v24 = l.v40;
            return Some(if (l.v40 == -1_i64) { 69 } else { 70 });
        }
        69 => {
            l.v29 = 0_i64;
            l.v30 = l.v53;
            l.v31 = l.v47;
            l.v32 = l.v52;
            l.v33 = l.v51;
            l.v34 = l.v50;
            return Some(75);
        }
        70 => {
            l.v46 = ((l.v15 as i64) as u64);
            l.v25 = l.ptr;
            l.v26 = (sub_6029f0(&[l.ptr, (l.size as i64)]) as i8);
            l.v28 = l.v27;
            return Some(if (l.v24 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v25]);
            return Some(72);
        }
        72 => {
            l.v29 = 0_i64;
            return Some(if (((l.v26 as i64) & 1_i64) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            l.v29 = l.v28;
            return Some(74);
        }
        74 => {
            l.v30 = l.v53;
            l.v7 = l.v55;
            l.v31 = l.v47;
            l.v15 = ((l.v46 as i64) as u64);
            l.v32 = l.v52;
            l.v33 = l.v51;
            l.v34 = l.v50;
            return Some(75);
        }
        75 => {
            let _ = (l.a1, l.v30);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v6);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v7);
            let _ = ((l.a1.wrapping_add(40_i64)), l.v71);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v70 as i64));
            let _ = ((l.a1.wrapping_add(48_i64)), l.v48);
            let _ = ((l.a1.wrapping_add(56_i64)), l.src);
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(72_i64)), l.v58);
            let _ = ((l.a1.wrapping_add(80_i64)), l.v54);
            let _ = ((l.a1.wrapping_add(88_i64)), (l.n as i64));
            l.v35 = l.v60;
            let _ = ((l.a1.wrapping_add(96_i64)), l.v60);
            let _ = ((l.a1.wrapping_add(104_i64)), l.v45);
            let _ = ((l.a1.wrapping_add(112_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(120_i64)), l.v32);
            let _ = ((l.a1.wrapping_add(128_i64)), (l.v67.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(144_i64)), l.v33);
            let _ = ((l.a1.wrapping_add(152_i64)), (l.v68.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(168_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(176_i64)), (l.v69.wrapping_add(1_i64)));
            l.v36 = l.v44;
            let _ = ((l.a1.wrapping_add(192_i64)), l.v44);
            let _ = ((l.a1.wrapping_add(200_i64)), l.v49);
            let _ = ((l.a1.wrapping_add(208_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(216_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(240_i64)), l.v31);
            let _ = ((l.a1.wrapping_add(248_i64)), l.v29);
            let _ = ((l.a1.wrapping_add(256_i64)), l.v43);
            return Some(if (l.v61 != 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[l.v59]);
            return Some(77);
        }
        77 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6023a0 | size=1601B | source=crates/kr-app/src/url.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6023a0(mut a1: i64, mut a2: i64) {
    let mut l = Locals6023A0 {
        a1,
        a2,
        n: 0_u64,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i32,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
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
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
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
        v70: 0_i128,
        v71: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6023a0_part0(&mut l, _pc),
            1 => sub_6023a0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
