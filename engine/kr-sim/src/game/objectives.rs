// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/objectives.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1038f10 | source=crates/kr-sim/src/game/objectives.rs:393 | blocks=147 | chunks=4
#[allow(dead_code)]
struct Locals1038F10 {
    _qword_: i64,
    _qword__2: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    a6: i64,
    a7: i64,
    a8: u8,
    a9: i64,
    v10: i64,
    v12: i64,
    v13: i64,
    v14: u32,
    v15: u32,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: u64,
    v21: i64,
    v22: bool,
    v23: u32,
    v24: i64,
    v25: i64,
    v26: f64,
    v27: i64,
    v28: u64,
    v29: f64,
    v30: u64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: bool,
    v36: u8,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i8,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i8,
    v47: i64,
    v48: f64,
    v50: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v9: u64,
}

// split-helper 1/4 | addr=0x1038f10 | source=crates/kr-sim/src/game/objectives.rs:393 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1038f10_part0(l: &mut Locals1038F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64]); 0_i64 });
            let _ = (0_i64, 0_i64);
            return Some(if (l.a2 != 0_i64) { 1 } else { 146 });
        }
        1 => {
            l.v10 = (l.a2.wrapping_shl((7_i64 as u32)));
            return Some(if ((l.a6 & 1_i64) != 0_i64) { 2 } else { 4 });
        }
        2 => {
            l.v56 = l.a7;
            l.v46 = (1_i64 as i8);
            return Some(114);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v47 = (l.a1.wrapping_add(l.v10));
            l.v12 = (l.a1.wrapping_add(128_i64));
            l.v13 = (l.a2.wrapping_shl((7_i64 as u32)));
            return Some(5);
        }
        5 => {
            return Some(if ((a4(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_sub(40_i64))]); 0_i64 })]) & 1_i64) == 0_i64) { 6 } else { 10 });
        }
        6 => {
            l.v12 = (l.v12 as i64).wrapping_add(128_i64);
            l.v13 = (l.v13 as i64).wrapping_sub(128_i64);
            return Some(if (l.v13 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            l.v46 = (0_i64 as i8);
            return Some(114);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(5);
        }
        10 => {
            l.v15 = ((l.v14 as i64) as u32);
            l.v16 = malloc(&[0_i64]);
            return Some(if (l.v16 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(145);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v21 = l.v16;
            let _ = (l.v16, (l.v15 as i64));
            l.v53 = 4_i64;
            l.v54 = l.v16;
            l.v55 = 1_i64;
            return Some(if (l.v12 == l.v47) { 14 } else { 18 });
        }
        14 => {
            l.v43 = 4_i64;
            l.v9 = (1_i64 as u64);
            l.v26 = ((1_i64.wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(82);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(105);
        }
        18 => {
            l.v9 = (1_i64 as u64);
            return Some(19);
        }
        19 => {
            l.v12 = (l.v12 as i64).wrapping_add(128_i64);
            return Some(20);
        }
        20 => {
            return Some(if ((a4(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_sub(40_i64))]); 0_i64 })]) & 1_i64) == 0_i64) { 21 } else { 28 });
        }
        21 => {
            l.v22 = ((if (l.v12 == l.v47) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v12 = (l.v12 as i64).wrapping_add(128_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 22 } else { 27 });
        }
        22 => {
            l.v43 = l.v53;
            l.v21 = l.v54;
            return Some(if ((l.v9 as i64) >= 2_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(32);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(101);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(20);
        }
        28 => {
            l.v23 = ((l.v17 as i64) as u32);
            return Some(if ((l.v9 as i64) == l.v53) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_1c9350(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = l.v54;
            return Some(30);
        }
        30 => {
            let _ = ((l.v21.wrapping_add(0_i64)), (l.v23 as i64));
            l.v55 = (l.v9 as i64);
            return Some(if (l.v12 != l.v47) { 19 } else { 31 });
        }
        31 => {
            l.v43 = l.v53;
            l.v21 = l.v54;
            return Some(32);
        }
        32 => {
            l.v18 = ((l.a1.wrapping_sub(128_i64)) as u64);
            l.v24 = l.v10;
            return Some(33);
        }
        33 => {
            return Some(if (l.v24 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(101);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v17 = (((l.v18 as i64).wrapping_add(128_i64)) as u64);
            l.v24 = (l.v24 as i64).wrapping_sub(128_i64);
            l.v22 = ((if (((l.v18 as i64).wrapping_add(248_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v18 = ((l.v18 as i64).wrapping_add(128_i64) as u64);
            return Some(if ((l.v22 as i64) != 0_i64) { 33 } else { 37 });
        }
        37 => {
            l.v25 = ((l.v17 as i64).wrapping_add(88_i64));
            l.v17 = (((l.v9 as i64) & 3_i64) as u64);
            return Some(if (((l.v9 as i64).wrapping_sub(1_i64)) < 3_i64) { 38 } else { 40 });
        }
        38 => {
            l.v18 = (0_i64 as u64);
            return Some(56);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x1038f10 | source=crates/kr-sim/src/game/objectives.rs:393 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1038f10_part1(l: &mut Locals1038F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v20 = (((l.v9 as i64) & -4_i64) as u64);
            l.v18 = (0_i64 as u64);
            return Some(41);
        }
        41 => {
            return Some(if ((l.v21.wrapping_add((l.v18 as i64))) == l.v25) { 42 } else { 44 });
        }
        42 => {
            return Some(63);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v21.wrapping_add(((l.v18 as i64).wrapping_add(1_i64)))) == l.v25) { 45 } else { 47 });
        }
        45 => {
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as u64;
            return Some(63);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((l.v21.wrapping_add(((l.v18 as i64).wrapping_add(2_i64)))) == l.v25) { 48 } else { 50 });
        }
        48 => {
            l.v18 = ((l.v18 as i64).wrapping_add(2_i64) as u64);
            return Some(63);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.v21.wrapping_add(((l.v18 as i64).wrapping_add(3_i64)))) == l.v25) { 51 } else { 53 });
        }
        51 => {
            l.v18 = ((l.v18 as i64).wrapping_add(3_i64) as u64);
            return Some(63);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v18 = ((l.v18 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v20 as i64) != (l.v18 as i64)) { 41 } else { 54 });
        }
        54 => {
            return Some(if (((l.v9 as i64) & 3_i64) != 0_i64) { 55 } else { 100 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if ((l.v21.wrapping_add((l.v18 as i64))) != l.v25) { 58 } else { 62 });
        }
        58 => {
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((((l.v17 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(101);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(57);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v17 = (((l.v18 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v18 as i64).wrapping_add(1_i64)) >= (l.v9 as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(72);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v20 = (((l.v9 as i64).wrapping_sub(2_i64)) as u64);
            l.v19 = ((l.v18 as i64) as u64);
            return Some(if ((((l.v18 as i64).wrapping_sub((l.v9 as i64))) & 1_i64) == 0_i64) { 67 } else { 70 });
        }
        67 => {
            l.v44 = (l.v21.wrapping_add(((l.v18 as i64).wrapping_add(1_i64))));
            l.v19 = ((l.v18 as i64) as u64);
            return Some(if (l.v44 != l.v25) { 68 } else { 69 });
        }
        68 => {
            let _ = ((l.v21.wrapping_add((l.v18 as i64))), l.v44);
            l.v19 = (((l.v18 as i64).wrapping_add(1_i64)) as u64);
            return Some(69);
        }
        69 => {
            l.v17 = (((l.v18 as i64).wrapping_add(2_i64)) as u64);
            return Some(70);
        }
        70 => {
            l.v22 = ((if ((l.v20 as i64) == (l.v18 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v18 = ((l.v19 as i64) as u64);
            return Some(if ((l.v22 as i64) != 0_i64) { 71 } else { 84 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.v18 as i64) == 0_i64) { 73 } else { 78 });
        }
        73 => {
            l.v46 = (0_i64 as i8);
            return Some(if (l.v43 == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(114);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(142);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v9 = ((l.v18 as i64) as u64);
            l.v26 = (((l.v18 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if (__readfsbyte(&[4294965424_i64]) != 1_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(106);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x1038f10 | source=crates/kr-sim/src/game/objectives.rs:393 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1038f10_part2(l: &mut Locals1038F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v27 = __readfsqword(&[4294965408_i64]);
            l.v28 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(107);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v18 = ((l.v19 as i64) as u64);
            return Some(85);
        }
        85 => {
            return Some(if true { 86 } else { 99 });
        }
        86 => {
            l.v45 = (l.v21.wrapping_add((l.v17 as i64)));
            return Some(if (l.v45 == l.v25) { 87 } else { 91 });
        }
        87 => {
            l.v20 = ((l.v21.wrapping_add(((l.v17 as i64).wrapping_add(1_i64)))) as u64);
            return Some(if ((l.v20 as i64) != l.v25) { 88 } else { 90 });
        }
        88 => {
            return Some(93);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(95);
        }
        91 => {
            let _ = ((l.v21.wrapping_add(0_i64)), l.v45);
            l.v20 = ((l.v21.wrapping_add(((l.v17 as i64).wrapping_add(1_i64)))) as u64);
            return Some(if ((l.v20 as i64) != l.v25) { 92 } else { 94 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = ((l.v21.wrapping_add(0_i64)), (l.v20 as i64));
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v17 = ((l.v17 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((l.v9 as i64) == (l.v17 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(72);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(85);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v26 = (((l.v9 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(82);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v48 = ((l.v26 as i64) as f64);
            l.v27 = sub_a6f8f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v26 = ((l.v48 as i64) as f64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(107);
        }
        107 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v28 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v27 ^ ((l.v27.wrapping_shl((23_i64 as u32))) ^ ((l.v28 as i64) ^ (((l.v28 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v27 ^ (l.v27.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v29 = ((sub_1fa22b0(&[(({ let _ = (0_i64, [((l.v26 as i64).wrapping_add(((1.0_f64).to_bits() as i64)))]); 0_i64 }).wrapping_mul(((((l.v28 as i64).wrapping_add(l.v27)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]).wrapping_add(((0.0_f64).to_bits() as i64))) as f64);
            l.v30 = (0_i64 as u64);
            return Some(if ((l.v29 as i64) >= ((0.0_f64).to_bits() as i64)) { 108 } else { 109 });
        }
        108 => {
            l.v30 = ((l.v29 as i64) as u64);
            return Some(109);
        }
        109 => {
            l.v31 = (-1_i64 as u64);
            return Some(if ((l.v29 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v31 = ((l.v30 as i64) as u64);
            return Some(111);
        }
        111 => {
            return Some(if ((l.v31 as i64) < (l.v9 as i64)) { 112 } else { 144 });
        }
        112 => {
            l.v56 = (l.v21.wrapping_add((l.v31 as i64)));
            l.v46 = (1_i64 as i8);
            return Some(if (l.v43 == 0_i64) { 113 } else { 141 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v32 = (l.a1.wrapping_add(121_i64));
            l.v50 = (l.a1.wrapping_add(48_i64));
            l.v33 = 0_i64;
            l.v34 = l.v10;
            return Some(115);
        }
        115 => {
            return Some(if true { 116 } else { 140 });
        }
        116 => {
            l.v41 = (((l.v46 as i64) & (if ((l.v32.wrapping_add((l.v33.wrapping_sub(33_i64)))) == l.v56) { 1_i64 } else { 0_i64 })) as i8);
            l.v42 = (((l.v41 as i64) | (l.a8 as i64)) as i8);
            let _ = ((l.v32.wrapping_add((l.v33.wrapping_sub(1_i64)))), ((l.v41 as i64) | (l.a8 as i64)));
            return Some(if ((l.v41 as i64) != 0_i64) { 117 } else { 121 });
        }
        117 => {
            return Some(if (l.a6 == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(123);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x1038f10 | source=crates/kr-sim/src/game/objectives.rs:393 | blocks=120..147
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1038f10_part3(l: &mut Locals1038F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(132);
        }
        121 => {
            return Some(if (((l.a8 as i64) | (if (l.a6 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 122 } else { 128 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = sub_b749a0(&[(0_i64.wrapping_add(l.v33))]);
            let _ = ((l.v32.wrapping_add((l.v33.wrapping_sub(73_i64)))), -9223372036854775808_i64);
            let _ = ((l.v32.wrapping_add((l.v33.wrapping_sub(121_i64)))), 0_i64);
            let _ = ((l.v32.wrapping_add((l.v33.wrapping_sub(25_i64)))), 0_i64);
            l.v36 = (0_i64 as u8);
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v32.wrapping_add((l.v33.wrapping_sub(1_i64)))) != 1_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(134);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(133);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v36 = (0_i64 as u8);
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v42 as i64) == 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(134);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v35 = ((if ((l.v32.wrapping_add((l.v33.wrapping_sub(25_i64)))) >= ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v36 = (1_i64 as u8);
            return Some(134);
        }
        134 => {
            let _ = ((l.v32.wrapping_add(l.v33)), (l.v35 as i64));
            let _ = v57(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v32.wrapping_add((l.v33.wrapping_sub(33_i64))))]); 0_i64 }), 0_i64]);
            l.v37 = (l.v32.wrapping_add((l.v33.wrapping_sub(33_i64))));
            l.v38 = (l.a9.wrapping_add(2_i64));
            return Some(if (l.v38 == l.a9) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_1ca6a0(&[0_i64]);
            return Some(136);
        }
        136 => {
            l.v39 = (l.a9.wrapping_add(1_i64));
            l.v40 = (896_i64.wrapping_mul(l.v38));
            let _ = ((l.v39.wrapping_add(l.v40)), 79_i64);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(8_i64)))), l.v37);
            let _ = ((l.a9.wrapping_add(2_i64)), (l.v38.wrapping_add(1_i64)));
            l.v33 = (l.v33 as i64).wrapping_add(128_i64);
            return Some(if (l.v34 == l.v33) { 137 } else { 139 });
        }
        137 => {
            return None;
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(115);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = free(&[0_i64]);
            return Some(114);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(146);
        }
        146 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1038f10 | size=1423B | source=crates/kr-sim/src/game/objectives.rs:393
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1038f10(mut a1: i64, mut a2: i64, mut a3: i64, mut _qword_: i64, mut _qword__2: i64, mut a6: i64, mut a7: i64, mut a8: u8, mut a9: i64) {
    let mut l = Locals1038F10 {
        _qword_,
        _qword__2,
        a1,
        a2,
        a3,
        a6,
        a7,
        a8,
        a9,
        v10: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u32,
        v15: 0_u32,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_i64,
        v22: false,
        v23: 0_u32,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0.0_f64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: false,
        v36: 0_u8,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i8,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i8,
        v47: 0_i64,
        v48: 0.0_f64,
        v50: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1038f10_part0(&mut l, _pc),
            1 => sub_1038f10_part1(&mut l, _pc),
            2 => sub_1038f10_part2(&mut l, _pc),
            3 => sub_1038f10_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x10566d0 | size=23533B | source=crates/kr-sim/src/game/objectives.rs:393
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_10566d0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i64, mut a5: u64, mut a6: i64, mut a7: i128, mut a8: i128, mut a9: f64, mut a10: f64, mut a11: f64, mut a12: f64, mut a13: f64) -> i64 {
    let mut v100: i64 = 0_i64;
    let mut v101: f64 = 0.0_f64;
    let mut v102: f64 = 0.0_f64;
    let mut v103: f64 = 0.0_f64;
    let mut v104: u64 = 0_u64;
    let mut v105: f64 = 0.0_f64;
    let mut v106: f64 = 0.0_f64;
    let mut v107: f64 = 0.0_f64;
    let mut v108: f64 = 0.0_f64;
    let mut v109: f64 = 0.0_f64;
    let mut v110: f64 = 0.0_f64;
    let mut v111: i64 = 0_i64;
    let mut v112: u64 = 0_u64;
    let mut v113: i64 = 0_i64;
    let mut v114: u64 = 0_u64;
    let mut v115: f64 = 0.0_f64;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i128 = 0_i128;
    let mut v119: i128 = 0_i128;
    let mut v120: i128 = 0_i128;
    let mut v121: i128 = 0_i128;
    let mut v122: i64 = 0_i64;
    let mut v123: i64 = 0_i64;
    let mut v124: i64 = 0_i64;
    let mut v125: i64 = 0_i64;
    let mut v126: f64 = 0.0_f64;
    let mut v127: i64 = 0_i64;
    let mut v128: i64 = 0_i64;
    let mut v129: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v130: i32 = 0_i32;
    let mut v131: i64 = 0_i64;
    let mut v132: i64 = 0_i64;
    let mut v133: u64 = 0_u64;
    let mut v134: i64 = 0_i64;
    let mut v135: i64 = 0_i64;
    let mut v136: i8 = 0_i8;
    let mut v137: i32 = 0_i32;
    let mut v138: i64 = 0_i64;
    let mut v139: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v140: u64 = 0_u64;
    let mut v141: i8 = 0_i8;
    let mut v142: i32 = 0_i32;
    let mut v143: i64 = 0_i64;
    let mut v144: i64 = 0_i64;
    let mut v145: i64 = 0_i64;
    let mut v146: i64 = 0_i64;
    let mut v147: u64 = 0_u64;
    let mut v148: i64 = 0_i64;
    let mut v149: i8 = 0_i8;
    let mut v15: u64 = 0_u64;
    let mut v150: u64 = 0_u64;
    let mut v151: i32 = 0_i32;
    let mut v152: i32 = 0_i32;
    let mut v153: i64 = 0_i64;
    let mut v154: i8 = 0_i8;
    let mut v155: i8 = 0_i8;
    let mut v156: i64 = 0_i64;
    let mut v157: i64 = 0_i64;
    let mut v158: i64 = 0_i64;
    let mut v159: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v160: i8 = 0_i8;
    let mut v161: i32 = 0_i32;
    let mut v162: i32 = 0_i32;
    let mut v163: i64 = 0_i64;
    let mut v164: i64 = 0_i64;
    let mut v165: i64 = 0_i64;
    let mut v166: i64 = 0_i64;
    let mut v167: i64 = 0_i64;
    let mut v168: u64 = 0_u64;
    let mut v169: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v170: i64 = 0_i64;
    let mut v171: f64 = 0.0_f64;
    let mut v172: i64 = 0_i64;
    let mut v173: i64 = 0_i64;
    let mut v174: i64 = 0_i64;
    let mut v175: i64 = 0_i64;
    let mut v176: i64 = 0_i64;
    let mut v177: i64 = 0_i64;
    let mut v178: i64 = 0_i64;
    let mut v179: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v180: i64 = 0_i64;
    let mut v181: i64 = 0_i64;
    let mut v182: i64 = 0_i64;
    let mut v183: i64 = 0_i64;
    let mut v184: i64 = 0_i64;
    let mut v185: i64 = 0_i64;
    let mut v186: i64 = 0_i64;
    let mut v187: u64 = 0_u64;
    let mut v188: i64 = 0_i64;
    let mut v189: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v190: i64 = 0_i64;
    let mut v191: i64 = 0_i64;
    let mut v192: u64 = 0_u64;
    let mut v193: f64 = 0.0_f64;
    let mut v194: i64 = 0_i64;
    let mut v195: i64 = 0_i64;
    let mut v196: i64 = 0_i64;
    let mut v197: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: i64 = 0_i64;
    let mut v35: u64 = 0_u64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: i64 = 0_i64;
    let mut v38: u64 = 0_u64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: i8 = 0_i8;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: i64 = 0_i64;
    let mut v48: u64 = 0_u64;
    let mut v49: f64 = 0.0_f64;
    let mut v50: f64 = 0.0_f64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: f64 = 0.0_f64;
    let mut v53: f64 = 0.0_f64;
    let mut v54: f64 = 0.0_f64;
    let mut v55: f64 = 0.0_f64;
    let mut v56: f64 = 0.0_f64;
    let mut v57: f64 = 0.0_f64;
    let mut v58: f64 = 0.0_f64;
    let mut v59: f64 = 0.0_f64;
    let mut v60: f64 = 0.0_f64;
    let mut v61: i64 = 0_i64;
    let mut v62: u64 = 0_u64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: u64 = 0_u64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: u64 = 0_u64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: u64 = 0_u64;
    let mut v74: i64 = 0_i64;
    let mut v75: u64 = 0_u64;
    let mut v76: f64 = 0.0_f64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: u32 = 0_u32;
    let mut v83: u64 = 0_u64;
    let mut v84: i8 = 0_i8;
    let mut v85: f64 = 0.0_f64;
    let mut v86: f64 = 0.0_f64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: u64 = 0_u64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    0_i64
}

// split-locals | addr=0x1036830 | source=crates/kr-sim/src/game/objectives.rs:476 | blocks=76 | chunks=2
#[allow(dead_code)]
struct Locals1036830 {
    a1: i64,
    a10: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: u8,
    a9: i64,
    result: i64,
    v12: i64,
    v13: i64,
    v15: i128,
    v16: i32,
    v17: u32,
    v18: u32,
    v19: u64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i64,
    v25: i128,
    v26: i128,
    v28: i64,
    v29: u64,
    v31: i64,
    v32: i128,
    v33: i128,
    v34: i64,
    v35: u64,
    v36: i128,
    v38: i64,
    v39: i128,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u8,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u32,
    _ret: i64,
}

// split-helper 1/2 | addr=0x1036830 | source=crates/kr-sim/src/game/objectives.rs:476 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1036830_part0(l: &mut Locals1036830, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1041af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v12 = (l.a1.wrapping_add(629_i64));
            l.v13 = (l.a1.wrapping_add(630_i64));
            l.result = 0_i64;
            l.v16 = (l.result as i32);
            l.v48 = ((l.v17 as i64) as u32);
            return Some(if ((l.a1.wrapping_add(44_i64)) != 0_i64) { 1 } else { 21 });
        }
        1 => {
            l.v18 = (l.result as u32);
            l.v19 = (sub_5891a0(&[(0_i64.wrapping_add(45_i64)), (0_i64.wrapping_add(46_i64)), 0_i64]) as u64);
            l.v21 = (l.a1.wrapping_add(41_i64));
            l.v22 = (l.a1.wrapping_add(42_i64));
            l.v23 = (_mm_cvtsi32_si128(&[((l.v19 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v15 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v23 as i64), (l.v23 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v24 = 0_i64;
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 11 });
        }
        3 => {
            l.result = (l.v22 & (l.v19 as i64));
            l.v26 = (_mm_loadu_si128(&[(l.v21.wrapping_add(l.result))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v26 as i64), (l.v15 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(11);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v16 = ((l.v18 as i64) as i32);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v26 as i64), -1_i64])]) != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(22);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v19 = ((l.v24.wrapping_add((l.result.wrapping_add(16_i64)))) as u64);
            l.v24 = (l.v24 as i64).wrapping_add(16_i64);
            return Some(2);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if true { 13 } else { 20 });
        }
        13 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v28 = (-96_i64.wrapping_mul((l.v22 & (l.result.wrapping_add(0_i64)))));
            return Some(if (l.a2 == (l.v21.wrapping_add((l.v28.wrapping_sub(96_i64))))) { 14 } else { 16 });
        }
        14 => {
            return Some(20);
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(7);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(12);
        }
        20 => {
            return Some(48);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v16 as i64) != 1_i64) { 23 } else { 25 });
        }
        23 => {
            l._ret = l.result;
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v18 = (1_i64 as u32);
            let _ = sub_1041af0(&[0_i64]);
            return Some(if ((l.a1.wrapping_add(44_i64)) == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(28);
        }
        28 => {
            l.v29 = (sub_5891a0(&[(0_i64.wrapping_add(45_i64)), (0_i64.wrapping_add(46_i64)), 0_i64]) as u64);
            l.v21 = (l.a1.wrapping_add(41_i64));
            l.v31 = (l.a1.wrapping_add(42_i64));
            l.v32 = (_mm_cvtsi32_si128(&[((l.v29 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v33 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v32 as i64), (l.v32 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v34 = 0_i64;
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(29);
        }
        29 => {
            return Some(if true { 30 } else { 38 });
        }
        30 => {
            l.v35 = ((l.v31 & (l.v29 as i64)) as u64);
            l.v36 = (_mm_loadu_si128(&[(l.v21.wrapping_add((l.v35 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v36 as i64), (l.v33 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(38);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v36 as i64), -1_i64])]) != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(27);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v29 = ((l.v34.wrapping_add(((l.v35 as i64).wrapping_add(16_i64)))) as u64);
            l.v34 = (l.v34 as i64).wrapping_add(16_i64);
            return Some(29);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 47 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x1036830 | source=crates/kr-sim/src/game/objectives.rs:476 | blocks=40..76
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1036830_part1(l: &mut Locals1036830, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v28 = (-96_i64.wrapping_mul((l.v31 & ((l.v35 as i64).wrapping_add(0_i64)))));
            return Some(if (l.a2 == (l.v21.wrapping_add((l.v28.wrapping_sub(96_i64))))) { 41 } else { 43 });
        }
        41 => {
            return Some(47);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(34);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(39);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v38 = (l.v28.wrapping_add(l.v21));
            let _ = ((l.v39 as i64), (l.a7 as i64));
            return Some(if ((l.a10 & 1_i64) == 0_i64) { 49 } else { 58 });
        }
        49 => {
            l.v40 = 0_i64;
            return Some(if ((l.a3 & 1_i64) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            l.v40 = l.a4;
            return Some(51);
        }
        51 => {
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), 9221120237041090560_i64);
            return Some(if (l.v40 >= 0_i64) { 52 } else { 57 });
        }
        52 => {
            l.v41 = (l.a1.wrapping_add(509_i64));
            return Some(if (l.v40 < (l.v41.wrapping_add(32_i64))) { 53 } else { 56 });
        }
        53 => {
            l.v42 = (l.v41.wrapping_add(24_i64));
            l.v43 = (2696_i64.wrapping_mul(l.v40));
            return Some(if ((l.v42.wrapping_add((l.v43.wrapping_add(160_i64)))) == 1_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), (l.v43.wrapping_add((l.v42.wrapping_add(168_i64)))));
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v44 = ((l.a8 as i64) as u8);
            let _ = ((l.v38.wrapping_sub(16_i64)), ((l.v39 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v18 as i64) & 1_i64) == 0_i64) { 59 } else { 65 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v45 = l.a5;
            return Some(if (l.a5 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(72);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(70);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if (l.a9 != 0_i64) { 66 } else { 68 });
        }
        66 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a9.wrapping_add(8_i64))]); 0_i64 }); ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a9.wrapping_add(16_i64))]); 0_i64 }); ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a9.wrapping_add(24_i64))]); 0_i64 }) }) }) }) }) }) });
            l.v44 = ((l.a8 as i64) as u8);
            l.v39 = (_mm_loadu_si128(&[l.a9]) as i128);
            l.v25 = (_mm_loadu_si128(&[(l.a9.wrapping_add(16_i64))]) as i128);
            let _ = ((l.v38.wrapping_sub(40_i64)), (l.v25 as i64));
            let _ = ((l.v38.wrapping_sub(56_i64)), (l.v39 as i64));
            return Some(60);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if (l.a5 != 0_i64) { 69 } else { 71 });
        }
        69 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) });
            l.v44 = ((l.a8 as i64) as u8);
            l.v45 = l.a5;
            let _ = ((l.v38.wrapping_sub(56_i64)), 0_i64);
            return Some(70);
        }
        70 => {
            let _ = ((l.v38.wrapping_sub(72_i64)), l.v45);
            let _ = ((l.v38.wrapping_sub(64_i64)), l.a6);
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = ((l.v38.wrapping_sub(88_i64)), l.a3);
            let _ = ((l.v38.wrapping_sub(80_i64)), l.a4);
            let _ = ((l.v38.wrapping_sub(8_i64)), (l.v44 as i64));
            let _ = ({ let _ = 0_i64; ({ let _ = l.a2; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) });
            l.v46 = (l.a1.wrapping_add(571_i64));
            return Some(if (l.v46 == (l.a1.wrapping_add(569_i64))) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_1ca6a0(&[(0_i64.wrapping_add(569_i64))]);
            return Some(74);
        }
        74 => {
            l.result = (l.a1.wrapping_add(570_i64));
            l.v47 = (896_i64.wrapping_mul(l.v46));
            let _ = ((l.result.wrapping_add(l.v47)), 80_i64);
            let _ = ((l.result.wrapping_add((l.v47.wrapping_add(8_i64)))), l.a2);
            let _ = ((l.a1.wrapping_add(571_i64)), (l.v46.wrapping_add(1_i64)));
            l._ret = l.result;
            return None;
        }
        75 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1036830 | size=938B | source=crates/kr-sim/src/game/objectives.rs:476
// attributed_module=kr_sim::game::objectives | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/objectives.rs:476 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1036830(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: u8, mut a9: i64, mut a10: i64) -> i64 {
    let mut l = Locals1036830 {
        a1,
        a10,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        result: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v15: 0_i128,
        v16: 0_i32,
        v17: 0_u32,
        v18: 0_u32,
        v19: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i128,
        v28: 0_i64,
        v29: 0_u64,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i128,
        v38: 0_i64,
        v39: 0_i128,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u8,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1036830_part0(&mut l, _pc),
            1 => sub_1036830_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x103ebf0 | size=523B | source=crates/kr-sim/src/game/objectives.rs:543
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_103ebf0(mut a1: i64, mut a2: i32, mut a3: i64, mut a4: i8, mut a5: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v5: u64 = 0_u64;
    let mut v6: i8 = 0_i8;
    let mut v7: i32 = 0_i32;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc6930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = ((a1.wrapping_add(144_i64)) as u64);
                _pc = if ((v5 as i64) != 0_i64) { 1 } else { 12 };
            }
            1 => {
                v6 = ((a4 as i64) as i8);
                v7 = ((a2 as i64) as i32);
                v8 = ((v5 as i64).wrapping_neg());
                v9 = (((v5 as i64).wrapping_sub(1_i64)) as u64);
                v10 = ((88_i64.wrapping_mul((v5 as i64))).wrapping_add(((a1.wrapping_add(136_i64)).wrapping_sub(88_i64))));
                _pc = 2;
            }
            2 => {
                _pc = if ((v9 as i64) >= (v5 as i64)) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                _pc = if ((((v6 as i64) != 0_i64) || (sub_fc6930(&[0_i64, 0_i64]) != 0_i64)) && ((v10.wrapping_add(20_i64)) == (v7 as i64))) { 5 } else { 10 };
            }
            5 => {
                v13 = v10;
                v25 = ((v10.wrapping_add(18_i64)) as i128);
                v24 = ((v10.wrapping_add(14_i64)) as i128);
                v23 = ((v10.wrapping_add(10_i64)) as i128);
                v22 = ((v10.wrapping_add(6_i64)) as i128);
                v21 = ((v10.wrapping_add(2_i64)) as i128);
                let _ = memmove(&[0_i64, (0_i64.wrapping_add(22_i64)), (0_i64.wrapping_mul((v8.wrapping_add(0_i64))))]);
                let _ = ((a1.wrapping_add(144_i64)), (v5 as i64));
                _pc = if (v13 == -2_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
                _pc = 7;
            }
            7 => {
                v14 = a5;
                v15 = (a5.wrapping_add(2_i64));
                _pc = if (v15 == a5) { 8 } else { 9 };
            }
            8 => {
                let _ = sub_1ca6a0(&[0_i64]);
                v14 = a5;
                _pc = 9;
            }
            9 => {
                v11 = (v14.wrapping_add(1_i64));
                v12 = (896_i64.wrapping_mul(v15));
                let _ = ((v11.wrapping_add(v12)), 10_i64);
                let _ = ((v11.wrapping_add((v12.wrapping_add(8_i64)))), v13);
                let _ = ((v11.wrapping_add((v12.wrapping_add(16_i64)))), (v21 as i64));
                let _ = ((v11.wrapping_add((v12.wrapping_add(32_i64)))), (v22 as i64));
                let _ = ((v11.wrapping_add((v12.wrapping_add(48_i64)))), (v23 as i64));
                let _ = ((v11.wrapping_add((v12.wrapping_add(64_i64)))), (v24 as i64));
                let _ = ((v11.wrapping_add((v12.wrapping_add(80_i64)))), (v25 as i64));
                v7 = ((a2 as i64) as i32);
                let _ = ((v11.wrapping_add((v12.wrapping_add(88_i64)))), (a2 as i64));
                let _ = ((v11.wrapping_add((v12.wrapping_add(92_i64)))), 0_i64);
                let _ = ((v14.wrapping_add(2_i64)), (v15.wrapping_add(1_i64)));
                v6 = ((a4 as i64) as i8);
                _pc = 10;
            }
            10 => {
                v9 = (v9 as i64).wrapping_sub(1_i64) as u64;
                v10 = (v10 as i64).wrapping_sub(22_i64);
                v8 = (v8 as i64).wrapping_add(1_i64) as i64;
                _pc = if (v8 != 0_i64) { 2 } else { 11 };
            }
            11 => {
                _pc = 12;
            }
            12 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
