// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/boot_assets.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=324 | chunks=9
#[allow(dead_code)]
struct Locals5F5210 {
    ptr: i64,
    v10: i32,
    v11: u64,
    v12: u64,
    v13: u8,
    v14: u64,
    v15: i32,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u8,
    v2: u64,
    v20: u64,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u8,
    v26: i128,
    v27: i64,
    v28: u8,
    v29: i64,
    v3: i8,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i32,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u8,
    v39: i32,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: u8,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: u8,
    v52: i32,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i64,
    v58: i64,
    v59: u8,
    v6: u64,
    v60: u64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v8: u8,
    v9: u64,
}

// split-helper 1/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part0(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = (l.ptr as u64);
            return Some(1);
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            return Some(if (((l.v2 as i64) & 4_i64) == 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_172620(&[0_i64, 36_i64, 0_i64]);
            return Some(5);
        }
        5 => {
            return Some(if (((l.v2 as i64) & 3_i64) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(12);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v3 = ((if (((l.v2 as i64) & 32_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v4 = ((l.v2 as i64) as u64);
            l.v2 = (_InterlockedCompareExchange64(&[l.ptr, (((l.v2 as i64) & -8_i64).wrapping_add(1_i64)), (l.v2 as i64)]) as u64);
            return Some(if ((l.v4 as i64) == (l.v2 as i64)) { 9 } else { 11 });
        }
        9 => {
            return Some(17);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(2);
        }
        12 => {
            return Some(if ((l.v2 as i64) <= 63_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = sub_172620(&[0_i64, 38_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v3 = (((if (((l.v2 as i64).wrapping_sub(64_i64)) < 64_i64) { 1_i64 } else { 0_i64 }) | 2_i64) as i8);
            l.v5 = ((l.v2 as i64) as u64);
            l.v2 = (_InterlockedCompareExchange64(&[l.ptr, ((l.v2 as i64).wrapping_sub(64_i64)), (l.v2 as i64)]) as u64);
            return Some(if ((l.v5 as i64) != (l.v2 as i64)) { 1 } else { 16 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(match (l.v3 as i64) {
                0_i64 => 19, /* unrecovered variant at 0x5f5210 */
                1_i64 => 217, /* unrecovered variant at 0x5f5210 */
                2_i64 => 288, /* unrecovered variant at 0x5f5210 */
                3_i64 => 290, /* unrecovered variant at 0x5f5210 */
                _ => 323, /* unrecovered default arm at 0x5f5210 */
            });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v65.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v65.wrapping_add(1_i64)), l.ptr);
            let _ = ((l.v67.wrapping_add(0_i64)), l.v65);
            let _ = ((l.v67.wrapping_add(1_i64)), l.v65);
            let _ = ((l.v67.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.ptr.wrapping_add(12_i64)) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_1724b0(&[0_i64, 117_i64, 0_i64]);
            return Some(21);
        }
        21 => {
            l.v6 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v7 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v8 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v8 as i64) == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(31);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v8 as i64) == 2_i64) { 25 } else { 30 });
        }
        25 => {
            l.v9 = (0_i64 as u64);
            l.v10 = ((l.ptr.wrapping_add(2056_i64)) as i32);
            return Some(if ((l.ptr.wrapping_add(2056_i64)) == 0_i64) { 26 } else { 29 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v26 = ((l.ptr.wrapping_add(4_i64)) as i128);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(3_i64)), 1103806595072_i64);
            let _ = ((l.ptr.wrapping_add(18_i64)), (l.v26 as i64));
            let _ = qmemcpy(&[(l.ptr.wrapping_add(304_i64)), l.v68, 96_i64]);
            let _ = qmemcpy(&[(l.ptr.wrapping_add(400_i64)), l.v69, 32_i64]);
            let _ = ((l.ptr.wrapping_add(437_i64)), 0_i64);
            return Some(38);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(35);
        }
        30 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            l.v9 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v6 as i64)]);
            l.v10 = ((l.ptr.wrapping_add(2056_i64)) as i32);
            return Some(if ((l.ptr.wrapping_add(2056_i64)) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(27);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v10 as i64) != 3_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_5f5f20(&[l.v66, (l.ptr.wrapping_add(80_i64)), l.v67]);
            return Some(if ((((l.v66.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 39 } else { 141 });
        }
        39 => {
            let _ = ((l.ptr.wrapping_add(2056_i64)), 3_i64);
            l.v28 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v28 as i64) != 0_i64) { 40 } else { 139 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part1(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v28 as i64) == 2_i64) { 41 } else { 138 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v29 = l.ptr;
            l.v30 = l.v68;
            return Some(43);
        }
        43 => {
            return Some(if true { 44 } else { 61 });
        }
        44 => {
            return Some(if ((l.v29 & 1_i64) == 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_172620(&[0_i64, 35_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            return Some(if ((l.v29 & 32_i64) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(61);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v31 = ((l.v29 & -34_i64) as u64);
            return Some(if ((l.v29 & 4_i64) != 0_i64) { 50 } else { 53 });
        }
        50 => {
            return Some(if (l.v29 < 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_172620(&[0_i64, 47_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            l.v32 = ((l.v31 as i64).wrapping_add(64_i64));
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(57);
        }
        53 => {
            return Some(if (l.v29 <= 63_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(14);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v32 = ((l.v31 as i64).wrapping_sub(64_i64));
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | (((2_i64.wrapping_mul((if (l.v32 < 64_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            return Some(57);
        }
        57 => {
            let _ = ((l.v68.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v66.wrapping_add(0_i64)), l.v32);
            l.v33 = l.v29;
            l.v29 = _InterlockedCompareExchange64(&[l.ptr, l.v32, l.v29]);
            return Some(if (l.v33 == l.v29) { 58 } else { 60 });
        }
        58 => {
            return Some(62);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(43);
        }
        61 => {
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            l.v32 = 0_i64;
            let _ = ((l.v68.wrapping_add(0_i64)), 0_i64);
            return Some(62);
        }
        62 => {
            return Some(match l.v27 {
                0_i64 => 64, /* unrecovered variant at 0x5f5210 */
                1_i64 => 66, /* unrecovered variant at 0x5f5210 */
                2_i64 => 67, /* unrecovered variant at 0x5f5210 */
                3_i64 => 69, /* unrecovered variant at 0x5f5210 */
                _ => 137, /* unrecovered default arm at 0x5f5210 */
            });
        }
        63 => {
            return Some(64);
        }
        64 => {
            return None;
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = JUMPOUT(&[6248129_i64]);
            return Some(67);
        }
        67 => {
            return Some(291);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v45 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v46 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v46 as i64) == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(78);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.v46 as i64) == 2_i64) { 73 } else { 77 });
        }
        73 => {
            l.v9 = (0_i64 as u64);
            l.v47 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v47 as i64) == 1_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(80);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(92);
        }
        77 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(78);
        }
        78 => {
            l.v9 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v45 as i64)]);
            l.v47 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v47 as i64) == 1_i64) { 79 } else { 91 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part2(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 81 } else { 89 });
        }
        81 => {
            l.v48 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v48 != 0_i64) { 82 } else { 88 });
        }
        82 => {
            l.v57 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v57 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            l.v58 = (l.ptr.wrapping_add(8_i64));
            let _ = ({ let _ = l.v48; ({ let _ = l.v27; ({ let _ = l.v32; l.v30 }) }) });
            l.v48 = l.v58;
            return Some(84);
        }
        84 => {
            return Some(if ((l.v57.wrapping_add(8_i64)) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(100);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(103);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if ((l.v47 as i64) == 0_i64) { 93 } else { 102 });
        }
        93 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 94 } else { 98 });
        }
        94 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(103);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 99 } else { 101 });
        }
        99 => {
            l.v48 = (l.ptr.wrapping_add(8_i64));
            return Some(100);
        }
        100 => {
            let _ = free(&[l.v48]);
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v59 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v59 as i64) != 0_i64) { 104 } else { 108 });
        }
        104 => {
            return Some(if ((l.v59 as i64) == 2_i64) { 105 } else { 107 });
        }
        105 => {
            l.v60 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v9 = (0_i64 as u64);
            return Some(132);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(108);
        }
        108 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            l.v60 = ((l.ptr.wrapping_add(5_i64)) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v60 as i64)]);
            l.v61 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v61 as i64) == 1_i64) { 109 } else { 119 });
        }
        109 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 110 } else { 118 });
        }
        110 => {
            l.v62 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v62 != 0_i64) { 111 } else { 117 });
        }
        111 => {
            l.v63 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v63 != 0_i64) { 112 } else { 113 });
        }
        112 => {
            l.v64 = (l.ptr.wrapping_add(8_i64));
            let _ = ({ let _ = l.v62; ({ let _ = l.v27; ({ let _ = l.v32; l.v30 }) }) });
            l.v62 = l.v64;
            return Some(113);
        }
        113 => {
            return Some(if ((l.v63.wrapping_add(8_i64)) != 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(129);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(131);
        }
        119 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part3(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(132);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 123 } else { 127 });
        }
        123 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(132);
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(127);
        }
        127 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 128 } else { 130 });
        }
        128 => {
            l.v62 = (l.ptr.wrapping_add(8_i64));
            return Some(129);
        }
        129 => {
            let _ = free(&[l.v62]);
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v60 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v56 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v56 as i64) != 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(210);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(215);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(139);
        }
        139 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            return Some(42);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v36 = (l.v66.wrapping_add(2_i64));
            l.v37 = (l.v66.wrapping_add(1_i64));
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(if (l.v37 != 0_i64) { 142 } else { 143 });
        }
        142 => {
            let _ = free(&[l.v36]);
            return Some(143);
        }
        143 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = free(&[(l.ptr.wrapping_add(8_i64))]);
            return Some(145);
        }
        145 => {
            let _ = ((l.ptr.wrapping_add(2056_i64)), 1_i64);
            l.v38 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v38 as i64) == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(154);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if ((l.v38 as i64) == 2_i64) { 149 } else { 153 });
        }
        149 => {
            l.v9 = (0_i64 as u64);
            l.v39 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v39 as i64) == 1_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(156);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(168);
        }
        153 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(154);
        }
        154 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            let _ = __writefsqword(&[4294965104_i64, (l.ptr.wrapping_add(5_i64))]);
            l.v39 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v39 as i64) == 1_i64) { 155 } else { 167 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 157 } else { 165 });
        }
        157 => {
            l.v40 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v40 != 0_i64) { 158 } else { 164 });
        }
        158 => {
            l.v49 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v49 != 0_i64) { 159 } else { 160 });
        }
        159 => {
            l.v50 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v49)();
            l.v40 = l.v50;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part4(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v49.wrapping_add(8_i64)) != 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(176);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(179);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 169 } else { 178 });
        }
        169 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 170 } else { 174 });
        }
        170 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(179);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(174);
        }
        174 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 175 } else { 177 });
        }
        175 => {
            l.v40 = (l.ptr.wrapping_add(8_i64));
            return Some(176);
        }
        176 => {
            let _ = free(&[l.v40]);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v51 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v51 as i64) != 0_i64) { 180 } else { 184 });
        }
        180 => {
            return Some(if ((l.v51 as i64) == 2_i64) { 181 } else { 183 });
        }
        181 => {
            l.v9 = (0_i64 as u64);
            return Some(208);
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(184);
        }
        184 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            let _ = __writefsqword(&[4294965104_i64, (l.ptr.wrapping_add(5_i64))]);
            l.v52 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v52 as i64) == 1_i64) { 185 } else { 195 });
        }
        185 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 186 } else { 194 });
        }
        186 => {
            l.v53 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v53 != 0_i64) { 187 } else { 193 });
        }
        187 => {
            l.v54 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v54 != 0_i64) { 188 } else { 189 });
        }
        188 => {
            l.v55 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v54)();
            l.v53 = l.v55;
            return Some(189);
        }
        189 => {
            return Some(if ((l.v54.wrapping_add(8_i64)) != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(205);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(207);
        }
        195 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(208);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 199 } else { 203 });
        }
        199 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part5(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(208);
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(203);
        }
        203 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 204 } else { 206 });
        }
        204 => {
            l.v53 = (l.ptr.wrapping_add(8_i64));
            return Some(205);
        }
        205 => {
            let _ = free(&[l.v53]);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), 0_i64);
            l.v56 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v56 as i64) != 0_i64) { 209 } else { 214 });
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(if ((l.v56 as i64) == 2_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(286);
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            return Some(286);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v11 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v12 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v13 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v13 as i64) == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(226);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.v13 as i64) == 2_i64) { 221 } else { 225 });
        }
        221 => {
            l.v14 = (0_i64 as u64);
            l.v15 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v15 as i64) == 1_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(228);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(240);
        }
        225 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(226);
        }
        226 => {
            l.v14 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v11 as i64)]);
            l.v15 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v15 as i64) == 1_i64) { 227 } else { 239 });
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 229 } else { 237 });
        }
        229 => {
            l.v16 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v16 != 0_i64) { 230 } else { 236 });
        }
        230 => {
            l.v17 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v17 != 0_i64) { 231 } else { 232 });
        }
        231 => {
            l.v18 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v17)();
            l.v16 = l.v18;
            return Some(232);
        }
        232 => {
            return Some(if ((l.v17.wrapping_add(8_i64)) != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(248);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(251);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part6(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 241 } else { 250 });
        }
        241 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 242 } else { 246 });
        }
        242 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(251);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(246);
        }
        246 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 247 } else { 249 });
        }
        247 => {
            l.v16 = (l.ptr.wrapping_add(8_i64));
            return Some(248);
        }
        248 => {
            let _ = free(&[l.v16]);
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v19 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v19 as i64) != 0_i64) { 252 } else { 256 });
        }
        252 => {
            return Some(if ((l.v19 as i64) == 2_i64) { 253 } else { 255 });
        }
        253 => {
            l.v20 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(280);
        }
        254 => {
            return Some(255);
        }
        255 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(256);
        }
        256 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v14 as i64)]);
            l.v20 = ((l.ptr.wrapping_add(5_i64)) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v20 as i64)]);
            l.v21 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v21 as i64) == 1_i64) { 257 } else { 267 });
        }
        257 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 258 } else { 266 });
        }
        258 => {
            l.v22 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v22 != 0_i64) { 259 } else { 265 });
        }
        259 => {
            l.v23 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v23 != 0_i64) { 260 } else { 261 });
        }
        260 => {
            l.v24 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v23)();
            l.v22 = l.v24;
            return Some(261);
        }
        261 => {
            return Some(if ((l.v23.wrapping_add(8_i64)) != 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(277);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(279);
        }
        267 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(280);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 271 } else { 275 });
        }
        271 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(280);
        }
        273 => {
            return Some(274);
        }
        274 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(275);
        }
        275 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 276 } else { 278 });
        }
        276 => {
            l.v22 = (l.ptr.wrapping_add(8_i64));
            return Some(277);
        }
        277 => {
            let _ = free(&[l.v22]);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part7(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_661010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v20 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v25 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v25 as i64) != 0_i64) { 281 } else { 285 });
        }
        281 => {
            return Some(if ((l.v25 as i64) == 2_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(286);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(285);
        }
        285 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v14 as i64)]);
            return Some(286);
        }
        286 => {
            let _ = sub_661010(&[l.ptr]);
            return None;
        }
        287 => {
            return Some(288);
        }
        288 => {
            return None;
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if (_InterlockedDecrement64(&[(l.ptr.wrapping_add(4_i64))]) == 0_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_19bf9c0(&[(l.ptr.wrapping_add(4_i64))]);
            return Some(293);
        }
        293 => {
            l.v34 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v34 as i64) == 1_i64) { 294 } else { 304 });
        }
        294 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 295 } else { 303 });
        }
        295 => {
            l.v35 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v35 != 0_i64) { 296 } else { 302 });
        }
        296 => {
            l.v41 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v41 != 0_i64) { 297 } else { 298 });
        }
        297 => {
            l.v42 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v41)();
            l.v35 = l.v42;
            return Some(298);
        }
        298 => {
            return Some(if ((l.v41.wrapping_add(8_i64)) != 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(314);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(316);
        }
        304 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(317);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 308 } else { 312 });
        }
        308 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(317);
        }
        310 => {
            return Some(311);
        }
        311 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(312);
        }
        312 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 313 } else { 315 });
        }
        313 => {
            l.v35 = (l.ptr.wrapping_add(8_i64));
            return Some(314);
        }
        314 => {
            let _ = free(&[l.v35]);
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v43 = (l.ptr.wrapping_add(260_i64));
            return Some(if (l.v43 != 0_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = (l.ptr.wrapping_add(261_i64));
            return Some(319);
        }
        319 => {
            l.v44 = (l.ptr.wrapping_add(262_i64));
            return Some(if ((l.v44 != 0_i64) && (_InterlockedDecrement64(&[l.v44]) == 0_i64)) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x5f5210 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=320..324
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f5210_part8(l: &mut Locals5F5210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_19bff20(&[(l.ptr.wrapping_add(262_i64))]);
            return Some(321);
        }
        321 => {
            let _ = free(&[l.ptr]);
            return None;
        }
        322 => {
            return Some(323);
        }
        323 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5f5210 | size=2616B | source=crates/kr-app/src/play/boot_assets.rs:43
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5f5210(mut ptr: i64) {
    let mut l = Locals5F5210 {
        ptr,
        v10: 0_i32,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_u8,
        v14: 0_u64,
        v15: 0_i32,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u8,
        v2: 0_u64,
        v20: 0_u64,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u8,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_u8,
        v29: 0_i64,
        v3: 0_i8,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u8,
        v39: 0_i32,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u8,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_u8,
        v52: 0_i32,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u8,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v8: 0_u8,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5f5210_part0(&mut l, _pc),
            1 => sub_5f5210_part1(&mut l, _pc),
            2 => sub_5f5210_part2(&mut l, _pc),
            3 => sub_5f5210_part3(&mut l, _pc),
            4 => sub_5f5210_part4(&mut l, _pc),
            5 => sub_5f5210_part5(&mut l, _pc),
            6 => sub_5f5210_part6(&mut l, _pc),
            7 => sub_5f5210_part7(&mut l, _pc),
            8 => sub_5f5210_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=324 | chunks=9
#[allow(dead_code)]
struct Locals5F7170 {
    ptr: i64,
    v10: i32,
    v11: u64,
    v12: u64,
    v13: u8,
    v14: u64,
    v15: i32,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u8,
    v2: u64,
    v20: u64,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u8,
    v26: i128,
    v27: i64,
    v28: u8,
    v29: i64,
    v3: i8,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i32,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u8,
    v39: i32,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: u8,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: u8,
    v52: i32,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i64,
    v58: i64,
    v59: u8,
    v6: u64,
    v60: u64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v8: u8,
    v9: u64,
}

// split-helper 1/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part0(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = (l.ptr as u64);
            return Some(1);
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            return Some(if (((l.v2 as i64) & 4_i64) == 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_172620(&[0_i64, 36_i64, 0_i64]);
            return Some(5);
        }
        5 => {
            return Some(if (((l.v2 as i64) & 3_i64) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(12);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v3 = ((if (((l.v2 as i64) & 32_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v4 = ((l.v2 as i64) as u64);
            l.v2 = (_InterlockedCompareExchange64(&[l.ptr, (((l.v2 as i64) & -8_i64).wrapping_add(1_i64)), (l.v2 as i64)]) as u64);
            return Some(if ((l.v4 as i64) == (l.v2 as i64)) { 9 } else { 11 });
        }
        9 => {
            return Some(17);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(2);
        }
        12 => {
            return Some(if ((l.v2 as i64) <= 63_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = sub_172620(&[0_i64, 38_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v3 = (((if (((l.v2 as i64).wrapping_sub(64_i64)) < 64_i64) { 1_i64 } else { 0_i64 }) | 2_i64) as i8);
            l.v5 = ((l.v2 as i64) as u64);
            l.v2 = (_InterlockedCompareExchange64(&[l.ptr, ((l.v2 as i64).wrapping_sub(64_i64)), (l.v2 as i64)]) as u64);
            return Some(if ((l.v5 as i64) != (l.v2 as i64)) { 1 } else { 16 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(match (l.v3 as i64) {
                0_i64 => 19, /* unrecovered variant at 0x5f7170 */
                1_i64 => 217, /* unrecovered variant at 0x5f7170 */
                2_i64 => 288, /* unrecovered variant at 0x5f7170 */
                3_i64 => 290, /* unrecovered variant at 0x5f7170 */
                _ => 323, /* unrecovered default arm at 0x5f7170 */
            });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v65.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v65.wrapping_add(1_i64)), l.ptr);
            let _ = ((l.v67.wrapping_add(0_i64)), l.v65);
            let _ = ((l.v67.wrapping_add(1_i64)), l.v65);
            let _ = ((l.v67.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.ptr.wrapping_add(12_i64)) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_1724b0(&[0_i64, 117_i64, 0_i64]);
            return Some(21);
        }
        21 => {
            l.v6 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v7 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v8 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v8 as i64) == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(31);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v8 as i64) == 2_i64) { 25 } else { 30 });
        }
        25 => {
            l.v9 = (0_i64 as u64);
            l.v10 = ((l.ptr.wrapping_add(2056_i64)) as i32);
            return Some(if ((l.ptr.wrapping_add(2056_i64)) == 0_i64) { 26 } else { 29 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v26 = ((l.ptr.wrapping_add(4_i64)) as i128);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(3_i64)), 1103806595072_i64);
            let _ = ((l.ptr.wrapping_add(18_i64)), (l.v26 as i64));
            let _ = qmemcpy(&[(l.ptr.wrapping_add(304_i64)), l.v68, 96_i64]);
            let _ = qmemcpy(&[(l.ptr.wrapping_add(400_i64)), l.v69, 32_i64]);
            let _ = ((l.ptr.wrapping_add(437_i64)), 0_i64);
            return Some(38);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(35);
        }
        30 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            l.v9 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v6 as i64)]);
            l.v10 = ((l.ptr.wrapping_add(2056_i64)) as i32);
            return Some(if ((l.ptr.wrapping_add(2056_i64)) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(27);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v10 as i64) != 3_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_5f5f20(&[l.v66, (l.ptr.wrapping_add(80_i64)), l.v67]);
            return Some(if ((((l.v66.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 39 } else { 141 });
        }
        39 => {
            let _ = ((l.ptr.wrapping_add(2056_i64)), 3_i64);
            l.v28 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v28 as i64) != 0_i64) { 40 } else { 139 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part1(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v28 as i64) == 2_i64) { 41 } else { 138 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v29 = l.ptr;
            l.v30 = l.v68;
            return Some(43);
        }
        43 => {
            return Some(if true { 44 } else { 61 });
        }
        44 => {
            return Some(if ((l.v29 & 1_i64) == 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_172620(&[0_i64, 35_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            return Some(if ((l.v29 & 32_i64) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(61);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v31 = ((l.v29 & -34_i64) as u64);
            return Some(if ((l.v29 & 4_i64) != 0_i64) { 50 } else { 53 });
        }
        50 => {
            return Some(if (l.v29 < 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_172620(&[0_i64, 47_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            l.v32 = ((l.v31 as i64).wrapping_add(64_i64));
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(57);
        }
        53 => {
            return Some(if (l.v29 <= 63_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(14);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v32 = ((l.v31 as i64).wrapping_sub(64_i64));
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | (((2_i64.wrapping_mul((if (l.v32 < 64_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            return Some(57);
        }
        57 => {
            let _ = ((l.v68.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v66.wrapping_add(0_i64)), l.v32);
            l.v33 = l.v29;
            l.v29 = _InterlockedCompareExchange64(&[l.ptr, l.v32, l.v29]);
            return Some(if (l.v33 == l.v29) { 58 } else { 60 });
        }
        58 => {
            return Some(62);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(43);
        }
        61 => {
            l.v27 = (((((l.v27 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            l.v32 = 0_i64;
            let _ = ((l.v68.wrapping_add(0_i64)), 0_i64);
            return Some(62);
        }
        62 => {
            return Some(match l.v27 {
                0_i64 => 64, /* unrecovered variant at 0x5f7170 */
                1_i64 => 66, /* unrecovered variant at 0x5f7170 */
                2_i64 => 67, /* unrecovered variant at 0x5f7170 */
                3_i64 => 69, /* unrecovered variant at 0x5f7170 */
                _ => 137, /* unrecovered default arm at 0x5f7170 */
            });
        }
        63 => {
            return Some(64);
        }
        64 => {
            return None;
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = JUMPOUT(&[6256170_i64]);
            return Some(67);
        }
        67 => {
            return Some(291);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v45 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v46 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v46 as i64) == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(78);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.v46 as i64) == 2_i64) { 73 } else { 77 });
        }
        73 => {
            l.v9 = (0_i64 as u64);
            l.v47 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v47 as i64) == 1_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(80);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(92);
        }
        77 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(78);
        }
        78 => {
            l.v9 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v45 as i64)]);
            l.v47 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v47 as i64) == 1_i64) { 79 } else { 91 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part2(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 81 } else { 89 });
        }
        81 => {
            l.v48 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v48 != 0_i64) { 82 } else { 88 });
        }
        82 => {
            l.v57 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v57 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            l.v58 = (l.ptr.wrapping_add(8_i64));
            let _ = ({ let _ = l.v48; ({ let _ = l.v27; ({ let _ = l.v32; l.v30 }) }) });
            l.v48 = l.v58;
            return Some(84);
        }
        84 => {
            return Some(if ((l.v57.wrapping_add(8_i64)) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(100);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(103);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if ((l.v47 as i64) == 0_i64) { 93 } else { 102 });
        }
        93 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 94 } else { 98 });
        }
        94 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(103);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 99 } else { 101 });
        }
        99 => {
            l.v48 = (l.ptr.wrapping_add(8_i64));
            return Some(100);
        }
        100 => {
            let _ = free(&[l.v48]);
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v59 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v59 as i64) != 0_i64) { 104 } else { 108 });
        }
        104 => {
            return Some(if ((l.v59 as i64) == 2_i64) { 105 } else { 107 });
        }
        105 => {
            l.v60 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v9 = (0_i64 as u64);
            return Some(132);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(108);
        }
        108 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            l.v60 = ((l.ptr.wrapping_add(5_i64)) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v60 as i64)]);
            l.v61 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v61 as i64) == 1_i64) { 109 } else { 119 });
        }
        109 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 110 } else { 118 });
        }
        110 => {
            l.v62 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v62 != 0_i64) { 111 } else { 117 });
        }
        111 => {
            l.v63 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v63 != 0_i64) { 112 } else { 113 });
        }
        112 => {
            l.v64 = (l.ptr.wrapping_add(8_i64));
            let _ = ({ let _ = l.v62; ({ let _ = l.v27; ({ let _ = l.v32; l.v30 }) }) });
            l.v62 = l.v64;
            return Some(113);
        }
        113 => {
            return Some(if ((l.v63.wrapping_add(8_i64)) != 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(129);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(131);
        }
        119 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part3(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(132);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 123 } else { 127 });
        }
        123 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(132);
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(127);
        }
        127 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 128 } else { 130 });
        }
        128 => {
            l.v62 = (l.ptr.wrapping_add(8_i64));
            return Some(129);
        }
        129 => {
            let _ = free(&[l.v62]);
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v60 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v56 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v56 as i64) != 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(210);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(215);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(139);
        }
        139 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            return Some(42);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v36 = (l.v66.wrapping_add(2_i64));
            l.v37 = (l.v66.wrapping_add(1_i64));
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(if (l.v37 != 0_i64) { 142 } else { 143 });
        }
        142 => {
            let _ = free(&[l.v36]);
            return Some(143);
        }
        143 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = free(&[(l.ptr.wrapping_add(8_i64))]);
            return Some(145);
        }
        145 => {
            let _ = ((l.ptr.wrapping_add(2056_i64)), 1_i64);
            l.v38 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v38 as i64) == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(154);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if ((l.v38 as i64) == 2_i64) { 149 } else { 153 });
        }
        149 => {
            l.v9 = (0_i64 as u64);
            l.v39 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v39 as i64) == 1_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(156);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(168);
        }
        153 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(154);
        }
        154 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            let _ = __writefsqword(&[4294965104_i64, (l.ptr.wrapping_add(5_i64))]);
            l.v39 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v39 as i64) == 1_i64) { 155 } else { 167 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 157 } else { 165 });
        }
        157 => {
            l.v40 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v40 != 0_i64) { 158 } else { 164 });
        }
        158 => {
            l.v49 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v49 != 0_i64) { 159 } else { 160 });
        }
        159 => {
            l.v50 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v49)();
            l.v40 = l.v50;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part4(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v49.wrapping_add(8_i64)) != 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(176);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(179);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 169 } else { 178 });
        }
        169 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 170 } else { 174 });
        }
        170 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(179);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(174);
        }
        174 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 175 } else { 177 });
        }
        175 => {
            l.v40 = (l.ptr.wrapping_add(8_i64));
            return Some(176);
        }
        176 => {
            let _ = free(&[l.v40]);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v51 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v51 as i64) != 0_i64) { 180 } else { 184 });
        }
        180 => {
            return Some(if ((l.v51 as i64) == 2_i64) { 181 } else { 183 });
        }
        181 => {
            l.v9 = (0_i64 as u64);
            return Some(208);
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(184);
        }
        184 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            let _ = __writefsqword(&[4294965104_i64, (l.ptr.wrapping_add(5_i64))]);
            l.v52 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v52 as i64) == 1_i64) { 185 } else { 195 });
        }
        185 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 186 } else { 194 });
        }
        186 => {
            l.v53 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v53 != 0_i64) { 187 } else { 193 });
        }
        187 => {
            l.v54 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v54 != 0_i64) { 188 } else { 189 });
        }
        188 => {
            l.v55 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v54)();
            l.v53 = l.v55;
            return Some(189);
        }
        189 => {
            return Some(if ((l.v54.wrapping_add(8_i64)) != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(205);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(207);
        }
        195 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(208);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 199 } else { 203 });
        }
        199 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part5(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(208);
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(203);
        }
        203 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 204 } else { 206 });
        }
        204 => {
            l.v53 = (l.ptr.wrapping_add(8_i64));
            return Some(205);
        }
        205 => {
            let _ = free(&[l.v53]);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), 0_i64);
            l.v56 = (__readfsbyte(&[4294965128_i64]) as i32);
            return Some(if ((l.v56 as i64) != 0_i64) { 209 } else { 214 });
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(if ((l.v56 as i64) == 2_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(286);
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = sub_182f040(&[(l.v7 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v9 as i64)]);
            return Some(286);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v11 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v12 = ((__readfsqword(&[0_i64]).wrapping_sub(2240_i64)) as u64);
            l.v13 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v13 as i64) == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(226);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.v13 as i64) == 2_i64) { 221 } else { 225 });
        }
        221 => {
            l.v14 = (0_i64 as u64);
            l.v15 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v15 as i64) == 1_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(228);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(240);
        }
        225 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(226);
        }
        226 => {
            l.v14 = (__readfsqword(&[4294965104_i64]) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v11 as i64)]);
            l.v15 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v15 as i64) == 1_i64) { 227 } else { 239 });
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 229 } else { 237 });
        }
        229 => {
            l.v16 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v16 != 0_i64) { 230 } else { 236 });
        }
        230 => {
            l.v17 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v17 != 0_i64) { 231 } else { 232 });
        }
        231 => {
            l.v18 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v17)();
            l.v16 = l.v18;
            return Some(232);
        }
        232 => {
            return Some(if ((l.v17.wrapping_add(8_i64)) != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(248);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(251);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part6(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 241 } else { 250 });
        }
        241 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 242 } else { 246 });
        }
        242 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(251);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(246);
        }
        246 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 247 } else { 249 });
        }
        247 => {
            l.v16 = (l.ptr.wrapping_add(8_i64));
            return Some(248);
        }
        248 => {
            let _ = free(&[l.v16]);
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 2_i64);
            l.v19 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v19 as i64) != 0_i64) { 252 } else { 256 });
        }
        252 => {
            return Some(if ((l.v19 as i64) == 2_i64) { 253 } else { 255 });
        }
        253 => {
            l.v20 = ((l.ptr.wrapping_add(5_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(280);
        }
        254 => {
            return Some(255);
        }
        255 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(256);
        }
        256 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v14 as i64)]);
            l.v20 = ((l.ptr.wrapping_add(5_i64)) as u64);
            let _ = __writefsqword(&[4294965104_i64, (l.v20 as i64)]);
            l.v21 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v21 as i64) == 1_i64) { 257 } else { 267 });
        }
        257 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 258 } else { 266 });
        }
        258 => {
            l.v22 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v22 != 0_i64) { 259 } else { 265 });
        }
        259 => {
            l.v23 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v23 != 0_i64) { 260 } else { 261 });
        }
        260 => {
            l.v24 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v23)();
            l.v22 = l.v24;
            return Some(261);
        }
        261 => {
            return Some(if ((l.v23.wrapping_add(8_i64)) != 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(277);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(279);
        }
        267 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(280);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 271 } else { 275 });
        }
        271 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(280);
        }
        273 => {
            return Some(274);
        }
        274 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(275);
        }
        275 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 276 } else { 278 });
        }
        276 => {
            l.v22 = (l.ptr.wrapping_add(8_i64));
            return Some(277);
        }
        277 => {
            let _ = free(&[l.v22]);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part7(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f5c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_662460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((l.ptr.wrapping_add(12_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v20 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v25 = (__readfsbyte(&[4294965128_i64]) as u8);
            return Some(if ((l.v25 as i64) != 0_i64) { 281 } else { 285 });
        }
        281 => {
            return Some(if ((l.v25 as i64) == 2_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(286);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = sub_182f040(&[(l.v12 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294965128_i64, 0_i64]);
            return Some(285);
        }
        285 => {
            let _ = __writefsqword(&[4294965104_i64, (l.v14 as i64)]);
            return Some(286);
        }
        286 => {
            let _ = sub_662460(&[l.ptr]);
            return None;
        }
        287 => {
            return Some(288);
        }
        288 => {
            return None;
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if (_InterlockedDecrement64(&[(l.ptr.wrapping_add(4_i64))]) == 0_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_19bfb10(&[(l.ptr.wrapping_add(4_i64))]);
            return Some(293);
        }
        293 => {
            l.v34 = ((l.ptr.wrapping_add(12_i64)) as i32);
            return Some(if ((l.v34 as i64) == 1_i64) { 294 } else { 304 });
        }
        294 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 295 } else { 303 });
        }
        295 => {
            l.v35 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.v35 != 0_i64) { 296 } else { 302 });
        }
        296 => {
            l.v41 = (l.ptr.wrapping_add(9_i64));
            return Some(if (l.v41 != 0_i64) { 297 } else { 298 });
        }
        297 => {
            l.v42 = (l.ptr.wrapping_add(8_i64));
            // (*(void (**)(void))v41)();
            l.v35 = l.v42;
            return Some(298);
        }
        298 => {
            return Some(if ((l.v41.wrapping_add(8_i64)) != 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(314);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(316);
        }
        304 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(317);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 0_i64) { 308 } else { 312 });
        }
        308 => {
            return Some(if ((l.ptr.wrapping_add(2056_i64)) != 3_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(317);
        }
        310 => {
            return Some(311);
        }
        311 => {
            let _ = sub_5f5c50(&[(l.ptr.wrapping_add(80_i64))]);
            return Some(312);
        }
        312 => {
            return Some(if ((l.ptr.wrapping_add(7_i64)) != 0_i64) { 313 } else { 315 });
        }
        313 => {
            l.v35 = (l.ptr.wrapping_add(8_i64));
            return Some(314);
        }
        314 => {
            let _ = free(&[l.v35]);
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v43 = (l.ptr.wrapping_add(260_i64));
            return Some(if (l.v43 != 0_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = (l.ptr.wrapping_add(261_i64));
            return Some(319);
        }
        319 => {
            l.v44 = (l.ptr.wrapping_add(262_i64));
            return Some(if ((l.v44 != 0_i64) && (_InterlockedDecrement64(&[l.v44]) == 0_i64)) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x5f7170 | source=crates/kr-app/src/play/boot_assets.rs:43 | blocks=320..324
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5f7170_part8(l: &mut Locals5F7170, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_19bff20(&[(l.ptr.wrapping_add(262_i64))]);
            return Some(321);
        }
        321 => {
            let _ = free(&[l.ptr]);
            return None;
        }
        322 => {
            return Some(323);
        }
        323 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5f7170 | size=2625B | source=crates/kr-app/src/play/boot_assets.rs:43
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5f7170(mut ptr: i64) {
    let mut l = Locals5F7170 {
        ptr,
        v10: 0_i32,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_u8,
        v14: 0_u64,
        v15: 0_i32,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u8,
        v2: 0_u64,
        v20: 0_u64,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u8,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_u8,
        v29: 0_i64,
        v3: 0_i8,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u8,
        v39: 0_i32,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u8,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_u8,
        v52: 0_i32,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u8,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v8: 0_u8,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5f7170_part0(&mut l, _pc),
            1 => sub_5f7170_part1(&mut l, _pc),
            2 => sub_5f7170_part2(&mut l, _pc),
            3 => sub_5f7170_part3(&mut l, _pc),
            4 => sub_5f7170_part4(&mut l, _pc),
            5 => sub_5f7170_part5(&mut l, _pc),
            6 => sub_5f7170_part6(&mut l, _pc),
            7 => sub_5f7170_part7(&mut l, _pc),
            8 => sub_5f7170_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=339 | chunks=9
#[allow(dead_code)]
struct Locals796500 {
    a1: i64,
    i: i64,
    memptr: i64,
    ptr: i64,
    ptra: i64,
    s2: i64,
    s2a: i64,
    s2b: i64,
    si128: i128,
    src: i64,
    v1: i64,
    v10: i64,
    v101: f64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v114: i8,
    v115: i64,
    v117: i64,
    v118: i128,
    v119: i64,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: u64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i128,
    v127: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: i64,
    v2: u32,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i8,
    v30: i64,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i32,
    v48: i32,
    v49: bool,
    v5: i64,
    v50: i32,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i32,
    v58: i64,
    v59: u64,
    v6: i64,
    v60: u64,
    v61: i64,
    v62: u64,
    v63: u64,
    v64: i64,
    v65: u64,
    v66: u64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: bool,
    v77: u64,
    v78: i32,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: u64,
    v87: i64,
    v88: u64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: f64,
    v96: u64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part0(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f6fb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v1 = l.a1;
            return Some(if ((l.a1.wrapping_add(128_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(128_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            let _ = ((l.a1.wrapping_add(8_i64)), 6000_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            l.v2 = (sub_5f6fb0(&[(l.a1.wrapping_add(8_i64))]) as u32);
            l.v3 = (3_i64 as i8);
            return Some(if ((l.v2 as i64) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(337);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(if ((l.v1.wrapping_add(120_i64)) == 3_i64) { 9 } else { 21 });
        }
        9 => {
            let _ = sub_19d3120(&[(l.v1.wrapping_add(16_i64))]);
            return Some(if ((l.v1.wrapping_add(16_i64)) != 0_i64) { 10 } else { 13 });
        }
        10 => {
            return Some(if (_InterlockedDecrement64(&[(l.v1.wrapping_add(24_i64))]) == 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_19bfb10(&[(l.v1.wrapping_add(24_i64))]);
            return Some(12);
        }
        12 => {
            return Some(16);
        }
        13 => {
            return Some(if (_InterlockedDecrement64(&[(l.v1.wrapping_add(24_i64))]) == 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_19bf9c0(&[(l.v1.wrapping_add(24_i64))]);
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.v1.wrapping_add(32_i64)) != 0_i64) { 17 } else { 20 });
        }
        17 => {
            l.v4 = (l.v1.wrapping_add(72_i64));
            return Some(if (l.v4 != 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = (l.v1.wrapping_add(80_i64));
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(if (0_i64 != 0_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = ((l.v120 as i64), 0_i64);
            let _ = (l.memptr, (l.v120 as i64));
            let _ = sub_225270(&[0_i64, 1_i64, l.memptr, 0_i64, 0_i64]);
            return Some(23);
        }
        23 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_209230(&[0_i64]);
            return Some(25);
        }
        25 => {
            l.v5 = 0_i64;
            let _ = (0_i64, -1_i64);
            l.v6 = 0_i64;
            l.v122 = (l.v5 as u64);
            l.v7 = 0_i64;
            return Some(if (l.v5 != -1_i64) { 26 } else { 27 });
        }
        26 => {
            l.v7 = 0_i64;
            l.v6 = 0_i64;
            return Some(27);
        }
        27 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(29);
        }
        29 => {
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v125 = 0_i64;
            l.v8 = (l.v7.wrapping_add((32_i64.wrapping_mul(l.v6))));
            l.v115 = l.v1;
            return Some(if (l.v6 == 0_i64) { 30 } else { 35 });
        }
        30 => {
            l.v10 = l.v7;
            l.v59 = ((l.v8.wrapping_sub(l.v7)) as u64);
            l.v106 = 0_i64;
            return Some(if ((l.v59 as i64) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(200);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(43);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v9 = 0_i64;
            l.v106 = 0_i64;
            l.v10 = l.v7;
            l.ptr = l.v7;
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 180 });
        }
        38 => {
            l.v11 = l.v10;
            l.v10 = (l.v10 as i64).wrapping_add(32_i64);
            l.v12 = (l.v11.wrapping_add(1_i64));
            return Some(if (l.v12 == -1_i64) { 39 } else { 49 });
        }
        39 => {
            l.v59 = ((l.v8.wrapping_sub(l.v10)) as u64);
            return Some(if ((l.v59 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part1(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_603420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(200);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v60 = (((l.v59 as i64).wrapping_shr((5_i64 as u32))) as u64);
            l.v61 = (l.v10.wrapping_add(16_i64));
            return Some(44);
        }
        44 => {
            return Some(if ((l.v61.wrapping_sub(1_i64)) != 0_i64) { 45 } else { 46 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v61 = (l.v61 as i64).wrapping_add(4_i64);
            l.v60 = (l.v60 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v60 as i64) != 0_i64) { 44 } else { 47 });
        }
        47 => {
            return Some(200);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v104 = l.v9;
            l.v13 = (l.v11.wrapping_add(2_i64));
            return Some(if (l.v11 > l.v1) { 50 } else { 52 });
        }
        50 => {
            return Some(196);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v14 = ((l.v11.wrapping_add(3_i64)) as u64);
            return Some(if ((sub_603420(&[0_i64, 7_i64, (l.v11.wrapping_add(2_i64))]) == 0_i64) && (sub_603420(&[0_i64, 7_i64, l.v13]) == 0_i64)) { 53 } else { 55 });
        }
        53 => {
            return Some(196);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v108 = (l.v13.wrapping_add(8_i64));
            l.v16 = (0_i64 as u64);
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if true { 58 } else { 106 });
        }
        58 => {
            l.v17 = (((l.v14 as i64).wrapping_sub((l.v16 as i64))) as u64);
            l.v18 = (l.v13.wrapping_add((l.v16 as i64)));
            return Some(if (((l.v14 as i64).wrapping_sub((l.v16 as i64))) <= 15_i64) { 59 } else { 70 });
        }
        59 => {
            return Some(if ((l.v14 as i64) == (l.v16 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(196);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.i = 0_i64;
            return Some(63);
        }
        63 => {
            return Some(if ((l.v18.wrapping_add(l.i)) != 63_i64) { 64 } else { 68 });
        }
        64 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(196);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(63);
        }
        68 => {
            return Some(99);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v15 = ((((l.v18.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v18)) as u64);
            return Some(if ((l.v15 as i64) != 0_i64) { 71 } else { 82 });
        }
        71 => {
            l.i = 0_i64;
            return Some(72);
        }
        72 => {
            return Some(if (l.i != (l.v15 as i64)) { 73 } else { 78 });
        }
        73 => {
            return Some(if ((l.v18.wrapping_add(l.i)) == 63_i64) { 75 } else { 77 });
        }
        74 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(72);
        }
        75 => {
            return Some(99);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(72);
        }
        78 => {
            l.s2 = (l.v14 as i64);
            l.v20 = l.v13;
            l.v21 = (((l.v17 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v15 as i64) > ((l.v17 as i64).wrapping_sub(16_i64))) { 79 } else { 81 });
        }
        79 => {
            return Some(89);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part2(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7973d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(83);
        }
        82 => {
            l.s2 = (l.v14 as i64);
            l.v20 = l.v13;
            l.v21 = (((l.v17 as i64).wrapping_sub(16_i64)) as u64);
            l.v15 = (0_i64 as u64);
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if (((((l.v108.wrapping_add(((l.v16 as i64).wrapping_add((l.v15 as i64))))) ^ 4557430888798830399_i64) | (72340172838076672_i64.wrapping_sub(((l.v108.wrapping_add(((l.v16 as i64).wrapping_add((l.v15 as i64))))) ^ 4557430888798830399_i64)))) & (((l.v108.wrapping_add((((l.v16 as i64).wrapping_sub(8_i64)).wrapping_add((l.v15 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v108.wrapping_add((((l.v16 as i64).wrapping_sub(8_i64)).wrapping_add((l.v15 as i64))))) ^ 4557430888798830399_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(88);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v15 = ((l.v15 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v15 as i64) <= (l.v21 as i64)) { 84 } else { 88 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v13 = l.v20;
            l.v14 = (l.s2 as u64);
            return Some(if ((l.v17 as i64) == (l.v15 as i64)) { 90 } else { 92 });
        }
        90 => {
            return Some(196);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v22 = (l.v18.wrapping_add((l.v15 as i64)));
            l.v23 = 0_i64;
            return Some(93);
        }
        93 => {
            return Some(if ((l.v22.wrapping_add(l.v23)) != 63_i64) { 94 } else { 98 });
        }
        94 => {
            return Some(if ((l.s2.wrapping_add((((l.v15 as i64).wrapping_neg()).wrapping_sub((l.v16 as i64))))) == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(196);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(93);
        }
        98 => {
            l.i = ((l.v15 as i64).wrapping_add(l.v23));
            return Some(99);
        }
        99 => {
            l.v24 = (((l.v16 as i64).wrapping_add((l.i.wrapping_add(1_i64)))) as u64);
            l.v25 = (((l.v16 as i64).wrapping_add(l.i)) as u64);
            return Some(if ((l.v25 as i64) < (l.v14 as i64)) { 100 } else { 102 });
        }
        100 => {
            return Some(106);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v16 = ((l.v24 as i64) as u64);
            return Some(if ((l.v24 as i64) > (l.v14 as i64)) { 103 } else { 105 });
        }
        103 => {
            return Some(196);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(57);
        }
        106 => {
            l.v26 = (l.v13.wrapping_add((l.v25 as i64)));
            return Some(if ((l.v24 as i64) > (l.v14 as i64)) { 107 } else { 109 });
        }
        107 => {
            return Some(110);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v16 = ((l.v24 as i64) as u64);
            return Some(if (l.v26 != 63_i64) { 56 } else { 110 });
        }
        110 => {
            return Some(if (l.v26 != 63_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(196);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if (((l.v25 as i64) & -9223372036854775808_i64) != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_16c9a0(&[(l.v15 as i64), l.v26, (l.v24 as i64)]);
            return Some(115);
        }
        115 => {
            return Some(if ((l.v25 as i64) == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(196);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v27 = sub_308640(&[(l.v25 as i64), 1_i64]);
            return Some(if (l.v27 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            l.v101 = (sub_16c973(&[1_i64, (l.v25 as i64)]) as f64);
            l._ret = sub_7973d0(&[(l.v101 as i64)]);
            return None;
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part3(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v28 = l.v27;
            return Some(if ((l.v25 as i64) < 8_i64) { 122 } else { 124 });
        }
        122 => {
            l.v29 = 0_i64;
            return Some(191);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if ((l.v25 as i64) < 32_i64) { 125 } else { 127 });
        }
        125 => {
            l.v29 = 0_i64;
            return Some(182);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v29 = ((l.v25 as i64) & 9223372036854775776_i64);
            l.v30 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v32 = (_mm_load_si128(&[0_i64]) as i128);
            l.v33 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(128);
        }
        128 => {
            l.v34 = (_mm_loadu_si128(&[(l.v13.wrapping_add(l.v30))]) as i128);
            l.v35 = (_mm_loadu_si128(&[(l.v13.wrapping_add((l.v30.wrapping_add(16_i64))))]) as i128);
            l.v36 = (_mm_add_epi8(&[(l.v34 as i64), (l.si128 as i64)]) as i128);
            l.v37 = (_mm_add_epi8(&[(l.v35 as i64), (l.si128 as i64)]) as i128);
            let _ = ((l.v28.wrapping_add(l.v30)), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v36 as i64), (l.v32 as i64)]), (l.v36 as i64)]), (l.v33 as i64)]), (l.v34 as i64)]));
            let _ = ((l.v28.wrapping_add((l.v30.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v37 as i64), (l.v32 as i64)]), (l.v37 as i64)]), (l.v33 as i64)]), (l.v35 as i64)]));
            l.v30 = (l.v30 as i64).wrapping_add(32_i64);
            return Some(if (l.v29 != l.v30) { 128 } else { 129 });
        }
        129 => {
            return Some(if ((l.v25 as i64) != l.v29) { 130 } else { 132 });
        }
        130 => {
            return Some(180);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if ((l.v28.wrapping_add(((l.v25 as i64).wrapping_sub(4_i64)))) == 1784835886_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(152);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v44 = (l.v28.wrapping_add(((l.v25 as i64).wrapping_sub(4_i64))));
            return Some(if (l.v44 == 1735290926_i64) { 137 } else { 139 });
        }
        137 => {
            return Some(152);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if (l.v44 == 1735420462_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(152);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if ((l.v25 as i64) != 4_i64) { 143 } else { 150 });
        }
        143 => {
            l.v45 = (l.v28.wrapping_add(((l.v25 as i64).wrapping_sub(5_i64))));
            l.v46 = l.v28;
            l.s2a = l.v45;
            l.v109 = l.v44;
            l.v47 = (bcmp(&[0_i64, l.v45, 5_i64]) as i32);
            l.v28 = l.v46;
            return Some(if ((l.v47 as i64) == 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(152);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v48 = (bcmp(&[0_i64, l.s2a, 5_i64]) as i32);
            l.v28 = l.v46;
            l.v49 = ((if ((l.v48 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v44 = l.v109;
            return Some(if ((l.v49 as i64) != 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(152);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (l.v44 == 1651271470_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = free(&[l.v28]);
            return Some(157);
        }
        153 => {
            l.v50 = (l.v44 as i32);
            let _ = free(&[l.v28]);
            return Some(if ((l.v50 as i64) != 2019714606_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(196);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v54 = l.v106;
            l.v55 = (32_i64.wrapping_mul(l.v106));
            l.v9 = l.v104;
            return Some(if (l.v106 != 0_i64) { 158 } else { 172 });
        }
        158 => {
            l.v56 = 0_i64;
            return Some(159);
        }
        159 => {
            return Some(if true { 160 } else { 169 });
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part4(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v9.wrapping_add((l.v56.wrapping_add(16_i64)))) == (l.v14 as i64)) { 161 } else { 165 });
        }
        161 => {
            l.v57 = (bcmp(&[(l.v9.wrapping_add((l.v56.wrapping_add(8_i64)))), l.v13, (l.v14 as i64)]) as i32);
            l.v55 = (32_i64.wrapping_mul(l.v106));
            l.v9 = l.v104;
            l.v49 = ((if ((l.v57 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v54 = l.v106;
            return Some(if ((l.v49 as i64) != 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(169);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v56 = (l.v56 as i64).wrapping_add(32_i64);
            return Some(if (l.v55 == l.v56) { 166 } else { 168 });
        }
        166 => {
            return Some(173);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(159);
        }
        169 => {
            let _ = (0_i64.wrapping_add((l.v56.wrapping_add(24_i64))));
            return Some(if (l.v12 != 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = free(&[l.v13]);
            l.v9 = l.v104;
            return Some(171);
        }
        171 => {
            return Some(176);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if (l.v54 == l.v123) { 174 } else { 175 });
        }
        174 => {
            l.v58 = l.v55;
            let _ = sub_18d1d0(&[l.v123, l.v51, l.v9, l.v55, l.v52, l.v53]);
            l.v55 = l.v58;
            l.v54 = l.v106;
            l.v9 = l.v124;
            return Some(175);
        }
        175 => {
            let _ = ((l.v9.wrapping_add(l.v55)), l.v12);
            let _ = ((l.v9.wrapping_add((l.v55.wrapping_add(8_i64)))), l.v13);
            let _ = ((l.v9.wrapping_add((l.v55.wrapping_add(16_i64)))), (l.v14 as i64));
            let _ = ((l.v9.wrapping_add((l.v55.wrapping_add(24_i64)))), 1_i64);
            l.v106 = (l.v54.wrapping_add(1_i64));
            l.v125 = (l.v54.wrapping_add(1_i64));
            return Some(176);
        }
        176 => {
            l.v1 = l.v115;
            l.v7 = l.ptr;
            return Some(if (l.v10 == l.v8) { 177 } else { 179 });
        }
        177 => {
            return Some(200);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(37);
        }
        180 => {
            return Some(if (((l.v25 as i64) & 24_i64) != 0_i64) { 181 } else { 189 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v38 = l.v29;
            l.v29 = ((l.v25 as i64) & 9223372036854775800_i64);
            l.v39 = (_mm_load_si128(&[0_i64]) as i128);
            l.v40 = (_mm_load_si128(&[0_i64]) as i128);
            l.v41 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(183);
        }
        183 => {
            l.v42 = (_mm_loadl_epi64(&[(l.v13.wrapping_add(l.v38))]) as i128);
            l.v43 = (_mm_add_epi8(&[(l.v42 as i64), (l.v39 as i64)]) as i128);
            let _ = ((l.v28.wrapping_add(l.v38)), (_mm_or_si128(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_max_epu8(&[(l.v43 as i64), (l.v40 as i64)]), (l.v43 as i64)]), (l.v41 as i64)]), (l.v42 as i64)]).wrapping_add(0_i64)));
            l.v38 = (l.v38 as i64).wrapping_add(8_i64);
            return Some(if (l.v29 != l.v38) { 183 } else { 184 });
        }
        184 => {
            return Some(if ((l.v25 as i64) != l.v29) { 185 } else { 187 });
        }
        185 => {
            return Some(191);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(133);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = ((l.v28.wrapping_add(l.v29)), ((l.v13.wrapping_add(l.v29)) | (32_i64.wrapping_mul((if (((l.v13.wrapping_add(l.v29)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))));
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v25 as i64) != l.v29) { 190 } else { 192 });
        }
        192 => {
            return Some(if ((l.v25 as i64) > 3_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(133);
        }
        194 => {
            return Some(195);
        }
        195 => {
            let _ = free(&[l.v28]);
            return Some(196);
        }
        196 => {
            return Some(if (l.v12 != 0_i64) { 197 } else { 198 });
        }
        197 => {
            let _ = free(&[l.v13]);
            return Some(198);
        }
        198 => {
            l.v1 = l.v115;
            l.v7 = l.ptr;
            l.v9 = l.v104;
            return Some(if (l.v10 != l.v8) { 36 } else { 199 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part5(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (((l.v122 as i64).wrapping_sub(1_i64)) <= -3_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = free(&[l.v7]);
            return Some(202);
        }
        202 => {
            l.v2 = (0_i64 as u32);
            return Some(if (l.v106 != 0_i64) { 203 } else { 333 });
        }
        203 => {
            return Some(if (0_i64 != 0_i64) { 204 } else { 208 });
        }
        204 => {
            let _ = ((l.v120 as i64), 0_i64);
            let _ = (l.memptr, (l.v120 as i64));
            let _ = sub_225270(&[0_i64, 1_i64, l.memptr, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(212);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(213);
        }
        208 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(214);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = sub_209230(&[0_i64]);
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v62 = (0_i64 as u64);
            l.v63 = ((24_i64.wrapping_mul(0_i64)) as u64);
            l.s2b = 0_i64;
            l.ptra = (24_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 != 0_i64) { 215 } else { 236 });
        }
        215 => {
            l.v64 = 0_i64;
            l.v105 = malloc(&[(l.v63 as i64)]);
            return Some(if (l.v105 != 0_i64) { 216 } else { 233 });
        }
        216 => {
            l.v65 = (0_i64 as u64);
            l.v66 = ((l.v62 as i64) as u64);
            l.v63 = (l.ptra as u64);
            return Some(217);
        }
        217 => {
            return Some(if true { 218 } else { 232 });
        }
        218 => {
            return Some(if ((l.v63 as i64) == (l.v65 as i64)) { 219 } else { 221 });
        }
        219 => {
            return Some(237);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v68 = ((l.v64.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v68 as i64) != 0_i64) { 222 } else { 227 });
        }
        222 => {
            l.v62 = ((l.v64.wrapping_add(8_i64)) as u64);
            l.v69 = malloc(&[(l.v64.wrapping_add(16_i64))]);
            return Some(if (l.v69 == 0_i64) { 223 } else { 226 });
        }
        223 => {
            let _ = sub_16c973(&[1_i64, (l.v68 as i64)]);
            return Some(224);
        }
        224 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(315);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v67 = l.v69;
            let _ = memcpy(&[l.v69, (l.v62 as i64), (l.v68 as i64)]);
            l.v62 = (l.s2b as u64);
            l.v63 = (l.ptra as u64);
            return Some(228);
        }
        227 => {
            l.v67 = 1_i64;
            return Some(228);
        }
        228 => {
            l.v66 = (l.v66 as i64).wrapping_sub(1_i64) as u64;
            l.v64 = (l.v64 as i64).wrapping_add(24_i64);
            let _ = ((l.v105.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v65 as i64).wrapping_div(_d) } }))), (l.v68 as i64));
            let _ = ((l.v105.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v65 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))), l.v67);
            let _ = ((l.v105.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v65 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))), (l.v68 as i64));
            l.v65 = ((l.v65 as i64).wrapping_add(24_i64) as u64);
            return Some(if ((l.v66 as i64) == 0_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(237);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(217);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = sub_16c973(&[8_i64, l.ptra]);
            return Some(235);
        }
        235 => {
            let _ = sub_16c986(&[8_i64, (l.v62 as i64)]);
            return Some(236);
        }
        236 => {
            l.v105 = 0_i64;
            return Some(237);
        }
        237 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_208fc0(&[0_i64]);
            l.v63 = (l.ptra as u64);
            return Some(239);
        }
        239 => {
            l.v70 = l.v124;
            l.v71 = (l.v124.wrapping_add((32_i64.wrapping_mul(l.v125))));
            l.v122 = ((32_i64.wrapping_mul(l.v123)) as u64);
            l.v72 = l.v124;
            l.v73 = l.v124;
            l.src = l.v124;
            return Some(if (l.v125 != 0_i64) { 240 } else { 324 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part6(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let realloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v62 as i64) != 0_i64) { 241 } else { 318 });
        }
        241 => {
            l.v107 = 60_i64;
            l.v72 = l.v124;
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if true { 244 } else { 264 });
        }
        244 => {
            l.v110 = l.v72;
            l.v74 = (l.v72.wrapping_add(1_i64));
            l.v75 = ((l.v72.wrapping_add(2_i64)) as u64);
            l.v76 = ((if ((l.v72.wrapping_add(6_i64)) <= 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v72 = (l.v72 as i64).wrapping_add(32_i64);
            return Some(if (!((l.v76 as i64) != 0_i64)) { 245 } else { 247 });
        }
        245 => {
            return Some(264);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v77 = (0_i64 as u64);
            return Some(248);
        }
        248 => {
            return Some(if true { 249 } else { 258 });
        }
        249 => {
            return Some(if ((l.v105.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v77 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))) == (l.v75 as i64)) { 250 } else { 254 });
        }
        250 => {
            l.v78 = (bcmp(&[(l.v105.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v77 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))), l.v74, (l.v75 as i64)]) as i32);
            l.v63 = (l.ptra as u64);
            return Some(if ((l.v78 as i64) == 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(258);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v77 = ((l.v77 as i64).wrapping_add(24_i64) as u64);
            return Some(if ((l.v63 as i64) == (l.v77 as i64)) { 255 } else { 257 });
        }
        255 => {
            return Some(265);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(248);
        }
        258 => {
            return Some(if (l.v110 != 0_i64) { 259 } else { 260 });
        }
        259 => {
            let _ = free(&[l.v74]);
            l.v63 = (l.ptra as u64);
            return Some(260);
        }
        260 => {
            l.v73 = l.v70;
            return Some(if (l.v72 == l.v71) { 261 } else { 263 });
        }
        261 => {
            return Some(270);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(243);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v73 = (l.v70.wrapping_add(24_i64));
            let _ = (l.v70, l.v110);
            let _ = ((l.v70.wrapping_add(1_i64)), l.v74);
            let _ = ((l.v70.wrapping_add(2_i64)), (l.v75 as i64));
            return Some(if (((l.v107.wrapping_neg()).wrapping_neg()) == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(325);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v70 = (l.v70 as i64).wrapping_add(24_i64);
            return Some(if (l.v72 != l.v71) { 242 } else { 269 });
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.ptra = l.v73;
            l.v88 = ((l.v122 as i64) as u64);
            l.v89 = ((({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v122 as i64).wrapping_div(_d) } }) & 9223372036854775800_i64) as u64);
            l.v62 = ((3_i64.wrapping_mul((l.v89 as i64))) as u64);
            l.v90 = l.src;
            l.v91 = l.src;
            return Some(if ((l.v122 as i64) != (3_i64.wrapping_mul((l.v89 as i64)))) { 271 } else { 284 });
        }
        271 => {
            return Some(if ((l.v122 as i64) == ((l.v122 as i64).wrapping_sub((3_i64.wrapping_mul((l.v89 as i64)))))) { 272 } else { 279 });
        }
        272 => {
            let _ = (l.memptr, 0_i64);
            return Some(if (posix_memalign(&[l.memptr, 8_i64, (3_i64.wrapping_mul((l.v89 as i64)))]) != 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(235);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v91 = l.memptr;
            return Some(if (l.memptr == 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(235);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = memcpy(&[l.memptr, l.v90, (l.v62 as i64)]);
            let _ = free(&[l.v90]);
            return Some(283);
        }
        279 => {
            l.v91 = realloc(&[l.src, (3_i64.wrapping_mul((l.v89 as i64)))]);
            return Some(if (l.v91 == 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part7(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7973d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(235);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v62 = (((-6148914691236517205_i64.wrapping_mul((l.ptra.wrapping_sub(l.v90)))).wrapping_shr((64_i64 as u32))) as u64);
            let _ = (((l.v126 as i64).wrapping_add(0_i64)), 0_i64);
            l.v127 = 0_i64;
            l.v92 = malloc(&[1_i64]);
            return Some(if (l.v92 == 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(224);
        }
        286 => {
            return Some(287);
        }
        287 => {
            let _ = (l.v92, 118_i64);
            let _ = (((l.v118 as i64).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.v118 as i64).wrapping_add(1_i64)), l.v92);
            l.v119 = 1_i64;
            l.v93 = malloc(&[7_i64]);
            return Some(if (l.v93 != 0_i64) { 288 } else { 314 });
        }
        288 => {
            let _ = ((l.v93.wrapping_add(3_i64)), 825306672_i64);
            let _ = (l.v93, 808333361_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 3_i64);
            let _ = ((l.memptr.wrapping_add(8_i64)), 7_i64);
            let _ = ((l.memptr.wrapping_add(16_i64)), l.v93);
            l.v117 = 7_i64;
            let _ = sub_5944d0(&[(l.v120 as i64), (l.v126 as i64), (l.v118 as i64), l.memptr]);
            return Some(if ((l.v120 as i64) != 255_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_5946b0(&[(l.v120 as i64)]);
            return Some(290);
        }
        290 => {
            l.v94 = malloc(&[4_i64]);
            return Some(if (l.v94 != 0_i64) { 291 } else { 313 });
        }
        291 => {
            l.v96 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.ptra.wrapping_sub(l.v90)).wrapping_div(_d) } }) as u64);
            let _ = (l.v94, 1936487029_i64);
            let _ = (((l.v118 as i64).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v118 as i64).wrapping_add(1_i64)), l.v94);
            l.v119 = 4_i64;
            let _ = sub_7973d0(&[(l.v95 as i64)]);
            return Some(if ((l.memptr.wrapping_add(0_i64)) == 255_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = ((l.v120 as i64), (l.memptr.wrapping_add(8_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v120 as i64), 0_i64, 0_i64]);
            return Some(293);
        }
        293 => {
            l.v121 = (_mm_loadu_si128(&[(l.memptr.wrapping_add(16_i64))]) as i128);
            l.v120 = (l.memptr as i128);
            let _ = sub_5944d0(&[l.memptr, (l.v126 as i64), (l.v118 as i64), (l.v120 as i64)]);
            return Some(if ((l.memptr.wrapping_add(0_i64)) != 255_i64) { 294 } else { 295 });
        }
        294 => {
            let _ = sub_5946b0(&[l.memptr]);
            return Some(295);
        }
        295 => {
            let _ = ((l.memptr.wrapping_add(8_i64)), (l.v126 as i64));
            l.v117 = l.v127;
            let _ = ((l.memptr.wrapping_add(0_i64)), 5_i64);
            let _ = (((l.v118 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v118 as i64).wrapping_add(1_i64)), 1_i64);
            l.v119 = 0_i64;
            let _ = (((l.v121 as i64).wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.v120 as i64), (l.v118 as i64));
            let _ = (((l.v120 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.memptr, (l.v120 as i64)]) != 0_i64) { 296 } else { 297 });
        }
        296 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v114 as i64), 0_i64, 0_i64]);
            return Some(297);
        }
        297 => {
            l.v127 = l.v119;
            l.v126 = (_mm_loadu_si128(&[(l.v118 as i64)]) as i128);
            let _ = sub_5a6470(&[0_i64, 15_i64]);
            let _ = sub_5946b0(&[l.memptr]);
            return Some(if (l.ptra != l.v90) { 298 } else { 303 });
        }
        298 => {
            l.v97 = (l.v91.wrapping_add(1_i64));
            return Some(299);
        }
        299 => {
            return Some(if ((l.v97.wrapping_sub(1_i64)) != 0_i64) { 300 } else { 301 });
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v97 = (l.v97 as i64).wrapping_add(3_i64);
            l.v96 = (l.v96 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v96 as i64) != 0_i64) { 299 } else { 302 });
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(if ((l.v88 as i64) != 0_i64) { 304 } else { 305 });
        }
        304 => {
            let _ = free(&[l.v91]);
            return Some(305);
        }
        305 => {
            l.v98 = l.s2b;
            l.v1 = l.v115;
            l.v2 = (0_i64 as u32);
            return Some(if (l.s2b != 0_i64) { 306 } else { 311 });
        }
        306 => {
            l.v99 = (l.v105.wrapping_add(1_i64));
            return Some(307);
        }
        307 => {
            return Some(if ((l.v99.wrapping_sub(1_i64)) != 0_i64) { 308 } else { 309 });
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v99 = (l.v99 as i64).wrapping_add(3_i64);
            l.v98 = (l.v98 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v98 != 0_i64) { 307 } else { 310 });
        }
        310 => {
            let _ = free(&[l.v105]);
            l.v2 = (0_i64 as u32);
            return Some(311);
        }
        311 => {
            return Some(336);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(316);
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(316);
        }
        316 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(234);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v79 = 0_i64;
            l.v80 = l.v124;
            return Some(319);
        }
        319 => {
            l.v81 = l.v80;
            l.v82 = (l.v80.wrapping_add(1_i64));
            l.v83 = (l.v80.wrapping_add(2_i64));
            let _ = ((l.v70.wrapping_add(l.v79)), l.v80);
            let _ = ((l.v70.wrapping_add((l.v79.wrapping_add(8_i64)))), l.v82);
            let _ = ((l.v70.wrapping_add((l.v79.wrapping_add(16_i64)))), l.v83);
            l.v84 = (l.v79.wrapping_add(24_i64));
            return Some(if (l.v79 == 1416_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x796500 | source=crates/kr-app/src/play/boot_assets.rs:51 | blocks=320..339
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_796500_part8(l: &mut Locals796500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(323);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v80 = (l.v80 as i64).wrapping_add(4_i64);
            l.v79 = (l.v79 as i64).wrapping_add(24_i64);
            return Some(if ((l.v81.wrapping_add(4_i64)) != l.v71) { 319 } else { 323 });
        }
        323 => {
            l.v72 = (l.v81.wrapping_add(4_i64));
            l.v73 = (l.v70.wrapping_add(l.v84));
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v85 = ((l.v71.wrapping_sub(l.v72)) as u64);
            return Some(if ((l.v85 as i64) != 0_i64) { 326 } else { 331 });
        }
        326 => {
            l.v86 = (((l.v85 as i64).wrapping_shr((5_i64 as u32))) as u64);
            l.v87 = (l.v72.wrapping_add(8_i64));
            return Some(327);
        }
        327 => {
            return Some(if ((l.v87.wrapping_sub(1_i64)) != 0_i64) { 328 } else { 329 });
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v87 = (l.v87 as i64).wrapping_add(4_i64);
            l.v86 = (l.v86 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v86 as i64) != 0_i64) { 327 } else { 330 });
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(270);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(if (l.v123 != 0_i64) { 334 } else { 335 });
        }
        334 => {
            let _ = free(&[l.v124]);
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v3 = (1_i64 as i8);
            return Some(337);
        }
        337 => {
            let _ = ((l.v1.wrapping_add(128_i64)), (l.v3 as i64));
            l._ret = (l.v2 as i64);
            return None;
        }
        338 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x796500 | size=3781B | source=crates/kr-app/src/play/boot_assets.rs:51
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_796500(mut a1: i64) -> i64 {
    let mut l = Locals796500 {
        a1,
        i: 0_i64,
        memptr: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        s2: 0_i64,
        s2a: 0_i64,
        s2b: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v101: 0.0_f64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v114: 0_i8,
        v115: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i128,
        v127: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_i64,
        v2: 0_u32,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i8,
        v30: 0_i64,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i32,
        v49: false,
        v5: 0_i64,
        v50: 0_i32,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i32,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: false,
        v77: 0_u64,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0.0_f64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_796500_part0(&mut l, _pc),
            1 => sub_796500_part1(&mut l, _pc),
            2 => sub_796500_part2(&mut l, _pc),
            3 => sub_796500_part3(&mut l, _pc),
            4 => sub_796500_part4(&mut l, _pc),
            5 => sub_796500_part5(&mut l, _pc),
            6 => sub_796500_part6(&mut l, _pc),
            7 => sub_796500_part7(&mut l, _pc),
            8 => sub_796500_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
