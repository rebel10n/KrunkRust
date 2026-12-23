// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/grid.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=168 | chunks=5
#[allow(dead_code)]
struct Locals10996F0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    i: i64,
    ptr: i64,
    s: i64,
    si128: i128,
    v11: u64,
    v12: u8,
    v13: i32,
    v14: u64,
    v16: u64,
    v17: i64,
    v18: bool,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: u8,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i128,
    v31: i64,
    v32: i32,
    v33: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: u64,
    v40: u64,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i128,
    v48: i128,
    v49: u64,
    v50: i32,
    v51: i32,
    v52: u64,
    v53: u64,
    v54: u8,
    v55: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i32,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v68: i64,
    v69: u64,
    v7: i64,
    v70: i64,
    v71: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v8: u8,
    v9: u64,
    _ret: i64,
}

// split-helper 1/5 | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10996f0_part0(l: &mut Locals10996F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a757e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64, 0_i64]); 0_i64 });
            l.v73 = l.a4;
            l.v6 = ((l.a1.wrapping_add(377_i64)) as u64);
            let _ = (0_i64, (l.a5.wrapping_add(32_i64)));
            l.v7 = (__readfsqword(&[0_i64]).wrapping_sub(2984_i64));
            l.v8 = (__readfsbyte(&[4294964344_i64]) as u8);
            return Some(if ((l.v8 as i64) == 0_i64) { 1 } else { 6 });
        }
        1 => {
            return Some(if (__readfsqword(&[4294964312_i64]) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(13);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(6);
        }
        6 => {
            return Some(if ((l.v8 as i64) != 1_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(105);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v58 = l.a2;
            l.v59 = l.a3;
            let _ = sub_182f040(&[0_i64, 0_i64]);
            l.a2 = l.v58;
            l.a3 = l.v59;
            let _ = __writefsbyte(&[4294964344_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964312_i64]) != 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(5);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v9 = (__readfsqword(&[4294964320_i64]) as u64);
            let _ = (l.s, _mm_loadu_si128(&[(l.v7.wrapping_add(1_i64))]));
            let _ = __writefsqword(&[4294964320_i64, 0_i64]);
            let _ = __writefsqword(&[4294964328_i64, 8_i64]);
            let _ = __writefsqword(&[4294964336_i64, 0_i64]);
            return Some(if ((l.v9 as i64) == -1_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(105);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v66 = ((l.v9 as i64) as u64);
            let _ = (l.ptr, l.s);
            return Some(if (sub_a757e0(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]) != 0_i64) { 17 } else { 147 });
        }
        17 => {
            l.v11 = ((__readfsqword(&[0_i64]).wrapping_sub(2944_i64)) as u64);
            l.v12 = (__readfsbyte(&[4294964392_i64]) as u8);
            return Some(if ((l.v12 as i64) != 0_i64) { 18 } else { 142 });
        }
        18 => {
            return Some(if ((l.v12 as i64) == 2_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(105);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294964392_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964352_i64]) == 0_i64) { 22 } else { 141 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v13 = (__readfsqword(&[4294964360_i64]) as i32);
            l.v14 = (__readfsqword(&[4294964368_i64]) as u64);
            let _ = ((l.v75.wrapping_add(0_i64)), _mm_loadu_si128(&[((l.v11 as i64).wrapping_add(24_i64))]));
            let _ = __writefsdword(&[4294964360_i64, 0_i64]);
            let _ = __writefsqword(&[4294964368_i64, 0_i64]);
            let _ = __writefsqword(&[4294964376_i64, 4_i64]);
            let _ = __writefsqword(&[4294964384_i64, 0_i64]);
            return Some(if ((l.v14 as i64) == -1_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(105);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v69 = ((l.v11 as i64) as u64);
            l.si128 = (_mm_load_si128(&[l.v75]) as i128);
            let _ = ((l.s.wrapping_add(8_i64)), (l.si128 as i64));
            let _ = (l.s, (l.v14 as i64));
            l.v16 = (((l.si128 as i64).wrapping_add(1_i64)) as u64);
            l.v17 = ((l.v13 as i64).wrapping_add(1_i64));
            return Some(if (l.v17 == 0_i64) { 27 } else { 136 });
        }
        27 => {
            l.v17 = 1_i64;
            return Some(if (((l.si128 as i64).wrapping_add(1_i64)) == 0_i64) { 28 } else { 135 });
        }
        28 => {
            l.v16 = (0_i64 as u64);
            l.v68 = l.v7;
            return Some(if ((l.v6 as i64) != 0_i64) { 29 } else { 132 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v6 as i64) > ((l.v14 as i64).wrapping_sub((l.v16 as i64)))) { 31 } else { 35 });
        }
        31 => {
            l.v60 = l.v17;
            let _ = sub_1c9350(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v17 = l.v60;
            l.v16 = ((l.s.wrapping_add(16_i64)) as u64);
            l.v19 = ((l.s.wrapping_add(8_i64)) as u64);
            l.v20 = ((l.s.wrapping_add(8_i64)).wrapping_add((4_i64.wrapping_mul((l.s.wrapping_add(16_i64))))));
            return Some(if ((l.v6 as i64) < 2_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(37);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(130);
        }
        35 => {
            l.v19 = ((l.s.wrapping_add(8_i64)) as u64);
            l.v20 = ((l.s.wrapping_add(8_i64)).wrapping_add((4_i64.wrapping_mul((l.v16 as i64)))));
            return Some(if ((l.v6 as i64) < 2_i64) { 36 } else { 129 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = (l.v20, 0_i64);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as u64;
            return Some(38);
        }
        38 => {
            l.v27 = (l.ptr.wrapping_add(0_i64));
            l.v70 = (l.ptr.wrapping_add(1_i64));
            return Some(if (((l.ptr.wrapping_add(1_i64)) != 0_i64) && ((l.a1.wrapping_add(120_i64)) != 0_i64)) { 39 } else { 120 });
        }
        39 => {
            l.v71 = ((l.ptr.wrapping_add(0_i64)).wrapping_add((24_i64.wrapping_mul((l.ptr.wrapping_add(1_i64))))));
            l.v65 = (l.a1.wrapping_add(117_i64));
            l.v64 = (l.a1.wrapping_add(118_i64));
            l.v63 = (l.ptr.wrapping_add(0_i64));
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10996f0_part1(l: &mut Locals10996F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v72 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (2_i64 != 0_i64) { 41 } else { 83 });
        }
        41 => {
            l.v43 = l.v27;
            l.v44 = (l.v27.wrapping_add(1_i64));
            l.v45 = (l.v27.wrapping_add(2_i64));
            l.v74 = (l.v27.wrapping_add(24_i64));
            l.v46 = ((((l.v43 & 2097151_i64).wrapping_shl((42_i64 as u32))) | (((l.v44 & 2097151_i64).wrapping_shl((21_i64 as u32))) | (l.v45 & 2097151_i64))) as u64);
            l.v33 = (5871781006564002453_i64.wrapping_mul((l.v46 as i64)));
            l.v47 = (_mm_cvtsi32_si128(&[(((5871781006564002453_i64.wrapping_mul((l.v46 as i64))).wrapping_shr((32_i64 as u32))).wrapping_shr((25_i64 as u32)))]) as i128);
            l.v48 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v47 as i64), (l.v47 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(42);
        }
        42 => {
            return Some(if true { 43 } else { 52 });
        }
        43 => {
            l.v28 = (l.v64 & l.v33);
            l.v29 = (_mm_loadu_si128(&[(l.v65.wrapping_add(l.v28))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v29 as i64), (l.v48 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 45 } else { 47 });
        }
        44 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(42);
        }
        45 => {
            return Some(52);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v29 as i64), -1_i64])]) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(78);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v33 = (l.i.wrapping_add((l.v28.wrapping_add(16_i64))));
            return Some(42);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(if true { 54 } else { 61 });
        }
        54 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v64 & (l.v28.wrapping_add(0_i64))))));
            l.v31 = (l.v65.wrapping_sub(0_i64));
            return Some(if ((l.v46 as i64) == (l.v65.wrapping_sub((0_i64.wrapping_sub(32_i64))))) { 55 } else { 57 });
        }
        55 => {
            return Some(61);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v32 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v32 = ((((((l.v32 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v32 as i64));
            return Some(if ((l.v32 as i64) == 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(48);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(53);
        }
        61 => {
            l.v35 = (l.v31.wrapping_sub(8_i64));
            return Some(if (l.v35 != 0_i64) { 62 } else { 77 });
        }
        62 => {
            l.v23 = (l.v31.wrapping_sub(16_i64));
            l.v36 = (8_i64.wrapping_mul(l.v35));
            l.v37 = 0_i64;
            return Some(63);
        }
        63 => {
            return Some(if true { 64 } else { 75 });
        }
        64 => {
            return Some(if ((l.v23.wrapping_add(l.v37)) != 1_i64) { 65 } else { 71 });
        }
        65 => {
            l.v38 = ((l.v23.wrapping_add((l.v37.wrapping_add(4_i64)))) as u64);
            return Some(if (((l.v16 as i64) > (l.v38 as i64)) && (((l.v19 as i64).wrapping_add((4_i64.wrapping_mul((l.v38 as i64))))) != l.v17)) { 66 } else { 70 });
        }
        66 => {
            let _ = (((l.v19 as i64).wrapping_add((4_i64.wrapping_mul((l.v38 as i64))))), l.v17);
            l.v39 = ((l.v16 as i64) as u64);
            l.v40 = ((l.v19 as i64) as u64);
            l.v41 = l.v17;
            l.v42 = (v72(&[0_i64, 0_i64, 0_i64]) as i8);
            l.v17 = l.v41;
            l.v19 = ((l.v40 as i64) as u64);
            l.v16 = ((l.v39 as i64) as u64);
            return Some(if ((l.v42 as i64) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(75);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v37 = (l.v37 as i64).wrapping_add(8_i64);
            return Some(if (l.v36 == l.v37) { 72 } else { 74 });
        }
        72 => {
            return Some(78);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(63);
        }
        75 => {
            l.v23 = (((((l.v23 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(84);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v27 = l.v74;
            return Some(if (l.v74 != l.v71) { 79 } else { 81 });
        }
        79 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10996f0_part2(l: &mut Locals10996F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(83);
        }
        82 => {
            return Some(40);
        }
        83 => {
            l.v23 = (((((l.v23 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(84);
        }
        84 => {
            l.v27 = l.v63;
            l.v49 = (l.s as u64);
            l.v50 = (__readfsbyte(&[4294964392_i64]) as i32);
            return Some(if ((l.v50 as i64) != 0_i64) { 85 } else { 119 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if ((l.v50 as i64) == 2_i64) { 87 } else { 92 });
        }
        87 => {
            return Some(if ((l.v49 as i64) == 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(105);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v57 = (l.v19 as i64);
            return Some(103);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v61 = (l.v17 as i32);
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294964392_i64, 0_i64]);
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | (((l.v61 as i64) as u32) as i64)));
            return Some(if (__readfsqword(&[4294964352_i64]) != 0_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            let _ = __writefsqword(&[4294964352_i64, -1_i64]);
            return Some(if (__readfsqword(&[4294964368_i64]) != 0_i64) { 97 } else { 98 });
        }
        97 => {
            l.v51 = (l.v17 as i32);
            let _ = free(&[({ let _ = (0_i64, [4294964376_i64]); 0_i64 })]);
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | (((l.v51 as i64) as u32) as i64)));
            l.v52 = ((__readfsqword(&[4294964352_i64]).wrapping_add(1_i64)) as u64);
            return Some(99);
        }
        98 => {
            l.v52 = (0_i64 as u64);
            return Some(99);
        }
        99 => {
            let _ = __writefsdword(&[4294964360_i64, l.v17]);
            let _ = __writefsqword(&[4294964368_i64, (l.v49 as i64)]);
            let _ = __writefsqword(&[4294964376_i64, (l.v19 as i64)]);
            let _ = __writefsqword(&[4294964384_i64, (l.v16 as i64)]);
            let _ = __writefsqword(&[4294964352_i64, (l.v52 as i64)]);
            l.v53 = ((l.v66 as i64) as u64);
            l.v54 = (__readfsbyte(&[4294964344_i64]) as u8);
            return Some(if ((l.v54 as i64) != 0_i64) { 100 } else { 110 });
        }
        100 => {
            return Some(if ((l.v54 as i64) == 2_i64) { 101 } else { 106 });
        }
        101 => {
            return Some(if ((l.v66 as i64) != 0_i64) { 102 } else { 104 });
        }
        102 => {
            l.v57 = l.v27;
            return Some(103);
        }
        103 => {
            let _ = free(&[0_i64]);
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = sub_225610(&[0_i64]);
            return Some(106);
        }
        106 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294964344_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964312_i64]) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(112);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(118);
        }
        110 => {
            return Some(if (__readfsqword(&[4294964312_i64]) == 0_i64) { 111 } else { 117 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = __writefsqword(&[4294964312_i64, -1_i64]);
            return Some(if (__readfsqword(&[4294964320_i64]) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[({ let _ = (0_i64, [4294964328_i64]); 0_i64 })]);
            l.v55 = ((__readfsqword(&[4294964312_i64]).wrapping_add(1_i64)) as u64);
            return Some(115);
        }
        114 => {
            l.v55 = (0_i64 as u64);
            return Some(115);
        }
        115 => {
            let _ = __writefsqword(&[4294964320_i64, (l.v53 as i64)]);
            let _ = __writefsqword(&[4294964328_i64, l.v27]);
            let _ = __writefsqword(&[4294964336_i64, l.v70]);
            let _ = __writefsqword(&[4294964312_i64, (l.v55 as i64)]);
            l._ret = l.v23;
            return None;
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(119);
        }
        119 => {
            return Some(124);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10996f0_part3(l: &mut Locals10996F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v23 = (((((l.v23 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v49 = (l.s as u64);
            l.v50 = (__readfsbyte(&[4294964392_i64]) as i32);
            return Some(if ((l.v50 as i64) != 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(86);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if (__readfsqword(&[4294964352_i64]) != 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(94);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(96);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v21 = l.v17;
            let _ = memset(&[0_i64, 0_i64, ((0_i64.wrapping_mul((l.v6 as i64))).wrapping_sub(4_i64))]);
            l.v17 = l.v21;
            l.v20 = ((l.v19 as i64).wrapping_add(((4_i64.wrapping_mul(((l.v16 as i64).wrapping_add((l.v6 as i64))))).wrapping_sub(4_i64))));
            l.v16 = (((l.v6 as i64).wrapping_add(((l.v16 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(37);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v19 = ((l.s.wrapping_add(8_i64)) as u64);
            return Some(38);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = memset(&[(0_i64.wrapping_add(8_i64)), 0_i64, (0_i64.wrapping_mul(((l.si128 as i64).wrapping_add(1_i64))))]);
            l.v17 = 1_i64;
            return Some(136);
        }
        136 => {
            l.v18 = ((if ((l.v6 as i64) <= (l.v16 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v6 = ((l.v6 as i64).wrapping_sub((l.v16 as i64)) as u64);
            l.v68 = l.v7;
            return Some(if (!((l.v18 as i64) != 0_i64)) { 137 } else { 139 });
        }
        137 => {
            return Some(30);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(133);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(146);
        }
        142 => {
            return Some(if (__readfsqword(&[4294964352_i64]) == 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(23);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(147);
        }
        147 => {
            l.v22 = ((l.v66 as i64) as u64);
            l.v23 = (l.ptr.wrapping_add(0_i64));
            l.v24 = (l.ptr.wrapping_add(1_i64));
            l.v25 = (__readfsbyte(&[4294964344_i64]) as u8);
            return Some(if ((l.v25 as i64) != 0_i64) { 148 } else { 159 });
        }
        148 => {
            return Some(if ((l.v25 as i64) == 2_i64) { 149 } else { 154 });
        }
        149 => {
            return Some(if ((l.v66 as i64) == 0_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(105);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v57 = (l.ptr.wrapping_add(0_i64));
            return Some(103);
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294964344_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294964312_i64]) == 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(163);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(159);
        }
        159 => {
            return Some(if (__readfsqword(&[4294964312_i64]) != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x10996f0 | source=crates/kr-sim/src/world/grid.rs:217 | blocks=160..168
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_10996f0_part4(l: &mut Locals10996F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(158);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = __writefsqword(&[4294964312_i64, -1_i64]);
            return Some(if (__readfsqword(&[4294964320_i64]) != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[({ let _ = (0_i64, [4294964328_i64]); 0_i64 })]);
            l.v26 = ((__readfsqword(&[4294964312_i64]).wrapping_add(1_i64)) as u64);
            return Some(166);
        }
        165 => {
            l.v26 = (0_i64 as u64);
            return Some(166);
        }
        166 => {
            let _ = __writefsqword(&[4294964320_i64, (l.v22 as i64)]);
            let _ = __writefsqword(&[4294964328_i64, l.v23]);
            let _ = __writefsqword(&[4294964336_i64, l.v24]);
            let _ = __writefsqword(&[4294964312_i64, (l.v26 as i64)]);
            l.v23 = (((((l.v23 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l._ret = l.v23;
            return None;
        }
        167 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x10996f0 | size=1952B | source=crates/kr-sim/src/world/grid.rs:217
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_10996f0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) -> i64 {
    let mut l = Locals10996F0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        ptr: 0_i64,
        s: 0_i64,
        si128: 0_i128,
        v11: 0_u64,
        v12: 0_u8,
        v13: 0_i32,
        v14: 0_u64,
        v16: 0_u64,
        v17: 0_i64,
        v18: false,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u8,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_u64,
        v50: 0_i32,
        v51: 0_i32,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_u8,
        v55: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v68: 0_i64,
        v69: 0_u64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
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
            0 => sub_10996f0_part0(&mut l, _pc),
            1 => sub_10996f0_part1(&mut l, _pc),
            2 => sub_10996f0_part2(&mut l, _pc),
            3 => sub_10996f0_part3(&mut l, _pc),
            4 => sub_10996f0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
