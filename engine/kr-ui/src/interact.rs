// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/interact.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x11caf70 | size=8602B | source=crates/kr-ui/src/interact.rs:228 | panic_locs=11
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:228 | confidence=high
pub fn sub_11caf70() {
    todo!()
}

// split-locals | addr=0x12f5770 | source=crates/kr-ui/src/interact.rs:317 | blocks=134 | chunks=4
#[allow(dead_code)]
struct Locals12F5770 {
    a1: i64,
    a2: i32,
    a3: i64,
    a4: i8,
    a5: i8,
    a6: i64,
    a7: i64,
    v11: i64,
    v12: i64,
    v13: u8,
    v14: u8,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: u8,
    v21: i32,
    v22: i64,
    v23: u64,
    v24: i64,
    v25: u64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: i8,
    v30: u32,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: bool,
    v39: i64,
    v40: u8,
    v41: u8,
    v42: bool,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: u64,
    v50: i64,
    v51: i32,
    v52: i64,
    v56: i64,
    v57: i64,
    v59: i64,
    v60: i8,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: u64,
    v65: i64,
    v66: i128,
    v67: i64,
    v68: i32,
    v69: i32,
    v70: i32,
    v71: i8,
    v72: i32,
    v73: i8,
    v74: i16,
    v8: u64,
    v9: u64,
}

// split-helper 1/4 | addr=0x12f5770 | source=crates/kr-ui/src/interact.rs:317 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5770_part0(l: &mut Locals12F5770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v8 = (((l.a2 as i64) & 16777215_i64) as u64);
            l.v9 = ((l.a1.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v9 as i64) <= (l.v8 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v11 = (l.a1.wrapping_add(3080_i64));
            l.v12 = (2184_i64.wrapping_mul((l.v8 as i64)));
            l.v13 = ((l.v11.wrapping_add(((2184_i64.wrapping_mul((l.v8 as i64))).wrapping_add(1863_i64)))) as u8);
            l.v14 = (24_i64 as u8);
            return Some(if (((l.v13 as i64).wrapping_add(64_i64)) < 24_i64) { 3 } else { 4 });
        }
        3 => {
            l.v14 = (((l.v13 as i64).wrapping_add(64_i64)) as u8);
            return Some(4);
        }
        4 => {
            return Some(if ((l.v13 as i64) < 216_i64) { 5 } else { 6 });
        }
        5 => {
            l.v15 = ((l.v14 as i64) as u64);
            return Some(7);
        }
        6 => {
            l.v15 = ((l.v11.wrapping_add((l.v12.wrapping_add(1848_i64)))) as u64);
            return Some(7);
        }
        7 => {
            l.v16 = (l.v11.wrapping_add((l.v12.wrapping_add(1840_i64))));
            l.v17 = (l.a3.wrapping_add(1_i64));
            l.v18 = ((l.a3.wrapping_add(2_i64)) as u64);
            l.v52 = l.a1;
            return Some(if ((l.v15 as i64) == (l.v18 as i64)) { 8 } else { 14 });
        }
        8 => {
            l.v19 = (l.v11.wrapping_add((l.v12.wrapping_add(1840_i64))));
            l.v20 = ((l.v13 as i64) as u8);
            return Some(if ((l.v13 as i64) >= 216_i64) { 9 } else { 10 });
        }
        9 => {
            l.v19 = l.v16;
            return Some(10);
        }
        10 => {
            l.v21 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v16 = (l.v11.wrapping_add((l.v12.wrapping_add(1840_i64))));
            l.a1 = l.v52;
            l.v13 = ((l.v20 as i64) as u8);
            return Some(if ((l.v21 as i64) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v29 = (0_i64 as i8);
            l.v30 = ((l.a2 as i64) as u32);
            return Some(87);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v22 = (l.v12.wrapping_add(l.v11));
            l.v57 = l.a3;
            return Some(if ((l.v18 as i64) < 25_i64) { 15 } else { 41 });
        }
        15 => {
            l.v23 = ((((l.v18 as i64).wrapping_shl((56_i64 as u32))) | -4611686018427387904_i64) as u64);
            return Some(if ((l.v18 as i64) > 15_i64) { 16 } else { 23 });
        }
        16 => {
            return Some(if ((l.v18 as i64) == 16_i64) { 17 } else { 18 });
        }
        17 => {
            l.v24 = 0_i64;
            return Some(19);
        }
        18 => {
            l.v24 = ((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v18 as i64))) as u32)));
            return Some(19);
        }
        19 => {
            l.v25 = (l.v17 as u64);
            l.v26 = (l.v17.wrapping_add(1_i64));
            return Some(if ((l.v18 as i64) == 24_i64) { 20 } else { 21 });
        }
        20 => {
            l.v23 = (0_i64 as u64);
            return Some(21);
        }
        21 => {
            l.v23 = (((l.v23 as i64) | l.v24) as u64);
            return Some(44);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if ((l.v18 as i64) > 7_i64) { 24 } else { 29 });
        }
        24 => {
            l.v25 = (l.v17 as u64);
            return Some(if ((l.v18 as i64) != 8_i64) { 25 } else { 27 });
        }
        25 => {
            l.v26 = ((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v18 as i64))) as u32)));
            return Some(44);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(35);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.v18 as i64) <= 3_i64) { 30 } else { 38 });
        }
        30 => {
            return Some(if ((l.v18 as i64) <= 1_i64) { 31 } else { 37 });
        }
        31 => {
            return Some(if ((l.v18 as i64) != 1_i64) { 32 } else { 34 });
        }
        32 => {
            l.v26 = 0_i64;
            l.v25 = (0_i64 as u64);
            return Some(44);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v25 = (l.v17 as u64);
            return Some(35);
        }
        35 => {
            l.v26 = 0_i64;
            return Some(44);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v27 = (((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v18 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v28 = l.v17;
            return Some(39);
        }
        38 => {
            l.v27 = (((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v18 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v28 = l.v17;
            return Some(39);
        }
        39 => {
            l.v25 = ((l.v28 | (l.v27 as i64)) as u64);
            return Some(35);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x12f5770 | source=crates/kr-ui/src/interact.rs:317 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5770_part1(l: &mut Locals12F5770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1720b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dd903 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v56 = l.v16;
            l.v33 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v33 == 0_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(43);
        }
        43 => {
            l.v25 = (l.v33 as u64);
            l.v23 = ((l.v34 as i64) as u64);
            l.v13 = ((l.v22.wrapping_add(1863_i64)) as u8);
            l.v26 = (l.v18 as i64);
            l.a1 = l.v52;
            l.v16 = l.v56;
            return Some(44);
        }
        44 => {
            return Some(if ((l.v13 as i64) == 216_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = free(&[0_i64]);
            l.a1 = l.v52;
            return Some(46);
        }
        46 => {
            let _ = ((l.v22.wrapping_add(1840_i64)), (l.v25 as i64));
            let _ = ((l.v22.wrapping_add(1848_i64)), l.v26);
            let _ = ((l.v22.wrapping_add(1856_i64)), (l.v23 as i64));
            l.v30 = ((l.a2 as i64) as u32);
            return Some(if (0_i64 != 0_i64) { 47 } else { 82 });
        }
        47 => {
            let _ = sub_1dd903(&[0_i64]);
            l.a1 = l.v52;
            l.a3 = l.v57;
            return Some(if ((l.v22.wrapping_add(2152_i64)) == 0_i64) { 48 } else { 81 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if (0_i64 != 0_i64) { 50 } else { 54 });
        }
        50 => {
            let _ = sub_1dd903(&[0_i64]);
            l.a1 = l.v52;
            l.v31 = ((l.v22.wrapping_add(2008_i64)) as u64);
            return Some(if ((l.v31 as i64) >= 3_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(56);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(59);
        }
        54 => {
            l.v31 = ((l.v22.wrapping_add(2008_i64)) as u64);
            return Some(if ((l.v31 as i64) >= 3_i64) { 55 } else { 58 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v32 = (l.v22.wrapping_add(1944_i64));
            l.v31 = ((l.v22.wrapping_add(1952_i64)) as u64);
            return Some(60);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v32 = (l.v22.wrapping_add(1944_i64));
            return Some(60);
        }
        60 => {
            l.v35 = (l.v32.wrapping_sub(32_i64));
            l.v36 = (32_i64.wrapping_mul((l.v31 as i64)));
            return Some(61);
        }
        61 => {
            return Some(if (l.v36 != 0_i64) { 62 } else { 80 });
        }
        62 => {
            l.v37 = (l.v35.wrapping_add(32_i64));
            l.v36 = (l.v36 as i64).wrapping_sub(32_i64);
            l.v38 = ((if ((l.v35.wrapping_add(32_i64)) == DWORD1(&[0_i64])) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v35 = (l.v35 as i64).wrapping_add(32_i64);
            return Some(if ((l.v38 as i64) != 0_i64) { 63 } else { 79 });
        }
        63 => {
            l.v39 = (l.v37.wrapping_add(8_i64));
            l.v40 = ((l.v37.wrapping_add(31_i64)) as u8);
            l.v41 = (24_i64 as u8);
            return Some(if (((l.v40 as i64).wrapping_add(64_i64)) < 24_i64) { 64 } else { 65 });
        }
        64 => {
            l.v41 = (((l.v40 as i64).wrapping_add(64_i64)) as u8);
            return Some(65);
        }
        65 => {
            l.v42 = ((if ((l.v40 as i64) < 216_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v40 as i64) >= 216_i64) { 66 } else { 67 });
        }
        66 => {
            l.v39 = (l.v37.wrapping_add(8_i64));
            return Some(67);
        }
        67 => {
            l.v43 = (l.v41 as i64);
            return Some(if (!((l.v42 as i64) != 0_i64)) { 68 } else { 69 });
        }
        68 => {
            l.v43 = (l.v37.wrapping_add(16_i64));
            return Some(69);
        }
        69 => {
            return Some(if ((l.v39 != 0_i64) && (l.v43 == 5_i64)) { 70 } else { 77 });
        }
        70 => {
            l.v44 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.a1 = l.v52;
            return Some(if ((l.v44 as i64) == 0_i64) { 71 } else { 76 });
        }
        71 => {
            l.v45 = (l.v22.wrapping_add(2120_i64));
            return Some(if (l.v45 == 0_i64) { 72 } else { 75 });
        }
        72 => {
            l.v45 = malloc(&[0_i64]);
            return Some(if (l.v45 == 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(74);
        }
        74 => {
            let _ = ((l.v45.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(10_i64)), 0_i64);
            let _ = (l.v45, 0_i64);
            let _ = ((l.v45.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(31_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(39_i64)), -64_i64);
            let _ = ((l.v45.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(27_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(136_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(151_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(39_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(47_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(216_i64)), -1_i64);
            let _ = ((l.v45.wrapping_add(225_i64)), 0_i64);
            let _ = ((l.v45.wrapping_add(220_i64)), 0_i64);
            let _ = ((l.v22.wrapping_add(2120_i64)), l.v45);
            l.a1 = l.v52;
            return Some(75);
        }
        75 => {
            let _ = ((l.v45.wrapping_add(229_i64)), 1_i64);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(80);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(61);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x12f5770 | source=crates/kr-ui/src/interact.rs:317 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5770_part2(l: &mut Locals12F5770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114d430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1720b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(86);
        }
        82 => {
            l.a3 = l.v57;
            return Some(if ((l.v22.wrapping_add(2152_i64)) == 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(49);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_114d430(&[(0_i64.wrapping_add(3072_i64)), (l.a2 as i64), 0_i64]);
            l.a1 = l.v52;
            let _ = ((l.v52.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v52.wrapping_add(7088_i64)), 2_i64);
            l.v17 = (l.a3.wrapping_add(1_i64));
            l.v29 = ((l.a4 as i64) as i8);
            return Some(87);
        }
        87 => {
            return Some(if ((l.v18 as i64) < 25_i64) { 88 } else { 114 });
        }
        88 => {
            l.v46 = ((((l.v18 as i64).wrapping_shl((56_i64 as u32))) | -4611686018427387904_i64) as u64);
            return Some(if ((l.v18 as i64) > 15_i64) { 89 } else { 96 });
        }
        89 => {
            return Some(if ((l.v18 as i64) == 16_i64) { 90 } else { 91 });
        }
        90 => {
            l.v47 = 0_i64;
            return Some(92);
        }
        91 => {
            l.v47 = ((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v18 as i64))) as u32)));
            return Some(92);
        }
        92 => {
            l.v48 = l.v17;
            l.v38 = ((if ((l.v18 as i64) == 24_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v18 = ((l.v17.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v38 as i64) != 0_i64) { 93 } else { 94 });
        }
        93 => {
            l.v46 = (0_i64 as u64);
            return Some(94);
        }
        94 => {
            l.v46 = (((l.v46 as i64) | l.v47) as u64);
            return Some(117);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if ((l.v18 as i64) > 7_i64) { 97 } else { 102 });
        }
        97 => {
            l.v48 = l.v17;
            return Some(if ((l.v18 as i64) != 8_i64) { 98 } else { 100 });
        }
        98 => {
            l.v18 = (((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v18 as i64))) as u32))) as u64);
            return Some(117);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(108);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if ((l.v18 as i64) <= 3_i64) { 103 } else { 111 });
        }
        103 => {
            return Some(if ((l.v18 as i64) <= 1_i64) { 104 } else { 110 });
        }
        104 => {
            return Some(if ((l.v18 as i64) != 1_i64) { 105 } else { 107 });
        }
        105 => {
            l.v18 = (0_i64 as u64);
            l.v48 = 0_i64;
            return Some(117);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v48 = l.v17;
            return Some(108);
        }
        108 => {
            l.v18 = (0_i64 as u64);
            return Some(117);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v49 = (((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v18 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v50 = l.v17;
            return Some(112);
        }
        111 => {
            l.v49 = (((l.v17.wrapping_add(((l.v18 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v18 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v50 = l.v17;
            return Some(112);
        }
        112 => {
            l.v48 = (l.v50 | (l.v49 as i64));
            return Some(108);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v48 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v48 == 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(116);
        }
        116 => {
            l.a1 = l.v52;
            return Some(117);
        }
        117 => {
            l.v51 = ((l.a1.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v61, 0_i64, 23_i64]);
            let _ = memset(&[(l.v61.wrapping_add(24_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v65, 0_i64, 23_i64]);
            let _ = memset(&[(l.v65.wrapping_add(24_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v65.wrapping_add(48_i64)), 0_i64, 23_i64]);
            l.v70 = (0_i64 as i32);
            let _ = ((l.v59.wrapping_add(0_i64)), 0_i64);
            l.v71 = (0_i64 as i8);
            l.v66 = (0_i64 as i128);
            l.v67 = 0_i64;
            let _ = ((l.v61.wrapping_add(23_i64)), -64_i64);
            let _ = ((l.v61.wrapping_add(47_i64)), -64_i64);
            l.v68 = (0_i64 as i32);
            l.v73 = (0_i64 as i8);
            l.v72 = ((l.v51 as i64) as i32);
            l.v62 = l.v48;
            l.v63 = ((l.v18 as i64) as u64);
            l.v64 = ((l.v46 as i64) as u64);
            l.v74 = (0_i64 as i16);
            let _ = ((l.v65.wrapping_add(23_i64)), -64_i64);
            let _ = ((l.v65.wrapping_add(47_i64)), -64_i64);
            l.v69 = (0_i64 as i32);
            let _ = ((l.v65.wrapping_add(71_i64)), -64_i64);
            l.v60 = (-1_i64 as i8);
            return Some(if ((l.v29 as i64) != 0_i64) { 118 } else { 122 });
        }
        118 => {
            let _ = sub_11c6ed0(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.a1 = l.v52;
            return Some(if ((l.a5 as i64) == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(124);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x12f5770 | source=crates/kr-ui/src/interact.rs:317 | blocks=120..134
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5770_part3(l: &mut Locals12F5770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(130);
        }
        122 => {
            return Some(if ((l.a5 as i64) == 0_i64) { 123 } else { 129 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = sub_11ac550(&[0_i64]);
            return Some(if (l.a3 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return None;
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(132);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = sub_11c6ed0(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(if (l.a3 != 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = free(&[0_i64]);
            return Some(133);
        }
        133 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12f5770 | size=1818B | source=crates/kr-ui/src/interact.rs:317
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12f5770(mut a1: i64, mut a2: i32, mut a3: i64, mut a4: i8, mut a5: i8, mut a6: i64, mut a7: i64) {
    let mut l = Locals12F5770 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u8,
        v14: 0_u8,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_u8,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_u32,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: false,
        v39: 0_i64,
        v40: 0_u8,
        v41: 0_u8,
        v42: false,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v50: 0_i64,
        v51: 0_i32,
        v52: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v59: 0_i64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i32,
        v70: 0_i32,
        v71: 0_i8,
        v72: 0_i32,
        v73: 0_i8,
        v74: 0_i16,
        v8: 0_u64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12f5770_part0(&mut l, _pc),
            1 => sub_12f5770_part1(&mut l, _pc),
            2 => sub_12f5770_part2(&mut l, _pc),
            3 => sub_12f5770_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=182 | chunks=5
#[allow(dead_code)]
struct Locals130D180 {
    a1: i64,
    a2: i64,
    a3: u32,
    a4: i128,
    a5: i128,
    ptr: i64,
    si128: i128,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: bool,
    v19: u8,
    v20: u8,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u8,
    v30: u8,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: u8,
    v40: u8,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i64,
    v48: f32,
    v49: f32,
    v50: i128,
    v51: i128,
    v52: f64,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: f32,
    v57: i128,
    v58: i128,
    v59: f32,
    v61: u64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v7: u64,
    v70: u64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: f32,
    v75: i64,
    v77: u64,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: i8,
    v81: i64,
    v82: i128,
    v83: i32,
    v84: i32,
    v86: i128,
    v87: i32,
    v88: i64,
    v90: i64,
    v92: i128,
    v93: i64,
    _ret: i64,
}

// split-helper 1/5 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_130d180_part0(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1dd903 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_359530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v92 = ((l.a5 as i64) as i128);
            l.v7 = (((l.a3 as i64) & 16777215_i64) as u64);
            l.v8 = ((l.a2.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v8 as i64) <= (l.v7 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v10 = ((l.a2.wrapping_add(3080_i64)).wrapping_add((2184_i64.wrapping_mul((l.v7 as i64)))));
            l.v82 = ((l.a4 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_1dd903(&[0_i64]);
            l.a4 = ((l.v82 as i64) as i128);
            return Some(4);
        }
        4 => {
            l.v11 = (l.v10.wrapping_add(1944_i64));
            l.v12 = ((l.v10.wrapping_add(2008_i64)) as u64);
            l.v13 = (l.v10.wrapping_add(1944_i64));
            return Some(if ((l.v12 as i64) >= 3_i64) { 5 } else { 6 });
        }
        5 => {
            l.v13 = (l.v10.wrapping_add(1944_i64));
            l.v12 = ((l.v10.wrapping_add(1952_i64)) as u64);
            return Some(6);
        }
        6 => {
            l.v14 = (l.v13.wrapping_sub(32_i64));
            l.v15 = (32_i64.wrapping_mul((l.v12 as i64)));
            l.si128 = (0_i64 as i128);
            return Some(7);
        }
        7 => {
            return Some(if (l.v15 != 0_i64) { 8 } else { 22 });
        }
        8 => {
            l.v17 = (l.v14.wrapping_add(32_i64));
            l.v15 = (l.v15 as i64).wrapping_sub(32_i64);
            l.v18 = ((if ((l.v14.wrapping_add(32_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v14 = (l.v14 as i64).wrapping_add(32_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 9 } else { 21 });
        }
        9 => {
            l.v19 = ((l.v17.wrapping_add(31_i64)) as u8);
            l.v20 = (24_i64 as u8);
            return Some(if (((l.v19 as i64).wrapping_add(64_i64)) < 24_i64) { 10 } else { 11 });
        }
        10 => {
            l.v20 = (((l.v19 as i64).wrapping_add(64_i64)) as u8);
            return Some(11);
        }
        11 => {
            return Some(if ((l.v19 as i64) < 216_i64) { 12 } else { 13 });
        }
        12 => {
            l.v22 = (l.v20 as i64);
            l.v21 = (l.v17.wrapping_add(8_i64));
            return Some(17);
        }
        13 => {
            l.v21 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v21 == 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(22);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v22 = (l.v17.wrapping_add(16_i64));
            return Some(17);
        }
        17 => {
            l.v23 = sub_359530(&[0_i64, 0_i64]);
            l.si128 = (0_i64 as i128);
            l.a4 = ((l.v82 as i64) as i128);
            return Some(if ((l.v23 & 1_i64) == 0_i64) { 18 } else { 19 });
        }
        18 => {
            l.si128 = (_mm_cvtsi32_si128(&[(((l.v23 as u64) >> 32) as i64)]) as i128);
            return Some(19);
        }
        19 => {
            return Some(22);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(7);
        }
        22 => {
            l.v24 = ((l.v10.wrapping_add(2008_i64)) as u64);
            l.v25 = (l.v10.wrapping_add(1944_i64));
            return Some(if ((l.v24 as i64) >= 3_i64) { 23 } else { 24 });
        }
        23 => {
            l.v25 = (l.v10.wrapping_add(1944_i64));
            l.v24 = ((l.v10.wrapping_add(1952_i64)) as u64);
            return Some(24);
        }
        24 => {
            l.v26 = (l.v25.wrapping_sub(32_i64));
            l.v27 = (32_i64.wrapping_mul((l.v24 as i64)));
            l.v86 = (_mm_cvtsi32_si128(&[1120403456_i64]) as i128);
            let _ = (l.ptr, (l.si128 as i64));
            return Some(25);
        }
        25 => {
            return Some(if (l.v27 != 0_i64) { 26 } else { 40 });
        }
        26 => {
            l.v28 = (l.v26.wrapping_add(32_i64));
            l.v27 = (l.v27 as i64).wrapping_sub(32_i64);
            l.v18 = ((if ((l.v26.wrapping_add(32_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v26 = (l.v26 as i64).wrapping_add(32_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 27 } else { 39 });
        }
        27 => {
            l.v29 = ((l.v28.wrapping_add(31_i64)) as u8);
            l.v30 = (24_i64 as u8);
            return Some(if (((l.v29 as i64).wrapping_add(64_i64)) < 24_i64) { 28 } else { 29 });
        }
        28 => {
            l.v30 = (((l.v29 as i64).wrapping_add(64_i64)) as u8);
            return Some(29);
        }
        29 => {
            return Some(if ((l.v29 as i64) < 216_i64) { 30 } else { 31 });
        }
        30 => {
            l.v32 = (l.v30 as i64);
            l.v31 = (l.v28.wrapping_add(8_i64));
            return Some(35);
        }
        31 => {
            l.v31 = (l.v28.wrapping_add(8_i64));
            return Some(if (l.v31 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(40);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v32 = (l.v28.wrapping_add(16_i64));
            return Some(35);
        }
        35 => {
            l.v33 = sub_359530(&[0_i64, 0_i64]);
            l.si128 = (_mm_load_si128(&[l.ptr]) as i128);
            l.a4 = ((l.v82 as i64) as i128);
            return Some(if ((l.v33 & 1_i64) == 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v86 = (_mm_cvtsi32_si128(&[(((l.v33 as u64) >> 32) as i64)]) as i128);
            return Some(37);
        }
        37 => {
            return Some(40);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(25);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_130d180_part1(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_359530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v34 = ((l.v10.wrapping_add(2008_i64)) as u64);
            return Some(if ((l.v34 as i64) >= 3_i64) { 41 } else { 42 });
        }
        41 => {
            l.v11 = (l.v10.wrapping_add(1944_i64));
            l.v34 = ((l.v10.wrapping_add(1952_i64)) as u64);
            return Some(42);
        }
        42 => {
            l.v35 = (l.v11.wrapping_sub(32_i64));
            l.v36 = (32_i64.wrapping_mul((l.v34 as i64)));
            l.v37 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            return Some(43);
        }
        43 => {
            return Some(if (l.v36 != 0_i64) { 44 } else { 70 });
        }
        44 => {
            l.v38 = (l.v35.wrapping_add(32_i64));
            l.v36 = (l.v36 as i64).wrapping_sub(32_i64);
            l.v18 = ((if ((l.v35.wrapping_add(32_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v35 = (l.v35 as i64).wrapping_add(32_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 45 } else { 69 });
        }
        45 => {
            l.v39 = ((l.v38.wrapping_add(31_i64)) as u8);
            l.v40 = (24_i64 as u8);
            return Some(if (((l.v39 as i64).wrapping_add(64_i64)) < 24_i64) { 46 } else { 47 });
        }
        46 => {
            l.v40 = (((l.v39 as i64).wrapping_add(64_i64)) as u8);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v39 as i64) < 216_i64) { 48 } else { 52 });
        }
        48 => {
            l.v42 = (l.v40 as i64);
            l.v41 = (l.v38.wrapping_add(8_i64));
            return Some(if ((l.v40 as i64) != 3_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(57);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(63);
        }
        52 => {
            l.v41 = (l.v38.wrapping_add(8_i64));
            return Some(if (l.v41 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(70);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v42 = (l.v38.wrapping_add(16_i64));
            return Some(if (l.v42 != 3_i64) { 56 } else { 62 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v43 = sub_359530(&[0_i64, 0_i64]);
            return Some(if ((l.v43 & 1_i64) != 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v37 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            return Some(60);
        }
        59 => {
            l.v37 = (_mm_cvtsi32_si128(&[(((l.v43 as u64) >> 32) as i64)]) as i128);
            return Some(60);
        }
        60 => {
            return Some(67);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v42 = 3_i64;
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(57);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v37 = (0_i64 as i128);
            return Some(67);
        }
        67 => {
            l.si128 = (_mm_load_si128(&[l.ptr]) as i128);
            l.a4 = ((l.v82 as i64) as i128);
            return Some(70);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(43);
        }
        70 => {
            l.v87 = (_mm_cvtsi128_si32(&[(l.v37 as i64)]) as i32);
            l.v44 = (l.a2.wrapping_add(5704_i64));
            return Some(if (l.v44 != 0_i64) { 71 } else { 78 });
        }
        71 => {
            l.v45 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.a2.wrapping_add(7104_i64)), (l.a2.wrapping_add(7104_i64)), 0_i64]), _mm_unpacklo_ps(&[(l.a4 as i64), (l.v92 as i64)])]) as i128);
            l.v46 = (l.a2.wrapping_add(5696_i64));
            l.v47 = (80_i64.wrapping_mul(l.v44));
            return Some(72);
        }
        72 => {
            return Some(if (((l.v46.wrapping_add(4_i64)).wrapping_add(2_i64)) != (l.a3 as i64)) { 73 } else { 77 });
        }
        73 => {
            l.v46 = (l.v46 as i64).wrapping_add(5_i64);
            l.v47 = (l.v47 as i64).wrapping_sub(80_i64);
            return Some(if (l.v47 == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(79);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(72);
        }
        77 => {
            l.v50 = (_mm_sub_ps(&[(l.v45 as i64), ((l.v46.wrapping_add(4_i64)).wrapping_add(0_i64))]) as i128);
            l.v51 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v50 as i64), (l.v50 as i64), 212_i64]), l.v46]) as i128);
            l.v49 = ((((_mm_unpackhi_pd(&[(l.v51 as i64), (l.v51 as i64)]).wrapping_add((l.v51 as i64))).wrapping_add(((l.v46.wrapping_add(1_i64)).wrapping_add(0_i64)))).wrapping_sub(((l.v46.wrapping_add(2_i64)).wrapping_add(0_i64)))) as f32);
            return Some(83);
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = sub_11c2ea0(&[0_i64, l.a2, (l.a3 as i64)]);
            return Some(if (l.v88 != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_130d180_part2(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v48 = ((l.v88.wrapping_add(1_i64)) as f32);
            return Some(82);
        }
        81 => {
            l.v48 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(82);
        }
        82 => {
            l.si128 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v49 = ((((l.v82 as i64).wrapping_add(0_i64)).wrapping_sub((l.v48 as i64))) as f32);
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (l.v87 as i64));
            return Some(83);
        }
        83 => {
            l.v52 = ((((l.v52 as u32) as i64) | (((l.v86 as i64).wrapping_add(1_i64)).wrapping_shl(32))) as f64);
            let _ = ((l.v52 as i64), (((((l.v86 as i64).wrapping_add(0_i64)).wrapping_sub(((l.si128 as i64).wrapping_add(0_i64)))).wrapping_mul(fminf(&[((1.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ({ let _d = fmaxf(&[(l.v10.wrapping_add(1644_i64)), ((1.0_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { (l.v49 as i64).wrapping_div(_d) } })])]))).wrapping_add(((l.si128 as i64).wrapping_add(0_i64)))));
            l.v83 = (((l.v37 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.v37 as i64) > ((0.0_f64).to_bits() as i64)) { 84 } else { 85 });
        }
        84 => {
            let _ = ((l.v52 as i64), ({ let _d = (l.v37 as i64); if _d == 0 { 0_i64 } else { ((l.v52 as i64).wrapping_sub(((l.si128 as i64).wrapping_add(0_i64)))).wrapping_div(_d) } }));
            let _ = ((l.v52 as i64), sub_1fa2330(&[0_i64]));
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (l.v83 as i64));
            l.si128 = (l.ptr as i128);
            let _ = ((l.v52 as i64), (((l.v52 as i64).wrapping_mul((l.v83 as i64))).wrapping_add(l.ptr)));
            return Some(85);
        }
        85 => {
            l.v53 = ((l.v86 as i64) as i128);
            l.v54 = (_mm_cmpunord_ss(&[(l.v86 as i64), (l.v86 as i64)]) as i128);
            l.v55 = ((l.si128 as i64) as i128);
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), fminf(&[((l.si128 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64))]));
            l.v56 = ((((((l.v56 as i64) >> 32) << 32) | ((((_mm_andnot_ps(&[(l.v54 as i64), (l.v55 as i64)]).wrapping_add(0_i64)) | (((l.v54 as i64).wrapping_add(0_i64)) & ((l.si128 as i64).wrapping_add(0_i64)))) as u32) as i64))) as f32);
            l.v57 = (_mm_cmpunord_ss(&[(l.si128 as i64), (l.si128 as i64)]) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), fmaxf(&[((l.v86 as i64).wrapping_add(0_i64)), ((l.si128 as i64).wrapping_add(0_i64))]));
            l.v58 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v57 as i64), (l.v53 as i64)]), _mm_and_ps(&[(l.v57 as i64), (l.v86 as i64)])]) as i128);
            return Some(if ((l.v58 as i64) < (l.v56 as i64)) { 86 } else { 87 });
        }
        86 => {
            l.v84 = ((((l.v56 as i64) as u32) as i64) as i32);
            let _ = ((((l.v93.wrapping_add(0_i64)) as u32) as i64), ((l.v58 as i64).wrapping_add(0_i64)));
            l.v88 = (l.v84 as i64);
            let _ = (0_i64, 0_i64);
            l.v90 = l.v93;
            let _ = (0_i64, 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(87);
        }
        87 => {
            let _ = ((l.v58 as i64), fminf(&[(l.v58 as i64), fmaxf(&[(l.v56 as i64), (l.v52 as i64)])]));
            l.v84 = (((l.v58 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.v37 as i64) <= ((0.0_f64).to_bits() as i64)) { 88 } else { 90 });
        }
        88 => {
            return Some(174);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v86 = ((l.v58 as i64) as i128);
            l.v59 = (sub_1fa2470(&[0_i64]) as f32);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v83 as i64).wrapping_sub((l.v59 as i64))) == ((0.0_f64).to_bits() as i64)) { 91 } else { 93 });
        }
        91 => {
            return Some(174);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = ((l.v93.wrapping_add(0_i64)), (l.v87 as i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v93.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v61 = (l.v88 as u64);
            l.v62 = l.v90;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v92 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(8_i64)));
            l.v63 = (0_i64 as u64);
            l.v64 = 0_i64;
            return Some(94);
        }
        94 => {
            return Some(if true { 95 } else { 142 });
        }
        95 => {
            l.v65 = (l.v90.wrapping_sub(l.v64));
            l.v66 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v64));
            return Some(if ((l.v90.wrapping_sub(l.v64)) > 15_i64) { 96 } else { 125 });
        }
        96 => {
            l.v68 = ((((l.v66.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v66)) as u64);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v68 as i64) != 0_i64) { 97 } else { 107 });
        }
        97 => {
            l.v67 = 0_i64;
            return Some(98);
        }
        98 => {
            return Some(if ((l.v66.wrapping_add(l.v67)) != 46_i64) { 99 } else { 106 });
        }
        99 => {
            return Some(if ((l.v68 as i64) == 0_i64) { 100 } else { 105 });
        }
        100 => {
            let _ = (0_i64, 0_i64);
            l.v70 = ((l.v65.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v68 as i64) <= (l.v65.wrapping_sub(16_i64))) { 101 } else { 103 });
        }
        101 => {
            return Some(109);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(114);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(98);
        }
        106 => {
            return Some(124);
        }
        107 => {
            let _ = (0_i64, 0_i64);
            l.v70 = ((l.v65.wrapping_sub(16_i64)) as u64);
            l.v68 = (0_i64 as u64);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (((((l.v64.wrapping_add((((l.v92 as i64).wrapping_add(0_i64)).wrapping_add((l.v68 as i64))))) ^ 3327647950551526958_i64) | (72340172838076672_i64.wrapping_sub(((l.v64.wrapping_add((((l.v92 as i64).wrapping_add(0_i64)).wrapping_add((l.v68 as i64))))) ^ 3327647950551526958_i64)))) & (((l.v64.wrapping_add(((((l.v92 as i64).wrapping_add(0_i64)).wrapping_sub(8_i64)).wrapping_add((l.v68 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v64.wrapping_add(((((l.v92 as i64).wrapping_add(0_i64)).wrapping_sub(8_i64)).wrapping_add((l.v68 as i64))))) ^ 3327647950551526958_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(113);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v68 = ((l.v68 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v68 as i64) <= (l.v70 as i64)) { 108 } else { 113 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if (l.v65 == (l.v68 as i64)) { 115 } else { 117 });
        }
        115 => {
            let _ = (0_i64, 0_i64);
            l.v63 = (0_i64 as u64);
            return Some(170);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v71 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v63 = (0_i64 as u64);
            return Some(118);
        }
        118 => {
            return Some(if ((l.v66.wrapping_add(((l.v68 as i64).wrapping_add(l.v71)))) != 46_i64) { 119 } else { 123 });
        }
        119 => {
            return Some(if (((l.v90.wrapping_add(((l.v68 as i64).wrapping_neg()))).wrapping_sub(l.v64)) == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_130d180_part3(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(170);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(118);
        }
        123 => {
            l.v67 = ((l.v68 as i64).wrapping_add(l.v71));
            return Some(124);
        }
        124 => {
            return Some(135);
        }
        125 => {
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(if (l.v90 == l.v64) { 126 } else { 128 });
        }
        126 => {
            return Some(170);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v67 = 0_i64;
            return Some(129);
        }
        129 => {
            return Some(if ((l.v66.wrapping_add(l.v67)) != 46_i64) { 130 } else { 134 });
        }
        130 => {
            return Some(if (l.v65 == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(170);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(129);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v72 = ((l.v64.wrapping_add((l.v67.wrapping_add(1_i64)))) as u64);
            return Some(if (((l.v64.wrapping_add(l.v67)) < l.v90) && ((l.v66.wrapping_add(l.v67)) == 46_i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(142);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v64 = (l.v64 as i64).wrapping_add((l.v67.wrapping_add(1_i64)));
            return Some(if (l.v90 < (l.v72 as i64)) { 139 } else { 141 });
        }
        139 => {
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(170);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(94);
        }
        142 => {
            let _ = (((l.v92 as i64).wrapping_add(0_i64)), l.v88);
            l.v63 = ((l.v90.wrapping_add(((l.v72 as i64).wrapping_neg()))) as u64);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(if (l.v90 >= (l.v72 as i64)) { 143 } else { 168 });
        }
        143 => {
            l.v77 = ((l.v64.wrapping_add((l.v67.wrapping_add(1_i64)))) as u64);
            return Some(144);
        }
        144 => {
            return Some(if true { 145 } else { 167 });
        }
        145 => {
            l.v78 = ((l.ptr.wrapping_add(0_i64)).wrapping_add((l.v77 as i64)));
            return Some(if ((l.v62.wrapping_sub((l.v77 as i64))) > 15_i64) { 146 } else { 150 });
        }
        146 => {
            l.v80 = (sub_352c50(&[0_i64, 0_i64, (0_i64.wrapping_sub((l.v77 as i64)))]) as i8);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v80 as i64) & 1_i64) == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(169);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(160);
        }
        150 => {
            return Some(if (l.v62 == (l.v77 as i64)) { 151 } else { 153 });
        }
        151 => {
            return Some(169);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v79 = 0_i64;
            return Some(154);
        }
        154 => {
            return Some(if ((l.v78.wrapping_add(l.v79)) != 46_i64) { 155 } else { 159 });
        }
        155 => {
            return Some(if ((l.v62.wrapping_sub((l.v77 as i64))) == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(169);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(154);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=160..182
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_130d180_part4(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v81 = ((l.v77 as i64).wrapping_add(l.v79));
            return Some(if ((((l.v77 as i64).wrapping_add(l.v79)) < l.v62) && (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v81)) == 46_i64)) { 161 } else { 163 });
        }
        161 => {
            return Some(167);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v77 = ((l.v77 as i64).wrapping_add((l.v79.wrapping_add(1_i64))) as u64);
            return Some(if ((l.v77 as i64) > l.v62) { 164 } else { 166 });
        }
        164 => {
            return Some(169);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(144);
        }
        167 => {
            l.v63 = ((l.v81.wrapping_sub((l.v72 as i64))) as u64);
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v61 = (((l.v92 as i64).wrapping_add(0_i64)) as u64);
            return Some(170);
        }
        170 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_add(0_i64)));
            return Some(172);
        }
        172 => {
            return Some(if ((l.v63 as i64) == 0_i64) { 173 } else { 177 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v74 = (sub_1fa2330(&[0_i64]) as f32);
            l.v75 = 9223372036854775807_i64;
            return Some(if ((l.v74 as i64) <= ((9.2233715e18_f64).to_bits() as i64)) { 175 } else { 176 });
        }
        175 => {
            l.v75 = (l.v74 as i64);
            return Some(176);
        }
        176 => {
            let _ = ((l.v93.wrapping_add(0_i64)), l.v75);
            l.v88 = l.v93;
            let _ = (0_i64, 0_i64);
            l.v73 = 0_i64;
            return Some(180);
        }
        177 => {
            return Some(if ((l.v63 as i64) > 65535_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(179);
        }
        179 => {
            l.v88 = (l.v84 as i64);
            let _ = (0_i64, 0_i64);
            l.v90 = 0_i64;
            let _ = (((0_i64 as u16) as i64), (l.v63 as i64));
            l.v73 = 0_i64;
            return Some(180);
        }
        180 => {
            l._ret = sub_30d440(&[l.a1, 0_i64, 0_i64]);
            return None;
        }
        181 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x130d180 | size=2022B | source=crates/kr-ui/src/interact.rs:509
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_130d180(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i128, mut a5: i128) -> i64 {
    let mut l = Locals130D180 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: false,
        v19: 0_u8,
        v20: 0_u8,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u8,
        v30: 0_u8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_u8,
        v40: 0_u8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0.0_f32,
        v49: 0.0_f32,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0.0_f64,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0.0_f32,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0.0_f32,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v7: 0_u64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0.0_f32,
        v75: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i8,
        v81: 0_i64,
        v82: 0_i128,
        v83: 0_i32,
        v84: 0_i32,
        v86: 0_i128,
        v87: 0_i32,
        v88: 0_i64,
        v90: 0_i64,
        v92: 0_i128,
        v93: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_130d180_part0(&mut l, _pc),
            1 => sub_130d180_part1(&mut l, _pc),
            2 => sub_130d180_part2(&mut l, _pc),
            3 => sub_130d180_part3(&mut l, _pc),
            4 => sub_130d180_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=1030 | chunks=26
#[allow(dead_code)]
struct Locals1308180 {
    _r8: i64,
    _r9: u64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: i128,
    a7: i128,
    a8: i64,
    i: i64,
    j: i64,
    p_ptr: i64,
    s1: i64,
    si128: i128,
    src: i64,
    v100: i64,
    v101: i64,
    v102: u64,
    v103: i64,
    v104: i64,
    v105: i128,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i128,
    v11: i64,
    v111: i64,
    v112: i128,
    v113: f32,
    v114: i128,
    v115: f32,
    v116: i32,
    v117: u32,
    v118: u32,
    v119: f32,
    v120: i32,
    v121: i64,
    v122: u64,
    v123: u64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: u64,
    v132: f64,
    v133: i64,
    v134: i128,
    v135: i128,
    v136: i32,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: u64,
    v143: i128,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: i64,
    v15: i64,
    v150: i128,
    v153: i8,
    v154: u32,
    v155: u8,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: i128,
    v168: i8,
    v169: u32,
    v17: bool,
    v170: u32,
    v171: i8,
    v173: i8,
    v174: i8,
    v175: i16,
    v176: i64,
    v177: i64,
    v178: i8,
    v179: i64,
    v18: i64,
    v180: u32,
    v181: i128,
    v182: f64,
    v183: f64,
    v184: i8,
    v185: u32,
    v186: i8,
    v187: u32,
    v188: u32,
    v189: u32,
    v19: i8,
    v190: f32,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i8,
    v195: i64,
    v196: bool,
    v197: u32,
    v198: i8,
    v199: i64,
    v200: i64,
    v201: f64,
    v202: u64,
    v203: u64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: bool,
    v21: u32,
    v210: i64,
    v211: i64,
    v212: u64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: u64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i8,
    v222: i64,
    v223: i128,
    v224: i32,
    v225: i8,
    v226: i16,
    v227: i8,
    v228: i8,
    v229: i32,
    v23: u64,
    v230: i32,
    v231: f64,
    v232: i128,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i64,
    v237: i64,
    v239: u64,
    v24: i32,
    v240: i128,
    v242: u64,
    v243: u64,
    v244: i64,
    v245: u16,
    v248: i8,
    v249: i128,
    v25: u64,
    v250: i8,
    v251: i128,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i32,
    v256: f32,
    v257: u32,
    v258: u32,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: f64,
    v263: f64,
    v264: i64,
    v265: i8,
    v266: i32,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: u64,
    v271: u64,
    v272: i64,
    v273: u64,
    v274: u32,
    v275: f64,
    v277: u32,
    v278: i16,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: u32,
    v283: u64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: u64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: u32,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: u32,
    v304: u32,
    v305: u8,
    v306: u64,
    v307: u64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: u64,
    v311: i64,
    v312: i8,
    v313: i32,
    v314: i16,
    v315: u64,
    v316: u64,
    v317: i64,
    v318: i64,
    v319: i32,
    v32: i128,
    v320: u64,
    v321: i64,
    v322: i64,
    v323: i128,
    v324: u64,
    v325: i64,
    v326: u64,
    v327: u64,
    v328: i64,
    v329: i64,
    v33: i128,
    v330: u64,
    v331: i64,
    v332: u64,
    v333: i64,
    v334: i32,
    v335: i64,
    v336: u32,
    v337: i64,
    v338: i8,
    v339: i8,
    v34: i64,
    v340: i32,
    v341: i64,
    v342: i64,
    v343: bool,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: u8,
    v349: u8,
    v35: u64,
    v350: bool,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i8,
    v355: i8,
    v356: i8,
    v357: i32,
    v358: i8,
    v359: u64,
    v36: i128,
    v360: u64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i32,
    v365: u64,
    v366: u64,
    v367: u64,
    v368: u64,
    v369: i64,
    v370: i64,
    v371: i32,
    v372: i32,
    v373: u64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i32,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: bool,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: u32,
    v390: i64,
    v391: i64,
    v392: i32,
    v393: i32,
    v394: f32,
    v395: f32,
    v396: u64,
    v397: i64,
    v398: i64,
    v399: i64,
    v40: i64,
    v400: u64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i128,
    v406: u64,
    v407: i128,
    v408: bool,
    v409: i64,
    v41: u64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i32,
    v416: u64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: u64,
    v420: i32,
    v421: i128,
    v422: i128,
    v423: i64,
    v424: i128,
    v425: i128,
    v426: i64,
    v427: i64,
    v428: i32,
    v429: i64,
    v43: u64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: bool,
    v436: bool,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: u64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i32,
    v445: i64,
    v446: i64,
    v447: u32,
    v448: i64,
    v449: u8,
    v45: i128,
    v450: u64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: f64,
    v456: f64,
    v457: i128,
    v458: i128,
    v459: u64,
    v46: i128,
    v460: i64,
    v461: i64,
    v462: i32,
    v463: i64,
    v464: u32,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i128,
    v47: u32,
    v470: f32,
    v471: f32,
    v472: i128,
    v473: i64,
    v474: i64,
    v475: f64,
    v476: i64,
    v477: i128,
    v478: i128,
    v479: i128,
    v48: u32,
    v480: u64,
    v481: f64,
    v482: f64,
    v483: f32,
    v484: f64,
    v485: f64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: u8,
    v49: u64,
    v490: i32,
    v491: u32,
    v492: i64,
    v493: i128,
    v494: i64,
    v495: i64,
    v496: i32,
    v497: i128,
    v498: i128,
    v499: i128,
    v50: u64,
    v500: i64,
    v501: i64,
    v502: u64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: u64,
    v507: u32,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: u64,
    v511: i32,
    v512: i8,
    v513: i8,
    v514: i32,
    v515: u8,
    v516: f32,
    v517: u8,
    v518: u8,
    v519: i64,
    v52: i64,
    v520: i8,
    v521: i64,
    v522: i32,
    v523: i32,
    v524: i64,
    v525: i8,
    v526: i32,
    v527: i32,
    v528: i32,
    v529: i32,
    v53: i128,
    v530: i32,
    v531: u8,
    v532: u32,
    v533: f32,
    v534: u32,
    v535: u32,
    v536: u32,
    v537: u32,
    v538: i8,
    v539: i16,
    v54: i128,
    v540: i16,
    v541: i16,
    v542: i16,
    v544: u64,
    v545: i64,
    v546: i64,
    v547: i128,
    v548: f64,
    v549: i64,
    v55: i64,
    v550: i128,
    v551: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i128,
    v557: i64,
    v558: i32,
    v559: i32,
    v56: u64,
    v560: i32,
    v561: i8,
    v562: i32,
    v563: i64,
    v564: u32,
    v565: i128,
    v566: i128,
    v567: i128,
    v568: i128,
    v569: i8,
    v57: i128,
    v571: i64,
    v573: i64,
    v574: i64,
    v575: i128,
    v576: i64,
    v577: i32,
    v578: i32,
    v579: i32,
    v580: i8,
    v581: i32,
    v582: i64,
    v583: i128,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i128,
    v589: i128,
    v59: i32,
    v590: i128,
    v591: i64,
    v592: i8,
    v593: i64,
    v594: i8,
    v595: i64,
    v596: i64,
    v597: i128,
    v598: i64,
    v599: i32,
    v60: i64,
    v600: i32,
    v601: i32,
    v602: i8,
    v603: i32,
    v604: i8,
    v605: i16,
    v61: u8,
    v62: u8,
    v63: u8,
    v64: u64,
    v65: i64,
    v66: u8,
    v67: u64,
    v68: i32,
    v69: i32,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i128,
    v76: u8,
    v77: i64,
    v78: i32,
    v79: i64,
    v80: i64,
    v81: f32,
    v82: f32,
    v83: u64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i128,
    v88: i128,
    v89: u8,
    v90: i32,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: f32,
    v95: f32,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part0(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1187480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v552;
            // __m256i ptr;
            l.v13 = l.i;
            l.i = (((((l.i as i64) >> 32) << 32) | ((l.a2 as u32) as i64)));
            return Some(match l.i {
                0_i64 => 2, /* unrecovered variant at 0x1308180 */
                1_i64 => 228, /* unrecovered variant at 0x1308180 */
                2_i64 => 416, /* unrecovered variant at 0x1308180 */
                3_i64 => 563, /* unrecovered variant at 0x1308180 */
                4_i64 => 596, /* unrecovered variant at 0x1308180 */
                5_i64 => 647, /* unrecovered variant at 0x1308180 */
                6_i64 => 671, /* unrecovered variant at 0x1308180 */
                7_i64 => 764, /* unrecovered variant at 0x1308180 */
                8_i64 => 845, /* unrecovered variant at 0x1308180 */
                10_i64 => 846, /* unrecovered variant at 0x1308180 */
                9_i64 => 861, /* unrecovered variant at 0x1308180 */
                11_i64 => 958, /* unrecovered variant at 0x1308180 */
                12_i64 => 1008, /* unrecovered variant at 0x1308180 */
                13_i64 => 1023, /* unrecovered variant at 0x1308180 */
                14_i64 => 1025, /* unrecovered variant at 0x1308180 */
                15_i64 => 1027, /* unrecovered variant at 0x1308180 */
                _ => 1029, /* unrecovered default arm at 0x1308180 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v73 = (l.a2.wrapping_add(2_i64));
            l.v74 = ((l.a2.wrapping_add(4_i64)) as i128);
            l.v75 = (_mm_shuffle_ps(&[(l.v74 as i64), (l.v74 as i64), 85_i64]) as i128);
            l.v76 = ((l.a2.wrapping_add(1_i64)) as u8);
            return Some(if ((l.v76 as i64) == 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = ((l.v13.wrapping_add(2168_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(2176_i64)), l.v73);
            let _ = _mm_storel_ps(&[(l.v13.wrapping_add(2184_i64)), (l.v74 as i64)]);
            return Some(4);
        }
        4 => {
            return Some(if ((l.v13.wrapping_add(6712_i64)) != 1_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(34);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v77 = (l.v13.wrapping_add(6120_i64));
            return Some(if (l.v77 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(34);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v78 = ((l.v13.wrapping_add(6716_i64)) as i32);
            l.v79 = (l.v13.wrapping_add(6112_i64));
            l.v80 = (32_i64.wrapping_mul(l.v77));
            return Some(11);
        }
        11 => {
            l.v81 = ((l.v79.wrapping_add(12_i64)) as f32);
            return Some(if (((l.v74 as i64).wrapping_add(0_i64)) >= (l.v81 as i64)) { 12 } else { 32 });
        }
        12 => {
            l.v82 = ((l.v79.wrapping_add(16_i64)) as f32);
            return Some(if ((((l.v75 as i64).wrapping_add(0_i64)) >= (l.v82 as i64)) && ((((l.v81 as i64).wrapping_add((l.v79.wrapping_add(20_i64)))) >= ((l.v74 as i64).wrapping_add(0_i64))) && (((l.v82 as i64).wrapping_add((l.v79.wrapping_add(24_i64)))) >= ((l.v75 as i64).wrapping_add(0_i64))))) { 13 } else { 31 });
        }
        13 => {
            l.v83 = (l.v79 as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = sub_1187480(&[(0_i64.wrapping_add(3072_i64)), 0_i64, 0_i64]);
            l.v85 = (0_i64.wrapping_add(2_i64));
            l.v84 = (0_i64.wrapping_add(1_i64));
            return Some(if (((if ((l.v83 as i64) < (0_i64.wrapping_add(2_i64))) { 1_i64 } else { 0_i64 }) & ((if ((l.v13.wrapping_add(8_i64)) != (l.v83 as i64)) { 1_i64 } else { 0_i64 }) | (!l.v13))) != 0_i64) { 14 } else { 17 });
        }
        14 => {
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add(((32_i64.wrapping_mul((l.v83 as i64))).wrapping_add(28_i64)))) == 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = (l.v13, 1_i64);
            let _ = ((l.v13.wrapping_add(8_i64)), (l.v83 as i64));
            let _ = ((l.v13.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(7088_i64)), 2_i64);
            return Some(16);
        }
        16 => {
            return Some(21);
        }
        17 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(26);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v465 = (l.v84.wrapping_add(1_i64));
            return Some(22);
        }
        22 => {
            return Some(if ((l.v465.wrapping_sub(1_i64)) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            let _ = free(&[0_i64]);
            return Some(24);
        }
        24 => {
            l.v465 = (l.v465 as i64).wrapping_add(4_i64);
            l.v85 = (l.v85 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v85 != 0_i64) { 22 } else { 25 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(271);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(273);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v79 = (l.v79 as i64).wrapping_add(32_i64);
            l.v80 = (l.v80 as i64).wrapping_sub(32_i64);
            return Some(if (l.v80 != 0_i64) { 11 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v132 = ((l.v13.wrapping_add(6952_i64)) as f64);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v134 = (0_i64 as i128);
            let _ = (((l.v135 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v136 = (-1_i64 as i32);
            l.v17 = ((if ((l.v13.wrapping_add(1480_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v546, (l.v75 as i64));
            l.v545 = l.a3;
            l.v517 = ((l.v76 as i64) as u8);
            return Some(if ((l.v17 as i64) != 0_i64) { 35 } else { 38 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v173 = (0_i64 as i8);
            l.v174 = (0_i64 as i8);
            l.v175 = (0_i64 as i16);
            l.v176 = (((((l.v176 as i64) >> 32) << 32) | ((-1_i64 as u32) as i64)));
            l.v177 = (((((l.v177 as i64) >> 32) << 32) | ((-1_i64 as u32) as i64)));
            l.v178 = (0_i64 as i8);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v180 = (-1_i64 as u32);
            l.v181 = (0_i64 as i128);
            return Some(213);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v137 = ((((-1065810590584100411_i64.wrapping_mul(l.v73)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v138 = (l.v13.wrapping_add(1456_i64));
            l.v139 = (l.v13.wrapping_add(1464_i64));
            l.v140 = (_mm_cvtsi32_si128(&[((l.v137 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v141 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v140 as i64), (l.v140 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 49 });
        }
        _ => None,
    }
}

// split-helper 2/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part1(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ef150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v142 = ((l.v139 & (l.v137 as i64)) as u64);
            l.v143 = (_mm_loadu_si128(&[(l.v138.wrapping_add((l.v142 as i64)))]) as i128);
            l.a7 = (_mm_cmpeq_epi8(&[(l.v143 as i64), (l.v141 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.a7 as i64)]));
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        41 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(39);
        }
        42 => {
            return Some(49);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v143 as i64), -1_i64])]) != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(36);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v137 = ((l.i.wrapping_add(((l.v142 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (l.v546.wrapping_add(0_i64)));
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if true { 51 } else { 58 });
        }
        51 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v145 = (-96_i64.wrapping_mul((l.v139 & ((l.v142 as i64).wrapping_add((l._r9 as i64))))));
            return Some(if (l.v73 == (l.v138.wrapping_add((l.v145.wrapping_sub(96_i64))))) { 52 } else { 54 });
        }
        52 => {
            return Some(58);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l._r9 = ((0_i64.wrapping_sub(1_i64)) as u64);
            l._r9 = ((((((l._r9 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u64);
            let _ = (0_i64, (l._r9 as i64));
            l.v76 = ((l.v517 as i64) as u8);
            return Some(if ((l._r9 as i64) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(45);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(50);
        }
        58 => {
            l.v222 = (l.v145.wrapping_add(l.v138));
            l.v135 = ((l.v222.wrapping_sub(88_i64)) as i128);
            l.v134 = ((l.v222.wrapping_sub(64_i64)) as i128);
            l.v177 = (l.v222.wrapping_sub(56_i64));
            l.v180 = ((l.v222.wrapping_sub(52_i64)) as u32);
            l.v223 = ((l.v222.wrapping_sub(48_i64)) as i128);
            l.v181 = ((l.v222.wrapping_sub(40_i64)) as i128);
            l.v176 = (l.v222.wrapping_sub(32_i64));
            l.v224 = ((l.v222.wrapping_sub(28_i64)) as i32);
            l.v179 = (l.v222.wrapping_sub(24_i64));
            l.v225 = ((l.v222.wrapping_sub(20_i64)) as i8);
            let _ = ((((((l.src.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64), (l.v222.wrapping_sub(17_i64)));
            let _ = ((((l.src.wrapping_add(0_i64)) as u16) as i64), (l.v222.wrapping_sub(19_i64)));
            l.a7 = ((l.v222.wrapping_sub(16_i64)) as i128);
            l.v226 = ((l.v222.wrapping_sub(12_i64)) as i16);
            l.v227 = ((l.v222.wrapping_sub(9_i64)) as i8);
            l.v228 = ((l.v222.wrapping_sub(8_i64)) as i8);
            l.v229 = ((l.v222.wrapping_sub(7_i64)) as i32);
            let _ = ((((((l.v589 as i64) as u64) >> 32) as u16) as i64), (l.v222.wrapping_sub(2_i64)));
            l.v589 = ((((((l.v589 as i64) >> 32) << 32) | (((l.v222.wrapping_sub(6_i64)) as u32) as i64))) as i128);
            return Some(if ((l.v225 as i64) != 2_i64) { 59 } else { 112 });
        }
        59 => {
            l.v545 = (((((l.v545 as i64) >> 8) << 8) | (((l.v227 as i64) as u8) as i64)));
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v177);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v73);
            l.v312 = ((l.v225 as i64) as i8);
            let _ = ((((l.v546.wrapping_add(0_i64)) as u32) as i64), (l.v229 as i64));
            l.v313 = ((l.v224 as i64) as i32);
            l.v314 = ((l.v226 as i64) as i16);
            return Some(if (l.v179 != -1_i64) { 60 } else { 110 });
        }
        60 => {
            l.v315 = ((l.v179 & 16777215_i64) as u64);
            l.v316 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v316 as i64) > (l.v315 as i64)) { 61 } else { 109 });
        }
        61 => {
            l.v317 = (l.v13.wrapping_add(3080_i64));
            l.v318 = (2184_i64.wrapping_mul((l.v315 as i64)));
            return Some(if ((l.v317.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(2170_i64)))) == 1_i64) { 62 } else { 108 });
        }
        62 => {
            l.v548 = ((((((l.v548 as i64) >> 8) << 8) | (((l.v228 as i64) as u8) as i64))) as f64);
            return Some(if ((l.v317.wrapping_add((l.v318.wrapping_add(2175_i64)))) == ((((l.v179 as u64) >> 24) as u8) as i64)) { 63 } else { 107 });
        }
        63 => {
            let _ = (((l.v567 as i64).wrapping_add(0_i64)), (2184_i64.wrapping_mul((l.v315 as i64))));
            l.v549 = (((((l.v549 as i64) >> 32) << 32) | (((l.v180 as i64) as u32) as i64)));
            l.v551 = l.v176;
            l.v319 = (l.v179 as i32);
            l.v587 = (l.v13.wrapping_add(1456_i64));
            let _ = (l.s1, (l.v74 as i64));
            l.v526 = ((l.v313 as i64) as i32);
            l.v566 = ((l.v134 as i64) as i128);
            l.v565 = ((l.v135 as i64) as i128);
            l.v533 = ((l.a7 as i64) as f32);
            l.v544 = (l.v179 as u64);
            l.v568 = ((l.v181 as i64) as i128);
            l.v588 = ((l.v223 as i64) as i128);
            return Some(64);
        }
        64 => {
            return Some(if ((l.v319 as i64) != -1_i64) { 65 } else { 76 });
        }
        65 => {
            l.v320 = (((l.v319 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v316 as i64) <= (l.v320 as i64)) { 66 } else { 68 });
        }
        66 => {
            return Some(76);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v321 = (2184_i64.wrapping_mul((l.v320 as i64)));
            return Some(if ((l.v317.wrapping_add((l.v321.wrapping_add(2175_i64)))) != (((((l.v319 as i64) as u64) >> 8) as u8) as i64)) { 69 } else { 71 });
        }
        69 => {
            return Some(76);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v322 = (l.v317.wrapping_add(l.v321));
            l.v319 = ((l.v322.wrapping_add(2136_i64)) as i32);
            return Some(if (((l.v322.wrapping_add(1904_i64)).wrapping_add(1574_i64)) == 0_i64) { 72 } else { 75 });
        }
        72 => {
            l.v323 = (0_i64 as i128);
            return Some(73);
        }
        73 => {
            l.v583 = ((l.v323 as i64) as i128);
            return Some(83);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(64);
        }
        76 => {
            l.v468 = (l.v317.wrapping_add((l.v318.wrapping_add(2120_i64))));
            return Some(if ((l.v468 != 0_i64) && ((l.v468.wrapping_add(153_i64)) != 1_i64)) { 77 } else { 79 });
        }
        77 => {
            l.v323 = (_mm_loadu_si128(&[(l.v468.wrapping_add(136_i64))]) as i128);
            return Some(73);
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = sub_11ef150(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part2(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11f85d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130cf50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v469 = (_mm_shuffle_ps(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(4_i64)), 78_i64]) as i128);
            return Some(82);
        }
        81 => {
            l.v469 = (0_i64 as i128);
            return Some(82);
        }
        82 => {
            l.v583 = ((l.v469 as i64) as i128);
            l.v179 = (((((l.v179 as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            return Some(83);
        }
        83 => {
            let _ = sub_11c2ea0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 84 } else { 85 });
        }
        84 => {
            l.v470 = ((0_i64.wrapping_add(1_i64)) as f32);
            l.v471 = ((0_i64.wrapping_add(2_i64)) as f32);
            l.v472 = (_mm_max_ps(&[((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64]) as i128);
            return Some(86);
        }
        85 => {
            l.v472 = (0_i64 as i128);
            l.v470 = (((0.0_f64).to_bits() as i64) as f32);
            l.v471 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(86);
        }
        86 => {
            l.v473 = (((l.v13.wrapping_add(5728_i64)).wrapping_shl((6_i64 as u32))).wrapping_add(((l.v13.wrapping_add(5720_i64)).wrapping_add(64_i64))));
            l.v474 = (-64_i64.wrapping_mul((l.v13.wrapping_add(5728_i64))));
            l.v475 = ((((l.v475 as u32) as i64) | (((l.v583 as i64).wrapping_add(1_i64)).wrapping_shl(32))) as f64);
            return Some(87);
        }
        87 => {
            return Some(if (l.v474 != 0_i64) { 88 } else { 92 });
        }
        88 => {
            l.v476 = (l.v473.wrapping_sub(64_i64));
            l.v474 = (l.v474 as i64).wrapping_add(64_i64);
            l.v17 = ((if ((l.v473.wrapping_sub(72_i64)) == (l.v544 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v473 = (l.v473 as i64).wrapping_sub(64_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 89 } else { 91 });
        }
        89 => {
            l.v477 = (_mm_sub_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v13.wrapping_add(7104_i64)), (l.v13.wrapping_add(7104_i64)), 0_i64]), l.s1]), (l.v476.wrapping_sub(16_i64))]) as i128);
            l.v478 = (_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v477 as i64), (l.v477 as i64)]), (l.v476.wrapping_sub(48_i64))]) as i128);
            l.v479 = (_mm_add_ps(&[_mm_add_ps(&[_mm_unpackhi_pd(&[(l.v478 as i64), (l.v478 as i64)]), (l.v478 as i64)]), (l.v476.wrapping_sub(32_i64))]) as i128);
            return Some(93);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(87);
        }
        92 => {
            l.v479 = (l.s1 as i128);
            return Some(93);
        }
        93 => {
            l.v480 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if (((l.v312 as i64) & 1_i64) != 0_i64) { 94 } else { 100 });
        }
        94 => {
            return Some(if ((l.v480 as i64) <= (l.v315 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(207);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = ((l.v481 as i64), (_mm_shuffle_ps(&[(l.v583 as i64), (l.v583 as i64), 85_i64]).wrapping_add(0_i64)));
            l.v485 = ((((l.v485 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v482 as i64), (_mm_shuffle_ps(&[(l.v583 as i64), (l.v583 as i64), 255_i64]).wrapping_add(0_i64)));
            l.v483 = ((_mm_shuffle_ps(&[(l.v472 as i64), (l.v472 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            let _ = (((l.v479 as i64).wrapping_add(0_i64)), (_mm_shuffle_ps(&[(l.v479 as i64), (l.v479 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = (((l.v479 as i64).wrapping_add(0_i64)), ({ let _d = fmaxf(&[((l.v483 as i64).wrapping_sub(fmaxf(&[(({ let _d = fmaxf(&[(l.v481 as i64), ((1.0_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { (l.v482 as i64).wrapping_div(_d) } }).wrapping_mul((l.v483 as i64))), ((16.0_f64).to_bits() as i64)]))), ((1.0_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { ((((l.v479 as i64).wrapping_add(0_i64)).wrapping_sub((l.v471 as i64))).wrapping_sub((l.v533 as i64))).wrapping_div(_d) } }));
            l.v475 = (((0.0_f64).to_bits() as i64) as f64);
            l.v484 = ((((l.v484 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v484 as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v479 as i64).wrapping_add(0_i64))]));
            let _ = ((l.v485 as i64), fminf(&[((1.0_f64).to_bits() as i64), (l.v484 as i64)]));
            l.v486 = ((l.v13.wrapping_add(3080_i64)).wrapping_add((((l.v567 as i64).wrapping_add(0_i64)).wrapping_add(2120_i64))));
            return Some(if (l.v486 != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = ((l.v475 as i64), (l.v486.wrapping_add(120_i64)));
            return Some(99);
        }
        99 => {
            let _ = ((l.v481 as i64), (((l.v481 as i64).wrapping_sub((l.v482 as i64))).wrapping_mul((l.v485 as i64))));
            return Some(106);
        }
        100 => {
            return Some(if ((l.v480 as i64) <= (l.v315 as i64)) { 101 } else { 103 });
        }
        101 => {
            return Some(207);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v484 = ((((l.v484 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            l.v485 = ((_mm_unpackhi_pd(&[(l.v583 as i64), (l.v583 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v479 as i64).wrapping_add(0_i64)), ({ let _d = fmaxf(&[(((l.v472 as i64).wrapping_add(0_i64)).wrapping_sub(fmaxf(&[(({ let _d = fmaxf(&[((l.v583 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { (l.v485 as i64).wrapping_div(_d) } }).wrapping_mul(((l.v472 as i64).wrapping_add(0_i64)))), ((16.0_f64).to_bits() as i64)]))), ((1.0_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { ((((l.v479 as i64).wrapping_add(0_i64)).wrapping_sub((l.v470 as i64))).wrapping_sub((l.v533 as i64))).wrapping_div(_d) } }));
            l.v481 = (((0.0_f64).to_bits() as i64) as f64);
            l.v482 = ((((l.v482 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v482 as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v479 as i64).wrapping_add(0_i64))]));
            let _ = ((l.v484 as i64), fminf(&[((1.0_f64).to_bits() as i64), (l.v482 as i64)]));
            l.v487 = ((l.v13.wrapping_add(3080_i64)).wrapping_add((((l.v567 as i64).wrapping_add(0_i64)).wrapping_add(2120_i64))));
            return Some(if (l.v487 != 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = ((l.v481 as i64), (l.v487.wrapping_add(124_i64)));
            return Some(105);
        }
        105 => {
            let _ = ((l.v475 as i64), ((((l.v583 as i64).wrapping_add(0_i64)).wrapping_sub((l.v485 as i64))).wrapping_mul((l.v484 as i64))));
            return Some(106);
        }
        106 => {
            let _ = sub_11f85d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v179 = (((((l.v179 as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            l.v133 = l.v587;
            l.v74 = (l.s1 as i128);
            l.v313 = ((l.v526 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            l.v135 = ((l.v565 as i64) as i128);
            l.v314 = ((l.v226 as i64) as i16);
            let _ = ((l.a7 as i64), (l.v533 as i64));
            l.v176 = (((((l.v176 as i64) >> 32) << 32) | ((l.v551 as u32) as i64)));
            l.v181 = ((l.v568 as i64) as i128);
            l.v180 = (l.v549 as u32);
            l.v228 = ((((l.v548 as i64) as u8) as i64) as i8);
            l.v223 = ((l.v588 as i64) as i128);
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = (0_i64, (l.v135 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_movelh_ps(&[(l.v74 as i64), (l.v134 as i64)]));
            let _ = (l.v553, ((l.v547 as i64).wrapping_add(0_i64)));
            let _ = ((l.v553.wrapping_add(4_i64)), (l.v180 as i64));
            let _ = ((l.v553.wrapping_add(8_i64)), _mm_movelh_ps(&[(l.v223 as i64), (l.v181 as i64)]));
            let _ = ((l.v554.wrapping_add(0_i64)), __PAIR64__(&[(l.v313 as i64), l.v176]));
            let _ = ((((l.v554.wrapping_add(1_i64)) as u32) as i64), l.v179);
            let _ = ((((((l.v554.wrapping_add(1_i64)) as u64) >> 32) as u8) as i64), (l.v312 as i64));
            let _ = (((l.v554.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.src.wrapping_add(0_i64)));
            let _ = ((((((l.v554.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64), (((((l.src.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64));
            let _ = ((((l.v554.wrapping_add(2_i64)) as u32) as i64), ((l.a7 as i64).wrapping_add(0_i64)));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 32) as u16) as i64), (l.v314 as i64));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 48) as u8) as i64), (l.v517 as i64));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), l.v545);
            let _ = ((((l.v554.wrapping_add(3_i64)) as u8) as i64), (l.v228 as i64));
            let _ = ((((((l.v554.wrapping_add(3_i64)) as u64) >> 8) as u8) as i64), (l.v546.wrapping_add(0_i64)));
            let _ = ((((((l.v554.wrapping_add(3_i64)) as u64) >> 16) as u16) as i64), (((((l.v589 as i64) as u64) >> 32) as u16) as i64));
            let _ = (((l.v554.wrapping_add(3_i64)).wrapping_add(2_i64)), (l.v589 as i64));
            let _ = sub_130cf50(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v230 = (l.v179 as i32);
            l.v174 = (0_i64 as i8);
            l.v178 = ((l.v229 as i64) as i8);
            return Some(if (((l.v227 as i64) & 1_i64) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | (((l.v228 as i64) as u8) as i64)));
            l.v173 = (0_i64 as i8);
            l.i = (((((l.i as i64) >> 32) << 32) | (((l.v230 as i64) as u32) as i64)));
            l.v136 = ((l.v224 as i64) as i32);
            l.v175 = ((l.v226 as i64) as i16);
            l.v76 = ((l.v517 as i64) as u8);
            return Some(213);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v231 = (fmax(&[((l.v132 as i64).wrapping_sub((_mm_unpackhi_pd(&[(l.v135 as i64), (l.v135 as i64)]).wrapping_add(0_i64)))), ((1.0_f64).to_bits() as i64)]) as f64);
            l.v232 = (0_i64 as i128);
            let _ = (((l.v232 as i64).wrapping_add(0_i64)), (l.v231 as i64));
            l.v233 = (_mm_sub_ps(&[(l.v74 as i64), (l.v223 as i64)]) as i128);
            l.v234 = (_mm_div_ps(&[(l.v233 as i64), _mm_shuffle_ps(&[(l.v232 as i64), (l.v232 as i64), 0_i64])]) as i128);
            l.v17 = ((if (((l.v228 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.i = l.v179;
            l.v136 = ((l.v224 as i64) as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 116 } else { 175 });
        }
        116 => {
            l.v421 = (_mm_sub_ps(&[(l.v74 as i64), (l.v134 as i64)]) as i128);
            l.v422 = (_mm_mul_ps(&[(l.v421 as i64), (l.v421 as i64)]) as i128);
            let _ = ((l.v231 as i64), (_mm_shuffle_ps(&[(l.v422 as i64), (l.v422 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = ((l.v231 as i64), ((l.v231 as i64).wrapping_add(((l.v422 as i64).wrapping_add(0_i64)))));
            l.v175 = ((l.v226 as i64) as i16);
            return Some(if ((l.v231 as i64) <= ((36.0_f64).to_bits() as i64)) { 117 } else { 118 });
        }
        117 => {
            l.v179 = (((((l.v179 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(169);
        }
        118 => {
            return Some(if ((l.v517 as i64) == 0_i64) { 119 } else { 124 });
        }
        119 => {
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (((l.v178 as i64) & 1_i64) != 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part3(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c7890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11f85d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f0df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130d180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(179);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(173);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v176 == -1_i64) { 125 } else { 168 });
        }
        125 => {
            l.v423 = 0_i64;
            l.v550 = (_mm_and_ps(&[0_i64, (l.v421 as i64)]) as i128);
            l.v588 = (_mm_shuffle_epi32(&[(l.v550 as i64), 85_i64]) as i128);
            l.v583 = ((l.v233 as i64) as i128);
            let _ = (l.s1, (l.v74 as i64));
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v177);
            l.v527 = ((l.v136 as i64) as i32);
            l.v566 = ((l.v134 as i64) as i128);
            l.v565 = ((l.v135 as i64) as i128);
            l.v539 = ((l.v226 as i64) as i16);
            l.v534 = (((l.a7 as i64).wrapping_add(0_i64)) as u32);
            l.v544 = (l.i as u64);
            l.v551 = l.v176;
            l.v568 = ((l.v181 as i64) as i128);
            l.v549 = (((((l.v549 as i64) >> 32) << 32) | (((l.v180 as i64) as u32) as i64)));
            l.v548 = ((l.v132 as i64) as f64);
            l.v567 = ((l.v234 as i64) as i128);
            return Some(if ((l.v588 as i64) >= ((l.v550 as i64).wrapping_add(0_i64))) { 126 } else { 127 });
        }
        126 => {
            l.v421 = (_mm_shuffle_ps(&[(l.v421 as i64), (l.v421 as i64), 85_i64]) as i128);
            return Some(127);
        }
        127 => {
            l.v424 = (_mm_or_ps(&[_mm_and_ps(&[_mm_xor_ps(&[(l.v421 as i64), 0_i64]), 0_i64]), 0_i64]) as i128);
            l.v425 = (_mm_cmpunord_ss(&[(l.v421 as i64), (l.v421 as i64)]) as i128);
            l.v426 = (l.v13.wrapping_add(3080_i64));
            l.v427 = (l.v13.wrapping_add(3088_i64));
            l.v423 = (((((l.v423 as i64) >> 8) << 8) | (((if ((l.v588 as i64) >= ((l.v550 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v428 = (sub_12f0df0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, ({ let _ = (0_i64, [((((l.v425 as i64).wrapping_add(0_i64)) & 2143289344_i64) | _mm_andnot_ps(&[(l.v425 as i64), (l.v424 as i64)]))]); 0_i64 })]) as i32);
            return Some(if ((l.v428 as i64) != -1_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(132);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v429 = l.v426;
            l.v177 = ((l.v547 as i64).wrapping_add(0_i64));
            l.v428 = (sub_12f0df0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), ({ let _ = (if (0_i64 < ((l.v550 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }); 0_i64 })]) as i32);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v74 = (l.s1 as i128);
            l.v136 = ((l.v527 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            l.v135 = ((l.v565 as i64) as i128);
            l.v175 = ((l.v539 as i64) as i16);
            l.a7 = ((l.v534 as i64) as i128);
            l.i = (l.v544 as i64);
            l.v176 = l.v551;
            l.v181 = ((l.v568 as i64) as i128);
            l.v180 = (l.v549 as u32);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (l.v546.wrapping_add(0_i64)));
            l.v132 = ((l.v548 as i64) as f64);
            l.v234 = ((l.v567 as i64) as i128);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v233 = ((l.v583 as i64) as i128);
            return Some(if ((l.v428 as i64) != -1_i64) { 131 } else { 167 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v73);
            l.v549 = (((((l.v549 as i64) >> 32) << 32) | (((l.v428 as i64) as u32) as i64)));
            l.v430 = (l.v13.wrapping_add(5784_i64));
            l.v431 = (l.v13.wrapping_add(5792_i64));
            l.v432 = (l.v13.wrapping_add(5800_i64));
            let _ = ((l.v13.wrapping_add(5784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(5792_i64)), 4_i64);
            let _ = ((l.v13.wrapping_add(5800_i64)), 0_i64);
            return Some(if (l.v432 != 0_i64) { 133 } else { 136 });
        }
        133 => {
            l.v433 = (4_i64.wrapping_mul(l.v432));
            l.v434 = 0_i64;
            return Some(134);
        }
        134 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v434)), 0_i64, 0_i64]);
            l.v434 = (l.v434 as i64).wrapping_add(4_i64);
            return Some(if (l.v433 != l.v434) { 134 } else { 135 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v430 != 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = free(&[0_i64]);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(138);
        }
        138 => {
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v73 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v74 = (l.s1 as i128);
            l.v177 = ((l.v547 as i64).wrapping_add(0_i64));
            l.v136 = ((l.v527 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            l.v135 = ((l.v565 as i64) as i128);
            l.v175 = ((l.v539 as i64) as i16);
            l.a7 = ((l.v534 as i64) as i128);
            l.i = (l.v544 as i64);
            l.v176 = l.v551;
            l.v181 = ((l.v568 as i64) as i128);
            l.v180 = (l.v549 as u32);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (l.v546.wrapping_add(0_i64)));
            l.v132 = ((l.v548 as i64) as f64);
            l.v234 = ((l.v567 as i64) as i128);
            l.v76 = ((l.v517 as i64) as u8);
            l.v233 = ((l.v583 as i64) as i128);
            return Some(139);
        }
        139 => {
            l.v450 = (((l.v180 as i64) & 16777215_i64) as u64);
            l.v178 = (1_i64 as i8);
            return Some(if ((l.v13.wrapping_add(3088_i64)) > (l.v450 as i64)) { 140 } else { 161 });
        }
        140 => {
            l.v451 = (l.v13.wrapping_add(3080_i64));
            l.v452 = (2184_i64.wrapping_mul((l.v450 as i64)));
            return Some(if ((l.v451.wrapping_add((l.v452.wrapping_add(2170_i64)))) == 1_i64) { 141 } else { 160 });
        }
        141 => {
            l.v453 = (l.v452.wrapping_add(l.v451));
            return Some(if ((l.v453.wrapping_add(2175_i64)) == (((((l.v180 as i64) as u64) >> 8) as u8) as i64)) { 142 } else { 159 });
        }
        142 => {
            l.v454 = (l.v453.wrapping_add(2120_i64));
            return Some(if (l.v454 != 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = ((l.v455 as i64), (l.v454.wrapping_add(120_i64)));
            let _ = ((l.v456 as i64), (l.v454.wrapping_add(124_i64)));
            return Some(145);
        }
        144 => {
            l.v456 = (((0.0_f64).to_bits() as i64) as f64);
            l.v455 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(145);
        }
        145 => {
            l.v488 = (l.v453.wrapping_add(1904_i64));
            l.v489 = ((l.v488.wrapping_add(1565_i64)) as u8);
            return Some(if ((l.v488.wrapping_add(1564_i64)) >= 3_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = ((l.v455 as i64), ((l.v455 as i64).wrapping_sub(((l.v233 as i64).wrapping_add(0_i64)))));
            return Some(147);
        }
        147 => {
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v177);
            let _ = (l.s1, (l.v74 as i64));
            l.v529 = ((l.v136 as i64) as i32);
            l.v566 = ((l.v134 as i64) as i128);
            l.v565 = ((l.v135 as i64) as i128);
            l.v541 = ((l.v175 as i64) as i16);
            l.v536 = (((l.a7 as i64).wrapping_add(0_i64)) as u32);
            l.v544 = (l.i as u64);
            l.v551 = l.v176;
            l.v568 = ((l.v181 as i64) as i128);
            l.v548 = ((l.v132 as i64) as f64);
            l.v567 = ((l.v234 as i64) as i128);
            l.v490 = (l.v179 as i32);
            return Some(if ((l.v489 as i64) >= 3_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = ((l.v456 as i64), ((l.v456 as i64).wrapping_sub((_mm_shuffle_ps(&[(l.v233 as i64), (l.v233 as i64), 85_i64]).wrapping_add(0_i64)))));
            return Some(149);
        }
        149 => {
            l.v491 = ((l.v180 as i64) as u32);
            let _ = sub_11f85d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v180 = ((l.v491 as i64) as u32);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v74 = (l.s1 as i128);
            l.v177 = ((l.v547 as i64).wrapping_add(0_i64));
            l.v136 = ((l.v529 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            l.v135 = ((l.v565 as i64) as i128);
            l.v175 = ((l.v541 as i64) as i16);
            l.a7 = ((l.v536 as i64) as i128);
            l.i = (l.v544 as i64);
            l.v176 = l.v551;
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (l.v546.wrapping_add(0_i64)));
            l.v132 = ((l.v548 as i64) as f64);
            l.v179 = (((((l.v179 as i64) >> 32) << 32) | (((l.v490 as i64) as u32) as i64)));
            l.v457 = (_mm_mul_ps(&[(l.v568 as i64), 0_i64]) as i128);
            l.v458 = (_mm_mul_ps(&[(l.v567 as i64), 0_i64]) as i128);
            return Some(if (l.v551 == -1_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(186);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v459 = ((l.v176 & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) > (l.v459 as i64)) { 154 } else { 157 });
        }
        154 => {
            l.v460 = (l.v13.wrapping_add(3080_i64));
            l.v461 = (2184_i64.wrapping_mul((l.v459 as i64)));
            return Some(if (((l.v460.wrapping_add((l.v461.wrapping_add(2170_i64)))) == 1_i64) && ((l.v461.wrapping_add((l.v460.wrapping_add(2175_i64)))) == ((((l.v176 as u64) >> 24) as u8) as i64))) { 155 } else { 156 });
        }
        155 => {
            l.v462 = (l.v179 as i32);
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v177);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v73);
            let _ = (l.s1, (l.v74 as i64));
            l.v528 = ((l.v136 as i64) as i32);
            l.v566 = ((l.v134 as i64) as i128);
            l.v565 = ((l.v135 as i64) as i128);
            l.v540 = ((l.v175 as i64) as i16);
            l.v535 = (((l.a7 as i64).wrapping_add(0_i64)) as u32);
            l.v544 = (l.i as u64);
            l.v463 = l.v176;
            l.v568 = ((l.v457 as i64) as i128);
            l.v464 = ((l.v180 as i64) as u32);
            l.v548 = ((l.v132 as i64) as f64);
            l.v567 = ((l.v458 as i64) as i128);
            let _ = sub_130d180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_12f5770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v179 = (((((l.v179 as i64) >> 32) << 32) | (((l.v462 as i64) as u32) as i64)));
            l.v458 = ((l.v567 as i64) as i128);
            l.v180 = ((l.v464 as i64) as u32);
            l.v457 = ((l.v568 as i64) as i128);
            l.v176 = l.v463;
            l.i = (l.v544 as i64);
            l.a7 = ((l.v535 as i64) as i128);
            l.v175 = ((l.v540 as i64) as i16);
            l.v135 = ((l.v565 as i64) as i128);
            l.v134 = ((l.v566 as i64) as i128);
            l.v136 = ((l.v528 as i64) as i32);
            l.v74 = (l.s1 as i128);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v73 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v177 = ((l.v547 as i64).wrapping_add(0_i64));
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(186);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part4(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ea890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v457 = (_mm_mul_ps(&[(l.v181 as i64), 0_i64]) as i128);
            l.v458 = (_mm_mul_ps(&[(l.v234 as i64), 0_i64]) as i128);
            return Some(if (l.v176 == -1_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(186);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(153);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if (((l.v178 as i64) & 1_i64) != 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(179);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v178 = (0_i64 as i8);
            l.v76 = ((l.v517 as i64) as u8);
            return Some(162);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v175 = ((l.v226 as i64) as i16);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (((l.v178 as i64) & 1_i64) == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(173);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if ((l.v180 as i64) != -1_i64) { 180 } else { 182 });
        }
        180 => {
            l.v76 = ((l.v517 as i64) as u8);
            return Some(139);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v178 = (1_i64 as i8);
            l.v180 = (-1_i64 as u32);
            l.v76 = ((l.v517 as i64) as u8);
            l.v457 = (_mm_mul_ps(&[(l.v181 as i64), 0_i64]) as i128);
            l.v458 = (_mm_mul_ps(&[(l.v234 as i64), 0_i64]) as i128);
            return Some(if (l.v176 != -1_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(153);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v181 = (_mm_add_ps(&[(l.v457 as i64), (l.v458 as i64)]) as i128);
            return Some(if ((l.v76 as i64) != 0_i64) { 187 } else { 189 });
        }
        187 => {
            l.v174 = (1_i64 as i8);
            l.v173 = (1_i64 as i8);
            return Some(213);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = (((l.v567 as i64).wrapping_add(0_i64)), l.v179);
            l.v548 = ((l.v132 as i64) as f64);
            l.v549 = (((((l.v549 as i64) >> 32) << 32) | (((l.v180 as i64) as u32) as i64)));
            l.v568 = ((l.v181 as i64) as i128);
            l.v551 = l.v176;
            l.v544 = (l.i as u64);
            l.v537 = (((l.a7 as i64).wrapping_add(0_i64)) as u32);
            l.v542 = ((l.v175 as i64) as i16);
            l.v565 = ((l.v135 as i64) as i128);
            l.v566 = ((l.v134 as i64) as i128);
            l.v530 = ((l.v136 as i64) as i32);
            let _ = (l.s1, (l.v74 as i64));
            return Some(if (sub_11ea890(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3080_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3088_i64))]); 0_i64 }), 0_i64]) == 0_i64) { 190 } else { 192 });
        }
        190 => {
            l.v174 = (1_i64 as i8);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v74 = (l.s1 as i128);
            l.v136 = ((l.v530 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            let _ = (((l.v135 as i64).wrapping_add(0_i64)), ((l.v565 as i64).wrapping_add(0_i64)));
            l.v175 = ((l.v542 as i64) as i16);
            l.a7 = ((l.v537 as i64) as i128);
            l.i = (((((l.i as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            l.v176 = (((((l.v176 as i64) >> 32) << 32) | ((l.v551 as u32) as i64)));
            l.v181 = ((l.v568 as i64) as i128);
            l.v180 = (l.v549 as u32);
            l.v132 = ((l.v548 as i64) as f64);
            l.v173 = (1_i64 as i8);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((((l.v567 as i64).wrapping_add(0_i64)) as u8) as i64)));
            return Some(213);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v177);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v74 = (l.s1 as i128);
            l.v136 = ((l.v530 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            let _ = (((l.v135 as i64).wrapping_add(0_i64)), ((l.v565 as i64).wrapping_add(0_i64)));
            l.v175 = ((l.v542 as i64) as i16);
            l.a7 = ((l.v537 as i64) as i128);
            l.i = (((((l.i as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            l.v176 = (((((l.v176 as i64) >> 32) << 32) | ((l.v551 as u32) as i64)));
            l.v180 = (l.v549 as u32);
            l.v132 = ((l.v548 as i64) as f64);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((((l.v567 as i64).wrapping_add(0_i64)) as u8) as i64)));
            return Some(if ((l.v13.wrapping_add(7108_i64)) != l.v177) { 193 } else { 195 });
        }
        193 => {
            l.v174 = (1_i64 as i8);
            l.v177 = (((((l.v177 as i64) >> 32) << 32) | ((((l.v547 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v181 = ((l.v568 as i64) as i128);
            l.v173 = (1_i64 as i8);
            return Some(213);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v492 = (l.v13.wrapping_add(5704_i64));
            return Some(if (l.v492 != 0_i64) { 196 } else { 203 });
        }
        196 => {
            l.v493 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v13.wrapping_add(7104_i64)), (l.v13.wrapping_add(7104_i64)), 0_i64]), l.s1]) as i128);
            l.v494 = (l.v13.wrapping_add(5696_i64));
            l.v495 = (80_i64.wrapping_mul(l.v492));
            return Some(197);
        }
        197 => {
            return Some(if (((l.v494.wrapping_add(4_i64)).wrapping_add(2_i64)) != ((l.v547 as i64).wrapping_add(0_i64))) { 198 } else { 202 });
        }
        198 => {
            l.v494 = (l.v494 as i64).wrapping_add(5_i64);
            l.v495 = (l.v495 as i64).wrapping_sub(80_i64);
            return Some(if (l.v495 == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(204);
        }
        _ => None,
    }
}

// split-helper 6/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part5(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c4da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1181dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130cf50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(197);
        }
        202 => {
            l.v498 = (_mm_sub_ps(&[(l.v493 as i64), ((l.v494.wrapping_add(4_i64)).wrapping_add(0_i64))]) as i128);
            l.v499 = (_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v498 as i64), (l.v498 as i64)]), l.v494]) as i128);
            l.v497 = (_mm_sub_ps(&[_mm_add_ps(&[_mm_add_ps(&[_mm_unpackhi_pd(&[(l.v499 as i64), (l.v499 as i64)]), (l.v499 as i64)]), ((l.v494.wrapping_add(1_i64)).wrapping_add(0_i64))]), ((l.v494.wrapping_add(2_i64)).wrapping_add(0_i64))]) as i128);
            l.v496 = (((l.v547 as i64).wrapping_add(0_i64)) as i32);
            return Some(205);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v496 = (((l.v547 as i64).wrapping_add(0_i64)) as i32);
            let _ = sub_11c2ea0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v497 = (_mm_sub_ps(&[l.s1, _mm_and_si128(&[_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[(0_i64.wrapping_add(0_i64))]), 0_i64]), 31_i64]), 31_i64]), _mm_loadl_epi64(&[(0_i64.wrapping_add(4_i64))])])]) as i128);
            return Some(205);
        }
        205 => {
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v73);
            l.v315 = (((l.v496 as i64) & 16777215_i64) as u64);
            l.v480 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v480 as i64) <= (l.v315 as i64)) { 206 } else { 208 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(208);
        }
        208 => {
            l.v500 = (l.v13.wrapping_add(3080_i64));
            l.v501 = (l.v500.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(2120_i64))));
            return Some(if ((l.v501 != 0_i64) && ((l.v501.wrapping_add(48_i64)) != 0_i64)) { 209 } else { 212 });
        }
        209 => {
            l.v502 = (sub_10c4da0(&[((0_i64.wrapping_add(0_i64)).wrapping_sub(((l.v500.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(1604_i64)))).wrapping_add((l.v500.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(1588_i64)))))))), ((({ let _ = (0_i64, [(l.v497 as i64), (l.v497 as i64), 85_i64]); 0_i64 }).wrapping_add(0_i64)).wrapping_sub(((l.v500.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(1612_i64)))).wrapping_add((l.v500.wrapping_add(((2184_i64.wrapping_mul((l.v315 as i64))).wrapping_add(1596_i64))))))))]) as u64);
            l.v503 = (l.v501.wrapping_add(48_i64));
            return Some(if ((l.v503.wrapping_add(1464_i64)) < (l.v502 as i64)) { 210 } else { 211 });
        }
        210 => {
            l.v502 = ((l.v503.wrapping_add(1464_i64)) as u64);
            return Some(211);
        }
        211 => {
            let _ = ((l.v503.wrapping_add(1520_i64)), (l.v502 as i64));
            return Some(212);
        }
        212 => {
            l.v177 = (((((l.v177 as i64) >> 32) << 32) | ((((l.v547 as i64).wrapping_add(0_i64)) as u32) as i64)));
            let _ = sub_1181dc0(&[0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v173 = (1_i64 as i8);
            l.v174 = (1_i64 as i8);
            l.v133 = (l.v13.wrapping_add(1456_i64));
            l.v73 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v74 = (l.s1 as i128);
            l.v136 = ((l.v530 as i64) as i32);
            l.v134 = ((l.v566 as i64) as i128);
            let _ = (((l.v135 as i64).wrapping_add(0_i64)), ((l.v565 as i64).wrapping_add(0_i64)));
            l.v175 = ((l.v542 as i64) as i16);
            l.a7 = ((l.v537 as i64) as i128);
            l.i = (((((l.i as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            l.v176 = (((((l.v176 as i64) >> 32) << 32) | ((l.v551 as u32) as i64)));
            l.v181 = ((l.v568 as i64) as i128);
            l.v180 = (l.v549 as u32);
            l.v132 = ((l.v548 as i64) as f64);
            l.v179 = (((((l.v179 as i64) >> 8) << 8) | ((((l.v567 as i64).wrapping_add(0_i64)) as u8) as i64)));
            return Some(213);
        }
        213 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v135 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v132 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_movelh_ps(&[(l.v74 as i64), (l.v134 as i64)]));
            let _ = (l.v553, l.v177);
            let _ = ((l.v553.wrapping_add(4_i64)), (l.v180 as i64));
            let _ = (l.s1, (l.v74 as i64));
            let _ = ((l.v553.wrapping_add(8_i64)), _mm_movelh_ps(&[(l.v74 as i64), (l.v181 as i64)]));
            let _ = ((l.v554.wrapping_add(0_i64)), __PAIR64__(&[(l.v136 as i64), l.v176]));
            let _ = ((((l.v554.wrapping_add(1_i64)) as u32) as i64), l.i);
            let _ = ((((((l.v554.wrapping_add(1_i64)) as u64) >> 32) as u8) as i64), 2_i64);
            let _ = (((l.v554.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.src.wrapping_add(0_i64)));
            let _ = ((((((l.v554.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64), (((((l.src.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64));
            let _ = ((((l.v554.wrapping_add(2_i64)) as u32) as i64), _mm_cvtsi128_si32(&[(l.a7 as i64)]));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 32) as u16) as i64), (l.v175 as i64));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 48) as u8) as i64), (l.v76 as i64));
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), (l.v174 as i64));
            let _ = ((((l.v554.wrapping_add(3_i64)) as u8) as i64), l.v179);
            let _ = ((((((l.v554.wrapping_add(3_i64)) as u64) >> 8) as u8) as i64), (l.v178 as i64));
            let _ = ((((((l.v554.wrapping_add(3_i64)) as u64) >> 16) as u16) as i64), (((((l.v589 as i64) as u64) >> 32) as u16) as i64));
            let _ = (((l.v554.wrapping_add(3_i64)).wrapping_add(2_i64)), (l.v589 as i64));
            let _ = sub_130cf50(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v184 = ((l.v173 as i64) as i8);
            return Some(if (((l.v173 as i64) == 0_i64) || ({ let _ = ({ l.v185 = (l.v177 as u32); (l.v185 as i64) }); (((l.v178 as i64) & 1_i64) == 0_i64) })) { 214 } else { 215 });
        }
        214 => {
            l.v186 = ((l.v184 as i64) as i8);
            l.v187 = (sub_11c6130(&[0_i64]) as u32);
            l.v184 = ((l.v186 as i64) as i8);
            l.v185 = ((l.v187 as i64) as u32);
            return Some(215);
        }
        215 => {
            l.v188 = (l.v177 as u32);
            l.v189 = ((l.v76 as i64) as u32);
            l.v190 = (l.v546 as f32);
            return Some(if (((l.v184 as i64) | (if ((l.v76 as i64) != 1_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 216 } else { 217 });
        }
        216 => {
            l.v191 = l.v73;
            l.v192 = (l.v76 as i64);
            l.v193 = l.v73;
            l.v194 = ((l.v184 as i64) as i8);
            let _ = sub_11c6490(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v184 = ((l.v194 as i64) as i8);
            l.v73 = l.v193;
            l.v76 = ((l.v517 as i64) as u8);
            l.v190 = (l.v546 as f32);
            return Some(217);
        }
        217 => {
            l.v195 = l.v73;
            l.v196 = ((if ((l.v76 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v197 = ((l.v188 as i64) as u32);
            return Some(if ((l.v188 as i64) == -1_i64) { 218 } else { 219 });
        }
        218 => {
            l.v197 = ((l.v185 as i64) as u32);
            return Some(219);
        }
        219 => {
            return Some(if ((l.v184 as i64) == 0_i64) { 220 } else { 221 });
        }
        220 => {
            l.v197 = ((l.v185 as i64) as u32);
            return Some(221);
        }
        221 => {
            l.v198 = ((l.v184 as i64) as i8);
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v198 as i64) | (l.v196 as i64)) != 0_i64) { 222 } else { 225 });
        }
        222 => {
            l.v199 = 20_i64;
            return Some(if ((l.v517 as i64) == 0_i64) { 223 } else { 224 });
        }
        223 => {
            l.v199 = 13_i64;
            return Some(224);
        }
        224 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(225);
        }
        225 => {
            l.v171 = ((if (((l.v185 as i64) != -1_i64) && (((l.v185 as i64) != (l.v13.wrapping_add(3488_i64))) && ((l.v185 as i64) != (l.v13.wrapping_add(7092_i64))))) { 1_i64 } else { 0_i64 }) as i8);
            l.p_ptr = 0_i64;
            return Some(226);
        }
        226 => {
            let _ = sub_11ac550(&[0_i64]);
            l.v19 = ((l.v171 as i64) as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v86 = (l.a2.wrapping_add(2_i64));
            l.v87 = ((l.a2.wrapping_add(4_i64)) as i128);
            l.v88 = (_mm_shuffle_ps(&[(l.v87 as i64), (l.v87 as i64), 85_i64]) as i128);
            l.v89 = ((l.a2.wrapping_add(1_i64)) as u8);
            return Some(if ((l.v89 as i64) == 0_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = ((l.v13.wrapping_add(2168_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(2176_i64)), l.v86);
            let _ = _mm_storel_ps(&[(l.v13.wrapping_add(2184_i64)), (l.v87 as i64)]);
            return Some(230);
        }
        230 => {
            l.v90 = ((l.a2.wrapping_add(6_i64)) as i32);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.a2.wrapping_add(7_i64)));
            return Some(if ((l.v13.wrapping_add(6712_i64)) != 1_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(246);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v91 = (l.v13.wrapping_add(6120_i64));
            return Some(if (l.v91 == 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(245);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v11 = (l.v13.wrapping_add(6716_i64));
            l.v92 = (l.v13.wrapping_add(6112_i64));
            l.v93 = (32_i64.wrapping_mul(l.v91));
            return Some(237);
        }
        237 => {
            return Some(if true { 238 } else { 398 });
        }
        238 => {
            l.v94 = ((l.v92.wrapping_add(12_i64)) as f32);
            return Some(if (((l.v87 as i64).wrapping_add(0_i64)) >= (l.v94 as i64)) { 239 } else { 243 });
        }
        239 => {
            l.v95 = ((l.v92.wrapping_add(16_i64)) as f32);
            return Some(if (((l.v88 as i64) >= (l.v95 as i64)) && ((((l.v94 as i64).wrapping_add((l.v92.wrapping_add(20_i64)))) >= ((l.v87 as i64).wrapping_add(0_i64))) && (((l.v95 as i64).wrapping_add((l.v92.wrapping_add(24_i64)))) >= (l.v88 as i64)))) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part6(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130cf50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        240 => {
            return Some(398);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v92 = (l.v92 as i64).wrapping_add(32_i64);
            l.v93 = (l.v93 as i64).wrapping_sub(32_i64);
            return Some(if (l.v93 == 0_i64) { 244 } else { 397 });
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = ((l.v13.wrapping_add(6712_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(7088_i64)), 2_i64);
            return Some(246);
        }
        246 => {
            l.v544 = ((((((l.v544 as i64) >> 32) << 32) | (((l.v90 as i64) as u32) as i64))) as u64);
            l.v547 = ((l.v88 as i64) as i128);
            l.v545 = l.a3;
            let _ = ((l.v546.wrapping_add(0_i64)), (l.v13.wrapping_add(6952_i64)));
            l.v215 = (l.v13.wrapping_add(5728_i64));
            l.v216 = ((l.v215.wrapping_shl((6_i64 as u32))) as u64);
            let _ = (l.s1, (l.v87 as i64));
            l.v518 = ((l.v89 as i64) as u8);
            return Some(if (l.v215 != 0_i64) { 247 } else { 256 });
        }
        247 => {
            l.v217 = (l.v13.wrapping_add(5720_i64));
            l.v218 = malloc(&[0_i64]);
            return Some(if (l.v218 != 0_i64) { 248 } else { 253 });
        }
        248 => {
            l.v84 = l.v218;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v89 = ((l.v518 as i64) as u8);
            l.v87 = (l.s1 as i128);
            return Some(if ((l.v518 as i64) == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(258);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(278);
        }
        252 => {
            return Some(253);
        }
        253 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(254);
        }
        254 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(255);
        }
        255 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(256);
        }
        256 => {
            return Some(if ((l.v89 as i64) == 0_i64) { 257 } else { 280 });
        }
        257 => {
            l.v84 = 0_i64;
            return Some(258);
        }
        258 => {
            l.v249 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v13.wrapping_add(7104_i64)), (l.v13.wrapping_add(7104_i64)), 0_i64]), (l.v87 as i64)]) as i128);
            return Some(259);
        }
        259 => {
            return Some(if ((l.v216 as i64) != 0_i64) { 260 } else { 276 });
        }
        260 => {
            l.v250 = ((l.v84.wrapping_add(((l.v216 as i64).wrapping_sub(4_i64)))) as i8);
            return Some(if ((l.v250 as i64) == 2_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(276);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v251 = ((l.v84.wrapping_add(((l.v216 as i64).wrapping_sub(64_i64)))) as i128);
            l.v252 = (_mm_sub_ps(&[(l.v249 as i64), (l.v84.wrapping_add(((l.v216 as i64).wrapping_sub(16_i64))))]) as i128);
            l.v253 = (_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v252 as i64), (l.v252 as i64)]), (l.v84.wrapping_add(((l.v216 as i64).wrapping_sub(48_i64))))]) as i128);
            l.v254 = (_mm_add_ps(&[_mm_movelh_ps(&[(l.v251 as i64), _mm_add_ps(&[_mm_unpackhi_pd(&[(l.v253 as i64), (l.v253 as i64)]), (l.v253 as i64)])]), _mm_loadh_ps(&[(l.v84.wrapping_add(((l.v216 as i64).wrapping_sub(32_i64))))])]) as i128);
            l.v216 = ((l.v216 as i64).wrapping_sub(64_i64) as u64);
            return Some(if (_mm_movemask_ps(&[_mm_cmpnle_ps(&[_mm_shuffle_ps(&[(l.v254 as i64), (l.v251 as i64), 78_i64]), (l.v254 as i64)])]) == 0_i64) { 264 } else { 275 });
        }
        264 => {
            l.v255 = ((l.v84.wrapping_add(((l.v216 as i64).wrapping_add(56_i64)))) as i32);
            return Some(if (((l.v250 as i64) & 1_i64) != 0_i64) { 265 } else { 266 });
        }
        265 => {
            l.v256 = (((_mm_shuffle_ps(&[(l.v254 as i64), (l.v254 as i64), 255_i64]).wrapping_add(0_i64)).wrapping_sub((l.v84.wrapping_add(((l.v216 as i64).wrapping_add(4_i64)))))) as f32);
            return Some(267);
        }
        266 => {
            l.v256 = (((_mm_movehl_ps(&[(l.v254 as i64), (l.v254 as i64)]).wrapping_add(0_i64)).wrapping_sub(((l.v251 as i64).wrapping_add(0_i64)))) as f32);
            return Some(267);
        }
        267 => {
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_move_epi64(&[(l.v87 as i64)]));
            let _ = ((l.v574.wrapping_add(20_i64)), 0_i64);
            let _ = (l.v573, -1_i64);
            let _ = ((l.v574.wrapping_add(22_i64)), 256_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v573.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v574, -1_i64);
            let _ = ((l.v574.wrapping_add(8_i64)), (l.v255 as i64));
            let _ = ((l.v574.wrapping_add(12_i64)), (l.v250 as i64));
            let _ = ((l.v574.wrapping_add(16_i64)), (l.v256 as i64));
            let _ = sub_130cf50(&[0_i64, (0_i64.wrapping_add(1456_i64)), 0_i64, 0_i64]);
            l.v19 = (1_i64 as i8);
            return Some(if (l.v215 == 0_i64) { 268 } else { 270 });
        }
        268 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v466 = l.v84;
            return Some(272);
        }
        272 => {
            let _ = free(&[0_i64]);
            return Some(273);
        }
        273 => {
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(259);
        }
        276 => {
            return Some(if (l.v215 != 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = free(&[0_i64]);
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part7(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c7890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v274 = (sub_11c6130(&[0_i64]) as u32);
            l.si128 = (_mm_load_si128(&[l.s1]) as i128);
            l.v277 = ((l.v274 as i64) as u32);
            l.v278 = ((l.v544 as i64) as i16);
            return Some(if ((l.v544 as i64) == 5_i64) { 281 } else { 282 });
        }
        281 => {
            l.v278 = (((l.v550 as i64).wrapping_add(0_i64)) as i16);
            return Some(282);
        }
        282 => {
            l.v592 = (1_i64 as i8);
            let _ = ((l.v591.wrapping_add(46_i64)), (l.v89 as i64));
            let _ = ((l.v591.wrapping_add(44_i64)), (l.v278 as i64));
            l.v590 = (_mm_unpacklo_epi64(&[(l.si128 as i64), (l.si128 as i64)]) as i128);
            l.v279 = (l.v546.wrapping_add(0_i64));
            let _ = ((l.v589 as i64), (l.v546.wrapping_add(0_i64)));
            let _ = (l.v591, (l.v277 as i64));
            let _ = (l.v593, 0_i64);
            let _ = ((l.v591.wrapping_add(4_i64)), -1_i64);
            let _ = ((l.v591.wrapping_add(8_i64)), _mm_move_epi64(&[(l.si128 as i64)]));
            let _ = (((l.v589 as i64).wrapping_add(1_i64)), (l.v546.wrapping_add(0_i64)));
            let _ = ((l.v591.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.v591.wrapping_add(36_i64)), 2_i64);
            l.v280 = l.v545;
            return Some(if ((l.v277 as i64) != -1_i64) { 283 } else { 304 });
        }
        283 => {
            l.v281 = (l.v13.wrapping_add(3080_i64));
            l.v282 = ((l.v277 as i64) as u32);
            return Some(284);
        }
        284 => {
            return Some(if true { 285 } else { 303 });
        }
        285 => {
            l.v283 = (((l.v282 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) <= (l.v283 as i64)) { 286 } else { 288 });
        }
        286 => {
            return Some(305);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v284 = (2184_i64.wrapping_mul((l.v283 as i64)));
            return Some(if ((l.v281.wrapping_add((l.v284.wrapping_add(2170_i64)))) != 1_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(305);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v285 = (l.v281.wrapping_add(l.v284));
            return Some(if ((l.v285.wrapping_add(2175_i64)) != (((((l.v282 as i64) as u64) >> 8) as u8) as i64)) { 292 } else { 294 });
        }
        292 => {
            return Some(305);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if (((l.v285.wrapping_add(2174_i64)) == 12_i64) && (((l.v285.wrapping_add(1904_i64)).wrapping_add(1565_i64)) >= 3_i64)) { 295 } else { 299 });
        }
        295 => {
            l.v286 = (l.v285.wrapping_add(2120_i64));
            return Some(if ((l.v286 != 0_i64) && (((l.v286.wrapping_add(140_i64)).wrapping_sub((l.v286.wrapping_add(148_i64)))) > ((0.5_f64).to_bits() as i64))) { 296 } else { 298 });
        }
        296 => {
            return Some(303);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v282 = ((l.v285.wrapping_add(2136_i64)) as u32);
            return Some(if ((l.v282 as i64) == -1_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(305);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(284);
        }
        303 => {
            let _ = ((l.v286.wrapping_add(152_i64)), 0_i64);
            let _ = ((l.v286.wrapping_add(128_i64)), 0_i64);
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(if ((l.v89 as i64) == 1_i64) { 306 } else { 307 });
        }
        306 => {
            let _ = sub_11c6490(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [l.s1]); 0_i64 }), ({ let _ = (0_i64, [(l.v547 as i64)]); 0_i64 }), 0_i64, 0_i64]);
            return Some(307);
        }
        307 => {
            l.v532 = ((l.v277 as i64) as u32);
            let _ = sub_11c6ab0(&[0_i64, (0_i64.wrapping_add(3072_i64)), 0_i64]);
            l.v288 = (l.v13.wrapping_add(5784_i64));
            l.v289 = (l.v13.wrapping_add(5792_i64));
            l.v290 = (l.v13.wrapping_add(5800_i64));
            let _ = ((l.v13.wrapping_add(5784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(5792_i64)), 4_i64);
            let _ = ((l.v13.wrapping_add(5800_i64)), 0_i64);
            return Some(if (l.v290 != 0_i64) { 308 } else { 311 });
        }
        308 => {
            l.v291 = (4_i64.wrapping_mul(l.v290));
            l.v292 = 0_i64;
            return Some(309);
        }
        309 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v292)), 0_i64, 0_i64]);
            l.v292 = (l.v292 as i64).wrapping_add(4_i64);
            return Some(if (l.v291 != l.v292) { 309 } else { 310 });
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v293 = l.v86;
            return Some(if (l.v288 != 0_i64) { 312 } else { 313 });
        }
        312 => {
            let _ = free(&[0_i64]);
            return Some(313);
        }
        313 => {
            l.v294 = l.v571;
            return Some(if (l.v571 != 0_i64) { 314 } else { 323 });
        }
        314 => {
            l.v295 = (l.src.wrapping_add(1_i64));
            l.v11 = (4_i64.wrapping_mul(l.v571));
            l.v296 = 0_i64;
            return Some(315);
        }
        315 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v296)), 0_i64, 0_i64]);
            l.v296 = (l.v296 as i64).wrapping_add(4_i64);
            return Some(if (l.v11 != l.v296) { 315 } else { 316 });
        }
        316 => {
            l.v297 = malloc(&[(0_i64.wrapping_mul(l.v294))]);
            return Some(if (l.v297 == 0_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(254);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v298 = l.v297;
            let _ = memcpy(&[0_i64, 0_i64, (0_i64.wrapping_mul(l.v294))]);
            l.v299 = ((l.v532 as i64) as u32);
            return Some(if ((l.v13.wrapping_add(5784_i64)) != 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part8(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11cd290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dd903 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(5792_i64))]); 0_i64 })]);
            return Some(322);
        }
        322 => {
            return Some(327);
        }
        323 => {
            l.v298 = 4_i64;
            l.v299 = ((l.v532 as i64) as u32);
            return Some(if ((l.v13.wrapping_add(5784_i64)) != 0_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(321);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            let _ = ((l.v13.wrapping_add(5784_i64)), l.v294);
            let _ = ((l.v13.wrapping_add(5792_i64)), l.v298);
            let _ = ((l.v13.wrapping_add(5800_i64)), l.v294);
            return Some(if (0_i64 != 0_i64) { 328 } else { 329 });
        }
        328 => {
            let _ = sub_1dd903(&[0_i64]);
            return Some(329);
        }
        329 => {
            let _ = ((l.v546.wrapping_add(0_i64)), (l.src.wrapping_add(1_i64)));
            l.v300 = l.v293;
            return Some(if (l.v571 != 0_i64) { 330 } else { 340 });
        }
        330 => {
            l.v301 = (4_i64.wrapping_mul(l.v571));
            l.v302 = 0_i64;
            return Some(331);
        }
        331 => {
            return Some(if true { 332 } else { 339 });
        }
        332 => {
            l.v303 = (((l.v546.wrapping_add(0_i64)).wrapping_add(l.v302)) as u32);
            return Some(if (sub_12f5590(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3080_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3088_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(339);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v302 = (l.v302 as i64).wrapping_add(4_i64);
            return Some(if (l.v301 == l.v302) { 336 } else { 338 });
        }
        336 => {
            return Some(341);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(331);
        }
        339 => {
            return Some(342);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v303 = (-1_i64 as u32);
            return Some(342);
        }
        342 => {
            l.v304 = ((l.v544 as i64) as u32);
            return Some(if ((l.v544 as i64) != 0_i64) { 343 } else { 348 });
        }
        343 => {
            l.v305 = ((l.v518 as i64) as u8);
            return Some(if ((l.v518 as i64) == 0_i64) { 344 } else { 346 });
        }
        344 => {
            l.v525 = (0_i64 as i8);
            return Some(378);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = sub_11cd290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [l.s1]); 0_i64 }), ({ let _ = (0_i64, [(l.v547 as i64)]); 0_i64 })]);
            return Some(352);
        }
        348 => {
            l.v305 = ((l.v518 as i64) as u8);
            return Some(if ((l.v518 as i64) != 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(347);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(if ((l.v299 as i64) == -1_i64) { 353 } else { 354 });
        }
        353 => {
            l.v525 = (1_i64 as i8);
            return Some(377);
        }
        354 => {
            l.v306 = (((l.v299 as i64) & 16777215_i64) as u64);
            l.v307 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v307 as i64) <= (l.v306 as i64)) { 355 } else { 357 });
        }
        355 => {
            return Some(255);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v525 = (1_i64 as i8);
            l.v308 = (l.v13.wrapping_add(3080_i64));
            return Some(if ((l.v308.wrapping_add(((2184_i64.wrapping_mul((l.v306 as i64))).wrapping_add(2152_i64)))) == 0_i64) { 358 } else { 375 });
        }
        358 => {
            l.v309 = ((2184_i64.wrapping_mul((l.v306 as i64))).wrapping_add(l.v308));
            l.v310 = ((l.v309.wrapping_add(2008_i64)) as u64);
            return Some(if ((l.v310 as i64) < 3_i64) { 359 } else { 360 });
        }
        359 => {
            l.v311 = (l.v309.wrapping_add(1944_i64));
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 10/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part9(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1187480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11cd290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f40b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130cf50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130d180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v311 = (l.v309.wrapping_add(1944_i64));
            l.v310 = ((l.v309.wrapping_add(1952_i64)) as u64);
            return Some(361);
        }
        361 => {
            l.v344 = (l.v311.wrapping_sub(32_i64));
            l.v345 = (32_i64.wrapping_mul((l.v310 as i64)));
            return Some(362);
        }
        362 => {
            return Some(if (l.v345 == 0_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(376);
        }
        364 => {
            return Some(365);
        }
        365 => {
            l.v346 = (l.v344.wrapping_add(32_i64));
            l.v345 = (l.v345 as i64).wrapping_sub(32_i64);
            l.v17 = ((if ((l.v344.wrapping_add(32_i64)) == DWORD1(&[0_i64])) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v344 = (l.v344 as i64).wrapping_add(32_i64);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 362 } else { 366 });
        }
        366 => {
            l.v347 = (l.v346.wrapping_add(8_i64));
            l.v348 = ((l.v346.wrapping_add(31_i64)) as u8);
            l.v349 = (24_i64 as u8);
            return Some(if (((l.v348 as i64).wrapping_add(64_i64)) < 24_i64) { 367 } else { 368 });
        }
        367 => {
            l.v349 = (((l.v348 as i64).wrapping_add(64_i64)) as u8);
            return Some(368);
        }
        368 => {
            l.v350 = ((if ((l.v348 as i64) < 216_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v348 as i64) >= 216_i64) { 369 } else { 370 });
        }
        369 => {
            l.v347 = (l.v346.wrapping_add(8_i64));
            return Some(370);
        }
        370 => {
            l.v351 = (l.v349 as i64);
            return Some(if (!((l.v350 as i64) != 0_i64)) { 371 } else { 372 });
        }
        371 => {
            l.v351 = (l.v346.wrapping_add(16_i64));
            return Some(372);
        }
        372 => {
            return Some(if ((l.v347 != 0_i64) && ((l.v351 == 5_i64) && ((bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) && ((l.v309.wrapping_add(2173_i64)) == 0_i64)))) { 373 } else { 374 });
        }
        373 => {
            let _ = ((l.v591.wrapping_add(24_i64)), (l.v299 as i64));
            let _ = sub_130d180(&[0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [l.s1]); 0_i64 }), ({ let _ = (0_i64, [(l.v547 as i64)]); 0_i64 })]);
            let _ = sub_12f5770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v305 = ((l.v518 as i64) as u8);
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = sub_130cf50(&[0_i64, (0_i64.wrapping_add(1456_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v304 as i64) == 5_i64) { 379 } else { 380 });
        }
        379 => {
            l.v304 = (((l.v550 as i64).wrapping_add(0_i64)) as u32);
            return Some(380);
        }
        380 => {
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v352 = ((l.v13.wrapping_add(7032_i64)).wrapping_add(1_i64));
            l.v353 = l.v545;
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v354 = (((l.v13.wrapping_add(16_i64)) & (if ((l.v13.wrapping_add(24_i64)) == l.v352) { 1_i64 } else { 0_i64 })) as i8);
            let _ = ((l.v13.wrapping_add(16_i64)), 0_i64);
            return Some(if ((l.v518 as i64) != 0_i64) { 381 } else { 382 });
        }
        381 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(393);
        }
        382 => {
            l.v519 = ((l.v13.wrapping_add(7032_i64)).wrapping_add(1_i64));
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v356 = (((l.v13.wrapping_add(16_i64)) & (if ((l.v13.wrapping_add(24_i64)) == l.v519) { 1_i64 } else { 0_i64 })) as i8);
            let _ = ((l.v13.wrapping_add(16_i64)), 0_i64);
            return Some(if ((l.v525 as i64) != 0_i64) { 383 } else { 392 });
        }
        383 => {
            return Some(if ((l.v354 as i64) != 0_i64) { 384 } else { 385 });
        }
        384 => {
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v303 as i64), (l.v299 as i64)]));
            let _ = _mm_storel_ps(&[(0_i64.wrapping_add(2_i64)), l.s1]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775805_i64);
            let _ = sub_12f40b0(&[0_i64, 0_i64, 0_i64]);
            return Some(391);
        }
        385 => {
            return Some(if ((l.v356 as i64) != 0_i64) { 386 } else { 387 });
        }
        386 => {
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v303 as i64), (l.v299 as i64)]));
            let _ = _mm_storel_ps(&[(0_i64.wrapping_add(2_i64)), l.s1]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775805_i64);
            let _ = sub_12f40b0(&[0_i64, 0_i64, 0_i64]);
            return Some(390);
        }
        387 => {
            return Some(if (((l.v355 as i64) & 1_i64) == 0_i64) { 388 } else { 389 });
        }
        388 => {
            let _ = sub_11cd290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v435 = ((if (((l.v299 as i64) != -1_i64) && ((l.v299 as i64) != (l.v13.wrapping_add(3488_i64)))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v436 = ((if ((l.v299 as i64) != (l.v13.wrapping_add(7092_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = sub_11ac550(&[0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(395);
        }
        395 => {
            l.v19 = ((if (((l.v436 as i64) != 0_i64) && ((l.v435 as i64) != 0_i64)) { 1_i64 } else { 0_i64 }) as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(237);
        }
        398 => {
            l.v96 = l.a3;
            l.v97 = (l.v92 as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = sub_1187480(&[(0_i64.wrapping_add(3072_i64)), 0_i64, 0_i64]);
            l.v98 = (0_i64.wrapping_add(2_i64));
            l.v99 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v97 as i64) >= (0_i64.wrapping_add(2_i64))) { 399 } else { 403 });
        }
        399 => {
            let _ = ((l.v13.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(7088_i64)), 2_i64);
            return Some(if (l.v98 == 0_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part10(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1181dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(411);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(406);
        }
        403 => {
            l.v100 = (32_i64.wrapping_mul((l.v97 as i64)));
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v100.wrapping_add(28_i64)))) != 1_i64) { 404 } else { 405 });
        }
        404 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add((l.v100.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add((l.v100.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = ((l.v13.wrapping_add(6712_i64)), 0_i64);
            let _ = sub_12f5770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1181dc0(&[0_i64, 0_i64]);
            return Some(405);
        }
        405 => {
            let _ = ((l.v13.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(7088_i64)), 2_i64);
            return Some(406);
        }
        406 => {
            l.v467 = (l.v99.wrapping_add(8_i64));
            return Some(407);
        }
        407 => {
            return Some(if ((l.v467.wrapping_sub(1_i64)) != 0_i64) { 408 } else { 409 });
        }
        408 => {
            let _ = free(&[0_i64]);
            return Some(409);
        }
        409 => {
            l.v467 = (l.v467 as i64).wrapping_add(4_i64);
            l.v98 = (l.v98 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v98 != 0_i64) { 407 } else { 410 });
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 412 } else { 414 });
        }
        412 => {
            l.v466 = l.v99;
            return Some(272);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(273);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v44 = (l.a2.wrapping_add(2_i64));
            l.v45 = ((l.a2.wrapping_add(4_i64)) as i128);
            l.v46 = (_mm_shuffle_ps(&[(l.v45 as i64), (l.v45 as i64), 85_i64]) as i128);
            l.v515 = ((l.a2.wrapping_add(1_i64)) as u8);
            return Some(if ((l.v515 as i64) == 0_i64) { 417 } else { 418 });
        }
        417 => {
            let _ = ((l.v13.wrapping_add(2168_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(2176_i64)), l.v44);
            let _ = _mm_storel_ps(&[(l.v13.wrapping_add(2184_i64)), (l.v45 as i64)]);
            return Some(418);
        }
        418 => {
            l.v47 = ((l.a2.wrapping_add(6_i64)) as u32);
            l.v48 = ((l.a2.wrapping_add(7_i64)) as u32);
            l.v49 = ((l.v13.wrapping_add(6952_i64)) as u64);
            l.v50 = ((((-1065810590584100411_i64.wrapping_mul(l.v44)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v51 = (l.v13.wrapping_add(1456_i64));
            l.v52 = (l.v13.wrapping_add(1464_i64));
            l.v53 = (_mm_cvtsi32_si128(&[((l.v50 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v54 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v53 as i64), (l.v53 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v55 = 0_i64;
            return Some(419);
        }
        419 => {
            l.v56 = ((l.v52 & (l.v50 as i64)) as u64);
            l.v57 = (_mm_loadu_si128(&[(l.v51.wrapping_add((l.v56 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v57 as i64), (l.v54 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(429);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(if true { 424 } else { 435 });
        }
        424 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l._r9 = ((l.v52 & ((l.v56 as i64).wrapping_add((l._r9 as i64)))) as u64);
            return Some(if (l.v44 == (l.v51.wrapping_sub(((96_i64.wrapping_mul((l._r9 as i64))).wrapping_sub(96_i64))))) { 425 } else { 427 });
        }
        425 => {
            return Some(435);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v59 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v59 = ((((((l.v59 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v59 as i64));
            return Some(if ((l.v59 as i64) == 0_i64) { 428 } else { 434 });
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v57 as i64), -1_i64])]) == 0_i64) { 430 } else { 432 });
        }
        430 => {
            l.v50 = ((l.v55.wrapping_add(((l.v56 as i64).wrapping_add(16_i64)))) as u64);
            l.v55 = (l.v55 as i64).wrapping_add(16_i64);
            return Some(419);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(439);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(423);
        }
        435 => {
            l.v161 = (l.v51.wrapping_sub((96_i64.wrapping_mul((l._r9 as i64)))));
            l.v162 = (32_i64.wrapping_mul((l._r9 as i64)));
            l.v163 = ((-6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v162)).wrapping_shr((5_i64 as u32))))) as u64);
            l.v164 = (l.v52 & ((l.v163 as i64).wrapping_sub(16_i64)));
            l.v165 = (_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v51.wrapping_sub((6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v162)).wrapping_shr((5_i64 as u32)))))))]); -1_i64 })]) as i128);
            let _ = _BitScanReverse(&[l.v162, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v51.wrapping_add(l.v164))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[(l.v165 as i64)]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v168 = (128_i64 as i8);
            return Some(if (((l.v162 ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 436 } else { 437 });
        }
        436 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(1472_i64))]); 0_i64 });
            l.v168 = (-1_i64 as i8);
            return Some(437);
        }
        437 => {
            let _ = ((l.v51.wrapping_add((l.v163 as i64))), (l.v168 as i64));
            let _ = ((l.v51.wrapping_add((l.v164.wrapping_add(16_i64)))), (l.v168 as i64));
            let _ = (((l.v13.wrapping_add(1480_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v161.wrapping_sub(7_i64)) == 2_i64) { 438 } else { 443 });
        }
        438 => {
            return Some(439);
        }
        439 => {
            let _ = (l.v546, (l.v46 as i64));
            let _ = (l.s1, (l.v45 as i64));
            l.v169 = (sub_11c6130(&[0_i64]) as u32);
            l.v170 = ((l.v169 as i64) as u32);
            return Some(if ((l.v47 as i64) == 5_i64) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part11(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c7890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_33f4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v47 = ((l.v48 as i64) as u32);
            return Some(441);
        }
        441 => {
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v171 = ((if (((l.v170 as i64) != -1_i64) && (((l.v170 as i64) != (l.v13.wrapping_add(3488_i64))) && ((l.v170 as i64) != (l.v13.wrapping_add(7092_i64))))) { 1_i64 } else { 0_i64 }) as i8);
            l.p_ptr = 0_i64;
            return Some(226);
        }
        442 => {
            return Some(443);
        }
        443 => {
            l.v19 = (1_i64 as i8);
            return Some(if ((l.v161.wrapping_sub(20_i64)) != 2_i64) { 444 } else { 446 });
        }
        444 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v531 = ((l.v161.wrapping_sub(7_i64)) as u8);
            let _ = (((l.v568 as i64).wrapping_add(0_i64)), (l.v49 as i64));
            l.v548 = ((l.v161.wrapping_sub(80_i64)) as f64);
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), (l.v161.wrapping_sub(56_i64)));
            l.v544 = ((l.v161.wrapping_sub(52_i64)) as u64);
            l.v567 = ((l.v161.wrapping_sub(40_i64)) as i128);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.v161.wrapping_sub(32_i64)));
            l.v538 = ((l.v161.wrapping_sub(8_i64)) as i8);
            let _ = (l.v546, (l.v46 as i64));
            let _ = (l.s1, (l.v45 as i64));
            l.v257 = (sub_11c6130(&[0_i64]) as u32);
            l.v258 = ((l.v257 as i64) as u32);
            l.v259 = (l.v47 as i64);
            return Some(if ((l.v47 as i64) == 5_i64) { 447 } else { 448 });
        }
        447 => {
            l.v259 = (l.v48 as i64);
            return Some(448);
        }
        448 => {
            let _ = (((((l.v565 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v47 as i64));
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (((l.v566 as i64).wrapping_add(0_i64)), (l.v258 as i64));
            l.v545 = l.a3;
            l.v549 = l.v44;
            let _ = (((l.v583 as i64).wrapping_add(0_i64)), (l.v48 as i64));
            l.v551 = (((((l.v551 as i64) >> 32) << 32) | (((l.v258 as i64) as u32) as i64)));
            return Some(if ((l.v515 as i64) != 0_i64) { 449 } else { 452 });
        }
        449 => {
            l.v260 = ((((l.v565 as i64).wrapping_add(0_i64)) as u32) as i64);
            return Some(if (((((l.v565 as i64).wrapping_add(0_i64)) as u16) as i64) == 5_i64) { 450 } else { 451 });
        }
        450 => {
            l.v260 = (l.v48 as i64);
            return Some(451);
        }
        451 => {
            let _ = sub_11c6c00(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11c6ed0(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(453);
        }
        452 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(453);
        }
        453 => {
            l.v387 = (l.v13.wrapping_add(5784_i64));
            l.v388 = (l.v13.wrapping_add(5792_i64));
            l.v389 = (l.v13.wrapping_add(5800_i64));
            let _ = ((l.v13.wrapping_add(5784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(5792_i64)), 4_i64);
            let _ = ((l.v13.wrapping_add(5800_i64)), 0_i64);
            return Some(if (l.v389 != 0_i64) { 454 } else { 457 });
        }
        454 => {
            l.v390 = (4_i64.wrapping_mul(l.v389));
            l.v391 = 0_i64;
            return Some(455);
        }
        455 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v391)), 0_i64, 0_i64]);
            l.v391 = (l.v391 as i64).wrapping_add(4_i64);
            return Some(if (l.v390 != l.v391) { 455 } else { 456 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(if (l.v387 != 0_i64) { 458 } else { 459 });
        }
        458 => {
            let _ = free(&[0_i64]);
            return Some(459);
        }
        459 => {
            l.v392 = ((l.v544 as i64) as i32);
            return Some(if ((l.v515 as i64) == 1_i64) { 460 } else { 461 });
        }
        460 => {
            let _ = sub_11c6490(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(461);
        }
        461 => {
            l.v393 = (((l.v550 as i64).wrapping_add(0_i64)) as i32);
            l.v394 = (l.v546 as f32);
            l.v395 = (l.s1 as f32);
            return Some(if (((l.v550 as i64).wrapping_add(0_i64)) != -1_i64) { 462 } else { 471 });
        }
        462 => {
            l.v396 = ((((l.v550 as i64).wrapping_add(0_i64)) & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) > (l.v396 as i64)) { 463 } else { 470 });
        }
        463 => {
            l.v397 = (l.v13.wrapping_add(3080_i64));
            l.v398 = (2184_i64.wrapping_mul((l.v396 as i64)));
            return Some(if ((l.v397.wrapping_add((l.v398.wrapping_add(2170_i64)))) == 1_i64) { 464 } else { 469 });
        }
        464 => {
            l.v399 = (l.v398.wrapping_add(l.v397));
            return Some(if ((l.v399.wrapping_add(2175_i64)) == ((l.v550 as i64).wrapping_add(3_i64))) { 465 } else { 468 });
        }
        465 => {
            let _ = ((l.v589 as i64), 0_i64);
            let _ = (((l.v589 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v590 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v589 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_33f4f0(&[(0_i64.wrapping_add(1840_i64)), 0_i64]) != 0_i64) { 466 } else { 467 });
        }
        466 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(467);
        }
        467 => {
            l.v571 = ((l.v590 as i64).wrapping_add(0_i64));
            let _ = (l.src, (l.v589 as i64));
            let _ = sub_12f5770(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v393 = (((l.v550 as i64).wrapping_add(0_i64)) as i32);
            l.v394 = (l.v546 as f32);
            l.v395 = (l.s1 as f32);
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(if (((if ((l.v544 as i64) != -1_i64) { 1_i64 } else { 0_i64 }) & (l.v531 as i64)) != 0_i64) { 472 } else { 495 });
        }
        472 => {
            l.v400 = (((l.v544 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) > (l.v400 as i64)) { 473 } else { 494 });
        }
        473 => {
            l.v401 = (l.v13.wrapping_add(3080_i64));
            l.v402 = (2184_i64.wrapping_mul((l.v400 as i64)));
            return Some(if ((l.v401.wrapping_add((l.v402.wrapping_add(2170_i64)))) == 1_i64) { 474 } else { 493 });
        }
        474 => {
            l.v403 = (l.v402.wrapping_add(l.v401));
            return Some(if ((l.v403.wrapping_add(2175_i64)) == (((((l.v544 as i64) as u64) >> 24) as u8) as i64)) { 475 } else { 492 });
        }
        475 => {
            l.v404 = (l.v403.wrapping_add(2120_i64));
            return Some(if (l.v404 == 0_i64) { 476 } else { 479 });
        }
        476 => {
            l.v404 = malloc(&[0_i64]);
            return Some(if (l.v404 == 0_i64) { 477 } else { 478 });
        }
        477 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(478);
        }
        478 => {
            let _ = ((l.v404.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(10_i64)), 0_i64);
            let _ = (l.v404, 0_i64);
            let _ = ((l.v404.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(31_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(39_i64)), -64_i64);
            let _ = ((l.v404.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(27_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(136_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(151_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(39_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(47_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(216_i64)), -1_i64);
            let _ = ((l.v404.wrapping_add(225_i64)), 0_i64);
            let _ = ((l.v404.wrapping_add(220_i64)), 0_i64);
            let _ = ((l.v403.wrapping_add(2120_i64)), l.v404);
            return Some(479);
        }
        479 => {
            l.v405 = (_mm_load_si128(&[(l.v567 as i64)]) as i128);
            l.v406 = ((_mm_xor_si128(&[_mm_load_si128(&[0_i64]), (l.v405 as i64)]).wrapping_add(0_i64)) as u64);
            l.v407 = (_mm_and_si128(&[(l.v405 as i64), 0_i64]) as i128);
            let _ = ((l.v404.wrapping_add(16_i64)), (l.v406 as i64));
            l.v408 = ((if (((_mm_shuffle_epi32(&[(l.v407 as i64), 85_i64]).wrapping_add((l.v407 as i64))) > ((0.050000001_f64).to_bits() as i64)) && (((l.v568 as i64).wrapping_sub((l.v548 as i64))) < ((100.0_f64).to_bits() as i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v404.wrapping_add(152_i64)), (l.v408 as i64));
            return Some(if ((l.v408 as i64) != 0_i64) { 480 } else { 489 });
        }
        _ => None,
    }
}

// split-helper 13/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part12(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dec10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v409 = (l.v13.wrapping_add(6472_i64));
            l.v410 = (l.v13.wrapping_add(6480_i64));
            l.v411 = 0_i64;
            return Some(481);
        }
        481 => {
            return Some(if ((4_i64.wrapping_mul(l.v410)) != l.v411) { 482 } else { 486 });
        }
        482 => {
            l.v17 = ((if ((l.v409.wrapping_add(l.v411)) == (l.v392 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v411 = (l.v411 as i64).wrapping_add(4_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 483 } else { 485 });
        }
        483 => {
            return Some(490);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(481);
        }
        486 => {
            return Some(if (l.v410 == (l.v13.wrapping_add(6464_i64))) { 487 } else { 488 });
        }
        487 => {
            let _ = sub_1dec10(&[(0_i64.wrapping_add(6464_i64)), 0_i64]);
            l.v409 = (l.v13.wrapping_add(6472_i64));
            return Some(488);
        }
        488 => {
            let _ = ((l.v409.wrapping_add((4_i64.wrapping_mul(l.v410)))), (l.v392 as i64));
            let _ = ((l.v13.wrapping_add(6480_i64)), (l.v410.wrapping_add(1_i64)));
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            let _ = sub_11ac550(&[0_i64]);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(if (((l.v393 as i64) != -1_i64) && (((l.v538 as i64) & 1_i64) != 0_i64)) { 496 } else { 498 });
        }
        496 => {
            return Some(490);
        }
        497 => {
            return Some(498);
        }
        498 => {
            l.v412 = ((l.v547 as i64).wrapping_add(0_i64));
            return Some(if ((((l.v547 as i64).wrapping_add(0_i64)) == -1_i64) || (((l.v566 as i64).wrapping_add(0_i64)) == -1_i64)) { 499 } else { 501 });
        }
        499 => {
            return Some(561);
        }
        500 => {
            return Some(501);
        }
        501 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 4_i64);
            l.v413 = 4_i64;
            l.v414 = 0_i64;
            l.v415 = (l.v551 as i32);
            return Some(502);
        }
        502 => {
            l.v416 = ((l.v412 & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) <= (l.v416 as i64)) { 503 } else { 505 });
        }
        503 => {
            return Some(516);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v417 = (l.v13.wrapping_add(3080_i64));
            l.v418 = (2184_i64.wrapping_mul((l.v416 as i64)));
            return Some(if ((l.v417.wrapping_add((l.v418.wrapping_add(2170_i64)))) != 1_i64) { 506 } else { 508 });
        }
        506 => {
            return Some(516);
        }
        507 => {
            return Some(508);
        }
        508 => {
            l.v419 = (l.v418.wrapping_add(l.v417));
            return Some(if ((l.v419.wrapping_add(2175_i64)) != ((((l.v412 as u64) >> 24) as u8) as i64)) { 509 } else { 511 });
        }
        509 => {
            return Some(516);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(if ((l.v419.wrapping_add(2174_i64)) != 14_i64) { 512 } else { 515 });
        }
        512 => {
            return Some(if (l.v414 == (0_i64.wrapping_add(0_i64))) { 513 } else { 514 });
        }
        513 => {
            l.v420 = (l.v412 as i32);
            let _ = sub_1dec10(&[0_i64, 0_i64]);
            l.v412 = (((((l.v412 as i64) >> 32) << 32) | (((l.v420 as i64) as u32) as i64)));
            l.v415 = (l.v551 as i32);
            l.v395 = (l.s1 as f32);
            l.v394 = (l.v546 as f32);
            l.v413 = (0_i64.wrapping_add(1_i64));
            return Some(514);
        }
        514 => {
            let _ = ((l.v413.wrapping_add((4_i64.wrapping_mul(0_i64)))), l.v412);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v414);
            return Some(515);
        }
        515 => {
            l.v412 = (l.v419.wrapping_add(2136_i64));
            return Some(if (l.v412 != -1_i64) { 502 } else { 516 });
        }
        516 => {
            l.v437 = (0_i64.wrapping_add(1_i64));
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 4_i64);
            l.v438 = 4_i64;
            l.v439 = 0_i64;
            return Some(517);
        }
        517 => {
            l.v440 = (((l.v415 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v13.wrapping_add(3088_i64)) <= (l.v440 as i64)) { 518 } else { 520 });
        }
        518 => {
            return Some(531);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part13(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f29e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dec10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v441 = (l.v13.wrapping_add(3080_i64));
            l.v442 = (2184_i64.wrapping_mul((l.v440 as i64)));
            return Some(if ((l.v441.wrapping_add((l.v442.wrapping_add(2170_i64)))) != 1_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(531);
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v443 = (l.v442.wrapping_add(l.v441));
            return Some(if ((l.v443.wrapping_add(2175_i64)) != (((((l.v415 as i64) as u64) >> 8) as u8) as i64)) { 524 } else { 526 });
        }
        524 => {
            return Some(531);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(if ((l.v443.wrapping_add(2174_i64)) != 14_i64) { 527 } else { 530 });
        }
        527 => {
            return Some(if (l.v439 == (0_i64.wrapping_add(0_i64))) { 528 } else { 529 });
        }
        528 => {
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v437);
            l.v444 = ((l.v415 as i64) as i32);
            let _ = sub_1dec10(&[0_i64, 0_i64]);
            l.v415 = ((l.v444 as i64) as i32);
            l.v437 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v395 = (l.s1 as f32);
            l.v394 = (l.v546 as f32);
            l.v438 = (0_i64.wrapping_add(1_i64));
            return Some(529);
        }
        529 => {
            let _ = ((l.v438.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v415 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v439);
            return Some(530);
        }
        530 => {
            l.v415 = ((l.v443.wrapping_add(2136_i64)) as i32);
            return Some(if ((l.v415 as i64) != -1_i64) { 517 } else { 531 });
        }
        531 => {
            return Some(if (l.v414 != 0_i64) { 532 } else { 554 });
        }
        532 => {
            l.v445 = (4_i64.wrapping_mul(l.v439));
            l.v446 = l.v437;
            return Some(533);
        }
        533 => {
            l.v447 = (l.v446 as u32);
            l.v448 = 0_i64;
            return Some(534);
        }
        534 => {
            return Some(if (l.v445 != l.v448) { 535 } else { 552 });
        }
        535 => {
            l.v17 = ((if (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v448)) == (l.v447 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v448 = (l.v448 as i64).wrapping_add(4_i64);
            return Some(if ((l.v17 as i64) != 0_i64) { 536 } else { 551 });
        }
        536 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 537 } else { 538 });
        }
        537 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v395 = (l.s1 as f32);
            l.v394 = (l.v546 as f32);
            return Some(538);
        }
        538 => {
            l.v449 = ((l.v515 as i64) as u8);
            return Some(if (((l.v547 as i64).wrapping_add(0_i64)) != 0_i64) { 539 } else { 541 });
        }
        539 => {
            return Some(558);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(if ((l.v447 as i64) != -1_i64) { 543 } else { 549 });
        }
        543 => {
            return Some(if (((l.v515 as i64) == 0_i64) && (((((l.v565 as i64).wrapping_add(0_i64)) as u16) as i64) != 0_i64)) { 544 } else { 547 });
        }
        544 => {
            return Some(if (((((l.v565 as i64).wrapping_add(0_i64)) as u16) as i64) == 2_i64) { 545 } else { 546 });
        }
        545 => {
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(546);
        }
        546 => {
            return Some(548);
        }
        547 => {
            let _ = sub_12f29e0(&[0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [((l.v565 as i64).wrapping_add(0_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(548);
        }
        548 => {
            return Some(549);
        }
        549 => {
            return Some(561);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(534);
        }
        552 => {
            l.v446 = (l.v446 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v446 != (l.v437.wrapping_add(l.v414))) { 533 } else { 553 });
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 555 } else { 556 });
        }
        555 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(556);
        }
        556 => {
            l.v447 = (-1_i64 as u32);
            l.v449 = ((l.v515 as i64) as u8);
            return Some(if (((l.v547 as i64).wrapping_add(0_i64)) != 0_i64) { 557 } else { 560 });
        }
        557 => {
            return Some(558);
        }
        558 => {
            let _ = free(&[0_i64]);
            l.v395 = (l.s1 as f32);
            l.v394 = (l.v546 as f32);
            return Some(542);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part14(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c7890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v171 = ((if ((((l.v566 as i64).wrapping_add(0_i64)) != -1_i64) && ((((l.v566 as i64).wrapping_add(0_i64)) != (l.v13.wrapping_add(3488_i64))) && (((l.v566 as i64).wrapping_add(0_i64)) != (l.v13.wrapping_add(7092_i64))))) { 1_i64 } else { 0_i64 }) as i8);
            return Some(999);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v28 = (l.a2.wrapping_add(1_i64));
            l.v29 = ((((-1065810590584100411_i64.wrapping_mul(l.v28)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v30 = (l.v13.wrapping_add(1456_i64));
            l.v31 = (l.v13.wrapping_add(1464_i64));
            l.v32 = (_mm_cvtsi32_si128(&[((l.v29 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v33 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v32 as i64), (l.v32 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v34 = 0_i64;
            return Some(564);
        }
        564 => {
            return Some(if (2_i64 != 0_i64) { 565 } else { 587 });
        }
        565 => {
            l.v35 = ((l.v31 & (l.v29 as i64)) as u64);
            l.v36 = (_mm_loadu_si128(&[(l.v30.wrapping_add((l.v35 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v36 as i64), (l.v33 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 566 } else { 568 });
        }
        566 => {
            return Some(582);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v31 & ((l.v35 as i64).wrapping_add(0_i64))));
            return Some(if (l.v28 == (l.v30.wrapping_sub(((96_i64.wrapping_mul(0_i64)).wrapping_sub(96_i64))))) { 570 } else { 580 });
        }
        570 => {
            l.v146 = (l.v30.wrapping_sub((96_i64.wrapping_mul(0_i64))));
            l.v147 = (32_i64.wrapping_mul(0_i64));
            l.v148 = ((-6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v147)).wrapping_shr((5_i64 as u32))))) as u64);
            l.v149 = (l.v31 & ((l.v148 as i64).wrapping_sub(16_i64)));
            l.v150 = (_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v30.wrapping_sub((6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v147)).wrapping_shr((5_i64 as u32)))))))]); -1_i64 })]) as i128);
            let _ = _BitScanReverse(&[l.v147, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v30.wrapping_add(l.v149))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[(l.v150 as i64)]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v153 = (128_i64 as i8);
            return Some(if (((l.v147 ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 571 } else { 572 });
        }
        571 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(1472_i64))]); 0_i64 });
            l.v153 = (-1_i64 as i8);
            return Some(572);
        }
        572 => {
            let _ = ((l.v30.wrapping_add((l.v148 as i64))), (l.v153 as i64));
            let _ = ((l.v30.wrapping_add((l.v149.wrapping_add(16_i64)))), (l.v153 as i64));
            let _ = (((l.v13.wrapping_add(1480_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v146.wrapping_sub(7_i64)) != 2_i64) { 573 } else { 578 });
        }
        573 => {
            l.v154 = ((l.v146.wrapping_sub(56_i64)) as u32);
            l.v155 = ((l.v146.wrapping_sub(10_i64)) as u8);
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v146.wrapping_sub(12_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v146.wrapping_sub(72_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v146.wrapping_sub(68_i64))]); 0_i64 })]);
            return Some(if ((l.v154 as i64) != -1_i64) { 574 } else { 577 });
        }
        574 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v155 as i64) == 1_i64) { 575 } else { 576 });
        }
        575 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(576);
        }
        576 => {
            return Some(577);
        }
        577 => {
            let _ = sub_11ac550(&[0_i64]);
            return Some(578);
        }
        578 => {
            return Some(588);
        }
        579 => {
            return Some(580);
        }
        580 => {
            l.v38 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v38 = ((((((l.v38 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v38 as i64));
            return Some(if ((l.v38 as i64) != 0_i64) { 569 } else { 581 });
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v36 as i64), -1_i64])]) == 0_i64) { 583 } else { 585 });
        }
        583 => {
            l.v29 = ((l.v34.wrapping_add(((l.v35 as i64).wrapping_add(16_i64)))) as u64);
            l.v34 = (l.v34 as i64).wrapping_add(16_i64);
            return Some(564);
        }
        584 => {
            return Some(585);
        }
        585 => {
            return Some(587);
        }
        586 => {
            return Some(564);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v156 = (l.v13.wrapping_add(5784_i64));
            l.v157 = (l.v13.wrapping_add(5792_i64));
            l.v158 = (l.v13.wrapping_add(5800_i64));
            let _ = ((l.v13.wrapping_add(5784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(5792_i64)), 4_i64);
            let _ = ((l.v13.wrapping_add(5800_i64)), 0_i64);
            return Some(if (l.v158 != 0_i64) { 589 } else { 592 });
        }
        589 => {
            l.v159 = (4_i64.wrapping_mul(l.v158));
            l.v160 = 0_i64;
            return Some(590);
        }
        590 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v160)), 0_i64, 0_i64]);
            l.v160 = (l.v160 as i64).wrapping_add(4_i64);
            return Some(if (l.v159 != l.v160) { 590 } else { 591 });
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(if (l.v156 != 0_i64) { 593 } else { 594 });
        }
        593 => {
            let _ = free(&[0_i64]);
            return Some(594);
        }
        594 => {
            return Some(877);
        }
        595 => {
            return Some(596);
        }
        596 => {
            let _ = ((l.v13.wrapping_add(2168_i64)), 0_i64);
            l.v101 = (l.a2.wrapping_add(1_i64));
            l.v102 = ((((-1065810590584100411_i64.wrapping_mul(l.v101)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            return Some(if ((l.v13.wrapping_add(1480_i64)) == 0_i64) { 597 } else { 600 });
        }
        597 => {
            l.v235 = (_mm_cvtsi32_si128(&[((l.v102 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            let _ = (l.v546, _mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v235 as i64), (l.v235 as i64)]), 0_i64]), 68_i64]));
            return Some(598);
        }
        598 => {
            let _ = sub_11c6490(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(623);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part15(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v103 = (l.v13.wrapping_add(1456_i64));
            l.v104 = (l.v13.wrapping_add(1464_i64));
            l.v105 = (_mm_cvtsi32_si128(&[((l.v102 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.a7 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v105 as i64), (l.v105 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v106 = 0_i64;
            l.v107 = (l.v102 as i64);
            let _ = (l.v546, (l.a7 as i64));
            return Some(601);
        }
        601 => {
            return Some(if true { 602 } else { 610 });
        }
        602 => {
            l.v108 = (l.v104 & l.v107);
            l.v109 = (_mm_loadu_si128(&[(l.v103.wrapping_add(l.v108))]) as i128);
            l.a6 = (_mm_cmpeq_epi8(&[(l.v109 as i64), (l.a7 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.a6 as i64)]));
            return Some(if (0_i64 != 0_i64) { 603 } else { 605 });
        }
        603 => {
            return Some(610);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(606);
        }
        606 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v109 as i64), -1_i64])]) != 0_i64) { 607 } else { 609 });
        }
        607 => {
            return Some(598);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v107 = (l.v106.wrapping_add((l.v108.wrapping_add(16_i64))));
            l.v106 = (l.v106 as i64).wrapping_add(16_i64);
            return Some(601);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(if true { 612 } else { 619 });
        }
        612 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v111 = (-96_i64.wrapping_mul((l.v104 & (l.v108.wrapping_add(l._r8)))));
            return Some(if (l.v101 == (l.v103.wrapping_add((l.v111.wrapping_sub(96_i64))))) { 613 } else { 615 });
        }
        613 => {
            return Some(619);
        }
        614 => {
            return Some(615);
        }
        615 => {
            l._r8 = (0_i64.wrapping_sub(1_i64));
            l._r8 = (((((l._r8 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64)));
            let _ = (0_i64, l._r8);
            l.a7 = (_mm_load_si128(&[l.v546]) as i128);
            return Some(if (l._r8 == 0_i64) { 616 } else { 618 });
        }
        616 => {
            return Some(606);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(611);
        }
        619 => {
            l.v219 = (l.v111.wrapping_add(l.v103));
            l.v220 = ((l.v219.wrapping_sub(9_i64)) as i8);
            let _ = sub_11c6490(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v219.wrapping_sub(10_i64))]); 0_i64 }), 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v219.wrapping_sub(72_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v219.wrapping_sub(68_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (((l.v220 as i64) & 1_i64) != 0_i64) { 620 } else { 622 });
        }
        620 => {
            return Some(877);
        }
        621 => {
            return Some(622);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v236 = (l.v13.wrapping_add(1456_i64));
            l.v237 = (l.v13.wrapping_add(1464_i64));
            l.j = 0_i64;
            return Some(624);
        }
        624 => {
            return Some(if true { 625 } else { 634 });
        }
        625 => {
            l.v239 = ((l.v237 & (l.v102 as i64)) as u64);
            l.v240 = (_mm_loadu_si128(&[(l.v236.wrapping_add((l.v239 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v240 as i64), l.v546])]));
            return Some(if (0_i64 != 0_i64) { 627 } else { 629 });
        }
        626 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(624);
        }
        627 => {
            return Some(634);
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v240 as i64), -1_i64])]) != 0_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(877);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v102 = ((l.j.wrapping_add(((l.v239 as i64).wrapping_add(16_i64)))) as u64);
            return Some(624);
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(if true { 636 } else { 643 });
        }
        636 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v242 = ((l.v237 & ((l.v239 as i64).wrapping_add(0_i64))) as u64);
            return Some(if (l.v101 == (l.v236.wrapping_sub(((96_i64.wrapping_mul((l.v242 as i64))).wrapping_sub(96_i64))))) { 637 } else { 639 });
        }
        637 => {
            return Some(643);
        }
        638 => {
            return Some(639);
        }
        639 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 640 } else { 642 });
        }
        _ => None,
    }
}

// split-helper 17/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part16(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11cd110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f40b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(630);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(635);
        }
        643 => {
            l.v243 = ((-6148914691236517205_i64.wrapping_mul(((96_i64.wrapping_mul((l.v242 as i64))).wrapping_shr((5_i64 as u32))))) as u64);
            l.v244 = (l.v237 & ((l.v243 as i64).wrapping_sub(16_i64)));
            let _ = _BitScanReverse(&[(l.v245 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v236.wrapping_add(l.v244))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v236.wrapping_sub((6148914691236517205_i64.wrapping_mul(((96_i64.wrapping_mul((l.v242 as i64))).wrapping_shr((5_i64 as u32)))))))]); -1_i64 })])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v248 = (128_i64 as i8);
            return Some(if ((((l.v245 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 644 } else { 645 });
        }
        644 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(1472_i64))]); 0_i64 });
            l.v248 = (-1_i64 as i8);
            return Some(645);
        }
        645 => {
            let _ = ((l.v236.wrapping_add((l.v243 as i64))), (l.v248 as i64));
            let _ = ((l.v236.wrapping_add((l.v244.wrapping_add(16_i64)))), (l.v248 as i64));
            let _ = (((l.v13.wrapping_add(1480_i64)).wrapping_neg()).wrapping_neg());
            return Some(877);
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v112 = ((l.a2.wrapping_add(4_i64)) as i128);
            l.v113 = ((l.a2.wrapping_add(2_i64)) as f32);
            l.v114 = (_mm_cvtsi32_si128(&[(l.a2.wrapping_add(3_i64))]) as i128);
            l.v115 = ((l.a2.wrapping_add(4_i64)) as f32);
            l.v116 = ((l.a2.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v13.wrapping_add(6712_i64)) != 0_i64) && (_mm_movemask_ps(&[_mm_cmpnle_ps(&[_mm_movelh_ps(&[(l.v112 as i64), (l.v13.wrapping_add(1696_i64))]), _mm_movelh_ps(&[_mm_add_ps(&[(l.v13.wrapping_add(1704_i64)), (l.v13.wrapping_add(1696_i64))]), (l.v112 as i64)])])]) == 0_i64)) { 648 } else { 655 });
        }
        648 => {
            return Some(if ((l.a2.wrapping_add(1_i64)) != 0_i64) { 649 } else { 652 });
        }
        649 => {
            return Some(if ((l.v116 as i64) != 1_i64) { 650 } else { 651 });
        }
        650 => {
            l.v115 = (((l.v115 as i64).wrapping_mul(((20.0_f64).to_bits() as i64))) as f32);
            return Some(651);
        }
        651 => {
            return Some(653);
        }
        652 => {
            l.v115 = (({ let _d = ((20.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v115 as i64).wrapping_div(_d) } }) as f32);
            return Some(653);
        }
        653 => {
            let _ = ((l.v13.wrapping_add(7116_i64)), ((l.v115 as i64).wrapping_add((l.v13.wrapping_add(7116_i64)))));
            let _ = ((l.v13.wrapping_add(7137_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(7088_i64)), 2_i64);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        654 => {
            return Some(655);
        }
        655 => {
            let _ = ((((l.s1.wrapping_add(0_i64)) as u32) as i64), _mm_cvtsi128_si32(&[(l.v114 as i64)]));
            let _ = (l.v546, (l.v115 as i64));
            l.v547 = ((l.v112 as i64) as i128);
            l.v516 = ((l.v113 as i64) as f32);
            l.v117 = (sub_11c6130(&[0_i64]) as u32);
            l.v118 = ((l.v117 as i64) as u32);
            return Some(if ((l.v116 as i64) != 0_i64) { 656 } else { 660 });
        }
        656 => {
            return Some(if ((l.v116 as i64) == 1_i64) { 657 } else { 658 });
        }
        657 => {
            l.v119 = (((40.0_f64).to_bits() as i64) as f32);
            return Some(659);
        }
        658 => {
            l.v119 = (((l.v13.wrapping_add(7100_i64)).wrapping_mul(((0.89999998_f64).to_bits() as i64))) as f32);
            return Some(659);
        }
        659 => {
            return Some(661);
        }
        660 => {
            l.v119 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(661);
        }
        661 => {
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.v119 as i64));
            let _ = sub_11c6c00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (l.s1, (l.s1.wrapping_mul(((l.v550 as i64).wrapping_add(0_i64)))));
            l.v576 = (((((l.v576 as i64) >> 32) << 32) | (((l.s1.wrapping_add(0_i64)) as u32) as i64)));
            let _ = (l.v546, (l.v546.wrapping_mul(((l.v550 as i64).wrapping_add(0_i64)))));
            l.v576 = (((l.v576 as u32) as i64) | ((l.v546.wrapping_add(0_i64)).wrapping_shl(32)));
            l.v264 = (l.v13.wrapping_add(7032_i64));
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v266 = ((l.v13.wrapping_add(16_i64)) as i32);
            l.v267 = (l.v13.wrapping_add(24_i64));
            let _ = ((l.v13.wrapping_add(16_i64)), 0_i64);
            return Some(if ((l.v266 as i64) == 1_i64) { 662 } else { 666 });
        }
        662 => {
            l.v268 = (l.v264.wrapping_add(1_i64));
            return Some(if (l.v267 == l.v268) { 663 } else { 665 });
        }
        663 => {
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.s1.wrapping_add(0_i64)), (l.v118 as i64)]));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v546.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_12f40b0(&[0_i64, 0_i64, 0_i64]);
            return Some(490);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(if (((l.v265 as i64) & 1_i64) == 0_i64) { 667 } else { 669 });
        }
        667 => {
            l.v171 = (sub_11cd110(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(999);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(490);
        }
        670 => {
            return Some(671);
        }
        671 => {
            l.v545 = l.a3;
            l.v60 = (l.a2.wrapping_add(16_i64));
            l.v61 = ((l.a2.wrapping_add(39_i64)) as u8);
            l.v62 = (((l.v61 as i64).wrapping_add(64_i64)) as u8);
            l.v63 = (24_i64 as u8);
            return Some(if (((l.v61 as i64).wrapping_add(64_i64)) >= 24_i64) { 672 } else { 673 });
        }
        672 => {
            l.v62 = (24_i64 as u8);
            return Some(673);
        }
        673 => {
            return Some(if ((l.v61 as i64) >= 216_i64) { 674 } else { 675 });
        }
        674 => {
            l.v60 = (l.a2.wrapping_add(2_i64));
            return Some(675);
        }
        675 => {
            l.v64 = ((l.v62 as i64) as u64);
            return Some(if ((l.v61 as i64) >= 216_i64) { 676 } else { 677 });
        }
        676 => {
            l.v64 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(677);
        }
        677 => {
            l.v65 = (l.a2.wrapping_add(40_i64));
            l.v66 = ((l.a2.wrapping_add(63_i64)) as u8);
            return Some(if (((l.v66 as i64).wrapping_add(64_i64)) < 24_i64) { 678 } else { 679 });
        }
        678 => {
            l.v63 = (((l.v66 as i64).wrapping_add(64_i64)) as u8);
            return Some(679);
        }
        679 => {
            return Some(if ((l.v66 as i64) >= 216_i64) { 680 } else { 681 });
        }
        _ => None,
    }
}

// split-helper 18/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part17(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c8f30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f40b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1720b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v65 = (l.a2.wrapping_add(5_i64));
            return Some(681);
        }
        681 => {
            l.v67 = ((l.v63 as i64) as u64);
            return Some(if ((l.v66 as i64) >= 216_i64) { 682 } else { 683 });
        }
        682 => {
            l.v67 = ((l.a2.wrapping_add(6_i64)) as u64);
            return Some(683);
        }
        683 => {
            l.v68 = ((l.a2.wrapping_add(2_i64)) as i32);
            let _ = ((l.v13.wrapping_add(7080_i64)), (l.v68 as i64));
            l.v69 = ((l.a2.wrapping_add(1_i64)) as i32);
            let _ = ((((l.v546.wrapping_add(0_i64)) as u8) as i64), (l.a2.wrapping_add(1_i64)));
            l.v70 = (l.v13.wrapping_add(7108_i64));
            let _ = ((l.v13.wrapping_add(7143_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(32_i64)), 0_i64);
            return Some(if ((l.v64 as i64) >= 25_i64) { 684 } else { 738 });
        }
        684 => {
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), (l.v68 as i64));
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v70);
            l.v522 = ((l.v69 as i64) as i32);
            l.v504 = l.v60;
            l.v505 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v505 == 0_i64) { 685 } else { 686 });
        }
        685 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(686);
        }
        686 => {
            l.v71 = ((l.v506 as i64) as u64);
            l.v214 = ((l.v64 as i64) as u64);
            l.v69 = ((l.v522 as i64) as i32);
            l.v70 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v60 = l.v504;
            l.v68 = (((l.v547 as i64).wrapping_add(0_i64)) as i32);
            l.v213 = l.v505;
            return Some(687);
        }
        687 => {
            let _ = ((l.s1.wrapping_add(0_i64)), l.v60);
            return Some(if ((l.v67 as i64) >= 25_i64) { 688 } else { 712 });
        }
        688 => {
            l.v544 = ((l.v214 as i64) as u64);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), l.v213);
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), (l.v68 as i64));
            l.v507 = (l.v70 as u32);
            l.v523 = ((l.v69 as i64) as i32);
            l.v329 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v329 == 0_i64) { 689 } else { 690 });
        }
        689 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(690);
        }
        690 => {
            l.v69 = ((l.v523 as i64) as i32);
            l.v70 = (l.v507 as i64);
            l.v68 = (((l.v547 as i64).wrapping_add(0_i64)) as i32);
            l.v213 = ((l.v550 as i64).wrapping_add(0_i64));
            l.v214 = ((l.v544 as i64) as u64);
            return Some(691);
        }
        691 => {
            let _ = memset(&[(l.v574.wrapping_add(24_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(48_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(72_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(96_i64)), 0_i64, 23_i64]);
            l.v579 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v580 = (0_i64 as i8);
            l.v575 = (0_i64 as i128);
            l.v576 = 0_i64;
            let _ = (l.v573, l.v213);
            let _ = ((l.v573.wrapping_add(8_i64)), (l.v214 as i64));
            let _ = ((l.v573.wrapping_add(16_i64)), (l.v71 as i64));
            let _ = (l.v574, l.v329);
            let _ = ((l.v574.wrapping_add(8_i64)), (l.v67 as i64));
            let _ = ((l.v574.wrapping_add(16_i64)), (l.v326 as i64));
            l.v334 = ((l.v69 as i64) as i32);
            l.v577 = ((l.v69 as i64) as i32);
            let _ = ((((l.v582.wrapping_add(0_i64)) as u8) as i64), (l.v546.wrapping_add(0_i64)));
            l.v581 = ((l.v68 as i64) as i32);
            let _ = ((l.v574.wrapping_add(47_i64)), -64_i64);
            let _ = ((l.v582.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v574.wrapping_add(71_i64)), -64_i64);
            let _ = ((l.v574.wrapping_add(95_i64)), -64_i64);
            l.v578 = (0_i64 as i32);
            let _ = ((l.v574.wrapping_add(119_i64)), -64_i64);
            let _ = ((0_i64.wrapping_add(31_i64)), -1_i64);
            l.v335 = (l.v13.wrapping_add(7032_i64));
            l.v336 = (l.v70 as u32);
            l.v337 = l.v545;
            l.v338 = (sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v340 = ((l.v13.wrapping_add(16_i64)) as i32);
            l.v341 = (l.v13.wrapping_add(24_i64));
            let _ = ((l.v13.wrapping_add(16_i64)), 0_i64);
            return Some(if ((l.v340 as i64) == 1_i64) { 692 } else { 696 });
        }
        692 => {
            l.v342 = (l.v335.wrapping_add(1_i64));
            return Some(if (l.v341 == l.v342) { 693 } else { 695 });
        }
        693 => {
            let _ = ((l.v13.wrapping_add(32_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(40_i64)), l.v342);
            let _ = memcpy(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
            l.v564 = ((l.v336 as i64) as u32);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_12f40b0(&[0_i64, 0_i64, 0_i64]);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        694 => {
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(if (((l.v339 as i64) & 1_i64) == 0_i64) { 697 } else { 699 });
        }
        697 => {
            l.v171 = (sub_11c8f30(&[0_i64, 0_i64, 0_i64, (0_i64 & 1_i64), 0_i64, 0_i64]) as i8);
            l.p_ptr = 0_i64;
            return Some(226);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(if ((l.v64 as i64) == 12_i64) { 700 } else { 706 });
        }
        700 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]) != 0_i64) { 701 } else { 705 });
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v343 = ((if ((l.v334 as i64) != 229_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(703);
        }
        703 => {
            let _ = ((l.v13.wrapping_add(7143_i64)), (l.v343 as i64));
            return Some(490);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(710);
        }
        706 => {
            return Some(if (((l.v64 as i64) != 7_i64) || (bcmp(&[(0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]) != 0_i64)) { 707 } else { 709 });
        }
        707 => {
            return Some(702);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v343 = (0_i64 != 0_i64);
            return Some(703);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v326 = ((((l.v67 as i64).wrapping_shl((56_i64 as u32))) | -4611686018427387904_i64) as u64);
            return Some(if ((l.v67 as i64) > 15_i64) { 713 } else { 720 });
        }
        713 => {
            l.v327 = ((l.v214 as i64) as u64);
            return Some(if ((l.v67 as i64) == 16_i64) { 714 } else { 715 });
        }
        714 => {
            l.v328 = 0_i64;
            return Some(716);
        }
        715 => {
            l.v328 = ((l.v65.wrapping_add(((l.v67 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v67 as i64))) as u32)));
            return Some(716);
        }
        716 => {
            l.v329 = l.v65;
            l.v17 = ((if ((l.v67 as i64) == 24_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v67 = ((l.v65.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 717 } else { 718 });
        }
        717 => {
            l.v326 = (0_i64 as u64);
            return Some(718);
        }
        718 => {
            l.v326 = (((l.v326 as i64) | l.v328) as u64);
            l.v214 = ((l.v327 as i64) as u64);
            return Some(691);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part18(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(if ((l.v67 as i64) <= 7_i64) { 721 } else { 731 });
        }
        721 => {
            return Some(if ((l.v67 as i64) <= 3_i64) { 722 } else { 729 });
        }
        722 => {
            return Some(if ((l.v67 as i64) <= 1_i64) { 723 } else { 728 });
        }
        723 => {
            return Some(if ((l.v67 as i64) != 1_i64) { 724 } else { 726 });
        }
        724 => {
            l.v67 = (0_i64 as u64);
            l.v329 = 0_i64;
            return Some(691);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v329 = l.v65;
            return Some(736);
        }
        727 => {
            return Some(728);
        }
        728 => {
            l.v330 = (((l.v65.wrapping_add(((l.v67 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v67 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v331 = l.v65;
            return Some(730);
        }
        729 => {
            l.v330 = (((l.v65.wrapping_add(((l.v67 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v67 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v331 = l.v65;
            return Some(730);
        }
        730 => {
            l.v329 = (l.v331 | (l.v330 as i64));
            return Some(735);
        }
        731 => {
            l.v329 = l.v65;
            return Some(if ((l.v67 as i64) != 8_i64) { 732 } else { 734 });
        }
        732 => {
            l.v67 = (((l.v65.wrapping_add(((l.v67 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v67 as i64))) as u32))) as u64);
            return Some(691);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(736);
        }
        736 => {
            l.v67 = (0_i64 as u64);
            return Some(691);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v71 = ((((l.v64 as i64).wrapping_shl((56_i64 as u32))) | -4611686018427387904_i64) as u64);
            return Some(if ((l.v64 as i64) > 15_i64) { 739 } else { 746 });
        }
        739 => {
            return Some(if ((l.v64 as i64) == 16_i64) { 740 } else { 741 });
        }
        740 => {
            l.v72 = 0_i64;
            return Some(742);
        }
        741 => {
            l.v72 = ((l.v60.wrapping_add(((l.v64 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v64 as i64))) as u32)));
            return Some(742);
        }
        742 => {
            l.v213 = l.v60;
            l.v214 = ((l.v60.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v64 as i64) == 24_i64) { 743 } else { 744 });
        }
        743 => {
            l.v71 = (0_i64 as u64);
            return Some(744);
        }
        744 => {
            l.v71 = (((l.v71 as i64) | l.v72) as u64);
            return Some(687);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(if ((l.v64 as i64) > 7_i64) { 747 } else { 752 });
        }
        747 => {
            l.v213 = l.v60;
            return Some(if ((l.v64 as i64) != 8_i64) { 748 } else { 750 });
        }
        748 => {
            l.v214 = (((l.v60.wrapping_add(((l.v64 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v64 as i64))) as u32))) as u64);
            return Some(687);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(758);
        }
        751 => {
            return Some(752);
        }
        752 => {
            return Some(if ((l.v64 as i64) <= 3_i64) { 753 } else { 761 });
        }
        753 => {
            return Some(if ((l.v64 as i64) <= 1_i64) { 754 } else { 760 });
        }
        754 => {
            return Some(if ((l.v64 as i64) != 1_i64) { 755 } else { 757 });
        }
        755 => {
            l.v214 = (0_i64 as u64);
            l.v213 = 0_i64;
            return Some(687);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v213 = l.v60;
            return Some(758);
        }
        758 => {
            l.v214 = (0_i64 as u64);
            return Some(687);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part19(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v271 = (((l.v60.wrapping_add(((l.v64 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v64 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v272 = l.v60;
            return Some(762);
        }
        761 => {
            l.v271 = (((l.v60.wrapping_add(((l.v64 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v64 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v272 = l.v60;
            return Some(762);
        }
        762 => {
            l.v213 = (l.v272 | (l.v271 as i64));
            return Some(758);
        }
        763 => {
            return Some(764);
        }
        764 => {
            l.v120 = ((l.a2.wrapping_add(2_i64)) as i32);
            let _ = ((l.v13.wrapping_add(7080_i64)), (l.v120 as i64));
            let _ = ((l.v13.wrapping_add(7143_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(32_i64)), 0_i64);
            l.v17 = ((if ((l.a2.wrapping_add(39_i64)) == 216_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v121 = (l.a2.wrapping_add(2_i64));
            l.v122 = ((l.a2.wrapping_add(3_i64)) as u64);
            l.v545 = l.a3;
            return Some(if (!((l.v17 as i64) != 0_i64)) { 765 } else { 770 });
        }
        765 => {
            l.v123 = ((l.a2.wrapping_add(4_i64)) as u64);
            l.v211 = (l.a2.wrapping_add(5_i64));
            l.v212 = ((l.a2.wrapping_add(6_i64)) as u64);
            return Some(if ((l.a2.wrapping_add(63_i64)) == 216_i64) { 766 } else { 768 });
        }
        766 => {
            return Some(776);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(813);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(if ((l.v122 as i64) >= 25_i64) { 771 } else { 815 });
        }
        771 => {
            l.v508 = l.a2;
            l.v509 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v509 == 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(811);
        }
        773 => {
            return Some(774);
        }
        774 => {
            l.v121 = l.v509;
            l.v123 = ((l.v510 as i64) as u64);
            l.a2 = l.v508;
            l.v17 = ((if ((l.v508.wrapping_add(63_i64)) == 216_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v211 = (l.v508.wrapping_add(5_i64));
            l.v212 = ((l.v508.wrapping_add(6_i64)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 775 } else { 812 });
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(if ((l.v212 as i64) < 25_i64) { 777 } else { 807 });
        }
        777 => {
            l.v365 = ((((l.v212 as i64) | -64_i64).wrapping_shl((56_i64 as u32))) as u64);
            return Some(if ((l.v212 as i64) > 15_i64) { 778 } else { 785 });
        }
        778 => {
            return Some(if ((l.v212 as i64) == 16_i64) { 779 } else { 780 });
        }
        779 => {
            l.v366 = (0_i64 as u64);
            return Some(781);
        }
        780 => {
            l.v366 = (((l.v211.wrapping_add(((l.v212 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v212 as i64))) as u32))) as u64);
            return Some(781);
        }
        781 => {
            l.v367 = (l.v211 as u64);
            l.v17 = ((if ((l.v212 as i64) == 24_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v212 = ((l.v211.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 782 } else { 783 });
        }
        782 => {
            l.v365 = (0_i64 as u64);
            return Some(783);
        }
        783 => {
            l.v365 = (((l.v365 as i64) | (l.v366 as i64)) as u64);
            return Some(798);
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(if ((l.v212 as i64) <= 7_i64) { 786 } else { 796 });
        }
        786 => {
            return Some(if ((l.v212 as i64) <= 3_i64) { 787 } else { 794 });
        }
        787 => {
            return Some(if ((l.v212 as i64) <= 1_i64) { 788 } else { 793 });
        }
        788 => {
            return Some(if ((l.v212 as i64) != 1_i64) { 789 } else { 791 });
        }
        789 => {
            l.v212 = (0_i64 as u64);
            l.v367 = (0_i64 as u64);
            return Some(798);
        }
        790 => {
            return Some(791);
        }
        791 => {
            l.v367 = (l.v211 as u64);
            return Some(805);
        }
        792 => {
            return Some(793);
        }
        793 => {
            l.v368 = (((l.v211.wrapping_add(((l.v212 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v212 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v369 = l.v211;
            return Some(795);
        }
        794 => {
            l.v368 = (((l.v211.wrapping_add(((l.v212 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v212 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v369 = l.v211;
            return Some(795);
        }
        795 => {
            l.v367 = ((l.v369 | (l.v368 as i64)) as u64);
            return Some(804);
        }
        796 => {
            l.v367 = (l.v211 as u64);
            return Some(if ((l.v212 as i64) != 8_i64) { 797 } else { 803 });
        }
        797 => {
            l.v212 = (((l.v211.wrapping_add(((l.v212 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v212 as i64))) as u32))) as u64);
            return Some(798);
        }
        798 => {
            l.v211 = (l.v367 as i64);
            return Some(799);
        }
        799 => {
            l.v511 = ((l.a2.wrapping_add(1_i64)) as i32);
            let _ = memset(&[(l.v554.wrapping_add(3_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(6_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(9_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v555, 0_i64, 23_i64]);
            l.v560 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v561 = (0_i64 as i8);
            l.v556 = (0_i64 as i128);
            l.v557 = 0_i64;
            let _ = (l.v553, l.v121);
            let _ = ((l.v553.wrapping_add(8_i64)), (l.v122 as i64));
            let _ = ((l.v553.wrapping_add(16_i64)), (l.v123 as i64));
            let _ = ((l.v554.wrapping_add(0_i64)), l.v211);
            let _ = ((l.v554.wrapping_add(1_i64)), (l.v212 as i64));
            let _ = ((l.v554.wrapping_add(2_i64)), (l.v365 as i64));
            l.v558 = ((l.v511 as i64) as i32);
            let _ = memset(&[l.v563, 0_i64, 3_i64]);
            l.v562 = ((l.v120 as i64) as i32);
            let _ = ((((((l.v554.wrapping_add(5_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(8_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(11_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v559 = (0_i64 as i32);
            let _ = ((((((l.v555.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((0_i64.wrapping_add(31_i64)), -1_i64);
            l.v512 = (sub_11c6ed0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(7108_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v513 = (1_i64 as i8);
            return Some(if (((l.v512 as i64) & 1_i64) == 0_i64) { 800 } else { 801 });
        }
        _ => None,
    }
}

// split-helper 21/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part20(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_11ea890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1720b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v513 = (sub_11ea890(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3080_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3088_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(7108_i64))]); 0_i64 })]) as i8);
            return Some(801);
        }
        801 => {
            l.p_ptr = 0_i64;
            l.v171 = ((l.v513 as i64) as i8);
            return Some(226);
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(805);
        }
        805 => {
            l.v212 = (0_i64 as u64);
            return Some(798);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v524 = l.a2;
            l.v211 = sub_172220(&[0_i64, 0_i64]);
            return Some(if (l.v211 != 0_i64) { 808 } else { 810 });
        }
        808 => {
            l.a2 = l.v524;
            return Some(799);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(811);
        }
        811 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(812);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v365 = ((l.a2.wrapping_add(7_i64)) as u64);
            return Some(799);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v123 = ((((l.v122 as i64) | -64_i64).wrapping_shl((56_i64 as u32))) as u64);
            return Some(if ((l.v122 as i64) > 15_i64) { 816 } else { 827 });
        }
        816 => {
            return Some(if ((l.v122 as i64) == 16_i64) { 817 } else { 818 });
        }
        817 => {
            l.v124 = 0_i64;
            return Some(819);
        }
        818 => {
            l.v124 = ((l.v121.wrapping_add(((l.v122 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v122 as i64))) as u32)));
            return Some(819);
        }
        819 => {
            l.v273 = (l.v121 as u64);
            l.v17 = ((if ((l.v122 as i64) == 24_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v122 = ((l.v121.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 820 } else { 821 });
        }
        820 => {
            l.v123 = (0_i64 as u64);
            return Some(821);
        }
        821 => {
            l.v123 = (((l.v123 as i64) | l.v124) as u64);
            return Some(822);
        }
        822 => {
            l.v121 = (l.v273 as i64);
            l.v211 = (l.a2.wrapping_add(5_i64));
            l.v212 = ((l.a2.wrapping_add(6_i64)) as u64);
            return Some(if ((l.a2.wrapping_add(63_i64)) == 216_i64) { 823 } else { 825 });
        }
        823 => {
            return Some(776);
        }
        824 => {
            return Some(825);
        }
        825 => {
            return Some(813);
        }
        826 => {
            return Some(827);
        }
        827 => {
            return Some(if ((l.v122 as i64) > 7_i64) { 828 } else { 833 });
        }
        828 => {
            l.v273 = (l.v121 as u64);
            return Some(if ((l.v122 as i64) != 8_i64) { 829 } else { 831 });
        }
        829 => {
            l.v122 = (((l.v121.wrapping_add(((l.v122 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v122 as i64))) as u32))) as u64);
            return Some(822);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(839);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(if ((l.v122 as i64) <= 3_i64) { 834 } else { 842 });
        }
        834 => {
            return Some(if ((l.v122 as i64) <= 1_i64) { 835 } else { 841 });
        }
        835 => {
            return Some(if ((l.v122 as i64) != 1_i64) { 836 } else { 838 });
        }
        836 => {
            l.v122 = (0_i64 as u64);
            l.v273 = (0_i64 as u64);
            return Some(822);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v273 = (l.v121 as u64);
            return Some(839);
        }
        839 => {
            l.v122 = (0_i64 as u64);
            return Some(822);
        }
        _ => None,
    }
}

// split-helper 22/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part21(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1158fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11caf70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ea890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            l.v332 = (((l.v121.wrapping_add(((l.v122 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v122 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v333 = l.v121;
            return Some(843);
        }
        842 => {
            l.v332 = (((l.v121.wrapping_add(((l.v122 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v122 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v333 = l.v121;
            return Some(843);
        }
        843 => {
            l.v273 = ((l.v333 | (l.v332 as i64)) as u64);
            return Some(839);
        }
        844 => {
            return Some(845);
        }
        845 => {
            return Some(846);
        }
        846 => {
            return Some(if ((l.i != 8_i64) || ((l.v13.wrapping_add(32_i64)) == 0_i64)) { 847 } else { 849 });
        }
        847 => {
            l._ret = (sub_11caf70(&[0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 }), (if (0_i64 == 10_i64) { 1_i64 } else { 0_i64 }), 0_i64, 0_i64]) as i8);
            return None;
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v14 = ((l.v13.wrapping_add(6280_i64)).wrapping_sub(264_i64));
            l.v15 = (264_i64.wrapping_mul((l.v13.wrapping_add(6288_i64))));
            return Some(850);
        }
        850 => {
            return Some(if (l.v15 == 0_i64) { 851 } else { 853 });
        }
        851 => {
            l._ret = (sub_11caf70(&[0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 }), (if (0_i64 == 10_i64) { 1_i64 } else { 0_i64 }), 0_i64, 0_i64]) as i8);
            return None;
        }
        852 => {
            return Some(853);
        }
        853 => {
            l.v16 = (l.v14.wrapping_add(264_i64));
            l.v15 = (l.v15 as i64).wrapping_sub(264_i64);
            l.v17 = ((if ((l.v14.wrapping_add(264_i64)) == (l.v13.wrapping_add(40_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v14 = (l.v14 as i64).wrapping_add(264_i64);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 850 } else { 854 });
        }
        854 => {
            l.v18 = (l.v16.wrapping_add(1_i64));
            return Some(if (l.v18 > -9223372036854775805_i64) { 855 } else { 859 });
        }
        855 => {
            return Some(if (l.v18 == -1_i64) { 856 } else { 857 });
        }
        856 => {
            let _ = ((l.v16.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v16.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.v16.wrapping_add(3_i64)), 0_i64);
            return Some(857);
        }
        857 => {
            let _ = sub_1158fc0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        858 => {
            return Some(859);
        }
        859 => {
            l._ret = (sub_11caf70(&[0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 }), (if (0_i64 == 10_i64) { 1_i64 } else { 0_i64 }), 0_i64, 0_i64]) as i8);
            return None;
        }
        860 => {
            return Some(861);
        }
        861 => {
            l.v21 = ((l.v13.wrapping_add(7108_i64)) as u32);
            return Some(if ((l.v13.wrapping_add(6720_i64)) != 0_i64) { 862 } else { 874 });
        }
        862 => {
            l.v22 = (l.v13.wrapping_add(3080_i64));
            l.v23 = ((l.v13.wrapping_add(3088_i64)) as u64);
            l.v24 = ((l.v13.wrapping_add(7108_i64)) as i32);
            return Some(863);
        }
        863 => {
            return Some(if ((l.v24 as i64) == -1_i64) { 864 } else { 866 });
        }
        864 => {
            return Some(877);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v25 = (((l.v24 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v23 as i64) <= (l.v25 as i64)) { 867 } else { 869 });
        }
        867 => {
            return Some(877);
        }
        868 => {
            return Some(869);
        }
        869 => {
            l.v26 = (2184_i64.wrapping_mul((l.v25 as i64)));
            return Some(if ((l.v22.wrapping_add((l.v26.wrapping_add(2175_i64)))) != (((((l.v24 as i64) as u64) >> 8) as u8) as i64)) { 870 } else { 872 });
        }
        870 => {
            return Some(877);
        }
        871 => {
            return Some(872);
        }
        872 => {
            l.v17 = ((if ((l.v24 as i64) == (l.v13.wrapping_add(6724_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v24 = ((l.v22.wrapping_add((l.v26.wrapping_add(2136_i64)))) as i32);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 863 } else { 873 });
        }
        873 => {
            l.v27 = l.a2;
            return Some(875);
        }
        874 => {
            l.v27 = l.a2;
            l.v22 = (l.v13.wrapping_add(3080_i64));
            l.v23 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(875);
        }
        875 => {
            return Some(if (sub_11ea890(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 876 } else { 879 });
        }
        876 => {
            return Some(877);
        }
        877 => {
            l.v19 = (0_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        878 => {
            return Some(879);
        }
        879 => {
            l.v545 = l.a3;
            l.v202 = (((l.v21 as i64) & 16777215_i64) as u64);
            l.v203 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v203 as i64) <= (l.v202 as i64)) { 880 } else { 881 });
        }
        _ => None,
    }
}

// split-helper 23/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part22(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c48a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c5110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_115ac40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f1120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            let _ = sub_172658(&[(0_i64 & 16777215_i64), 0_i64, 0_i64]);
            return Some(881);
        }
        881 => {
            l.v204 = ((l.v13.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v202 as i64))).wrapping_add(2120_i64))));
            l.v205 = l.v27;
            return Some(if ((l.v204 != 0_i64) && (({ l.v206 = (l.v204.wrapping_add(48_i64)); (l.v206 as i64) }) != 0_i64)) { 882 } else { 952 });
        }
        882 => {
            let _ = ((l.s1.wrapping_add(0_i64)), (2184_i64.wrapping_mul((l.v202 as i64))));
            l.v207 = (l.v206.wrapping_add(5_i64));
            return Some(if ((l.v206.wrapping_add(190_i64)) == (l.v206.wrapping_add(191_i64))) { 883 } else { 887 });
        }
        883 => {
            l.v584 = 0_i64;
            l.v585 = (0_i64.wrapping_add(1_i64));
            l.v586 = 0_i64;
            l.v208 = (l.v27.wrapping_add(3_i64));
            l.v209 = ((if (l.v208 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v19 = (1_i64 as i8);
            return Some(if ((l.v208 == 0_i64) && (l.v207 == 2_i64)) { 884 } else { 886 });
        }
        884 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        885 => {
            return Some(886);
        }
        886 => {
            let _ = ((l.v546.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v210 = 0_i64;
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(895);
        }
        887 => {
            let _ = sub_10c48a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v205 = l.v27;
            let _ = ((l.v546.wrapping_add(0_i64)), l.v585);
            l.v208 = (l.v27.wrapping_add(3_i64));
            return Some(if ((l.v208 | (l.v207 ^ 2_i64)) == 0_i64) { 888 } else { 894 });
        }
        888 => {
            l.v19 = (1_i64 as i8);
            return Some(if (l.v584 == 0_i64) { 889 } else { 891 });
        }
        889 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        890 => {
            return Some(891);
        }
        891 => {
            return Some(892);
        }
        892 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            l.v19 = (1_i64 as i8);
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        893 => {
            return Some(894);
        }
        894 => {
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), l.v584);
            l.v210 = l.v586;
            l.v209 = ((if (l.v208 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(895);
        }
        895 => {
            l.v19 = ((l.v209 as i64) as i8);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.v209 as i64));
            return Some(if (l.v207 != 2_i64) { 896 } else { 951 });
        }
        896 => {
            return Some(897);
        }
        897 => {
            l.v521 = l.v205;
            let _ = sub_115ac40(&[(0_i64.wrapping_add(8_i64)), ({ let _ = (0_i64, [(l.v205.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v372 = ((l.v13.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v591, 0_i64, 23_i64]);
            let _ = memset(&[(l.v591.wrapping_add(24_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v593, 0_i64, 0_i64]);
            let _ = memset(&[l.v595, 0_i64, 23_i64]);
            let _ = memset(&[(l.v595.wrapping_add(24_i64)), 0_i64, 23_i64]);
            l.v601 = (0_i64 as i32);
            let _ = ((l.v589 as i64), 0_i64);
            l.v602 = (0_i64 as i8);
            l.v597 = (0_i64 as i128);
            l.v598 = 0_i64;
            let _ = ((l.v591.wrapping_add(23_i64)), -64_i64);
            l.v592 = (-64_i64 as i8);
            l.v599 = (0_i64 as i32);
            l.v604 = (0_i64 as i8);
            l.v603 = ((l.v372 as i64) as i32);
            l.v594 = (-64_i64 as i8);
            l.v605 = (256_i64 as i16);
            let _ = ((l.v595.wrapping_add(23_i64)), -64_i64);
            let _ = ((l.v595.wrapping_add(47_i64)), -64_i64);
            l.v600 = (0_i64 as i32);
            let _ = strcpy(&[l.v596, ("insertCompositionText".as_ptr() as i64)]);
            let _ = ((l.v596.wrapping_add(11_i64)), -11008_i64);
            let _ = sub_12f1120(&[0_i64, 0_i64]);
            l.v575 = ((l.v556 as i64) as i128);
            l.v576 = l.v557;
            l.v579 = ((l.v560 as i64) as i32);
            let _ = (0_i64, 0_i64);
            l.v580 = ((l.v561 as i64) as i8);
            let _ = qmemcpy(&[l.v573, l.v553, 0_i64]);
            let _ = qmemcpy(&[l.v574, l.v554, 96_i64]);
            l.v577 = ((l.v558 as i64) as i32);
            let _ = ((l.v582.wrapping_add(0_i64)), (l.v563.wrapping_add(0_i64)));
            l.v581 = ((l.v562 as i64) as i32);
            l.v578 = ((l.v559 as i64) as i32);
            let _ = ((l.v574.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v574.wrapping_add(112_i64)), -4611686018427387904_i64);
            let _ = ((((l.v582.wrapping_add(1_i64)) as u8) as i64), 0_i64);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(if ((((((l.v555.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64) == 216_i64) { 898 } else { 899 });
        }
        898 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(899);
        }
        899 => {
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v373 = ((l.v13.wrapping_add(3088_i64)) as u64);
            l.v374 = (l.s1.wrapping_add(0_i64));
            return Some(if ((l.v373 as i64) > (l.v202 as i64)) { 900 } else { 949 });
        }
        900 => {
            l.v375 = ((l.s1.wrapping_add(0_i64)).wrapping_add(((l.v13.wrapping_add(3080_i64)).wrapping_add(2120_i64))));
            l.v376 = l.v521;
            return Some(if (l.v375 == 0_i64) { 901 } else { 903 });
        }
        901 => {
            return Some(925);
        }
        902 => {
            return Some(903);
        }
        903 => {
            l.v377 = (l.v375.wrapping_add(48_i64));
            return Some(if (l.v377 == 0_i64) { 904 } else { 906 });
        }
        904 => {
            return Some(925);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(if (((if ((l.v377.wrapping_add(1520_i64)) != (l.v377.wrapping_add(1528_i64))) { 1_i64 } else { 0_i64 }) & ((l.v550 as i64).wrapping_add(0_i64))) != 0_i64) { 907 } else { 915 });
        }
        907 => {
            l.v544 = ((((((l.v544 as i64) >> 8) << 8) | (((l.v209 as i64) as u8) as i64))) as u64);
            let _ = sub_10c5110(&[0_i64]);
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v375.wrapping_add(48_i64)).wrapping_add(1456_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v375.wrapping_add(48_i64)).wrapping_add(1464_i64))]); 0_i64 })]);
            l.v378 = (0_i64.wrapping_add(1_i64));
            let _ = sub_115ac40(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            l.v373 = ((l.v13.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v373 as i64) <= (l.v202 as i64)) { 908 } else { 910 });
        }
        908 => {
            return Some(950);
        }
        909 => {
            return Some(910);
        }
        910 => {
            l.v379 = (l.v13.wrapping_add(3080_i64));
            l.v380 = ((l.s1.wrapping_add(0_i64)).wrapping_add((l.v379.wrapping_add(1840_i64))));
            l.v17 = ((if (((l.s1.wrapping_add(0_i64)).wrapping_add((l.v379.wrapping_add(1863_i64)))) == 216_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v376 = l.v521;
            return Some(if ((l.v17 as i64) != 0_i64) { 911 } else { 912 });
        }
        911 => {
            let _ = free(&[0_i64]);
            l.v376 = l.v521;
            return Some(912);
        }
        912 => {
            let _ = ((l.v380.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v380, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 913 } else { 914 });
        }
        913 => {
            let _ = free(&[0_i64]);
            l.v376 = l.v521;
            return Some(914);
        }
        914 => {
            l.v373 = ((l.v13.wrapping_add(3088_i64)) as u64);
            l.v209 = ((l.v544 as i64) != 0_i64);
            return Some(915);
        }
        915 => {
            return Some(if ((l.v373 as i64) > (l.v202 as i64)) { 916 } else { 948 });
        }
        916 => {
            l.v381 = (l.v374.wrapping_add(((l.v13.wrapping_add(3080_i64)).wrapping_add(2120_i64))));
            return Some(if (l.v381 != 0_i64) { 917 } else { 924 });
        }
        917 => {
            l.v382 = (l.v381.wrapping_add(48_i64));
            return Some(if (l.v382 != 0_i64) { 918 } else { 923 });
        }
        918 => {
            l.v383 = ((l.v209 as i64) != 0_i64);
            l.v384 = 2_i64;
            return Some(if (((l.v550 as i64).wrapping_add(0_i64)) != 0_i64) { 919 } else { 920 });
        }
        919 => {
            l.v385 = l.v376;
            let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [(l.v376.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.v376.wrapping_add(3_i64))]); 0_i64 })]);
            l.v384 = (l.v385.wrapping_add(4_i64));
            let _ = (0_i64, (l.v385.wrapping_add(40_i64)));
            l.v382 = (l.v381.wrapping_add(48_i64));
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part23(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114d430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_115ac40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1181dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118d810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f1120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        920 => {
            return Some(if (((l.v382.wrapping_add(40_i64)) != 2_i64) && ((l.v382.wrapping_add(16_i64)) != 0_i64)) { 921 } else { 922 });
        }
        921 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v382.wrapping_add(24_i64))]); 0_i64 })]);
            l.v382 = (l.v381.wrapping_add(48_i64));
            return Some(922);
        }
        922 => {
            let _ = ((l.v382.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v382.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v382.wrapping_add(40_i64)), l.v384);
            let _ = ((l.v382.wrapping_add(48_i64)), 0_i64);
            l.v209 = ((l.v383 as i64) != 0_i64);
            return Some(923);
        }
        923 => {
            return Some(924);
        }
        924 => {
            return Some(925);
        }
        925 => {
            let _ = sub_114d430(&[(0_i64.wrapping_add(3072_i64)), 0_i64, 0_i64]);
            let _ = sub_1181dc0(&[0_i64, 0_i64]);
            let _ = sub_118d810(&[0_i64, 0_i64, 0_i64]);
            l.v386 = (l.src.wrapping_add(1_i64));
            let _ = sub_115ac40(&[(0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_12f1120(&[0_i64, 0_i64]);
            l.v575 = ((l.v556 as i64) as i128);
            l.v576 = l.v557;
            l.v579 = ((l.v560 as i64) as i32);
            let _ = (0_i64, 0_i64);
            l.v580 = ((l.v561 as i64) as i8);
            let _ = qmemcpy(&[l.v573, l.v553, 0_i64]);
            let _ = qmemcpy(&[l.v574, l.v554, 24_i64]);
            l.v577 = ((l.v558 as i64) as i32);
            let _ = ((l.v582.wrapping_add(0_i64)), (l.v563.wrapping_add(0_i64)));
            l.v581 = ((l.v562 as i64) as i32);
            let _ = qmemcpy(&[(l.v574.wrapping_add(48_i64)), (l.v554.wrapping_add(6_i64)), 24_i64]);
            let _ = qmemcpy(&[(l.v574.wrapping_add(72_i64)), (l.v554.wrapping_add(9_i64)), 24_i64]);
            l.v578 = ((l.v559 as i64) as i32);
            let _ = qmemcpy(&[(l.v574.wrapping_add(96_i64)), l.v555, 24_i64]);
            let _ = ((((l.v582.wrapping_add(1_i64)) as u8) as i64), (l.v563.wrapping_add(1_i64)));
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(if ((((((l.v554.wrapping_add(5_i64)) as u64) >> 8) as u8) as i64) == 216_i64) { 926 } else { 934 });
        }
        926 => {
            let _ = free(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if ((l.v209 as i64) != 0_i64) { 927 } else { 933 });
        }
        927 => {
            return Some(928);
        }
        928 => {
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 929 } else { 931 });
        }
        929 => {
            return Some(940);
        }
        930 => {
            return Some(931);
        }
        931 => {
            return Some(946);
        }
        932 => {
            return Some(933);
        }
        933 => {
            return Some(938);
        }
        934 => {
            return Some(if ((l.v209 as i64) != 0_i64) { 935 } else { 937 });
        }
        935 => {
            return Some(928);
        }
        936 => {
            return Some(937);
        }
        937 => {
            return Some(938);
        }
        938 => {
            l.v514 = ((l.v13.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v553, 0_i64, 23_i64]);
            let _ = memset(&[l.v554, 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(3_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(6_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(9_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v555, 0_i64, 23_i64]);
            l.v560 = (0_i64 as i32);
            let _ = memset(&[0_i64, 0_i64, 24_i64]);
            l.v561 = (0_i64 as i8);
            l.v556 = (0_i64 as i128);
            l.v557 = 0_i64;
            let _ = ((l.v553.wrapping_add(23_i64)), -64_i64);
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v558 = (0_i64 as i32);
            let _ = memset(&[l.v563, 0_i64, 3_i64]);
            l.v562 = ((l.v514 as i64) as i32);
            let _ = ((((((l.v554.wrapping_add(5_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(8_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(11_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v559 = (0_i64 as i32);
            let _ = ((((((l.v555.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), -4611686018427387904_i64);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 939 } else { 945 });
        }
        939 => {
            return Some(940);
        }
        940 => {
            let _ = sub_11ac550(&[0_i64]);
            l.v19 = (1_i64 as i8);
            return Some(if (((l.v547 as i64).wrapping_add(0_i64)) == 0_i64) { 941 } else { 943 });
        }
        941 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        942 => {
            return Some(943);
        }
        943 => {
            return Some(892);
        }
        944 => {
            return Some(945);
        }
        945 => {
            return Some(946);
        }
        946 => {
            let _ = free(&[0_i64]);
            return Some(940);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            return Some(950);
        }
        950 => {
            let _ = sub_172658(&[(0_i64 & 16777215_i64), 0_i64, 0_i64]);
            return Some(951);
        }
        951 => {
            return Some(956);
        }
        952 => {
            l.v584 = 0_i64;
            l.v585 = (0_i64.wrapping_add(1_i64));
            l.v586 = 0_i64;
            l.v208 = (l.v27.wrapping_add(3_i64));
            l.v19 = (1_i64 as i8);
            return Some(if (l.v208 == 0_i64) { 953 } else { 955 });
        }
        953 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        954 => {
            return Some(955);
        }
        955 => {
            let _ = ((l.s1.wrapping_add(0_i64)), (2184_i64.wrapping_mul((l.v202 as i64))));
            let _ = ((l.v546.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v547 as i64).wrapping_add(0_i64)), 0_i64);
            l.v210 = 0_i64;
            return Some(956);
        }
        956 => {
            l.v520 = ((l.v19 as i64) as i8);
            l.v370 = l.v205;
            let _ = sub_115ac40(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v371 = ((l.v13.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v553, 0_i64, 23_i64]);
            let _ = memset(&[l.v554, 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(3_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(6_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(9_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v555, 0_i64, 23_i64]);
            l.v560 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v561 = (0_i64 as i8);
            l.v556 = (0_i64 as i128);
            l.v557 = 0_i64;
            let _ = ((l.v553.wrapping_add(23_i64)), -64_i64);
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v558 = (0_i64 as i32);
            let _ = memset(&[l.v563, 0_i64, 3_i64]);
            l.v562 = ((l.v371 as i64) as i32);
            let _ = ((((((l.v554.wrapping_add(5_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(8_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(11_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v559 = (0_i64 as i32);
            let _ = ((((((l.v555.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_11ac550(&[0_i64]);
            l.v205 = l.v370;
            l.v209 = (1_i64 != 0_i64);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.v520 as i64));
            return Some(897);
        }
        957 => {
            return Some(958);
        }
        958 => {
            l.v39 = ((l.v13.wrapping_add(7108_i64)) as u32);
            l.v17 = ((if ((l.v13.wrapping_add(7143_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v13.wrapping_add(7143_i64)), 0_i64);
            l.v19 = (1_i64 as i8);
            return Some(if (!((l.v17 as i64) != 0_i64)) { 959 } else { 961 });
        }
        959 => {
            l._ret = (((l.v19 as i64) & 1_i64) as i8);
            return None;
        }
        _ => None,
    }
}

// split-helper 25/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part24(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_115ac40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c6ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ea890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130d970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130d9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1720b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            l.v40 = (l.a2.wrapping_add(2_i64));
            l.v41 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v41 as i64) >= 25_i64) { 962 } else { 966 });
        }
        962 => {
            l.v269 = sub_172220(&[({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 })]);
            return Some(if (l.v269 == 0_i64) { 963 } else { 964 });
        }
        963 => {
            let _ = sub_1720b0(&[0_i64]);
            return Some(964);
        }
        964 => {
            l.v270 = ((l.v41 as i64) as u64);
            return Some(984);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v42 = ((((l.v41 as i64) | -64_i64).wrapping_shl((56_i64 as u32))) as u64);
            return Some(if ((l.v41 as i64) > 15_i64) { 967 } else { 974 });
        }
        967 => {
            return Some(if ((l.v41 as i64) == 16_i64) { 968 } else { 969 });
        }
        968 => {
            l.v43 = (0_i64 as u64);
            return Some(970);
        }
        969 => {
            l.v43 = (((l.v40.wrapping_add(((l.v41 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v41 as i64))) as u32))) as u64);
            return Some(970);
        }
        970 => {
            l.v269 = l.v40;
            l.v270 = ((l.v40.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v41 as i64) == 24_i64) { 971 } else { 972 });
        }
        971 => {
            l.v42 = (0_i64 as u64);
            return Some(972);
        }
        972 => {
            l.v42 = (((l.v42 as i64) | (l.v43 as i64)) as u64);
            return Some(984);
        }
        973 => {
            return Some(974);
        }
        974 => {
            return Some(if ((l.v41 as i64) > 7_i64) { 975 } else { 980 });
        }
        975 => {
            l.v269 = l.v40;
            return Some(if ((l.v41 as i64) != 8_i64) { 976 } else { 978 });
        }
        976 => {
            l.v270 = (((l.v40.wrapping_add(((l.v41 as i64).wrapping_sub(8_i64)))).wrapping_shr(((-8_i64.wrapping_mul((l.v41 as i64))) as u32))) as u64);
            return Some(984);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(1002);
        }
        979 => {
            return Some(980);
        }
        980 => {
            return Some(if ((l.v41 as i64) <= 3_i64) { 981 } else { 1005 });
        }
        981 => {
            return Some(if ((l.v41 as i64) <= 1_i64) { 982 } else { 1004 });
        }
        982 => {
            return Some(if ((l.v41 as i64) != 1_i64) { 983 } else { 1001 });
        }
        983 => {
            l.v270 = (0_i64 as u64);
            l.v269 = 0_i64;
            return Some(984);
        }
        984 => {
            l.v357 = ((l.v13.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v573, 0_i64, 23_i64]);
            let _ = memset(&[l.v574, 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(48_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(72_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v574.wrapping_add(96_i64)), 0_i64, 23_i64]);
            l.v579 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v580 = (0_i64 as i8);
            l.v575 = (0_i64 as i128);
            l.v576 = 0_i64;
            let _ = ((l.v573.wrapping_add(23_i64)), -64_i64);
            let _ = ((l.v574.wrapping_add(23_i64)), -64_i64);
            l.v577 = (0_i64 as i32);
            let _ = memset(&[l.v582, 0_i64, 3_i64]);
            l.v581 = ((l.v357 as i64) as i32);
            let _ = ((l.v574.wrapping_add(24_i64)), l.v269);
            let _ = ((l.v574.wrapping_add(32_i64)), (l.v270 as i64));
            let _ = ((l.v574.wrapping_add(40_i64)), (l.v42 as i64));
            let _ = ((l.v574.wrapping_add(71_i64)), -64_i64);
            let _ = ((l.v574.wrapping_add(95_i64)), -64_i64);
            l.v578 = (0_i64 as i32);
            let _ = ((l.v574.wrapping_add(119_i64)), -64_i64);
            let _ = ((0_i64.wrapping_add(31_i64)), -1_i64);
            let _ = sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v358 as i64) & 1_i64) != 0_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(490);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(if (sub_11ea890(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3080_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(3088_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 988 } else { 997 });
        }
        988 => {
            l.v359 = ((l.v13.wrapping_add(3088_i64)) as u64);
            l.v360 = (((l.v39 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v359 as i64) <= (l.v360 as i64)) { 989 } else { 990 });
        }
        989 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(990);
        }
        990 => {
            l.v361 = l.a3;
            l.v362 = ((l.v13.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v360 as i64))).wrapping_add(2120_i64))));
            return Some(if (l.v362 != 0_i64) { 991 } else { 996 });
        }
        991 => {
            l.v363 = (l.v362.wrapping_add(48_i64));
            return Some(if (l.v363 != 0_i64) { 992 } else { 995 });
        }
        992 => {
            return Some(if (((l.v363.wrapping_add(40_i64)) != 2_i64) && ((l.v363.wrapping_add(16_i64)) != 0_i64)) { 993 } else { 994 });
        }
        993 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v363.wrapping_add(24_i64))]); 0_i64 })]);
            l.v363 = (l.v362.wrapping_add(48_i64));
            return Some(994);
        }
        994 => {
            let _ = ((l.v363.wrapping_add(40_i64)), 2_i64);
            return Some(995);
        }
        995 => {
            return Some(996);
        }
        996 => {
            let _ = sub_115ac40(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_130d970(&[(0_i64.wrapping_add(6840_i64))]);
            let _ = strcpy(&[(l.v13.wrapping_add(6840_i64)), ("insertFromPaste".as_ptr() as i64)]);
            let _ = ((l.v13.wrapping_add(6856_i64)), -3530822107858468864_i64);
            let _ = ((l.v13.wrapping_add(6864_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(6880_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v13.wrapping_add(6888_i64)), 0_i64);
            let _ = sub_130d9c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v171 = (1_i64 as i8);
            return Some(998);
        }
        997 => {
            let _ = sub_115ac40(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v364 = ((l.v13.wrapping_add(7080_i64)) as i32);
            let _ = memset(&[l.v554, 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(3_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(6_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v554.wrapping_add(9_i64)), 0_i64, 23_i64]);
            let _ = memset(&[l.v555, 0_i64, 23_i64]);
            l.v560 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v561 = (0_i64 as i8);
            l.v556 = (0_i64 as i128);
            l.v557 = 0_i64;
            let _ = ((((((l.v554.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v558 = (0_i64 as i32);
            let _ = memset(&[l.v563, 0_i64, 3_i64]);
            l.v562 = ((l.v364 as i64) as i32);
            let _ = ((((((l.v554.wrapping_add(5_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(8_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((((((l.v554.wrapping_add(11_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            l.v559 = (0_i64 as i32);
            let _ = ((((((l.v555.wrapping_add(2_i64)) as u64) >> 8) as u8) as i64), -64_i64);
            let _ = ((0_i64.wrapping_add(31_i64)), -1_i64);
            l.v171 = (sub_11c6ed0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = sub_11ac550(&[0_i64]);
            return Some(998);
        }
        998 => {
            return Some(999);
        }
        999 => {
            l.p_ptr = 0_i64;
            return Some(226);
        }
        _ => None,
    }
}

// split-helper 26/26 | addr=0x1308180 | source=crates/kr-ui/src/interact.rs:598 | blocks=1000..1030
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1308180_part25(l: &mut Locals1308180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11a4ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c7890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            l.v269 = l.v40;
            return Some(1002);
        }
        1002 => {
            l.v270 = (0_i64 as u64);
            return Some(984);
        }
        1003 => {
            return Some(1004);
        }
        1004 => {
            l.v324 = (((l.v40.wrapping_add(((l.v41 as i64).wrapping_sub(2_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v41 as i64).wrapping_sub(2_i64)))) as u32))) as u64);
            l.v325 = l.v40;
            return Some(1006);
        }
        1005 => {
            l.v324 = (((l.v40.wrapping_add(((l.v41 as i64).wrapping_sub(4_i64)))).wrapping_shl(((8_i64.wrapping_mul(((l.v41 as i64).wrapping_sub(4_i64)))) as u32))) as u64);
            l.v325 = l.v40;
            return Some(1006);
        }
        1006 => {
            l.v269 = (l.v325 | (l.v324 as i64));
            return Some(1002);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            l.v125 = (l.v13.wrapping_add(5784_i64));
            l.v126 = (l.v13.wrapping_add(5792_i64));
            l.v127 = (l.v13.wrapping_add(5800_i64));
            let _ = ((l.v13.wrapping_add(5784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(5792_i64)), 4_i64);
            let _ = ((l.v13.wrapping_add(5800_i64)), 0_i64);
            return Some(if (l.v127 != 0_i64) { 1009 } else { 1012 });
        }
        1009 => {
            l.v128 = (4_i64.wrapping_mul(l.v127));
            l.v129 = 0_i64;
            return Some(1010);
        }
        1010 => {
            let _ = sub_11c7890(&[0_i64, (0_i64.wrapping_add(l.v129)), 0_i64, 0_i64]);
            l.v129 = (l.v129 as i64).wrapping_add(4_i64);
            return Some(if (l.v128 != l.v129) { 1010 } else { 1011 });
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            return Some(if (l.v125 != 0_i64) { 1013 } else { 1014 });
        }
        1013 => {
            let _ = free(&[0_i64]);
            return Some(1014);
        }
        1014 => {
            return Some(if ((l.v13.wrapping_add(1480_i64)) != 0_i64) { 1015 } else { 1021 });
        }
        1015 => {
            l.v130 = ((l.v13.wrapping_add(1464_i64)) as u64);
            return Some(if ((l.v130 as i64) != 0_i64) { 1016 } else { 1019 });
        }
        1016 => {
            let _ = memset(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(1456_i64))]); 0_i64 }), 0_i64, (0_i64.wrapping_add(17_i64))]);
            l.v131 = (((((l.v130 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v130 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v130 as i64) < 8_i64) { 1017 } else { 1018 });
        }
        1017 => {
            l.v131 = ((l.v130 as i64) as u64);
            return Some(1018);
        }
        1018 => {
            return Some(1020);
        }
        1019 => {
            l.v131 = (0_i64 as u64);
            return Some(1020);
        }
        1020 => {
            let _ = ((l.v13.wrapping_add(1480_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(1472_i64)), (l.v131 as i64));
            return Some(1021);
        }
        1021 => {
            let _ = ((l.v13.wrapping_add(7080_i64)), 0_i64);
            return Some(877);
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            return Some(877);
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            let _ = sub_11a4ad0(&[0_i64, ({ let _ = (0_i64, [(l.a2.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.a2.wrapping_add(3_i64))]); 0_i64 })]);
            return Some(877);
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            let _ = ((l.v13.wrapping_add(7080_i64)), (l.a2.wrapping_add(1_i64)));
            return Some(877);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1308180 | size=19916B | source=crates/kr-ui/src/interact.rs:598
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1308180(mut i: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: i128, mut a7: i128, mut a8: i64, mut _r8: i64, mut _r9: u64) -> i8 {
    let mut l = Locals1308180 {
        _r8,
        _r9,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        i,
        j: 0_i64,
        p_ptr: 0_i64,
        s1: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0.0_f32,
        v114: 0_i128,
        v115: 0.0_f32,
        v116: 0_i32,
        v117: 0_u32,
        v118: 0_u32,
        v119: 0.0_f32,
        v120: 0_i32,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_u64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0.0_f64,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i32,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_u64,
        v143: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v153: 0_i8,
        v154: 0_u32,
        v155: 0_u8,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0_i128,
        v168: 0_i8,
        v169: 0_u32,
        v17: false,
        v170: 0_u32,
        v171: 0_i8,
        v173: 0_i8,
        v174: 0_i8,
        v175: 0_i16,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i8,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_u32,
        v181: 0_i128,
        v182: 0.0_f64,
        v183: 0.0_f64,
        v184: 0_i8,
        v185: 0_u32,
        v186: 0_i8,
        v187: 0_u32,
        v188: 0_u32,
        v189: 0_u32,
        v19: 0_i8,
        v190: 0.0_f32,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i8,
        v195: 0_i64,
        v196: false,
        v197: 0_u32,
        v198: 0_i8,
        v199: 0_i64,
        v200: 0_i64,
        v201: 0.0_f64,
        v202: 0_u64,
        v203: 0_u64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: false,
        v21: 0_u32,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_u64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i8,
        v222: 0_i64,
        v223: 0_i128,
        v224: 0_i32,
        v225: 0_i8,
        v226: 0_i16,
        v227: 0_i8,
        v228: 0_i8,
        v229: 0_i32,
        v23: 0_u64,
        v230: 0_i32,
        v231: 0.0_f64,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v239: 0_u64,
        v24: 0_i32,
        v240: 0_i128,
        v242: 0_u64,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_u16,
        v248: 0_i8,
        v249: 0_i128,
        v25: 0_u64,
        v250: 0_i8,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i32,
        v256: 0.0_f32,
        v257: 0_u32,
        v258: 0_u32,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0.0_f64,
        v263: 0.0_f64,
        v264: 0_i64,
        v265: 0_i8,
        v266: 0_i32,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_u64,
        v271: 0_u64,
        v272: 0_i64,
        v273: 0_u64,
        v274: 0_u32,
        v275: 0.0_f64,
        v277: 0_u32,
        v278: 0_i16,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_u32,
        v283: 0_u64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_u64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_u32,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_u32,
        v304: 0_u32,
        v305: 0_u8,
        v306: 0_u64,
        v307: 0_u64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_i64,
        v312: 0_i8,
        v313: 0_i32,
        v314: 0_i16,
        v315: 0_u64,
        v316: 0_u64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i32,
        v32: 0_i128,
        v320: 0_u64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i128,
        v324: 0_u64,
        v325: 0_i64,
        v326: 0_u64,
        v327: 0_u64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i128,
        v330: 0_u64,
        v331: 0_i64,
        v332: 0_u64,
        v333: 0_i64,
        v334: 0_i32,
        v335: 0_i64,
        v336: 0_u32,
        v337: 0_i64,
        v338: 0_i8,
        v339: 0_i8,
        v34: 0_i64,
        v340: 0_i32,
        v341: 0_i64,
        v342: 0_i64,
        v343: false,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_u8,
        v349: 0_u8,
        v35: 0_u64,
        v350: false,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i8,
        v355: 0_i8,
        v356: 0_i8,
        v357: 0_i32,
        v358: 0_i8,
        v359: 0_u64,
        v36: 0_i128,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i32,
        v365: 0_u64,
        v366: 0_u64,
        v367: 0_u64,
        v368: 0_u64,
        v369: 0_i64,
        v370: 0_i64,
        v371: 0_i32,
        v372: 0_i32,
        v373: 0_u64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i32,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: false,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_u32,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i32,
        v393: 0_i32,
        v394: 0.0_f32,
        v395: 0.0_f32,
        v396: 0_u64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v40: 0_i64,
        v400: 0_u64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_u64,
        v407: 0_i128,
        v408: false,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i32,
        v416: 0_u64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_u64,
        v420: 0_i32,
        v421: 0_i128,
        v422: 0_i128,
        v423: 0_i64,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i32,
        v429: 0_i64,
        v43: 0_u64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: false,
        v436: false,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_u64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i32,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_u32,
        v448: 0_i64,
        v449: 0_u8,
        v45: 0_i128,
        v450: 0_u64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0.0_f64,
        v456: 0.0_f64,
        v457: 0_i128,
        v458: 0_i128,
        v459: 0_u64,
        v46: 0_i128,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i32,
        v463: 0_i64,
        v464: 0_u32,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i128,
        v47: 0_u32,
        v470: 0.0_f32,
        v471: 0.0_f32,
        v472: 0_i128,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0.0_f64,
        v476: 0_i64,
        v477: 0_i128,
        v478: 0_i128,
        v479: 0_i128,
        v48: 0_u32,
        v480: 0_u64,
        v481: 0.0_f64,
        v482: 0.0_f64,
        v483: 0.0_f32,
        v484: 0.0_f64,
        v485: 0.0_f64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_u8,
        v49: 0_u64,
        v490: 0_i32,
        v491: 0_u32,
        v492: 0_i64,
        v493: 0_i128,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i32,
        v497: 0_i128,
        v498: 0_i128,
        v499: 0_i128,
        v50: 0_u64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_u64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_u64,
        v507: 0_u32,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_u64,
        v511: 0_i32,
        v512: 0_i8,
        v513: 0_i8,
        v514: 0_i32,
        v515: 0_u8,
        v516: 0.0_f32,
        v517: 0_u8,
        v518: 0_u8,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i8,
        v521: 0_i64,
        v522: 0_i32,
        v523: 0_i32,
        v524: 0_i64,
        v525: 0_i8,
        v526: 0_i32,
        v527: 0_i32,
        v528: 0_i32,
        v529: 0_i32,
        v53: 0_i128,
        v530: 0_i32,
        v531: 0_u8,
        v532: 0_u32,
        v533: 0.0_f32,
        v534: 0_u32,
        v535: 0_u32,
        v536: 0_u32,
        v537: 0_u32,
        v538: 0_i8,
        v539: 0_i16,
        v54: 0_i128,
        v540: 0_i16,
        v541: 0_i16,
        v542: 0_i16,
        v544: 0_u64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i128,
        v548: 0.0_f64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i128,
        v551: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i128,
        v557: 0_i64,
        v558: 0_i32,
        v559: 0_i32,
        v56: 0_u64,
        v560: 0_i32,
        v561: 0_i8,
        v562: 0_i32,
        v563: 0_i64,
        v564: 0_u32,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i128,
        v568: 0_i128,
        v569: 0_i8,
        v57: 0_i128,
        v571: 0_i64,
        v573: 0_i64,
        v574: 0_i64,
        v575: 0_i128,
        v576: 0_i64,
        v577: 0_i32,
        v578: 0_i32,
        v579: 0_i32,
        v580: 0_i8,
        v581: 0_i32,
        v582: 0_i64,
        v583: 0_i128,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i128,
        v589: 0_i128,
        v59: 0_i32,
        v590: 0_i128,
        v591: 0_i64,
        v592: 0_i8,
        v593: 0_i64,
        v594: 0_i8,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i128,
        v598: 0_i64,
        v599: 0_i32,
        v60: 0_i64,
        v600: 0_i32,
        v601: 0_i32,
        v602: 0_i8,
        v603: 0_i32,
        v604: 0_i8,
        v605: 0_i16,
        v61: 0_u8,
        v62: 0_u8,
        v63: 0_u8,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_u8,
        v67: 0_u64,
        v68: 0_i32,
        v69: 0_i32,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_u8,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0.0_f32,
        v82: 0.0_f32,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_u8,
        v90: 0_i32,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0.0_f32,
        v95: 0.0_f32,
        v96: 0_i64,
        v97: 0_u64,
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
            0 => sub_1308180_part0(&mut l, _pc),
            1 => sub_1308180_part1(&mut l, _pc),
            2 => sub_1308180_part2(&mut l, _pc),
            3 => sub_1308180_part3(&mut l, _pc),
            4 => sub_1308180_part4(&mut l, _pc),
            5 => sub_1308180_part5(&mut l, _pc),
            6 => sub_1308180_part6(&mut l, _pc),
            7 => sub_1308180_part7(&mut l, _pc),
            8 => sub_1308180_part8(&mut l, _pc),
            9 => sub_1308180_part9(&mut l, _pc),
            10 => sub_1308180_part10(&mut l, _pc),
            11 => sub_1308180_part11(&mut l, _pc),
            12 => sub_1308180_part12(&mut l, _pc),
            13 => sub_1308180_part13(&mut l, _pc),
            14 => sub_1308180_part14(&mut l, _pc),
            15 => sub_1308180_part15(&mut l, _pc),
            16 => sub_1308180_part16(&mut l, _pc),
            17 => sub_1308180_part17(&mut l, _pc),
            18 => sub_1308180_part18(&mut l, _pc),
            19 => sub_1308180_part19(&mut l, _pc),
            20 => sub_1308180_part20(&mut l, _pc),
            21 => sub_1308180_part21(&mut l, _pc),
            22 => sub_1308180_part22(&mut l, _pc),
            23 => sub_1308180_part23(&mut l, _pc),
            24 => sub_1308180_part24(&mut l, _pc),
            25 => sub_1308180_part25(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x12f40b0 | size=309B | source=crates/kr-ui/src/interact.rs:1167
// attributed_module=kr_ui::interact | attr_crate=kr-ui | attr_source=crates/kr-ui/src/interact.rs:1167 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12f40b0(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut dest: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_1e2350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v5 = (a1.wrapping_add(786_i64));
    if (v5 == (a1.wrapping_add(784_i64))) {
        v8 = a2;
        let _ = sub_1e2350(&[(0_i64.wrapping_add(784_i64))]);
        a2 = v8;
    }
    v6 = (a1.wrapping_add(785_i64));
    let _ = ((v6.wrapping_add((33_i64.wrapping_mul(v5)))), a2);
    let _ = memcpy(&[(0_i64.wrapping_add(((33_i64.wrapping_mul(v5)).wrapping_add(1_i64)))), 0_i64, 0_i64]);
    let _ = ((a1.wrapping_add(786_i64)), (v5.wrapping_add(1_i64)));
    if (v5 >= 16_i64) {
        v7 = (v6.wrapping_add(1_i64));
        let _ = memcpy(&[dest, (0_i64.wrapping_add(2_i64)), 0_i64]);
        let _ = memmove(&[0_i64, (0_i64.wrapping_add(33_i64)), (0_i64.wrapping_mul(v5))]);
        let _ = ((a1.wrapping_add(786_i64)), v5);
        if (v7 == -2_i64) {
            let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
        if (v7 > -9223372036854775805_i64) {
            let _ = sub_11ac550(&[0_i64]);
            if (v7 > 0_i64) {
                let _ = free(&[ptr]);
            }
        }
    }
}

// evidence=ida-playable | addr=0x130cf50 | size=554B | source=crates/kr-ui/src/interact.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_130cf50(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i128 = 0_i128;
    let mut v17: i32 = 0_i32;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1da8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = ((((-1065810590584100411_i64.wrapping_mul(a3)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
                _pc = if ((a2.wrapping_add(16_i64)) == 0_i64) { 1 } else { 2 };
            }
            1 => {
                v29 = a1;
                v30 = a2;
                let _ = (0_i64, a4);
                v31 = a3;
                let _ = sub_1da8b0(&[a2, (a2.wrapping_add(32_i64))]);
                a2 = v30;
                a3 = v31;
                a1 = v29;
                a4 = 0_i64;
                _pc = 2;
            }
            2 => {
                result = a2;
                v8 = (a2.wrapping_add(8_i64));
                v9 = (((v6 as i64).wrapping_shr((57_i64 as u32))) as u64);
                v10 = (_mm_cvtsi32_si128(&[((v6 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v11 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v10 as i64), (v10 as i64)]), 0_i64]), 68_i64]) as i128);
                v12 = 0_i64;
                i = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 21 };
            }
            4 => {
                v14 = ((v8 & (v6 as i64)) as u64);
                v15 = (_mm_loadu_si128(&[(result.wrapping_add((v14 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), (v11 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 6 } else { 8 };
            }
            5 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 3;
            }
            6 => {
                _pc = 21;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if (v12 != 1_i64) { 10 } else { 14 };
            }
            10 => {
                let _ = (0_i64, _mm_movemask_epi8(&[(v15 as i64)]));
                _pc = if (0_i64 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                v12 = 0_i64;
                _pc = 20;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, (v8 & ((v14 as i64).wrapping_add(0_i64))));
                _pc = 14;
            }
            14 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), -1_i64])]) != 0_i64) { 15 } else { 19 };
            }
            15 => {
                v24 = ((result.wrapping_add(0_i64)) as i8);
                _pc = if ((v24 as i64) >= 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[result])]));
                let _ = ({ let _ = 0_i64; 0_i64 });
                v24 = ((result.wrapping_add(0_i64)) as i8);
                _pc = 17;
            }
            17 => {
                let _ = ((result.wrapping_add(0_i64)), (v9 as i64));
                let _ = (((result.wrapping_add(1_i64)).wrapping_add((v8 & (0_i64.wrapping_sub(16_i64))))), (v9 as i64));
                let _ = ((a2.wrapping_add(16_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(a2.wrapping_add(16_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((v24 as i64) & 1_i64)]), 0_i64, 2_i64])]));
                v25 = (1152921504606846970_i64.wrapping_mul(0_i64));
                let _ = (((result.wrapping_add((v25.wrapping_sub(6_i64)))).wrapping_add(0_i64)), a3);
                v26 = ((a4.wrapping_add(16_i64)) as i128);
                v27 = ((a4.wrapping_add(32_i64)) as i128);
                v28 = ((a4.wrapping_add(48_i64)) as i128);
                let _ = (((result.wrapping_add((v25.wrapping_sub(5_i64)))).wrapping_sub(8_i64)), a4);
                let _ = (((result.wrapping_add((v25.wrapping_sub(4_i64)))).wrapping_sub(8_i64)), (v26 as i64));
                let _ = (((result.wrapping_add((v25.wrapping_sub(3_i64)))).wrapping_sub(8_i64)), (v27 as i64));
                let _ = (((result.wrapping_add((v25.wrapping_sub(2_i64)))).wrapping_sub(8_i64)), (v28 as i64));
                let _ = (((result.wrapping_add((v25.wrapping_sub(1_i64)))).wrapping_sub(8_i64)), (a4.wrapping_add(64_i64)));
                let _ = (((result.wrapping_add((v25.wrapping_sub(1_i64)))).wrapping_add(1_i64)), (a4.wrapping_add(80_i64)));
                let _ = ((a1.wrapping_add(81_i64)), 2_i64);
                return result;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v12 = 1_i64;
                _pc = 20;
            }
            20 => {
                v6 = ((i.wrapping_add(((v14 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 3;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if true { 23 } else { 30 };
            }
            23 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, (-96_i64.wrapping_mul((v8 & ((v14 as i64).wrapping_add(0_i64))))));
                _pc = if (a3 == ((result.wrapping_add(-6_i64)).wrapping_add(0_i64))) { 24 } else { 26 };
            }
            24 => {
                _pc = 30;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v17 = ((0_i64.wrapping_sub(1_i64)) as i32);
                v17 = ((((((v17 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
                let _ = (0_i64, (v17 as i64));
                _pc = if ((v17 as i64) == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 9;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 22;
            }
            30 => {
                result = (result.wrapping_add(0_i64));
                let _ = ((a1.wrapping_add(80_i64)), ((result.wrapping_add(-1_i64)).wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(64_i64)), (result.wrapping_sub(24_i64)));
                v18 = (((result.wrapping_add(-6_i64)).wrapping_add(8_i64)) as i128);
                v19 = (((result.wrapping_add(-5_i64)).wrapping_add(8_i64)) as i128);
                v20 = (((result.wrapping_add(-4_i64)).wrapping_add(8_i64)) as i128);
                let _ = ((a1.wrapping_add(48_i64)), (result.wrapping_sub(40_i64)));
                let _ = ((a1.wrapping_add(32_i64)), (v20 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v19 as i64));
                let _ = (a1, (v18 as i64));
                v21 = ((a4.wrapping_add(16_i64)) as i128);
                v22 = ((a4.wrapping_add(32_i64)) as i128);
                v23 = ((a4.wrapping_add(48_i64)) as i128);
                let _ = ((result.wrapping_sub(88_i64)), a4);
                let _ = ((result.wrapping_sub(72_i64)), (v21 as i64));
                let _ = ((result.wrapping_sub(56_i64)), (v22 as i64));
                let _ = ((result.wrapping_sub(40_i64)), (v23 as i64));
                let _ = ((result.wrapping_sub(24_i64)), (a4.wrapping_add(64_i64)));
                let _ = (((result.wrapping_add(-1_i64)).wrapping_add(1_i64)), (a4.wrapping_add(80_i64)));
                return result;
            }
            31 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
