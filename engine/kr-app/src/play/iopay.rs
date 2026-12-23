// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/iopay.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x66aeb0 | source=crates/kr-app/src/play/iopay.rs:124 | blocks=84 | chunks=3
#[allow(dead_code)]
struct Locals66AEB0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: u64,
    a6: i64,
    size: u64,
    src: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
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
    v32: i64,
    v33: i64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i64,
    v47: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x66aeb0 | source=crates/kr-app/src/play/iopay.rs:124 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_66aeb0_part0(l: &mut Locals66AEB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66b520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v47 = l.a1;
            let _ = ((l.v37 as i64), 0_i64);
            l.v38 = 0_i64;
            l.v12 = malloc(&[13_i64]);
            return Some(if (l.v12 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(82);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.src = l.a4;
            let _ = qmemcpy(&[l.v12, ("transactionId".as_ptr() as i64), 13_i64]);
            l.v43 = 13_i64;
            let _ = ((l.v44 as i64), l.v12);
            let _ = (((l.v44 as i64).wrapping_add(1_i64)), 13_i64);
            return Some(if ((l.a3 as i64) != 0_i64) { 4 } else { 8 });
        }
        4 => {
            l.v13 = malloc(&[(l.a3 as i64)]);
            return Some(if (l.v13 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(55);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v14 = l.v13;
            let _ = memcpy(&[l.v13, l.a2, (l.a3 as i64)]);
            return Some(9);
        }
        8 => {
            l.v14 = 1_i64;
            return Some(9);
        }
        9 => {
            l.v15 = l.a2;
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((l.v39.wrapping_add(2_i64)), l.v14);
            let _ = ((l.v39.wrapping_add(3_i64)), (l.a3 as i64));
            let _ = sub_5944d0(&[l.v40, (l.v37 as i64), l.v43, l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(11);
        }
        11 => {
            l.v44 = ((l.v37 as i64) as i128);
            l.v45 = l.v38;
            l.v43 = (((((l.v43 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            return Some(if (l.a6 != 0_i64) { 12 } else { 19 });
        }
        12 => {
            l.a2 = (l.size as i64);
            return Some(if ((l.size as i64) != 0_i64) { 13 } else { 18 });
        }
        13 => {
            l.v16 = malloc(&[(l.size as i64)]);
            return Some(if (l.v16 == 0_i64) { 14 } else { 17 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_16c973(&[1_i64, l.a2]);
            l._ret = sub_66b520(&[l.v35, l.v36]);
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v17 = l.v16;
            let _ = memcpy(&[l.v16, l.a6, (l.size as i64)]);
            l.v18 = sub_1778620(&[0_i64, 9_i64]);
            let _ = sub_5946b0(&[l.v18]);
            let _ = (l.v18, 3_i64);
            let _ = ((l.v18.wrapping_add(8_i64)), (l.size as i64));
            let _ = ((l.v18.wrapping_add(16_i64)), l.v17);
            let _ = ((l.v18.wrapping_add(24_i64)), (l.size as i64));
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v41 as i64), 0_i64);
            l.v42 = 0_i64;
            l.v19 = malloc(&[9_i64]);
            return Some(if (l.v19 != 0_i64) { 20 } else { 81 });
        }
        20 => {
            let _ = (l.v19, 5290715187226175587_i64);
            let _ = ((l.v19.wrapping_add(8_i64)), 100_i64);
            let _ = ((l.v37 as i64), 9_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v19);
            l.v38 = 9_i64;
            l.v20 = malloc(&[6_i64]);
            return Some(if (l.v20 == 0_i64) { 21 } else { 24 });
        }
        21 => {
            return Some(22);
        }
        22 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(55);
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = ((l.v20.wrapping_add(2_i64)), 25968_i64);
            let _ = (l.v20, 1769108595_i64);
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), 6_i64);
            let _ = ((l.v39.wrapping_add(2_i64)), l.v20);
            let _ = ((l.v39.wrapping_add(3_i64)), 6_i64);
            let _ = sub_5944d0(&[l.v40, (l.v41 as i64), (l.v37 as i64), l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(26);
        }
        26 => {
            l.v21 = malloc(&[9_i64]);
            return Some(if (l.v21 != 0_i64) { 27 } else { 80 });
        }
        27 => {
            let _ = (l.v21, 5292964817914524272_i64);
            let _ = ((l.v21.wrapping_add(8_i64)), 100_i64);
            let _ = ((l.v37 as i64), 9_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v21);
            l.v38 = 9_i64;
            return Some(if ((l.a5 as i64) != 0_i64) { 28 } else { 33 });
        }
        28 => {
            l.v22 = malloc(&[(l.a5 as i64)]);
            return Some(if (l.v22 == 0_i64) { 29 } else { 32 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = sub_16c973(&[1_i64, (l.a5 as i64)]);
            return Some(15);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v23 = l.v22;
            let _ = memcpy(&[l.v22, l.src, (l.a5 as i64)]);
            return Some(34);
        }
        33 => {
            l.v23 = 1_i64;
            return Some(34);
        }
        34 => {
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.a5 as i64));
            let _ = ((l.v39.wrapping_add(2_i64)), l.v23);
            let _ = ((l.v39.wrapping_add(3_i64)), (l.a5 as i64));
            let _ = sub_5944d0(&[l.v40, (l.v41 as i64), (l.v37 as i64), l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(36);
        }
        36 => {
            l.v24 = malloc(&[10_i64]);
            return Some(if (l.v24 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(56);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = qmemcpy(&[l.v24, ("purchaseId".as_ptr() as i64), 10_i64]);
            let _ = ((l.v37 as i64), 10_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v24);
            l.v38 = 10_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 40 } else { 44 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x66aeb0 | source=crates/kr-app/src/play/iopay.rs:124 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_66aeb0_part1(l: &mut Locals66AEB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6123e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v25 = malloc(&[(l.a3 as i64)]);
            return Some(if (l.v25 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(55);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v26 = l.v25;
            let _ = memcpy(&[l.v25, l.v15, (l.a3 as i64)]);
            return Some(45);
        }
        44 => {
            l.v26 = 1_i64;
            return Some(45);
        }
        45 => {
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((l.v39.wrapping_add(2_i64)), l.v26);
            let _ = ((l.v39.wrapping_add(3_i64)), (l.a3 as i64));
            let _ = sub_5944d0(&[l.v40, (l.v41 as i64), (l.v37 as i64), l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(47);
        }
        47 => {
            l.v27 = malloc(&[13_i64]);
            return Some(if (l.v27 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(82);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = qmemcpy(&[l.v27, ("transactionId".as_ptr() as i64), 13_i64]);
            let _ = ((l.v37 as i64), 13_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v27);
            l.v38 = 13_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 51 } else { 59 });
        }
        51 => {
            l.v28 = malloc(&[(l.a3 as i64)]);
            return Some(if (l.v28 != 0_i64) { 52 } else { 54 });
        }
        52 => {
            l.v29 = l.v28;
            let _ = memcpy(&[l.v28, l.v15, (l.a3 as i64)]);
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = sub_16c973(&[1_i64, (l.a3 as i64)]);
            return Some(56);
        }
        56 => {
            let _ = sub_16c973(&[1_i64, 10_i64]);
            return Some(57);
        }
        57 => {
            let _ = sub_16c973(&[1_i64, 18_i64]);
            return Some(74);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v29 = 1_i64;
            return Some(60);
        }
        60 => {
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((l.v39.wrapping_add(2_i64)), l.v29);
            let _ = ((l.v39.wrapping_add(3_i64)), (l.a3 as i64));
            let _ = sub_5944d0(&[l.v40, (l.v41 as i64), (l.v37 as i64), l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(62);
        }
        62 => {
            l.v30 = malloc(&[18_i64]);
            return Some(if (l.v30 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(57);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = qmemcpy(&[l.v30, ("transactionReceipt".as_ptr() as i64), 18_i64]);
            let _ = ((l.v37 as i64), 18_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v30);
            l.v38 = 18_i64;
            let _ = sub_6123e0(&[l.v39, l.v43]);
            return Some(if ((((l.v39.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = ((l.v40.wrapping_add(0_i64)), (l.v39.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, l.v40, 0_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            let _ = qmemcpy(&[l.v40, l.v39, 0_i64]);
            let _ = sub_5944d0(&[l.v39, (l.v41 as i64), (l.v37 as i64), l.v40]);
            return Some(if ((((l.v39.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_5946b0(&[l.v39]);
            return Some(69);
        }
        69 => {
            l.v31 = malloc(&[6_i64]);
            return Some(if (l.v31 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(22);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = ((l.v31.wrapping_add(2_i64)), 25673_i64);
            let _ = (l.v31, 1701667175_i64);
            let _ = ((l.v37 as i64), 6_i64);
            let _ = (((l.v37 as i64).wrapping_add(1_i64)), l.v31);
            l.v38 = 6_i64;
            l.v32 = malloc(&[7_i64]);
            return Some(if (l.v32 == 0_i64) { 73 } else { 76 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(30);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = ((l.v32.wrapping_add(3_i64)), 827283270_i64);
            let _ = (l.v32, 1178947655_i64);
            let _ = ((((l.v39.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), 7_i64);
            let _ = ((l.v39.wrapping_add(2_i64)), l.v32);
            let _ = ((l.v39.wrapping_add(3_i64)), 7_i64);
            let _ = sub_5944d0(&[l.v40, (l.v41 as i64), (l.v37 as i64), l.v39]);
            return Some(if ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_5946b0(&[l.v40]);
            return Some(78);
        }
        78 => {
            l.v33 = l.v47;
            let _ = ((l.v47.wrapping_add(24_i64)), l.v42);
            let _ = ((l.v33.wrapping_add(8_i64)), (l.v41 as i64));
            let _ = (l.v33, 5_i64);
            l._ret = sub_5946b0(&[l.v43]);
            return None;
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x66aeb0 | source=crates/kr-app/src/play/iopay.rs:124 | blocks=80..84
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_66aeb0_part2(l: &mut Locals66AEB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_16c973(&[1_i64, 9_i64]);
            return Some(82);
        }
        82 => {
            let _ = sub_16c973(&[1_i64, 13_i64]);
            return Some(22);
        }
        83 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x66aeb0 | size=1637B | source=crates/kr-app/src/play/iopay.rs:124
// attributed_module=kr_app::play::iopay | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iopay.rs:124 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_66aeb0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64, mut a6: i64, mut size: u64) -> i64 {
    let mut l = Locals66AEB0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        size,
        src: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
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
        v32: 0_i64,
        v33: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v47: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_66aeb0_part0(&mut l, _pc),
            1 => sub_66aeb0_part1(&mut l, _pc),
            2 => sub_66aeb0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=301 | chunks=8
#[allow(dead_code)]
struct Locals6C1AD0 {
    a1: i64,
    a2: i64,
    result: i8,
    v10: i128,
    v100: u64,
    v101: u64,
    v102: i64,
    v103: i32,
    v104: i8,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i128,
    v110: i64,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i128,
    v120: i64,
    v121: i128,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i128,
    v130: i64,
    v131: i64,
    v132: i16,
    v133: i64,
    v134: i8,
    v135: i64,
    v137: i64,
    v138: i64,
    v14: i128,
    v143: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i128,
    v149: i64,
    v15: i128,
    v150: i64,
    v151: i64,
    v152: i128,
    v153: i128,
    v154: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v16: i128,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i128,
    v167: i64,
    v168: i64,
    v169: i16,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i64,
    v173: i128,
    v174: i64,
    v175: i64,
    v179: i128,
    v18: i128,
    v180: i128,
    v181: i128,
    v182: i128,
    v184: i128,
    v185: i128,
    v186: i64,
    v187: i128,
    v188: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i64,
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
    v37: i128,
    v38: i128,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i16,
    v42: i64,
    v43: i64,
    v44: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i8,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i8,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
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
    v71: u64,
    v72: u64,
    v73: i64,
    v74: i32,
    v75: i8,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i128,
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
    v90: u64,
    v91: i64,
    v92: i32,
    v93: i8,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part0(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v136;
            // __m256i ptr;
            // __m256i v140;
            // __m256i v141;
            // __m256i v142;
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v155;
            // __m256i v159;
            // __m256i v176;
            // __m256i v177;
            // __m256i v178;
            // __m256i v183;
            return Some(if ((l.a1.wrapping_add(1744_i64)) != 0_i64) { 1 } else { 16 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(1744_i64)) == 3_i64) { 2 } else { 15 });
        }
        2 => {
            l.v4 = (l.a1.wrapping_add(314_i64));
            l.v5 = (l.a1.wrapping_add(104_i64));
            return Some(match (l.a1.wrapping_add(314_i64)) {
                0_i64 => 4, /* unrecovered variant at 0x6c1ad0 */
                1_i64 => 6, /* unrecovered variant at 0x6c1ad0 */
                2_i64 => 8, /* unrecovered variant at 0x6c1ad0 */
                3_i64 => 10, /* unrecovered variant at 0x6c1ad0 */
                4_i64 => 12, /* unrecovered variant at 0x6c1ad0 */
                _ => 14, /* unrecovered default arm at 0x6c1ad0 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v6 = (l.a1.wrapping_add(184_i64));
            l.v7 = (l.a1.wrapping_add(192_i64));
            l.v8 = (l.a1.wrapping_add(200_i64));
            l.v9 = (l.a1.wrapping_add(208_i64));
            return Some(17);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(34);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(213);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v120 = (l.a1.wrapping_add(314_i64));
            l.v9 = (l.a1.wrapping_add(352_i64));
            return Some(18);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v137 = (l.v166 as i64);
            l.v138 = l.v168;
            l.v135 = (l.a1.wrapping_add(104_i64));
            return Some(57);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(16);
        }
        16 => {
            let _ = ((0_i64.wrapping_add(3_i64)), (l.a1.wrapping_add(72_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a1.wrapping_add(56_i64)));
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v7 = (l.a1.wrapping_add(16_i64));
            let _ = (0_i64, (l.a1.wrapping_add(24_i64)));
            l.v8 = (l.a1.wrapping_add(80_i64));
            l.v9 = (l.a1.wrapping_add(88_i64));
            l.v184 = ((l.v156 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v182 = ((l.v154 as i64) as i128);
            l.v181 = ((l.v153 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v5 = (l.a1.wrapping_add(104_i64));
            l.v10 = ((l.v153 as i64) as i128);
            l.v11 = ((l.v154 as i64) as i128);
            l.v12 = (0_i64 as i128);
            let _ = ((l.a1.wrapping_add(152_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(136_i64)), (l.v12 as i64));
            let _ = ((l.a1.wrapping_add(120_i64)), (l.v11 as i64));
            let _ = ((l.a1.wrapping_add(104_i64)), (l.v10 as i64));
            let _ = ((l.a1.wrapping_add(184_i64)), l.v6);
            let _ = ((l.a1.wrapping_add(192_i64)), l.v7);
            let _ = ((l.a1.wrapping_add(200_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(208_i64)), l.v9);
            l.v13 = (0_i64 as i128);
            l.v14 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.a1.wrapping_add(216_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(248_i64)), (l.v13 as i64));
            let _ = ((l.a1.wrapping_add(264_i64)), (l.v14 as i64));
            let _ = ((l.a1.wrapping_add(280_i64)), 0_i64);
            l.v4 = (l.a1.wrapping_add(314_i64));
            let _ = ((l.a1.wrapping_add(314_i64)), 0_i64);
            return Some(17);
        }
        17 => {
            l.v120 = l.v4;
            l.v15 = ((l.a1.wrapping_add(136_i64)) as i128);
            l.v16 = ((l.a1.wrapping_add(152_i64)) as i128);
            let _ = ((l.a1.wrapping_add(320_i64)), (l.a1.wrapping_add(288_i64)));
            let _ = ((l.a1.wrapping_add(336_i64)), (l.a1.wrapping_add(304_i64)));
            let _ = ((l.a1.wrapping_add(168_i64)), l.v6);
            let _ = ((l.a1.wrapping_add(176_i64)), l.v7);
            let _ = ((l.a1.wrapping_add(312_i64)), 257_i64);
            let _ = ((l.v5.wrapping_add(1_i64)), (l.v16 as i64));
            let _ = (l.v5, (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(344_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(352_i64)), l.v9);
            return Some(18);
        }
        18 => {
            l.v114 = l.a2;
            // (*(void (__fastcall **)(__m256i *))(v9 + 24))(&ptr);
            l.v17 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 19 } else { 21 });
        }
        19 => {
            let _ = (l.v120, 3_i64);
            return Some(242);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v137 = (l.v166 as i64);
            l.v138 = l.v168;
            l.v135 = l.v5;
            l.v18 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v19 = (l.a1.wrapping_add(344_i64));
            l.v20 = (l.a1.wrapping_add(352_i64));
            return Some(if (l.v20 != 0_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = (l.a1.wrapping_add(344_i64));
            return Some(23);
        }
        23 => {
            return Some(if ((l.v20.wrapping_add(8_i64)) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = free(&[l.v19]);
            return Some(25);
        }
        25 => {
            l.v21 = l.v135;
            return Some(if (l.v17 == -1_i64) { 26 } else { 41 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v28 = malloc(&[8_i64]);
            return Some(if (l.v28 != 0_i64) { 28 } else { 38 });
        }
        28 => {
            l.v29 = l.v28;
            let _ = (l.v28, 8245935277853393225_i64);
            l.v30 = malloc(&[11_i64]);
            return Some(if (l.v30 != 0_i64) { 29 } else { 35 });
        }
        29 => {
            l.v31 = l.v30;
            let _ = qmemcpy(&[l.v30, ("notLoggedIn".as_ptr() as i64), 11_i64]);
            l.v32 = malloc(&[45_i64]);
            return Some(if (l.v32 != 0_i64) { 30 } else { 32 });
        }
        30 => {
            l.v33 = l.v32;
            let _ = qmemcpy(&[l.v32, ("Cannot perform operation without active login".as_ptr() as i64), 45_i64]);
            l.v161 = 8_i64;
            l.v162 = l.v29;
            l.v163 = 8_i64;
            let _ = (((l.v166 as i64).wrapping_add(1_i64)), 11_i64);
            l.v167 = l.v31;
            l.v168 = 11_i64;
            l.v164 = 45_i64;
            l.v165 = l.v32;
            let _ = ((l.v166 as i64), 45_i64);
            l.v169 = (0_i64 as i16);
            l.v121 = (0_i64 as i128);
            l.v34 = 8_i64;
            return Some(236);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = sub_16c973(&[1_i64, 45_i64]);
            return Some(34);
        }
        34 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = sub_16c973(&[1_i64, 11_i64]);
            return Some(33);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(36);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part1(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_163b573 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(if (((l.v18 as i64).wrapping_add(1_i64)) == 0_i64) { 42 } else { 46 });
        }
        42 => {
            return Some(if (l.v17 != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[(l.v18 as i64)]);
            return Some(44);
        }
        44 => {
            return Some(27);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ((l.a1.wrapping_add(216_i64)), l.v17);
            let _ = ((l.a1.wrapping_add(224_i64)), (l.v18 as i64));
            l.v145 = (l.a1.wrapping_add(216_i64));
            let _ = ((l.v146.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v145]);
            let _ = ((l.a1.wrapping_add(256_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(240_i64)), 0_i64);
            l.v22 = malloc(&[32_i64]);
            return Some(if (l.v22 == 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_16c986(&[8_i64, 32_i64]);
            return Some(48);
        }
        48 => {
            l.v24 = l.v22;
            l.v25 = ((l.a1.wrapping_add(248_i64)) as i128);
            let _ = (l.v22, 0_i64);
            let _ = ((l.v22.wrapping_add(1_i64)), 13_i64);
            let _ = ((l.v22.wrapping_add(1_i64)), (l.v25 as i64));
            let _ = ((l.a1.wrapping_add(264_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(272_i64)), l.v22);
            let _ = ((l.a1.wrapping_add(280_i64)), 1_i64);
            return Some(if ((l.a1.wrapping_add(104_i64)) == 255_i64) { 49 } else { 50 });
        }
        49 => {
            l.v27 = 1_i64;
            return Some(51);
        }
        50 => {
            let _ = sub_163b573(&[(l.a1.wrapping_add(264_i64)), l.v23]);
            l.v26 = (l.a1.wrapping_add(272_i64));
            let _ = ((l.v26.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v26.wrapping_add(5_i64)), 12_i64);
            let _ = ((l.v26.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v26.wrapping_add(7_i64)), 16_i64);
            let _ = ((l.a1.wrapping_add(280_i64)), 2_i64);
            l.v24 = (l.a1.wrapping_add(272_i64));
            l.v27 = 2_i64;
            return Some(51);
        }
        51 => {
            let _ = ((l.a1.wrapping_add(313_i64)), 0_i64);
            l.v174 = (l.a1.wrapping_add(336_i64));
            l.v173 = ((l.a1.wrapping_add(320_i64)) as i128);
            l.v35 = (l.a1.wrapping_add(168_i64));
            l.v36 = (l.a1.wrapping_add(176_i64));
            let _ = ((l.a1.wrapping_add(312_i64)), 0_i64);
            l.v37 = ((l.v21.wrapping_add(1_i64)) as i128);
            let _ = (0_i64, l.v21);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v37 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 52 } else { 53 });
        }
        52 => {
            l.v39 = -1_i64;
            return Some(56);
        }
        53 => {
            l.v128 = l.v27;
            l.v38 = (l.v21 as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v21.wrapping_add(1_i64)));
            let _ = (0_i64, (l.v38 as i64));
            l.v151 = 0_i64;
            l.v152 = (1_i64 as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v151);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[0_i64, 0_i64]) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v134 as i64), 0_i64, 0_i64]);
            return Some(55);
        }
        55 => {
            l.v39 = l.v151;
            l.v180 = ((l.v152 as i64) as i128);
            let _ = sub_5946b0(&[0_i64]);
            l.v27 = l.v128;
            return Some(56);
        }
        56 => {
            l.v171 = ((l.v173 as i64) as i128);
            l.v172 = l.v174;
            l.v179 = ((l.v180 as i64) as i128);
            let _ = ((l.a1.wrapping_add(320_i64)), l.v39);
            let _ = ((l.a1.wrapping_add(328_i64)), (l.v179 as i64));
            let _ = ((l.a1.wrapping_add(360_i64)), l.v172);
            let _ = ((l.a1.wrapping_add(344_i64)), (l.v171 as i64));
            let _ = ((l.a1.wrapping_add(368_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(376_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(384_i64)), l.v24);
            let _ = ((l.a1.wrapping_add(392_i64)), l.v27);
            let _ = ((l.a1.wrapping_add(424_i64)), 0_i64);
            l.a2 = l.v114;
            l.v4 = l.v120;
            return Some(57);
        }
        57 => {
            let _ = sub_5eb560(&[0_i64, (l.a1.wrapping_add(320_i64)), l.a2]);
            l.v40 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 58 } else { 60 });
        }
        58 => {
            let _ = (l.v4, 4_i64);
            return Some(242);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = qmemcpy(&[l.v150, (0_i64.wrapping_add(1_i64)), 0_i64]);
            let _ = qmemcpy(&[l.v175, 0_i64, 24_i64]);
            let _ = sub_5e8e10(&[(l.a1.wrapping_add(320_i64))]);
            return Some(if (l.v40 == -1_i64) { 61 } else { 87 });
        }
        61 => {
            let _ = qmemcpy(&[0_i64, l.v150, 24_i64]);
            return Some(if (0_i64 >= 2_i64) { 62 } else { 67 });
        }
        62 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(168_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 19_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 19_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 31_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 816043786241_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = (0_i64, 0_i64);
            return Some(64);
        }
        64 => {
            l.v46 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 65 } else { 66 });
        }
        65 => {
            l.v46 = 0_i64;
            return Some(66);
        }
        66 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v46, 0_i64]); 0_i64 });
            return Some(67);
        }
        67 => {
            l.v47 = malloc(&[8_i64]);
            l.v21 = l.v135;
            return Some(if (l.v47 != 0_i64) { 68 } else { 85 });
        }
        68 => {
            l.v29 = l.v47;
            let _ = (l.v47, 8245935277853393225_i64);
            l.v48 = malloc(&[12_i64]);
            return Some(if (l.v48 != 0_i64) { 69 } else { 80 });
        }
        69 => {
            l.v49 = l.v48;
            let _ = qmemcpy(&[l.v48, ("networkError".as_ptr() as i64), 12_i64]);
            l.v50 = malloc(&[13_i64]);
            return Some(if (l.v50 != 0_i64) { 70 } else { 78 });
        }
        70 => {
            let _ = qmemcpy(&[l.v50, ("Network Error".as_ptr() as i64), 13_i64]);
            let _ = ((l.v153 as i64), 8_i64);
            let _ = (((l.v153 as i64).wrapping_add(1_i64)), l.v29);
            let _ = ((l.v154 as i64), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v49);
            let _ = ((l.v156 as i64), 12_i64);
            let _ = (((l.v154 as i64).wrapping_add(1_i64)), 13_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v50);
            let _ = ((0_i64.wrapping_add(1_i64)), 13_i64);
            let _ = (WORD4(&[(l.v156 as i64)]), 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(72);
        }
        72 => {
            l.v188 = (0_i64.wrapping_add(0_i64));
            l.v187 = ((l.v154 as i64) as i128);
            l.v186 = (0_i64.wrapping_add(3_i64));
            l.v185 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = (l.v138, (l.v156 as i64));
            l.v121 = ((l.v154 as i64) as i128);
            l.v33 = (0_i64.wrapping_add(0_i64));
            l.v51 = l.v137;
            let _ = ((l.v137.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.v51, (0_i64.wrapping_add(1_i64)));
            l.v34 = 8_i64;
            return Some(if ((l.a1.wrapping_add(264_i64)) == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(231);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = free(&[(l.a1.wrapping_add(272_i64))]);
            return Some(231);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(82);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part2(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c32c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(82);
        }
        82 => {
            let _ = sub_16c973(&[1_i64, 13_i64]);
            return Some(83);
        }
        83 => {
            let _ = sub_16c973(&[1_i64, 28_i64]);
            return Some(212);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(39);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = qmemcpy(&[l.v146, l.v150, 0_i64]);
            let _ = qmemcpy(&[l.v147, l.v175, 0_i64]);
            l.v145 = l.v40;
            let _ = (0_i64, l.v150);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = sub_6c32c0(&[0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 88 } else { 102 });
        }
        88 => {
            let _ = (0_i64, 0_i64);
            l.v58 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 1_i64) { 89 } else { 93 });
        }
        89 => {
            l.v60 = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v60.wrapping_sub(2_i64)) >= 2_i64) && (l.v60 != 0_i64)) { 90 } else { 92 });
        }
        90 => {
            l.v59 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(95);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(97);
        }
        93 => {
            return Some(if (((0_i64.wrapping_add(1_i64)) == 0_i64) && (((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 94 } else { 96 });
        }
        94 => {
            l.v59 = (0_i64.wrapping_add(1_i64));
            let _ = free(&[((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(95);
        }
        95 => {
            l.v58 = l.v59;
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = free(&[l.v58]);
            l.v41 = ((l.v147.wrapping_add(2_i64)) as i16);
            return Some(if (((((l.v147.wrapping_add(2_i64)) as u16) as i64).wrapping_sub(200_i64)) <= 99_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(104);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(125);
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_5946b0(&[0_i64]);
            l.v41 = ((l.v147.wrapping_add(2_i64)) as i16);
            return Some(if (((((l.v147.wrapping_add(2_i64)) as u16) as i64).wrapping_sub(200_i64)) <= 99_i64) { 103 } else { 124 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v115 = (0_i64.wrapping_add(0_i64));
            l.v121 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v33 = (0_i64.wrapping_add(3_i64));
            return Some(if (l.v145 != 0_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = free(&[(l.v146.wrapping_add(0_i64))]);
            return Some(106);
        }
        106 => {
            l.v42 = (l.v147.wrapping_add(0_i64));
            l.v43 = (l.v147.wrapping_add(1_i64));
            return Some(if ((l.v147.wrapping_add(1_i64)) != 0_i64) { 107 } else { 114 });
        }
        107 => {
            l.v44 = ((l.v147.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(108);
        }
        108 => {
            return Some(if ((l.v44.wrapping_sub(4_i64)) != 0_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = free(&[(l.v44.wrapping_sub(3_i64))]);
            return Some(110);
        }
        110 => {
            return Some(if ((l.v44.wrapping_sub(1_i64)) != 0_i64) { 111 } else { 112 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v44 = (l.v44 as i64).wrapping_add(6_i64);
            l.v43 = (l.v43 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v43 != 0_i64) { 108 } else { 113 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if ((l.v146.wrapping_add(2_i64)) != 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[l.v42]);
            return Some(116);
        }
        116 => {
            l.v21 = l.v135;
            return Some(if ((l.a1.wrapping_add(264_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[(l.a1.wrapping_add(272_i64))]);
            return Some(118);
        }
        118 => {
            l.v29 = l.v115;
            return Some(if ((l.a1.wrapping_add(240_i64)) != 0_i64) { 119 } else { 120 });
        }
        119 => {
            let _ = free(&[(l.a1.wrapping_add(248_i64))]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part3(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.a1.wrapping_add(216_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = free(&[(l.a1.wrapping_add(224_i64))]);
            return Some(122);
        }
        122 => {
            let _ = ((l.a1.wrapping_add(312_i64)), 0_i64);
            l.v149 = (l.v137.wrapping_add(2_i64));
            l.v148 = (l.v137 as i128);
            l.v170 = (l.v138 as i128);
            let _ = ((l.a1.wrapping_add(314_i64)), 1_i64);
            l.v34 = -1_i64;
            return Some(245);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if (0_i64 > 2_i64) { 126 } else { 131 });
        }
        126 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(168_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v147.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v143 = 0_i64;
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 19_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 19_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 31_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 837518622721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = (0_i64, 0_i64);
            return Some(128);
        }
        128 => {
            l.v62 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 129 } else { 130 });
        }
        129 => {
            l.v62 = 0_i64;
            return Some(130);
        }
        130 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v62, 0_i64]); 0_i64 });
            l.v41 = ((l.v147.wrapping_add(2_i64)) as i16);
            return Some(131);
        }
        131 => {
            l.v132 = ((l.v41 as i64) as i16);
            l.v63 = 12_i64;
            l.v64 = 21_i64;
            l.v65 = 0_i64;
            return Some(if (((0_i64.wrapping_add(0_i64)) != 5_i64) || ({ let _ = ({ l.v66 = (0_i64.wrapping_add(1_i64)); (l.v66 as i64) }); ((0_i64.wrapping_add(1_i64)) == 0_i64) })) { 132 } else { 134 });
        }
        132 => {
            l.v76 = 0_i64;
            return Some(299);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v129 = (0_i64.wrapping_add(2_i64));
            l.v125 = 0_i64;
            l.v116 = (0_i64.wrapping_add(1_i64));
            return Some(135);
        }
        135 => {
            return Some(if (2_i64 != 0_i64) { 136 } else { 156 });
        }
        136 => {
            l.v67 = (l.v66.wrapping_add(360_i64));
            l.v122 = l.v66;
            l.v126 = (l.v66.wrapping_add(626_i64));
            l.v68 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v126))));
            l.v69 = -1_i64;
            return Some(137);
        }
        137 => {
            return Some(if (l.v68 == 0_i64) { 138 } else { 140 });
        }
        138 => {
            l.v69 = l.v126;
            return Some(151);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v70 = (l.v67.wrapping_add(24_i64));
            l.v71 = ((l.v67.wrapping_add(16_i64)) as u64);
            l.v72 = (((l.v71 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v71 as i64) >= 7_i64) { 141 } else { 142 });
        }
        141 => {
            l.v71 = (7_i64 as u64);
            return Some(142);
        }
        142 => {
            l.v73 = ((l.v72 as i64).wrapping_neg());
            l.v74 = (memcmp(&[0_i64, (l.v67.wrapping_add(8_i64)), (l.v71 as i64)]) as i32);
            return Some(if ((l.v74 as i64) != 0_i64) { 143 } else { 144 });
        }
        143 => {
            l.v73 = (l.v74 as i64);
            return Some(144);
        }
        144 => {
            l.v75 = (((if (l.v73 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v73 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v69 = (l.v69 as i64).wrapping_add(1_i64) as i64;
            l.v68 = (l.v68 as i64).wrapping_sub(24_i64);
            l.v67 = l.v70;
            return Some(if ((l.v75 as i64) == 1_i64) { 137 } else { 145 });
        }
        145 => {
            return Some(if ((l.v75 as i64) == 0_i64) { 146 } else { 150 });
        }
        146 => {
            l.v82 = (32_i64.wrapping_mul(l.v69));
            l.v83 = 21_i64;
            return Some(if ((l.v122.wrapping_add(l.v82)) == 3_i64) { 147 } else { 148 });
        }
        147 => {
            l.v125 = (l.v82.wrapping_add((l.v122.wrapping_add(16_i64))));
            l.v83 = (l.v82.wrapping_add((l.v122.wrapping_add(24_i64))));
            return Some(148);
        }
        148 => {
            l.v84 = l.v116;
            return Some(157);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if (l.v129 != 0_i64) { 152 } else { 154 });
        }
        152 => {
            l.v129 = (l.v129 as i64).wrapping_sub(1_i64) as i64;
            l.v66 = (l.v122.wrapping_add(((8_i64.wrapping_mul(l.v69)).wrapping_add(632_i64))));
            return Some(135);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(156);
        }
        155 => {
            return Some(135);
        }
        156 => {
            l.v83 = 21_i64;
            l.v84 = l.v116;
            return Some(157);
        }
        157 => {
            l.v127 = l.v83;
            l.v123 = (0_i64.wrapping_add(2_i64));
            return Some(158);
        }
        158 => {
            l.v85 = (l.v84.wrapping_add(360_i64));
            l.v118 = l.v84;
            l.v130 = (l.v84.wrapping_add(626_i64));
            l.v86 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v130))));
            l.v87 = -1_i64;
            return Some(159);
        }
        159 => {
            return Some(if (l.v86 == 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part4(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v87 = l.v130;
            return Some(161);
        }
        161 => {
            return Some(if (l.v123 == 0_i64) { 162 } else { 165 });
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v65 = l.v125;
            l.v63 = 12_i64;
            l.v64 = l.v127;
            l.v76 = 0_i64;
            return Some(299);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v123 = (l.v123 as i64).wrapping_sub(1_i64) as i64;
            l.v84 = (l.v118.wrapping_add(((8_i64.wrapping_mul(l.v87)).wrapping_add(632_i64))));
            return Some(158);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v88 = (l.v85.wrapping_add(24_i64));
            l.v89 = ((l.v85.wrapping_add(16_i64)) as u64);
            l.v90 = (((l.v89 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v89 as i64) >= 6_i64) { 168 } else { 169 });
        }
        168 => {
            l.v89 = (6_i64 as u64);
            return Some(169);
        }
        169 => {
            l.v91 = ((l.v90 as i64).wrapping_neg());
            l.v92 = (memcmp(&[0_i64, (l.v85.wrapping_add(8_i64)), (l.v89 as i64)]) as i32);
            return Some(if ((l.v92 as i64) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v91 = (l.v92 as i64);
            return Some(171);
        }
        171 => {
            l.v93 = (((if (l.v91 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v91 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v87 = (l.v87 as i64).wrapping_add(1_i64) as i64;
            l.v86 = (l.v86 as i64).wrapping_sub(24_i64);
            l.v85 = l.v88;
            return Some(if ((l.v93 as i64) == 1_i64) { 159 } else { 172 });
        }
        172 => {
            return Some(if ((l.v93 as i64) != 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(161);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v94 = (32_i64.wrapping_mul(l.v87));
            return Some(if ((l.v118.wrapping_add(l.v94)) == 5_i64) { 176 } else { 298 });
        }
        176 => {
            l.v95 = (l.v94.wrapping_add((l.v118.wrapping_add(8_i64))));
            return Some(if (l.v95 != 0_i64) { 177 } else { 297 });
        }
        177 => {
            l.v119 = (l.v94.wrapping_add((l.v118.wrapping_add(16_i64))));
            return Some(178);
        }
        178 => {
            l.v96 = (l.v95.wrapping_add(360_i64));
            l.v124 = l.v95;
            l.v131 = (l.v95.wrapping_add(626_i64));
            l.v97 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v131))));
            l.v98 = -1_i64;
            return Some(179);
        }
        179 => {
            return Some(if (l.v97 == 0_i64) { 180 } else { 186 });
        }
        180 => {
            l.v98 = l.v131;
            return Some(181);
        }
        181 => {
            return Some(if (l.v119 == 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(163);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v119 = (l.v119 as i64).wrapping_sub(1_i64) as i64;
            l.v95 = (l.v124.wrapping_add(((8_i64.wrapping_mul(l.v98)).wrapping_add(632_i64))));
            return Some(178);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v99 = (l.v96.wrapping_add(24_i64));
            l.v100 = ((l.v96.wrapping_add(16_i64)) as u64);
            l.v101 = (((l.v100 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v100 as i64) >= 4_i64) { 187 } else { 188 });
        }
        187 => {
            l.v100 = (4_i64 as u64);
            return Some(188);
        }
        188 => {
            l.v102 = ((l.v101 as i64).wrapping_neg());
            l.v103 = (memcmp(&[0_i64, (l.v96.wrapping_add(8_i64)), (l.v100 as i64)]) as i32);
            return Some(if ((l.v103 as i64) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            l.v102 = (l.v103 as i64);
            return Some(190);
        }
        190 => {
            l.v104 = (((if (l.v102 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v102 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v98 = (l.v98 as i64).wrapping_add(1_i64) as i64;
            l.v97 = (l.v97 as i64).wrapping_sub(24_i64);
            l.v96 = l.v99;
            return Some(if ((l.v104 as i64) == 1_i64) { 179 } else { 191 });
        }
        191 => {
            return Some(if ((l.v104 as i64) != 0_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(181);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v105 = (32_i64.wrapping_mul(l.v98));
            return Some(if ((l.v124.wrapping_add(l.v105)) == 3_i64) { 195 } else { 296 });
        }
        195 => {
            l.v76 = (l.v105.wrapping_add((l.v124.wrapping_add(16_i64))));
            l.v63 = (l.v105.wrapping_add((l.v124.wrapping_add(24_i64))));
            l.v64 = l.v127;
            return Some(if ((l.v132 as i64) != 409_i64) { 196 } else { 198 });
        }
        196 => {
            l.v65 = l.v125;
            return Some(299);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v65 = l.v125;
            return Some(if (l.v63 != 12_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(299);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part5(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v106 = (l.v105.wrapping_add((l.v124.wrapping_add(16_i64))));
            return Some(if (bcmp(&[l.v76, 0_i64, 12_i64]) != 0_i64) { 202 } else { 204 });
        }
        202 => {
            l.v65 = l.v125;
            l.v63 = 12_i64;
            l.v76 = l.v106;
            return Some(299);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v107 = malloc(&[28_i64]);
            return Some(if (l.v107 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(83);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v117 = l.v107;
            let _ = qmemcpy(&[l.v107, ("IAPPurchaseErrorAlreadyOwned".as_ptr() as i64), 28_i64]);
            l.v108 = malloc(&[12_i64]);
            return Some(if (l.v108 == 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(81);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v77 = l.v108;
            let _ = ((l.v108.wrapping_add(2_i64)), (l.v106.wrapping_add(2_i64)));
            let _ = (l.v108, l.v106);
            l.v109 = malloc(&[34_i64]);
            return Some(if (l.v109 == 0_i64) { 211 } else { 214 });
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = sub_16c973(&[1_i64, 34_i64]);
            return Some(213);
        }
        213 => {
            let _ = BUG(&[]);
            return Some(214);
        }
        214 => {
            l.v33 = l.v109;
            let _ = qmemcpy(&[l.v109, ("This payment was already completed".as_ptr() as i64), 34_i64]);
            l.v79 = (0_i64 as i128);
            l.v121 = (0_i64 as i128);
            l.v34 = 28_i64;
            l.v132 = (409_i64 as i16);
            l.v78 = 12_i64;
            return Some(215);
        }
        215 => {
            l.v166 = ((l.v79 as i64) as i128);
            let _ = ((l.v137.wrapping_add(2_i64)), l.v77);
            l.v168 = l.v78;
            let _ = ((l.v138.wrapping_add(4_i64)), (l.v132 as i64));
            let _ = sub_5946b0(&[0_i64]);
            return Some(if (l.v145 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[(l.v146.wrapping_add(0_i64))]);
            return Some(217);
        }
        217 => {
            l.v133 = (l.v147.wrapping_add(0_i64));
            l.v80 = (l.v147.wrapping_add(1_i64));
            return Some(if ((l.v147.wrapping_add(1_i64)) != 0_i64) { 218 } else { 225 });
        }
        218 => {
            l.v81 = ((l.v147.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(219);
        }
        219 => {
            return Some(if ((l.v81.wrapping_sub(4_i64)) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = free(&[(l.v81.wrapping_sub(3_i64))]);
            return Some(221);
        }
        221 => {
            return Some(if ((l.v81.wrapping_sub(1_i64)) != 0_i64) { 222 } else { 223 });
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v81 = (l.v81 as i64).wrapping_add(6_i64);
            l.v80 = (l.v80 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v80 != 0_i64) { 219 } else { 224 });
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(if ((l.v146.wrapping_add(2_i64)) != 0_i64) { 226 } else { 227 });
        }
        226 => {
            let _ = free(&[l.v133]);
            return Some(227);
        }
        227 => {
            l.v21 = l.v135;
            l.v29 = l.v117;
            return Some(if ((l.a1.wrapping_add(264_i64)) != 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(76);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if ((l.a1.wrapping_add(240_i64)) != 0_i64) { 232 } else { 233 });
        }
        232 => {
            let _ = free(&[(l.a1.wrapping_add(248_i64))]);
            return Some(233);
        }
        233 => {
            return Some(if ((l.a1.wrapping_add(216_i64)) != 0_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = free(&[(l.a1.wrapping_add(224_i64))]);
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if (((l.a1.wrapping_add(312_i64)) != 0_i64) && (l.v21 != 255_i64)) { 237 } else { 238 });
        }
        237 => {
            let _ = sub_5946b0(&[l.v21]);
            return Some(238);
        }
        238 => {
            let _ = ((l.a1.wrapping_add(312_i64)), 0_i64);
            return Some(if (((l.a1.wrapping_add(313_i64)) != 0_i64) && (((l.a1.wrapping_add(320_i64)) >= 11_i64) && ((l.a1.wrapping_add(336_i64)) != 0_i64))) { 239 } else { 240 });
        }
        239 => {
            let _ = free(&[(l.a1.wrapping_add(328_i64))]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part6(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c1980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.a1.wrapping_add(313_i64)), 0_i64);
            l.v149 = (l.v137.wrapping_add(2_i64));
            l.v148 = (l.v137 as i128);
            l.v170 = (l.v138 as i128);
            let _ = ((l.a1.wrapping_add(314_i64)), 1_i64);
            return Some(if (l.v34 == -2_i64) { 241 } else { 244 });
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v52 = (3_i64 as i8);
            l.result = (1_i64 as i8);
            return Some(294);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v158 = ((l.v121 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v33);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v148 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v149);
            l.v160 = ((l.v170 as i64) as i128);
            let _ = ((l.v157 as i64), l.v34);
            let _ = (((l.v157 as i64).wrapping_add(1_i64)), l.v29);
            let _ = sub_6c1980(&[l.v21]);
            l.v55 = (l.a1.wrapping_add(96_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v55.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            let _ = sub_220730(&[(l.v55.wrapping_add(16_i64))]);
            return Some(247);
        }
        247 => {
            l.v56 = l.v29;
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 248 } else { 262 });
        }
        248 => {
            l.v57 = ((sub_220540(&[l.v54]) ^ 1_i64) as i8);
            return Some(if ((l.v55.wrapping_add(20_i64)) == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(266);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(if (l.v34 != 0_i64) { 253 } else { 257 });
        }
        253 => {
            return Some(if (l.v34 == -1_i64) { 254 } else { 256 });
        }
        254 => {
            let _ = sub_5946b0(&[((l.v157 as i64).wrapping_add(8_i64))]);
            return Some(280);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = free(&[l.v56]);
            return Some(257);
        }
        257 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) > 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = free(&[(0_i64.wrapping_add(3_i64))]);
            return Some(259);
        }
        259 => {
            return Some(if (((l.v158 as i64).wrapping_add(1_i64)) != 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(261);
        }
        261 => {
            return Some(279);
        }
        262 => {
            l.v57 = (0_i64 as i8);
            return Some(if ((l.v55.wrapping_add(20_i64)) != 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(252);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v110 = (l.v55.wrapping_add(24_i64));
            return Some(if (l.v110 != -2_i64) { 267 } else { 277 });
        }
        267 => {
            return Some(if (l.v110 != 0_i64) { 268 } else { 272 });
        }
        268 => {
            return Some(if (l.v110 == -1_i64) { 269 } else { 271 });
        }
        269 => {
            let _ = sub_5946b0(&[(l.v55.wrapping_add(32_i64))]);
            return Some(278);
        }
        270 => {
            return Some(271);
        }
        271 => {
            let _ = free(&[(l.v55.wrapping_add(32_i64))]);
            return Some(272);
        }
        272 => {
            return Some(if ((l.v55.wrapping_add(72_i64)) > 0_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = free(&[(l.v55.wrapping_add(80_i64))]);
            return Some(274);
        }
        274 => {
            return Some(if ((l.v55.wrapping_add(48_i64)) != 0_i64) { 275 } else { 276 });
        }
        275 => {
            let _ = free(&[(l.v55.wrapping_add(56_i64))]);
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = ((l.v55.wrapping_add(88_i64)), (l.v160 as i64));
            l.v111 = ((l.v157 as i64) as i128);
            l.v112 = ((l.v158 as i64) as i128);
            l.v113 = (0_i64 as i128);
            let _ = ((l.v55.wrapping_add(72_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v55.wrapping_add(56_i64)), (l.v113 as i64));
            let _ = ((l.v55.wrapping_add(40_i64)), (l.v112 as i64));
            let _ = ((l.v55.wrapping_add(24_i64)), (l.v111 as i64));
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x6c1ad0 | source=crates/kr-app/src/play/iopay.rs:170 | blocks=280..301
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c1ad0_part7(l: &mut Locals6C1AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_618e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_668f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if (((l.v57 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v54]) == 0_i64))) { 281 } else { 282 });
        }
        281 => {
            let _ = ((l.v55.wrapping_add(20_i64)), 1_i64);
            return Some(282);
        }
        282 => {
            return Some(if (_InterlockedExchange(&[(l.v55.wrapping_add(16_i64)), 0_i64]) == 2_i64) { 283 } else { 287 });
        }
        283 => {
            let _ = syscall(&[202_i64, (l.v55.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(if (l.a1 != 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(286);
        }
        286 => {
            return Some(291);
        }
        287 => {
            return Some(if (l.a1 != 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(285);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v52 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(96_i64))]) == 0_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_668f90(&[(l.a1.wrapping_add(96_i64))]);
            return Some(293);
        }
        293 => {
            l.result = (0_i64 as i8);
            return Some(294);
        }
        294 => {
            let _ = ((l.a1.wrapping_add(1744_i64)), (l.v52 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v76 = 0_i64;
            l.v65 = l.v125;
            l.v63 = 12_i64;
            l.v64 = l.v127;
            return Some(299);
        }
        299 => {
            let _ = sub_618e70(&[0_i64, 0_i64, 8_i64, l.v76, l.v63, l.v65, l.v64]);
            l.v117 = (0_i64.wrapping_add(1_i64));
            l.v34 = (0_i64.wrapping_add(0_i64));
            l.v77 = (0_i64.wrapping_add(3_i64));
            l.v78 = (0_i64.wrapping_add(0_i64));
            l.v121 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v33 = (0_i64.wrapping_add(0_i64));
            l.v79 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(215);
        }
        300 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6c1ad0 | size=6114B | source=crates/kr-app/src/play/iopay.rs:170
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6c1ad0(mut a1: i64, mut a2: i64) -> i8 {
    let mut l = Locals6C1AD0 {
        a1,
        a2,
        result: 0_i8,
        v10: 0_i128,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i32,
        v104: 0_i8,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i128,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i16,
        v133: 0_i64,
        v134: 0_i8,
        v135: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v14: 0_i128,
        v143: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i128,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v16: 0_i128,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i16,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i64,
        v175: 0_i64,
        v179: 0_i128,
        v18: 0_i128,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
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
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i16,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i8,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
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
        v71: 0_u64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i8,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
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
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i32,
        v93: 0_i8,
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
            0 => sub_6c1ad0_part0(&mut l, _pc),
            1 => sub_6c1ad0_part1(&mut l, _pc),
            2 => sub_6c1ad0_part2(&mut l, _pc),
            3 => sub_6c1ad0_part3(&mut l, _pc),
            4 => sub_6c1ad0_part4(&mut l, _pc),
            5 => sub_6c1ad0_part5(&mut l, _pc),
            6 => sub_6c1ad0_part6(&mut l, _pc),
            7 => sub_6c1ad0_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6695a0 | size=526B | source=crates/kr-app/src/play/iopay.rs:243
// attributed_module=kr_app::play::iopay | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iopay.rs:243 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6695a0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v7: f64 = 0.0_f64;
    let mut v8: i8 = 0_i8;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6123e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6697b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v11;
                // __m256i v12;
                let _ = ((v13 as i64), 0_i64);
                v14 = 0_i64;
                v4 = malloc(&[2_i64]);
                _pc = if (v4 == 0_i64) { 1 } else { 4 };
            }
            1 => {
                let _ = sub_16c973(&[1_i64, 2_i64]);
                _pc = 2;
            }
            2 => {
                v7 = (sub_16c973(&[1_i64, 1_i64]) as f64);
                return sub_6697b0(&[(v7 as i64)]);
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = (v4, 27503_i64);
                let _ = ((v9 as i64), 2_i64);
                let _ = (((v9 as i64).wrapping_add(1_i64)), v4);
                v10 = 2_i64;
                let _ = ((0_i64.wrapping_add(0_i64)), 257_i64);
                let _ = sub_5944d0(&[0_i64, (v13 as i64), (v9 as i64), 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_5946b0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v5 = malloc(&[1_i64]);
                _pc = if (v5 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (v5, 118_i64);
                let _ = ((v9 as i64), 1_i64);
                let _ = (((v9 as i64).wrapping_add(1_i64)), v5);
                v10 = 1_i64;
                let _ = sub_6123e0(&[0_i64, a2]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 11;
            }
            11 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_5944d0(&[0_i64, (v13 as i64), (v9 as i64), 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_5946b0(&[0_i64]);
                _pc = 13;
            }
            13 => {
                let _ = ((0_i64.wrapping_add(1_i64)), (v13 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v14);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = ((v9 as i64), 0_i64);
                let _ = (((v9 as i64).wrapping_add(1_i64)), 1_i64);
                v10 = 0_i64;
                let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), (v9 as i64));
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                _pc = if (sub_17799b0(&[0_i64, 0_i64]) != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = sub_172770(&[0_i64, 55_i64, (v8 as i64), 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = ((a1.wrapping_add(16_i64)), v10);
                let _ = (a1, (v9 as i64));
                let _ = sub_5946b0(&[0_i64]);
                return sub_5946b0(&[a2]);
            }
            16 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6697b0 | size=1199B | source=crates/kr-app/src/play/iopay.rs:247
// attributed_module=kr_app::play::iopay | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iopay.rs:247 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6697b0(mut a1: i64, mut a2: i64) -> i64 {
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
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i8 = 0_i8;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6123e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ((v28 as i64), 0_i64);
                v29 = 0_i64;
                v5 = malloc(&[2_i64]);
                _pc = if (v5 == 0_i64) { 1 } else { 4 };
            }
            1 => {
                let _ = sub_16c973(&[1_i64, 2_i64]);
                _pc = 2;
            }
            2 => {
                let _ = sub_16c973(&[1_i64, 1_i64]);
                _pc = 11;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = (v5, 27503_i64);
                let _ = ((v26.wrapping_add(0_i64)), 2_i64);
                let _ = ((v26.wrapping_add(1_i64)), v5);
                let _ = ((v26.wrapping_add(2_i64)), 2_i64);
                let _ = ((((v24.wrapping_add(0_i64)) as u16) as i64), 1_i64);
                let _ = sub_5944d0(&[v27, (v28 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 6;
            }
            6 => {
                v6 = malloc(&[1_i64]);
                _pc = if (v6 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (v6, 120_i64);
                let _ = ((v32.wrapping_add(0_i64)), 1_i64);
                let _ = ((v32.wrapping_add(1_i64)), v6);
                let _ = ((v32.wrapping_add(2_i64)), 1_i64);
                let _ = ((v30 as i64), 0_i64);
                v31 = 0_i64;
                v7 = malloc(&[4_i64]);
                _pc = if (v7 == 0_i64) { 10 } else { 13 };
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = sub_16c973(&[1_i64, 4_i64]);
                _pc = 35;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = (v7, 1701667182_i64);
                let _ = ((v26.wrapping_add(0_i64)), 4_i64);
                let _ = ((v26.wrapping_add(1_i64)), v7);
                let _ = ((v26.wrapping_add(2_i64)), 4_i64);
                v2 = (a2.wrapping_add(2_i64));
                _pc = if (v2 < 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 29;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (v2 != 0_i64) { 17 } else { 21 };
            }
            17 => {
                v11 = (a2.wrapping_add(1_i64));
                v12 = malloc(&[(a2.wrapping_add(2_i64))]);
                _pc = if (v12 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 35;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v13 = v12;
                let _ = memcpy(&[v12, v11, v2]);
                _pc = 22;
            }
            21 => {
                v13 = 1_i64;
                _pc = 22;
            }
            22 => {
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 3_i64);
                let _ = ((v24.wrapping_add(1_i64)), v2);
                let _ = ((v24.wrapping_add(2_i64)), v13);
                let _ = ((v24.wrapping_add(3_i64)), v2);
                let _ = sub_5944d0(&[v27, (v30 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 24;
            }
            24 => {
                v14 = malloc(&[7_i64]);
                _pc = if (v14 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 36;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = ((v14.wrapping_add(3_i64)), 1701273971_i64);
                let _ = (v14, 1936942445_i64);
                let _ = ((v26.wrapping_add(0_i64)), 7_i64);
                let _ = ((v26.wrapping_add(1_i64)), v14);
                let _ = ((v26.wrapping_add(2_i64)), 7_i64);
                v2 = (a2.wrapping_add(5_i64));
                _pc = if (v2 < 0_i64) { 28 } else { 30 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = sub_16c9a0(&[v9, v10, v8]);
                _pc = 30;
            }
            30 => {
                _pc = if (v2 != 0_i64) { 31 } else { 38 };
            }
            31 => {
                v15 = (a2.wrapping_add(4_i64));
                v16 = malloc(&[(a2.wrapping_add(5_i64))]);
                _pc = if (v16 != 0_i64) { 32 } else { 34 };
            }
            32 => {
                v17 = v16;
                let _ = memcpy(&[v16, v15, v2]);
                _pc = 39;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = sub_16c973(&[1_i64, v2]);
                _pc = 36;
            }
            36 => {
                let _ = sub_16c973(&[1_i64, 7_i64]);
                let _ = (v23, 0_i64);
                return v23;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v17 = 1_i64;
                _pc = 39;
            }
            39 => {
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 3_i64);
                let _ = ((v24.wrapping_add(1_i64)), v2);
                let _ = ((v24.wrapping_add(2_i64)), v17);
                let _ = ((v24.wrapping_add(3_i64)), v2);
                let _ = sub_5944d0(&[v27, (v30 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 41;
            }
            41 => {
                let _ = ((v24.wrapping_add(1_i64)), (v30 as i64));
                let _ = ((v24.wrapping_add(3_i64)), v31);
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                _pc = if ((a2.wrapping_add(6_i64)) == -1_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 52;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v2 = (a2.wrapping_add(8_i64));
                _pc = if (v2 == 0_i64) { 45 } else { 47 };
            }
            45 => {
                v20 = 1_i64;
                _pc = 51;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v18 = (a2.wrapping_add(7_i64));
                v19 = malloc(&[(a2.wrapping_add(8_i64))]);
                _pc = if (v19 == 0_i64) { 48 } else { 50 };
            }
            48 => {
                _pc = 35;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                v20 = v19;
                let _ = memcpy(&[v19, v18, v2]);
                _pc = 51;
            }
            51 => {
                v21 = sub_1778620(&[0_i64, 4_i64]);
                let _ = sub_5946b0(&[v21]);
                let _ = (v21, 3_i64);
                let _ = ((v21.wrapping_add(8_i64)), v2);
                let _ = ((v21.wrapping_add(16_i64)), v20);
                let _ = ((v21.wrapping_add(24_i64)), v2);
                _pc = 52;
            }
            52 => {
                let _ = qmemcpy(&[v27, v24, 32_i64]);
                let _ = sub_6123e0(&[v24, v27]);
                _pc = if ((((v24.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = ((v26.wrapping_add(0_i64)), (v24.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v26, 0_i64, 0_i64]);
                _pc = 54;
            }
            54 => {
                let _ = qmemcpy(&[v26, v24, 0_i64]);
                let _ = sub_5944d0(&[v24, (v28 as i64), v32, v26]);
                _pc = if ((((v24.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 55 } else { 56 };
            }
            55 => {
                let _ = sub_5946b0(&[v24]);
                _pc = 56;
            }
            56 => {
                let _ = sub_5946b0(&[v27]);
                let _ = ((v24.wrapping_add(1_i64)), (v28 as i64));
                let _ = ((v24.wrapping_add(3_i64)), v29);
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = ((v26.wrapping_add(0_i64)), 0_i64);
                let _ = ((v26.wrapping_add(1_i64)), 1_i64);
                let _ = ((v26.wrapping_add(2_i64)), 0_i64);
                let _ = ((v27.wrapping_add(2_i64)), 1610612768_i64);
                let _ = ((v27.wrapping_add(0_i64)), v26);
                let _ = ((v27.wrapping_add(1_i64)), 0_i64);
                _pc = if (sub_17799b0(&[v24, v27]) != 0_i64) { 57 } else { 58 };
            }
            57 => {
                let _ = sub_172770(&[0_i64, 55_i64, (v25 as i64), 0_i64, 0_i64]);
                _pc = 58;
            }
            58 => {
                let _ = qmemcpy(&[a1, v26, 24_i64]);
                return sub_5946b0(&[v24]);
            }
            59 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x669c60 | size=7B | source=crates/kr-app/src/play/iopay.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_669c60(mut a1: i64, mut a2: i64) -> i64 {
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
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i8 = 0_i8;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6123e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ((v28 as i64), 0_i64);
                v29 = 0_i64;
                v5 = malloc(&[2_i64]);
                _pc = if (v5 == 0_i64) { 1 } else { 4 };
            }
            1 => {
                let _ = sub_16c973(&[1_i64, 2_i64]);
                _pc = 2;
            }
            2 => {
                let _ = sub_16c973(&[1_i64, 1_i64]);
                _pc = 11;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = (v5, 27503_i64);
                let _ = ((v26.wrapping_add(0_i64)), 2_i64);
                let _ = ((v26.wrapping_add(1_i64)), v5);
                let _ = ((v26.wrapping_add(2_i64)), 2_i64);
                let _ = ((((v24.wrapping_add(0_i64)) as u16) as i64), 1_i64);
                let _ = sub_5944d0(&[v27, (v28 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 6;
            }
            6 => {
                v6 = malloc(&[1_i64]);
                _pc = if (v6 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (v6, 120_i64);
                let _ = ((v32.wrapping_add(0_i64)), 1_i64);
                let _ = ((v32.wrapping_add(1_i64)), v6);
                let _ = ((v32.wrapping_add(2_i64)), 1_i64);
                let _ = ((v30 as i64), 0_i64);
                v31 = 0_i64;
                v7 = malloc(&[4_i64]);
                _pc = if (v7 == 0_i64) { 10 } else { 13 };
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = sub_16c973(&[1_i64, 4_i64]);
                _pc = 35;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = (v7, 1701667182_i64);
                let _ = ((v26.wrapping_add(0_i64)), 4_i64);
                let _ = ((v26.wrapping_add(1_i64)), v7);
                let _ = ((v26.wrapping_add(2_i64)), 4_i64);
                v2 = (a2.wrapping_add(2_i64));
                _pc = if (v2 < 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 29;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (v2 != 0_i64) { 17 } else { 21 };
            }
            17 => {
                v11 = (a2.wrapping_add(1_i64));
                v12 = malloc(&[(a2.wrapping_add(2_i64))]);
                _pc = if (v12 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 35;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v13 = v12;
                let _ = memcpy(&[v12, v11, v2]);
                _pc = 22;
            }
            21 => {
                v13 = 1_i64;
                _pc = 22;
            }
            22 => {
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 3_i64);
                let _ = ((v24.wrapping_add(1_i64)), v2);
                let _ = ((v24.wrapping_add(2_i64)), v13);
                let _ = ((v24.wrapping_add(3_i64)), v2);
                let _ = sub_5944d0(&[v27, (v30 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 24;
            }
            24 => {
                v14 = malloc(&[7_i64]);
                _pc = if (v14 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 36;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = ((v14.wrapping_add(3_i64)), 1701273971_i64);
                let _ = (v14, 1936942445_i64);
                let _ = ((v26.wrapping_add(0_i64)), 7_i64);
                let _ = ((v26.wrapping_add(1_i64)), v14);
                let _ = ((v26.wrapping_add(2_i64)), 7_i64);
                v2 = (a2.wrapping_add(5_i64));
                _pc = if (v2 < 0_i64) { 28 } else { 30 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = sub_16c9a0(&[v9, v10, v8]);
                _pc = 30;
            }
            30 => {
                _pc = if (v2 != 0_i64) { 31 } else { 38 };
            }
            31 => {
                v15 = (a2.wrapping_add(4_i64));
                v16 = malloc(&[(a2.wrapping_add(5_i64))]);
                _pc = if (v16 != 0_i64) { 32 } else { 34 };
            }
            32 => {
                v17 = v16;
                let _ = memcpy(&[v16, v15, v2]);
                _pc = 39;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = sub_16c973(&[1_i64, v2]);
                _pc = 36;
            }
            36 => {
                let _ = sub_16c973(&[1_i64, 7_i64]);
                let _ = (v23, 0_i64);
                return v23;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v17 = 1_i64;
                _pc = 39;
            }
            39 => {
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 3_i64);
                let _ = ((v24.wrapping_add(1_i64)), v2);
                let _ = ((v24.wrapping_add(2_i64)), v17);
                let _ = ((v24.wrapping_add(3_i64)), v2);
                let _ = sub_5944d0(&[v27, (v30 as i64), v26, v24]);
                _pc = if ((((v27.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_5946b0(&[v27]);
                _pc = 41;
            }
            41 => {
                let _ = ((v24.wrapping_add(1_i64)), (v30 as i64));
                let _ = ((v24.wrapping_add(3_i64)), v31);
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                _pc = if ((a2.wrapping_add(6_i64)) == -1_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 52;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v2 = (a2.wrapping_add(8_i64));
                _pc = if (v2 == 0_i64) { 45 } else { 47 };
            }
            45 => {
                v20 = 1_i64;
                _pc = 51;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v18 = (a2.wrapping_add(7_i64));
                v19 = malloc(&[(a2.wrapping_add(8_i64))]);
                _pc = if (v19 == 0_i64) { 48 } else { 50 };
            }
            48 => {
                _pc = 35;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                v20 = v19;
                let _ = memcpy(&[v19, v18, v2]);
                _pc = 51;
            }
            51 => {
                v21 = sub_1778620(&[0_i64, 4_i64]);
                let _ = sub_5946b0(&[v21]);
                let _ = (v21, 3_i64);
                let _ = ((v21.wrapping_add(8_i64)), v2);
                let _ = ((v21.wrapping_add(16_i64)), v20);
                let _ = ((v21.wrapping_add(24_i64)), v2);
                _pc = 52;
            }
            52 => {
                let _ = qmemcpy(&[v27, v24, 32_i64]);
                let _ = sub_6123e0(&[v24, v27]);
                _pc = if ((((v24.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = ((v26.wrapping_add(0_i64)), (v24.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v26, 0_i64, 0_i64]);
                _pc = 54;
            }
            54 => {
                let _ = qmemcpy(&[v26, v24, 0_i64]);
                let _ = sub_5944d0(&[v24, (v28 as i64), v32, v26]);
                _pc = if ((((v24.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 55 } else { 56 };
            }
            55 => {
                let _ = sub_5946b0(&[v24]);
                _pc = 56;
            }
            56 => {
                let _ = sub_5946b0(&[v27]);
                let _ = ((v24.wrapping_add(1_i64)), (v28 as i64));
                let _ = ((v24.wrapping_add(3_i64)), v29);
                let _ = ((((v24.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = ((v26.wrapping_add(0_i64)), 0_i64);
                let _ = ((v26.wrapping_add(1_i64)), 1_i64);
                let _ = ((v26.wrapping_add(2_i64)), 0_i64);
                let _ = ((v27.wrapping_add(2_i64)), 1610612768_i64);
                let _ = ((v27.wrapping_add(0_i64)), v26);
                let _ = ((v27.wrapping_add(1_i64)), 0_i64);
                _pc = if (sub_17799b0(&[v24, v27]) != 0_i64) { 57 } else { 58 };
            }
            57 => {
                let _ = sub_172770(&[0_i64, 55_i64, (v25 as i64), 0_i64, 0_i64]);
                _pc = 58;
            }
            58 => {
                let _ = qmemcpy(&[a1, v26, 24_i64]);
                return sub_5946b0(&[v24]);
            }
            59 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=211 | chunks=6
#[allow(dead_code)]
struct Locals669C70 {
    a1: i64,
    a2: i64,
    n: u64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    ptrc: i64,
    src: i64,
    v10: i64,
    v100: i32,
    v101: i8,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: f64,
    v123: i64,
    v124: i64,
    v125: f64,
    v13: i64,
    v130: u64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: u32,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i128,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v153: i128,
    v154: i128,
    v155: i64,
    v156: i64,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i128,
    v161: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: u32,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: u64,
    v36: i64,
    v37: i32,
    v38: i8,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i32,
    v53: i8,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u32,
    v60: i64,
    v61: i64,
    v62: u64,
    v63: u64,
    v64: i64,
    v65: i32,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i8,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: bool,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i128,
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
    v89: i64,
    v9: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: u64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part0(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6695a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6697b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66ace0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v3 = (l.a2 as u64);
            return Some(if (l.a2 == -1_i64) { 1 } else { 17 });
        }
        1 => {
            let _ = sub_66ace0(&[l.v150, (l.a2.wrapping_add(1_i64))]);
            l.v19 = (l.v150.wrapping_add(0_i64));
            l.v2 = ((((((l.v2 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(if ((l.v150.wrapping_add(0_i64)) != -2_i64) { 2 } else { 15 });
        }
        2 => {
            l.v20 = l.a1;
            l.v21 = l.a1;
            l.v22 = ((l.v3 as i64) as u64);
            l.v23 = ((l.v3 as i64).wrapping_add(24_i64));
            return Some(if ((l.v150.wrapping_add(0_i64)) == -1_i64) { 3 } else { 4 });
        }
        3 => {
            l.v39 = (l.v20.wrapping_add(2_i64));
            let _ = qmemcpy(&[l.v148, (l.v150.wrapping_add(1_i64)), 32_i64]);
            let _ = ({ let _ = l.v144; ({ let _ = l.v148; l.v39 }) });
            let _ = sub_6695a0(&[l.v156, l.v144]);
            let _ = sub_5946b0(&[(l.v150.wrapping_add(1_i64))]);
            return Some(11);
        }
        4 => {
            let _ = qmemcpy(&[l.v161, (l.v150.wrapping_add(3_i64)), 56_i64]);
            l.v160 = ((l.v150.wrapping_add(1_i64)) as i128);
            let _ = qmemcpy(&[l.v144, l.v150, 0_i64]);
            let _ = (l.v145, (l.v150.wrapping_add(6_i64)));
            l.v146 = ((l.v150.wrapping_add(8_i64)) as i128);
            let _ = sub_6697b0(&[l.v156, l.v144]);
            return Some(if (l.v19 != 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[(l.v144.wrapping_add(1_i64))]);
            return Some(6);
        }
        6 => {
            return Some(if ((l.v145.wrapping_add(0_i64)) > 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[(l.v145.wrapping_add(1_i64))]);
            return Some(8);
        }
        8 => {
            return Some(if ((l.v144.wrapping_add(3_i64)) != 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = free(&[(l.v144.wrapping_add(4_i64))]);
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v40 = (l.v21.wrapping_add(8_i64));
            return Some(if (l.v40 == (l.v21.wrapping_add(6_i64))) { 12 } else { 13 });
        }
        12 => {
            let _ = sub_18d1d0(&[(l.v21.wrapping_add(6_i64)), l.v26, l.v24, l.v25, l.v27, l.v28]);
            return Some(13);
        }
        13 => {
            l.v41 = (l.v21.wrapping_add(7_i64));
            l.v42 = (32_i64.wrapping_mul(l.v40));
            let _ = ((l.v41.wrapping_add(l.v42)), l.v23);
            let _ = qmemcpy(&[(l.v41.wrapping_add((l.v42.wrapping_add(8_i64)))), l.v156, 24_i64]);
            let _ = ((l.v21.wrapping_add(8_i64)), (l.v40.wrapping_add(1_i64)));
            l._ret = 0_i64;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            l._ret = (l.v2 as i64);
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_66ace0(&[l.v156, (l.a2.wrapping_add(3_i64))]);
            l.v5 = l.v156;
            l.v2 = ((((((l.v2 as i64) >> 8) << 8) | (((if (l.v156 == -2_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u32);
            return Some(if (l.v156 == -2_i64) { 18 } else { 20 });
        }
        18 => {
            l._ret = (l.v2 as i64);
            return None;
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if (l.v156 != -1_i64) { 21 } else { 31 });
        }
        21 => {
            l.v6 = ((l.v2 as i64) as u32);
            l.ptr = (l.v156.wrapping_add(8_i64));
            l.v7 = ((l.v157 as i64) as i128);
            l.v8 = l.v158;
            l.v131 = l.v159;
            l.v9 = l.a1;
            l.v10 = ((l.v3 as i64).wrapping_add(32_i64));
            let _ = sub_6697b0(&[l.v144, l.v156]);
            l.v16 = (l.v9.wrapping_add(8_i64));
            return Some(if (l.v16 == (l.v9.wrapping_add(6_i64))) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_18d1d0(&[(l.v9.wrapping_add(6_i64)), l.v13, l.v11, l.v12, l.v14, l.v15]);
            return Some(23);
        }
        23 => {
            l.v17 = (l.v9.wrapping_add(7_i64));
            l.v18 = (32_i64.wrapping_mul(l.v16));
            let _ = ((l.v17.wrapping_add(l.v18)), l.v10);
            let _ = qmemcpy(&[(l.v17.wrapping_add((l.v18.wrapping_add(8_i64)))), l.v144, 24_i64]);
            let _ = ((l.v9.wrapping_add(8_i64)), (l.v16.wrapping_add(1_i64)));
            return Some(if (l.v5 != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = free(&[l.ptr]);
            return Some(25);
        }
        25 => {
            l.v2 = ((l.v6 as i64) as u32);
            return Some(if ((l.v8.wrapping_sub(1_i64)) <= -3_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = free(&[l.v131]);
            return Some(27);
        }
        27 => {
            return Some(if ((l.v7 as i64) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            let _ = free(&[((l.v7 as i64).wrapping_add(1_i64))]);
            return Some(29);
        }
        29 => {
            l._ret = (l.v2 as i64);
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v154 = ((l.v157 as i64) as i128);
            l.v153 = ((l.v156.wrapping_add(8_i64)) as i128);
            l.ptra = (0_i64.wrapping_add(1_i64));
            l.v136 = l.a1;
            l.v142 = ((l.v2 as i64) as u32);
            return Some(if (((l.v156.wrapping_add(8_i64)) != 5_i64) || ({ let _ = ({ l.v29 = ((l.v153 as i64).wrapping_add(1_i64)); (l.v29 as i64) }); (((l.v153 as i64).wrapping_add(1_i64)) == 0_i64) })) { 32 } else { 35 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v54 = 0_i64;
            return Some(140);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.src = ((l.v3 as i64).wrapping_add(8_i64));
            l.v130 = ((l.v3 as i64) as u64);
            l.n = (((l.v3 as i64).wrapping_add(16_i64)) as u64);
            l.v132 = (l.v154 as i64);
            return Some(36);
        }
        36 => {
            l.v30 = (l.v29.wrapping_add(360_i64));
            l.v123 = l.v29;
            l.v138 = (l.v29.wrapping_add(626_i64));
            l.v31 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v138))));
            l.v32 = -1_i64;
            return Some(37);
        }
        37 => {
            return Some(if (l.v31 == 0_i64) { 38 } else { 44 });
        }
        38 => {
            l.v32 = l.v138;
            return Some(39);
        }
        39 => {
            return Some(if (l.v132 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part1(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(33);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v132 = (l.v132 as i64).wrapping_sub(1_i64) as i64;
            l.v29 = (l.v123.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(632_i64))));
            return Some(36);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v33 = (l.v30.wrapping_add(24_i64));
            l.v34 = ((l.v30.wrapping_add(16_i64)) as u64);
            l.v35 = (((l.v34 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v34 as i64) >= 7_i64) { 45 } else { 46 });
        }
        45 => {
            l.v34 = (7_i64 as u64);
            return Some(46);
        }
        46 => {
            l.v36 = ((l.v35 as i64).wrapping_neg());
            l.v37 = (memcmp(&[0_i64, (l.v30.wrapping_add(8_i64)), (l.v34 as i64)]) as i32);
            return Some(if ((l.v37 as i64) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            l.v36 = (l.v37 as i64);
            return Some(48);
        }
        48 => {
            l.v38 = (((if (l.v36 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v36 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v32 = (l.v32 as i64).wrapping_add(1_i64) as i64;
            l.v31 = (l.v31 as i64).wrapping_sub(24_i64);
            l.v30 = l.v33;
            return Some(if ((l.v38 as i64) == 1_i64) { 37 } else { 49 });
        }
        49 => {
            return Some(if ((l.v38 as i64) != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(39);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v43 = (32_i64.wrapping_mul(l.v32));
            return Some(if ((l.v123.wrapping_add(l.v43)) == 5_i64) { 53 } else { 209 });
        }
        53 => {
            l.v44 = (l.v123.wrapping_add((l.v43.wrapping_add(8_i64))));
            return Some(if (l.v44 != 0_i64) { 54 } else { 208 });
        }
        54 => {
            l.v133 = (l.v123.wrapping_add((l.v43.wrapping_add(16_i64))));
            return Some(55);
        }
        55 => {
            l.v45 = (l.v44.wrapping_add(360_i64));
            l.v123 = l.v44;
            l.v139 = (l.v44.wrapping_add(626_i64));
            l.v46 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v139))));
            l.v47 = -1_i64;
            return Some(56);
        }
        56 => {
            return Some(if (l.v46 == 0_i64) { 57 } else { 63 });
        }
        57 => {
            l.v47 = l.v139;
            return Some(58);
        }
        58 => {
            l.v54 = 0_i64;
            return Some(if (l.v133 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(140);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v133 = (l.v133 as i64).wrapping_sub(1_i64) as i64;
            l.v44 = (l.v123.wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(632_i64))));
            return Some(55);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v48 = (l.v45.wrapping_add(24_i64));
            l.v49 = ((l.v45.wrapping_add(16_i64)) as u64);
            l.v50 = (((l.v49 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v49 as i64) >= 8_i64) { 64 } else { 65 });
        }
        64 => {
            l.v49 = (8_i64 as u64);
            return Some(65);
        }
        65 => {
            l.v51 = ((l.v50 as i64).wrapping_neg());
            l.v52 = (memcmp(&[0_i64, (l.v45.wrapping_add(8_i64)), (l.v49 as i64)]) as i32);
            return Some(if ((l.v52 as i64) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            l.v51 = (l.v52 as i64);
            return Some(67);
        }
        67 => {
            l.v53 = (((if (l.v51 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v51 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as i64;
            l.v46 = (l.v46 as i64).wrapping_sub(24_i64);
            l.v45 = l.v48;
            return Some(if ((l.v53 as i64) == 1_i64) { 56 } else { 68 });
        }
        68 => {
            return Some(if ((l.v53 as i64) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(58);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v55 = (32_i64.wrapping_mul(l.v47));
            return Some(if ((l.v123.wrapping_add(l.v55)) == 5_i64) { 72 } else { 207 });
        }
        72 => {
            l.v56 = (l.v123.wrapping_add(l.v55));
            l.v57 = (l.v123.wrapping_add((l.v55.wrapping_add(8_i64))));
            l.v123 = (l.v123 as i64).wrapping_add(l.v55);
            return Some(if (l.v57 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(109);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v134 = (l.v56.wrapping_add(2_i64));
            return Some(76);
        }
        76 => {
            l.v58 = (l.v57.wrapping_add(180_i64));
            l.ptrb = l.v57;
            l.v140 = (l.v57.wrapping_add(313_i64));
            l.v59 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v140))));
            l.v60 = -1_i64;
            return Some(77);
        }
        77 => {
            return Some(if (l.v59 == 0_i64) { 78 } else { 84 });
        }
        78 => {
            l.v60 = l.v140;
            return Some(79);
        }
        79 => {
            l.v56 = l.v123;
            return Some(if (l.v134 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part2(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(109);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v134 = (l.v134 as i64).wrapping_sub(1_i64) as i64;
            l.v57 = (l.ptrb.wrapping_add(((4_i64.wrapping_mul(l.v60)).wrapping_add(316_i64))));
            return Some(76);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v61 = (l.v58.wrapping_add(12_i64));
            l.v62 = ((l.v58.wrapping_add(2_i64)) as u64);
            l.v63 = (((l.v62 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v62 as i64) >= 3_i64) { 85 } else { 86 });
        }
        85 => {
            l.v62 = (3_i64 as u64);
            return Some(86);
        }
        86 => {
            l.v64 = ((l.v63 as i64).wrapping_neg());
            l.v65 = (memcmp(&[0_i64, (l.v58.wrapping_add(1_i64)), (l.v62 as i64)]) as i32);
            return Some(if ((l.v65 as i64) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            l.v64 = (l.v65 as i64);
            return Some(88);
        }
        88 => {
            l.v69 = (((if (l.v64 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v64 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v60 = (l.v60 as i64).wrapping_add(1_i64) as i64;
            l.v59 = (l.v59 as i64).wrapping_sub(24_i64);
            l.v58 = l.v61;
            return Some(if ((l.v69 as i64) == 1_i64) { 77 } else { 89 });
        }
        89 => {
            return Some(if ((l.v69 as i64) != 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(79);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v70 = (16_i64.wrapping_mul(l.v60));
            l.v56 = l.v123;
            return Some(if ((((l.ptrb.wrapping_add(l.v70)) as u8) as i64) != 3_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(109);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v71 = (l.ptrb.wrapping_add(l.v70));
            l.v54 = (l.ptrb.wrapping_add((l.v70.wrapping_add(12_i64))));
            l.v72 = ((if (l.v54 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v54 < 0_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = sub_16c9a0(&[l.v67, l.v68, l.v66]);
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if (2_i64 != 0_i64) { 99 } else { 163 });
        }
        99 => {
            return Some(if (!((l.v72 as i64) != 0_i64)) { 100 } else { 108 });
        }
        100 => {
            l.v91 = (l.v71.wrapping_add(2_i64));
            l.ptra = sub_308640(&[l.v54, 1_i64]);
            return Some(if (l.ptra == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(205);
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = memcpy(&[l.ptra, l.v91, l.v54]);
            l.v56 = l.v123;
            l.v3 = ((l.v130 as i64) as u64);
            return Some(if (l.v123 == 5_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(110);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(140);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.ptra = (0_i64.wrapping_add(1_i64));
            l.v54 = 0_i64;
            l.v3 = ((l.v130 as i64) as u64);
            return Some(110);
        }
        110 => {
            l.v92 = (l.v56.wrapping_add(1_i64));
            return Some(if (l.v92 == 0_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(140);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v137 = l.v54;
            l.v141 = (l.v56.wrapping_add(2_i64));
            return Some(114);
        }
        114 => {
            l.v93 = (l.v92.wrapping_add(180_i64));
            l.v135 = l.v92;
            l.v151 = (l.v92.wrapping_add(313_i64));
            l.v94 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v151))));
            l.v95 = -1_i64;
            return Some(115);
        }
        115 => {
            return Some(if (l.v94 == 0_i64) { 116 } else { 124 });
        }
        116 => {
            l.v95 = l.v151;
            return Some(117);
        }
        117 => {
            return Some(if (l.v141 != 0_i64) { 118 } else { 120 });
        }
        118 => {
            l.v141 = (l.v141 as i64).wrapping_sub(1_i64) as i64;
            l.v92 = (l.v135.wrapping_add(((4_i64.wrapping_mul(l.v95)).wrapping_add(316_i64))));
            return Some(114);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part3(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6697b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66b9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v3 = ((l.v130 as i64) as u64);
            return Some(122);
        }
        122 => {
            l.v54 = l.v137;
            return Some(140);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v96 = (l.v93.wrapping_add(12_i64));
            l.v97 = ((l.v93.wrapping_add(2_i64)) as u64);
            l.v98 = (((l.v97 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v97 as i64) >= 4_i64) { 125 } else { 126 });
        }
        125 => {
            l.v97 = (4_i64 as u64);
            return Some(126);
        }
        126 => {
            l.v99 = ((l.v98 as i64).wrapping_neg());
            l.v100 = (memcmp(&[0_i64, (l.v93.wrapping_add(1_i64)), (l.v97 as i64)]) as i32);
            return Some(if ((l.v100 as i64) != 0_i64) { 127 } else { 128 });
        }
        127 => {
            l.v99 = (l.v100 as i64);
            return Some(128);
        }
        128 => {
            l.v101 = (((if (l.v99 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v99 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v95 = (l.v95 as i64).wrapping_add(1_i64) as i64;
            l.v94 = (l.v94 as i64).wrapping_sub(24_i64);
            l.v93 = l.v96;
            return Some(if ((l.v101 as i64) == 1_i64) { 115 } else { 129 });
        }
        129 => {
            return Some(if ((l.v101 as i64) != 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(117);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v102 = (16_i64.wrapping_mul(l.v95));
            return Some(if ((((l.v135.wrapping_add(l.v102)) as u8) as i64) != 3_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(121);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v103 = (l.v135.wrapping_add(l.v102));
            l.v3 = ((l.v130 as i64) as u64);
            return Some(if ((l.v135.wrapping_add((l.v102.wrapping_add(12_i64)))) != 6_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(122);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v54 = l.v137;
            return Some(if ((bcmp(&[(l.v103.wrapping_add(2_i64)), 0_i64, 6_i64]) != 0_i64) || (sub_66b9e0(&[l.ptra]) == 0_i64)) { 139 } else { 161 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v73 = malloc(&[8_i64]);
            return Some(if (l.v73 != 0_i64) { 141 } else { 158 });
        }
        141 => {
            l.v74 = l.v73;
            let _ = (l.v73, 8245935277853393225_i64);
            l.v75 = malloc(&[55_i64]);
            return Some(if (l.v75 != 0_i64) { 142 } else { 157 });
        }
        142 => {
            let _ = qmemcpy(&[l.v75, ("the payment service did not open a Stripe Checkout page".as_ptr() as i64), 55_i64]);
            let _ = ((l.v148.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v148.wrapping_add(2_i64)), l.v74);
            let _ = ((l.v148.wrapping_add(3_i64)), 8_i64);
            let _ = ((l.v148.wrapping_add(4_i64)), 55_i64);
            let _ = ((l.v148.wrapping_add(5_i64)), l.v75);
            let _ = ((l.v148.wrapping_add(6_i64)), 55_i64);
            let _ = ((l.v148.wrapping_add(7_i64)), -1_i64);
            let _ = ((((l.v148.wrapping_add(10_i64)) as u16) as i64), 0_i64);
            let _ = ((l.v148.wrapping_add(0_i64)), -1_i64);
            l.v76 = l.v136;
            return Some(if (l.v54 == 0_i64) { 143 } else { 154 });
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v77 = (l.v148.wrapping_add(1_i64));
            l.v124 = (l.v148.wrapping_add(2_i64));
            l.v78 = ((l.v148.wrapping_add(4_i64)) as i128);
            l.v79 = (l.v148.wrapping_add(7_i64));
            l.ptrc = (l.v148.wrapping_add(8_i64));
            l.v80 = l.v76;
            l.v81 = ((l.v3 as i64).wrapping_add(32_i64));
            let _ = sub_6697b0(&[l.v144, (l.v148.wrapping_add(1_i64))]);
            l.v87 = (l.v80.wrapping_add(8_i64));
            return Some(if (l.v87 == (l.v80.wrapping_add(6_i64))) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_18d1d0(&[(l.v80.wrapping_add(6_i64)), l.v84, l.v82, l.v83, l.v85, l.v86]);
            return Some(146);
        }
        146 => {
            l.v88 = (l.v80.wrapping_add(7_i64));
            l.v89 = (32_i64.wrapping_mul(l.v87));
            let _ = ((l.v88.wrapping_add(l.v89)), l.v81);
            let _ = qmemcpy(&[(l.v88.wrapping_add((l.v89.wrapping_add(8_i64)))), l.v144, 24_i64]);
            let _ = ((l.v80.wrapping_add(8_i64)), (l.v87.wrapping_add(1_i64)));
            return Some(if (l.v77 != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = free(&[l.v124]);
            return Some(148);
        }
        148 => {
            l.v2 = ((l.v142 as i64) as u32);
            return Some(if ((l.v79.wrapping_sub(1_i64)) <= -3_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = free(&[l.ptrc]);
            return Some(150);
        }
        150 => {
            return Some(if ((l.v78 as i64) != 0_i64) { 151 } else { 152 });
        }
        151 => {
            let _ = free(&[((l.v78 as i64).wrapping_add(1_i64))]);
            return Some(152);
        }
        152 => {
            let _ = sub_5946b0(&[(l.v153 as i64)]);
            l._ret = (l.v2 as i64);
            return None;
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = free(&[l.ptra]);
            return Some(144);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(159);
        }
        158 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(159);
        }
        159 => {
            let _ = sub_16c973(&[1_i64, 55_i64]);
            return Some(98);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part4(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_618e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_669000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66b520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66bb80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(163);
        }
        162 => {
            return Some(98);
        }
        163 => {
            l.v104 = sub_177ccd0(&[0_i64, 13_i64]);
            let _ = sub_66bb80(&[l.v149, l.v104]);
            return Some(if ((l.v149.wrapping_add(2_i64)) == 0_i64) { 164 } else { 171 });
        }
        164 => {
            let _ = sub_618e70(&[(l.v148.wrapping_add(1_i64)), 0_i64, 8_i64, 0_i64, l.v105, 0_i64, 43_i64]);
            let _ = ((l.v148.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v149.wrapping_add(0_i64)) != 0_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = free(&[(l.v149.wrapping_add(1_i64))]);
            return Some(166);
        }
        166 => {
            l.v3 = ((l.v130 as i64) as u64);
            l.v76 = l.v136;
            return Some(if (l.v137 == 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(144);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(155);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if (sub_177ccd0(&[0_i64, 5_i64]) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            l.v106 = sub_177ccd0(&[0_i64, 9_i64]);
            return Some(174);
        }
        173 => {
            l.v106 = 0_i64;
            return Some(174);
        }
        174 => {
            let _ = sub_66bb80(&[l.v155, l.v106]);
            l.v107 = sub_177ccd0(&[0_i64, 9_i64]);
            l.v54 = (l.v149.wrapping_add(3_i64));
            let _ = sub_66bb80(&[(l.v149.wrapping_add(3_i64)), l.v107]);
            return Some(if ((l.v155.wrapping_add(2_i64)) != 0_i64) { 175 } else { 177 });
        }
        175 => {
            let _ = qmemcpy(&[l.v144, l.v149, 0_i64]);
            let _ = qmemcpy(&[l.v148, l.v149, 48_i64]);
            let _ = ((l.v148.wrapping_add(6_i64)), l.v137);
            let _ = ((l.v148.wrapping_add(7_i64)), l.ptra);
            let _ = ((l.v148.wrapping_add(8_i64)), l.v137);
            let _ = qmemcpy(&[(l.v148.wrapping_add(9_i64)), l.v155, 24_i64]);
            return Some(185);
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = sub_4fa770(&[l.v150, (l.n as i64), 1_i64, 1_i64]);
            l.v108 = (l.v150.wrapping_add(1_i64));
            return Some(if ((((l.v150.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 178 } else { 180 });
        }
        178 => {
            let _ = sub_16c973(&[(l.v150.wrapping_add(1_i64)), (l.v150.wrapping_add(2_i64))]);
            return Some(204);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v109 = (l.v150.wrapping_add(2_i64));
            return Some(if ((l.n as i64) != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = memcpy(&[(l.v150.wrapping_add(2_i64)), l.src, (l.n as i64)]);
            return Some(182);
        }
        182 => {
            let _ = ((l.v144.wrapping_add(2_i64)), (l.v149.wrapping_add(2_i64)));
            let _ = ((l.v144.wrapping_add(5_i64)), (l.v149.wrapping_add(5_i64)));
            let _ = ((l.v144.wrapping_add(3_i64)), (l.v149.wrapping_add(3_i64)));
            let _ = qmemcpy(&[l.v148, l.v149, 48_i64]);
            let _ = ((l.v148.wrapping_add(6_i64)), l.v137);
            let _ = ((l.v148.wrapping_add(7_i64)), l.ptra);
            let _ = ((l.v148.wrapping_add(8_i64)), l.v137);
            let _ = ((l.v148.wrapping_add(9_i64)), l.v108);
            let _ = ((l.v148.wrapping_add(10_i64)), l.v109);
            let _ = ((l.v148.wrapping_add(11_i64)), (l.n as i64));
            return Some(if ((l.v155.wrapping_add(0_i64)) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[(l.v155.wrapping_add(1_i64))]);
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v3 = ((l.v130 as i64) as u64);
            l.v76 = l.v136;
            return Some(if ((l.v148.wrapping_add(0_i64)) == -1_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(144);
        }
        187 => {
            return Some(188);
        }
        188 => {
            let _ = qmemcpy(&[l.v150, l.v148, 0_i64]);
            return Some(if (0_i64 >= 3_i64) { 189 } else { 194 });
        }
        189 => {
            let _ = ((l.v149.wrapping_add(3_i64)), l.v150);
            let _ = ((l.v149.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v145.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v146 as i64), 19_i64);
            let _ = ((l.v147 as i64), 0_i64);
            let _ = (((l.v147 as i64).wrapping_add(1_i64)), (l.v149.wrapping_add(3_i64)));
            let _ = ((l.v144.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(2_i64)), 19_i64);
            let _ = ((l.v144.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(5_i64)), (0_i64.wrapping_add(7_i64)));
            let _ = (((l.v146 as i64).wrapping_add(1_i64)), 1473173782529_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 190 } else { 191 });
        }
        190 => {
            let _ = (0_i64, 0_i64);
            return Some(191);
        }
        191 => {
            l.v111 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 192 } else { 193 });
        }
        192 => {
            l.v111 = 0_i64;
            return Some(193);
        }
        193 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v111, l.v144]); 0_i64 });
            return Some(194);
        }
        194 => {
            l.v112 = l.v136;
            l.v3 = ((l.v150.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v150.wrapping_add(8_i64)) == 0_i64) { 195 } else { 200 });
        }
        195 => {
            l.v114 = 1_i64;
            return Some(196);
        }
        196 => {
            l.v115 = (l.v112.wrapping_add(112_i64));
            return Some(if (l.v115 == (l.v112.wrapping_add(96_i64))) { 197 } else { 198 });
        }
        197 => {
            let _ = sub_224400(&[(l.v112.wrapping_add(96_i64))]);
            return Some(198);
        }
        198 => {
            l.v116 = (l.v112.wrapping_add(104_i64));
            l.v117 = (3_i64.wrapping_mul(l.v115));
            let _ = ((l.v116.wrapping_add((8_i64.wrapping_mul(l.v117)))), (l.v3 as i64));
            let _ = ((l.v116.wrapping_add(((8_i64.wrapping_mul(l.v117)).wrapping_add(8_i64)))), l.v114);
            let _ = ((l.v116.wrapping_add(((8_i64.wrapping_mul(l.v117)).wrapping_add(16_i64)))), (l.v3 as i64));
            let _ = ((l.v112.wrapping_add(112_i64)), (l.v115.wrapping_add(1_i64)));
            l.v118 = ((l.v130 as i64).wrapping_add(32_i64));
            l.v125 = ((l.v136.wrapping_add(1_i64)) as f64);
            l.v147 = ((l.v150.wrapping_add(10_i64)) as i128);
            l.v146 = ((l.v150.wrapping_add(8_i64)) as i128);
            let _ = (l.v145, (l.v150.wrapping_add(6_i64)));
            let _ = qmemcpy(&[l.v144, l.v150, 0_i64]);
            let _ = sub_669000(&[(l.v112.wrapping_add(120_i64))]);
            let _ = ((l.v112.wrapping_add(200_i64)), (l.v147 as i64));
            let _ = ((l.v112.wrapping_add(184_i64)), (l.v146 as i64));
            l.v119 = (l.v144 as i128);
            l.v120 = ((l.v144.wrapping_add(2_i64)) as i128);
            l.v121 = ((l.v144.wrapping_add(4_i64)) as i128);
            let _ = ((l.v112.wrapping_add(168_i64)), l.v145);
            let _ = ((l.v112.wrapping_add(152_i64)), (l.v121 as i64));
            let _ = ((l.v112.wrapping_add(136_i64)), (l.v120 as i64));
            let _ = ((l.v112.wrapping_add(120_i64)), (l.v119 as i64));
            let _ = ((l.v112.wrapping_add(216_i64)), l.v118);
            let _ = ((l.v112.wrapping_add(224_i64)), (l.v125 as i64));
            let _ = ((l.v112.wrapping_add(232_i64)), ((l.v125 as i64).wrapping_add(((2000.0_f64).to_bits() as i64))));
            let _ = ((l.v112.wrapping_add(248_i64)), 0_i64);
            let _ = sub_66b520(&[l.v112, 1_i64]);
            let _ = sub_5946b0(&[(l.v153 as i64)]);
            l._ret = (l.v142 as i64);
            return None;
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x669c70 | source=crates/kr-app/src/play/iopay.rs:? | blocks=200..211
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_669c70_part5(l: &mut Locals669C70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_66aca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v54 = (l.v150.wrapping_add(7_i64));
            l.v113 = malloc(&[(l.v150.wrapping_add(8_i64))]);
            return Some(if (l.v113 != 0_i64) { 201 } else { 203 });
        }
        201 => {
            l.v114 = l.v113;
            let _ = memcpy(&[l.v113, l.v54, (l.v3 as i64)]);
            return Some(196);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            let _ = sub_16c973(&[1_i64, (l.v3 as i64)]);
            return Some(205);
        }
        205 => {
            l.v122 = (sub_16c973(&[1_i64, l.v54]) as f64);
            l._ret = sub_66aca0(&[(l.v122 as i64)]);
            return None;
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v54 = 0_i64;
            return Some(140);
        }
        210 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x669c70 | size=4140B | source=crates/kr-app/src/play/iopay.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_669c70(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = Locals669C70 {
        a1,
        a2,
        n: 0_u64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        ptrc: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i8,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0.0_f64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0.0_f64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u32,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u32,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i32,
        v38: 0_i8,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i32,
        v53: 0_i8,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u32,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i8,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: false,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i128,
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
        v89: 0_i64,
        v9: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_669c70_part0(&mut l, _pc),
            1 => sub_669c70_part1(&mut l, _pc),
            2 => sub_669c70_part2(&mut l, _pc),
            3 => sub_669c70_part3(&mut l, _pc),
            4 => sub_669c70_part4(&mut l, _pc),
            5 => sub_669c70_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x66aca0 | size=61B | source=crates/kr-app/src/play/iopay.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_66aca0(mut a1: i64) {
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_668f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a1 == -1_i64) { 1 } else { 5 };
            }
            1 => {
                v2 = (a1.wrapping_add(8_i64));
                _pc = if (_InterlockedDecrement64(&[v2]) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = sub_668f90(&[v2]);
                _pc = 4;
            }
            4 => {
                _pc = 11;
            }
            5 => {
                _pc = if (a1 != 0_i64) { 6 } else { 7 };
            }
            6 => {
                v1 = a1;
                let _ = free(&[(a1.wrapping_add(8_i64))]);
                a1 = v1;
                _pc = 7;
            }
            7 => {
                v2 = (a1.wrapping_add(24_i64));
                _pc = if (_InterlockedDecrement64(&[v2]) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 3;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x66ace0 | size=458B | source=crates/kr-app/src/play/iopay.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_66ace0(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a2.wrapping_add(16_i64));
                _pc = if (_InterlockedCompareExchange(&[(a2.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                v8 = a1;
                v9 = a2;
                let _ = sub_220730(&[(a2.wrapping_add(16_i64))]);
                a2 = v9;
                a1 = v8;
                _pc = 2;
            }
            2 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 3 } else { 11 };
            }
            3 => {
                v3 = (a2.wrapping_add(20_i64));
                _pc = if ((a2.wrapping_add(20_i64)) != 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 19;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = ((a1.wrapping_add(4_i64)), (a2.wrapping_add(88_i64)));
                v5 = ((a2.wrapping_add(24_i64)) as i128);
                v6 = ((a2.wrapping_add(40_i64)) as i128);
                v7 = ((a2.wrapping_add(56_i64)) as i128);
                let _ = ((a1.wrapping_add(3_i64)), (a2.wrapping_add(72_i64)));
                let _ = ((a1.wrapping_add(2_i64)), (v7 as i64));
                let _ = ((a1.wrapping_add(1_i64)), (v6 as i64));
                let _ = (a1, (v5 as i64));
                let _ = ((a2.wrapping_add(24_i64)), -2_i64);
                _pc = 7;
            }
            7 => {
                _pc = if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[a1]) == 0_i64)) { 8 } else { 9 };
            }
            8 => {
                let _ = (v3, 1_i64);
                _pc = 9;
            }
            9 => {
                _pc = 29;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v10 = a1;
                v11 = a2;
                v12 = (sub_220540(&[a1]) as i8);
                v13 = v11;
                v3 = (v11.wrapping_add(20_i64));
                _pc = if ((v13.wrapping_add(20_i64)) != 0_i64) { 12 } else { 25 };
            }
            12 => {
                a1 = v10;
                _pc = if ((v12 as i64) == 0_i64) { 13 } else { 18 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                result = _InterlockedExchange(&[v2, 0_i64]);
                _pc = if (result == 2_i64) { 15 } else { 16 };
            }
            15 => {
                v14 = a1;
                result = syscall(&[202_i64, v2, 129_i64, 1_i64]);
                a1 = v14;
                _pc = 16;
            }
            16 => {
                let _ = (a1, -2_i64);
                return result;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 20 } else { 23 };
            }
            20 => {
                v15 = a1;
                v16 = (sub_220540(&[a1]) as i8);
                a1 = v15;
                _pc = if ((v16 as i64) == 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = (v3, 1_i64);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 14;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = ((v10.wrapping_add(4_i64)), (v13.wrapping_add(88_i64)));
                v17 = ((v13.wrapping_add(24_i64)) as i128);
                v18 = ((v13.wrapping_add(40_i64)) as i128);
                v19 = ((v13.wrapping_add(56_i64)) as i128);
                let _ = ((v10.wrapping_add(3_i64)), (v13.wrapping_add(72_i64)));
                let _ = ((v10.wrapping_add(2_i64)), (v19 as i64));
                let _ = ((v10.wrapping_add(1_i64)), (v18 as i64));
                let _ = (v10, (v17 as i64));
                let _ = ((v13.wrapping_add(24_i64)), -2_i64);
                _pc = if ((v12 as i64) != 0_i64) { 26 } else { 28 };
            }
            26 => {
                _pc = 7;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                result = _InterlockedExchange(&[v2, 0_i64]);
                _pc = if (result == 2_i64) { 30 } else { 32 };
            }
            30 => {
                return syscall(&[202_i64, v2, 129_i64, 1_i64]);
            }
            31 => {
                _pc = 32;
            }
            32 => {
                return result;
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
