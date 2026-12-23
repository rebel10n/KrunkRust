// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/spectate.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8089f0 | source=crates/kr-app/src/play/spectate.rs:89 | blocks=109 | chunks=3
#[allow(dead_code)]
struct Locals8089F0 {
    a1: i64,
    a2: i32,
    i: i64,
    result: i64,
    v10: i8,
    v11: i64,
    v12: f64,
    v13: f64,
    v14: f64,
    v15: f64,
    v16: f64,
    v17: f64,
    v18: f64,
    v19: f64,
    v2: f64,
    v20: f64,
    v21: f64,
    v22: f64,
    v23: f64,
    v24: f64,
    v25: i64,
    v26: u64,
    v27: u8,
    v28: i64,
    v29: u64,
    v3: f64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: u64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: i128,
    v40: u64,
    v41: i128,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: bool,
    v47: i64,
    v48: u64,
    v49: bool,
    v50: i64,
    v51: i8,
    v52: u64,
    v53: u64,
    v54: i64,
    v55: u8,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: bool,
    v6: i64,
    v60: i64,
    v61: i32,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: i64,
    v66: f64,
    v67: f64,
    v68: f64,
    v69: f64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x8089f0 | source=crates/kr-app/src/play/spectate.rs:89 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8089f0_part0(l: &mut Locals8089F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v61 = ((l.a2 as i64) as i32);
            return Some(if (0_i64 >= 3_i64) { 1 } else { 6 });
        }
        1 => {
            let _ = ((l.v65.wrapping_add(0_i64)), (l.v61 as i64));
            let _ = ((l.v65.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v65.wrapping_add(2_i64)), (l.a1.wrapping_add(50968_i64)));
            let _ = ((l.v65.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v65.wrapping_add(4_i64)), (l.a1.wrapping_add(54440_i64)));
            let _ = ((l.v65.wrapping_add(5_i64)), 0_i64);
            l.v72 = 3_i64;
            l.v73 = 0_i64;
            l.v74 = 22_i64;
            l.v76 = 0_i64;
            l.v77 = l.v65;
            l.v66 = (((0.0_f64).to_bits() as i64) as f64);
            l.v67 = (0_i64 as f64);
            let _ = ((l.v68 as i64), 22_i64);
            l.v69 = (((0.0_f64).to_bits() as i64) as f64);
            l.v70 = 0_i64;
            l.v71 = 34_i64;
            l.v75 = 545460846593_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = (0_i64, 0_i64);
            return Some(3);
        }
        3 => {
            l.v6 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 4 } else { 5 });
        }
        4 => {
            l.v6 = 0_i64;
            return Some(5);
        }
        5 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v6, (l.v66 as i64)]); 0_i64 });
            return Some(6);
        }
        6 => {
            l.result = (l.a1.wrapping_add(43480_i64));
            return Some(if (l.result != 0_i64) { 7 } else { 107 });
        }
        7 => {
            l.v9 = (l.v61 as i64);
            l.v10 = ((l.a1.wrapping_add(54489_i64)) as i8);
            return Some(if ((l.v61 as i64) != 0_i64) { 8 } else { 98 });
        }
        8 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 9 } else { 57 });
        }
        9 => {
            return Some(if ((l.a1.wrapping_add(38448_i64)) != 0_i64) { 10 } else { 11 });
        }
        10 => {
            l.v11 = (l.a1.wrapping_add(38456_i64));
            return Some(12);
        }
        11 => {
            l.v11 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v30 = (l.a1.wrapping_add(43480_i64));
            return Some(if ((l.v30 != 0_i64) && ((l.v30.wrapping_add(124_i64)) != 0_i64)) { 13 } else { 53 });
        }
        13 => {
            l.v32 = l.v30;
            l.v33 = (sub_5891a0(&[(l.v30.wrapping_add(125_i64)), (l.v30.wrapping_add(126_i64)), l.v11]) as u64);
            l.v35 = (l.v32.wrapping_add(121_i64));
            l.v36 = (l.v32.wrapping_add(122_i64));
            l.v37 = (_mm_cvtsi32_si128(&[((l.v33 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v38 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v37 as i64), (l.v37 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 24 });
        }
        15 => {
            l.v40 = ((l.v36 & (l.v33 as i64)) as u64);
            l.v41 = (_mm_loadu_si128(&[(l.v35.wrapping_add((l.v40 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v41 as i64), (l.v38 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 17 } else { 19 });
        }
        16 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(14);
        }
        17 => {
            return Some(24);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v31 = (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v41 as i64), -1_i64])]) as u64);
            return Some(if ((l.v31 as i64) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(54);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v33 = ((l.i.wrapping_add(((l.v40 as i64).wrapping_add(16_i64)))) as u64);
            return Some(14);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if true { 26 } else { 33 });
        }
        26 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v36 & ((l.v40 as i64).wrapping_add(0_i64))))));
            l.v43 = (l.v35.wrapping_sub(0_i64));
            return Some(if (l.v11 == (l.v35.wrapping_sub((0_i64.wrapping_sub(32_i64))))) { 27 } else { 29 });
        }
        27 => {
            return Some(33);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v44 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v44 = ((((((l.v44 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v44 as i64));
            return Some(if ((l.v44 as i64) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(20);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(25);
        }
        33 => {
            l.v53 = ((l.v43.wrapping_sub(8_i64)) as u64);
            l.v54 = (l.a1.wrapping_add(54456_i64));
            l.v55 = (((l.a1.wrapping_add(54440_i64)) & (if ((l.a1.wrapping_add(54448_i64)) == l.v11) { 1_i64 } else { 0_i64 })) as u8);
            l.v31 = (0_i64 as u64);
            return Some(if (l.v54 > 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v31 = ((l.a1.wrapping_add(54456_i64)) as u64);
            return Some(35);
        }
        35 => {
            return Some(if ((l.v55 as i64) == 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v31 = (0_i64 as u64);
            return Some(37);
        }
        37 => {
            l.v56 = -1_i64;
            return Some(38);
        }
        38 => {
            return Some(if ((l.v53 as i64) != 0_i64) { 39 } else { 52 });
        }
        39 => {
            l.v46 = ((if ((l.v9.wrapping_add((l.v31 as i64))) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v57 = (l.v9.wrapping_add((l.v31 as i64)));
            l.v58 = (l.v57 as u64);
            return Some(if ((l.v46 as i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x8089f0 | source=crates/kr-app/src/play/spectate.rs:89 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8089f0_part1(l: &mut Locals8089F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            l.v58 = (((l.v53 as i64).wrapping_sub(1_i64)) as u64);
            return Some(41);
        }
        41 => {
            l.v49 = ((if (l.v57 < (l.v53 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v31 = ((l.v58 as i64) as u64);
            return Some(if (!((l.v49 as i64) != 0_i64)) { 42 } else { 43 });
        }
        42 => {
            l.v31 = (0_i64 as u64);
            return Some(43);
        }
        43 => {
            return Some(if ((l.v31 as i64) >= (l.v53 as i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_172658(&[(l.v31 as i64), (l.v53 as i64), 0_i64]);
            return Some(45);
        }
        45 => {
            return Some(if (((l.v43.wrapping_sub(16_i64)).wrapping_add(((792_i64.wrapping_mul((l.v31 as i64))).wrapping_add(718_i64)))) != 0_i64) { 46 } else { 51 });
        }
        46 => {
            l.v59 = ((if ((l.v31 as i64) == l.v54) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v60 = 1_i64;
            return Some(if (((l.v59 as i64) & (l.v55 as i64)) == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(55);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(104);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(38);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v60 = 0_i64;
            return Some(55);
        }
        55 => {
            let _ = ((l.a1.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54408_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31776_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31768_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31760_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31752_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54440_i64)), l.v60);
            let _ = ((l.a1.wrapping_add(54448_i64)), l.v11);
            let _ = ((l.a1.wrapping_add(54456_i64)), (l.v31 as i64));
            let _ = ((l.a1.wrapping_add(54490_i64)), 0_i64);
            return Some(104);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v26 = ((l.a1.wrapping_add(42664_i64)) as u64);
            l.v27 = ((l.a1.wrapping_add(50968_i64)) as u8);
            return Some(if ((l.v26 as i64) != 0_i64) { 58 } else { 89 });
        }
        58 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 59 } else { 66 });
        }
        59 => {
            l.v8 = (l.a1.wrapping_add(42656_i64));
            l.v28 = 0_i64;
            l.v29 = (0_i64 as u64);
            return Some(60);
        }
        60 => {
            return Some(if ((l.v8.wrapping_add((l.v28.wrapping_add(4528_i64)))) != (l.a1.wrapping_add(50972_i64))) { 61 } else { 65 });
        }
        61 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as u64;
            l.v28 = (l.v28 as i64).wrapping_add(4616_i64);
            return Some(if ((4616_i64.wrapping_mul((l.v26 as i64))) == l.v28) { 62 } else { 64 });
        }
        62 => {
            return Some(67);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(60);
        }
        65 => {
            return Some(68);
        }
        66 => {
            l.v8 = (l.a1.wrapping_add(42656_i64));
            return Some(67);
        }
        67 => {
            l.v29 = (0_i64 as u64);
            return Some(68);
        }
        68 => {
            l.v45 = 0_i64;
            return Some(69);
        }
        69 => {
            return Some(if true { 70 } else { 85 });
        }
        70 => {
            l.v46 = ((if (((l.v61 as i64).wrapping_add((l.v29 as i64))) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v47 = ((l.v61 as i64).wrapping_add((l.v29 as i64)));
            l.v48 = (l.v47 as u64);
            return Some(if ((l.v46 as i64) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            l.v48 = (((l.v26 as i64).wrapping_sub(1_i64)) as u64);
            return Some(72);
        }
        72 => {
            l.v49 = ((if (l.v47 < (l.v26 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v29 = ((l.v48 as i64) as u64);
            return Some(if (!((l.v49 as i64) != 0_i64)) { 73 } else { 74 });
        }
        73 => {
            l.v29 = (0_i64 as u64);
            return Some(74);
        }
        74 => {
            return Some(if ((l.v29 as i64) >= (l.v26 as i64)) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_172658(&[(l.v29 as i64), (l.v26 as i64), 0_i64]);
            return Some(76);
        }
        76 => {
            return Some(if ((l.v8.wrapping_add(((4616_i64.wrapping_mul((l.v29 as i64))).wrapping_add(4550_i64)))) != 0_i64) { 77 } else { 81 });
        }
        77 => {
            l.v50 = (l.v8.wrapping_add((4616_i64.wrapping_mul((l.v29 as i64)))));
            return Some(if (((l.v50.wrapping_add(4547_i64)) & ((l.a1.wrapping_add(42544_i64)).wrapping_add(1863_i64))) == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(85);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x8089f0 | source=crates/kr-app/src/play/spectate.rs:89 | blocks=80..109
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8089f0_part2(l: &mut Locals8089F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af7e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if ((l.v26 as i64) == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(69);
        }
        85 => {
            l.v8 = (((((l.v8 as i64) >> 32) << 32) | (((l.v50.wrapping_add(4528_i64)) as u32) as i64)));
            return Some(if (((if (l.v8 == (l.a1.wrapping_add(50972_i64))) { 1_i64 } else { 0_i64 }) & (l.v27 as i64)) != 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(104);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v51 = (1_i64 as i8);
            return Some(94);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if ((l.v27 as i64) == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(104);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v51 = (0_i64 as i8);
            return Some(94);
        }
        94 => {
            let _ = ((l.a1.wrapping_add(54440_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54408_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31776_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31768_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31760_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31752_i64)), 0_i64);
            return Some(if ((l.v51 as i64) != 0_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = ((l.a1.wrapping_add(50968_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(50972_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(54490_i64)), 0_i64);
            let _ = ((l.v3 as i64), l.v8);
            let _ = ((l.v2 as i64), (l.v8.wrapping_shr((31_i64 as u32))));
            let _ = ((l.v65.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[l.v65]);
            l.v52 = (-9223372036854775806_i64 as u64);
            return Some(97);
        }
        96 => {
            let _ = ((l.v52 as i64), ((-0.0_f64).to_bits() as i64));
            let _ = ((l.a1.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54490_i64)), 0_i64);
            return Some(97);
        }
        97 => {
            l.v25 = (0_i64.wrapping_add(l.a1));
            l.v67 = ((l.v52 as i64) as f64);
            l.v68 = ((l.v2 as i64) as f64);
            l.v69 = ((l.v3 as i64) as f64);
            return Some(103);
        }
        98 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = ((l.a1.wrapping_add(51032_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(51048_i64)), 0_i64);
            return Some(100);
        }
        100 => {
            let _ = ((l.a1.wrapping_add(54489_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54440_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54408_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(54424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31776_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31768_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31760_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(31752_i64)), 0_i64);
            l.v12 = (((0.0_f64).to_bits() as i64) as f64);
            l.v13 = (((0.0_f64).to_bits() as i64) as f64);
            l.v14 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.a1.wrapping_add(51112_i64)) == 0_i64) { 101 } else { 102 });
        }
        101 => {
            l.v14 = ((l.a1.wrapping_add(51008_i64)) as f64);
            l.v13 = ((l.a1.wrapping_add(51016_i64)) as f64);
            l.v12 = ((l.a1.wrapping_add(51024_i64)) as f64);
            return Some(102);
        }
        102 => {
            l.v62 = ((l.v14 as i64) as f64);
            l.v63 = ((l.v13 as i64) as f64);
            l.v64 = ((l.v12 as i64) as f64);
            let _ = sub_af7e60(&[(l.v66 as i64), (l.a1.wrapping_add(51008_i64))]);
            l.v15 = ((l.a1.wrapping_add(51064_i64)) as f64);
            l.v16 = ((l.a1.wrapping_add(51080_i64)) as f64);
            l.v17 = ((((l.v16 as i64).wrapping_mul((l.v68 as i64))).wrapping_add((((l.a1.wrapping_add(51072_i64)).wrapping_mul((l.v67 as i64))).wrapping_add(((l.v15 as i64).wrapping_mul((l.v66 as i64))))))) as f64);
            l.v18 = (((l.v17 as i64).wrapping_add((l.v17 as i64))) as f64);
            l.v19 = ((l.v69 as i64) as f64);
            l.v20 = ((((l.v19 as i64).wrapping_mul((l.v19 as i64))).wrapping_sub((((l.v68 as i64).wrapping_mul((l.v68 as i64))).wrapping_add((((l.v67 as i64).wrapping_mul((l.v67 as i64))).wrapping_add(((l.v66 as i64).wrapping_mul((l.v66 as i64))))))))) as f64);
            l.v21 = (((l.v19 as i64).wrapping_add((l.v19 as i64))) as f64);
            l.v22 = ((((((l.v16 as i64).wrapping_mul((l.v67 as i64))).wrapping_sub(((l.a1.wrapping_add(51072_i64)).wrapping_mul((l.v68 as i64))))).wrapping_mul((l.v21 as i64))).wrapping_add((((l.v66 as i64).wrapping_mul((l.v18 as i64))).wrapping_add((((l.v15 as i64).wrapping_mul((l.v20 as i64))).wrapping_add((l.v62 as i64))))))) as f64);
            l.v23 = ((((((l.v68 as i64).wrapping_mul((l.v15 as i64))).wrapping_sub(((l.v16 as i64).wrapping_mul((l.v66 as i64))))).wrapping_mul((l.v21 as i64))).wrapping_add((((l.v67 as i64).wrapping_mul((l.v18 as i64))).wrapping_add((((l.a1.wrapping_add(51072_i64)).wrapping_mul((l.v20 as i64))).wrapping_add((l.v63 as i64))))))) as f64);
            l.v24 = ((((l.v21 as i64).wrapping_mul((((l.a1.wrapping_add(51072_i64)).wrapping_mul((l.v66 as i64))).wrapping_sub(((l.v15 as i64).wrapping_mul((l.v67 as i64))))))).wrapping_add((((l.v18 as i64).wrapping_mul((l.v68 as i64))).wrapping_add((((l.v20 as i64).wrapping_mul((l.v16 as i64))).wrapping_add((l.v64 as i64))))))) as f64);
            let _ = ((l.a1.wrapping_add(51008_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(51016_i64)), (l.v23 as i64));
            let _ = ((l.a1.wrapping_add(51024_i64)), (l.v24 as i64));
            let _ = ((l.a1.wrapping_add(51064_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(51080_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(51096_i64)), 0_i64);
            l.v25 = (0_i64.wrapping_add(l.a1));
            l.v67 = (0_i64 as f64);
            return Some(103);
        }
        103 => {
            let _ = ((l.v66 as i64), 17_i64);
            let _ = sub_b47780(&[l.v25, (l.v66 as i64)]);
            return Some(104);
        }
        104 => {
            let _ = ((l.a1.wrapping_add(51000_i64)), (l.a1.wrapping_add(54489_i64)));
            l.result = _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.a1.wrapping_add(48_i64))]), 0_i64])]);
            return Some(if (l.result != 65535_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = ((l.a1.wrapping_add(6320_i64)), 1065353216_i64);
            let _ = ((l.a1.wrapping_add(6332_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.a1.wrapping_add(6328_i64))])]));
            let _ = ((l.a1.wrapping_add(2044_i64)), 0_i64);
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l._ret = l.result;
            return None;
        }
        108 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8089f0 | size=1993B | source=crates/kr-app/src/play/spectate.rs:89
// attributed_module=kr_app::play::spectate | attr_crate=kr-app | attr_source=crates/kr-app/src/play/spectate.rs:67 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8089f0(mut a1: i64, mut a2: i32) -> i64 {
    let mut l = Locals8089F0 {
        a1,
        a2,
        i: 0_i64,
        result: 0_i64,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0.0_f64,
        v13: 0.0_f64,
        v14: 0.0_f64,
        v15: 0.0_f64,
        v16: 0.0_f64,
        v17: 0.0_f64,
        v18: 0.0_f64,
        v19: 0.0_f64,
        v2: 0.0_f64,
        v20: 0.0_f64,
        v21: 0.0_f64,
        v22: 0.0_f64,
        v23: 0.0_f64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_u8,
        v28: 0_i64,
        v29: 0_u64,
        v3: 0.0_f64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i128,
        v40: 0_u64,
        v41: 0_i128,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: false,
        v47: 0_i64,
        v48: 0_u64,
        v49: false,
        v50: 0_i64,
        v51: 0_i8,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_u8,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: false,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0_i64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0.0_f64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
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
            0 => sub_8089f0_part0(&mut l, _pc),
            1 => sub_8089f0_part1(&mut l, _pc),
            2 => sub_8089f0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
