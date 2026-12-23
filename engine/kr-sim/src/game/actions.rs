// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/actions.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1010540 | source=crates/kr-sim/src/game/actions.rs:479 | blocks=105 | chunks=3
#[allow(dead_code)]
struct Locals1010540 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    a5: i64,
    a6: i64,
    a7: i64,
    a8: i64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i32,
    v18: i8,
    v19: i64,
    v20: i64,
    v21: i128,
    v22: f64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: f64,
    v29: i64,
    v30: u64,
    v31: u64,
    v32: u64,
    v33: u64,
    v34: f64,
    v35: u64,
    v36: u64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: f64,
    v43: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i128,
    v52: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x1010540 | source=crates/kr-sim/src/game/actions.rs:479 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1010540_part0(l: &mut Locals1010540, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v49 = l.a2;
            l.v8 = (l.a2.wrapping_add(3280_i64));
            return Some(if (l.v8 != 0_i64) { 1 } else { 60 });
        }
        1 => {
            l.v46 = (l.v8.wrapping_add(16_i64));
            l.v9 = (l.v8.wrapping_add(240_i64));
            return Some(if (l.v9 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(70);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v47 = (l.v46.wrapping_add(29_i64));
            return Some(6);
        }
        6 => {
            l.v10 = (l.v9.wrapping_add(360_i64));
            l.v43 = l.v9;
            l.v50 = (l.v9.wrapping_add(626_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v50))));
            l.v12 = -1_i64;
            return Some(7);
        }
        7 => {
            return Some(if (l.v11 == 0_i64) { 8 } else { 14 });
        }
        8 => {
            l.v12 = l.v50;
            return Some(9);
        }
        9 => {
            return Some(if (l.v47 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(70);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v47 = (l.v47 as i64).wrapping_sub(1_i64) as i64;
            l.v9 = (l.v43.wrapping_add(((8_i64.wrapping_mul(l.v12)).wrapping_add(632_i64))));
            return Some(6);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v13 = (l.v10.wrapping_add(24_i64));
            l.v14 = ((l.v10.wrapping_add(16_i64)) as u64);
            l.v15 = (((l.v14 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v14 as i64) >= 7_i64) { 15 } else { 16 });
        }
        15 => {
            l.v14 = (7_i64 as u64);
            return Some(16);
        }
        16 => {
            l.v16 = ((l.v15 as i64).wrapping_neg());
            l.v17 = (memcmp(&[0_i64, (l.v10.wrapping_add(8_i64)), (l.v14 as i64)]) as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v16 = (l.v17 as i64);
            return Some(18);
        }
        18 => {
            l.v18 = (((if (l.v16 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v16 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v12 = (l.v12 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v10 = l.v13;
            return Some(if ((l.v18 as i64) == 1_i64) { 7 } else { 19 });
        }
        19 => {
            return Some(if ((l.v18 as i64) != 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(9);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v19 = ((32_i64.wrapping_mul(l.v12)).wrapping_add(l.v43));
            return Some(match l.v19 {
                0_i64 => 24, /* unrecovered variant at 0x1010540 */
                1_i64 => 26, /* unrecovered variant at 0x1010540 */
                2_i64 => 31, /* unrecovered variant at 0x1010540 */
                3_i64 => 51, /* unrecovered variant at 0x1010540 */
                _ => 56, /* unrecovered default arm at 0x1010540 */
            });
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(70);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if ((l.v19.wrapping_add(1_i64)) == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(70);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(47);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v20 = (l.v19.wrapping_add(8_i64));
            return Some(if (l.v20 != 0_i64) { 32 } else { 42 });
        }
        32 => {
            return Some(if (l.v20 == 1_i64) { 33 } else { 37 });
        }
        33 => {
            l.a4 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v19.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(70);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(41);
        }
        37 => {
            l.a4 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v19.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 38 } else { 40 });
        }
        38 => {
            return Some(70);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x1010540 | source=crates/kr-sim/src/game/actions.rs:479 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1010540_part1(l: &mut Locals1010540, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(46);
        }
        42 => {
            l.v21 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v19.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v22 = (((_mm_unpackhi_pd(&[(l.v21 as i64), (l.v21 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v21 as i64).wrapping_add(0_i64)))) as f64);
            l.a4 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v22 as i64) == ((0.0_f64).to_bits() as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(70);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_a06f70(&[l.v48, (l.v46.wrapping_add(24_i64))]);
            let _ = ((l.v45.wrapping_add(0_i64)), l.v48);
            let _ = ((l.v45.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v51 as i64), 0_i64, l.v45]);
            return Some(if ((l.v48.wrapping_add(0_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[(l.v48.wrapping_add(1_i64))]);
            return Some(49);
        }
        49 => {
            l.result = l.v52;
            let _ = ((l.a1.wrapping_add(16_i64)), l.v52);
            let _ = (l.a1, (l.v51 as i64));
            return Some(58);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v19.wrapping_add(24_i64)) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(70);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(47);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(47);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l._ret = l.result;
            return None;
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if (0_i64 != 0_i64) { 61 } else { 65 });
        }
        61 => {
            let _ = ((l.v45.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(0_i64)), l.v45);
            let _ = sub_225270(&[0_i64, 1_i64, l.v48, 0_i64, 0_i64]);
            l.v46 = 0_i64;
            l.v9 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(5);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(69);
        }
        65 => {
            l.v46 = 0_i64;
            l.v9 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(5);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if (0_i64 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = ((l.v45.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(0_i64)), l.v45);
            let _ = sub_225270(&[0_i64, 1_i64, l.v48, 0_i64, 0_i64]);
            return Some(72);
        }
        72 => {
            l.v24 = (l.v49.wrapping_add(72_i64));
            return Some(if (l.v24 <= 0_i64) { 73 } else { 74 });
        }
        73 => {
            l.v24 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if ((l.v49.wrapping_add(64_i64)) == 0_i64) { 75 } else { 76 });
        }
        75 => {
            l.v24 = 0_i64;
            return Some(76);
        }
        76 => {
            l.v25 = 0_i64;
            l.v26 = (0_i64.wrapping_add((48_i64.wrapping_mul(l.v24))));
            return Some(if (l.v24 >= 0_i64) { 77 } else { 78 });
        }
        77 => {
            l.v26 = 0_i64;
            return Some(78);
        }
        78 => {
            return Some(if (0_i64 == 0_i64) { 79 } else { 80 });
        }
        79 => {
            l.v25 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x1010540 | source=crates/kr-sim/src/game/actions.rs:479 | blocks=80..105
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1010540_part2(l: &mut Locals1010540, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1010a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (l.v26 != 0_i64) { 81 } else { 82 });
        }
        81 => {
            l.v25 = l.v26;
            return Some(82);
        }
        82 => {
            return Some(if ((l.v25 == 0_i64) || (({ l.v27 = ((l.v25.wrapping_add(40_i64)) as u64); (l.v27 as i64) }) == 0_i64)) { 83 } else { 85 });
        }
        83 => {
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(16_i64)), 6_i64);
            let _ = (l.a1, -1_i64);
            l._ret = 0_i64;
            return None;
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v28 = (((l.v27 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 86 } else { 87 });
        }
        86 => {
            l.v29 = __readfsqword(&[4294965408_i64]);
            l.v30 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(88);
        }
        87 => {
            l.v29 = sub_a6f8f0(&[(l.v28 as i64), (l.a4 as i64)]);
            l.v28 = (((l.v27 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            l.v27 = ((l.v25.wrapping_add(40_i64)) as u64);
            return Some(88);
        }
        88 => {
            l.v31 = ((l.v29 ^ (l.v29.wrapping_shl((23_i64 as u32)))) as u64);
            l.v32 = (((l.v31 as i64) ^ ((l.v30 as i64) ^ ((l.v30 as i64).wrapping_shr((26_i64 as u32))))) as u64);
            l.v33 = (((l.v32 as i64) ^ ((l.v31 as i64).wrapping_shr((17_i64 as u32)))) as u64);
            let _ = __writefsqword(&[4294965408_i64, (l.v30 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v33 as i64)]);
            l.v34 = ((sub_1fa22b0(&[l.a1, (l.v32 as i64), (l.v30 as i64), (l.v33 as i64), l.a7, l.a8, (((l.v28 as i64).wrapping_add(((1.0_f64).to_bits() as i64))).wrapping_mul(((((l.v30 as i64).wrapping_add(l.v29)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]).wrapping_add(((0.0_f64).to_bits() as i64))) as f64);
            l.v35 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) >= ((0.0_f64).to_bits() as i64)) { 89 } else { 90 });
        }
        89 => {
            l.v35 = ((l.v34 as i64) as u64);
            return Some(90);
        }
        90 => {
            l.v36 = (-1_i64 as u64);
            return Some(if ((l.v34 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 91 } else { 92 });
        }
        91 => {
            l.v36 = ((l.v35 as i64) as u64);
            return Some(92);
        }
        92 => {
            return Some(if (((l.v27 as i64).wrapping_sub(1_i64)) < (l.v36 as i64)) { 93 } else { 94 });
        }
        93 => {
            l.v36 = (((l.v27 as i64).wrapping_sub(1_i64)) as u64);
            return Some(94);
        }
        94 => {
            return Some(if ((l.v36 as i64) >= (l.v27 as i64)) { 95 } else { 96 });
        }
        95 => {
            let _ = sub_172658(&[(l.v36 as i64), (l.v27 as i64), 0_i64]);
            return Some(96);
        }
        96 => {
            l.v37 = (l.v25.wrapping_add(32_i64));
            l.v38 = ((l.v37.wrapping_add(((24_i64.wrapping_mul((l.v36 as i64))).wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v38 as i64) == 0_i64) { 97 } else { 99 });
        }
        97 => {
            l.v41 = 1_i64;
            return Some(101);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v39 = (l.v37.wrapping_add(((24_i64.wrapping_mul((l.v36 as i64))).wrapping_add(8_i64))));
            l.v40 = malloc(&[(l.v37.wrapping_add(((24_i64.wrapping_mul((l.v36 as i64))).wrapping_add(16_i64))))]);
            return Some(if (l.v40 != 0_i64) { 100 } else { 103 });
        }
        100 => {
            l.v41 = l.v40;
            let _ = memcpy(&[l.v40, l.v39, (l.v38 as i64)]);
            return Some(101);
        }
        101 => {
            let _ = (l.a1, (l.v38 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v41);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v38 as i64));
            l._ret = l.a1;
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v42 = (sub_16c973(&[1_i64, (l.v38 as i64)]) as f64);
            l._ret = sub_1010a40(&[(l.v42 as i64)]);
            return None;
        }
        104 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1010540 | size=1275B | source=crates/kr-sim/src/game/actions.rs:479
// attributed_module=kr_sim::game::actions | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/actions.rs:479 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1010540(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: i64, mut a6: i64, mut a7: i64, mut a8: i64) -> i64 {
    let mut l = Locals1010540 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_i8,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0.0_f64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0.0_f64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0.0_f64,
        v43: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i64,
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
            0 => sub_1010540_part0(&mut l, _pc),
            1 => sub_1010540_part1(&mut l, _pc),
            2 => sub_1010540_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=221 | chunks=6
#[allow(dead_code)]
struct Locals100AA70 {
    a1: i64,
    a10: f64,
    a11: i128,
    a2: i64,
    a3: i8,
    a4: i32,
    a5: i64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: i128,
    dest: i64,
    ptr: i64,
    v100: f64,
    v101: i128,
    v102: i64,
    v103: u64,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v110: f64,
    v111: f64,
    v112: f64,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i128,
    v117: f64,
    v118: i128,
    v119: i128,
    v12: f64,
    v120: i128,
    v121: f64,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i128,
    v130: i128,
    v131: f64,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: f64,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: f64,
    v156: u64,
    v157: i128,
    v158: i64,
    v159: u64,
    v16: i128,
    v160: f64,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: f64,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i64,
    v175: f64,
    v176: u64,
    v177: i128,
    v178: i64,
    v179: u64,
    v18: f64,
    v180: f64,
    v181: i128,
    v182: i128,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: f64,
    v189: u64,
    v19: i128,
    v190: i64,
    v191: u64,
    v192: i64,
    v193: f64,
    v194: f64,
    v195: f64,
    v196: f64,
    v197: f64,
    v198: f64,
    v199: f64,
    v20: f64,
    v200: f64,
    v201: f64,
    v202: f64,
    v203: f64,
    v204: f64,
    v205: f64,
    v206: f64,
    v207: f64,
    v208: f64,
    v209: f64,
    v21: i64,
    v210: f64,
    v211: f64,
    v212: f64,
    v213: f64,
    v214: f64,
    v215: f64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i8,
    v222: i8,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: i128,
    v227: i128,
    v228: f64,
    v229: i128,
    v23: i64,
    v230: i64,
    v231: f64,
    v233: f64,
    v234: i64,
    v235: f64,
    v236: f64,
    v237: f64,
    v238: i128,
    v239: u128,
    v24: i64,
    v240: i64,
    v241: i128,
    v242: i64,
    v243: i128,
    v244: i64,
    v245: i128,
    v246: f64,
    v247: i128,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: i64,
    v251: f64,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: u64,
    v260: i128,
    v261: i128,
    v27: i64,
    v28: f64,
    v29: i64,
    v30: i128,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i32,
    v35: u32,
    v36: f64,
    v37: i8,
    v38: u32,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u32,
    v44: u64,
    v45: f64,
    v47: i32,
    v49: i64,
    v50: i64,
    v52: u32,
    v53: i64,
    v54: f64,
    v55: f64,
    v56: f64,
    v57: i128,
    v58: i128,
    v59: i128,
    v60: i128,
    v61: i128,
    v62: f64,
    v63: i128,
    v64: f64,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v70: i128,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i128,
    v80: i128,
    v81: i64,
    v82: i128,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: f64,
    v87: i128,
    v88: i128,
    v89: i128,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: u64,
    v96: i128,
    v97: i128,
    v98: i64,
    v99: i64,
}

// split-helper 1/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part0(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let COERCE_UNSIGNED_INT128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100c3b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1cb400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a74ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a75410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v239 = ((((((l.v239 as i64) >> 32) << 32) | (((l.a4 as i64) as u32) as i64))) as u128);
            l.v12 = (l.a2 as f64);
            let _ = ((l.v229 as i64), (l.a6 as i64));
            let _ = ((l.v234.wrapping_add(0_i64)), (l.a6 as i64));
            let _ = (((l.v224 as i64).wrapping_add(0_i64)), (l.a7 as i64));
            let _ = ((l.v234.wrapping_add(1_i64)), (l.a7 as i64));
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), (l.a8 as i64));
            let _ = ((l.v234.wrapping_add(2_i64)), (l.a8 as i64));
            l.v241 = ((l.a9 as i64) as i128);
            l.v235 = (((l.a9 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v238 as i64).wrapping_add(0_i64)), (l.a10 as i64));
            l.v236 = ((l.a10 as i64) as f64);
            let _ = (l.v240, (l.a11 as i64));
            l.v237 = ((l.a11 as i64) as f64);
            l.v221 = ((l.a3 as i64) as i8);
            l.v14 = (l.a2.wrapping_add(40_i64));
            let _ = (((l.v243 as i64).wrapping_add(0_i64)), ({ let _ = l.v14; 0_i64 }));
            l.v222 = (l.a1 as i8);
            l.v230 = l.a5;
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), l.a1);
            return Some(if ((l.v222 as i64) != 0_i64) { 1 } else { 18 });
        }
        1 => {
            let _ = (l.v17, l.a1);
            return Some(if (l.v17 != ((0.0_f64).to_bits() as i64)) { 2 } else { 17 });
        }
        2 => {
            l.v18 = (l.v17 as f64);
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), l.v14);
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v12 as i64));
            l.v231 = (((0.0_f64).to_bits() as i64) as f64);
            l.ptr = 0_i64;
            l.v233 = (((0.0_f64).to_bits() as i64) as f64);
            l.v19 = (_mm_div_pd(&[0_i64, _mm_unpacklo_pd(&[(l.v241 as i64), l.v240])]) as i128);
            let _ = sub_a74ef0(&[(l.v17.wrapping_add(120_i64)), (l.v231 as i64), (l.v229 as i64), ((l.v224 as i64).wrapping_add(0_i64)), ((l.v223 as i64).wrapping_add(0_i64)), ((l.v19 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v19 as i64), (l.v19 as i64)]).wrapping_add(0_i64)), ({ let _d = ((l.v238 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } })]);
            let _ = (((l.v238 as i64).wrapping_add(0_i64)), (l.v231 as i64));
            l.v20 = (l.ptr as f64);
            return Some(if ((l.v233 as i64) != ((0.0_f64).to_bits() as i64)) { 3 } else { 14 });
        }
        3 => {
            l.v21 = (4_i64.wrapping_mul((l.v233 as i64)));
            l.v22 = 0_i64;
            let _ = (((l.v227 as i64).wrapping_add(0_i64)), (l.v18 as i64));
            let _ = (((l.v224 as i64).wrapping_add(0_i64)), (4_i64.wrapping_mul((l.v233 as i64))));
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), l.ptr);
            return Some(4);
        }
        4 => {
            l.v25 = (((l.v20 as i64).wrapping_add(l.v22)) as u64);
            l.v26 = (((l.v18 as i64).wrapping_add(136_i64)) as u64);
            return Some(if ((l.v26 as i64) <= (l.v25 as i64)) { 5 } else { 6 });
        }
        5 => {
            let _ = sub_172658(&[(l.v25 as i64), (l.v26 as i64), 0_i64]);
            return Some(6);
        }
        6 => {
            l.v27 = (((l.v18 as i64).wrapping_add(128_i64)).wrapping_add((144_i64.wrapping_mul((l.v25 as i64)))));
            l.v28 = (COERCE_UNSIGNED_INT128(&[sub_a75410(&[l.v27, (l.v234.wrapping_add(0_i64)), (l.v234.wrapping_add(2_i64)), (l.v234.wrapping_add(1_i64)), (l.v235 as i64), (l.v236 as i64), (l.v237 as i64)])]) as f64);
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v28 as i64) != ((0.0_f64).to_bits() as i64)) { 7 } else { 12 });
        }
        7 => {
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            return Some(if ((l.v28 as i64) <= ((1.0_f64).to_bits() as i64)) { 8 } else { 11 });
        }
        8 => {
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), (l.v28 as i64));
            let _ = memcpy(&[(l.dest.wrapping_add(4_i64)), l.v27, 144_i64]);
            l.v29 = (l.v230.wrapping_add(2_i64));
            return Some(if (l.v29 == l.v230) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_1cb400(&[l.v230]);
            return Some(10);
        }
        10 => {
            l.v23 = (l.v230.wrapping_add(1_i64));
            l.v24 = (200_i64.wrapping_mul(l.v29));
            let _ = ((l.v23.wrapping_add(l.v24)), 0_i64);
            let _ = ((l.v23.wrapping_add((l.v24.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v23.wrapping_add((l.v24.wrapping_add(32_i64)))), 0_i64);
            let _ = ({ let _ = ((200_i64.wrapping_mul(l.v29)).wrapping_add((l.v23.wrapping_add(36_i64)))); ({ let _ = l.dest; 148_i64 }) });
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), ((l.v223 as i64).wrapping_add(0_i64)));
            let _ = ((l.v23.wrapping_add((l.v24.wrapping_add(184_i64)))), ((l.v223 as i64).wrapping_add(0_i64)));
            let _ = ((l.v23.wrapping_add((l.v24.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v230.wrapping_add(2_i64)), (l.v29.wrapping_add(1_i64)));
            l.v20 = ((l.v229 as i64) as f64);
            l.v21 = ((l.v224 as i64).wrapping_add(0_i64));
            l.v18 = (((l.v227 as i64).wrapping_add(0_i64)) as f64);
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v22 = (l.v22 as i64).wrapping_add(4_i64);
            return Some(if (l.v21 != l.v22) { 4 } else { 13 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (((l.v238 as i64).wrapping_add(0_i64)) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[(l.v20 as i64)]);
            return Some(16);
        }
        16 => {
            l.v12 = (((l.v225 as i64).wrapping_add(0_i64)) as f64);
            l.a1 = ((l.v226 as i64).wrapping_add(0_i64));
            l.v14 = ((l.v247 as i64).wrapping_add(0_i64));
            l.a5 = l.v230;
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.a1);
            let _ = ((l.dest.wrapping_add(1_i64)), (l.v12 as i64));
            let _ = ((l.dest.wrapping_add(2_i64)), (l.v221 as i64));
            let _ = ((l.dest.wrapping_add(3_i64)), (l.v222 as i64));
            let _ = ((l.dest.wrapping_add(4_i64)), l.v234);
            let _ = ((l.dest.wrapping_add(5_i64)), (l.v234.wrapping_add(2_i64)));
            let _ = ((l.dest.wrapping_add(6_i64)), (l.v234.wrapping_add(1_i64)));
            let _ = ((l.dest.wrapping_add(7_i64)), (l.v235 as i64));
            let _ = ((l.dest.wrapping_add(8_i64)), (l.v236 as i64));
            let _ = ((l.dest.wrapping_add(9_i64)), (l.v237 as i64));
            let _ = ((l.dest.wrapping_add(10_i64)), l.a5);
            return Some(if ((l.v239 as i64) != 0_i64) { 19 } else { 69 });
        }
        19 => {
            let _ = qmemcpy(&[l.v244, l.v234, 24_i64]);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v235 as i64));
            let _ = (((l.v30 as i64).wrapping_add(1_i64)), (l.v237 as i64));
            l.v245 = (_mm_div_pd(&[0_i64, (l.v30 as i64)]) as i128);
            l.v246 = (({ let _d = (l.v236 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v31 = (l.a1 as u64);
            l.v32 = (((l.v31 as i64).wrapping_shr((6_i64 as u32))).wrapping_sub(((if (((l.v31 as i64) & 63_i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(if ((l.v31 as i64) != 0_i64) { 20 } else { 24 });
        }
        20 => {
            l.v33 = calloc(&[(8_i64.wrapping_mul(l.v32)), 1_i64]);
            return Some(if (l.v33 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), sub_16c973(&[8_i64, (8_i64.wrapping_mul(l.v32))]));
            return Some(70);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(25);
        }
        24 => {
            l.v33 = 0_i64;
            return Some(25);
        }
        25 => {
            let _ = ((l.v231 as i64), (((l.v31 as i64).wrapping_shr((6_i64 as u32))).wrapping_sub(((if (((l.v31 as i64) & 63_i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))));
            l.ptr = l.v33;
            l.v233 = ((l.v231 as i64) as f64);
            l.v242 = (l.v231 as i64);
            l.v36 = (((l.v226 as i64).wrapping_add(0_i64)) as f64);
            l.v37 = (({ let _ = ((l.v226 as i64).wrapping_add(0_i64)); ({ let _ = l.v244; ({ let _ = (l.v245 as i64); ({ let _ = l.v242; 0_i64 }) }) }) }) as i8);
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v12 as i64));
            return Some(if ((l.v37 as i64) == 2_i64) { 26 } else { 31 });
        }
        26 => {
            return Some(if ((l.v31 as i64) != 0_i64) { 27 } else { 30 });
        }
        27 => {
            l.v15 = (((((l.v15 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(28);
        }
        28 => {
            l.v38 = ((l.v15.wrapping_add(1_i64)) as u32);
            let _ = sub_100c3b0(&[l.dest]);
            l.v15 = (l.v38 as i64);
            return Some(if ((l.v31 as i64) != (l.v38 as i64)) { 28 } else { 29 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(62);
        }
        31 => {
            l.v39 = (l.v36 as i64);
            return Some(if (l.v40 != 0_i64) { 32 } else { 37 });
        }
        32 => {
            l.v41 = (4_i64.wrapping_mul(l.v40));
            l.v42 = l.v242;
            l.v15 = 0_i64;
            return Some(33);
        }
        33 => {
            l.v43 = ((l.v39.wrapping_add(l.v15)) as u32);
            l.v44 = (((l.v43 as i64).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v42.wrapping_add(2_i64)) > (l.v44 as i64)) { 34 } else { 35 });
        }
        34 => {
            let _ = (((l.v42.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v44 as i64))))), (1_i64.wrapping_shl(((l.v43 as i64) as u32))));
            l.v42 = l.v242;
            return Some(35);
        }
        35 => {
            l.v15 = (l.v15 as i64).wrapping_add(4_i64);
            return Some(if (l.v41 != l.v15) { 33 } else { 36 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((l.v233 as i64) != ((0.0_f64).to_bits() as i64)) { 38 } else { 61 });
        }
        38 => {
            l.v45 = (l.ptr as f64);
            let _ = (((l.v224 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add((8_i64.wrapping_mul((l.v233 as i64))))));
            let _ = (((((l.v223 as i64).wrapping_add(0_i64)) as u32) as i64), 0_i64);
            return Some(39);
        }
        39 => {
            let _ = (0_i64, (l.v45 as i64));
            return Some(if ((l.v45 as i64) != 0_i64) { 40 } else { 59 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part1(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100c3b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v48 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v47 = ((((((l.v223 as i64).wrapping_add(0_i64)) as u32) as i64).wrapping_shl((6_i64 as u32))) as i32);
            let _ = (0_i64, (((l.v225 as i64).wrapping_add(0_i64)).wrapping_add(32_i64)));
            let _ = (((l.v227 as i64).wrapping_add(0_i64)), (l.v45 as i64));
            return Some(41);
        }
        41 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v52 = (((l.v47 as i64) | 0_i64) as u32);
            l.v53 = v48(&[(l.v36 as i64), (l.v52 as i64)]);
            return Some(if ((l.v53 != 0_i64) && (((l.v53.wrapping_add(312_i64)) == 1_i64) && (((l.v53.wrapping_add(351_i64)) == 0_i64) && ((((l.v221 as i64) == 0_i64) || ((l.v53.wrapping_add(355_i64)) == 0_i64)) && (((l.v222 as i64) == 0_i64) || ((l.v53.wrapping_add(354_i64)) == 0_i64)))))) { 42 } else { 57 });
        }
        42 => {
            l.v54 = ((l.v53.wrapping_add(136_i64)) as f64);
            l.v58 = ((l.v53.wrapping_add(112_i64)) as i128);
            l.v60 = ((l.v53.wrapping_add(120_i64)) as i128);
            let _ = (((l.v57 as i64).wrapping_add(1_i64)), ((l.v58 as i64).wrapping_add(1_i64)));
            l.v55 = ((l.v53.wrapping_add(144_i64)) as f64);
            l.v61 = ((l.v53.wrapping_add(128_i64)) as i128);
            l.v56 = ((l.v53.wrapping_add(152_i64)) as f64);
            let _ = (((l.v59 as i64).wrapping_add(1_i64)), ((l.v60 as i64).wrapping_add(1_i64)));
            let _ = (((l.v57 as i64).wrapping_add(0_i64)), ((((l.v58 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v54 as i64).wrapping_sub((l.v234.wrapping_add(0_i64)))))).wrapping_mul((l.v235 as i64))));
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((((l.v58 as i64).wrapping_add(0_i64)).wrapping_add(((l.v54 as i64).wrapping_sub((l.v234.wrapping_add(0_i64)))))).wrapping_mul((l.v235 as i64))));
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), ((((l.v60 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v56 as i64).wrapping_sub((l.v234.wrapping_add(1_i64)))))).wrapping_mul((l.v237 as i64))));
            let _ = (((l.v60 as i64).wrapping_add(0_i64)), ((((l.v60 as i64).wrapping_add(0_i64)).wrapping_add(((l.v56 as i64).wrapping_sub((l.v234.wrapping_add(1_i64)))))).wrapping_mul((l.v237 as i64))));
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), ((((l.v61 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v55 as i64).wrapping_sub((l.v234.wrapping_add(2_i64)))))).wrapping_mul((l.v236 as i64))));
            l.v62 = ((((l.v53.wrapping_add(128_i64)).wrapping_add(((l.v55 as i64).wrapping_sub((l.v234.wrapping_add(2_i64)))))).wrapping_mul((l.v236 as i64))) as f64);
            l.v63 = (_mm_cmpunord_sd(&[(l.v57 as i64), (l.v58 as i64)]) as i128);
            l.v66 = (_mm_or_pd(&[_mm_and_pd(&[(l.v63 as i64), 0_i64]), _mm_andn_pd(&[(l.v63 as i64), fmin(&[((l.v57 as i64).wrapping_add(0_i64)), ((l.v58 as i64).wrapping_add(0_i64))])])]) as i128);
            l.v64 = ((_mm_cmpunord_sd(&[(l.v59 as i64), (l.v60 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v65 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v65 as i64).wrapping_add(0_i64)), fmin(&[((l.v61 as i64).wrapping_add(0_i64)), (l.v62 as i64)]));
            let _ = (((l.v66 as i64).wrapping_add(0_i64)), fmax(&[((l.v66 as i64).wrapping_add(0_i64)), (((l.v64 as i64) & 9221120237041090560_i64) | ((!(l.v64 as i64)) & fmin(&[((l.v59 as i64).wrapping_add(0_i64)), ((l.v60 as i64).wrapping_add(0_i64))])))]));
            return Some(if (((l.v66 as i64).wrapping_add(0_i64)) > ((l.v65 as i64).wrapping_add(0_i64))) { 43 } else { 44 });
        }
        43 => {
            l.v65 = ((l.v66 as i64) as i128);
            return Some(44);
        }
        44 => {
            l.v67 = ((l.v57 as i64) as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) <= ((l.v58 as i64).wrapping_add(0_i64))) { 45 } else { 46 });
        }
        45 => {
            l.v67 = ((l.v58 as i64) as i128);
            return Some(46);
        }
        46 => {
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), fmax(&[((l.v59 as i64).wrapping_add(0_i64)), ((l.v60 as i64).wrapping_add(0_i64))]));
            l.v68 = ((l.v67 as i64) as i128);
            return Some(if (((l.v59 as i64).wrapping_add(0_i64)) <= ((l.v67 as i64).wrapping_add(0_i64))) { 47 } else { 48 });
        }
        47 => {
            l.v68 = ((l.v59 as i64) as i128);
            return Some(48);
        }
        48 => {
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), (l.v62 as i64)]));
            l.v69 = ((l.v68 as i64) as i128);
            return Some(if (((l.v61 as i64).wrapping_add(0_i64)) <= ((l.v68 as i64).wrapping_add(0_i64))) { 49 } else { 50 });
        }
        49 => {
            l.v69 = ((l.v61 as i64) as i128);
            return Some(50);
        }
        50 => {
            l.v16 = (_mm_cmpge_sd(&[(l.v69 as i64), 0_i64]) as i128);
            l.v70 = (_mm_and_pd(&[_mm_and_pd(&[_mm_cmpge_sd(&[(l.v69 as i64), (l.v65 as i64)]), (l.v65 as i64)]), (l.v16 as i64)]) as i128);
            return Some(if ((l.v70 as i64) != ((0.0_f64).to_bits() as i64)) { 51 } else { 56 });
        }
        51 => {
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            return Some(if ((l.v70 as i64) <= ((1.0_f64).to_bits() as i64)) { 52 } else { 55 });
        }
        52 => {
            l.v71 = l.v230;
            l.v72 = (l.v230.wrapping_add(2_i64));
            return Some(if (l.v72 == l.v230) { 53 } else { 54 });
        }
        53 => {
            l.v229 = ((l.v70 as i64) as i128);
            let _ = sub_1cb400(&[l.v230]);
            let _ = (((l.v70 as i64).wrapping_add(0_i64)), ((l.v229 as i64).wrapping_add(0_i64)));
            return Some(54);
        }
        54 => {
            l.v49 = (l.v71.wrapping_add(1_i64));
            l.v50 = (200_i64.wrapping_mul(l.v72));
            let _ = ((l.v49.wrapping_add(l.v50)), 0_i64);
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(32_i64)))), 1_i64);
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(36_i64)))), (l.v52 as i64));
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(40_i64)))), 2_i64);
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(184_i64)))), ((l.v70 as i64).wrapping_add(0_i64)));
            let _ = ((l.v49.wrapping_add((l.v50.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v71.wrapping_add(2_i64)), (l.v72.wrapping_add(1_i64)));
            l.v36 = (((l.v226 as i64).wrapping_add(0_i64)) as f64);
            l.v45 = (((l.v227 as i64).wrapping_add(0_i64)) as f64);
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (0_i64 != 0_i64) { 41 } else { 58 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = ((l.v45 as i64), 8_i64);
            let _ = ({ let _ = (0_i64, [((l.v223 as i64).wrapping_add(0_i64))]); 0_i64 });
            return Some(if ((l.v45 as i64) != ((l.v224 as i64).wrapping_add(0_i64))) { 39 } else { 60 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if ((l.v231 as i64) != ((0.0_f64).to_bits() as i64)) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[l.ptr]);
            return Some(64);
        }
        64 => {
            l.v12 = (((l.v225 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v221 as i64) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return None;
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(78);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v34 = (((((l.v243 as i64).wrapping_add(0_i64)) as u32) as i64) as i32);
            return Some(if (((((l.v243 as i64).wrapping_add(0_i64)) as u32) as i64) != 0_i64) { 71 } else { 74 });
        }
        71 => {
            l.v15 = (((((l.v15 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(72);
        }
        72 => {
            l.v35 = ((l.v15.wrapping_add(1_i64)) as u32);
            let _ = sub_100c3b0(&[l.dest]);
            l.v15 = (l.v35 as i64);
            return Some(if ((l.v34 as i64) != (l.v35 as i64)) { 72 } else { 73 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if ((l.v221 as i64) != 0_i64) { 75 } else { 77 });
        }
        75 => {
            return None;
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v73 = ({ let _ = ((l.v226 as i64).wrapping_add(0_i64)); ({ let _ = l.v15; ((l.v16 as i64).wrapping_add(0_i64)) }) });
            return Some(if (l.v73 != 0_i64) { 79 } else { 220 });
        }
        79 => {
            l.v74 = (l.v73.wrapping_add(64_i64));
            return Some(if (l.v74 != 0_i64) { 80 } else { 219 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part2(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v75 = (l.v73.wrapping_add(56_i64));
            l.v249 = (l.v75.wrapping_add((104_i64.wrapping_mul(l.v74))));
            l.v76 = 0_i64;
            return Some(81);
        }
        81 => {
            l.v226 = ((l.v234.wrapping_add(0_i64)) as i128);
            l.v224 = ((l.v234.wrapping_add(2_i64)) as i128);
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), (l.v75.wrapping_add(96_i64)));
            l.v229 = (_mm_loadh_ps(&[(l.v236 as i64)]) as i128);
            l.v239 = ((l.v234.wrapping_add(1_i64)) as u128);
            l.v79 = (0_i64 as i128);
            let _ = (((l.v79 as i64).wrapping_add(0_i64)), ({ let _d = (l.v237 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v227 = ((l.v79 as i64) as i128);
            let _ = (((l.v80 as i64).wrapping_add(0_i64)), sub_13a5080(&[((l.v223 as i64).wrapping_add(0_i64))]));
            l.v225 = ((l.v80 as i64) as i128);
            let _ = sub_13a4d40(&[((l.v223 as i64).wrapping_add(0_i64))]);
            l.v83 = l.v75;
            l.v84 = (l.v75.wrapping_add(152_i64));
            return Some(if (l.v84 != 0_i64) { 82 } else { 217 });
        }
        82 => {
            l.v250 = l.v76;
            let _ = (((l.v85 as i64).wrapping_add(1_i64)), ((l.v226 as i64).wrapping_add(1_i64)));
            let _ = (((l.v85 as i64).wrapping_add(0_i64)), (((l.v226 as i64).wrapping_add(0_i64)).wrapping_sub((l.v75.wrapping_add(64_i64)))));
            l.v86 = ((((l.v224 as i64).wrapping_add(0_i64)).wrapping_sub((l.v75.wrapping_add(80_i64)))) as f64);
            let _ = (((l.v87 as i64).wrapping_add(1_i64)), ((l.v225 as i64).wrapping_add(1_i64)));
            let _ = (((l.v87 as i64).wrapping_add(0_i64)), (((l.v225 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v85 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v88 as i64).wrapping_add(0_i64)), (((l.v82 as i64).wrapping_add(0_i64)).wrapping_mul((l.v86 as i64))));
            l.v89 = (_mm_div_pd(&[0_i64, (l.v229 as i64)]) as i128);
            l.v90 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v225 as i64), (l.v82 as i64)]), (l.v89 as i64)]) as i128);
            l.v91 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v85 as i64), (l.v89 as i64)]), _mm_unpacklo_pd(&[(l.v82 as i64), (l.v82 as i64)])]) as i128);
            let _ = (((l.v89 as i64).wrapping_add(0_i64)), (l.v86 as i64));
            l.v92 = (_mm_unpacklo_pd(&[(l.v75.wrapping_add(88_i64)), (l.v75.wrapping_add(88_i64))]) as i128);
            l.v93 = (_mm_div_pd(&[_mm_add_pd(&[_mm_mul_pd(&[(l.v89 as i64), _mm_unpacklo_pd(&[(l.v225 as i64), (l.v225 as i64)])]), (l.v91 as i64)]), (l.v92 as i64)]) as i128);
            l.v94 = (l.v83.wrapping_add(25_i64));
            let _ = (((l.v88 as i64).wrapping_add(1_i64)), (l.v75.wrapping_add(72_i64)));
            l.v95 = ((l.v83.wrapping_add(26_i64)) as u64);
            l.v96 = (_mm_div_pd(&[_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v87 as i64), (l.v239 as i64)]), (l.v88 as i64)]), (l.v92 as i64)]) as i128);
            l.v97 = (_mm_div_pd(&[_mm_unpacklo_pd(&[_mm_sub_pd(&[(l.v90 as i64), _mm_unpackhi_pd(&[(l.v90 as i64), (l.v90 as i64)])]), (l.v227 as i64)]), (l.v92 as i64)]) as i128);
            l.v98 = (l.v83.wrapping_add(18_i64));
            l.v99 = (l.v98.wrapping_add((16_i64.wrapping_mul(l.v84))));
            l.v256 = (_mm_shuffle_pd(&[(l.v96 as i64), (l.v96 as i64), 1_i64]) as i128);
            l.v255 = (_mm_unpacklo_pd(&[(l.v93 as i64), (l.v93 as i64)]) as i128);
            l.v259 = ((l.v96 as i64) as i128);
            l.v254 = (_mm_unpackhi_pd(&[(l.v96 as i64), (l.v96 as i64)]) as i128);
            l.v253 = (_mm_shuffle_pd(&[(l.v97 as i64), (l.v97 as i64), 1_i64]) as i128);
            l.v257 = ((l.v97 as i64) as i128);
            l.v252 = (_mm_unpackhi_pd(&[(l.v97 as i64), (l.v97 as i64)]) as i128);
            l.v251 = (((l.v93 as i64).wrapping_add(0_i64)) as f64);
            l.v258 = (_mm_unpackhi_pd(&[(l.v93 as i64), (l.v93 as i64)]) as i128);
            l.v100 = (0_i64 as f64);
            return Some(83);
        }
        83 => {
            return Some(if (2_i64 != 0_i64) { 84 } else { 207 });
        }
        84 => {
            l.v101 = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(if ((l.v100 as i64) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            l.v101 = (_mm_loadl_epi64(&[(l.v228 as i64)]) as i128);
            return Some(86);
        }
        86 => {
            l.v260 = (_mm_move_epi64(&[(l.v101 as i64)]) as i128);
            return Some(87);
        }
        87 => {
            return Some(if true { 88 } else { 98 });
        }
        88 => {
            l.v102 = l.v98;
            l.v98 = (l.v98 as i64).wrapping_add(16_i64);
            l.v103 = ((l.v102.wrapping_add(9_i64)) as u64);
            return Some(if ((l.v103 as i64) < (l.v95 as i64)) { 89 } else { 93 });
        }
        89 => {
            l.v104 = ((l.v103 as i64).wrapping_shl((7_i64 as u32)));
            l.v129 = ((l.v94.wrapping_add((l.v104.wrapping_add(80_i64)))) as i128);
            l.v105 = ((l.v94.wrapping_add((l.v104.wrapping_add(16_i64)))) as i128);
            l.v106 = ((l.v94.wrapping_add((l.v104.wrapping_add(48_i64)))) as i128);
            l.v107 = ((l.v94.wrapping_add((l.v104.wrapping_add(32_i64)))) as i128);
            l.v108 = ((l.v94.wrapping_add(l.v104)) as i128);
            l.v109 = ((l.v94.wrapping_add((l.v104.wrapping_add(56_i64)))) as i128);
            l.v110 = ((l.v94.wrapping_add((l.v104.wrapping_add(40_i64)))) as f64);
            l.v111 = ((l.v94.wrapping_add((l.v104.wrapping_add(24_i64)))) as f64);
            l.v112 = ((l.v94.wrapping_add((l.v104.wrapping_add(8_i64)))) as f64);
            l.v113 = ((l.v94.wrapping_add((l.v104.wrapping_add(64_i64)))) as i128);
            l.v114 = ((l.v113 as i64) as i128);
            let _ = (((l.v115 as i64).wrapping_add(1_i64)), ((l.v108 as i64).wrapping_add(1_i64)));
            let _ = (((l.v115 as i64).wrapping_add(0_i64)), ((((l.v108 as i64).wrapping_add(0_i64)).wrapping_mul((l.v110 as i64))).wrapping_sub(((l.v112 as i64).wrapping_mul(((l.v107 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v116 as i64).wrapping_add(1_i64)), ((l.v108 as i64).wrapping_add(1_i64)));
            let _ = (((l.v116 as i64).wrapping_add(0_i64)), ((((l.v108 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v106 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.v94.wrapping_add((l.v104.wrapping_add(16_i64)))).wrapping_mul(((l.v107 as i64).wrapping_add(0_i64)))))));
            l.v239 = ((l.v108 as i64) as u128);
            l.v117 = ((((l.v105 as i64).wrapping_add(0_i64)).wrapping_mul((l.v110 as i64))) as f64);
            l.v227 = ((l.v105 as i64) as i128);
            l.v118 = (_mm_unpacklo_pd(&[(l.v105 as i64), (l.v113 as i64)]) as i128);
            let _ = (((l.v113 as i64).wrapping_add(0_i64)), (l.v111 as i64));
            l.v243 = ((l.v107 as i64) as i128);
            let _ = (((l.v108 as i64).wrapping_add(0_i64)), ((((l.v108 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v109 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.v111 as i64).wrapping_mul(((l.v107 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v107 as i64).wrapping_add(0_i64)), (((l.v112 as i64).wrapping_mul(((l.v106 as i64).wrapping_add(0_i64)))).wrapping_sub((l.v117 as i64))));
            l.v119 = ((l.v94.wrapping_add((l.v104.wrapping_add(112_i64)))) as i128);
            l.v120 = (_mm_shuffle_pd(&[(l.v114 as i64), (l.v114 as i64), 1_i64]) as i128);
            l.v121 = ((((l.v112 as i64).wrapping_mul(((l.v109 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.v110 as i64).wrapping_mul((l.v111 as i64))))) as f64);
            l.v122 = ((l.v94.wrapping_add((l.v104.wrapping_add(96_i64)))) as i128);
            l.v123 = (_mm_sub_pd(&[_mm_mul_pd(&[_mm_shuffle_pd(&[(l.v109 as i64), (l.v122 as i64), 2_i64]), (l.v118 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v106 as i64), (l.v122 as i64)]), (l.v113 as i64)])]) as i128);
            l.v124 = (_mm_sub_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v119 as i64), (l.v119 as i64)]), (l.v120 as i64)]), _mm_mul_pd(&[_mm_shuffle_pd(&[(l.v122 as i64), (l.v122 as i64), 1_i64]), _mm_unpacklo_pd(&[(l.v129 as i64), (l.v129 as i64)])])]) as i128);
            l.v125 = ((l.v94.wrapping_add((l.v104.wrapping_add(120_i64)))) as i128);
            l.v126 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v125 as i64), (l.v125 as i64)]), (l.v120 as i64)]) as i128);
            l.v127 = ((l.v94.wrapping_add((l.v104.wrapping_add(88_i64)))) as i128);
            l.v128 = (_mm_sub_pd(&[(l.v126 as i64), _mm_mul_pd(&[_mm_shuffle_pd(&[(l.v122 as i64), (l.v127 as i64), 1_i64]), (l.v127 as i64)])]) as i128);
            l.v224 = ((l.v119 as i64) as i128);
            let _ = (((l.v129 as i64).wrapping_add(0_i64)), ((((l.v129 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v125 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v127 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v119 as i64).wrapping_add(0_i64)))))));
            l.v226 = ((l.v116 as i64) as i128);
            l.v229 = ((l.v108 as i64) as i128);
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), ((l.v107 as i64).wrapping_add(0_i64)));
            l.v130 = (_mm_unpackhi_pd(&[(l.v123 as i64), (l.v123 as i64)]) as i128);
            l.v131 = (((((l.v123 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v130 as i64).wrapping_add(0_i64)))).wrapping_add((((_mm_unpackhi_pd(&[(l.v128 as i64), (l.v128 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v107 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v108 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v124 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v115 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v129 as i64).wrapping_add(0_i64)))).wrapping_sub(((((l.v116 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v128 as i64).wrapping_add(0_i64)))).wrapping_sub(((_mm_unpackhi_pd(&[(l.v124 as i64), (l.v124 as i64)]).wrapping_add(0_i64)).wrapping_mul((l.v121 as i64))))))))))))) as f64);
            return Some(if ((l.v131 as i64) != ((0.0_f64).to_bits() as i64)) { 90 } else { 92 });
        }
        90 => {
            return Some(98);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(if (l.v98 == l.v99) { 95 } else { 97 });
        }
        95 => {
            return Some(208);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(87);
        }
        98 => {
            l.v223 = ((l.v125 as i64) as i128);
            l.v261 = ((l.v122 as i64) as i128);
            l.v132 = (0_i64 as i128);
            let _ = (((l.v132 as i64).wrapping_add(0_i64)), ({ let _d = (l.v131 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            let _ = (((l.v133 as i64).wrapping_add(1_i64)), ((l.v243 as i64).wrapping_add(1_i64)));
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), (l.v239 as i64));
            l.v247 = ((l.v133 as i64) as i128);
            l.v134 = (_mm_unpacklo_pd(&[(l.v129 as i64), (l.v129 as i64)]) as i128);
            l.v135 = (_mm_unpacklo_pd(&[(l.v227 as i64), (l.v106 as i64)]) as i128);
            l.v241 = ((l.v115 as i64) as i128);
            l.v136 = (_mm_shuffle_pd(&[(l.v128 as i64), (l.v128 as i64), 1_i64]) as i128);
            let _ = (l.v240, _mm_shuffle_pd(&[(l.v124 as i64), (l.v124 as i64), 1_i64]));
            l.v238 = ((l.v130 as i64) as i128);
            l.v227 = (_mm_unpackhi_pd(&[(l.v227 as i64), (l.v106 as i64)]) as i128);
            l.v137 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v227 as i64), l.v240]), _mm_sub_pd(&[_mm_mul_pd(&[(l.v133 as i64), (l.v134 as i64)]), _mm_mul_pd(&[(l.v135 as i64), (l.v136 as i64)])])]) as i128);
            l.v138 = (_mm_shuffle_pd(&[(l.v239 as i64), (l.v243 as i64), 1_i64]) as i128);
            l.v139 = (_mm_sub_pd(&[_mm_sub_pd(&[_mm_mul_pd(&[(l.v135 as i64), (l.v128 as i64)]), _mm_mul_pd(&[(l.v134 as i64), (l.v138 as i64)])]), _mm_mul_pd(&[(l.v227 as i64), (l.v124 as i64)])]) as i128);
            l.v140 = ((_mm_unpackhi_pd(&[(l.v122 as i64), (l.v122 as i64)]).wrapping_add(0_i64)) as f64);
            l.v141 = (_mm_sub_pd(&[_mm_mul_pd(&[(l.v136 as i64), (l.v138 as i64)]), _mm_mul_pd(&[(l.v128 as i64), (l.v133 as i64)])]) as i128);
            let _ = (((l.v142 as i64).wrapping_add(1_i64)), ((l.v223 as i64).wrapping_add(1_i64)));
            l.v143 = (_mm_sub_pd(&[_mm_mul_pd(&[(l.v133 as i64), (l.v124 as i64)]), _mm_mul_pd(&[(l.v138 as i64), l.v240])]) as i128);
            l.v144 = (_mm_mul_pd(&[(l.v227 as i64), (l.v238 as i64)]) as i128);
            l.v145 = (_mm_mul_pd(&[(l.v135 as i64), (l.v238 as i64)]) as i128);
            let _ = (((l.v134 as i64).wrapping_add(0_i64)), (((((l.v225 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v223 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v123 as i64).wrapping_add(0_i64)).wrapping_mul((l.v140 as i64))).wrapping_sub(((l.v121 as i64).wrapping_mul(((l.v224 as i64).wrapping_add(0_i64)))))))).wrapping_mul(((l.v132 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), ((((l.v229 as i64).wrapping_mul(((l.v224 as i64).wrapping_add(0_i64)))).wrapping_sub(((((l.v123 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v122 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v226 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v223 as i64).wrapping_add(0_i64)))))))).wrapping_mul(((l.v132 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v142 as i64).wrapping_add(0_i64)), (((((l.v223 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v241 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v121 as i64).wrapping_mul(((l.v122 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.v229 as i64).wrapping_mul((l.v140 as i64))))))).wrapping_mul(((l.v132 as i64).wrapping_add(0_i64)))));
            l.v223 = ((l.v142 as i64) as i128);
            let _ = (((l.v146 as i64).wrapping_add(1_i64)), ((l.v142 as i64).wrapping_add(1_i64)));
            let _ = (((l.v146 as i64).wrapping_add(0_i64)), ((((l.v142 as i64).wrapping_add(0_i64)).wrapping_mul((l.v251 as i64))).wrapping_add(((((l.v133 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v254 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v134 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v259 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v140 as i64).wrapping_mul(((l.v226 as i64).wrapping_add(0_i64)))).wrapping_sub(((((l.v225 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v122 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v241 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v224 as i64).wrapping_add(0_i64)))))))).wrapping_mul(((l.v132 as i64).wrapping_add(0_i64)))))))))));
            l.v147 = (_mm_unpacklo_pd(&[(l.v132 as i64), (l.v132 as i64)]) as i128);
            l.v148 = (_mm_mul_pd(&[(l.v139 as i64), (l.v147 as i64)]) as i128);
            l.v149 = (_mm_mul_pd(&[(l.v137 as i64), (l.v147 as i64)]) as i128);
            l.v150 = (_mm_mul_pd(&[_mm_shuffle_pd(&[_mm_sub_pd(&[(l.v141 as i64), (l.v144 as i64)]), _mm_add_pd(&[(l.v141 as i64), (l.v144 as i64)]), 2_i64]), (l.v147 as i64)]) as i128);
            l.v151 = (_mm_mul_pd(&[_mm_shuffle_pd(&[_mm_add_pd(&[(l.v145 as i64), (l.v143 as i64)]), _mm_sub_pd(&[(l.v143 as i64), (l.v145 as i64)]), 2_i64]), (l.v147 as i64)]) as i128);
            let _ = (((l.v153 as i64).wrapping_add(1_i64)), ((l.v142 as i64).wrapping_add(1_i64)));
            l.v152 = (_mm_add_pd(&[_mm_add_pd(&[_mm_mul_pd(&[(l.v150 as i64), (l.v255 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(l.v149 as i64), (l.v256 as i64)]), _mm_mul_pd(&[(l.v148 as i64), (l.v259 as i64)])])]), (l.v151 as i64)]) as i128);
            let _ = (l.v244, _mm_shuffle_pd(&[(l.v152 as i64), (l.v152 as i64), 1_i64]));
            let _ = (((l.v153 as i64).wrapping_add(0_i64)), ((((l.v142 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v258 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v133 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v252 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v134 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v257 as i64).wrapping_add(0_i64)))))))));
            let _ = ((l.v244.wrapping_add(2_i64)), ((l.v146 as i64).wrapping_add(0_i64)));
            l.v154 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v150 as i64), (l.v258 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(l.v149 as i64), (l.v253 as i64)]), _mm_mul_pd(&[(l.v148 as i64), (l.v257 as i64)])])]) as i128);
            l.v245 = (_mm_shuffle_pd(&[(l.v154 as i64), (l.v154 as i64), 1_i64]) as i128);
            l.v246 = (((l.v153 as i64).wrapping_add(0_i64)) as f64);
            l.v155 = (((0.0_f64).to_bits() as i64) as f64);
            l.v156 = (0_i64 as u64);
            l.v157 = ((l.v260 as i64) as i128);
            return Some(99);
        }
        99 => {
            l.v158 = 3_i64;
            return Some(if ((l.v156 as i64) >= 4_i64) { 100 } else { 101 });
        }
        100 => {
            l.v158 = (l.v156 as i64);
            return Some(101);
        }
        101 => {
            l.v159 = ((l.v156 as i64) as u64);
            return Some(102);
        }
        102 => {
            return Some(if (l.v158 != (l.v159 as i64)) { 103 } else { 116 });
        }
        103 => {
            l.v156 = (((l.v159 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (fabs(&[((l.v245 as i64).wrapping_add((l.v159 as i64)))]) >= ((1.0e-12_f64).to_bits() as i64)) { 104 } else { 109 });
        }
        104 => {
            let _ = (((l.v161 as i64).wrapping_add(0_i64)), (l.v102.wrapping_add(((l.v156 as i64).wrapping_add(9_i64)))));
            let _ = (((l.v161 as i64).wrapping_add(1_i64)), (l.v102.wrapping_add(((l.v156 as i64).wrapping_add(12_i64)))));
            l.v162 = (_mm_div_pd(&[_mm_sub_pd(&[(l.v161 as i64), _mm_unpacklo_pd(&[(l.v244.wrapping_add((l.v159 as i64))), (l.v244.wrapping_add((l.v159 as i64)))])]), _mm_unpacklo_pd(&[((l.v245 as i64).wrapping_add((l.v159 as i64))), ((l.v245 as i64).wrapping_add((l.v159 as i64)))])]) as i128);
            l.v163 = (_mm_srai_epi32(&[({ let _ = (0_i64, [({ let _ = _mm_cvtsi32_si128(&[(if (((l.v162 as i64).wrapping_add(0_i64)) > 0_i64) { 1_i64 } else { 0_i64 }), (0_i64.wrapping_add(0_i64))]); 0_i64 })]); 0_i64 }), 0_i64]) as i128);
            l.v164 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v163 as i64), _mm_shuffle_pd(&[(l.v162 as i64), (l.v162 as i64), 1_i64])]), _mm_and_pd(&[(l.v162 as i64), (l.v163 as i64)])]) as i128);
            let _ = (((l.v162 as i64).wrapping_add(1_i64)), ((l.v164 as i64).wrapping_add(1_i64)));
            let _ = (((l.v162 as i64).wrapping_add(0_i64)), ((l.v157 as i64).wrapping_add(0_i64)));
            let _ = (((l.v165 as i64).wrapping_add(1_i64)), ((l.v157 as i64).wrapping_add(1_i64)));
            let _ = (((l.v165 as i64).wrapping_add(0_i64)), ((l.v164 as i64).wrapping_add(0_i64)));
            l.v166 = (_mm_cmplt_pd(&[(l.v165 as i64), (l.v162 as i64)]) as i128);
            l.v167 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v166 as i64), (l.v157 as i64)]), _mm_and_pd(&[(l.v164 as i64), (l.v166 as i64)])]) as i128);
            l.v155 = (_mm_shuffle_epi32(&[(l.v167 as i64), 238_i64]) as f64);
            l.v157 = ((l.v167 as i64) as i128);
            return Some(if ((l.v155 as i64) <= (l.v167 as i64)) { 105 } else { 107 });
        }
        105 => {
            return Some(99);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(94);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v160 = ((l.v244.wrapping_add((l.v159 as i64))) as f64);
            return Some(if ((l.v102.wrapping_add(((l.v156 as i64).wrapping_add(9_i64)))) <= (l.v160 as i64)) { 110 } else { 114 });
        }
        110 => {
            l.v159 = (l.v159 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v160 as i64) <= (l.v102.wrapping_add(((l.v156 as i64).wrapping_add(12_i64))))) { 111 } else { 113 });
        }
        111 => {
            return Some(102);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(94);
        }
        115 => {
            return Some(102);
        }
        116 => {
            return Some(if ((l.v155 as i64) < ((0.0_f64).to_bits() as i64)) { 117 } else { 119 });
        }
        117 => {
            return Some(94);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v168 = (l.v102.wrapping_add(7_i64));
            let _ = ((l.v169 as i64), (l.v168.wrapping_add((8_i64.wrapping_mul((l.v102.wrapping_add(8_i64)))))));
            l.v170 = (_mm_unpackhi_pd(&[(l.v152 as i64), (l.v152 as i64)]) as i128);
            l.v171 = (_mm_unpackhi_pd(&[(l.v154 as i64), (l.v154 as i64)]) as i128);
            l.v248 = l.v75;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part3(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if true { 121 } else { 202 });
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v172 = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(if ((l.v100 as i64) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            l.v172 = (_mm_loadl_epi64(&[(l.v228 as i64)]) as i128);
            return Some(124);
        }
        124 => {
            l.v173 = (_mm_move_epi64(&[(l.v172 as i64)]) as i128);
            return Some(125);
        }
        125 => {
            return Some(if (l.v168 == (l.v169 as i64)) { 126 } else { 128 });
        }
        126 => {
            return Some(202);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v174 = l.v168;
            l.v168 = (l.v168 as i64).wrapping_add(8_i64);
            l.v175 = (((0.0_f64).to_bits() as i64) as f64);
            l.v176 = (0_i64 as u64);
            l.v177 = ((l.v173 as i64) as i128);
            return Some(129);
        }
        129 => {
            l.v178 = 3_i64;
            return Some(if ((l.v176 as i64) >= 4_i64) { 130 } else { 131 });
        }
        130 => {
            l.v178 = (l.v176 as i64);
            return Some(131);
        }
        131 => {
            l.v179 = ((l.v176 as i64) as u64);
            return Some(132);
        }
        132 => {
            return Some(if (l.v178 != (l.v179 as i64)) { 133 } else { 146 });
        }
        133 => {
            l.v176 = (((l.v179 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (fabs(&[((l.v245 as i64).wrapping_add((l.v179 as i64)))]) >= ((1.0e-12_f64).to_bits() as i64)) { 134 } else { 139 });
        }
        134 => {
            let _ = (((l.v181 as i64).wrapping_add(0_i64)), (l.v174.wrapping_add(((l.v176 as i64).wrapping_add(1_i64)))));
            let _ = (((l.v181 as i64).wrapping_add(1_i64)), (l.v174.wrapping_add(((l.v176 as i64).wrapping_add(4_i64)))));
            l.v182 = (_mm_div_pd(&[_mm_sub_pd(&[(l.v181 as i64), _mm_unpacklo_pd(&[(l.v244.wrapping_add((l.v179 as i64))), (l.v244.wrapping_add((l.v179 as i64)))])]), _mm_unpacklo_pd(&[((l.v245 as i64).wrapping_add((l.v179 as i64))), ((l.v245 as i64).wrapping_add((l.v179 as i64)))])]) as i128);
            l.v183 = (_mm_srai_epi32(&[({ let _ = (0_i64, [({ let _ = _mm_cvtsi32_si128(&[(if (((l.v182 as i64).wrapping_add(0_i64)) > 0_i64) { 1_i64 } else { 0_i64 }), (0_i64.wrapping_add(0_i64))]); 0_i64 })]); 0_i64 }), 0_i64]) as i128);
            l.v184 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v183 as i64), _mm_shuffle_pd(&[(l.v182 as i64), (l.v182 as i64), 1_i64])]), _mm_and_pd(&[(l.v182 as i64), (l.v183 as i64)])]) as i128);
            let _ = (((l.v182 as i64).wrapping_add(1_i64)), ((l.v184 as i64).wrapping_add(1_i64)));
            let _ = (((l.v182 as i64).wrapping_add(0_i64)), ((l.v177 as i64).wrapping_add(0_i64)));
            let _ = (((l.v185 as i64).wrapping_add(1_i64)), ((l.v177 as i64).wrapping_add(1_i64)));
            let _ = (((l.v185 as i64).wrapping_add(0_i64)), ((l.v184 as i64).wrapping_add(0_i64)));
            l.v186 = (_mm_cmplt_pd(&[(l.v185 as i64), (l.v182 as i64)]) as i128);
            l.v187 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v186 as i64), (l.v177 as i64)]), _mm_and_pd(&[(l.v184 as i64), (l.v186 as i64)])]) as i128);
            l.v175 = (_mm_shuffle_epi32(&[(l.v187 as i64), 238_i64]) as f64);
            l.v177 = ((l.v187 as i64) as i128);
            return Some(if ((l.v175 as i64) <= (l.v187 as i64)) { 135 } else { 137 });
        }
        135 => {
            return Some(129);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(125);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v180 = ((l.v244.wrapping_add((l.v179 as i64))) as f64);
            return Some(if ((l.v174.wrapping_add(((l.v176 as i64).wrapping_add(1_i64)))) <= (l.v180 as i64)) { 140 } else { 144 });
        }
        140 => {
            l.v179 = (l.v179 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v180 as i64) <= (l.v174.wrapping_add(((l.v176 as i64).wrapping_add(4_i64))))) { 141 } else { 143 });
        }
        141 => {
            return Some(132);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(125);
        }
        145 => {
            return Some(132);
        }
        146 => {
            return Some(if ((l.v175 as i64) < ((0.0_f64).to_bits() as i64)) { 147 } else { 149 });
        }
        147 => {
            return Some(125);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v188 = (l.v174 as f64);
            l.v189 = ((l.v174.wrapping_add(1_i64)) as u64);
            return Some(if (l.v174 >= (l.v189 as i64)) { 150 } else { 152 });
        }
        150 => {
            return Some(125);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v229 = ((l.v154 as i64) as i128);
            l.v227 = ((l.v146 as i64) as i128);
            l.v226 = ((l.v152 as i64) as i128);
            l.v224 = ((l.v170 as i64) as i128);
            l.v225 = ((l.v171 as i64) as i128);
            return Some(153);
        }
        153 => {
            l.v190 = (l.v102.wrapping_add(4_i64));
            l.v191 = ((l.v102.wrapping_add(5_i64)) as u64);
            return Some(154);
        }
        154 => {
            return Some(if true { 155 } else { 193 });
        }
        155 => {
            l.v192 = ((l.v188 as i64).wrapping_add(3_i64));
            return Some(if (((l.v188 as i64).wrapping_add(3_i64)) >= (l.v191 as i64)) { 156 } else { 158 });
        }
        156 => {
            return Some(160);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(if ((l.v188 as i64) >= (l.v191 as i64)) { 159 } else { 161 });
        }
        159 => {
            l.v192 = (l.v188 as i64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part4(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_172658(&[l.v192, (l.v191 as i64), 0_i64]);
            return Some(161);
        }
        161 => {
            l.v192 = ((l.v188 as i64).wrapping_add(4_i64));
            return Some(if (((l.v188 as i64).wrapping_add(4_i64)) >= (l.v191 as i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(160);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v192 = ((l.v188 as i64).wrapping_add(1_i64));
            return Some(if (((l.v188 as i64).wrapping_add(1_i64)) >= (l.v191 as i64)) { 165 } else { 167 });
        }
        165 => {
            return Some(160);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v192 = ((l.v188 as i64).wrapping_add(5_i64));
            return Some(if (((l.v188 as i64).wrapping_add(5_i64)) >= (l.v191 as i64)) { 168 } else { 170 });
        }
        168 => {
            return Some(160);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v192 = ((l.v188 as i64).wrapping_add(2_i64));
            return Some(if (((l.v188 as i64).wrapping_add(2_i64)) >= (l.v191 as i64)) { 171 } else { 173 });
        }
        171 => {
            return Some(160);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v192 = ((l.v188 as i64).wrapping_add(6_i64));
            return Some(if (((l.v188 as i64).wrapping_add(6_i64)) >= (l.v191 as i64)) { 174 } else { 176 });
        }
        174 => {
            return Some(160);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v192 = ((l.v188 as i64).wrapping_add(7_i64));
            return Some(if (((l.v188 as i64).wrapping_add(7_i64)) >= (l.v191 as i64)) { 177 } else { 179 });
        }
        177 => {
            return Some(160);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v192 = ((l.v188 as i64).wrapping_add(8_i64));
            return Some(if (((l.v188 as i64).wrapping_add(8_i64)) >= (l.v191 as i64)) { 180 } else { 182 });
        }
        180 => {
            return Some(160);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v193 = ((l.v190.wrapping_add((4_i64.wrapping_mul((l.v188 as i64))))) as f64);
            l.v194 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(12_i64)))).wrapping_sub((l.v193 as i64))) as f64);
            l.v195 = ((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(4_i64)))) as f64);
            l.v196 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(16_i64)))).wrapping_sub((l.v195 as i64))) as f64);
            l.v197 = ((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(8_i64)))) as f64);
            l.v198 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(20_i64)))).wrapping_sub((l.v197 as i64))) as f64);
            l.v199 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(24_i64)))).wrapping_sub((l.v193 as i64))) as f64);
            l.v200 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(28_i64)))).wrapping_sub((l.v195 as i64))) as f64);
            l.v201 = (((l.v190.wrapping_add(((4_i64.wrapping_mul((l.v188 as i64))).wrapping_add(32_i64)))).wrapping_sub((l.v197 as i64))) as f64);
            l.v202 = (((((l.v154 as i64).wrapping_add(0_i64)).wrapping_mul((l.v201 as i64))).wrapping_sub((((l.v153 as i64).wrapping_add(0_i64)).wrapping_mul((l.v200 as i64))))) as f64);
            l.v203 = (((((l.v153 as i64).wrapping_add(0_i64)).wrapping_mul((l.v199 as i64))).wrapping_sub((((l.v171 as i64).wrapping_add(0_i64)).wrapping_mul((l.v201 as i64))))) as f64);
            l.v204 = (((((l.v171 as i64).wrapping_add(0_i64)).wrapping_mul((l.v200 as i64))).wrapping_sub((((l.v154 as i64).wrapping_add(0_i64)).wrapping_mul((l.v199 as i64))))) as f64);
            l.v205 = ((((l.v198 as i64).wrapping_mul((l.v204 as i64))).wrapping_add((((l.v196 as i64).wrapping_mul((l.v203 as i64))).wrapping_add(((l.v194 as i64).wrapping_mul((l.v202 as i64))))))) as f64);
            let _ = ((l.v188 as i64), 9_i64);
            l.v154 = ((l.v229 as i64) as i128);
            return Some(if (fabs(&[(l.v205 as i64)]) >= ((1.0e-12_f64).to_bits() as i64)) { 183 } else { 189 });
        }
        183 => {
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), (l.v199 as i64));
            l.v206 = ((((l.v224 as i64).wrapping_add(0_i64)).wrapping_sub((l.v193 as i64))) as f64);
            l.v207 = ((((l.v226 as i64).wrapping_add(0_i64)).wrapping_sub((l.v195 as i64))) as f64);
            l.v208 = ((((l.v227 as i64).wrapping_add(0_i64)).wrapping_sub((l.v197 as i64))) as f64);
            l.v209 = (({ let _d = (l.v205 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v210 = (((((l.v204 as i64).wrapping_mul((((l.v227 as i64).wrapping_add(0_i64)).wrapping_sub((l.v197 as i64))))).wrapping_add((((l.v203 as i64).wrapping_mul((l.v207 as i64))).wrapping_add(((l.v202 as i64).wrapping_mul((l.v206 as i64))))))).wrapping_mul(({ let _d = (l.v205 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))) as f64);
            return Some(if (((l.v210 as i64) >= ((0.0_f64).to_bits() as i64)) && ((l.v210 as i64) <= ((1.0_f64).to_bits() as i64))) { 184 } else { 188 });
        }
        184 => {
            l.v211 = ((((l.v207 as i64).wrapping_mul((l.v198 as i64))).wrapping_sub(((l.v196 as i64).wrapping_mul((l.v208 as i64))))) as f64);
            l.v212 = ((((l.v208 as i64).wrapping_mul((l.v194 as i64))).wrapping_sub(((l.v198 as i64).wrapping_mul((l.v206 as i64))))) as f64);
            l.v213 = ((((l.v206 as i64).wrapping_mul((l.v196 as i64))).wrapping_sub(((l.v194 as i64).wrapping_mul((l.v207 as i64))))) as f64);
            l.v214 = ((((((l.v153 as i64).wrapping_add(0_i64)).wrapping_mul((l.v213 as i64))).wrapping_add((((l.v229 as i64).wrapping_mul((l.v212 as i64))).wrapping_add((((l.v225 as i64).wrapping_add(0_i64)).wrapping_mul((l.v211 as i64))))))).wrapping_mul((l.v209 as i64))) as f64);
            return Some(if (((l.v214 as i64) >= ((0.0_f64).to_bits() as i64)) && (((l.v210 as i64).wrapping_add((l.v214 as i64))) <= ((1.0_f64).to_bits() as i64))) { 185 } else { 187 });
        }
        185 => {
            return Some(193);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v146 = ((l.v227 as i64) as i128);
            l.v152 = ((l.v226 as i64) as i128);
            l.v170 = ((l.v224 as i64) as i128);
            l.v171 = ((l.v225 as i64) as i128);
            return Some(if ((l.v188 as i64) >= (l.v189 as i64)) { 190 } else { 192 });
        }
        190 => {
            return Some(122);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(154);
        }
        193 => {
            l.v215 = (((((l.v213 as i64).wrapping_mul((l.v201 as i64))).wrapping_add((((l.v212 as i64).wrapping_mul((l.v200 as i64))).wrapping_add(((l.v211 as i64).wrapping_mul(((l.v223 as i64).wrapping_add(0_i64)))))))).wrapping_mul((l.v209 as i64))) as f64);
            return Some(if ((l.v215 as i64) < ((0.0_f64).to_bits() as i64)) { 194 } else { 195 });
        }
        194 => {
            l.v146 = ((l.v227 as i64) as i128);
            l.v152 = ((l.v226 as i64) as i128);
            l.v170 = ((l.v224 as i64) as i128);
            l.v171 = ((l.v225 as i64) as i128);
            return Some(200);
        }
        195 => {
            l.v146 = ((l.v227 as i64) as i128);
            l.v152 = ((l.v226 as i64) as i128);
            l.v170 = ((l.v224 as i64) as i128);
            l.v171 = ((l.v225 as i64) as i128);
            return Some(if (((l.v215 as i64) <= ((1.0_f64).to_bits() as i64)) && (((l.v100 as i64) == 0_i64) || ((l.v228 as i64) > (l.v215 as i64)))) { 196 } else { 199 });
        }
        196 => {
            let _ = (((l.v243 as i64).wrapping_add(0_i64)), (l.v188 as i64));
            let _ = ((l.v239 as i64), (l.v169 as i64));
            l.v223 = ((l.v153 as i64) as i128);
            let _ = ((l.v240.wrapping_add(0_i64)), l.v81);
            let _ = (((l.v238 as i64).wrapping_add(0_i64)), fmax(&[(l.v215 as i64), ((0.0001_f64).to_bits() as i64)]));
            l.v216 = (l.v102.wrapping_add(1_i64));
            l.v217 = (l.v102.wrapping_add(2_i64));
            let _ = (((l.v241 as i64).wrapping_add(0_i64)), (l.v100 as i64));
            let _ = sub_30da80(&[(l.v231 as i64), l.v216, l.v217]);
            l.v100 = ((l.v231 as i64) as f64);
            l.v81 = l.ptr;
            return Some(if ((((l.v241 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) <= -3_i64) { 197 } else { 198 });
        }
        197 => {
            l.v218 = (l.v240.wrapping_add(0_i64));
            let _ = (((l.v241 as i64).wrapping_add(0_i64)), (l.v231 as i64));
            let _ = ((l.v240.wrapping_add(0_i64)), l.ptr);
            let _ = free(&[l.v218]);
            l.v81 = (l.v240.wrapping_add(0_i64));
            l.v100 = (((l.v241 as i64).wrapping_add(0_i64)) as f64);
            return Some(198);
        }
        198 => {
            l.v228 = (((l.v238 as i64).wrapping_add(0_i64)) as f64);
            l.v153 = ((l.v223 as i64) as i128);
            l.v154 = ((l.v229 as i64) as i128);
            l.v146 = ((l.v227 as i64) as i128);
            l.v152 = ((l.v226 as i64) as i128);
            l.v169 = ((l.v239 as i64) as f64);
            l.v168 = (l.v174.wrapping_add(8_i64));
            l.v170 = ((l.v224 as i64) as i128);
            l.v171 = ((l.v225 as i64) as i128);
            l.v188 = (((l.v243 as i64).wrapping_add(0_i64)) as f64);
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x100aa70 | source=crates/kr-sim/src/game/actions.rs:875 | blocks=200..221
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_100aa70_part5(l: &mut Locals100AA70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v189 = ((l.v174.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v188 as i64) < (l.v189 as i64)) { 153 } else { 201 });
        }
        201 => {
            return Some(120);
        }
        202 => {
            l.v75 = l.v248;
            return Some(if (l.v98 != l.v99) { 203 } else { 205 });
        }
        203 => {
            return Some(83);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(207);
        }
        206 => {
            return Some(83);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v219 = l.v230;
            l.v76 = l.v250;
            return Some(if ((l.v100 as i64) != 0_i64) { 209 } else { 216 });
        }
        209 => {
            return Some(if ((l.v100 as i64) != ((0.0_f64).to_bits() as i64)) { 210 } else { 211 });
        }
        210 => {
            let _ = free(&[l.v81]);
            return Some(211);
        }
        211 => {
            return Some(if (((l.v228 as i64) != ((0.0_f64).to_bits() as i64)) && ((l.v228 as i64) <= ((1.0_f64).to_bits() as i64))) { 212 } else { 215 });
        }
        212 => {
            l.v220 = (l.v219.wrapping_add(2_i64));
            return Some(if (l.v220 == l.v219) { 213 } else { 214 });
        }
        213 => {
            let _ = sub_1cb400(&[l.v219]);
            return Some(214);
        }
        214 => {
            l.v77 = (l.v219.wrapping_add(1_i64));
            l.v78 = (200_i64.wrapping_mul(l.v220));
            let _ = ((l.v77.wrapping_add(l.v78)), 0_i64);
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(16_i64)))), 1_i64);
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(24_i64)))), l.v76);
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(40_i64)))), 2_i64);
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(184_i64)))), (l.v228 as i64));
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v219.wrapping_add(2_i64)), (l.v220.wrapping_add(1_i64)));
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v75 = (l.v75 as i64).wrapping_add(104_i64);
            l.v76 = (l.v76 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v75 != l.v249) { 81 } else { 218 });
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x100aa70 | size=6455B | source=crates/kr-sim/src/game/actions.rs:875
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:679 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_100aa70(mut a1: i64, mut a2: i64, mut a3: i8, mut a4: i32, mut a5: i64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: i128, mut a10: f64, mut a11: i128) {
    let mut l = Locals100AA70 {
        a1,
        a10,
        a11,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        dest: 0_i64,
        ptr: 0_i64,
        v100: 0.0_f64,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v110: 0.0_f64,
        v111: 0.0_f64,
        v112: 0.0_f64,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0.0_f64,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0.0_f64,
        v120: 0_i128,
        v121: 0.0_f64,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v130: 0_i128,
        v131: 0.0_f64,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0.0_f64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0.0_f64,
        v156: 0_u64,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i128,
        v160: 0.0_f64,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0.0_f64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i64,
        v175: 0.0_f64,
        v176: 0_u64,
        v177: 0_i128,
        v178: 0_i64,
        v179: 0_u64,
        v18: 0.0_f64,
        v180: 0.0_f64,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0.0_f64,
        v189: 0_u64,
        v19: 0_i128,
        v190: 0_i64,
        v191: 0_u64,
        v192: 0_i64,
        v193: 0.0_f64,
        v194: 0.0_f64,
        v195: 0.0_f64,
        v196: 0.0_f64,
        v197: 0.0_f64,
        v198: 0.0_f64,
        v199: 0.0_f64,
        v20: 0.0_f64,
        v200: 0.0_f64,
        v201: 0.0_f64,
        v202: 0.0_f64,
        v203: 0.0_f64,
        v204: 0.0_f64,
        v205: 0.0_f64,
        v206: 0.0_f64,
        v207: 0.0_f64,
        v208: 0.0_f64,
        v209: 0.0_f64,
        v21: 0_i64,
        v210: 0.0_f64,
        v211: 0.0_f64,
        v212: 0.0_f64,
        v213: 0.0_f64,
        v214: 0.0_f64,
        v215: 0.0_f64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i8,
        v222: 0_i8,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i128,
        v228: 0.0_f64,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0.0_f64,
        v233: 0.0_f64,
        v234: 0_i64,
        v235: 0.0_f64,
        v236: 0.0_f64,
        v237: 0.0_f64,
        v238: 0_i128,
        v239: 0_u128,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i128,
        v242: 0_i64,
        v243: 0_i128,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0.0_f64,
        v247: 0_i128,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i64,
        v251: 0.0_f64,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_u64,
        v260: 0_i128,
        v261: 0_i128,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_u32,
        v36: 0.0_f64,
        v37: 0_i8,
        v38: 0_u32,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u32,
        v44: 0_u64,
        v45: 0.0_f64,
        v47: 0_i32,
        v49: 0_i64,
        v50: 0_i64,
        v52: 0_u32,
        v53: 0_i64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0.0_f64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0.0_f64,
        v63: 0_i128,
        v64: 0.0_f64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0.0_f64,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_100aa70_part0(&mut l, _pc),
            1 => sub_100aa70_part1(&mut l, _pc),
            2 => sub_100aa70_part2(&mut l, _pc),
            3 => sub_100aa70_part3(&mut l, _pc),
            4 => sub_100aa70_part4(&mut l, _pc),
            5 => sub_100aa70_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xffc420 | source=crates/kr-sim/src/game/actions.rs:946 | blocks=115 | chunks=3
#[allow(dead_code)]
struct LocalsFFC420 {
    a1: i64,
    a2: i64,
    a3: i32,
    a4: i64,
    a5: i128,
    cosx: u64,
    ptr: i64,
    sinx: u64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: f64,
    v18: f64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: u64,
    v24: f64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: f64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v34: i128,
    v35: i128,
    v36: f64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: f64,
    v46: f64,
    v47: i128,
    v48: f64,
    v49: f64,
    v5: i64,
    v50: i128,
    v51: f64,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i8,
    v56: f64,
    v57: f64,
    v58: i8,
    v59: f64,
    v6: u64,
    v60: i64,
    v61: i64,
    v62: i32,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: f64,
    v72: f64,
    v73: f64,
    v74: f64,
    v79: i64,
    v8: u64,
    v80: f64,
    v81: f64,
    v85: u64,
    v86: u128,
    v87: i128,
    v88: f64,
    v89: u128,
    v9: i64,
    v90: f64,
    v91: i64,
    v94: u64,
    v95: f64,
    v96: i128,
    x: i64,
    xa: f64,
    xb: f64,
    xc: f64,
}

// split-helper 1/3 | addr=0xffc420 | source=crates/kr-sim/src/game/actions.rs:946 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffc420_part0(l: &mut LocalsFFC420, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v87 = ((l.a5 as i64) as i128);
            return Some(if (((l.a3 as i64) == 0_i64) || ((l.a1.wrapping_add(4550_i64)) == 0_i64)) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v91 = l.a4;
            l.x = (l.a2.wrapping_add(8_i64));
            l.v5 = (l.x.wrapping_add(336_i64));
            l.v6 = ((l.a1.wrapping_add(3944_i64)) as u64);
            return Some(if ((l.v6 as i64) >= (l.a1.wrapping_add(720_i64))) { 4 } else { 6 });
        }
        4 => {
            return Some(21);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if (((l.a1.wrapping_add(712_i64)).wrapping_add((4_i64.wrapping_mul((l.v6 as i64))))) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(21);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if ((l.v6 as i64) >= (l.a1.wrapping_add(696_i64))) { 10 } else { 12 });
        }
        10 => {
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v7 = ((l.a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v6 as i64)))));
            return Some(if (l.v7 != (l.a1.wrapping_add(3952_i64))) { 13 } else { 15 });
        }
        13 => {
            return Some(21);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v8 = (0_i64 as u64);
            return Some(if (l.v7 > 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v8 = (l.v7 as u64);
            return Some(17);
        }
        17 => {
            return Some(if (0_i64 != 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v68 = l.a1;
            l.v69 = l.a2;
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.a2 = l.v69;
            l.a1 = l.v68;
            return Some(19);
        }
        19 => {
            return Some(if ((l.v8 as i64) >= 0_i64) { 20 } else { 32 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v10 = (l.a1.wrapping_add(3952_i64));
            return Some(if ((l.v10 < 0_i64) || (l.v10 >= (l.v5.wrapping_add(32_i64)))) { 22 } else { 26 });
        }
        22 => {
            l.v9 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(33);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = (0_i64, 0_i64);
            return Some(30);
        }
        26 => {
            l.v9 = ((l.v5.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v10))));
            return Some(if (0_i64 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(33);
        }
        28 => {
            return Some(29);
        }
        29 => {
            let _ = (0_i64, 0_i64);
            return Some(30);
        }
        30 => {
            let _ = (0_i64, 0_i64);
            l.v66 = l.a1;
            l.v67 = l.a2;
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.a2 = l.v67;
            l.a1 = l.v66;
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v9 = (0_i64.wrapping_add((2696_i64.wrapping_mul((l.v8 as i64)))));
            return Some(33);
        }
        33 => {
            let _ = ((l.a1.wrapping_add(4590_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(4048_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(4588_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(4586_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(80_i64)), 0_i64);
            l.v11 = ((l.a1.wrapping_add(3944_i64)) as u64);
            return Some(if ((l.v11 as i64) < (l.a1.wrapping_add(816_i64))) { 34 } else { 38 });
        }
        34 => {
            return Some(if ((l.v9.wrapping_add(432_i64)) != 0_i64) { 35 } else { 36 });
        }
        35 => {
            l.v12 = (l.v9.wrapping_add(55_i64));
            return Some(37);
        }
        36 => {
            l.v12 = 9221120237041090560_i64;
            return Some(37);
        }
        37 => {
            let _ = (((l.a1.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul((l.v11 as i64))))), l.v12);
            return Some(38);
        }
        38 => {
            l.v79 = l.a2;
            l.v70 = l.a1;
            l.v13 = (l.v9.wrapping_add(250_i64));
            let _ = ((l.v86 as i64), l.v9);
            l.v14 = (l.v9.wrapping_add(251_i64));
            l.v15 = 8_i64;
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 49 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xffc420 | source=crates/kr-sim/src/game/actions.rs:946 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffc420_part1(l: &mut LocalsFFC420, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1009a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100aa70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ff56c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((0_i64.wrapping_add(l.v15)) == l.v14) { 41 } else { 45 });
        }
        41 => {
            l.v16 = (0_i64.wrapping_add((l.v15.wrapping_sub(8_i64))));
            return Some(if (bcmp(&[l.v16, l.v13, l.v14]) == 0_i64) { 42 } else { 44 });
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
            l.v15 = (l.v15 as i64).wrapping_add(16_i64);
            return Some(if (l.v15 == 6472_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(55);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(39);
        }
        49 => {
            l.v19 = (l.v79.wrapping_add(11_i64));
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 50 } else { 51 });
        }
        50 => {
            l.v20 = __readfsqword(&[4294965408_i64]);
            l.v21 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(52);
        }
        51 => {
            l.v20 = sub_a6f8f0(&[(l.v17 as i64), (l.v18 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(52);
        }
        52 => {
            l.v22 = ((l.v20 ^ ((l.v20.wrapping_shl((23_i64 as u32))) ^ ((l.v21 as i64) ^ (((l.v21 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v20 ^ (l.v20.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            let _ = __writefsqword(&[4294965408_i64, (l.v21 as i64)]);
            l.v23 = ((((l.v21 as i64).wrapping_add(l.v20)).wrapping_shr((11_i64 as u32))) as u64);
            l.v24 = ((((l.v23 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.2000000000000001_f64).to_bits() as i64))))).wrapping_add(((0.9_f64).to_bits() as i64))) as f64);
            let _ = __writefsqword(&[4294965416_i64, (l.v22 as i64)]);
            l.v25 = (l.v19.wrapping_add(2_i64));
            return Some(if (l.v25 == l.v19) { 53 } else { 54 });
        }
        53 => {
            let _ = ((l.v89 as i64), (((l.v23 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.2000000000000001_f64).to_bits() as i64))))).wrapping_add(((0.9_f64).to_bits() as i64))));
            let _ = sub_1ca6a0(&[l.v19]);
            l.v24 = ((l.v89 as i64) as f64);
            return Some(54);
        }
        54 => {
            l.v26 = (l.v19.wrapping_add(1_i64));
            l.v27 = (896_i64.wrapping_mul(l.v25));
            let _ = ((l.v26.wrapping_add(l.v27)), 5_i64);
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(8_i64)))), -1_i64);
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(16_i64)))), l.v16);
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(24_i64)))), l.v14);
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(32_i64)))), 4605831338911806259_i64);
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(40_i64)))), (l.v24 as i64));
            let _ = ((l.v26.wrapping_add((l.v27.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v19.wrapping_add(2_i64)), (l.v25.wrapping_add(1_i64)));
            return Some(55);
        }
        55 => {
            return Some(if (((l.v86 as i64).wrapping_add(464_i64)) == 1_i64) { 56 } else { 57 });
        }
        56 => {
            l.v28 = (((l.v86 as i64).wrapping_add(472_i64)) as f64);
            return Some(58);
        }
        57 => {
            l.v28 = (0_i64 as f64);
            return Some(58);
        }
        58 => {
            l.v29 = l.v70;
            l.v30 = l.v79;
            let _ = ((l.v70.wrapping_add(4040_i64)), ((l.v28 as i64).wrapping_add((l.v70.wrapping_add(4040_i64)))));
            l.v31 = (l.v70.wrapping_add(3200_i64));
            return Some(if ((l.v31 < 0_i64) || ({ let _ = ({ l.v32 = (l.x.wrapping_add(344_i64)); (l.v32 as i64) }); (l.v31 >= (l.v32.wrapping_add(32_i64))) })) { 59 } else { 70 });
        }
        59 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 60 } else { 69 });
        }
        60 => {
            let _ = (0_i64, 0_i64);
            return Some(61);
        }
        61 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v70.wrapping_add(4546_i64)) != 1_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(78);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if (((0_i64.wrapping_add(46_i64)) != ((2.0_f64).to_bits() as i64)) && (((l.v79.wrapping_add(16_i64)).wrapping_add(120_i64)) != 0_i64)) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_1009a50(&[l.v70, (l.x.wrapping_add(336_i64)), ((150.0_f64).to_bits() as i64)]);
            let _ = sub_ff56c0(&[l.v70, l.v79]);
            return Some(67);
        }
        67 => {
            return Some(78);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(74);
        }
        70 => {
            let _ = (0_i64, ((l.v32.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v31)))));
            return Some(if (0_i64 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            let _ = (0_i64, 0_i64);
            return Some(61);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if ((l.v70.wrapping_add(4546_i64)) == 1_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(65);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.xc = ((l.v70.wrapping_add(3552_i64)) as f64);
            l.v71 = ((l.v70.wrapping_add(3576_i64)) as f64);
            l.v80 = (((l.v29.wrapping_add(3480_i64)).wrapping_add(((l.v71 as i64).wrapping_add(((-1.5_f64).to_bits() as i64))))) as f64);
            let _ = sincos(&[((l.v29.wrapping_add(3544_i64)).wrapping_add(((3.141592653589793_f64).to_bits() as i64))), (l.sinx as i64), (l.cosx as i64)]);
            l.v89 = ((l.sinx as i64) as u128);
            l.v86 = ((l.cosx as i64) as u128);
            let _ = sincos(&[(l.xc as i64), (l.v95 as i64), (l.v94 as i64)]);
            l.v96 = ((l.v94 as i64) as i128);
            l.v34 = (_mm_div_pd(&[0_i64, _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v94 as i64), (l.v94 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v89 as i64), (l.v86 as i64)]), _mm_unpacklo_pd(&[(l.v87 as i64), (l.v87 as i64)])])])]) as i128);
            l.v90 = ((l.v95 as i64) as f64);
            l.v35 = (0_i64 as i128);
            let _ = ((l.v35 as i64), ({ let _d = (((l.v87 as i64).wrapping_add(0_i64)).wrapping_mul((l.v95 as i64))); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            let _ = (0_i64, 0_i64);
            l.ptr = 0_i64;
            l.v85 = (0_i64 as u64);
            l.v36 = ((l.v29.wrapping_add(3488_i64)) as f64);
            l.v37 = (l.v30.wrapping_add(9_i64));
            l.v38 = (l.v30.wrapping_add(10_i64));
            l.v88 = ((l.v29.wrapping_add(3472_i64)) as f64);
            l.xa = ((l.v36 as i64) as f64);
            let _ = sub_100aa70(&[l.v37, l.v38, 1_i64, 0_i64, 0_i64, (l.v88 as i64), (l.v80 as i64), (l.v36 as i64), (l.v34 as i64), (_mm_unpackhi_pd(&[(l.v34 as i64), (l.v34 as i64)]).wrapping_add(0_i64)), (l.v35 as i64)]);
            l.v44 = ((l.v85 as i64) as u64);
            return Some(if ((l.v85 as i64) != 0_i64) { 79 } else { 112 });
        }
        79 => {
            return Some(if ((l.v85 as i64) != 1_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xffc420 | source=crates/kr-sim/src/game/actions.rs:946 | blocks=80..115
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffc420_part2(l: &mut LocalsFFC420, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100fe00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f424c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v85 as i64) >= 21_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_f424c0(&[l.ptr]);
            return Some(83);
        }
        82 => {
            let _ = sub_100fe00(&[l.ptr]);
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.v85 as i64) == 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            l.v45 = ((((l.v87 as i64).wrapping_add(0_i64)).wrapping_mul((l.ptr.wrapping_add(23_i64)))) as f64);
            l.v46 = (((l.v88 as i64).wrapping_add(((l.v89 as i64).wrapping_mul(((l.v45 as i64).wrapping_mul((l.v96 as i64))))))) as f64);
            l.v81 = (((l.v80 as i64).wrapping_add(((l.v90 as i64).wrapping_mul((l.v45 as i64))))) as f64);
            let _ = (((l.v47 as i64).wrapping_add(1_i64)), ((l.v86 as i64).wrapping_add(1_i64)));
            let _ = (((l.v47 as i64).wrapping_add(0_i64)), ((l.v86 as i64).wrapping_mul(((l.v45 as i64).wrapping_mul((l.v96 as i64))))));
            l.v48 = (((l.v71 as i64).wrapping_add((l.v45 as i64))) as f64);
            l.v49 = (((l.v71 as i64).wrapping_add((l.v45 as i64))) as f64);
            l.v50 = (0_i64 as i128);
            l.v88 = ((l.v46 as i64) as f64);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), (((10.0_f64).to_bits() as i64).wrapping_mul((l.v46 as i64))));
            return Some(if ((((((10.0_f64).to_bits() as i64).wrapping_mul((l.v46 as i64))).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 87 } else { 93 });
        }
        87 => {
            l.v86 = ((l.v47 as i64) as u128);
            l.v72 = ((l.v48 as i64) as f64);
            l.v87 = ((l.v50 as i64) as i128);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v41, (l.v44 as i64), l.v39, l.v40, l.v42, l.v43, ((l.v50 as i64).wrapping_add(0_i64))]));
            return Some(if ((((l.v87 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v50 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 88 } else { 89 });
        }
        88 => {
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), (((l.v50 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v49 = ((l.v72 as i64) as f64);
            let _ = (((l.v47 as i64).wrapping_add(0_i64)), (l.v86 as i64));
            return Some(92);
        }
        89 => {
            l.v40 = (((((l.v40 as i64) >> 8) << 8) | (((if (((l.v50 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v49 = ((l.v72 as i64) as f64);
            let _ = (((l.v47 as i64).wrapping_add(0_i64)), (l.v86 as i64));
            return Some(if (((if (((l.v50 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v87 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 90 } else { 91 });
        }
        90 => {
            l.v50 = (-9223372036854775808_i64 as i128);
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v51 = (((l.v49 as i64).wrapping_add(((-1.5_f64).to_bits() as i64))) as f64);
            l.xb = (((l.xa as i64).wrapping_add(((l.v47 as i64).wrapping_add(0_i64)))) as f64);
            l.v52 = (0_i64 as i128);
            l.v53 = ((l.v81 as i64) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v81 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(if (((((l.v81 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 94 } else { 100 });
        }
        94 => {
            l.v87 = ((l.v50 as i64) as i128);
            l.v73 = ((l.v51 as i64) as f64);
            l.v86 = ((l.v53 as i64) as u128);
            let _ = (((l.v54 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v41, (l.v44 as i64), l.v39, l.v40, l.v42, l.v43, ((l.v53 as i64).wrapping_add(0_i64))]));
            return Some(if (((l.v86 as i64).wrapping_sub(((l.v54 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 95 } else { 96 });
        }
        95 => {
            let _ = (((l.v54 as i64).wrapping_add(0_i64)), (((l.v54 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v53 = ((l.v54 as i64) as i128);
            l.v51 = ((l.v73 as i64) as f64);
            l.v50 = ((l.v87 as i64) as i128);
            l.v52 = (0_i64 as i128);
            return Some(99);
        }
        96 => {
            l.v40 = (((((l.v40 as i64) >> 8) << 8) | (((if (((l.v54 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v55 = (((if (((l.v54 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v86 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            l.v53 = ((l.v54 as i64) as i128);
            l.v51 = ((l.v73 as i64) as f64);
            l.v50 = ((l.v87 as i64) as i128);
            l.v52 = (0_i64 as i128);
            return Some(if ((l.v55 as i64) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            l.v53 = (-9223372036854775808_i64 as i128);
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v56 = (((l.v51 as i64).wrapping_add(((0.001_f64).to_bits() as i64))) as f64);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v52 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v50 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v52 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v53 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            let _ = (((l.v52 as i64).wrapping_add(0_i64)), (((l.v52 as i64).wrapping_add(0_i64)).wrapping_mul((l.xb as i64))));
            return Some(if (((((l.v52 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 101 } else { 107 });
        }
        101 => {
            l.v86 = ((l.v53 as i64) as u128);
            l.v87 = ((l.v50 as i64) as i128);
            l.v74 = ((l.v56 as i64) as f64);
            l.v89 = ((l.v52 as i64) as u128);
            l.v57 = (sub_1fa22b0(&[l.v41, (l.v44 as i64), l.v39, l.v40, l.v42, l.v43, ((l.v52 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if (((l.v89 as i64).wrapping_sub((l.v57 as i64))) >= ((0.5_f64).to_bits() as i64)) { 102 } else { 103 });
        }
        102 => {
            let _ = (((l.v52 as i64).wrapping_add(0_i64)), ((l.v57 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v56 = ((l.v74 as i64) as f64);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), ((l.v87 as i64).wrapping_add(0_i64)));
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v86 as i64));
            return Some(106);
        }
        103 => {
            l.v58 = (((if ((l.v57 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v89 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            let _ = (((l.v52 as i64).wrapping_add(0_i64)), (l.v57 as i64));
            l.v56 = ((l.v74 as i64) as f64);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), ((l.v87 as i64).wrapping_add(0_i64)));
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v86 as i64));
            return Some(if ((l.v58 as i64) == 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = (((l.v52 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v59 = (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v52 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as f64);
            let _ = ((l.v29.wrapping_add(80_i64)), 1_i64);
            let _ = ((l.v29.wrapping_add(88_i64)), ((l.v50 as i64).wrapping_add(0_i64)));
            let _ = ((l.v29.wrapping_add(96_i64)), ((l.v53 as i64).wrapping_add(0_i64)));
            let _ = ((l.v29.wrapping_add(104_i64)), (l.v59 as i64));
            let _ = ((l.v29.wrapping_add(112_i64)), (l.v56 as i64));
            l.v60 = l.v91;
            let _ = ((l.v91.wrapping_add(32_i64)), 1_i64);
            let _ = ((l.v60.wrapping_add(5_i64)), ((l.v50 as i64).wrapping_add(0_i64)));
            let _ = ((l.v60.wrapping_add(6_i64)), ((l.v53 as i64).wrapping_add(0_i64)));
            let _ = ((l.v60.wrapping_add(7_i64)), (l.v59 as i64));
            let _ = ((l.v60.wrapping_add(8_i64)), (l.v56 as i64));
            return Some(if ((l.v29.wrapping_add(4546_i64)) != 0_i64) { 108 } else { 111 });
        }
        108 => {
            l.v61 = (l.v30.wrapping_add(11_i64));
            l.v62 = ((l.v29.wrapping_add(4528_i64)) as i32);
            l.v63 = (l.v61.wrapping_add(2_i64));
            return Some(if (l.v63 == l.v61) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_1ca6a0(&[l.v61]);
            return Some(110);
        }
        110 => {
            l.v64 = (l.v61.wrapping_add(1_i64));
            l.v65 = (896_i64.wrapping_mul(l.v63));
            let _ = ((l.v64.wrapping_add(l.v65)), 38_i64);
            let _ = ((l.v64.wrapping_add((l.v65.wrapping_add(8_i64)))), (l.v88 as i64));
            let _ = ((l.v64.wrapping_add((l.v65.wrapping_add(16_i64)))), (l.v81 as i64));
            let _ = ((l.v64.wrapping_add((l.v65.wrapping_add(24_i64)))), (l.xb as i64));
            let _ = ((l.v64.wrapping_add((l.v65.wrapping_add(32_i64)))), (l.v62 as i64));
            let _ = ((l.v61.wrapping_add(2_i64)), (l.v63.wrapping_add(1_i64)));
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (0_i64 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[l.ptr]);
            return Some(114);
        }
        114 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xffc420 | size=2522B | source=crates/kr-sim/src/game/actions.rs:946
// attributed_module=kr_sim::game::actions | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/actions.rs:946 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ffc420(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: i64, mut a5: i128) {
    let mut l = LocalsFFC420 {
        a1,
        a2,
        a3,
        a4,
        a5,
        cosx: 0_u64,
        ptr: 0_i64,
        sinx: 0_u64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0.0_f64,
        v18: 0.0_f64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0.0_f64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0_i128,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0.0_f64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i8,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0_i8,
        v59: 0.0_f64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0.0_f64,
        v72: 0.0_f64,
        v73: 0.0_f64,
        v74: 0.0_f64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0.0_f64,
        v81: 0.0_f64,
        v85: 0_u64,
        v86: 0_u128,
        v87: 0_i128,
        v88: 0.0_f64,
        v89: 0_u128,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0_i64,
        v94: 0_u64,
        v95: 0.0_f64,
        v96: 0_i128,
        x: 0_i64,
        xa: 0.0_f64,
        xb: 0.0_f64,
        xc: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ffc420_part0(&mut l, _pc),
            1 => sub_ffc420_part1(&mut l, _pc),
            2 => sub_ffc420_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1232 | chunks=31
#[allow(dead_code)]
struct Locals1002680 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: u8,
    a6: f64,
    a7: f64,
    cosx: f64,
    dest: i64,
    i: i64,
    ii: i64,
    j: i64,
    k: i64,
    m: i64,
    n: u64,
    ptr: i64,
    s2: i64,
    sinx: f64,
    src: i64,
    v10: i64,
    v100: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u64,
    v107: u64,
    v108: i64,
    v109: i32,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: f64,
    v115: i32,
    v116: i64,
    v117: i32,
    v118: i64,
    v119: f64,
    v120: i64,
    v121: i128,
    v122: i128,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: u64,
    v129: u64,
    v13: i64,
    v130: i64,
    v131: i32,
    v132: i8,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: f64,
    v137: i128,
    v139: i64,
    v14: u64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: u64,
    v144: u64,
    v145: i64,
    v146: i32,
    v147: i8,
    v148: i64,
    v149: u64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: f64,
    v158: f64,
    v159: i64,
    v16: u64,
    v160: u64,
    v161: u64,
    v162: u64,
    v163: f64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: f64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: i64,
    v175: i64,
    v176: f64,
    v177: i32,
    v178: i64,
    v179: i64,
    v18: bool,
    v180: i64,
    v181: f64,
    v182: i32,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i32,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v193: i8,
    v194: f64,
    v195: i64,
    v196: i64,
    v197: u64,
    v198: i128,
    v199: i128,
    v20: i64,
    v200: i64,
    v201: f64,
    v202: f64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: u64,
    v209: i64,
    v21: i64,
    v210: u64,
    v211: i64,
    v212: f64,
    v213: f64,
    v214: i64,
    v215: i8,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: f64,
    v220: i64,
    v221: i64,
    v222: u64,
    v223: u64,
    v224: i64,
    v225: i32,
    v226: i8,
    v227: i64,
    v228: i8,
    v229: i64,
    v23: i64,
    v230: i128,
    v231: i16,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i8,
    v237: f64,
    v238: i64,
    v239: f64,
    v24: i64,
    v240: f64,
    v241: i32,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i32,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i32,
    v250: i32,
    v251: i64,
    v252: u64,
    v253: u64,
    v254: u64,
    v255: u64,
    v256: i64,
    v257: i64,
    v258: u64,
    v259: u64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: u64,
    v264: u64,
    v265: u64,
    v267: f64,
    v268: u64,
    v269: u64,
    v27: i64,
    v270: f64,
    v271: i32,
    v272: i64,
    v273: f64,
    v274: f64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v28: i64,
    v280: f64,
    v281: f64,
    v282: f64,
    v283: f64,
    v284: i8,
    v285: i8,
    v286: i64,
    v287: i128,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: f64,
    v291: f64,
    v292: f64,
    v293: f64,
    v294: u64,
    v295: u64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: f64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: f64,
    v304: i64,
    v305: i64,
    v306: u64,
    v307: u64,
    v308: u64,
    v309: u64,
    v31: bool,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: i64,
    v315: u64,
    v316: i64,
    v317: i64,
    v318: u64,
    v319: f64,
    v32: i64,
    v320: f64,
    v321: f64,
    v322: bool,
    v323: i8,
    v324: i128,
    v325: i128,
    v326: f64,
    v327: i64,
    v328: i64,
    v329: f64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i128,
    v333: i64,
    v334: i64,
    v335: i128,
    v336: i128,
    v337: i64,
    v338: u64,
    v339: f64,
    v34: i64,
    v340: f64,
    v341: f64,
    v342: f64,
    v343: u64,
    v344: i64,
    v345: u64,
    v346: f64,
    v347: f64,
    v348: f64,
    v349: i64,
    v35: i64,
    v350: u64,
    v351: u64,
    v352: f64,
    v353: f64,
    v354: f64,
    v355: i128,
    v356: i128,
    v357: i128,
    v358: i64,
    v359: i64,
    v36: i8,
    v360: u64,
    v361: i64,
    v362: i64,
    v363: f64,
    v364: f64,
    v365: f64,
    v366: f64,
    v367: f64,
    v368: i128,
    v369: i128,
    v37: f64,
    v370: i128,
    v371: i128,
    v372: i128,
    v373: f64,
    v374: i128,
    v375: f64,
    v376: i128,
    v377: i128,
    v378: i128,
    v379: i128,
    v38: i8,
    v380: i128,
    v381: i128,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: f64,
    v386: f64,
    v387: f64,
    v388: i128,
    v389: f64,
    v39: f64,
    v390: f64,
    v391: f64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: f64,
    v397: f64,
    v398: i128,
    v399: i128,
    v40: bool,
    v400: f64,
    v401: f64,
    v402: i8,
    v403: i8,
    v404: i64,
    v405: i128,
    v406: f64,
    v407: f64,
    v408: f64,
    v409: f64,
    v41: i128,
    v410: f64,
    v411: f64,
    v412: u64,
    v413: f64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i128,
    v419: i128,
    v42: f64,
    v420: i128,
    v421: i128,
    v422: i128,
    v423: i128,
    v424: i128,
    v425: i128,
    v426: i128,
    v427: f64,
    v428: i128,
    v429: i128,
    v43: f64,
    v430: i128,
    v431: f64,
    v432: i128,
    v433: f64,
    v434: i128,
    v435: f64,
    v436: f64,
    v437: u64,
    v438: i64,
    v439: i64,
    v44: f64,
    v440: u64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: f64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: u64,
    v457: u64,
    v458: i64,
    v459: i32,
    v46: i64,
    v460: i8,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: f64,
    v466: bool,
    v467: i8,
    v468: i128,
    v469: f64,
    v47: f64,
    v470: i64,
    v471: i32,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: f64,
    v477: f64,
    v478: u64,
    v479: u64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v49: i64,
    v493: i8,
    v494: i64,
    v495: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v50: i64,
    v500: i128,
    v501: f64,
    v502: i8,
    v503: i8,
    v504: i64,
    v505: i128,
    v506: f64,
    v507: f64,
    v508: f64,
    v509: f64,
    v51: i64,
    v510: f64,
    v511: i8,
    v512: i64,
    v513: f64,
    v514: f64,
    v515: f64,
    v516: f64,
    v517: f64,
    v518: f64,
    v519: i64,
    v52: i64,
    v520: f64,
    v521: i64,
    v522: f64,
    v523: f64,
    v524: f64,
    v525: f64,
    v526: f64,
    v527: f64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: u32,
    v535: i128,
    v536: f64,
    v537: f64,
    v538: f64,
    v54: u64,
    v55: i64,
    v550: f64,
    v551: i128,
    v552: i128,
    v553: f64,
    v554: f64,
    v555: f64,
    v556: f64,
    v557: i64,
    v558: u64,
    v559: f64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: u64,
    v570: i128,
    v571: f64,
    v572: f64,
    v573: i64,
    v574: i64,
    v575: i64,
    v576: i32,
    v577: f64,
    v578: i64,
    v579: u64,
    v58: i64,
    v580: i8,
    v581: i8,
    v582: i64,
    v583: i128,
    v584: f64,
    v585: f64,
    v586: f64,
    v587: f64,
    v588: i64,
    v589: f64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: u8,
    v595: u64,
    v596: i64,
    v597: f64,
    v598: f64,
    v599: f64,
    v60: i64,
    v600: i64,
    v601: f64,
    v603: f64,
    v604: f64,
    v605: f64,
    v606: f64,
    v607: i64,
    v608: f64,
    v609: i64,
    v61: i64,
    v610: i64,
    v611: i128,
    v612: i128,
    v613: i64,
    v614: f64,
    v615: u64,
    v618: i128,
    v619: i64,
    v62: i64,
    v620: i64,
    v621: u64,
    v622: u64,
    v623: u64,
    v624: u64,
    v625: f64,
    v626: u64,
    v627: f64,
    v628: f64,
    v629: f64,
    v63: i64,
    v630: f64,
    v631: f64,
    v632: f64,
    v635: i64,
    v636: i64,
    v638: i64,
    v639: f64,
    v64: u64,
    v640: f64,
    v642: i128,
    v643: i128,
    v645: i64,
    v65: u64,
    v66: i64,
    v67: i32,
    v68: i8,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: f64,
    v73: i64,
    v74: f64,
    v75: bool,
    v76: i8,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: u64,
    v86: i64,
    v87: i32,
    v88: i8,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: u64,
    v96: u64,
    v97: i64,
    v98: i32,
    v99: i8,
    x: i64,
    xa: i64,
    xb: i64,
    xc: i64,
    xd: i64,
    xe: i8,
    xf: i64,
    xg: f64,
    ya: f64,
    yb: f64,
    yc: f64,
    yd: f64,
    ye: i64,
    yf: f64,
    yg: f64,
    yh: f64,
    yi: i64,
}

// split-helper 1/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part0(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v266;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a1.wrapping_add(4580_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v8 = l.a1;
            l.v9 = (l.a2.wrapping_add(64_i64));
            l.v10 = (l.a1.wrapping_add(3200_i64));
            return Some(if ((l.v10 < 0_i64) || ({ let _ = ({ l.v11 = (l.v9.wrapping_add(344_i64)); (l.v11 as i64) }); (l.v10 >= (l.v11.wrapping_add(32_i64))) })) { 4 } else { 12 });
        }
        4 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 5 } else { 11 });
        }
        5 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(6);
        }
        6 => {
            l.dest = l.ptr;
            l.v204 = l.a4;
            l.v205 = l.a3;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.a3 = l.v205;
            l.a4 = l.v204;
            return Some(if ((0_i64.wrapping_add(724_i64)) != 1_i64) { 7 } else { 9 });
        }
        7 => {
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(20);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(16);
        }
        12 => {
            let _ = (0_i64, ((l.v11.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v10)))));
            return Some(if (0_i64 != 0_i64) { 13 } else { 15 });
        }
        13 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(6);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((0_i64.wrapping_add(724_i64)) != 1_i64) { 17 } else { 19 });
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = (((l.v618 as i64).wrapping_add(0_i64)), l.a4);
            l.v582 = l.a3;
            let _ = ((l.a3.wrapping_add(192_i64)), 1_i64);
            l.v13 = (l.v9.wrapping_add(336_i64));
            l.v14 = ((l.v8.wrapping_add(3944_i64)) as u64);
            l.v519 = l.v8;
            return Some(if ((l.v14 as i64) >= (l.v8.wrapping_add(720_i64))) { 21 } else { 23 });
        }
        21 => {
            return Some(40);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if (((l.v8.wrapping_add(712_i64)).wrapping_add((4_i64.wrapping_mul((l.v14 as i64))))) == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(40);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if ((l.v14 as i64) >= (l.v8.wrapping_add(696_i64))) { 27 } else { 29 });
        }
        27 => {
            return Some(40);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v15 = ((l.v8.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v14 as i64)))));
            return Some(if (l.v15 != (l.v8.wrapping_add(3952_i64))) { 30 } else { 32 });
        }
        30 => {
            return Some(40);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v16 = (0_i64 as u64);
            return Some(if (l.v15 > 0_i64) { 33 } else { 34 });
        }
        33 => {
            l.v16 = (l.v15 as u64);
            return Some(34);
        }
        34 => {
            return Some(if (0_i64 != 0_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            l.v17 = 0_i64;
            l.v18 = ((if ((l.v16 as i64) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) < 0_i64) { 37 } else { 38 });
        }
        37 => {
            l.v17 = (0_i64.wrapping_add((2696_i64.wrapping_mul((l.v16 as i64)))));
            return Some(38);
        }
        38 => {
            l.v8 = l.v519;
            return Some(if (!((l.v18 as i64) != 0_i64)) { 39 } else { 50 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part1(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a40160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v19 = (l.v8.wrapping_add(3952_i64));
            return Some(if ((l.v19 < 0_i64) || (l.v19 >= (l.v13.wrapping_add(32_i64)))) { 41 } else { 45 });
        }
        41 => {
            l.v17 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        42 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(47);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(49);
        }
        45 => {
            l.v17 = ((l.v13.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v19))));
            return Some(if (0_i64 != 0_i64) { 46 } else { 48 });
        }
        46 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(47);
        }
        47 => {
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v579 = ((l.v8.wrapping_add(3944_i64)) as u64);
            l.v573 = l.v9;
            return Some(if (((l.v17.wrapping_add(2693_i64)) == 0_i64) && ((l.v8.wrapping_add(4568_i64)) == 0_i64)) { 51 } else { 56 });
        }
        51 => {
            l.v20 = l.v8;
            l.v21 = (l.a2.wrapping_add(88_i64));
            l.v22 = ((l.v17.wrapping_add(321_i64)) as f64);
            l.v23 = 9223372036854775807_i64;
            return Some(if ((l.v22 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 52 } else { 53 });
        }
        52 => {
            l.v23 = (l.v22 as i64);
            return Some(53);
        }
        53 => {
            l.v24 = l.v23;
            l.v25 = ((l.v20.wrapping_add(4528_i64)) as i32);
            l.v26 = (l.v21.wrapping_add(2_i64));
            return Some(if (l.v26 == l.v21) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_1ca6a0(&[(l.a2.wrapping_add(88_i64))]);
            return Some(55);
        }
        55 => {
            l.v27 = (l.v21.wrapping_add(1_i64));
            l.v28 = (896_i64.wrapping_mul(l.v26));
            let _ = ((l.v27.wrapping_add(l.v28)), 29_i64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(16_i64)))), 5_i64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(24_i64)))), l.v24);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(32_i64)))), 4607182418800017408_i64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(40_i64)))), (l.v25 as i64));
            let _ = ((l.v21.wrapping_add(2_i64)), (l.v26.wrapping_add(1_i64)));
            l.v8 = l.v519;
            l.v9 = l.v573;
            return Some(56);
        }
        56 => {
            return Some(if ((l.v579 as i64) >= (l.v8.wrapping_add(768_i64))) { 57 } else { 58 });
        }
        57 => {
            let _ = ((l.v8.wrapping_add(4586_i64)), 1_i64);
            l.v511 = ((l.a2.wrapping_add(145_i64)) as i8);
            return Some(67);
        }
        58 => {
            l.v29 = (l.v8.wrapping_add(760_i64));
            l.v30 = ((l.v29.wrapping_add((8_i64.wrapping_mul((l.v579 as i64))))) as f64);
            return Some(if (((l.v8.wrapping_add(4583_i64)) | ((l.v17.wrapping_add(336_i64)) & ((l.a5 as i64) ^ 1_i64))) == 0_i64) { 59 } else { 60 });
        }
        59 => {
            l.v30 = (((l.v30 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(60);
        }
        60 => {
            l.v31 = (1_i64 != 0_i64);
            return Some(if (((if ((l.v30 as i64) >= ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & ((l.v8.wrapping_add(4583_i64)) | ((l.v17.wrapping_add(336_i64)) & ((l.a5 as i64) ^ 1_i64)))) == 0_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = ((l.v29.wrapping_add((8_i64.wrapping_mul((l.v579 as i64))))), fmax(&[((0.0_f64).to_bits() as i64), (l.v30 as i64)]));
            l.v31 = ((if ((l.v579 as i64) < (l.v8.wrapping_add(768_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(62);
        }
        62 => {
            let _ = ((l.v8.wrapping_add(4586_i64)), 1_i64);
            l.v511 = ((l.a2.wrapping_add(145_i64)) as i8);
            return Some(if (((l.v511 as i64) == 1_i64) && (((l.v31 as i64) != 0_i64) && (((l.v8.wrapping_add(760_i64)).wrapping_add((8_i64.wrapping_mul((l.v579 as i64))))) == ((0.0_f64).to_bits() as i64)))) { 63 } else { 66 });
        }
        63 => {
            l.v32 = (l.a2.wrapping_add(88_i64));
            l.v33 = (l.v32.wrapping_add(2_i64));
            return Some(if (l.v33 == l.v32) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_1ca6a0(&[(l.a2.wrapping_add(88_i64))]);
            return Some(65);
        }
        65 => {
            l.v34 = (l.v32.wrapping_add(1_i64));
            l.v35 = (896_i64.wrapping_mul(l.v33));
            let _ = ((l.v34.wrapping_add(l.v35)), 102_i64);
            let _ = ((l.v34.wrapping_add((l.v35.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v34.wrapping_add((l.v35.wrapping_add(16_i64)))), 14_i64);
            let _ = ((l.v34.wrapping_add((l.v35.wrapping_add(24_i64)))), 15_i64);
            let _ = ((l.v32.wrapping_add(2_i64)), (l.v33.wrapping_add(1_i64)));
            l.v8 = l.v519;
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = sub_a40160(&[l.dest, (l.v9.wrapping_add(360_i64)), 0_i64, 11_i64]);
            return Some(if (l.dest == 255_i64) { 68 } else { 93 });
        }
        68 => {
            l.v36 = (0_i64 as i8);
            return Some(if ((l.v17.wrapping_add(2687_i64)) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(116);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v37 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v17.wrapping_add(304_i64)) == ((0.0_f64).to_bits() as i64)) || ((l.v9.wrapping_add(290_i64)) == 0_i64)) { 73 } else { 77 });
        }
        73 => {
            let _ = ((l.v8.wrapping_add(4590_i64)), 1_i64);
            let _ = ((l.v8.wrapping_add(4048_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(4588_i64)), 0_i64);
            return Some(if ((l.v17.wrapping_add(2689_i64)) != 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(118);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(91);
        }
        77 => {
            let _ = ((l.v8.wrapping_add(4590_i64)), 1_i64);
            let _ = ((l.v8.wrapping_add(4048_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(4588_i64)), 0_i64);
            l.v38 = ((l.v17.wrapping_add(2689_i64)) as i8);
            return Some(if (((l.v36 as i64) & 1_i64) != 0_i64) { 78 } else { 82 });
        }
        78 => {
            return Some(if ((l.v38 as i64) != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 3/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part2(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(90);
        }
        82 => {
            return Some(if ((l.v38 as i64) != 0_i64) { 83 } else { 89 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v42 = (fmax(&[((((1.0_f64).to_bits() as i64).wrapping_sub(fmin(&[({ let _d = (l.v17.wrapping_add(304_i64)); if _d == 0 { 0_i64 } else { (l.v37 as i64).wrapping_div(_d) } }), ((1.0_f64).to_bits() as i64)]))).wrapping_mul(((1.5_f64).to_bits() as i64))), ((0.7_f64).to_bits() as i64)]) as f64);
            return Some(if ((l.a5 as i64) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(124);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(133);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(129);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(match l.dest {
                0_i64 => 95, /* unrecovered variant at 0x1002680 */
                1_i64 => 97, /* unrecovered variant at 0x1002680 */
                2_i64 => 99, /* unrecovered variant at 0x1002680 */
                3_i64 => 107, /* unrecovered variant at 0x1002680 */
                _ => 110, /* unrecovered default arm at 0x1002680 */
            });
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v36 = (0_i64 as i8);
            return Some(112);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v36 = (((((l.dest as u64) >> 8) as u8) as i64) as i8);
            return Some(112);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (l.v638 == ((0.0_f64).to_bits() as i64)) { 100 } else { 101 });
        }
        100 => {
            l.v41 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v639 as i64), 0_i64]), 0_i64]) as i128);
            l.v39 = (((_mm_unpackhi_pd(&[(l.v41 as i64), (l.v41 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v41 as i64).wrapping_add(0_i64)))) as f64);
            return Some(105);
        }
        101 => {
            return Some(if (l.v638 == (0_i64.wrapping_add(1_i64))) { 102 } else { 103 });
        }
        102 => {
            l.v39 = ((((l.v639 as i64) as i32) as i64) as f64);
            return Some(104);
        }
        103 => {
            l.v39 = ((l.v639 as i64) as f64);
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v40 = ((if ((l.v39 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(108);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v40 = ((if ((l.v640 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(108);
        }
        108 => {
            l.v36 = ((if (l.v40 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(112);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v36 = (1_i64 as i8);
            return Some(112);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = sub_f40b00(&[l.dest]);
            return Some(if ((l.v17.wrapping_add(2687_i64)) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(72);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v17.wrapping_add(2689_i64)) != 0_i64) { 117 } else { 128 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(if (((l.v36 as i64) & 1_i64) != 0_i64) { 119 } else { 126 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part3(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1008350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v42 = (fmax(&[(((0.0_f64).to_bits() as i64).wrapping_mul(((1.5_f64).to_bits() as i64))), ((0.7_f64).to_bits() as i64)]) as f64);
            return Some(if ((l.a5 as i64) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(133);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = ((l.v8.wrapping_add(4588_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(4048_i64)), 0_i64);
            return Some(134);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v37 = ((l.v8.wrapping_add(4048_i64)) as f64);
            return Some(84);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v42 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.a5 as i64) != 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(124);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = ((l.v8.wrapping_add(4590_i64)), 1_i64);
            return Some(134);
        }
        134 => {
            l.v43 = ((l.v8.wrapping_add(4064_i64)) as f64);
            l.v44 = (((0.0_f64).to_bits() as i64) as f64);
            l.v527 = ((l.v42 as i64) as f64);
            return Some(if ((l.v43 as i64) == ((0.0_f64).to_bits() as i64)) { 135 } else { 138 });
        }
        135 => {
            return Some(if ((l.v17.wrapping_add(2663_i64)) != 0_i64) { 136 } else { 137 });
        }
        136 => {
            l.v44 = (((l.v17.wrapping_add(326_i64)).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(137);
        }
        137 => {
            return Some(139);
        }
        138 => {
            l.v44 = (((l.v43 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(139);
        }
        139 => {
            l.v520 = ((l.v44 as i64) as f64);
            let _ = ((l.v8.wrapping_add(4064_i64)), (l.v44 as i64));
            let _ = sub_1008350(&[l.v8, l.v9]);
            return Some(if ((l.v579 as i64) < (l.v8.wrapping_add(816_i64))) { 140 } else { 144 });
        }
        140 => {
            return Some(if ((((l.v520 as i64) != ((0.0_f64).to_bits() as i64)) && ({ let _ = ({ l.v46 = 327_i64; (l.v46 as i64) }); ((l.v17.wrapping_add(2663_i64)) != 0_i64) })) || ({ let _ = ({ l.v46 = 55_i64; (l.v46 as i64) }); ((l.v17.wrapping_add(108_i64)) == 1_i64) })) { 141 } else { 142 });
        }
        141 => {
            l.v47 = (((l.v527 as i64).wrapping_mul(((l.v17.wrapping_add(l.v46)).wrapping_mul((l.v45 as i64))))) as f64);
            return Some(143);
        }
        142 => {
            l.v47 = (0_i64 as f64);
            return Some(143);
        }
        143 => {
            let _ = (((l.v8.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul((l.v579 as i64))))), (l.v47 as i64));
            return Some(144);
        }
        144 => {
            l.v48 = (l.a2.wrapping_add(88_i64));
            l.v49 = (l.v48.wrapping_add(2_i64));
            l.v586 = ((l.v45 as i64) as f64);
            return Some(if (l.v49 == l.v48) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_1ca6a0(&[l.v48]);
            return Some(146);
        }
        146 => {
            let _ = (((l.v48.wrapping_add(1_i64)).wrapping_add((896_i64.wrapping_mul(l.v49)))), 56_i64);
            l.v574 = l.v48;
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v49.wrapping_add(1_i64)));
            l.v50 = (l.v8.wrapping_add(3208_i64));
            return Some(if (((l.v50 != 0_i64) && (_InterlockedIncrement64(&[l.v50]) <= 0_i64)) || ((({ l.v51 = (l.v8.wrapping_add(3216_i64)); (l.v51 as i64) }) != 0_i64) && (_InterlockedIncrement64(&[l.v51]) <= 0_i64))) { 147 } else { 148 });
        }
        147 => {
            let _ = BUG(&[]);
            return Some(148);
        }
        148 => {
            l.v52 = (l.v50.wrapping_add(16_i64));
            return Some(if (l.v50 == 0_i64) { 149 } else { 150 });
        }
        149 => {
            l.v52 = 0_i64;
            return Some(150);
        }
        150 => {
            l.v494 = l.v52;
            l.v53 = (l.v51.wrapping_add(16_i64));
            return Some(if (l.v51 == 0_i64) { 151 } else { 152 });
        }
        151 => {
            l.v53 = 0_i64;
            return Some(152);
        }
        152 => {
            l.v560 = l.v53;
            l.v54 = ((l.v8.wrapping_add(3944_i64)) as u64);
            l.v55 = -1_i64;
            return Some(if ((l.v54 as i64) < (l.v8.wrapping_add(696_i64))) { 153 } else { 154 });
        }
        153 => {
            l.v55 = ((l.v8.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v54 as i64)))));
            return Some(154);
        }
        154 => {
            l.v56 = sub_1008560(&[(l.v17.wrapping_add(328_i64)), (l.v17.wrapping_add(329_i64)), l.v494, l.v560, l.v55]);
            return Some(if (0_i64 != 0_i64) { 155 } else { 156 });
        }
        155 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(156);
        }
        156 => {
            return Some(if (l.v56 == 0_i64) { 157 } else { 158 });
        }
        157 => {
            l.v56 = 0_i64;
            return Some(158);
        }
        158 => {
            l.v521 = l.v56;
            l.v57 = ((l.v8.wrapping_add(3944_i64)) as u64);
            l.v58 = -1_i64;
            return Some(if ((l.v57 as i64) < (l.v8.wrapping_add(696_i64))) { 159 } else { 160 });
        }
        159 => {
            l.v58 = ((l.v8.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v57 as i64)))));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part4(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v528 = l.v17;
            l.v609 = l.v50;
            l.v610 = l.v51;
            return Some(if ((l.a5 as i64) != 0_i64) { 161 } else { 163 });
        }
        161 => {
            l.dest = (l.v17.wrapping_add(249_i64));
            let _ = (l.v638, 0_i64);
            let _ = sub_30d440(&[(l.v615 as i64), 0_i64, l.dest]);
            return Some(455);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if ((l.v17.wrapping_add(328_i64)) != 0_i64) { 164 } else { 216 });
        }
        164 => {
            l.v575 = l.v58;
            l.v596 = (l.v17.wrapping_add(329_i64));
            l.v529 = l.v596;
            l.v600 = (l.v17.wrapping_add(328_i64));
            l.i = l.v600;
            return Some(165);
        }
        165 => {
            return Some(if true { 166 } else { 215 });
        }
        166 => {
            l.v60 = (l.i.wrapping_add(180_i64));
            l.x = l.i;
            l.v591 = (l.i.wrapping_add(313_i64));
            l.v61 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v591))));
            l.v62 = -1_i64;
            return Some(168);
        }
        167 => {
            l.i = (l.x.wrapping_add(((4_i64.wrapping_mul(l.v62)).wrapping_add(316_i64))));
            return Some(165);
        }
        168 => {
            return Some(if (l.v61 == 0_i64) { 169 } else { 171 });
        }
        169 => {
            l.v62 = l.v591;
            return Some(211);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v63 = (l.v60.wrapping_add(12_i64));
            l.v64 = ((l.v60.wrapping_add(2_i64)) as u64);
            l.v65 = (((l.v64 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v64 as i64) >= 8_i64) { 172 } else { 173 });
        }
        172 => {
            l.v64 = (8_i64 as u64);
            return Some(173);
        }
        173 => {
            l.v66 = ((l.v65 as i64).wrapping_neg());
            l.v67 = (memcmp(&[0_i64, (l.v60.wrapping_add(1_i64)), (l.v64 as i64)]) as i32);
            return Some(if ((l.v67 as i64) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v66 = (l.v67 as i64);
            return Some(175);
        }
        175 => {
            l.v68 = (((if (l.v66 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v66 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v62 = (l.v62 as i64).wrapping_add(1_i64) as i64;
            l.v61 = (l.v61 as i64).wrapping_sub(24_i64);
            l.v60 = l.v63;
            return Some(if ((l.v68 as i64) == 1_i64) { 168 } else { 176 });
        }
        176 => {
            return Some(if ((l.v68 as i64) == 0_i64) { 177 } else { 210 });
        }
        177 => {
            l.v69 = (16_i64.wrapping_mul(l.v62));
            l.v17 = l.v528;
            l.v70 = (l.x.wrapping_add(l.v69));
            return Some(match (((l.x.wrapping_add(l.v69)) as u8) as i64) {
                0_i64 => 179, /* unrecovered variant at 0x1002680 */
                1_i64 => 184, /* unrecovered variant at 0x1002680 */
                2_i64 => 186, /* unrecovered variant at 0x1002680 */
                3_i64 => 194, /* unrecovered variant at 0x1002680 */
                _ => 204, /* unrecovered default arm at 0x1002680 */
            });
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v71 = sub_1008560(&[l.v600, l.v596, l.v494, l.v560, l.v575]);
            l.v58 = l.v575;
            l.v494 = l.v71;
            return Some(if (l.v71 == 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(230);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(373);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v76 = ((l.v70.wrapping_add(1_i64)) as i8);
            return Some(196);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v73 = (l.v70.wrapping_add(1_i64));
            return Some(if (l.v73 != 0_i64) { 187 } else { 191 });
        }
        187 => {
            return Some(if (l.v73 == 1_i64) { 188 } else { 189 });
        }
        188 => {
            l.v74 = ((l.v70.wrapping_add(2_i64)) as f64);
            return Some(190);
        }
        189 => {
            l.v74 = ((l.v70.wrapping_add(2_i64)) as f64);
            return Some(190);
        }
        190 => {
            return Some(192);
        }
        191 => {
            l.v77 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v70.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v74 = (((_mm_unpackhi_pd(&[(l.v77 as i64), (l.v77 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v77 as i64).wrapping_add(0_i64)))) as f64);
            return Some(192);
        }
        192 => {
            l.v75 = ((if ((l.v74 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(195);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v75 = ((if ((l.v70.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(195);
        }
        195 => {
            l.v76 = ((if (l.v75 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(196);
        }
        196 => {
            l.v494 = sub_1008560(&[l.v600, l.v596, l.v494, l.v560, l.v575]);
            return Some(if (l.v494 != 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(373);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v58 = l.v575;
            return Some(if ((l.v76 as i64) != 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part5(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1008560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a70430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(395);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(230);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v494 = sub_1008560(&[l.v600, l.v596, l.v494, l.v560, l.v575]);
            return Some(if (l.v494 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(395);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(373);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v17 = l.v528;
            return Some(if (l.v529 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(215);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v529 = (l.v529 as i64).wrapping_sub(1_i64) as i64;
            return Some(165);
        }
        215 => {
            l.v78 = sub_1008560(&[l.v600, l.v596, l.v494, l.v560, l.v575]);
            l.v58 = l.v575;
            l.v494 = l.v78;
            return Some(228);
        }
        216 => {
            l.v72 = (l.v58 as f64);
            return Some(if ((l.v50 == 0_i64) || (((l.v50.wrapping_add(64_i64)) != 1_i64) || (((l.v50.wrapping_add(72_i64)).wrapping_add(((-1.0_f64).to_bits() as i64))) != (l.v72 as i64)))) { 217 } else { 227 });
        }
        217 => {
            return Some(if (l.v51 == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(230);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.v51.wrapping_add(64_i64)) != 1_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(230);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v494 = l.v560;
            return Some(if (((l.v51.wrapping_add(72_i64)).wrapping_add(((-1.0_f64).to_bits() as i64))) != (l.v72 as i64)) { 224 } else { 226 });
        }
        224 => {
            return Some(230);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if (l.v494 == 0_i64) { 229 } else { 372 });
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(if (l.v58 < 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(356);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v576 = (l.v58 as i32);
            l.v89 = sub_a70430(&[l.v58, 0_i64]);
            return Some(if (l.v89 == 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(356);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v90 = l.v89;
            return Some(if (l.v89 == 0_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(356);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.xb = l.v89;
            l.j = (l.v89.wrapping_add(1_i64));
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part6(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if true { 241 } else { 371 });
        }
        241 => {
            l.v91 = (l.v90.wrapping_add(360_i64));
            l.v562 = (l.v90.wrapping_add(626_i64));
            l.v92 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v562))));
            l.v93 = -1_i64;
            return Some(243);
        }
        242 => {
            l.j = (l.j as i64).wrapping_sub(1_i64) as i64;
            return Some(240);
        }
        243 => {
            return Some(if (l.v92 == 0_i64) { 244 } else { 246 });
        }
        244 => {
            l.v93 = l.v562;
            return Some(367);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v94 = (l.v91.wrapping_add(24_i64));
            l.v95 = ((l.v91.wrapping_add(16_i64)) as u64);
            l.v96 = (((l.v95 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v95 as i64) >= 6_i64) { 247 } else { 248 });
        }
        247 => {
            l.v95 = (6_i64 as u64);
            return Some(248);
        }
        248 => {
            l.v97 = ((l.v96 as i64).wrapping_neg());
            l.v98 = (memcmp(&[0_i64, (l.v91.wrapping_add(8_i64)), (l.v95 as i64)]) as i32);
            return Some(if ((l.v98 as i64) != 0_i64) { 249 } else { 250 });
        }
        249 => {
            l.v97 = (l.v98 as i64);
            return Some(250);
        }
        250 => {
            l.v99 = (((if (l.v97 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v97 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v93 = (l.v93 as i64).wrapping_add(1_i64) as i64;
            l.v92 = (l.v92 as i64).wrapping_sub(24_i64);
            l.v91 = l.v94;
            return Some(if ((l.v99 as i64) == 1_i64) { 243 } else { 251 });
        }
        251 => {
            return Some(if ((l.v99 as i64) == 0_i64) { 252 } else { 366 });
        }
        252 => {
            l.v113 = ((32_i64.wrapping_mul(l.v93)).wrapping_add(l.v90));
            l.v114 = (0_i64 as f64);
            l.v17 = l.v528;
            l.v115 = (l.v113 as i32);
            return Some(if ((l.v115 as i64) == 4_i64) { 253 } else { 266 });
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(if true { 255 } else { 262 });
        }
        255 => {
            l.v116 = (l.v113.wrapping_add(3_i64));
            return Some(if (l.v116 != 1_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(262);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v113 = (l.v113.wrapping_add(2_i64));
            l.v115 = (l.v113 as i32);
            return Some(if ((l.v115 as i64) != 4_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(267);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(254);
        }
        262 => {
            l.v117 = ((l.v576 as i64) as i32);
            return Some(if (l.v116 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v114 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(265);
        }
        265 => {
            return Some(286);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v117 = ((l.v576 as i64) as i32);
            return Some(match (l.v115 as i64) {
                0_i64 => 269, /* unrecovered variant at 0x1002680 */
                1_i64 => 271, /* unrecovered variant at 0x1002680 */
                2_i64 => 273, /* unrecovered variant at 0x1002680 */
                3_i64 => 281, /* unrecovered variant at 0x1002680 */
                5_i64 => 283, /* unrecovered variant at 0x1002680 */
                _ => 285, /* unrecovered default arm at 0x1002680 */
            });
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(264);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v114 = ((l.v113.wrapping_add(1_i64)) as f64);
            return Some(285);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v120 = (l.v113.wrapping_add(1_i64));
            return Some(if (l.v120 != 0_i64) { 274 } else { 278 });
        }
        274 => {
            return Some(if (l.v120 == 1_i64) { 275 } else { 276 });
        }
        275 => {
            l.v114 = ((l.v113.wrapping_add(2_i64)) as f64);
            return Some(277);
        }
        276 => {
            l.v114 = ((l.v113.wrapping_add(2_i64)) as f64);
            return Some(277);
        }
        277 => {
            return Some(279);
        }
        278 => {
            l.v122 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v113.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v114 = (((_mm_unpackhi_pd(&[(l.v122 as i64), (l.v122 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v122 as i64).wrapping_add(0_i64)))) as f64);
            return Some(279);
        }
        279 => {
            return Some(285);
        }
        _ => None,
    }
}

// split-helper 8/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part7(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v114 = (sub_a05bb0(&[(l.v113.wrapping_add(2_i64)), (l.v113.wrapping_add(3_i64)), 0_i64]) as f64);
            l.v117 = ((l.v576 as i64) as i32);
            return Some(285);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(285);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(if (((l.v114 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) != (l.v117 as i64)) { 287 } else { 289 });
        }
        287 => {
            return Some(356);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v498 = l.xb;
            return Some(if (l.xb == 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(356);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v593 = (l.xb.wrapping_add(1_i64));
            l.xd = l.v593;
            l.k = l.v498;
            return Some(293);
        }
        293 => {
            return Some(if true { 294 } else { 365 });
        }
        294 => {
            l.v124 = (l.k.wrapping_add(360_i64));
            l.v565 = l.k;
            l.v531 = (l.k.wrapping_add(626_i64));
            l.v125 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v531))));
            l.v126 = -1_i64;
            return Some(296);
        }
        295 => {
            l.k = (l.v565.wrapping_add(((8_i64.wrapping_mul(l.v126)).wrapping_add(632_i64))));
            return Some(293);
        }
        296 => {
            return Some(if (l.v125 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            l.v126 = l.v531;
            return Some(334);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v127 = (l.v124.wrapping_add(24_i64));
            l.v128 = ((l.v124.wrapping_add(16_i64)) as u64);
            l.v129 = (((l.v128 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v128 as i64) >= 5_i64) { 300 } else { 301 });
        }
        300 => {
            l.v128 = (5_i64 as u64);
            return Some(301);
        }
        301 => {
            l.v130 = ((l.v129 as i64).wrapping_neg());
            l.v131 = (memcmp(&[0_i64, (l.v124.wrapping_add(8_i64)), (l.v128 as i64)]) as i32);
            return Some(if ((l.v131 as i64) != 0_i64) { 302 } else { 303 });
        }
        302 => {
            l.v130 = (l.v131 as i64);
            return Some(303);
        }
        303 => {
            l.v132 = (((if (l.v130 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v130 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v126 = (l.v126 as i64).wrapping_add(1_i64) as i64;
            l.v125 = (l.v125 as i64).wrapping_sub(24_i64);
            l.v124 = l.v127;
            return Some(if ((l.v132 as i64) == 1_i64) { 296 } else { 304 });
        }
        304 => {
            l.v17 = l.v528;
            return Some(if ((l.v132 as i64) == 0_i64) { 305 } else { 333 });
        }
        305 => {
            l.v133 = (32_i64.wrapping_mul(l.v126));
            l.v134 = (l.v133.wrapping_add(l.v565));
            return Some(match (l.v565.wrapping_add(l.v133)) {
                0_i64 => 307, /* unrecovered variant at 0x1002680 */
                1_i64 => 309, /* unrecovered variant at 0x1002680 */
                2_i64 => 314, /* unrecovered variant at 0x1002680 */
                3_i64 => 325, /* unrecovered variant at 0x1002680 */
                _ => 330, /* unrecovered default arm at 0x1002680 */
            });
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(336);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(if ((l.v134.wrapping_add(1_i64)) != 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(356);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(336);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v135 = (l.v134.wrapping_add(8_i64));
            return Some(if (l.v135 != 0_i64) { 315 } else { 319 });
        }
        315 => {
            return Some(if (l.v135 == 1_i64) { 316 } else { 317 });
        }
        316 => {
            l.v136 = ((l.v134.wrapping_add(16_i64)) as f64);
            return Some(318);
        }
        317 => {
            l.v136 = ((l.v134.wrapping_add(16_i64)) as f64);
            return Some(318);
        }
        318 => {
            return Some(320);
        }
        319 => {
            l.v137 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v134.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v136 = (((_mm_unpackhi_pd(&[(l.v137 as i64), (l.v137 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v137 as i64).wrapping_add(0_i64)))) as f64);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part8(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(if ((l.v136 as i64) == ((0.0_f64).to_bits() as i64)) { 321 } else { 323 });
        }
        321 => {
            return Some(336);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(356);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(if ((l.v134.wrapping_add(24_i64)) == 0_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(336);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(356);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(356);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(if (l.xd == 0_i64) { 335 } else { 364 });
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.m = l.v498;
            return Some(337);
        }
        337 => {
            return Some(if true { 338 } else { 363 });
        }
        338 => {
            l.v139 = (l.m.wrapping_add(360_i64));
            l.v499 = l.m;
            l.v566 = (l.m.wrapping_add(626_i64));
            l.v140 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v566))));
            l.v141 = -1_i64;
            return Some(340);
        }
        339 => {
            l.m = (l.v499.wrapping_add(((8_i64.wrapping_mul(l.v141)).wrapping_add(632_i64))));
            return Some(337);
        }
        340 => {
            return Some(if (l.v140 == 0_i64) { 341 } else { 343 });
        }
        341 => {
            l.v141 = l.v566;
            l.v17 = l.v528;
            return Some(359);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v142 = (l.v139.wrapping_add(24_i64));
            l.v143 = ((l.v139.wrapping_add(16_i64)) as u64);
            l.v144 = (((l.v143 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v143 as i64) >= 3_i64) { 344 } else { 345 });
        }
        344 => {
            l.v143 = (3_i64 as u64);
            return Some(345);
        }
        345 => {
            l.v145 = ((l.v144 as i64).wrapping_neg());
            l.v146 = (memcmp(&[0_i64, (l.v139.wrapping_add(8_i64)), (l.v143 as i64)]) as i32);
            return Some(if ((l.v146 as i64) != 0_i64) { 346 } else { 347 });
        }
        346 => {
            l.v145 = (l.v146 as i64);
            return Some(347);
        }
        347 => {
            l.v147 = (((if (l.v145 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v145 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v141 = (l.v141 as i64).wrapping_add(1_i64) as i64;
            l.v140 = (l.v140 as i64).wrapping_sub(24_i64);
            l.v139 = l.v142;
            return Some(if ((l.v147 as i64) == 1_i64) { 340 } else { 348 });
        }
        348 => {
            l.v17 = l.v528;
            return Some(if ((l.v147 as i64) == 0_i64) { 349 } else { 358 });
        }
        349 => {
            l.v148 = (32_i64.wrapping_mul(l.v141));
            return Some(if ((l.v499.wrapping_add(l.v148)) != 0_i64) { 350 } else { 355 });
        }
        350 => {
            let _ = sub_a06f70(&[l.src, (l.v148.wrapping_add(l.v499))]);
            l.v8 = l.v519;
            return Some(if ((l.src.wrapping_add(0_i64)) != -1_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(452);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(395);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            let _ = ((l.src.wrapping_add(0_i64)), -1_i64);
            return Some(395);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v18 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part9(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        360 => {
            return Some(356);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(337);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.xd = (l.xd as i64).wrapping_sub(1_i64) as i64;
            return Some(293);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v17 = l.v528;
            return Some(if (l.j == 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(356);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v90 = (l.v90.wrapping_add(((8_i64.wrapping_mul(l.v93)).wrapping_add(632_i64))));
            return Some(240);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v561 = (l.v494.wrapping_add(224_i64));
            return Some(if (l.v561 == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(395);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v592 = (l.v494.wrapping_add(232_i64));
            l.xa = l.v592;
            l.v79 = (l.v494.wrapping_add(224_i64));
            return Some(377);
        }
        377 => {
            l.v80 = (l.v79.wrapping_add(360_i64));
            l.v495 = l.v79;
            l.v530 = (l.v79.wrapping_add(626_i64));
            l.v81 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v530))));
            l.v82 = -1_i64;
            return Some(378);
        }
        378 => {
            return Some(if (l.v81 == 0_i64) { 379 } else { 385 });
        }
        379 => {
            l.v82 = l.v530;
            return Some(380);
        }
        380 => {
            return Some(if (l.xa == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(395);
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.xa = (l.xa as i64).wrapping_sub(1_i64) as i64;
            l.v79 = (l.v495.wrapping_add(((8_i64.wrapping_mul(l.v82)).wrapping_add(632_i64))));
            return Some(377);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v83 = (l.v80.wrapping_add(24_i64));
            l.v84 = ((l.v80.wrapping_add(16_i64)) as u64);
            l.v85 = (((l.v84 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v84 as i64) >= 3_i64) { 386 } else { 387 });
        }
        386 => {
            l.v84 = (3_i64 as u64);
            return Some(387);
        }
        387 => {
            l.v86 = ((l.v85 as i64).wrapping_neg());
            l.v87 = (memcmp(&[0_i64, (l.v80.wrapping_add(8_i64)), (l.v84 as i64)]) as i32);
            return Some(if ((l.v87 as i64) != 0_i64) { 388 } else { 389 });
        }
        388 => {
            l.v86 = (l.v87 as i64);
            return Some(389);
        }
        389 => {
            l.v88 = (((if (l.v86 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v86 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v82 = (l.v82 as i64).wrapping_add(1_i64) as i64;
            l.v81 = (l.v81 as i64).wrapping_sub(24_i64);
            l.v80 = l.v83;
            l.v17 = l.v528;
            return Some(if ((l.v88 as i64) == 1_i64) { 378 } else { 390 });
        }
        390 => {
            l.v8 = l.v519;
            return Some(if ((l.v88 as i64) != 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(380);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v100 = (32_i64.wrapping_mul(l.v82));
            return Some(if ((l.v495.wrapping_add(l.v100)) == 0_i64) { 394 } else { 404 });
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v149 = ((l.v17.wrapping_add(251_i64)) as u64);
            return Some(if ((l.v149 as i64) != 0_i64) { 396 } else { 401 });
        }
        396 => {
            l.v150 = (l.v17.wrapping_add(250_i64));
            l.v151 = malloc(&[(l.v149 as i64)]);
            return Some(if (l.v151 == 0_i64) { 397 } else { 400 });
        }
        397 => {
            let _ = sub_16c973(&[1_i64, (l.v149 as i64)]);
            return Some(398);
        }
        398 => {
            let _ = sub_16c973(&[8_i64, 3200_i64]);
            return Some(560);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part10(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v152 = l.v151;
            let _ = memcpy(&[l.v151, l.v150, (l.v149 as i64)]);
            return Some(402);
        }
        401 => {
            l.v152 = (0_i64.wrapping_add(1_i64));
            return Some(402);
        }
        402 => {
            l.v615 = ((l.v149 as i64) as u64);
            l.s2 = l.v152;
            l.n = ((l.v149 as i64) as u64);
            l.v8 = l.v519;
            return Some(455);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v497 = (l.v100.wrapping_add(l.v495));
            l.ii = l.v561;
            return Some(405);
        }
        405 => {
            return Some(if true { 406 } else { 450 });
        }
        406 => {
            l.v102 = (l.ii.wrapping_add(360_i64));
            l.v563 = l.ii;
            l.xc = (l.ii.wrapping_add(626_i64));
            l.v103 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.xc))));
            l.v104 = -1_i64;
            return Some(408);
        }
        407 => {
            l.ii = (l.v563.wrapping_add(((8_i64.wrapping_mul(l.v104)).wrapping_add(632_i64))));
            return Some(405);
        }
        408 => {
            return Some(if (l.v103 == 0_i64) { 409 } else { 411 });
        }
        409 => {
            l.v104 = l.xc;
            l.v17 = l.v528;
            return Some(446);
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.v105 = (l.v102.wrapping_add(24_i64));
            l.v106 = ((l.v102.wrapping_add(16_i64)) as u64);
            l.v107 = (((l.v106 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v106 as i64) >= 5_i64) { 412 } else { 413 });
        }
        412 => {
            l.v106 = (5_i64 as u64);
            return Some(413);
        }
        413 => {
            l.v108 = ((l.v107 as i64).wrapping_neg());
            l.v109 = (memcmp(&[0_i64, (l.v102.wrapping_add(8_i64)), (l.v106 as i64)]) as i32);
            return Some(if ((l.v109 as i64) != 0_i64) { 414 } else { 415 });
        }
        414 => {
            l.v108 = (l.v109 as i64);
            return Some(415);
        }
        415 => {
            l.v110 = (((if (l.v108 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v108 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v104 = (l.v104 as i64).wrapping_add(1_i64) as i64;
            l.v103 = (l.v103 as i64).wrapping_sub(24_i64);
            l.v102 = l.v105;
            l.v8 = l.v519;
            return Some(if ((l.v110 as i64) == 1_i64) { 408 } else { 416 });
        }
        416 => {
            l.v17 = l.v528;
            return Some(if ((l.v110 as i64) == 0_i64) { 417 } else { 445 });
        }
        417 => {
            l.v111 = (32_i64.wrapping_mul(l.v104));
            l.v112 = (l.v563.wrapping_add(l.v111));
            l.v564 = (l.v111.wrapping_add(l.v563));
            return Some(match l.v112 {
                0_i64 => 419, /* unrecovered variant at 0x1002680 */
                1_i64 => 421, /* unrecovered variant at 0x1002680 */
                2_i64 => 426, /* unrecovered variant at 0x1002680 */
                3_i64 => 437, /* unrecovered variant at 0x1002680 */
                _ => 442, /* unrecovered default arm at 0x1002680 */
            });
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(451);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(if ((l.v564.wrapping_add(1_i64)) != 0_i64) { 422 } else { 424 });
        }
        422 => {
            return Some(395);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(451);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v118 = (l.v564.wrapping_add(8_i64));
            return Some(if (l.v118 == 2_i64) { 427 } else { 428 });
        }
        427 => {
            l.v119 = ((l.v564.wrapping_add(16_i64)) as f64);
            return Some(432);
        }
        428 => {
            return Some(if (l.v118 == 1_i64) { 429 } else { 430 });
        }
        429 => {
            l.v119 = ((l.v564.wrapping_add(16_i64)) as f64);
            return Some(431);
        }
        430 => {
            l.v121 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v564.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v119 = (((_mm_unpackhi_pd(&[(l.v121 as i64), (l.v121 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v121 as i64).wrapping_add(0_i64)))) as f64);
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if ((l.v119 as i64) == ((0.0_f64).to_bits() as i64)) { 433 } else { 435 });
        }
        433 => {
            return Some(451);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(395);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(if ((l.v564.wrapping_add(24_i64)) == 0_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(451);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part11(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(395);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(395);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v18 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(450);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(405);
        }
        450 => {
            return Some(451);
        }
        451 => {
            let _ = sub_a06f70(&[l.src, l.v497]);
            return Some(452);
        }
        452 => {
            let _ = qmemcpy(&[l.ptr, l.src, 24_i64]);
            l.dest = (l.v17.wrapping_add(249_i64));
            let _ = (l.v638, 0_i64);
            l.v639 = (l.ptr as f64);
            l.v640 = (0_i64 as f64);
            let _ = sub_30d440(&[(l.v615 as i64), 0_i64, l.dest]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v613 = (l.v8.wrapping_add(3208_i64));
            l.v153 = l.s2;
            l.v154 = (l.n as i64);
            l.v155 = 8_i64;
            return Some(456);
        }
        456 => {
            return Some(if true { 457 } else { 466 });
        }
        457 => {
            return Some(if ((0_i64.wrapping_add(l.v155)) == l.v154) { 458 } else { 462 });
        }
        458 => {
            l.v156 = (0_i64.wrapping_add((l.v155.wrapping_sub(8_i64))));
            return Some(if (bcmp(&[l.v156, l.v153, l.v154]) == 0_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(466);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v155 = (l.v155 as i64).wrapping_add(16_i64);
            return Some(if (l.v155 == 6472_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(472);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(456);
        }
        466 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 467 } else { 468 });
        }
        467 => {
            l.v159 = __readfsqword(&[4294965408_i64]);
            l.v160 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(469);
        }
        468 => {
            l.v159 = sub_a6f8f0(&[(l.v157 as i64), (l.v158 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(469);
        }
        469 => {
            l.v161 = ((l.v159 ^ ((l.v159.wrapping_shl((23_i64 as u32))) ^ ((l.v160 as i64) ^ (((l.v160 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v159 ^ (l.v159.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            let _ = __writefsqword(&[4294965408_i64, (l.v160 as i64)]);
            l.v162 = ((((l.v160 as i64).wrapping_add(l.v159)).wrapping_shr((11_i64 as u32))) as u64);
            l.v163 = ((((l.v162 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.2000000000000001_f64).to_bits() as i64))))).wrapping_add(((0.9_f64).to_bits() as i64))) as f64);
            let _ = __writefsqword(&[4294965416_i64, (l.v161 as i64)]);
            l.v164 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v164 == l.v574) { 470 } else { 471 });
        }
        470 => {
            l.v501 = ((((l.v162 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.2000000000000001_f64).to_bits() as i64))))).wrapping_add(((0.9_f64).to_bits() as i64))) as f64);
            let _ = sub_1ca6a0(&[l.v574]);
            l.v163 = ((l.v501 as i64) as f64);
            return Some(471);
        }
        471 => {
            l.v165 = (l.v574.wrapping_add(1_i64));
            l.v166 = (896_i64.wrapping_mul(l.v164));
            let _ = ((l.v165.wrapping_add(l.v166)), 5_i64);
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(8_i64)))), -1_i64);
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(16_i64)))), l.v156);
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(24_i64)))), l.v154);
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(32_i64)))), 4605831338911806259_i64);
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(40_i64)))), (l.v163 as i64));
            let _ = ((l.v165.wrapping_add((l.v166.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v164.wrapping_add(1_i64)));
            return Some(472);
        }
        472 => {
            return Some(if ((l.v528.wrapping_add(116_i64)) == 1_i64) { 473 } else { 474 });
        }
        473 => {
            l.v167 = ((l.v528.wrapping_add(59_i64)) as f64);
            return Some(475);
        }
        474 => {
            l.v167 = (0_i64 as f64);
            return Some(475);
        }
        475 => {
            l.v168 = l.v519;
            l.v169 = l.v573;
            l.v170 = l.v521;
            return Some(if ((l.a5 as i64) != 0_i64) { 476 } else { 477 });
        }
        476 => {
            l.v167 = (((l.v167 as i64).wrapping_mul(((3.5_f64).to_bits() as i64))) as f64);
            return Some(477);
        }
        477 => {
            let _ = ((l.v519.wrapping_add(4040_i64)), ((l.v167 as i64).wrapping_add((l.v519.wrapping_add(4040_i64)))));
            let _ = sub_1008770(&[l.v519, l.a2]);
            return Some(if ((l.v519.wrapping_add(4546_i64)) != 0_i64) { 478 } else { 498 });
        }
        478 => {
            return Some(if (((l.v519.wrapping_add(4550_i64)) == 1_i64) && ((l.v519.wrapping_add(4556_i64)) != 0_i64)) { 479 } else { 482 });
        }
        479 => {
            l.v177 = ((l.v519.wrapping_add(4528_i64)) as i32);
            l.v178 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v178 == l.v574) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part12(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008db0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = sub_1ca6a0(&[l.v574]);
            return Some(481);
        }
        481 => {
            l.v179 = (l.v574.wrapping_add(1_i64));
            l.v180 = (896_i64.wrapping_mul(l.v178));
            let _ = ((l.v179.wrapping_add(l.v180)), 21_i64);
            l.v171 = 4607182418800017408_i64;
            let _ = ((l.v179.wrapping_add((l.v180.wrapping_add(8_i64)))), 4607182418800017408_i64);
            let _ = ((l.v179.wrapping_add((l.v180.wrapping_add(16_i64)))), (l.v177 as i64));
            let _ = ((l.v179.wrapping_add((l.v180.wrapping_add(20_i64)))), 5_i64);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v178.wrapping_add(1_i64)));
            l.v170 = l.v521;
            return Some(482);
        }
        482 => {
            return Some(if ((l.v511 as i64) != 0_i64) { 483 } else { 493 });
        }
        483 => {
            l.v181 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v528.wrapping_add(108_i64)) == 1_i64) { 484 } else { 485 });
        }
        484 => {
            l.v181 = ((l.v528.wrapping_add(55_i64)) as f64);
            return Some(485);
        }
        485 => {
            let _ = sub_1008a40(&[l.v635, (l.v170.wrapping_add(28_i64)), (l.v170.wrapping_add(29_i64)), 0_i64, 7_i64, ({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v181 as i64).wrapping_div(_d) } })]);
            return Some(if (l.v636 != 0_i64) { 486 } else { 489 });
        }
        486 => {
            l.v182 = ((l.v519.wrapping_add(4528_i64)) as i32);
            l.v183 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v183 == l.v574) { 487 } else { 488 });
        }
        487 => {
            let _ = sub_1ca6a0(&[l.v574]);
            return Some(488);
        }
        488 => {
            l.v184 = (l.v574.wrapping_add(1_i64));
            l.v185 = (896_i64.wrapping_mul(l.v183));
            let _ = ((l.v184.wrapping_add(l.v185)), 26_i64);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(8_i64)))), l.v635);
            l.v171 = l.v636;
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(24_i64)))), l.v636);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(32_i64)))), (l.v182 as i64));
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v183.wrapping_add(1_i64)));
            l.v170 = l.v521;
            return Some(492);
        }
        489 => {
            return Some(if ((l.v635.wrapping_add(0_i64)) != 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = free(&[(l.v635.wrapping_add(1_i64))]);
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(if (((l.v519.wrapping_add(4568_i64)) == 0_i64) && (sub_1008db0(&[l.v613, (l.v170.wrapping_add(28_i64)), (l.v170.wrapping_add(29_i64))]) != 0_i64)) { 494 } else { 497 });
        }
        494 => {
            l.v186 = ((l.v519.wrapping_add(4528_i64)) as i32);
            l.v187 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v187 == l.v574) { 495 } else { 496 });
        }
        495 => {
            let _ = sub_1ca6a0(&[l.v574]);
            return Some(496);
        }
        496 => {
            l.v188 = (l.v574.wrapping_add(1_i64));
            l.v189 = (896_i64.wrapping_mul(l.v187));
            let _ = ((l.v188.wrapping_add(l.v189)), 28_i64);
            l.v171 = (l.v579 as i64);
            let _ = ((l.v188.wrapping_add((l.v189.wrapping_add(8_i64)))), (l.v579 as i64));
            let _ = ((l.v188.wrapping_add((l.v189.wrapping_add(16_i64)))), (l.v186 as i64));
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v187.wrapping_add(1_i64)));
            return Some(497);
        }
        497 => {
            return Some(498);
        }
        498 => {
            l.v190 = (l.v519.wrapping_add(3200_i64));
            return Some(if (l.v190 >= 0_i64) { 499 } else { 511 });
        }
        499 => {
            l.v191 = (l.v573.wrapping_add(344_i64));
            return Some(if (l.v190 < (l.v191.wrapping_add(32_i64))) { 500 } else { 510 });
        }
        500 => {
            let _ = (0_i64, ((l.v191.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v190)))));
            return Some(if (0_i64 != 0_i64) { 501 } else { 503 });
        }
        501 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(515);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v193 = (1_i64 as i8);
            return Some(if ((l.v519.wrapping_add(4546_i64)) != 0_i64) { 505 } else { 507 });
        }
        505 => {
            return Some(519);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(508);
        }
        508 => {
            l.xe = (1_i64 as i8);
            return Some(521);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(511);
        }
        511 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 512 } else { 514 });
        }
        512 => {
            return Some(504);
        }
        513 => {
            return Some(514);
        }
        514 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(515);
        }
        515 => {
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v193 = (1_i64 as i8);
            return Some(if ((l.v519.wrapping_add(4546_i64)) == 0_i64) { 516 } else { 518 });
        }
        516 => {
            return Some(508);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v194 = ((0_i64.wrapping_add(46_i64)) as f64);
            l.v171 = ((l.a2.wrapping_add(128_i64)).wrapping_add(120_i64));
            l.v171 = (((((l.v171 as i64) >> 8) << 8) | (((l.v171 ^ 1_i64) as u8) as i64)));
            l.xe = (l.v171 as i8);
            return Some(if ((((l.a2.wrapping_add(128_i64)).wrapping_add(120_i64)) & (if ((l.v194 as i64) != ((2.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) == 0_i64) { 520 } else { 574 });
        }
        _ => None,
    }
}

// split-helper 14/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part13(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100aa70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100fe00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f43ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            l.v195 = l.v521;
            return Some(if ((l.v528.wrapping_add(1472_i64)) == 0_i64) { 522 } else { 524 });
        }
        522 => {
            return Some(599);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(if ((l.v528.wrapping_add(185_i64)) == ((0.0_f64).to_bits() as i64)) { 526 } else { 528 });
        }
        526 => {
            return Some(599);
        }
        527 => {
            return Some(528);
        }
        528 => {
            l.v206 = l.v609;
            return Some(if ((l.v519.wrapping_add(4550_i64)) != 1_i64) { 529 } else { 531 });
        }
        529 => {
            return Some(567);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v207 = ((l.a2.wrapping_add(64_i64)).wrapping_add(336_i64));
            l.v208 = ((l.v519.wrapping_add(3944_i64)) as u64);
            return Some(if (((l.v208 as i64) < (l.v519.wrapping_add(720_i64))) && ((((l.v519.wrapping_add(712_i64)).wrapping_add((4_i64.wrapping_mul((l.v208 as i64))))) != 0_i64) && ((l.v208 as i64) < (l.v519.wrapping_add(696_i64))))) { 532 } else { 542 });
        }
        532 => {
            l.v209 = ((l.v519.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v208 as i64)))));
            return Some(if (l.v209 == (l.v519.wrapping_add(3952_i64))) { 533 } else { 541 });
        }
        533 => {
            l.v210 = (0_i64 as u64);
            return Some(if (l.v209 > 0_i64) { 534 } else { 535 });
        }
        534 => {
            l.v210 = (l.v209 as u64);
            return Some(535);
        }
        535 => {
            return Some(if (0_i64 != 0_i64) { 536 } else { 537 });
        }
        536 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(537);
        }
        537 => {
            l.v18 = ((if ((l.v210 as i64) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v206 = l.v609;
            return Some(if ((l.v18 as i64) != 0_i64) { 538 } else { 540 });
        }
        538 => {
            return Some(552);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.v211 = (l.v519.wrapping_add(3952_i64));
            return Some(if ((l.v211 < 0_i64) || (l.v211 >= (l.v207.wrapping_add(32_i64)))) { 543 } else { 547 });
        }
        543 => {
            return Some(if (0_i64 == 0_i64) { 544 } else { 546 });
        }
        544 => {
            return Some(552);
        }
        545 => {
            return Some(546);
        }
        546 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(551);
        }
        547 => {
            return Some(if (0_i64 == 0_i64) { 548 } else { 550 });
        }
        548 => {
            return Some(552);
        }
        549 => {
            return Some(550);
        }
        550 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(551);
        }
        551 => {
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(552);
        }
        552 => {
            l.v608 = ((l.v519.wrapping_add(3552_i64)) as f64);
            l.v526 = (((l.v519.wrapping_add(3480_i64)).wrapping_add(((l.v519.wrapping_add(3576_i64)).wrapping_add(((-1.5_f64).to_bits() as i64))))) as f64);
            let _ = sincos(&[((l.v519.wrapping_add(3544_i64)).wrapping_add(((3.141592653589793_f64).to_bits() as i64))), (l.v630 as i64), (l.v629 as i64)]);
            let _ = sincos(&[(l.v608 as i64), (l.v632 as i64), (l.v631 as i64)]);
            l.dest = 0_i64;
            l.v638 = 0_i64;
            l.v639 = (((0.0_f64).to_bits() as i64) as f64);
            l.v483 = (l.a2.wrapping_add(72_i64));
            l.v484 = (l.a2.wrapping_add(80_i64));
            let _ = sub_100aa70(&[l.v483, l.v484, 1_i64, 0_i64, l.dest, (l.v519.wrapping_add(3472_i64)), (l.v526 as i64), (l.v519.wrapping_add(3488_i64))]);
            return Some(if ((l.v639 as i64) != ((0.0_f64).to_bits() as i64)) { 553 } else { 564 });
        }
        553 => {
            return Some(if ((l.v639 as i64) != 1_i64) { 554 } else { 558 });
        }
        554 => {
            return Some(if ((l.v639 as i64) >= 21_i64) { 555 } else { 556 });
        }
        555 => {
            let _ = sub_f43ac0(&[l.v638]);
            return Some(557);
        }
        556 => {
            let _ = sub_100fe00(&[l.v638]);
            return Some(557);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(if ((l.v639 as i64) == ((0.0_f64).to_bits() as i64)) { 559 } else { 561 });
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part14(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1009a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ff56c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(561);
        }
        561 => {
            return Some(if ((l.v638.wrapping_add(8_i64)) == 1_i64) { 562 } else { 563 });
        }
        562 => {
            let _ = ({ let _ = l.v483; (l.v638.wrapping_add(9_i64)) });
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(if (l.dest != 0_i64) { 565 } else { 566 });
        }
        565 => {
            let _ = free(&[l.v638]);
            return Some(566);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(if ((l.v615 as i64) != 0_i64) { 568 } else { 569 });
        }
        568 => {
            let _ = free(&[l.s2]);
            return Some(569);
        }
        569 => {
            l.v475 = l.v610;
            return Some(if (l.v610 == 0_i64) { 570 } else { 572 });
        }
        570 => {
            return Some(1229);
        }
        571 => {
            return Some(572);
        }
        572 => {
            return Some(1225);
        }
        573 => {
            return Some(574);
        }
        574 => {
            l.v195 = l.v521;
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 575 } else { 576 });
        }
        575 => {
            l.v196 = __readfsqword(&[4294965408_i64]);
            l.v197 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(577);
        }
        576 => {
            l.v196 = sub_a6f8f0(&[(l.v194 as i64), (l.v176 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(577);
        }
        577 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v197 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v196 ^ ((l.v196.wrapping_shl((23_i64 as u32))) ^ ((l.v197 as i64) ^ (((l.v197 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v196 ^ (l.v196.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            return Some(if ((l.v528.wrapping_add(120_i64)) == 1_i64) { 578 } else { 579 });
        }
        578 => {
            l.v198 = ((l.v528.wrapping_add(61_i64)) as i128);
            return Some(580);
        }
        579 => {
            l.v198 = (0_i64 as i128);
            return Some(580);
        }
        580 => {
            l.v500 = ((l.v198 as i64) as i128);
            let _ = sincos(&[({ let _ = (((((l.v197 as i64).wrapping_add(l.v196)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((6.283185307179586_f64).to_bits() as i64))))).wrapping_add(((-3.141592653589793_f64).to_bits() as i64))); ({ let _ = (l.sinx as i64); (l.cosx as i64) }) })]);
            let _ = (((l.v199 as i64).wrapping_add(0_i64)), (l.sinx as i64));
            let _ = (((l.v199 as i64).wrapping_add(1_i64)), (l.cosx as i64));
            let _ = ((l.v519.wrapping_add(4344_i64)), _mm_add_pd(&[(l.v519.wrapping_add(4344_i64)), _mm_mul_pd(&[(l.v199 as i64), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v500 as i64), (l.v500 as i64)]), 0_i64])])]));
            l.v200 = (l.v528.wrapping_add(198_i64));
            return Some(if (l.v200 == (0_i64.wrapping_add(2_i64))) { 581 } else { 585 });
        }
        581 => {
            return Some(if ((l.v528.wrapping_add(108_i64)) == 1_i64) { 582 } else { 583 });
        }
        582 => {
            l.v201 = (((l.v586 as i64).wrapping_mul((l.v528.wrapping_add(55_i64)))) as f64);
            return Some(584);
        }
        583 => {
            l.v201 = (0_i64 as f64);
            return Some(584);
        }
        584 => {
            return Some(595);
        }
        585 => {
            l.v202 = ((l.v528.wrapping_add(199_i64)) as f64);
            return Some(if ((l.v528.wrapping_add(432_i64)) != 0_i64) { 586 } else { 587 });
        }
        586 => {
            l.v203 = (l.v528.wrapping_add(55_i64));
            return Some(588);
        }
        587 => {
            let _ = (l.v203, 0_i64);
            return Some(588);
        }
        588 => {
            return Some(if ((l.v202 as i64) == ((0.0_f64).to_bits() as i64)) { 589 } else { 590 });
        }
        589 => {
            l.v202 = (l.v203 as f64);
            return Some(590);
        }
        590 => {
            return Some(if ((l.v200 & 1_i64) == 0_i64) { 591 } else { 592 });
        }
        591 => {
            l.v202 = (l.v203 as f64);
            return Some(592);
        }
        592 => {
            l.v201 = (((l.v586 as i64).wrapping_mul((l.v202 as i64))) as f64);
            return Some(if (((l.v519.wrapping_add(3984_i64)) == ((0.0_f64).to_bits() as i64)) && (((l.v528.wrapping_add(200_i64)) & (if ((l.v528.wrapping_add(201_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) == 1_i64)) { 593 } else { 594 });
        }
        593 => {
            l.v201 = ((l.v528.wrapping_add(201_i64)) as f64);
            return Some(594);
        }
        594 => {
            return Some(595);
        }
        595 => {
            let _ = sub_1009a50(&[l.v519, (l.v573.wrapping_add(336_i64)), (l.v201 as i64)]);
            let _ = sub_ff56c0(&[l.v519, l.a2]);
            l.v193 = (0_i64 as i8);
            return Some(if ((l.v528.wrapping_add(1472_i64)) != 0_i64) { 596 } else { 598 });
        }
        596 => {
            return Some(525);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v212 = ((l.v519.wrapping_add(3984_i64)) as f64);
            l.v502 = ((l.v193 as i64) as i8);
            return Some(if ((l.v212 as i64) != ((0.0_f64).to_bits() as i64)) { 600 } else { 605 });
        }
        _ => None,
    }
}

// split-helper 16/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part15(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a5c960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v215 = (0_i64 as i8);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v502 as i64) == 0_i64) { 601 } else { 603 });
        }
        601 => {
            return Some(678);
        }
        602 => {
            return Some(603);
        }
        603 => {
            return Some(800);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v528.wrapping_add(2659_i64)) != 1_i64) { 606 } else { 611 });
        }
        606 => {
            l.v215 = (0_i64 as i8);
            return Some(if ((l.v502 as i64) == 0_i64) { 607 } else { 609 });
        }
        607 => {
            return Some(678);
        }
        608 => {
            return Some(609);
        }
        609 => {
            return Some(800);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(match (l.v579 as i64) {
                0_i64 => 613, /* unrecovered variant at 0x1002680 */
                _ => 629, /* unrecovered default arm at 0x1002680 */
            });
        }
        612 => {
            return Some(613);
        }
        613 => {
            l.v214 = l.v613;
            return Some(if (l.v613 == 0_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(631);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(625);
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v214 = (l.v519.wrapping_add(3216_i64));
            return Some(if (l.v214 == 0_i64) { 619 } else { 621 });
        }
        619 => {
            return Some(631);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(625);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v214 = (l.v519.wrapping_add(3232_i64));
            return Some(if (l.v214 != 0_i64) { 624 } else { 627 });
        }
        624 => {
            return Some(625);
        }
        625 => {
            l.v216 = (l.v214.wrapping_add(16_i64));
            return Some(632);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(631);
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(631);
        }
        630 => {
            return Some(631);
        }
        631 => {
            let _ = sub_a5c960(&[l.v172, (l.v173 as i64), l.v171]);
            l.v213 = ((l.a7 as i64) as f64);
            l.v216 = 0_i64;
            return Some(632);
        }
        632 => {
            l.v217 = (l.v216.wrapping_add(28_i64));
            return Some(if (l.v217 != 0_i64) { 633 } else { 674 });
        }
        633 => {
            l.v532 = (l.v216.wrapping_add(29_i64));
            return Some(634);
        }
        634 => {
            return Some(if (2_i64 != 0_i64) { 635 } else { 671 });
        }
        635 => {
            l.v218 = (l.v217.wrapping_add(360_i64));
            l.v567 = l.v217;
            l.v512 = (l.v217.wrapping_add(313_i64));
            l.v219 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v512))));
            l.v220 = -1_i64;
            return Some(636);
        }
        636 => {
            return Some(if (l.v219 == 0_i64) { 637 } else { 639 });
        }
        637 => {
            l.v220 = l.v512;
            return Some(666);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v221 = (l.v218.wrapping_add(24_i64));
            l.v222 = ((l.v218.wrapping_add(2_i64)) as u64);
            l.v223 = (((l.v222 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v222 as i64) >= 7_i64) { 640 } else { 641 });
        }
        _ => None,
    }
}

// split-helper 17/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part16(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v222 = (7_i64 as u64);
            return Some(641);
        }
        641 => {
            l.v224 = ((l.v223 as i64).wrapping_neg());
            l.v225 = (memcmp(&[0_i64, (l.v218.wrapping_add(1_i64)), (l.v222 as i64)]) as i32);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v225 as i64) != 0_i64) { 642 } else { 643 });
        }
        642 => {
            l.v224 = (l.v225 as i64);
            return Some(643);
        }
        643 => {
            l.v226 = (((if (l.v224 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v224 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v220 = (l.v220 as i64).wrapping_add(1_i64) as i64;
            l.v219 = (l.v219 as i64).wrapping_sub(24_i64);
            l.v218 = l.v221;
            return Some(if ((l.v226 as i64) == 1_i64) { 636 } else { 644 });
        }
        644 => {
            return Some(if ((l.v226 as i64) == 0_i64) { 645 } else { 665 });
        }
        645 => {
            l.v227 = (32_i64.wrapping_mul(l.v220));
            l.v169 = l.v573;
            l.v171 = (l.v567.wrapping_add(l.v227));
            l.v168 = l.v519;
            return Some(match (l.v567.wrapping_add(l.v227)) {
                0_i64 => 647, /* unrecovered variant at 0x1002680 */
                1_i64 => 649, /* unrecovered variant at 0x1002680 */
                2_i64 => 651, /* unrecovered variant at 0x1002680 */
                3_i64 => 659, /* unrecovered variant at 0x1002680 */
                _ => 661, /* unrecovered default arm at 0x1002680 */
            });
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v228 = (0_i64 as i8);
            return Some(673);
        }
        648 => {
            return Some(649);
        }
        649 => {
            l.v228 = ((l.v171.wrapping_add(1_i64)) as i8);
            return Some(673);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v229 = (l.v171.wrapping_add(8_i64));
            return Some(if (l.v229 != 0_i64) { 652 } else { 656 });
        }
        652 => {
            return Some(if (l.v229 == 1_i64) { 653 } else { 654 });
        }
        653 => {
            l.v212 = ((l.v171.wrapping_add(16_i64)) as f64);
            return Some(655);
        }
        654 => {
            l.v212 = ((l.v171.wrapping_add(16_i64)) as f64);
            return Some(655);
        }
        655 => {
            return Some(657);
        }
        656 => {
            l.v230 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v171.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v212 = (((_mm_unpackhi_pd(&[(l.v230 as i64), (l.v230 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v230 as i64).wrapping_add(0_i64)))) as f64);
            return Some(657);
        }
        657 => {
            l.v195 = l.v521;
            l.v228 = ((if ((l.v212 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(663);
        }
        658 => {
            return Some(659);
        }
        659 => {
            l.v228 = ((if ((l.v171.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(673);
        }
        660 => {
            return Some(661);
        }
        661 => {
            l.v171 = l.v567;
            l.v228 = (1_i64 as i8);
            return Some(672);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(676);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            l.v169 = l.v573;
            return Some(if (l.v532 != 0_i64) { 667 } else { 669 });
        }
        667 => {
            l.v532 = (l.v532 as i64).wrapping_sub(1_i64) as i64;
            l.v217 = (l.v567.wrapping_add(((8_i64.wrapping_mul(l.v220)).wrapping_add(632_i64))));
            return Some(634);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(671);
        }
        670 => {
            return Some(634);
        }
        671 => {
            l.v228 = (0_i64 as i8);
            return Some(672);
        }
        672 => {
            l.v168 = l.v519;
            return Some(673);
        }
        673 => {
            l.v195 = l.v521;
            return Some(675);
        }
        674 => {
            l.v228 = (0_i64 as i8);
            return Some(675);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v215 = (((l.v228 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v502 as i64) == 0_i64) { 677 } else { 799 });
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.v231 = ((l.a2.wrapping_add(46_i64)) as i16);
            let _ = (((((l.dest as u64) >> 16) as u8) as i64), (l.a2.wrapping_add(48_i64)));
            l.dest = (((((l.dest as i64) >> 16) << 16) | (((l.v231 as i64) as u16) as i64)));
            return Some(if ((l.v579 as i64) >= (l.v168.wrapping_add(696_i64))) { 679 } else { 681 });
        }
        679 => {
            return Some(691);
        }
        _ => None,
    }
}

// split-helper 18/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part17(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            l.v232 = ((l.v168.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v579 as i64)))));
            return Some(if (l.v232 < 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(691);
        }
        683 => {
            return Some(684);
        }
        684 => {
            l.v233 = (l.v169.wrapping_add(336_i64));
            return Some(if (l.v232 >= (l.v233.wrapping_add(32_i64))) { 685 } else { 687 });
        }
        685 => {
            return Some(691);
        }
        686 => {
            return Some(687);
        }
        687 => {
            l.v234 = (l.v233.wrapping_add(24_i64));
            l.v171 = (2696_i64.wrapping_mul(l.v232));
            l.v235 = 2_i64;
            return Some(if ((l.v234.wrapping_add((l.v171.wrapping_add(2671_i64)))) == 0_i64) { 688 } else { 689 });
        }
        688 => {
            l.v235 = (l.v171.wrapping_add((l.v234.wrapping_add(2649_i64))));
            return Some(689);
        }
        689 => {
            return Some(if ((l.dest.wrapping_add(l.v235)) == 0_i64) { 690 } else { 798 });
        }
        690 => {
            return Some(691);
        }
        691 => {
            l.v503 = ((l.v215 as i64) as i8);
            return Some(if (((l.a2.wrapping_add(41_i64)) != 0_i64) && ((l.v528.wrapping_add(2674_i64)) == 0_i64)) { 692 } else { 722 });
        }
        692 => {
            l.v236 = (({ let _ = (l.v195.wrapping_add(28_i64)); ({ let _ = (l.v195.wrapping_add(29_i64)); ({ let _ = 0_i64; ({ let _ = 5_i64; ({ let _ = (l.v212 as i64); (l.v213 as i64) }) }) }) }) }) as i8);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if (((l.v236 as i64) == 0_i64) && (((l.a2.wrapping_add(128_i64)).wrapping_add(121_i64)) == 0_i64)) { 693 } else { 721 });
        }
        693 => {
            l.v237 = ((l.v528.wrapping_add(157_i64)) as f64);
            return Some(if ((l.v237 as i64) == ((0.0_f64).to_bits() as i64)) { 694 } else { 703 });
        }
        694 => {
            l.v237 = (((2.0_f64).to_bits() as i64) as f64);
            l.v238 = l.v519;
            return Some(if ((l.v528.wrapping_add(1248_i64)) != 0_i64) { 695 } else { 697 });
        }
        695 => {
            return Some(707);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.v237 = (((2.0_f64).to_bits() as i64) as f64);
            l.v239 = ((l.v528.wrapping_add(53_i64)) as f64);
            l.v212 = (((4.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v239 as i64) != ((0.0_f64).to_bits() as i64)) { 699 } else { 701 });
        }
        699 => {
            return Some(711);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v240 = (((4.0_f64).to_bits() as i64) as f64);
            return Some(712);
        }
        703 => {
            l.v238 = l.v519;
            return Some(if ((l.v528.wrapping_add(1248_i64)) == 0_i64) { 704 } else { 706 });
        }
        704 => {
            return Some(698);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v239 = ((l.v528.wrapping_add(53_i64)) as f64);
            l.v212 = (((4.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v239 as i64) == ((0.0_f64).to_bits() as i64)) { 708 } else { 710 });
        }
        708 => {
            return Some(702);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            l.v240 = (((l.v239 as i64).wrapping_mul(((4.0_f64).to_bits() as i64))) as f64);
            return Some(712);
        }
        712 => {
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v528.wrapping_add(416_i64)) == 0_i64) { 713 } else { 714 });
        }
        713 => {
            l.v240 = (((4.0_f64).to_bits() as i64) as f64);
            return Some(714);
        }
        714 => {
            l.v241 = ((l.v238.wrapping_add(4528_i64)) as i32);
            l.v242 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v242 == l.v574) { 715 } else { 716 });
        }
        715 => {
            l.v525 = ((l.v237 as i64) as f64);
            l.v572 = ((l.v240 as i64) as f64);
            let _ = sub_1ca6a0(&[l.v574]);
            l.v240 = ((l.v572 as i64) as f64);
            l.v237 = ((l.v525 as i64) as f64);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(716);
        }
        716 => {
            l.v243 = (l.v574.wrapping_add(1_i64));
            l.v244 = (896_i64.wrapping_mul(l.v242));
            let _ = ((l.v243.wrapping_add(l.v244)), 27_i64);
            l.v171 = (l.v579 as i64);
            let _ = ((l.v243.wrapping_add((l.v244.wrapping_add(8_i64)))), (l.v579 as i64));
            let _ = ((l.v243.wrapping_add((l.v244.wrapping_add(16_i64)))), (l.v237 as i64));
            let _ = ((l.v243.wrapping_add((l.v244.wrapping_add(24_i64)))), (l.v240 as i64));
            let _ = ((l.v243.wrapping_add((l.v244.wrapping_add(32_i64)))), (l.v241 as i64));
            l.v245 = (l.v242.wrapping_add(1_i64));
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v242.wrapping_add(1_i64)));
            l.v215 = ((l.v503 as i64) as i8);
            return Some(if ((l.v503 as i64) == 0_i64) { 717 } else { 720 });
        }
        717 => {
            l.v246 = ((l.v519.wrapping_add(4528_i64)) as i32);
            return Some(if (l.v245 == l.v574) { 718 } else { 719 });
        }
        718 => {
            let _ = sub_1ca6a0(&[l.v574]);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(719);
        }
        719 => {
            l.v247 = (l.v574.wrapping_add(1_i64));
            l.v248 = (896_i64.wrapping_mul(l.v245));
            let _ = ((l.v247.wrapping_add(l.v248)), 15_i64);
            let _ = ((l.v247.wrapping_add((l.v248.wrapping_add(8_i64)))), (l.v246 as i64));
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v242.wrapping_add(2_i64)));
            l.v215 = ((l.v503 as i64) as i8);
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part18(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v168 = l.v519;
            return Some(if (((l.v528.wrapping_add(2665_i64)) == 0_i64) && (((l.a2.wrapping_add(40_i64)) != 0_i64) && ((l.a2.wrapping_add(43_i64)) != 0_i64))) { 723 } else { 797 });
        }
        723 => {
            l.v568 = 2_i64;
            l.v249 = (l.v579 as i64);
            return Some(if ((l.v579 as i64) >= (l.v519.wrapping_add(960_i64))) { 724 } else { 726 });
        }
        724 => {
            return Some(730);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v250 = (((l.v519.wrapping_add(952_i64)).wrapping_add((4_i64.wrapping_mul((l.v579 as i64))))) as i32);
            l.v249 = 2_i64;
            return Some(if ((l.v250 as i64) >= 0_i64) { 727 } else { 728 });
        }
        727 => {
            l.v249 = (l.v250 as i64);
            return Some(728);
        }
        728 => {
            l.v568 = l.v249;
            return Some(if (l.v249 != 0_i64) { 729 } else { 796 });
        }
        729 => {
            return Some(730);
        }
        730 => {
            l.v522 = ((l.a2.wrapping_add(136_i64)) as f64);
            l.v212 = (((l.v522 as i64).wrapping_sub((l.v519.wrapping_add(4424_i64)))) as f64);
            return Some(if ((l.v212 as i64) <= ((400.0_f64).to_bits() as i64)) { 731 } else { 735 });
        }
        731 => {
            return Some(if ((l.v215 as i64) == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(744);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(791);
        }
        735 => {
            let _ = ((l.v519.wrapping_add(4424_i64)), (l.v522 as i64));
            return Some(if (__readfsbyte(&[4294965424_i64]) != 0_i64) { 736 } else { 737 });
        }
        736 => {
            l.v251 = __readfsqword(&[4294965408_i64]);
            l.v252 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(738);
        }
        737 => {
            l.v251 = sub_a6f8f0(&[(l.v522 as i64), (l.v213 as i64)]);
            l.v252 = (l.v171 as u64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(738);
        }
        738 => {
            l.v253 = ((l.v251 ^ (l.v251.wrapping_shl((23_i64 as u32)))) as u64);
            l.v254 = (((l.v253 as i64) ^ ((l.v252 as i64) ^ ((l.v252 as i64).wrapping_shr((26_i64 as u32))))) as u64);
            l.v255 = (((l.v254 as i64) ^ ((l.v253 as i64).wrapping_shr((17_i64 as u32)))) as u64);
            l.v256 = 0_i64;
            return Some(if (sub_1fa22b0(&[l.v172, (l.v173 as i64), l.v171, (l.v254 as i64), l.v174, l.v175, (((((l.v252 as i64).wrapping_add(l.v251)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))).wrapping_add(((((l.v252 as i64).wrapping_add(l.v251)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) == ((0.0_f64).to_bits() as i64)) { 739 } else { 740 });
        }
        739 => {
            l.v256 = 0_i64;
            return Some(740);
        }
        740 => {
            l.v257 = (l.v574.wrapping_add(2_i64));
            l.v258 = (((l.v252 as i64) ^ (((l.v252 as i64).wrapping_shl((23_i64 as u32))) ^ (((l.v255 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v255 as i64) ^ (((l.v252 as i64) ^ ((l.v252 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            let _ = __writefsqword(&[4294965408_i64, (l.v255 as i64)]);
            l.v259 = ((((l.v252 as i64).wrapping_add((l.v255 as i64))).wrapping_shr((11_i64 as u32))) as u64);
            let _ = __writefsqword(&[4294965416_i64, (l.v258 as i64)]);
            l.v212 = ((((l.v259 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.8_f64).to_bits() as i64))) as f64);
            return Some(if (l.v257 == l.v574) { 741 } else { 742 });
        }
        741 => {
            let _ = sub_1ca6a0(&[l.v574]);
            l.v212 = ((((l.v259 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.8_f64).to_bits() as i64))) as f64);
            return Some(742);
        }
        742 => {
            l.v260 = (l.v574.wrapping_add(1_i64));
            l.v249 = (896_i64.wrapping_mul(l.v257));
            let _ = ((l.v260.wrapping_add(l.v249)), 5_i64);
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(8_i64)))), -1_i64);
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(16_i64)))), l.v256);
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(24_i64)))), 6_i64);
            l.v171 = 4601778099247172813_i64;
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(32_i64)))), 4601778099247172813_i64);
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(40_i64)))), (l.v212 as i64));
            let _ = ((l.v260.wrapping_add((l.v249.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v257.wrapping_add(1_i64)));
            l.v168 = l.v519;
            l.v169 = l.v573;
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v215 as i64) == 0_i64) { 743 } else { 790 });
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) != 0_i64) { 745 } else { 746 });
        }
        745 => {
            l.v261 = __readfsqword(&[4294965408_i64]);
            l.v262 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(747);
        }
        746 => {
            l.v261 = sub_a6f8f0(&[(l.v212 as i64), (l.v213 as i64)]);
            l.v262 = (l.v171 as u64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(747);
        }
        747 => {
            l.v263 = ((l.v261 ^ (l.v261.wrapping_shl((23_i64 as u32)))) as u64);
            l.v264 = (((l.v263 as i64) ^ ((l.v262 as i64) ^ ((l.v262 as i64).wrapping_shr((26_i64 as u32))))) as u64);
            l.v265 = (((l.v264 as i64) ^ ((l.v263 as i64).wrapping_shr((17_i64 as u32)))) as u64);
            let _ = (0_i64, (if (sub_1fa22b0(&[l.v172, (l.v173 as i64), l.v171, (l.v264 as i64), l.v174, l.v175, (((((l.v262 as i64).wrapping_add(l.v261)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))).wrapping_add(((((l.v262 as i64).wrapping_add(l.v261)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            l.v267 = ((l.v528.wrapping_add(145_i64)) as f64);
            l.v173 = (((l.v265 as i64).wrapping_shr((26_i64 as u32))) as u64);
            l.v268 = (((l.v262 as i64) ^ (((l.v262 as i64).wrapping_shl((23_i64 as u32))) ^ (((l.v265 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v265 as i64) ^ (((l.v262 as i64) ^ ((l.v262 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            l.v269 = ((((l.v265 as i64).wrapping_add((l.v262 as i64))).wrapping_shr((11_i64 as u32))) as u64);
            l.v212 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v267 as i64) == ((0.0_f64).to_bits() as i64)) { 748 } else { 749 });
        }
        748 => {
            l.v267 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(749);
        }
        749 => {
            l.v171 = l.v519;
            l.v270 = ((l.v519.wrapping_add(3544_i64)) as f64);
            l.v271 = ((l.v519.wrapping_add(4528_i64)) as i32);
            l.v272 = (l.v574.wrapping_add(2_i64));
            l.v40 = ((if ((l.v528.wrapping_add(1152_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = __writefsqword(&[4294965408_i64, (l.v265 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v268 as i64)]);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v40 as i64) != 0_i64) { 750 } else { 751 });
        }
        750 => {
            l.v267 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(751);
        }
        751 => {
            l.v273 = (((l.v270 as i64).wrapping_add(((-1.570796326794897_f64).to_bits() as i64))) as f64);
            l.v274 = (((((l.v269 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.45_f64).to_bits() as i64))))).wrapping_add(((0.75_f64).to_bits() as i64))).wrapping_mul((((0.6283185307179586_f64).to_bits() as i64).wrapping_mul((0_i64.wrapping_add(0_i64)))))) as f64);
            return Some(if (l.v272 == l.v574) { 752 } else { 753 });
        }
        752 => {
            l.v538 = ((l.v267 as i64) as f64);
            l.v518 = ((l.v273 as i64) as f64);
            l.v589 = (((((l.v269 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.45_f64).to_bits() as i64))))).wrapping_add(((0.75_f64).to_bits() as i64))).wrapping_mul((((0.6283185307179586_f64).to_bits() as i64).wrapping_mul((0_i64.wrapping_add(0_i64)))))) as f64);
            let _ = sub_1ca6a0(&[l.v574]);
            l.v274 = ((l.v589 as i64) as f64);
            l.v273 = ((l.v518 as i64) as f64);
            l.v267 = ((l.v538 as i64) as f64);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(753);
        }
        753 => {
            l.v275 = (l.v574.wrapping_add(1_i64));
            l.v249 = (896_i64.wrapping_mul(l.v272));
            let _ = ((l.v275.wrapping_add(l.v249)), 30_i64);
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(8_i64)))), (l.v579 as i64));
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(24_i64)))), (l.v273 as i64));
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(32_i64)))), (l.v274 as i64));
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(40_i64)))), (l.v267 as i64));
            let _ = ((l.v275.wrapping_add((l.v249.wrapping_add(48_i64)))), (l.v271 as i64));
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v272.wrapping_add(1_i64)));
            l.v168 = l.v519;
            l.v169 = l.v573;
            l.v215 = ((l.v503 as i64) as i8);
            return Some(if (l.v568 == 1_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(800);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v302 = 1_i64;
            return Some(758);
        }
        758 => {
            return Some(if (2_i64 != 0_i64) { 759 } else { 789 });
        }
        759 => {
            l.v212 = (((l.v522 as i64).wrapping_sub((l.v168.wrapping_add(4424_i64)))) as f64);
            return Some(if ((l.v212 as i64) <= ((400.0_f64).to_bits() as i64)) { 760 } else { 764 });
        }
        _ => None,
    }
}

// split-helper 20/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part19(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(if ((l.v215 as i64) == 0_i64) { 761 } else { 763 });
        }
        761 => {
            return Some(773);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(784);
        }
        764 => {
            let _ = ((l.v168.wrapping_add(4424_i64)), (l.v522 as i64));
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 765 } else { 766 });
        }
        765 => {
            l.v305 = __readfsqword(&[4294965408_i64]);
            l.v306 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(767);
        }
        766 => {
            l.v305 = sub_a6f8f0(&[(l.v522 as i64), (l.v213 as i64)]);
            l.v306 = (l.v171 as u64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(767);
        }
        767 => {
            l.v307 = ((l.v305 ^ (l.v305.wrapping_shl((23_i64 as u32)))) as u64);
            l.v308 = (((l.v307 as i64) ^ ((l.v306 as i64) ^ ((l.v306 as i64).wrapping_shr((26_i64 as u32))))) as u64);
            l.v309 = (((l.v308 as i64) ^ ((l.v307 as i64).wrapping_shr((17_i64 as u32)))) as u64);
            l.v310 = 0_i64;
            return Some(if (sub_1fa22b0(&[l.v172, (l.v173 as i64), l.v171, (l.v308 as i64), l.v174, l.v175, (((((l.v306 as i64).wrapping_add(l.v305)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))).wrapping_add(((((l.v306 as i64).wrapping_add(l.v305)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) == ((0.0_f64).to_bits() as i64)) { 768 } else { 769 });
        }
        768 => {
            l.v310 = 0_i64;
            return Some(769);
        }
        769 => {
            l.v311 = (l.v574.wrapping_add(2_i64));
            let _ = __writefsqword(&[4294965408_i64, (l.v309 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, ((l.v306 as i64) ^ (((l.v306 as i64).wrapping_shl((23_i64 as u32))) ^ (((l.v309 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v309 as i64) ^ (((l.v306 as i64) ^ ((l.v306 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v312 = ((((l.v306 as i64).wrapping_add((l.v309 as i64))).wrapping_shr((11_i64 as u32))) as u64);
            l.v212 = ((((l.v312 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.8_f64).to_bits() as i64))) as f64);
            return Some(if (l.v311 == l.v574) { 770 } else { 771 });
        }
        770 => {
            let _ = sub_1ca6a0(&[l.v574]);
            l.v212 = ((((l.v312 as i64).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.8_f64).to_bits() as i64))) as f64);
            return Some(771);
        }
        771 => {
            l.v313 = (l.v574.wrapping_add(1_i64));
            l.v249 = (896_i64.wrapping_mul(l.v311));
            let _ = ((l.v313.wrapping_add(l.v249)), 5_i64);
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(8_i64)))), -1_i64);
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(16_i64)))), l.v310);
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(24_i64)))), 6_i64);
            l.v171 = 4601778099247172813_i64;
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(32_i64)))), 4601778099247172813_i64);
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(40_i64)))), (l.v212 as i64));
            let _ = ((l.v313.wrapping_add((l.v249.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v311.wrapping_add(1_i64)));
            l.v168 = l.v519;
            l.v169 = l.v573;
            l.v213 = ((l.a7 as i64) as f64);
            l.v215 = ((l.v503 as i64) as i8);
            return Some(if ((l.v503 as i64) == 0_i64) { 772 } else { 783 });
        }
        772 => {
            return Some(773);
        }
        773 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 774 } else { 775 });
        }
        774 => {
            l.v314 = __readfsqword(&[4294965408_i64]);
            l.v315 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(776);
        }
        775 => {
            l.v314 = sub_a6f8f0(&[(l.v212 as i64), (l.v213 as i64)]);
            l.v315 = (l.v171 as u64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(776);
        }
        776 => {
            l.v316 = 0_i64;
            l.v174 = (((((l.v174 as i64) >> 8) << 8) | (((if (sub_1fa22b0(&[l.v172, (l.v173 as i64), l.v171, l.v249, l.v174, l.v175, ((((l.v314.wrapping_add((l.v315 as i64))).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))).wrapping_add((((l.v314.wrapping_add((l.v315 as i64))).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v172 = (l.v519.wrapping_add(4528_i64));
            l.v320 = (((l.v519.wrapping_add(3544_i64)).wrapping_add(((1.570796326794897_f64).to_bits() as i64))) as f64);
            l.v317 = (l.v574.wrapping_add(2_i64));
            l.v212 = ((l.v528.wrapping_add(145_i64)) as f64);
            return Some(if ((l.v212 as i64) == ((0.0_f64).to_bits() as i64)) { 777 } else { 778 });
        }
        777 => {
            l.v212 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(778);
        }
        778 => {
            l.v318 = ((l.v314 ^ ((l.v314.wrapping_shl((23_i64 as u32))) ^ ((l.v315 as i64) ^ (((l.v315 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v314 ^ (l.v314.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            l.v173 = (((l.v318 as i64).wrapping_shr((26_i64 as u32))) as u64);
            l.v40 = ((if ((l.v528.wrapping_add(1152_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = __writefsqword(&[4294965408_i64, (l.v318 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, ((l.v315 as i64) ^ (((l.v315 as i64).wrapping_shl((23_i64 as u32))) ^ (((l.v318 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v318 as i64) ^ (((l.v315 as i64) ^ ((l.v315 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v319 = (((((((l.v318 as i64).wrapping_add((l.v315 as i64))).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.45_f64).to_bits() as i64))))).wrapping_add(((0.75_f64).to_bits() as i64))).wrapping_mul(((0.6283185307179586_f64).to_bits() as i64))) as f64);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v40 as i64) != 0_i64) { 779 } else { 780 });
        }
        779 => {
            l.v212 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(780);
        }
        780 => {
            l.v168 = l.v519;
            l.v169 = l.v573;
            return Some(if (l.v317 == l.v574) { 781 } else { 782 });
        }
        781 => {
            l.v534 = (l.v172 as u32);
            l.v514 = ((l.v320 as i64) as f64);
            l.v587 = ((l.v212 as i64) as f64);
            l.v594 = (l.v174 as u8);
            l.v577 = ((l.v319 as i64) as f64);
            let _ = sub_1ca6a0(&[l.v574]);
            l.v319 = ((l.v577 as i64) as f64);
            l.v174 = (l.v594 as i64);
            l.v212 = ((l.v587 as i64) as f64);
            l.v320 = ((l.v514 as i64) as f64);
            l.v172 = (l.v534 as i64);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(782);
        }
        782 => {
            l.v316 = (((((l.v316 as i64) >> 8) << 8) | ((l.v174 as u8) as i64)));
            l.v303 = (((l.v319 as i64).wrapping_mul((0_i64.wrapping_add(l.v316)))) as f64);
            l.v304 = (l.v574.wrapping_add(1_i64));
            l.v249 = (896_i64.wrapping_mul(l.v317));
            let _ = ((l.v304.wrapping_add(l.v249)), 30_i64);
            l.v171 = (l.v579 as i64);
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(8_i64)))), (l.v579 as i64));
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(16_i64)))), l.v302);
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(24_i64)))), (l.v320 as i64));
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(32_i64)))), (l.v303 as i64));
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(40_i64)))), (l.v212 as i64));
            let _ = ((l.v304.wrapping_add((l.v249.wrapping_add(48_i64)))), l.v172);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v317.wrapping_add(1_i64)));
            l.v215 = ((l.v503 as i64) as i8);
            return Some(783);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(if (l.v568 == 0_i64) { 785 } else { 787 });
        }
        785 => {
            return Some(800);
        }
        786 => {
            return Some(787);
        }
        787 => {
            return Some(758);
        }
        788 => {
            return Some(758);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(if (l.v568 == 1_i64) { 792 } else { 794 });
        }
        792 => {
            return Some(800);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(757);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(799);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part20(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_100a170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v276 = l.v528;
            return Some(if ((((l.a2.wrapping_add(44_i64)) | (l.xe as i64)) & 1_i64) == 0_i64) { 801 } else { 805 });
        }
        801 => {
            return Some(if (((l.v528.wrapping_add(36_i64)) != 1_i64) || ({ let _ = ({ l.v212 = (((0.0_f64).to_bits() as i64) as f64); (l.v212 as i64) }); ((l.v528.wrapping_add(19_i64)) == ((0.0_f64).to_bits() as i64)) })) { 802 } else { 804 });
        }
        802 => {
            let _ = sub_100a170(&[l.v168, l.v169, (l.v212 as i64), (l.v213 as i64)]);
            l.v206 = l.v609;
            return Some(567);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(805);
        }
        805 => {
            l.v523 = (((l.v168.wrapping_add(3480_i64)).wrapping_add((l.v168.wrapping_add(3576_i64)))) as f64);
            l.v277 = (l.v168.wrapping_add(3200_i64));
            return Some(if ((l.v277 < 0_i64) || ({ let _ = ({ l.v278 = (l.v169.wrapping_add(344_i64)); (l.v278 as i64) }); (l.v277 >= (l.v278.wrapping_add(32_i64))) })) { 806 } else { 814 });
        }
        806 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 807 } else { 809 });
        }
        807 => {
            return Some(818);
        }
        808 => {
            return Some(809);
        }
        809 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(810);
        }
        810 => {
            l.dest = l.ptr;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v213 = ((l.a7 as i64) as f64);
            l.v280 = ((l.a6 as i64) as f64);
            return Some(if ((0_i64.wrapping_add(725_i64)) == 0_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(812);
        }
        812 => {
            l.v280 = ((l.v519.wrapping_add(3544_i64)) as f64);
            l.v213 = ((l.v519.wrapping_add(3552_i64)) as f64);
            return Some(813);
        }
        813 => {
            return Some(822);
        }
        814 => {
            let _ = (0_i64, ((l.v278.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v277)))));
            return Some(if (0_i64 != 0_i64) { 815 } else { 817 });
        }
        815 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(810);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(818);
        }
        818 => {
            l.v280 = ((l.a6 as i64) as f64);
            return Some(if ((0_i64.wrapping_add(725_i64)) == 0_i64) { 819 } else { 821 });
        }
        819 => {
            return Some(812);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(if ((0_i64.wrapping_add(81_i64)) != ((1.0_f64).to_bits() as i64)) { 823 } else { 826 });
        }
        823 => {
            l.v280 = ((if ((l.v519.wrapping_add(120_i64)) != 0_i64) { (l.v519.wrapping_add(128_i64)) } else { (l.a6 as i64) }) as f64);
            l.v213 = ((l.a7 as i64) as f64);
            return Some(if ((l.v519.wrapping_add(136_i64)) != 0_i64) { 824 } else { 825 });
        }
        824 => {
            l.v213 = ((l.v519.wrapping_add(144_i64)) as f64);
            return Some(825);
        }
        825 => {
            return Some(826);
        }
        826 => {
            l.v524 = (((l.v523 as i64).wrapping_add(((-1.5_f64).to_bits() as i64))) as f64);
            l.v597 = ((((0_i64.wrapping_add(82_i64)).wrapping_mul(((0.0174532925199433_f64).to_bits() as i64))).wrapping_add((l.v280 as i64))) as f64);
            l.v601 = (((((0.0174532925199433_f64).to_bits() as i64).wrapping_mul((0_i64.wrapping_add(83_i64)))).wrapping_add((l.v213 as i64))) as f64);
            return Some(if (((l.v528.wrapping_add(2360_i64)) == 0_i64) || (((l.v528.wrapping_add(2651_i64)) == 1_i64) && ((l.v169.wrapping_add(284_i64)) == 0_i64))) { 827 } else { 829 });
        }
        827 => {
            l.v284 = (0_i64 as i8);
            return Some(885);
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v281 = (((l.v519.wrapping_add(4080_i64)).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            let _ = ((l.v519.wrapping_add(4080_i64)), (l.v281 as i64));
            l.v282 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v528.wrapping_add(2680_i64)) == 0_i64) { 830 } else { 873 });
        }
        830 => {
            l.v288 = 0_i64;
            return Some(if ((l.v281 as i64) >= ((0.0_f64).to_bits() as i64)) { 831 } else { 832 });
        }
        831 => {
            l.v288 = (l.v281 as i64);
            return Some(832);
        }
        832 => {
            l.v289 = -1_i64;
            return Some(if ((l.v281 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 833 } else { 834 });
        }
        833 => {
            l.v289 = l.v288;
            return Some(834);
        }
        834 => {
            l.v282 = ((0_i64.wrapping_add((l.v289.wrapping_sub((3_i64.wrapping_mul(((((-6148914691236517205_i64.wrapping_mul(l.v289)).wrapping_shr((64_i64 as u32))).wrapping_shr((1_i64 as u32))) & 4294967292_i64))))))) as f64);
            l.v283 = ((l.v528.wrapping_add(139_i64)) as f64);
            return Some(if ((l.v283 as i64) != ((0.0_f64).to_bits() as i64)) { 835 } else { 837 });
        }
        835 => {
            return Some(877);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v283 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v528.wrapping_add(1104_i64)) != 0_i64) { 839 } else { 841 });
        }
        839 => {
            return Some(881);
        }
        _ => None,
    }
}

// split-helper 22/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part21(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f653b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(842);
        }
        842 => {
            l.v283 = (((0.0_f64).to_bits() as i64) as f64);
            l.v284 = (1_i64 as i8);
            return Some(if ((l.v519.wrapping_add(4546_i64)) != 1_i64) { 843 } else { 845 });
        }
        843 => {
            return Some(885);
        }
        844 => {
            return Some(845);
        }
        845 => {
            return Some(846);
        }
        846 => {
            return Some(if ((l.v528.wrapping_add(2675_i64)) != 0_i64) { 847 } else { 849 });
        }
        847 => {
            return Some(885);
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v290 = (((l.v282 as i64).wrapping_mul((((l.v283 as i64).wrapping_add((l.v519.wrapping_add(4008_i64)))).wrapping_mul(((0.00063_f64).to_bits() as i64))))) as f64);
            l.v291 = ((((l.v519.wrapping_add(4032_i64)).wrapping_mul(((0.3_f64).to_bits() as i64))).wrapping_add((l.v601 as i64))) as f64);
            l.v292 = (((l.v618 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((l.v618 as i64).wrapping_add(0_i64)) <= 0_i64) { 850 } else { 851 });
        }
        850 => {
            l.v292 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(851);
        }
        851 => {
            let _ = (((l.v618 as i64).wrapping_add(0_i64)), (l.v292 as i64));
            l.v293 = ((l.v528.wrapping_add(321_i64)) as f64);
            l.v294 = ((l.v293 as i64) as u64);
            return Some(if ((l.v293 as i64) < ((0.0_f64).to_bits() as i64)) { 852 } else { 853 });
        }
        852 => {
            l.v294 = (0_i64 as u64);
            return Some(853);
        }
        853 => {
            l.v504 = (l.v519.wrapping_add(3472_i64));
            l.v295 = (-1_i64 as u64);
            return Some(if ((l.v293 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 854 } else { 855 });
        }
        854 => {
            l.v295 = ((l.v294 as i64) as u64);
            return Some(855);
        }
        855 => {
            l.v569 = (l.v519.wrapping_add(3488_i64));
            l.v296 = (l.v169.wrapping_add(368_i64));
            l.v603 = ((l.v281 as i64) as f64);
            return Some(if (((l.v295 as i64) >= (l.v296.wrapping_add(32_i64))) || ({ let _ = ({ l.v297 = (l.v296.wrapping_add(24_i64)); (l.v297 as i64) }); ({ let _ = ({ l.v298 = (632_i64.wrapping_mul((l.v295 as i64))); (l.v298 as i64) }); ((l.v297.wrapping_add(l.v298)) == 2_i64) }) })) { 856 } else { 857 });
        }
        856 => {
            l.xf = 2_i64;
            return Some(868);
        }
        857 => {
            l.v517 = ((l.v290 as i64) as f64);
            l.yf = ((l.v291 as i64) as f64);
            let _ = sub_f653b0(&[l.dest, (l.v298.wrapping_add(l.v297))]);
            l.xf = l.dest;
            let _ = memcpy(&[l.ptr, l.v638, 328_i64]);
            l.v477 = ((l.v528.wrapping_add(321_i64)) as f64);
            l.v478 = (0_i64 as u64);
            return Some(if ((l.v477 as i64) >= ((0.0_f64).to_bits() as i64)) { 858 } else { 859 });
        }
        858 => {
            l.v478 = ((l.v477 as i64) as u64);
            return Some(859);
        }
        859 => {
            l.v479 = (-1_i64 as u64);
            return Some(if ((l.v477 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 860 } else { 861 });
        }
        860 => {
            l.v479 = ((l.v478 as i64) as u64);
            return Some(861);
        }
        861 => {
            l.v480 = (l.v169.wrapping_add(368_i64));
            return Some(if ((l.v479 as i64) >= (l.v480.wrapping_add(32_i64))) { 862 } else { 864 });
        }
        862 => {
            l.v533 = 2_i64;
            l.v291 = ((l.yf as i64) as f64);
            l.v290 = ((l.v517 as i64) as f64);
            return Some(869);
        }
        863 => {
            return Some(864);
        }
        864 => {
            l.v481 = (l.v480.wrapping_add(24_i64));
            l.v482 = (632_i64.wrapping_mul((l.v479 as i64)));
            l.v291 = ((l.yf as i64) as f64);
            l.v290 = ((l.v517 as i64) as f64);
            return Some(if (((l.v481.wrapping_add(l.v482)) != 2_i64) && ((l.v481.wrapping_add((l.v482.wrapping_add(336_i64)))) != 2_i64)) { 865 } else { 867 });
        }
        865 => {
            let _ = sub_100a440(&[l.dest, (l.v481.wrapping_add((l.v482.wrapping_add(336_i64)))), (l.v477 as i64), ((0.0_f64).to_bits() as i64), (l.v476 as i64), (l.yf as i64), (l.v517 as i64)]);
            l.v533 = l.dest;
            let _ = memcpy(&[l.src, l.v638, 0_i64]);
            l.v290 = ((l.v517 as i64) as f64);
            l.v291 = ((l.yf as i64) as f64);
            return Some(869);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v533 = 2_i64;
            return Some(869);
        }
        869 => {
            l.v513 = (((l.v597 as i64).wrapping_add((l.v290 as i64))) as f64);
            l.ya = (((l.v291 as i64).wrapping_add((l.v290 as i64))) as f64);
            let _ = memcpy(&[l.dest, l.ptr, 328_i64]);
            let _ = memcpy(&[l.v645, l.src, 288_i64]);
            l.v299 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v299 == l.v574) { 870 } else { 871 });
        }
        870 => {
            let _ = sub_1ca6a0(&[l.v574]);
            return Some(871);
        }
        871 => {
            l.v300 = (l.v574.wrapping_add(1_i64));
            l.v301 = (896_i64.wrapping_mul(l.v299));
            let _ = ((l.v300.wrapping_add(l.v301)), 0_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(16_i64)))), 1_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(24_i64)))), ((l.v618 as i64).wrapping_add(0_i64)));
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(32_i64)))), 1_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(40_i64)))), (l.v603 as i64));
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(64_i64)))), 0_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(80_i64)))), 0_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(96_i64)))), -1_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(120_i64)))), -1_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(144_i64)))), -2_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(184_i64)))), 1_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(192_i64)))), -4616189618054758400_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(200_i64)))), l.xf);
            let _ = memcpy(&[((896_i64.wrapping_mul(l.v299)).wrapping_add((l.v300.wrapping_add(208_i64)))), l.dest, 328_i64]);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(536_i64)))), l.v533);
            let _ = memcpy(&[((896_i64.wrapping_mul(l.v299)).wrapping_add((l.v300.wrapping_add(544_i64)))), l.v645, 288_i64]);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(832_i64)))), 0_i64);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(840_i64)))), l.v504);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(848_i64)))), (l.v524 as i64));
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(856_i64)))), l.v569);
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(864_i64)))), (l.v513 as i64));
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(872_i64)))), (l.ya as i64));
            let _ = ((l.v300.wrapping_add((l.v301.wrapping_add(880_i64)))), 0_i64);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v299.wrapping_add(1_i64)));
            l.v169 = l.v573;
            l.v276 = l.v528;
            return Some(885);
        }
        872 => {
            return Some(873);
        }
        873 => {
            l.v283 = ((l.v528.wrapping_add(139_i64)) as f64);
            return Some(if ((l.v283 as i64) == ((0.0_f64).to_bits() as i64)) { 874 } else { 876 });
        }
        874 => {
            return Some(838);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(877);
        }
        877 => {
            return Some(if ((l.v528.wrapping_add(1104_i64)) == 0_i64) { 878 } else { 880 });
        }
        878 => {
            return Some(842);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part22(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a40160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            l.v284 = (1_i64 as i8);
            return Some(if ((l.v519.wrapping_add(4546_i64)) == 1_i64) { 882 } else { 884 });
        }
        882 => {
            return Some(846);
        }
        883 => {
            return Some(884);
        }
        884 => {
            return Some(885);
        }
        885 => {
            l.v598 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v276.wrapping_add(144_i64)) != 0_i64) { 886 } else { 887 });
        }
        886 => {
            l.v598 = ((l.v276.wrapping_add(19_i64)) as f64);
            return Some(887);
        }
        887 => {
            return Some(if ((l.v582.wrapping_add(120_i64)) == ((0.0_f64).to_bits() as i64)) { 888 } else { 892 });
        }
        888 => {
            l.v285 = (0_i64 as i8);
            l.v286 = (l.v169.wrapping_add(360_i64));
            l.v493 = (1_i64 as i8);
            return Some(if ((l.v286.wrapping_add(1879_i64)) == 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v493 = (((l.v285 as i64) | (l.v276.wrapping_add(2692_i64))) as i8);
            return Some(891);
        }
        891 => {
            return Some(896);
        }
        892 => {
            l.v285 = ((l.v276.wrapping_add(2690_i64)) as i8);
            l.v286 = (l.v169.wrapping_add(360_i64));
            l.v493 = (1_i64 as i8);
            return Some(if ((l.v286.wrapping_add(1879_i64)) == 0_i64) { 893 } else { 895 });
        }
        893 => {
            return Some(890);
        }
        894 => {
            return Some(895);
        }
        895 => {
            return Some(896);
        }
        896 => {
            l.v287 = ((l.v169.wrapping_add(120_i64)) as i128);
            return Some(if ((l.v286.wrapping_add(144_i64)) == 1_i64) { 897 } else { 898 });
        }
        897 => {
            let _ = (((l.v287 as i64).wrapping_add(0_i64)), (((l.v287 as i64).wrapping_add(0_i64)).wrapping_mul((l.v286.wrapping_add(152_i64)))));
            return Some(898);
        }
        898 => {
            l.v611 = ((l.v287 as i64) as i128);
            let _ = sub_a40160(&[l.dest, l.v286, 0_i64, 13_i64]);
            return Some(if (l.dest == 255_i64) { 899 } else { 900 });
        }
        899 => {
            l.v580 = (0_i64 as i8);
            return Some(921);
        }
        900 => {
            return Some(match l.dest {
                0_i64 => 902, /* unrecovered variant at 0x1002680 */
                1_i64 => 904, /* unrecovered variant at 0x1002680 */
                2_i64 => 906, /* unrecovered variant at 0x1002680 */
                3_i64 => 914, /* unrecovered variant at 0x1002680 */
                _ => 917, /* unrecovered default arm at 0x1002680 */
            });
        }
        901 => {
            return Some(902);
        }
        902 => {
            l.v580 = (0_i64 as i8);
            return Some(920);
        }
        903 => {
            return Some(904);
        }
        904 => {
            l.v323 = (((((l.dest as u64) >> 8) as u8) as i64) as i8);
            return Some(919);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(if (l.v638 == ((0.0_f64).to_bits() as i64)) { 907 } else { 908 });
        }
        907 => {
            l.v324 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v639 as i64), 0_i64]), 0_i64]) as i128);
            l.v321 = (((_mm_unpackhi_pd(&[(l.v324 as i64), (l.v324 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v324 as i64).wrapping_add(0_i64)))) as f64);
            return Some(912);
        }
        908 => {
            return Some(if (l.v638 == (0_i64.wrapping_add(1_i64))) { 909 } else { 910 });
        }
        909 => {
            l.v321 = ((((l.v639 as i64) as i32) as i64) as f64);
            return Some(911);
        }
        910 => {
            l.v321 = ((l.v639 as i64) as f64);
            return Some(911);
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v322 = ((if ((l.v321 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(915);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v322 = ((if ((l.v640 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(915);
        }
        915 => {
            l.v323 = ((if (l.v322 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(919);
        }
        916 => {
            return Some(917);
        }
        917 => {
            l.v323 = (1_i64 as i8);
            return Some(919);
        }
        918 => {
            return Some(919);
        }
        919 => {
            l.v580 = ((l.v323 as i64) as i8);
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part23(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            let _ = sub_f40b00(&[l.dest]);
            return Some(921);
        }
        921 => {
            let _ = (((l.v325 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v326 = ((l.v598 as i64) as f64);
            return Some(if (((if ((l.v598 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.v284 as i64)) != 0_i64) { 922 } else { 924 });
        }
        922 => {
            return Some(1221);
        }
        923 => {
            return Some(924);
        }
        924 => {
            return Some(if ((l.v276.wrapping_add(1120_i64)) != 0_i64) { 925 } else { 926 });
        }
        925 => {
            l.v327 = (l.v276.wrapping_add(141_i64));
            return Some(927);
        }
        926 => {
            let _ = (l.v327, ((1.0_f64).to_bits() as i64));
            return Some(927);
        }
        927 => {
            l.v614 = (l.v327 as f64);
            l.v328 = malloc(&[3200_i64]);
            return Some(if (l.v328 == 0_i64) { 928 } else { 930 });
        }
        928 => {
            return Some(398);
        }
        929 => {
            return Some(930);
        }
        930 => {
            l.v329 = (((0.0_f64).to_bits() as i64) as f64);
            l.v330 = 0_i64;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v328);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v598 as i64) != ((0.0_f64).to_bits() as i64)) { 931 } else { 932 });
        }
        931 => {
            l.v329 = (((-1.0_f64).to_bits() as i64) as f64);
            return Some(932);
        }
        932 => {
            l.v326 = ((l.v614 as i64) as f64);
            return Some(if ((l.v614 as i64) <= (l.v329 as i64)) { 933 } else { 936 });
        }
        933 => {
            return Some(934);
        }
        934 => {
            let _ = free(&[l.v328]);
            return Some(1221);
        }
        935 => {
            return Some(936);
        }
        936 => {
            l.v330 = (((((l.v330 as i64) >> 8) << 8) | (((if ((l.v598 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v599 = (((l.v598 as i64).wrapping_mul(((l.v611 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if (((l.v580 as i64) & 1_i64) == 0_i64) { 937 } else { 938 });
        }
        937 => {
            l.v611 = ((l.v599 as i64) as i128);
            return Some(938);
        }
        938 => {
            return Some(if ((l.v285 as i64) != 0_i64) { 939 } else { 940 });
        }
        939 => {
            let _ = (((l.v332 as i64).wrapping_add(0_i64)), (((l.v611 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), (((l.v611 as i64).wrapping_add(1_i64)).wrapping_neg()));
            l.v331 = l.v519;
            return Some(941);
        }
        940 => {
            l.v331 = l.v519;
            l.v332 = ((l.v611 as i64) as i128);
            return Some(941);
        }
        941 => {
            l.v612 = ((l.v332 as i64) as i128);
            l.v333 = (l.v330.wrapping_neg());
            l.v334 = (l.a2.wrapping_add(72_i64));
            l.v588 = (l.a2.wrapping_add(80_i64));
            l.v578 = (l.a2.wrapping_add(112_i64));
            l.v581 = ((l.a2.wrapping_add(42_i64)) as i8);
            l.v595 = (0_i64 as u64);
            l.v335 = (0_i64 as i128);
            let _ = (((l.v325 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v325 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            l.v642 = ((l.v325 as i64) as i128);
            l.v619 = l.v334;
            return Some(942);
        }
        942 => {
            return Some(if (2_i64 != 0_i64) { 943 } else { 1217 });
        }
        943 => {
            return Some(if ((l.v333 < 0_i64) || ((l.v276.wrapping_add(277_i64)) == -1_i64)) { 944 } else { 969 });
        }
        944 => {
            l.v346 = (((0.0_f64).to_bits() as i64) as f64);
            l.v347 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v333 >= 0_i64) { 945 } else { 950 });
        }
        945 => {
            l.v348 = ((l.v276.wrapping_add(139_i64)) as f64);
            l.v326 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v348 as i64) == ((0.0_f64).to_bits() as i64)) { 946 } else { 947 });
        }
        946 => {
            l.v348 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(947);
        }
        947 => {
            return Some(if ((l.v276.wrapping_add(1104_i64)) == 0_i64) { 948 } else { 949 });
        }
        948 => {
            l.v348 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(949);
        }
        949 => {
            l.v347 = ((((l.v348 as i64).wrapping_add((l.v331.wrapping_add(4008_i64)))).wrapping_mul(((0.00063_f64).to_bits() as i64))) as f64);
            return Some(950);
        }
        950 => {
            return Some(if ((l.a5 as i64) == 0_i64) { 951 } else { 952 });
        }
        951 => {
            l.v346 = ((l.v347 as i64) as f64);
            return Some(952);
        }
        952 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 953 } else { 954 });
        }
        953 => {
            l.v349 = __readfsqword(&[4294965408_i64]);
            l.v350 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(955);
        }
        954 => {
            l.v559 = ((l.v346 as i64) as f64);
            l.v349 = sub_a6f8f0(&[(l.v347 as i64), (l.v326 as i64)]);
            l.v346 = ((l.v559 as i64) as f64);
            l.v335 = (0_i64 as i128);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(955);
        }
        955 => {
            l.v351 = ((l.v349 ^ ((l.v349.wrapping_shl((23_i64 as u32))) ^ ((l.v350 as i64) ^ (((l.v350 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v349 ^ (l.v349.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
            l.v352 = ((l.v331.wrapping_add(4032_i64)) as f64);
            let _ = __writefsqword(&[4294965408_i64, (l.v351 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, ((l.v350 as i64) ^ (((l.v350 as i64).wrapping_shl((23_i64 as u32))) ^ (((l.v351 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v351 as i64) ^ (((l.v350 as i64) ^ ((l.v350 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v353 = (((((((l.v350 as i64).wrapping_add(l.v349)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((l.v346 as i64).wrapping_add((l.v346 as i64))))))).wrapping_sub((l.v346 as i64))).wrapping_add((l.v597 as i64))) as f64);
            l.v354 = ((((l.v352 as i64).wrapping_mul(((0.3_f64).to_bits() as i64))).wrapping_add(((((((l.v350 as i64).wrapping_add((l.v351 as i64))).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((l.v346 as i64).wrapping_add((l.v346 as i64))))))).wrapping_sub((l.v346 as i64))).wrapping_add((l.v601 as i64))))) as f64);
            l.xg = ((l.v354 as i64) as f64);
            return Some(if (((if (l.v333 < 0_i64) { 1_i64 } else { 0_i64 }) & (l.v493 as i64)) != 0_i64) { 956 } else { 957 });
        }
        956 => {
            l.v515 = (((((((l.v350 as i64).wrapping_add(l.v349)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((l.v346 as i64).wrapping_add((l.v346 as i64))))))).wrapping_sub((l.v346 as i64))).wrapping_add((l.v597 as i64))) as f64);
            let _ = sincos(&[((l.v353 as i64).wrapping_add(((3.141592653589793_f64).to_bits() as i64))), (l.v626 as i64), (l.v625 as i64)]);
            l.v355 = ((l.v626 as i64) as i128);
            let _ = (((l.v355 as i64).wrapping_add(0_i64)), ((l.v626 as i64).wrapping_mul(((l.v612 as i64).wrapping_add(0_i64)))));
            l.v551 = ((l.v355 as i64) as i128);
            let _ = sincos(&[(l.xg as i64), (l.v628 as i64), (l.v627 as i64)]);
            l.v353 = ((l.v515 as i64) as f64);
            l.v335 = (0_i64 as i128);
            let _ = (((l.v356 as i64).wrapping_add(0_i64)), (l.v627 as i64));
            let _ = ((l.v331.wrapping_add(3536_i64)), ((l.v331.wrapping_add(3536_i64)).wrapping_sub(((l.v625 as i64).wrapping_mul((((l.v612 as i64).wrapping_add(0_i64)).wrapping_mul((l.v627 as i64))))))));
            let _ = (((l.v356 as i64).wrapping_add(1_i64)), (l.v628 as i64));
            let _ = ((l.v331.wrapping_add(3520_i64)), _mm_sub_pd(&[(l.v331.wrapping_add(3520_i64)), _mm_mul_pd(&[(l.v356 as i64), _mm_unpacklo_pd(&[(l.v551 as i64), (l.v612 as i64)])])]));
            let _ = ((l.v331.wrapping_add(4557_i64)), 0_i64);
            return Some(964);
        }
        957 => {
            return Some(if (l.v333 >= 0_i64) { 958 } else { 963 });
        }
        958 => {
            l.xg = ((l.v354 as i64) as f64);
            return Some(if ((l.v276.wrapping_add(240_i64)) != 0_i64) { 959 } else { 961 });
        }
        959 => {
            return Some(1002);
        }
        _ => None,
    }
}

// split-helper 25/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part24(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            return Some(999);
        }
        962 => {
            return Some(963);
        }
        963 => {
            return Some(964);
        }
        964 => {
            return Some(if ((l.v276.wrapping_add(128_i64)) != 0_i64) { 965 } else { 967 });
        }
        965 => {
            l.v357 = ((l.v276.wrapping_add(17_i64)) as i128);
            return Some(1003);
        }
        966 => {
            return Some(967);
        }
        967 => {
            return Some(999);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 970 } else { 971 });
        }
        970 => {
            l.v337 = __readfsqword(&[4294965408_i64]);
            l.v338 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(972);
        }
        971 => {
            l.v337 = sub_a6f8f0(&[((l.v325 as i64).wrapping_add(0_i64)), (l.v326 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(972);
        }
        972 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v338 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v337 ^ ((l.v337.wrapping_shl((23_i64 as u32))) ^ ((l.v338 as i64) ^ (((l.v338 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v337 ^ (l.v337.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v550 = ((((((l.v338 as i64).wrapping_add(l.v337)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.02000000000000002_f64).to_bits() as i64))))).wrapping_add(((0.3_f64).to_bits() as i64))) as f64);
            l.v339 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v579 as i64) < (l.v331.wrapping_add(768_i64))) { 973 } else { 974 });
        }
        973 => {
            l.v339 = (((l.v331.wrapping_add(760_i64)).wrapping_add((8_i64.wrapping_mul((l.v579 as i64))))) as f64);
            return Some(974);
        }
        974 => {
            l.yb = (sub_1fa2670(&[(l.v339 as i64), ((2.0_f64).to_bits() as i64)]) as f64);
            l.v340 = (sub_1fa2550(&[(l.yb as i64)]) as f64);
            l.v341 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.yb as i64) < ((0.0_f64).to_bits() as i64)) { 975 } else { 976 });
        }
        975 => {
            l.v342 = (((0.0_f64).to_bits() as i64) as f64);
            l.v335 = (0_i64 as i128);
            return Some(997);
        }
        976 => {
            l.v40 = ((if ((l.yb as i64) == (l.v340 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v342 = (((0.0_f64).to_bits() as i64) as f64);
            l.v335 = (0_i64 as i128);
            return Some(if ((l.v40 as i64) != 0_i64) { 977 } else { 996 });
        }
        977 => {
            l.v343 = (0_i64 as u64);
            return Some(if ((l.yb as i64) >= ((0.0_f64).to_bits() as i64)) { 978 } else { 979 });
        }
        978 => {
            l.v343 = ((l.yb as i64) as u64);
            return Some(979);
        }
        979 => {
            return Some(if ((l.yb as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 980 } else { 981 });
        }
        980 => {
            l.v343 = (-1_i64 as u64);
            return Some(981);
        }
        981 => {
            return Some(if ((l.yb as i64) >= ((4294967295.0_f64).to_bits() as i64)) { 982 } else { 984 });
        }
        982 => {
            return Some(992);
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v342 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v343 as i64) < (l.v276.wrapping_add(279_i64))) { 985 } else { 995 });
        }
        985 => {
            l.v344 = ((l.v276.wrapping_add(278_i64)).wrapping_add((24_i64.wrapping_mul((l.v343 as i64)))));
            l.v345 = ((l.v344.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v595 as i64) < (l.v345 as i64)) { 986 } else { 989 });
        }
        986 => {
            l.v341 = (((l.v344.wrapping_add(8_i64)).wrapping_add((8_i64.wrapping_mul((l.v595 as i64))))) as f64);
            return Some(if ((l.v341 as i64) == ((0.0_f64).to_bits() as i64)) { 987 } else { 988 });
        }
        987 => {
            l.v341 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(988);
        }
        988 => {
            return Some(989);
        }
        989 => {
            return Some(if (((l.v595 as i64).wrapping_add(1_i64)) < (l.v345 as i64)) { 990 } else { 994 });
        }
        990 => {
            l.v342 = (((l.v344.wrapping_add(8_i64)).wrapping_add(((8_i64.wrapping_mul((l.v595 as i64))).wrapping_add(8_i64)))) as f64);
            return Some(if ((l.v342 as i64) == ((0.0_f64).to_bits() as i64)) { 991 } else { 993 });
        }
        991 => {
            return Some(992);
        }
        992 => {
            l.v342 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(993);
        }
        993 => {
            return Some(994);
        }
        994 => {
            return Some(995);
        }
        995 => {
            return Some(996);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v353 = ((((l.v341 as i64).wrapping_mul((l.v550 as i64))).wrapping_add((l.v597 as i64))) as f64);
            l.xg = ((((l.v331.wrapping_add(4032_i64)).wrapping_mul(((0.3_f64).to_bits() as i64))).wrapping_add((((l.v342 as i64).wrapping_mul((l.v550 as i64))).wrapping_add((l.v601 as i64))))) as f64);
            l.v595 = ((l.v595 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((l.v276.wrapping_add(240_i64)) == 0_i64) { 998 } else { 1001 });
        }
        998 => {
            return Some(999);
        }
        999 => {
            l.v505 = ((l.v335 as i64) as i128);
            return Some(1004);
        }
        _ => None,
    }
}

// split-helper 26/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part25(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_100aa70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100fe00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f44e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            return Some(1002);
        }
        1002 => {
            l.v357 = ((l.v276.wrapping_add(31_i64)) as i128);
            return Some(1003);
        }
        1003 => {
            l.v505 = ((l.v357 as i64) as i128);
            return Some(1004);
        }
        1004 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            l.v516 = ((l.v353 as i64) as f64);
            let _ = sincos(&[((l.v353 as i64).wrapping_add(((3.141592653589793_f64).to_bits() as i64))), (l.v622 as i64), (l.v621 as i64)]);
            l.v535 = ((l.v622 as i64) as i128);
            l.v570 = ((l.v621 as i64) as i128);
            let _ = sincos(&[(l.xg as i64), (l.v624 as i64), (l.v623 as i64)]);
            l.v618 = ((l.v623 as i64) as i128);
            l.v583 = ((l.v624 as i64) as i128);
            l.v552 = (_mm_div_pd(&[0_i64, _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v623 as i64), (l.v623 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v535 as i64), (l.v570 as i64)]), _mm_unpacklo_pd(&[(l.v505 as i64), (l.v505 as i64)])])])]) as i128);
            l.v604 = ((_mm_unpackhi_pd(&[(l.v552 as i64), (l.v552 as i64)]).wrapping_add(0_i64)) as f64);
            l.yc = (({ let _d = (((l.v505 as i64).wrapping_add(0_i64)).wrapping_mul((l.v624 as i64))); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            let _ = sub_100aa70(&[l.v334, l.v588, 0_i64, 1_i64, l.ptr, (l.v331.wrapping_add(3472_i64)), (l.v524 as i64), (l.v331.wrapping_add(3488_i64))]);
            l.v358 = (l.v578.wrapping_add(208_i64));
            return Some(if (l.v358 != 0_i64) { 1005 } else { 1022 });
        }
        1005 => {
            l.v359 = (l.v578.wrapping_add(200_i64));
            l.v360 = (((400_i64.wrapping_mul(l.v358)).wrapping_sub(400_i64)) as u64);
            return Some(1006);
        }
        1006 => {
            return Some(if (((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(394_i64)))) != 0_i64) && ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(393_i64)))) == 1_i64)) { 1007 } else { 1020 });
        }
        1007 => {
            l.v363 = ((l.v331.wrapping_add(3472_i64)) as f64);
            l.v364 = ((l.v331.wrapping_add(3488_i64)) as f64);
            l.v369 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(344_i64)))) as i128);
            l.v365 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(296_i64)))) as f64);
            l.v366 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(304_i64)))) as f64);
            let _ = (((l.v368 as i64).wrapping_add(1_i64)), ((l.v369 as i64).wrapping_add(1_i64)));
            l.v372 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(360_i64)))) as i128);
            l.v371 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(352_i64)))) as i128);
            l.v367 = ((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(312_i64)))) as f64);
            let _ = (((l.v370 as i64).wrapping_add(1_i64)), ((l.v371 as i64).wrapping_add(1_i64)));
            let _ = (((l.v368 as i64).wrapping_add(0_i64)), ((((l.v369 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v365 as i64).wrapping_sub((l.v363 as i64))))).wrapping_mul(((l.v552 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v369 as i64).wrapping_add(0_i64)), ((((l.v369 as i64).wrapping_add(0_i64)).wrapping_add(((l.v365 as i64).wrapping_sub((l.v363 as i64))))).wrapping_mul(((l.v552 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v370 as i64).wrapping_add(0_i64)), ((((l.v371 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v367 as i64).wrapping_sub((l.v524 as i64))))).wrapping_mul((l.yc as i64))));
            let _ = (((l.v371 as i64).wrapping_add(0_i64)), ((((l.v371 as i64).wrapping_add(0_i64)).wrapping_add(((l.v367 as i64).wrapping_sub((l.v524 as i64))))).wrapping_mul((l.yc as i64))));
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), ((((l.v372 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v366 as i64).wrapping_sub((l.v364 as i64))))).wrapping_mul((l.v604 as i64))));
            l.v373 = ((((l.v359.wrapping_add(((l.v360 as i64).wrapping_add(360_i64)))).wrapping_add(((l.v366 as i64).wrapping_sub((l.v364 as i64))))).wrapping_mul((l.v604 as i64))) as f64);
            l.v374 = (_mm_cmpunord_sd(&[(l.v368 as i64), (l.v369 as i64)]) as i128);
            l.v377 = (_mm_or_pd(&[_mm_and_pd(&[(l.v374 as i64), 0_i64]), _mm_andn_pd(&[(l.v374 as i64), fmin(&[((l.v368 as i64).wrapping_add(0_i64)), ((l.v369 as i64).wrapping_add(0_i64))])])]) as i128);
            l.v375 = ((_mm_cmpunord_sd(&[(l.v370 as i64), (l.v371 as i64)]).wrapping_add(0_i64)) as f64);
            l.v376 = ((l.v364 as i64) as i128);
            let _ = (((l.v376 as i64).wrapping_add(0_i64)), fmin(&[((l.v372 as i64).wrapping_add(0_i64)), (l.v373 as i64)]));
            let _ = (((l.v377 as i64).wrapping_add(0_i64)), fmax(&[((l.v377 as i64).wrapping_add(0_i64)), (((l.v375 as i64) & 9221120237041090560_i64) | ((!(l.v375 as i64)) & fmin(&[((l.v370 as i64).wrapping_add(0_i64)), ((l.v371 as i64).wrapping_add(0_i64))])))]));
            return Some(if (((l.v377 as i64).wrapping_add(0_i64)) > ((l.v376 as i64).wrapping_add(0_i64))) { 1008 } else { 1009 });
        }
        1008 => {
            l.v376 = ((l.v377 as i64) as i128);
            return Some(1009);
        }
        1009 => {
            l.v378 = ((l.v368 as i64) as i128);
            return Some(if (((l.v368 as i64).wrapping_add(0_i64)) <= ((l.v369 as i64).wrapping_add(0_i64))) { 1010 } else { 1011 });
        }
        1010 => {
            l.v378 = ((l.v369 as i64) as i128);
            return Some(1011);
        }
        1011 => {
            let _ = (((l.v370 as i64).wrapping_add(0_i64)), fmax(&[((l.v370 as i64).wrapping_add(0_i64)), ((l.v371 as i64).wrapping_add(0_i64))]));
            l.v379 = ((l.v378 as i64) as i128);
            return Some(if (((l.v370 as i64).wrapping_add(0_i64)) <= ((l.v378 as i64).wrapping_add(0_i64))) { 1012 } else { 1013 });
        }
        1012 => {
            l.v379 = ((l.v370 as i64) as i128);
            return Some(1013);
        }
        1013 => {
            let _ = (((l.v372 as i64).wrapping_add(0_i64)), fmax(&[((l.v372 as i64).wrapping_add(0_i64)), (l.v373 as i64)]));
            l.v380 = ((l.v379 as i64) as i128);
            return Some(if (((l.v372 as i64).wrapping_add(0_i64)) <= ((l.v379 as i64).wrapping_add(0_i64))) { 1014 } else { 1015 });
        }
        1014 => {
            l.v380 = ((l.v372 as i64) as i128);
            return Some(1015);
        }
        1015 => {
            l.v381 = (_mm_and_pd(&[_mm_and_pd(&[_mm_cmpge_sd(&[(l.v380 as i64), (l.v376 as i64)]), (l.v376 as i64)]), _mm_cmpge_sd(&[(l.v380 as i64), 0_i64])]) as i128);
            return Some(if ((((l.v381 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) && (((l.v381 as i64).wrapping_add(0_i64)) <= ((1.0_f64).to_bits() as i64))) { 1016 } else { 1019 });
        }
        1016 => {
            l.v382 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == (l.ptr.wrapping_add(0_i64))) { 1017 } else { 1018 });
        }
        1017 => {
            l.v643 = ((l.v381 as i64) as i128);
            let _ = sub_1cb400(&[l.ptr]);
            let _ = (((l.v381 as i64).wrapping_add(0_i64)), ((l.v643 as i64).wrapping_add(0_i64)));
            return Some(1018);
        }
        1018 => {
            l.v361 = (l.ptr.wrapping_add(1_i64));
            l.v362 = (200_i64.wrapping_mul(l.v382));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(l.v362)), 1_i64);
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(8_i64)))), (-8116567392432202711_i64.wrapping_mul(((l.v360 as i64).wrapping_shr((4_i64 as u32))))));
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(40_i64)))), 2_i64);
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(184_i64)))), ((l.v381 as i64).wrapping_add(0_i64)));
            let _ = ((l.v361.wrapping_add((l.v362.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.v382.wrapping_add(1_i64)));
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v360 = ((l.v360 as i64).wrapping_sub(400_i64) as u64);
            return Some(if ((l.v360 as i64) != -400_i64) { 1006 } else { 1021 });
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            l.v169 = l.v573;
            return Some(if (l.v334 != 0_i64) { 1023 } else { 1028 });
        }
        1023 => {
            l.v388 = (_mm_div_pd(&[0_i64, (l.v552 as i64)]) as i128);
            let _ = ({ let _ = l.dest; ({ let _ = l.v334; ({ let _ = 0_i64; ({ let _ = (l.v331.wrapping_add(3472_i64)); ({ let _ = ((l.v331.wrapping_add(3488_i64)).wrapping_neg()); ({ let _ = (l.v524 as i64); ({ let _ = ((l.v388 as i64).wrapping_add(0_i64)); ({ let _ = (_mm_unpackhi_pd(&[(l.v388 as i64), (l.v388 as i64)]).wrapping_add(0_i64)); ({ let _d = (l.yc as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) }) }) }) }) }) }) }) });
            return Some(if (l.dest != 0_i64) { 1024 } else { 1027 });
        }
        1024 => {
            l.v389 = (((l.v331.wrapping_add(3472_i64)).wrapping_sub(l.v638)) as f64);
            l.v390 = (((l.v524 as i64).wrapping_sub((l.v640 as i64))) as f64);
            l.v391 = (((l.v639 as i64).wrapping_add((l.v331.wrapping_add(3488_i64)))) as f64);
            l.v392 = (l.ptr.wrapping_add(2_i64));
            l.v386 = (((l.v505 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.ptr.wrapping_add(2_i64)) == (l.ptr.wrapping_add(0_i64))) { 1025 } else { 1026 });
        }
        1025 => {
            l.v554 = (((l.v639 as i64).wrapping_add((l.v331.wrapping_add(3488_i64)))) as f64);
            l.yg = (((l.v524 as i64).wrapping_sub((l.v640 as i64))) as f64);
            l.v605 = (((l.v331.wrapping_add(3472_i64)).wrapping_sub(l.v638)) as f64);
            let _ = sub_1cb400(&[l.ptr]);
            l.v389 = ((l.v605 as i64) as f64);
            l.v390 = ((l.yg as i64) as f64);
            l.v391 = ((l.v554 as i64) as f64);
            l.v386 = (((l.v505 as i64).wrapping_add(0_i64)) as f64);
            return Some(1026);
        }
        1026 => {
            l.v387 = ((((l.v390 as i64).wrapping_mul((l.v390 as i64))).wrapping_add(((l.v389 as i64).wrapping_mul((l.v389 as i64))))) as f64);
            l.v385 = (({ let _d = (l.v386 as i64); if _d == 0 { 0_i64 } else { sqrt(&[(((l.v391 as i64).wrapping_mul((l.v391 as i64))).wrapping_add((l.v387 as i64)))]).wrapping_div(_d) } }) as f64);
            l.v393 = (l.ptr.wrapping_add(1_i64));
            l.v394 = (200_i64.wrapping_mul(l.v392));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(l.v394)), 0_i64);
            let _ = ((l.v393.wrapping_add((l.v394.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v393.wrapping_add((l.v394.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v393.wrapping_add((l.v394.wrapping_add(40_i64)))), 2_i64);
            let _ = ((l.v393.wrapping_add((l.v394.wrapping_add(184_i64)))), (l.v385 as i64));
            let _ = ((l.v393.wrapping_add((l.v394.wrapping_add(192_i64)))), 1_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.v392.wrapping_add(1_i64)));
            return Some(1027);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            l.v395 = (l.ptr.wrapping_add(2_i64));
            l.v276 = l.v528;
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v398 = ((l.v535 as i64) as i128);
            l.v399 = ((l.v583 as i64) as i128);
            l.v400 = (((l.v505 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 1029 } else { 1031 });
        }
        1029 => {
            return Some(1037);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            return Some(if ((l.ptr.wrapping_add(2_i64)) != (0_i64.wrapping_add(1_i64))) { 1032 } else { 1197 });
        }
        1032 => {
            return Some(if ((l.ptr.wrapping_add(2_i64)) >= (0_i64.wrapping_add(1_i64))) { 1033 } else { 1034 });
        }
        1033 => {
            let _ = sub_f44e80(&[(l.ptr.wrapping_add(1_i64)), (l.v385 as i64), (l.v386 as i64), (l.v387 as i64), 0_i64, (l.v516 as i64), (l.xg as i64), ((l.v505 as i64).wrapping_add(0_i64))]);
            return Some(1035);
        }
        1034 => {
            let _ = sub_100fe00(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(1035);
        }
        1035 => {
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v398 = ((l.v535 as i64) as i128);
            l.v399 = ((l.v583 as i64) as i128);
            l.v400 = (((l.v505 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 1036 } else { 1196 });
        }
        1036 => {
            return Some(1037);
        }
        1037 => {
            return Some(if (l.v333 < 0_i64) { 1038 } else { 1040 });
        }
        1038 => {
            return Some(1212);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part26(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        1040 => {
            l.v402 = (1_i64 as i8);
            l.v403 = (0_i64 as i8);
            return Some(1041);
        }
        1041 => {
            l.v406 = (((l.v400 as i64).wrapping_add(((-0.12_f64).to_bits() as i64))) as f64);
            l.v407 = ((l.v331.wrapping_add(3472_i64)) as f64);
            l.v408 = ((l.v331.wrapping_add(3488_i64)) as f64);
            l.v409 = (((((l.v398 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v406 as i64).wrapping_mul(((l.v618 as i64).wrapping_add(0_i64)))))).wrapping_add((l.v407 as i64))) as f64);
            l.v410 = (((((l.v399 as i64).wrapping_add(0_i64)).wrapping_mul((l.v406 as i64))).wrapping_add((l.v524 as i64))) as f64);
            l.v411 = (((((l.v570 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v406 as i64).wrapping_mul(((l.v618 as i64).wrapping_add(0_i64)))))).wrapping_add((l.v408 as i64))) as f64);
            l.v571 = ((l.v411 as i64) as f64);
            return Some(if ((l.v403 as i64) != 0_i64) { 1042 } else { 1099 });
        }
        1042 => {
            return Some(if ((l.v402 as i64) != 0_i64) { 1043 } else { 1044 });
        }
        1043 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1044);
        }
        1044 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(192_i64)) != 0_i64) { 1045 } else { 1048 });
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            l.v412 = (4609753056924675352_i64 as u64);
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1096);
        }
        1047 => {
            return Some(1048);
        }
        1048 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(10_i64)) == 2_i64) { 1049 } else { 1088 });
        }
        1049 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(32_i64)) != 0_i64) { 1050 } else { 1056 });
        }
        1050 => {
            l.v506 = ((l.v406 as i64) as f64);
            l.v584 = ((l.v410 as i64) as f64);
            l.v536 = ((l.v409 as i64) as f64);
            l.v414 = ({ let _ = l.v334; ({ let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_add(9_i64)); ({ let _ = (l.v407 as i64); ({ let _ = (l.v408 as i64); ({ let _ = (l.v411 as i64); ({ let _ = ((l.v335 as i64).wrapping_add(0_i64)); ({ let _ = (l.v396 as i64); (l.v397 as i64) }) }) }) }) }) }) });
            return Some(if (l.v414 != 0_i64) { 1051 } else { 1053 });
        }
        1051 => {
            l.v383 = (l.v414.wrapping_add(112_i64));
            l.v384 = (l.v414.wrapping_add(120_i64));
            l.v415 = (l.v414.wrapping_add(128_i64));
            l.v395 = (l.v414.wrapping_add(136_i64));
            l.v416 = (l.v414.wrapping_add(152_i64));
            l.v417 = (l.v414.wrapping_add(144_i64));
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v406 = ((l.v506 as i64) as f64);
            return Some(1070);
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            l.v412 = (0_i64 as u64);
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1054);
        }
        1054 => {
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v409 = ((l.v536 as i64) as f64);
            l.v410 = ((l.v584 as i64) as f64);
            l.v406 = ((l.v506 as i64) as f64);
            return Some(1096);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) == 1_i64) { 1057 } else { 1062 });
        }
        1057 => {
            l.v437 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)) as u64);
            l.v412 = (0_i64 as u64);
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v437 as i64) >= (l.v578.wrapping_add(208_i64))) { 1058 } else { 1060 });
        }
        1058 => {
            return Some(1096);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v438 = (l.v578.wrapping_add(200_i64));
            l.v439 = (400_i64.wrapping_mul((l.v437 as i64)));
            l.v383 = (l.v438.wrapping_add((l.v439.wrapping_add(344_i64))));
            l.v384 = (l.v438.wrapping_add((l.v439.wrapping_add(352_i64))));
            l.v415 = (l.v438.wrapping_add((l.v439.wrapping_add(360_i64))));
            l.v395 = (l.v438.wrapping_add((l.v439.wrapping_add(296_i64))));
            l.v416 = (l.v438.wrapping_add((l.v439.wrapping_add(312_i64))));
            l.v417 = (l.v438.wrapping_add((l.v439.wrapping_add(304_i64))));
            return Some(1070);
        }
        1061 => {
            return Some(1062);
        }
        1062 => {
            l.v412 = (0_i64 as u64);
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64) { 1063 } else { 1086 });
        }
        1063 => {
            l.v507 = ((l.v406 as i64) as f64);
            l.v440 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(3_i64)) as u64);
            l.v441 = ({ let _ = l.v334; ({ let _ = (l.v407 as i64); ({ let _ = (l.v408 as i64); ({ let _ = (l.v411 as i64); ({ let _ = ((l.v335 as i64).wrapping_add(0_i64)); ({ let _ = (l.v396 as i64); ({ let _ = (l.v397 as i64); ({ let _ = (l.v406 as i64); ((0.0_f64).to_bits() as i64) }) }) }) }) }) }) }) });
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v441 == 0_i64) { 1064 } else { 1066 });
        }
        1064 => {
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v406 = ((l.v507 as i64) as f64);
            l.v412 = (0_i64 as u64);
            return Some(1096);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v406 = ((l.v507 as i64) as f64);
            l.v412 = (0_i64 as u64);
            return Some(if ((l.v440 as i64) >= (l.v441.wrapping_add(64_i64))) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(1096);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            l.v442 = (l.v441.wrapping_add(56_i64));
            l.v383 = (l.v442.wrapping_add(((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add(16_i64))));
            l.v384 = (l.v442.wrapping_add(((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add(24_i64))));
            l.v415 = (l.v442.wrapping_add(((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add(32_i64))));
            l.v395 = (l.v442.wrapping_add(((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add(40_i64))));
            l.v416 = (l.v442.wrapping_add(((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add(48_i64))));
            l.v417 = ((104_i64.wrapping_mul((l.v440 as i64))).wrapping_add((l.v442.wrapping_add(56_i64))));
            return Some(1070);
        }
        1070 => {
            return Some(if ((l.v410 as i64) >= (l.v416.wrapping_add(l.v384))) { 1071 } else { 1073 });
        }
        1071 => {
            return Some(1046);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            l.v412 = (-4613618979930100456_i64 as u64);
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v384.wrapping_sub(l.v416)) >= (l.v410 as i64)) { 1074 } else { 1076 });
        }
        1074 => {
            return Some(1096);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            l.v412 = (0_i64 as u64);
            return Some(if ((l.v383.wrapping_sub(l.v395)) >= (l.v409 as i64)) { 1077 } else { 1079 });
        }
        1077 => {
            l.v413 = (((-1.570796326794897_f64).to_bits() as i64) as f64);
            return Some(1096);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            l.v413 = (((1.570796326794897_f64).to_bits() as i64) as f64);
            return Some(if ((l.v409 as i64) >= (l.v395.wrapping_add(l.v383))) { 1080 } else { 1082 });
        }
        _ => None,
    }
}

// split-helper 28/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part27(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let asin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1096);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            return Some(if ((l.v415.wrapping_sub(l.v417)) >= (l.v571 as i64)) { 1083 } else { 1085 });
        }
        1083 => {
            l.v413 = (((3.141592653589793_f64).to_bits() as i64) as f64);
            return Some(1096);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1096);
        }
        1087 => {
            return Some(1088);
        }
        1088 => {
            l.v506 = ((l.v406 as i64) as f64);
            l.v418 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(56_i64)) as i128);
            l.v419 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(4_i64)) as i128);
            l.v420 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(6_i64)) as i128);
            l.v421 = (_mm_sub_pd(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.v418 as i64)]) as i128);
            l.v422 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v420 as i64)]), (l.v419 as i64)]) as i128);
            let _ = (((l.v419 as i64).wrapping_add(0_i64)), ((l.v418 as i64).wrapping_add(0_i64)));
            l.v423 = (_mm_sub_pd(&[_mm_shuffle_pd(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.v420 as i64), 2_i64]), _mm_unpacklo_pd(&[(l.v418 as i64), (l.v418 as i64)])]) as i128);
            l.v424 = (_mm_sub_pd(&[_mm_unpackhi_pd(&[(l.v420 as i64), ((l.ptr.wrapping_add(1_i64)).wrapping_add(7_i64))]), (l.v419 as i64)]) as i128);
            l.v425 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(l.v421 as i64), (l.v421 as i64), 1_i64]), (l.v424 as i64)]) as i128);
            l.v426 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(l.v424 as i64), (l.v422 as i64), 1_i64]), _mm_unpackhi_pd(&[(l.v421 as i64), (l.v422 as i64)])]) as i128);
            l.v427 = ((((l.v426 as i64).wrapping_add(0_i64)).wrapping_sub((_mm_unpackhi_pd(&[(l.v426 as i64), (l.v426 as i64)]).wrapping_add(0_i64)))) as f64);
            l.v428 = (_mm_sub_pd(&[_mm_mul_pd(&[(l.v422 as i64), (l.v423 as i64)]), (l.v425 as i64)]) as i128);
            l.v429 = (_mm_mul_pd(&[(l.v428 as i64), (l.v428 as i64)]) as i128);
            let _ = (((l.v418 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v429 as i64), (l.v429 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v427 as i64).wrapping_mul((l.v427 as i64))).wrapping_add(((l.v429 as i64).wrapping_add(0_i64)))))));
            l.v430 = (0_i64 as i128);
            let _ = (((l.v430 as i64).wrapping_add(0_i64)), sqrt(&[((l.v418 as i64).wrapping_add(0_i64))]));
            l.v431 = (((0.0_f64).to_bits() as i64) as f64);
            l.v432 = ((l.v642 as i64) as i128);
            return Some(if (((l.v430 as i64).wrapping_add(0_i64)) >= ((1.0e-12_f64).to_bits() as i64)) { 1089 } else { 1092 });
        }
        1089 => {
            l.v433 = (({ let _d = ((l.v430 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v427 as i64).wrapping_div(_d) } }) as f64);
            l.v434 = (_mm_div_pd(&[(l.v428 as i64), _mm_unpacklo_pd(&[(l.v430 as i64), (l.v430 as i64)])]) as i128);
            return Some(if (((((l.v571 as i64).wrapping_sub((l.v408 as i64))).wrapping_mul(((l.v434 as i64).wrapping_add(0_i64)))).wrapping_add((((_mm_unpackhi_pd(&[(l.v434 as i64), (l.v434 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v410 as i64).wrapping_sub((l.v524 as i64))))).wrapping_add((((l.v409 as i64).wrapping_sub((l.v407 as i64))).wrapping_mul((l.v433 as i64))))))) > ((0.0_f64).to_bits() as i64)) { 1090 } else { 1091 });
        }
        1090 => {
            l.v433 = (((l.v433 as i64).wrapping_neg()) as f64);
            let _ = (((l.v434 as i64).wrapping_add(0_i64)), (((l.v434 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v434 as i64).wrapping_add(1_i64)), (((l.v434 as i64).wrapping_add(1_i64)).wrapping_neg()));
            return Some(1091);
        }
        1091 => {
            l.v431 = ((l.v433 as i64) as f64);
            l.v432 = ((l.v434 as i64) as i128);
            return Some(1092);
        }
        1092 => {
            l.yd = ((l.v431 as i64) as f64);
            l.v584 = ((l.v410 as i64) as f64);
            l.v536 = ((l.v409 as i64) as f64);
            l.v606 = (((l.v432 as i64).wrapping_add(0_i64)) as f64);
            l.v555 = ((_mm_unpackhi_pd(&[(l.v432 as i64), (l.v432 as i64)]).wrapping_add(0_i64)) as f64);
            l.v435 = (asin(&[fmin(&[((1.0_f64).to_bits() as i64), fmax(&[((-1.0_f64).to_bits() as i64), (l.v555 as i64)])])]) as f64);
            l.v412 = ((l.v435 as i64) as u64);
            return Some(if (fabs(&[(l.v555 as i64)]) < ((0.999_f64).to_bits() as i64)) { 1093 } else { 1095 });
        }
        1093 => {
            l.v556 = ((l.v435 as i64) as f64);
            l.v436 = (atan2(&[(l.yd as i64), (l.v606 as i64)]) as f64);
            l.v412 = ((l.v556 as i64) as u64);
            l.v413 = ((l.v436 as i64) as f64);
            return Some(1054);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v406 = ((l.v506 as i64) as f64);
            l.v413 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1096);
        }
        1096 => {
            l.v443 = (l.v331.wrapping_add(3376_i64));
            l.v444 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v444 == l.v574) { 1097 } else { 1098 });
        }
        1097 => {
            l.v509 = ((l.v406 as i64) as f64);
            l.yh = ((l.v413 as i64) as f64);
            l.v558 = ((l.v412 as i64) as u64);
            l.v607 = (l.v331.wrapping_add(3376_i64));
            let _ = sub_1ca6a0(&[l.v574]);
            l.v443 = l.v607;
            l.v412 = ((l.v558 as i64) as u64);
            l.v413 = ((l.yh as i64) as f64);
            l.v406 = ((l.v509 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v396 = ((l.v516 as i64) as f64);
            l.v335 = (0_i64 as i128);
            return Some(1098);
        }
        1098 => {
            l.v445 = (l.v574.wrapping_add(1_i64));
            l.v446 = (896_i64.wrapping_mul(l.v444));
            let _ = ((l.v445.wrapping_add(l.v446)), 32_i64);
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(8_i64)))), (l.v409 as i64));
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(16_i64)))), (l.v410 as i64));
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(24_i64)))), (l.v571 as i64));
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(32_i64)))), (l.v413 as i64));
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(40_i64)))), (l.v412 as i64));
            let _ = ((l.v445.wrapping_add((l.v446.wrapping_add(48_i64)))), l.v443);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v444.wrapping_add(1_i64)));
            l.v334 = l.v619;
            return Some(1099);
        }
        1099 => {
            l.v447 = 4607182418800017408_i64;
            return Some(if ((l.v528.wrapping_add(2656_i64)) == 0_i64) { 1100 } else { 1101 });
        }
        1100 => {
            l.v447 = 0_i64;
            return Some(1101);
        }
        1101 => {
            return Some(if (((l.a5 as i64) != 0_i64) && ((l.v528.wrapping_add(2685_i64)) == 1_i64)) { 1102 } else { 1103 });
        }
        1102 => {
            l.v447 = 4611686018427387904_i64;
            return Some(1103);
        }
        1103 => {
            return Some(if (((l.v406 as i64) < ((20.0_f64).to_bits() as i64)) || (((l.v331.wrapping_add(4546_i64)) == 0_i64) || ((l.v581 as i64) == 0_i64))) { 1104 } else { 1106 });
        }
        1104 => {
            return Some(1212);
        }
        1105 => {
            return Some(1106);
        }
        1106 => {
            l.v40 = ((if ((l.v528.wrapping_add(2659_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v557 = l.v447;
            l.v620 = l.v333;
            return Some(if (!((l.v40 as i64) != 0_i64)) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(1181);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            l.v537 = ((l.v409 as i64) as f64);
            l.v585 = ((l.v410 as i64) as f64);
            l.v508 = ((l.v406 as i64) as f64);
            return Some(if ((l.v579 as i64) != 0_i64) { 1110 } else { 1187 });
        }
        1110 => {
            return Some(if ((l.v579 as i64) == 1_i64) { 1111 } else { 1115 });
        }
        1111 => {
            l.v448 = (l.v331.wrapping_add(3216_i64));
            return Some(if (l.v448 == 0_i64) { 1112 } else { 1114 });
        }
        1112 => {
            return Some(1130);
        }
        1113 => {
            return Some(1114);
        }
        1114 => {
            return Some(1186);
        }
        1115 => {
            return Some(if ((l.v579 as i64) != 2_i64) { 1116 } else { 1128 });
        }
        1116 => {
            l.v449 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1117 } else { 1122 });
        }
        1117 => {
            l.v450 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1118 } else { 1120 });
        }
        1118 => {
            return Some(1126);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part28(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5c960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1134);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.dest = l.src;
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v447 = l.v557;
            l.v406 = ((l.v508 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v396 = ((l.v516 as i64) as f64);
            l.v335 = (0_i64 as i128);
            l.v449 = 0_i64;
            l.v450 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 1123 } else { 1125 });
        }
        1123 => {
            return Some(1134);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            l.v169 = l.v573;
            return Some(1178);
        }
        1127 => {
            return Some(1128);
        }
        1128 => {
            l.v448 = (l.v331.wrapping_add(3232_i64));
            return Some(if (l.v448 == 0_i64) { 1129 } else { 1185 });
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            let _ = sub_a5c960(&[l.v384, l.v395, l.v383]);
            l.v447 = l.v557;
            l.v406 = ((l.v508 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v396 = ((l.v516 as i64) as f64);
            l.v335 = (0_i64 as i128);
            l.v449 = 0_i64;
            l.v450 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1131 } else { 1133 });
        }
        1131 => {
            return Some(1126);
        }
        1132 => {
            return Some(1133);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            l.v451 = (l.v449.wrapping_add(29_i64));
            return Some(1135);
        }
        1135 => {
            return Some(if true { 1136 } else { 1177 });
        }
        1136 => {
            l.v452 = (l.v450.wrapping_add(45_i64));
            l.ye = (l.v450.wrapping_add(313_i64));
            l.v453 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ye))));
            l.v454 = -1_i64;
            return Some(1137);
        }
        1137 => {
            return Some(if (l.v453 == 0_i64) { 1138 } else { 1140 });
        }
        1138 => {
            l.v454 = l.ye;
            return Some(1173);
        }
        1139 => {
            return Some(1140);
        }
        1140 => {
            l.v455 = (l.v452.wrapping_add(24_i64));
            l.v456 = ((l.v452.wrapping_add(2_i64)) as u64);
            l.v457 = (((l.v456 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v456 as i64) >= 7_i64) { 1141 } else { 1142 });
        }
        1141 => {
            l.v456 = (7_i64 as u64);
            return Some(1142);
        }
        1142 => {
            l.v458 = ((l.v457 as i64).wrapping_neg());
            l.v459 = (memcmp(&[0_i64, (l.v452.wrapping_add(1_i64)), (l.v456 as i64)]) as i32);
            return Some(if ((l.v459 as i64) != 0_i64) { 1143 } else { 1144 });
        }
        1143 => {
            l.v458 = (l.v459 as i64);
            return Some(1144);
        }
        1144 => {
            l.v460 = (((if (l.v458 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v458 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v454 = (l.v454 as i64).wrapping_add(1_i64) as i64;
            l.v453 = (l.v453 as i64).wrapping_sub(24_i64);
            l.v452 = l.v455;
            return Some(if ((l.v460 as i64) == 1_i64) { 1137 } else { 1145 });
        }
        1145 => {
            return Some(if ((l.v460 as i64) == 0_i64) { 1146 } else { 1172 });
        }
        1146 => {
            l.v461 = (4_i64.wrapping_mul(l.v454));
            l.v462 = (((l.v450.wrapping_add(l.v461)) as u8) as i64);
            l.v331 = l.v519;
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v409 = ((l.v537 as i64) as f64);
            l.v410 = ((l.v585 as i64) as f64);
            l.v406 = ((l.v508 as i64) as f64);
            l.v447 = l.v557;
            l.v463 = (l.v450.wrapping_add(l.v461));
            l.v276 = l.v528;
            return Some(match l.v462 {
                0_i64 => 1148, /* unrecovered variant at 0x1002680 */
                1_i64 => 1150, /* unrecovered variant at 0x1002680 */
                2_i64 => 1155, /* unrecovered variant at 0x1002680 */
                3_i64 => 1163, /* unrecovered variant at 0x1002680 */
                _ => 1169, /* unrecovered default arm at 0x1002680 */
            });
        }
        1147 => {
            return Some(1148);
        }
        1148 => {
            return Some(1126);
        }
        1149 => {
            return Some(1150);
        }
        1150 => {
            l.v467 = ((l.v463.wrapping_add(1_i64)) as i8);
            l.v169 = l.v573;
            return Some(if ((l.v467 as i64) == 0_i64) { 1151 } else { 1153 });
        }
        1151 => {
            return Some(1178);
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            return Some(1181);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            l.v464 = (l.v463.wrapping_add(1_i64));
            return Some(if (l.v464 != 0_i64) { 1156 } else { 1160 });
        }
        1156 => {
            return Some(if (l.v464 == 1_i64) { 1157 } else { 1158 });
        }
        1157 => {
            l.v465 = ((l.v463.wrapping_add(2_i64)) as f64);
            return Some(1159);
        }
        1158 => {
            l.v465 = ((l.v463.wrapping_add(2_i64)) as f64);
            return Some(1159);
        }
        1159 => {
            return Some(1161);
        }
        _ => None,
    }
}

// split-helper 30/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part29(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v468 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v463.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v465 = (((_mm_unpackhi_pd(&[(l.v468 as i64), (l.v468 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v468 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1161);
        }
        1161 => {
            l.v466 = ((if ((l.v465 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1164);
        }
        1162 => {
            return Some(1163);
        }
        1163 => {
            l.v466 = ((if ((l.v463.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1164);
        }
        1164 => {
            l.v169 = l.v573;
            return Some(if ((l.v466 as i64) != 0_i64) { 1165 } else { 1167 });
        }
        1165 => {
            return Some(1178);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(1181);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            l.v169 = l.v573;
            l.v276 = l.v528;
            return Some(1181);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            return Some(1173);
        }
        1173 => {
            l.v331 = l.v519;
            l.v335 = (0_i64 as i128);
            l.v396 = ((l.v516 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v409 = ((l.v537 as i64) as f64);
            l.v410 = ((l.v585 as i64) as f64);
            l.v406 = ((l.v508 as i64) as f64);
            l.v447 = l.v557;
            l.v18 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 1174 } else { 1176 });
        }
        1174 => {
            return Some(1177);
        }
        1175 => {
            return Some(1176);
        }
        1176 => {
            l.v450 = (l.v450.wrapping_add((l.v454.wrapping_add(79_i64))));
            return Some(1135);
        }
        1177 => {
            l.v169 = l.v573;
            l.v276 = l.v528;
            return Some(1178);
        }
        1178 => {
            return Some(if ((l.v331.wrapping_add(3984_i64)) == ((0.0_f64).to_bits() as i64)) { 1179 } else { 1180 });
        }
        1179 => {
            l.v406 = (((l.v406 as i64).wrapping_add(((7.0_f64).to_bits() as i64))) as f64);
            return Some(1180);
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            l.v469 = (fmin(&[(l.v406 as i64), ((500.0_f64).to_bits() as i64)]) as f64);
            l.v470 = (l.v331.wrapping_add(3368_i64));
            l.v471 = ((l.v331.wrapping_add(4528_i64)) as i32);
            l.v472 = (l.v574.wrapping_add(2_i64));
            return Some(if (l.v472 == l.v574) { 1182 } else { 1183 });
        }
        1182 => {
            l.v510 = ((l.v469 as i64) as f64);
            l.yi = (l.v331.wrapping_add(3368_i64));
            let _ = sub_1ca6a0(&[l.v574]);
            l.v470 = l.yi;
            l.v447 = l.v557;
            l.v469 = ((l.v510 as i64) as f64);
            l.v397 = ((l.xg as i64) as f64);
            l.v396 = ((l.v516 as i64) as f64);
            l.v335 = (0_i64 as i128);
            return Some(1183);
        }
        1183 => {
            l.v473 = (l.v574.wrapping_add(1_i64));
            l.v474 = (896_i64.wrapping_mul(l.v472));
            let _ = ((l.v473.wrapping_add(l.v474)), 31_i64);
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(12_i64)))), (l.v471 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(16_i64)))), (l.v409 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(24_i64)))), (l.v410 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(32_i64)))), (l.v571 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(40_i64)))), (l.v396 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(48_i64)))), (l.v397 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(56_i64)))), (l.v469 as i64));
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(64_i64)))), l.v447);
            let _ = ((l.v473.wrapping_add((l.v474.wrapping_add(72_i64)))), l.v470);
            let _ = ((l.v574.wrapping_add(2_i64)), (l.v472.wrapping_add(1_i64)));
            l.v333 = l.v620;
            l.v334 = l.v619;
            return Some(1212);
        }
        1184 => {
            return Some(1185);
        }
        1185 => {
            return Some(1186);
        }
        1186 => {
            return Some(1191);
        }
        1187 => {
            l.v448 = l.v613;
            return Some(if (l.v613 == 0_i64) { 1188 } else { 1190 });
        }
        1188 => {
            return Some(1130);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            l.v449 = (l.v448.wrapping_add(16_i64));
            l.v450 = (l.v449.wrapping_add(28_i64));
            return Some(if (l.v450 == 0_i64) { 1192 } else { 1194 });
        }
        1192 => {
            return Some(1126);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            return Some(1134);
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            l.v401 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(23_i64)) as f64);
            return Some(if (l.v333 >= 0_i64) { 1198 } else { 1200 });
        }
        1198 => {
            l.v402 = (0_i64 as i8);
            l.v400 = (((l.v400 as i64).wrapping_mul((l.v401 as i64))) as f64);
            l.v403 = (1_i64 as i8);
            return Some(1041);
        }
        1199 => {
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/31 | addr=0x1002680 | source=crates/kr-sim/src/game/actions.rs:1360 | blocks=1200..1232
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1002680_part30(l: &mut Locals1002680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100a170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64)) == 1_i64) && ({ let _ = ({ l.v553 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(23_i64)) as f64); (l.v553 as i64) }); ({ let _ = ({ l.v404 = ({ let _ = l.v334; ({ let _ = ((l.ptr.wrapping_add(1_i64)).wrapping_add(9_i64)); ({ let _ = (l.v385 as i64); ({ let _ = (l.v401 as i64); ({ let _ = (l.v387 as i64); ({ let _ = ((l.v335 as i64).wrapping_add(0_i64)); ({ let _ = (l.v396 as i64); ({ let _ = (l.v397 as i64); (l.v400 as i64) }) }) }) }) }) }) }) }); (l.v404 as i64) }); ({ let _ = ({ l.v401 = ((l.v553 as i64) as f64); (l.v401 as i64) }); ({ let _ = ({ l.v399 = ((l.v583 as i64) as i128); (l.v399 as i64) }); ({ let _ = ({ l.v398 = ((l.v535 as i64) as i128); (l.v398 as i64) }); ({ let _ = ({ l.v335 = (0_i64 as i128); (l.v335 as i64) }); (l.v404 != 0_i64) }) }) }) }) }) })) { 1201 } else { 1205 });
        }
        1201 => {
            return Some(if (((((l.v493 as i64) | (l.v404.wrapping_add(347_i64))) & 1_i64) != 0_i64) || (((l.v553 as i64) < ((0.0_f64).to_bits() as i64)) || ((l.v404.wrapping_add(359_i64)) != 0_i64))) { 1202 } else { 1204 });
        }
        1202 => {
            return Some(1212);
        }
        1203 => {
            return Some(1204);
        }
        1204 => {
            return Some(1209);
        }
        1205 => {
            return Some(if ((((l.v493 as i64) & 1_i64) | (if ((l.v401 as i64) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) != 0_i64) { 1206 } else { 1208 });
        }
        1206 => {
            return Some(1212);
        }
        1207 => {
            return Some(1208);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            l.v405 = (0_i64 as i128);
            return Some(if (((l.v580 as i64) & 1_i64) == 0_i64) { 1210 } else { 1211 });
        }
        1210 => {
            l.v405 = (0_i64 as i128);
            let _ = (((l.v405 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub((l.v401 as i64))));
            return Some(1211);
        }
        1211 => {
            let _ = (((l.v405 as i64).wrapping_add(0_i64)), (((l.v405 as i64).wrapping_add(0_i64)).wrapping_mul((l.v599 as i64))));
            let _ = (((l.v398 as i64).wrapping_add(0_i64)), (((l.v398 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v405 as i64).wrapping_add(0_i64)))));
            l.v336 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v398 as i64), (l.v405 as i64)]), _mm_unpacklo_pd(&[(l.v618 as i64), (l.v399 as i64)])]) as i128);
            let _ = ((l.v331.wrapping_add(3536_i64)), ((l.v331.wrapping_add(3536_i64)).wrapping_sub((((l.v570 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v405 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v618 as i64).wrapping_add(0_i64)))))))));
            let _ = ((l.v331.wrapping_add(3520_i64)), _mm_sub_pd(&[(l.v331.wrapping_add(3520_i64)), (l.v336 as i64)]));
            let _ = ((l.v331.wrapping_add(4557_i64)), 0_i64);
            return Some(1212);
        }
        1212 => {
            let _ = (((l.v325 as i64).wrapping_add(0_i64)), 0_i64);
            l.v326 = ((l.v614 as i64) as f64);
            return Some(if ((l.v614 as i64) > l.v333) { 1213 } else { 1215 });
        }
        1213 => {
            return Some(942);
        }
        1214 => {
            return Some(1215);
        }
        1215 => {
            return Some(1217);
        }
        1216 => {
            return Some(942);
        }
        1217 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 1218 } else { 1220 });
        }
        1218 => {
            l.v328 = (l.ptr.wrapping_add(1_i64));
            return Some(934);
        }
        1219 => {
            return Some(1220);
        }
        1220 => {
            return Some(1221);
        }
        1221 => {
            let _ = sub_100a170(&[l.v519, l.v169, ((l.v325 as i64).wrapping_add(0_i64)), (l.v326 as i64)]);
            return Some(if ((l.v615 as i64) != 0_i64) { 1222 } else { 1223 });
        }
        1222 => {
            let _ = free(&[l.s2]);
            return Some(1223);
        }
        1223 => {
            l.v475 = l.v610;
            l.v206 = l.v609;
            return Some(if (l.v610 != 0_i64) { 1224 } else { 1228 });
        }
        1224 => {
            return Some(1225);
        }
        1225 => {
            return Some(if (_InterlockedDecrement64(&[l.v475]) == 0_i64) { 1226 } else { 1227 });
        }
        1226 => {
            let _ = sub_a37490(&[l.v475]);
            return Some(1227);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            return Some(1229);
        }
        1229 => {
            return Some(if ((l.v206 != 0_i64) && (_InterlockedDecrement64(&[l.v206]) == 0_i64)) { 1230 } else { 1231 });
        }
        1230 => {
            let _ = sub_a37490(&[l.v206]);
            return Some(1231);
        }
        1231 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1002680 | size=20228B | source=crates/kr-sim/src/game/actions.rs:1360
// attributed_module=kr_sim::game::actions | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/actions.rs:977 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1002680(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: u8, mut a6: f64, mut a7: f64) {
    let mut l = Locals1002680 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        cosx: 0.0_f64,
        dest: 0_i64,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        k: 0_i64,
        m: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        s2: 0_i64,
        sinx: 0.0_f64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0.0_f64,
        v115: 0_i32,
        v116: 0_i64,
        v117: 0_i32,
        v118: 0_i64,
        v119: 0.0_f64,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_u64,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i32,
        v132: 0_i8,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0.0_f64,
        v137: 0_i128,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i32,
        v147: 0_i8,
        v148: 0_i64,
        v149: 0_u64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0.0_f64,
        v158: 0.0_f64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_u64,
        v161: 0_u64,
        v162: 0_u64,
        v163: 0.0_f64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0.0_f64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0.0_f64,
        v177: 0_i32,
        v178: 0_i64,
        v179: 0_i64,
        v18: false,
        v180: 0_i64,
        v181: 0.0_f64,
        v182: 0_i32,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v193: 0_i8,
        v194: 0.0_f64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_u64,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0.0_f64,
        v202: 0.0_f64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_u64,
        v211: 0_i64,
        v212: 0.0_f64,
        v213: 0.0_f64,
        v214: 0_i64,
        v215: 0_i8,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0.0_f64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_u64,
        v223: 0_u64,
        v224: 0_i64,
        v225: 0_i32,
        v226: 0_i8,
        v227: 0_i64,
        v228: 0_i8,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i16,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i8,
        v237: 0.0_f64,
        v238: 0_i64,
        v239: 0.0_f64,
        v24: 0_i64,
        v240: 0.0_f64,
        v241: 0_i32,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i32,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i32,
        v250: 0_i32,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_u64,
        v254: 0_u64,
        v255: 0_u64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_u64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_u64,
        v264: 0_u64,
        v265: 0_u64,
        v267: 0.0_f64,
        v268: 0_u64,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0.0_f64,
        v271: 0_i32,
        v272: 0_i64,
        v273: 0.0_f64,
        v274: 0.0_f64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v28: 0_i64,
        v280: 0.0_f64,
        v281: 0.0_f64,
        v282: 0.0_f64,
        v283: 0.0_f64,
        v284: 0_i8,
        v285: 0_i8,
        v286: 0_i64,
        v287: 0_i128,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0.0_f64,
        v291: 0.0_f64,
        v292: 0.0_f64,
        v293: 0.0_f64,
        v294: 0_u64,
        v295: 0_u64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0.0_f64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0.0_f64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_u64,
        v307: 0_u64,
        v308: 0_u64,
        v309: 0_u64,
        v31: false,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_u64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_u64,
        v319: 0.0_f64,
        v32: 0_i64,
        v320: 0.0_f64,
        v321: 0.0_f64,
        v322: false,
        v323: 0_i8,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0.0_f64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0.0_f64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i128,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i64,
        v338: 0_u64,
        v339: 0.0_f64,
        v34: 0_i64,
        v340: 0.0_f64,
        v341: 0.0_f64,
        v342: 0.0_f64,
        v343: 0_u64,
        v344: 0_i64,
        v345: 0_u64,
        v346: 0.0_f64,
        v347: 0.0_f64,
        v348: 0.0_f64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_u64,
        v351: 0_u64,
        v352: 0.0_f64,
        v353: 0.0_f64,
        v354: 0.0_f64,
        v355: 0_i128,
        v356: 0_i128,
        v357: 0_i128,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i8,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0.0_f64,
        v364: 0.0_f64,
        v365: 0.0_f64,
        v366: 0.0_f64,
        v367: 0.0_f64,
        v368: 0_i128,
        v369: 0_i128,
        v37: 0.0_f64,
        v370: 0_i128,
        v371: 0_i128,
        v372: 0_i128,
        v373: 0.0_f64,
        v374: 0_i128,
        v375: 0.0_f64,
        v376: 0_i128,
        v377: 0_i128,
        v378: 0_i128,
        v379: 0_i128,
        v38: 0_i8,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0.0_f64,
        v386: 0.0_f64,
        v387: 0.0_f64,
        v388: 0_i128,
        v389: 0.0_f64,
        v39: 0.0_f64,
        v390: 0.0_f64,
        v391: 0.0_f64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0.0_f64,
        v397: 0.0_f64,
        v398: 0_i128,
        v399: 0_i128,
        v40: false,
        v400: 0.0_f64,
        v401: 0.0_f64,
        v402: 0_i8,
        v403: 0_i8,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0.0_f64,
        v407: 0.0_f64,
        v408: 0.0_f64,
        v409: 0.0_f64,
        v41: 0_i128,
        v410: 0.0_f64,
        v411: 0.0_f64,
        v412: 0_u64,
        v413: 0.0_f64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i128,
        v419: 0_i128,
        v42: 0.0_f64,
        v420: 0_i128,
        v421: 0_i128,
        v422: 0_i128,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0.0_f64,
        v428: 0_i128,
        v429: 0_i128,
        v43: 0.0_f64,
        v430: 0_i128,
        v431: 0.0_f64,
        v432: 0_i128,
        v433: 0.0_f64,
        v434: 0_i128,
        v435: 0.0_f64,
        v436: 0.0_f64,
        v437: 0_u64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0.0_f64,
        v440: 0_u64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0.0_f64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_u64,
        v457: 0_u64,
        v458: 0_i64,
        v459: 0_i32,
        v46: 0_i64,
        v460: 0_i8,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0.0_f64,
        v466: false,
        v467: 0_i8,
        v468: 0_i128,
        v469: 0.0_f64,
        v47: 0.0_f64,
        v470: 0_i64,
        v471: 0_i32,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0.0_f64,
        v477: 0.0_f64,
        v478: 0_u64,
        v479: 0_u64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v49: 0_i64,
        v493: 0_i8,
        v494: 0_i64,
        v495: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v50: 0_i64,
        v500: 0_i128,
        v501: 0.0_f64,
        v502: 0_i8,
        v503: 0_i8,
        v504: 0_i64,
        v505: 0_i128,
        v506: 0.0_f64,
        v507: 0.0_f64,
        v508: 0.0_f64,
        v509: 0.0_f64,
        v51: 0_i64,
        v510: 0.0_f64,
        v511: 0_i8,
        v512: 0_i64,
        v513: 0.0_f64,
        v514: 0.0_f64,
        v515: 0.0_f64,
        v516: 0.0_f64,
        v517: 0.0_f64,
        v518: 0.0_f64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0.0_f64,
        v521: 0_i64,
        v522: 0.0_f64,
        v523: 0.0_f64,
        v524: 0.0_f64,
        v525: 0.0_f64,
        v526: 0.0_f64,
        v527: 0.0_f64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_u32,
        v535: 0_i128,
        v536: 0.0_f64,
        v537: 0.0_f64,
        v538: 0.0_f64,
        v54: 0_u64,
        v55: 0_i64,
        v550: 0.0_f64,
        v551: 0_i128,
        v552: 0_i128,
        v553: 0.0_f64,
        v554: 0.0_f64,
        v555: 0.0_f64,
        v556: 0.0_f64,
        v557: 0_i64,
        v558: 0_u64,
        v559: 0.0_f64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_u64,
        v570: 0_i128,
        v571: 0.0_f64,
        v572: 0.0_f64,
        v573: 0_i64,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i32,
        v577: 0.0_f64,
        v578: 0_i64,
        v579: 0_u64,
        v58: 0_i64,
        v580: 0_i8,
        v581: 0_i8,
        v582: 0_i64,
        v583: 0_i128,
        v584: 0.0_f64,
        v585: 0.0_f64,
        v586: 0.0_f64,
        v587: 0.0_f64,
        v588: 0_i64,
        v589: 0.0_f64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_u8,
        v595: 0_u64,
        v596: 0_i64,
        v597: 0.0_f64,
        v598: 0.0_f64,
        v599: 0.0_f64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0.0_f64,
        v603: 0.0_f64,
        v604: 0.0_f64,
        v605: 0.0_f64,
        v606: 0.0_f64,
        v607: 0_i64,
        v608: 0.0_f64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i128,
        v612: 0_i128,
        v613: 0_i64,
        v614: 0.0_f64,
        v615: 0_u64,
        v618: 0_i128,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_u64,
        v622: 0_u64,
        v623: 0_u64,
        v624: 0_u64,
        v625: 0.0_f64,
        v626: 0_u64,
        v627: 0.0_f64,
        v628: 0.0_f64,
        v629: 0.0_f64,
        v63: 0_i64,
        v630: 0.0_f64,
        v631: 0.0_f64,
        v632: 0.0_f64,
        v635: 0_i64,
        v636: 0_i64,
        v638: 0_i64,
        v639: 0.0_f64,
        v64: 0_u64,
        v640: 0.0_f64,
        v642: 0_i128,
        v643: 0_i128,
        v645: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i32,
        v68: 0_i8,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0.0_f64,
        v73: 0_i64,
        v74: 0.0_f64,
        v75: false,
        v76: 0_i8,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i32,
        v88: 0_i8,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i32,
        v99: 0_i8,
        x: 0_i64,
        xa: 0_i64,
        xb: 0_i64,
        xc: 0_i64,
        xd: 0_i64,
        xe: 0_i8,
        xf: 0_i64,
        xg: 0.0_f64,
        ya: 0.0_f64,
        yb: 0.0_f64,
        yc: 0.0_f64,
        yd: 0.0_f64,
        ye: 0_i64,
        yf: 0.0_f64,
        yg: 0.0_f64,
        yh: 0.0_f64,
        yi: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1002680_part0(&mut l, _pc),
            1 => sub_1002680_part1(&mut l, _pc),
            2 => sub_1002680_part2(&mut l, _pc),
            3 => sub_1002680_part3(&mut l, _pc),
            4 => sub_1002680_part4(&mut l, _pc),
            5 => sub_1002680_part5(&mut l, _pc),
            6 => sub_1002680_part6(&mut l, _pc),
            7 => sub_1002680_part7(&mut l, _pc),
            8 => sub_1002680_part8(&mut l, _pc),
            9 => sub_1002680_part9(&mut l, _pc),
            10 => sub_1002680_part10(&mut l, _pc),
            11 => sub_1002680_part11(&mut l, _pc),
            12 => sub_1002680_part12(&mut l, _pc),
            13 => sub_1002680_part13(&mut l, _pc),
            14 => sub_1002680_part14(&mut l, _pc),
            15 => sub_1002680_part15(&mut l, _pc),
            16 => sub_1002680_part16(&mut l, _pc),
            17 => sub_1002680_part17(&mut l, _pc),
            18 => sub_1002680_part18(&mut l, _pc),
            19 => sub_1002680_part19(&mut l, _pc),
            20 => sub_1002680_part20(&mut l, _pc),
            21 => sub_1002680_part21(&mut l, _pc),
            22 => sub_1002680_part22(&mut l, _pc),
            23 => sub_1002680_part23(&mut l, _pc),
            24 => sub_1002680_part24(&mut l, _pc),
            25 => sub_1002680_part25(&mut l, _pc),
            26 => sub_1002680_part26(&mut l, _pc),
            27 => sub_1002680_part27(&mut l, _pc),
            28 => sub_1002680_part28(&mut l, _pc),
            29 => sub_1002680_part29(&mut l, _pc),
            30 => sub_1002680_part30(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=474 | chunks=12
#[allow(dead_code)]
struct Locals1000740 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i8,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: u64,
    v118: u64,
    v119: i64,
    v12: i64,
    v120: i32,
    v121: i8,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: f64,
    v130: bool,
    v131: i64,
    v132: f64,
    v133: i128,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: u64,
    v139: u64,
    v14: u64,
    v140: i64,
    v141: i32,
    v142: i8,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: f64,
    v147: i128,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: f64,
    v152: i64,
    v153: i8,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i128,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v177: i64,
    v178: f64,
    v179: i128,
    v18: i64,
    v180: f64,
    v181: i64,
    v182: i64,
    v183: i32,
    v184: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v193: i128,
    v194: i128,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: f64,
    v200: i64,
    v201: i8,
    v202: i64,
    v21: i64,
    v22: i64,
    v23: f64,
    v24: f64,
    v25: i128,
    v26: i64,
    v27: bool,
    v28: i8,
    v29: i128,
    v3: f64,
    v30: i128,
    v31: i64,
    v32: i64,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i8,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i16,
    v53: i128,
    v54: f64,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i64,
    v59: i64,
    v6: u64,
    v60: i128,
    v61: i128,
    v62: bool,
    v63: i128,
    v64: i128,
    v65: u64,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: f64,
    v74: f64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i32,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: u64,
    v86: u64,
    v87: u64,
    v88: f64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: u64,
    v96: u64,
    v97: i64,
    v98: i32,
    v99: i8,
}

// split-helper 1/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part0(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v176;
            return Some(if ((l.a1.wrapping_add(4581_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = (l.a2 as f64);
            l.v4 = l.a1;
            let _ = ((l.a3.wrapping_add(192_i64)), 1_i64);
            l.v182 = (l.a2.wrapping_add(64_i64));
            l.v5 = (l.v182.wrapping_add(336_i64));
            l.v6 = ((l.a1.wrapping_add(3944_i64)) as u64);
            return Some(if (((l.v6 as i64) < (l.a1.wrapping_add(720_i64))) && ((((l.a1.wrapping_add(712_i64)).wrapping_add((4_i64.wrapping_mul((l.v6 as i64))))) != 0_i64) && ((l.v6 as i64) < (l.a1.wrapping_add(696_i64))))) { 4 } else { 14 });
        }
        4 => {
            l.v7 = ((l.a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v6 as i64)))));
            return Some(if (l.v7 == (l.a1.wrapping_add(3952_i64))) { 5 } else { 13 });
        }
        5 => {
            l.v8 = (0_i64 as u64);
            return Some(if (l.v7 > 0_i64) { 6 } else { 7 });
        }
        6 => {
            l.v8 = (l.v7 as u64);
            return Some(7);
        }
        7 => {
            return Some(if (0_i64 != 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            return Some(if ((l.v8 as i64) < 0_i64) { 10 } else { 12 });
        }
        10 => {
            l.v9 = ((0_i64.wrapping_add((2696_i64.wrapping_mul((l.v8 as i64))))) as u64);
            return Some(28);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v10 = (l.v4.wrapping_add(494_i64));
            return Some(if ((l.v10 < 0_i64) || (l.v10 >= (l.v5.wrapping_add(32_i64)))) { 15 } else { 23 });
        }
        15 => {
            l.v9 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 16 } else { 22 });
        }
        16 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(17);
        }
        17 => {
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            l.v11 = (l.v4.wrapping_add(400_i64));
            return Some(if (l.v11 < 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(38);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(30);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(27);
        }
        23 => {
            l.v9 = (((l.v5.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v10)))) as u64);
            return Some(if (0_i64 != 0_i64) { 24 } else { 26 });
        }
        24 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(17);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v11 = (l.v4.wrapping_add(400_i64));
            return Some(if (l.v11 >= 0_i64) { 29 } else { 37 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v12 = (l.v182.wrapping_add(344_i64));
            return Some(if (l.v11 < (l.v12.wrapping_add(32_i64))) { 31 } else { 36 });
        }
        31 => {
            let _ = (0_i64, ((l.v12.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v11)))));
            return Some(if (0_i64 != 0_i64) { 32 } else { 34 });
        }
        32 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(40);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(49);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 39 } else { 48 });
        }
        39 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part1(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1008350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a40160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            l.v180 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v9 as i64).wrapping_add(2673_i64)) != 1_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(53);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v4.wrapping_add(498_i64)) == ((0.0_f64).to_bits() as i64)) { 45 } else { 46 });
        }
        45 => {
            let _ = ((l.v180 as i64), (l.v4.wrapping_add(4591_i64)));
            return Some(46);
        }
        46 => {
            return Some(53);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v180 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v9 as i64).wrapping_add(2673_i64)) == 1_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(44);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(37_i64)));
            l.v14 = ((l.v4.wrapping_add(493_i64)) as u64);
            let _ = sub_1008350(&[l.v4, l.v182]);
            return Some(if ((l.v14 as i64) < (l.v4.wrapping_add(102_i64))) { 54 } else { 58 });
        }
        54 => {
            l.v21 = (l.v4.wrapping_add(101_i64));
            return Some(if (((l.v9 as i64).wrapping_add(432_i64)) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = ((l.v21.wrapping_add((l.v14 as i64))), (((l.v179 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v20 as i64).wrapping_mul(((l.v9 as i64).wrapping_add(440_i64)))))));
            return Some(57);
        }
        56 => {
            let _ = ((l.v21.wrapping_add((l.v14 as i64))), 9221120237041090560_i64);
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = ((l.v4.wrapping_add(4590_i64)), 1_i64);
            let _ = ((l.v4.wrapping_add(4586_i64)), 1_i64);
            let _ = (l.v22, ((1.0_f64).to_bits() as i64));
            return Some(if (((((l.v180 as i64) as u8) as i64) == 0_i64) || ((l.v182.wrapping_add(290_i64)) != 1_i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(95);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v23 = (({ let _d = (l.v4.wrapping_add(507_i64)); if _d == 0 { 0_i64 } else { (l.v4.wrapping_add(506_i64)).wrapping_div(_d) } }) as f64);
            l.v24 = (((0.1_f64).to_bits() as i64) as f64);
            return Some(if ((l.v23 as i64) >= ((0.1_f64).to_bits() as i64)) { 62 } else { 65 });
        }
        62 => {
            l.v24 = (({ let _d = (l.v4.wrapping_add(507_i64)); if _d == 0 { 0_i64 } else { (l.v4.wrapping_add(506_i64)).wrapping_div(_d) } }) as f64);
            return Some(if ((l.v23 as i64) > ((1.0_f64).to_bits() as i64)) { 63 } else { 64 });
        }
        63 => {
            l.v24 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if true { 67 } else { 440 });
        }
        67 => {
            l.v178 = ((l.v24 as i64) as f64);
            let _ = sub_a40160(&[l.src, (l.v182.wrapping_add(360_i64)), 0_i64, 11_i64]);
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) == 255_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = (l.v22, (l.v178 as i64));
            return Some(94);
        }
        70 => {
            return Some(match ((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) {
                0_i64 => 72, /* unrecovered variant at 0x1000740 */
                1_i64 => 74, /* unrecovered variant at 0x1000740 */
                2_i64 => 76, /* unrecovered variant at 0x1000740 */
                3_i64 => 84, /* unrecovered variant at 0x1000740 */
                _ => 90, /* unrecovered default arm at 0x1000740 */
            });
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = sub_f40b00(&[l.src]);
            return Some(69);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v28 = (((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)) as i8);
            let _ = sub_f40b00(&[l.src]);
            l.v27 = ((if (((l.v28 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(85);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64) { 77 } else { 81 });
        }
        77 => {
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 78 } else { 79 });
        }
        78 => {
            l.v25 = (0_i64 as i128);
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add(4_i64)));
            return Some(80);
        }
        79 => {
            l.v25 = (((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)) as i128);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part2(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v179 = ((l.v25 as i64) as i128);
            return Some(82);
        }
        81 => {
            l.v29 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (_mm_unpackhi_pd(&[(l.v29 as i64), (l.v29 as i64)]) as i128);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (((l.v30 as i64).wrapping_add(0_i64)).wrapping_add(((l.v29 as i64).wrapping_add(0_i64)))));
            l.v179 = ((l.v30 as i64) as i128);
            return Some(82);
        }
        82 => {
            let _ = sub_f40b00(&[l.src]);
            l.v27 = ((if (((l.v179 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(85);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v26 = ((l.src.wrapping_add(0_i64)).wrapping_add(3_i64));
            let _ = sub_f40b00(&[l.src]);
            l.v27 = ((if (l.v26 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(85);
        }
        85 => {
            let _ = (l.v22, (l.v178 as i64));
            return Some(if (!((l.v27 as i64) != 0_i64)) { 86 } else { 88 });
        }
        86 => {
            return Some(91);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(93);
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = sub_f40b00(&[l.src]);
            return Some(91);
        }
        91 => {
            let _ = (l.v22, ((1.0_f64).to_bits() as i64));
            return Some(93);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v178 = (l.v22 as f64);
            let _ = ((l.v4.wrapping_add(506_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(4588_i64)), 0_i64);
            l.v27 = ((if ((l.v4.wrapping_add(4550_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v174 = l.v4;
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (l.v3 as i64));
            return Some(if (((l.v27 as i64) != 0_i64) && ((l.v4.wrapping_add(4556_i64)) != 0_i64)) { 96 } else { 99 });
        }
        96 => {
            l.v31 = l.v4;
            l.v32 = ((l.v3 as i64).wrapping_add(88_i64));
            l.v33 = ((l.v31.wrapping_add(1132_i64)) as i32);
            l.v34 = (l.v32.wrapping_add(2_i64));
            return Some(if (l.v34 == l.v32) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_1ca6a0(&[l.v32]);
            return Some(98);
        }
        98 => {
            l.v35 = (l.v32.wrapping_add(1_i64));
            l.v16 = (896_i64.wrapping_mul(l.v34));
            let _ = ((l.v35.wrapping_add(l.v16)), 21_i64);
            l.v15 = 4607182418800017408_i64;
            let _ = ((l.v35.wrapping_add((l.v16.wrapping_add(8_i64)))), 4607182418800017408_i64);
            let _ = ((l.v35.wrapping_add((l.v16.wrapping_add(16_i64)))), (l.v33 as i64));
            let _ = ((l.v35.wrapping_add((l.v16.wrapping_add(20_i64)))), 4_i64);
            let _ = ((l.v32.wrapping_add(2_i64)), (l.v34.wrapping_add(1_i64)));
            l.v4 = l.v174;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(99);
        }
        99 => {
            return Some(if ((l.v4.wrapping_add(4546_i64)) == 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(297);
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = sub_1008770(&[l.v4, (l.v3 as i64)]);
            return Some(if (((l.v9 as i64).wrapping_add(2240_i64)) == -1_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(196);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v36 = ((l.v9 as i64).wrapping_add(2256_i64));
            return Some(if (l.v36 == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(196);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v37 = ((l.v9 as i64).wrapping_add(2248_i64));
            l.v38 = (24_i64.wrapping_mul(l.v36));
            l.v39 = 0_i64;
            return Some(109);
        }
        109 => {
            return Some(if (((l.v37.wrapping_add((l.v39.wrapping_add(16_i64)))) != 4_i64) || ((l.v37.wrapping_add((l.v39.wrapping_add(8_i64)))) != 1835626081_i64)) { 110 } else { 114 });
        }
        110 => {
            l.v39 = (l.v39 as i64).wrapping_add(24_i64);
            return Some(if (l.v38 == l.v39) { 111 } else { 113 });
        }
        111 => {
            return Some(196);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(109);
        }
        114 => {
            l.v40 = (2_i64 as i8);
            return Some(if ((l.v4.wrapping_add(4591_i64)) != 0_i64) { 115 } else { 116 });
        }
        115 => {
            l.v40 = (((2_i64.wrapping_mul((((l.v180 as i64) as u8) as i64))).wrapping_add(1_i64)) as i8);
            return Some(116);
        }
        116 => {
            l.v9 = ((l.v4.wrapping_add(114_i64)) as u64);
            return Some(if ((l.v9 as i64) == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(185);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v41 = (l.v4.wrapping_add(113_i64));
            return Some(if ((l.v9 as i64) < 4_i64) { 120 } else { 129 });
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part3(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v42 = 0_i64;
            return Some(121);
        }
        121 => {
            l.v44 = (l.v41.wrapping_add(((768_i64.wrapping_mul(l.v42)).wrapping_add(760_i64))));
            l.v45 = 0_i64;
            return Some(122);
        }
        122 => {
            return Some(if (l.v44 != 7_i64) { 123 } else { 127 });
        }
        123 => {
            l.v45 = (l.v45 as i64).wrapping_sub(1_i64) as i64;
            l.v44 = (l.v44 as i64).wrapping_add(768_i64);
            return Some(if ((((l.v4.wrapping_add(114_i64)) & 3_i64).wrapping_neg()) == l.v45) { 124 } else { 126 });
        }
        124 => {
            return Some(185);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(122);
        }
        127 => {
            l.v42 = (l.v42.wrapping_sub(l.v45));
            return Some(141);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v43 = (l.v41.wrapping_add(3064_i64));
            l.v42 = 0_i64;
            return Some(130);
        }
        130 => {
            return Some(if ((l.v43.wrapping_sub(2304_i64)) == 7_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(141);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if ((l.v43.wrapping_sub(1536_i64)) == 7_i64) { 134 } else { 136 });
        }
        134 => {
            l.v42 = (l.v42.wrapping_add(1_i64));
            return Some(141);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if ((l.v43.wrapping_sub(768_i64)) == 7_i64) { 137 } else { 139 });
        }
        137 => {
            l.v42 = (l.v42.wrapping_add(2_i64));
            return Some(141);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if (l.v43 == 7_i64) { 140 } else { 180 });
        }
        140 => {
            l.v42 = (l.v42.wrapping_add(3_i64));
            return Some(141);
        }
        141 => {
            l.v58 = (l.v42.wrapping_add(1_i64));
            return Some(if ((l.v42.wrapping_add(1_i64)) >= (l.v9 as i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(151);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if (((l.v42.wrapping_sub((l.v9 as i64))) & 1_i64) != 0_i64) { 145 } else { 146 });
        }
        145 => {
            l.v59 = l.v42;
            return Some(149);
        }
        146 => {
            l.v59 = l.v42;
            return Some(if ((l.v41.wrapping_add(((768_i64.wrapping_mul(l.v58)).wrapping_add(760_i64)))) != 7_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = memcpy(&[(l.v41.wrapping_add((768_i64.wrapping_mul(l.v42)))), (l.v41.wrapping_add((768_i64.wrapping_mul(l.v58)))), 768_i64]);
            l.v59 = (l.v42.wrapping_add(1_i64));
            return Some(148);
        }
        148 => {
            l.v58 = (l.v42.wrapping_add(2_i64));
            return Some(149);
        }
        149 => {
            l.v27 = ((if (((l.v9 as i64).wrapping_sub(2_i64)) == l.v42) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v42 = l.v59;
            return Some(if ((l.v27 as i64) != 0_i64) { 150 } else { 164 });
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v4 = l.v174;
            let _ = ((l.v174.wrapping_add(114_i64)), l.v42);
            l.v46 = (l.v174.wrapping_add(326_i64));
            return Some(if ((l.v40 as i64) != 1_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(189);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v60 = ((l.v4.wrapping_add(337_i64)) as i128);
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), (((l.v60 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v60 as i64).wrapping_add(0_i64)), (_mm_cmpneq_sd(&[(l.v60 as i64), (l.v61 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.v4.wrapping_add(337_i64)), (((!((l.v60 as i64).wrapping_add(0_i64))) & -4616189618054758400_i64) | (((l.v61 as i64).wrapping_add(0_i64)) & ((l.v60 as i64).wrapping_add(0_i64)))));
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v4.wrapping_add(3040_i64)) == 2_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = ((l.v46.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v46, 0_i64);
            let _ = ((l.v46.wrapping_add(10_i64)), 0_i64);
            return Some(161);
        }
        157 => {
            l.v62 = ((if ((l.v4.wrapping_add(334_i64)) < ((2.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v46.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v46, 0_i64);
            let _ = ((l.v46.wrapping_add(10_i64)), 0_i64);
            return Some(if (!((l.v62 as i64) != 0_i64)) { 158 } else { 160 });
        }
        158 => {
            let _ = ((l.v4.wrapping_add(329_i64)), 4600877379321698714_i64);
            l.v64 = (0_i64 as i128);
            let _ = ((l.v4.wrapping_add(163_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(332_i64)), 4614256656552045848_i64);
            l.v63 = (0_i64 as i128);
            l.v65 = (4600877379321698714_i64 as u64);
            l.v66 = 4643738981400313856_i64;
            return Some(162);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part4(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ff56c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v63 = (0_i64 as i128);
            l.v64 = (0_i64 as i128);
            l.v65 = (-4622494657533077094_i64 as u64);
            l.v66 = 4641944578423783424_i64;
            return Some(162);
        }
        162 => {
            let _ = ((l.v4.wrapping_add(353_i64)), (l.v64 as i64));
            let _ = ((l.v4.wrapping_add(355_i64)), -4609434218613702656_i64);
            let _ = ((l.v4.wrapping_add(356_i64)), (l.v65 as i64));
            let _ = ((l.v4.wrapping_add(357_i64)), 4607182418800017408_i64);
            let _ = ((l.v4.wrapping_add(179_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(180_i64)), (l.v63 as i64));
            let _ = ((l.v4.wrapping_add(362_i64)), -4611686018427387904_i64);
            let _ = ((l.v4.wrapping_add(363_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(1456_i64)), 927_i64);
            let _ = ((l.v4.wrapping_add(365_i64)), l.v66);
            let _ = ((l.v4.wrapping_add(366_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(2936_i64)), 5_i64);
            l.v67 = ((l.v46.wrapping_add(1_i64)) as i128);
            l.v68 = (_mm_loadu_si128(&[(l.v46.wrapping_add(2_i64))]) as i128);
            l.v69 = ((l.v46.wrapping_add(3_i64)) as i128);
            let _ = ((l.v4.wrapping_add(184_i64)), l.v46);
            let _ = ((l.v4.wrapping_add(185_i64)), (l.v67 as i64));
            let _ = ((l.v4.wrapping_add(186_i64)), (l.v68 as i64));
            let _ = ((l.v4.wrapping_add(187_i64)), (l.v69 as i64));
            let _ = ((l.v4.wrapping_add(188_i64)), (l.v46.wrapping_add(4_i64)));
            let _ = ((l.v4.wrapping_add(378_i64)), (l.v46.wrapping_add(10_i64)));
            let _ = ((l.v4.wrapping_add(379_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(3040_i64)), 1_i64);
            let _ = ((l.v4.wrapping_add(173_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(172_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(171_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(170_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(169_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(348_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(1396_i64)), 991_i64);
            return Some(195);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v169 = (l.v41.wrapping_add((768_i64.wrapping_mul(l.v58))));
            l.v9 = ((l.v9 as i64).wrapping_sub(l.v58) as u64);
            l.v42 = l.v59;
            return Some(165);
        }
        165 => {
            return Some(if true { 166 } else { 179 });
        }
        166 => {
            return Some(if ((l.v169.wrapping_add(760_i64)) == 7_i64) { 167 } else { 171 });
        }
        167 => {
            return Some(if ((l.v169.wrapping_add(1528_i64)) != 7_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(173);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(175);
        }
        171 => {
            let _ = memcpy(&[(l.v41.wrapping_add((768_i64.wrapping_mul(l.v42)))), l.v169, 768_i64]);
            l.v42 = (l.v42.wrapping_add(1_i64));
            return Some(if ((l.v169.wrapping_add(1528_i64)) != 7_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = memcpy(&[(l.v41.wrapping_add((768_i64.wrapping_mul(l.v42)))), (l.v169.wrapping_add(768_i64)), 768_i64]);
            l.v42 = (l.v42.wrapping_add(1_i64));
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v169 = (l.v169 as i64).wrapping_add(1536_i64);
            l.v9 = ((l.v9 as i64).wrapping_sub(2_i64) as u64);
            return Some(if ((l.v9 as i64) == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(151);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(165);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v42 = (l.v42.wrapping_add(4_i64));
            l.v43 = (l.v43 as i64).wrapping_add(3072_i64);
            return Some(if (((l.v9 as i64) & 18014398509481980_i64) != l.v42) { 130 } else { 181 });
        }
        181 => {
            return Some(if (((l.v9 as i64) & 3_i64) != 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(121);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v46 = (l.v4.wrapping_add(326_i64));
            return Some(if ((l.v40 as i64) == 1_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(155);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v40 as i64) == 2_i64) { 190 } else { 192 });
        }
        190 => {
            l.v47 = ((l.v4.wrapping_add(337_i64)) as i128);
            l.v48 = (_mm_xor_pd(&[0_i64, (l.v47 as i64)]) as i128);
            l.v49 = (_mm_cmpneq_sd(&[(l.v47 as i64), (l.v48 as i64)]) as i128);
            l.v50 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v49 as i64), -4616189618054758400_i64]), _mm_and_pd(&[(l.v48 as i64), (l.v49 as i64)])]) as i128);
            let _ = ((l.v4.wrapping_add(337_i64)), ((l.v50 as i64).wrapping_add(0_i64)));
            let _ = ((l.v46.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v46, 0_i64);
            let _ = ((l.v46.wrapping_add(10_i64)), 0_i64);
            let _ = (((l.v51 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            l.v52 = (((16_i64.wrapping_mul(((((_mm_cmpneq_sd(&[(l.v50 as i64), (l.v51 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64))).wrapping_add(16_i64)) as i16);
            let _ = ((l.v4.wrapping_add(355_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(353_i64)), 0_i64);
            l.v53 = (_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[((((((((_mm_cmpeq_sd(&[(l.v50 as i64), (l.v51 as i64)]).wrapping_add(0_i64)) as u32) as i64) as u32) as i64) as u32) as i64) & 1_i64)]), 0_i64]), 31_i64]), 31_i64]) as i128);
            let _ = (((l.v51 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v51 as i64).wrapping_add(1_i64)), ((-2.7_f64).to_bits() as i64));
            let _ = ((l.v4.wrapping_add(357_i64)), _mm_or_si128(&[_mm_andnot_si128(&[(l.v53 as i64), (l.v51 as i64)]), _mm_and_si128(&[_mm_loadl_epi64(&[0_i64]), (l.v53 as i64)])]));
            let _ = ((l.v4.wrapping_add(359_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(361_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(363_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(1456_i64)), (l.v52 as i64));
            let _ = ((l.v4.wrapping_add(365_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(2936_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(184_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(185_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(186_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(187_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(188_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(189_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(3040_i64)), 1_i64);
            let _ = ((l.v4.wrapping_add(173_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(172_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(171_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(170_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(169_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(348_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(1396_i64)), 48_i64);
            let _ = ((l.v4.wrapping_add(175_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(2816_i64)), 0_i64);
            return Some(196);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = ((l.v4.wrapping_add(329_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(327_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(331_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(164_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(333_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(335_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(326_i64)), -4619792497756654797_i64);
            l.v54 = (((300.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v178 as i64) != ((0.0_f64).to_bits() as i64)) { 193 } else { 194 });
        }
        193 => {
            l.v54 = (((((200.0_f64).to_bits() as i64).wrapping_sub(((l.v178 as i64).wrapping_mul(((200.0_f64).to_bits() as i64))))).wrapping_add(((300.0_f64).to_bits() as i64))) as f64);
            return Some(194);
        }
        194 => {
            let _ = ((l.v4.wrapping_add(353_i64)), -4609434218613702656_i64);
            let _ = ((l.v4.wrapping_add(354_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(355_i64)), -4602115869219225600_i64);
            let _ = ((l.v4.wrapping_add(356_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(357_i64)), 4602678819172646912_i64);
            let _ = ((l.v4.wrapping_add(179_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(360_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(361_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(363_i64)), -4631501856787818086_i64);
            let _ = ((l.v4.wrapping_add(1456_i64)), 1813_i64);
            let _ = ((l.v4.wrapping_add(365_i64)), (l.v54 as i64));
            let _ = ((l.v4.wrapping_add(366_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(2936_i64)), 5_i64);
            let _ = ((l.v4.wrapping_add(378_i64)), (l.v46.wrapping_add(10_i64)));
            let _ = ((l.v4.wrapping_add(188_i64)), (l.v46.wrapping_add(4_i64)));
            l.v55 = (l.v46 as i128);
            l.v56 = ((l.v46.wrapping_add(1_i64)) as i128);
            l.v57 = (_mm_loadu_si128(&[(l.v46.wrapping_add(2_i64))]) as i128);
            let _ = ((l.v4.wrapping_add(187_i64)), (l.v46.wrapping_add(3_i64)));
            let _ = ((l.v4.wrapping_add(186_i64)), (l.v57 as i64));
            let _ = ((l.v4.wrapping_add(185_i64)), (l.v56 as i64));
            let _ = ((l.v4.wrapping_add(184_i64)), (l.v55 as i64));
            let _ = ((l.v4.wrapping_add(379_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(3040_i64)), 1_i64);
            let _ = ((l.v4.wrapping_add(169_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(170_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(171_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(172_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(173_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(348_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(1396_i64)), 1949_i64);
            return Some(195);
        }
        195 => {
            let _ = ((l.v4.wrapping_add(175_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(2816_i64)), 5_i64);
            return Some(196);
        }
        196 => {
            let _ = sub_ff56c0(&[l.v4, (l.v3 as i64)]);
            l.v75 = (l.v4.wrapping_add(404_i64));
            return Some(if (l.v75 != 0_i64) { 197 } else { 206 });
        }
        197 => {
            l.v76 = (l.v75.wrapping_add(16_i64));
            return Some(if ((l.v4.wrapping_add(4568_i64)) != 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(217);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part5(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1008db0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(if (sub_1008db0(&[(l.v4.wrapping_add(401_i64)), (l.v76.wrapping_add(28_i64)), (l.v76.wrapping_add(29_i64))]) != 0_i64) { 202 } else { 205 });
        }
        202 => {
            l.v77 = l.v76;
            l.v9 = (((l.v3 as i64).wrapping_add(88_i64)) as u64);
            l.v78 = ((l.v4.wrapping_add(1132_i64)) as i32);
            l.v79 = (l.v4.wrapping_add(493_i64));
            l.v80 = ((l.v9 as i64).wrapping_add(16_i64));
            return Some(if (l.v80 == (l.v9 as i64)) { 203 } else { 204 });
        }
        203 => {
            let _ = sub_1ca6a0(&[(l.v9 as i64)]);
            return Some(204);
        }
        204 => {
            l.v81 = ((l.v9 as i64).wrapping_add(8_i64));
            l.v82 = (896_i64.wrapping_mul(l.v80));
            let _ = ((l.v81.wrapping_add(l.v82)), 28_i64);
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(8_i64)))), l.v79);
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(16_i64)))), (l.v78 as i64));
            let _ = (((l.v9 as i64).wrapping_add(16_i64)), (l.v80.wrapping_add(1_i64)));
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            l.v76 = l.v77;
            return Some(205);
        }
        205 => {
            return Some(216);
        }
        206 => {
            l.v76 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 207 } else { 212 });
        }
        207 => {
            return Some(if ((l.v4.wrapping_add(4568_i64)) != 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(217);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(201);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            return Some(if ((l.v4.wrapping_add(4568_i64)) == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(201);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 218 } else { 219 });
        }
        218 => {
            l.v83 = __readfsqword(&[4294965408_i64]);
            l.v84 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(220);
        }
        219 => {
            l.v83 = sub_a6f8f0(&[(l.v73 as i64), (l.v74 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(220);
        }
        220 => {
            l.v85 = ((l.v83 ^ (l.v83.wrapping_shl((23_i64 as u32)))) as u64);
            l.v86 = (((l.v85 as i64) ^ ((l.v84 as i64) ^ ((l.v84 as i64).wrapping_shr((26_i64 as u32))))) as u64);
            l.v87 = (((l.v86 as i64) ^ ((l.v85 as i64).wrapping_shr((17_i64 as u32)))) as u64);
            let _ = __writefsqword(&[4294965408_i64, (l.v84 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v87 as i64)]);
            l.v88 = (sub_1fa22b0(&[l.v70, (l.v86 as i64), (l.v84 as i64), (l.v87 as i64), l.v71, l.v72, (((((l.v84 as i64).wrapping_add(l.v83)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))).wrapping_add(((((l.v84 as i64).wrapping_add(l.v83)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) as f64);
            l.v89 = 9223372036854775807_i64;
            return Some(if ((l.v88 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 221 } else { 222 });
        }
        221 => {
            l.v89 = (l.v88 as i64);
            return Some(222);
        }
        222 => {
            l.v191 = l.v89;
            return Some(if ((l.v4.wrapping_add(4591_i64)) == 0_i64) { 223 } else { 227 });
        }
        223 => {
            l.v100 = ((l.v3 as i64).wrapping_add(88_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v191);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, 0_i64]);
            l.v101 = (l.v100.wrapping_add(2_i64));
            return Some(if (l.v101 == l.v100) { 224 } else { 225 });
        }
        224 => {
            let _ = sub_1ca6a0(&[l.v100]);
            return Some(225);
        }
        225 => {
            l.v102 = (l.v100.wrapping_add(1_i64));
            l.v16 = (896_i64.wrapping_mul(l.v101));
            let _ = ((l.v102.wrapping_add(l.v16)), 5_i64);
            let _ = ((l.v102.wrapping_add((l.v16.wrapping_add(8_i64)))), (l.src.wrapping_add(0_i64)));
            l.v15 = ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = ((l.v102.wrapping_add((l.v16.wrapping_add(24_i64)))), ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v102.wrapping_add((l.v16.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v102.wrapping_add((l.v16.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v100.wrapping_add(2_i64)), (l.v101.wrapping_add(1_i64)));
            l.v4 = l.v174;
            return Some(297);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v188 = l.v76;
            l.v90 = (l.v76.wrapping_add(28_i64));
            return Some(if (l.v90 == 0_i64) { 228 } else { 234 });
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v105 = malloc(&[1_i64]);
            return Some(if (l.v105 != 0_i64) { 230 } else { 232 });
        }
        230 => {
            let _ = (l.v105, 48_i64);
            let _ = ((l.v187.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v187.wrapping_add(1_i64)), l.v105);
            let _ = ((l.v187.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(285);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(439);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v177 = (l.v188.wrapping_add(29_i64));
            l.v9 = (0_i64 as u64);
            l.v4 = 0_i64;
            return Some(235);
        }
        235 => {
            l.v91 = (l.v90.wrapping_add(360_i64));
            l.v170 = l.v90;
            l.v181 = (l.v90.wrapping_add(313_i64));
            l.v92 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v181))));
            l.v93 = -1_i64;
            return Some(236);
        }
        236 => {
            return Some(if (l.v92 == 0_i64) { 237 } else { 243 });
        }
        237 => {
            l.v93 = l.v181;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(238);
        }
        238 => {
            return Some(if (l.v177 == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(229);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part6(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v177 = (l.v177.wrapping_sub(1_i64));
            l.v90 = (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v93)).wrapping_add(632_i64))));
            return Some(235);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v94 = (l.v91.wrapping_add(24_i64));
            l.v95 = ((l.v91.wrapping_add(2_i64)) as u64);
            l.v96 = (((l.v95 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v95 as i64) >= 6_i64) { 244 } else { 245 });
        }
        244 => {
            l.v95 = (6_i64 as u64);
            return Some(245);
        }
        245 => {
            l.v97 = ((l.v96 as i64).wrapping_neg());
            l.v98 = (memcmp(&[0_i64, (l.v91.wrapping_add(1_i64)), (l.v95 as i64)]) as i32);
            return Some(if ((l.v98 as i64) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            l.v97 = (l.v98 as i64);
            return Some(247);
        }
        247 => {
            l.v99 = (((if (l.v97 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v97 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v93 = (l.v93 as i64).wrapping_add(1_i64) as i64;
            l.v92 = (l.v92 as i64).wrapping_sub(24_i64);
            l.v91 = l.v94;
            return Some(if ((l.v99 as i64) == 1_i64) { 236 } else { 248 });
        }
        248 => {
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v99 as i64) != 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(238);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v103 = (32_i64.wrapping_mul(l.v93));
            l.v104 = (l.v170.wrapping_add(l.v103));
            return Some(match (l.v170.wrapping_add(l.v103)) {
                0_i64 => 253, /* unrecovered variant at 0x1000740 */
                1_i64 => 255, /* unrecovered variant at 0x1000740 */
                2_i64 => 260, /* unrecovered variant at 0x1000740 */
                3_i64 => 271, /* unrecovered variant at 0x1000740 */
                _ => 276, /* unrecovered default arm at 0x1000740 */
            });
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(229);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(if ((l.v104.wrapping_add(1_i64)) == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(229);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(278);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v131 = (l.v104.wrapping_add(1_i64));
            return Some(if (l.v131 == 2_i64) { 261 } else { 262 });
        }
        261 => {
            l.v132 = ((l.v104.wrapping_add(2_i64)) as f64);
            return Some(266);
        }
        262 => {
            return Some(if (l.v131 == 1_i64) { 263 } else { 264 });
        }
        263 => {
            l.v132 = ((l.v104.wrapping_add(2_i64)) as f64);
            return Some(265);
        }
        264 => {
            l.v167 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v104.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v132 = (((_mm_unpackhi_pd(&[(l.v167 as i64), (l.v167 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v167 as i64).wrapping_add(0_i64)))) as f64);
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(if ((l.v132 as i64) == ((0.0_f64).to_bits() as i64)) { 267 } else { 269 });
        }
        267 => {
            return Some(229);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(278);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if ((l.v104.wrapping_add(3_i64)) == 0_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(229);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(278);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(278);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = sub_a06f70(&[l.v187, (l.v188.wrapping_add(24_i64))]);
            return Some(if ((l.v187.wrapping_add(2_i64)) == 0_i64) { 279 } else { 283 });
        }
        279 => {
            return Some(if ((l.v187.wrapping_add(1_i64)) != 1819047278_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part7(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(285);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(288);
        }
        283 => {
            return Some(if ((l.v187.wrapping_add(2_i64)) != 0_i64) { 284 } else { 287 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v186 = (l.v187.wrapping_add(2_i64));
            l.v184 = (l.v187.wrapping_add(0_i64));
            l.ptr = (l.v187.wrapping_add(1_i64));
            l.v106 = (1_i64 as i8);
            return Some(290);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v168 = malloc(&[1_i64]);
            return Some(if (l.v168 != 0_i64) { 289 } else { 438 });
        }
        289 => {
            let _ = (l.v168, 48_i64);
            l.v184 = (0_i64.wrapping_add(1_i64));
            l.ptr = l.v168;
            l.v186 = (0_i64.wrapping_add(1_i64));
            l.v106 = (0_i64 as i8);
            return Some(290);
        }
        290 => {
            l.v107 = ((l.v3 as i64).wrapping_add(88_i64));
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v184);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)), l.v191);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.src]);
            l.v108 = (l.v107.wrapping_add(2_i64));
            return Some(if (l.v108 == l.v107) { 291 } else { 292 });
        }
        291 => {
            let _ = sub_1ca6a0(&[l.v107]);
            return Some(292);
        }
        292 => {
            l.v109 = (l.v107.wrapping_add(1_i64));
            l.v16 = (896_i64.wrapping_mul(l.v108));
            let _ = ((l.v109.wrapping_add(l.v16)), 5_i64);
            let _ = ((l.v109.wrapping_add((l.v16.wrapping_add(8_i64)))), 0_i64);
            l.v15 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v109.wrapping_add((l.v16.wrapping_add(24_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v109.wrapping_add((l.v16.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v16.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v107.wrapping_add(2_i64)), (l.v108.wrapping_add(1_i64)));
            return Some(if (l.v184 != 0_i64) { 293 } else { 294 });
        }
        293 => {
            let _ = free(&[l.ptr]);
            return Some(294);
        }
        294 => {
            l.v4 = l.v174;
            return Some(if (((if ((l.v187.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) | (l.v106 as i64)) == 0_i64) { 295 } else { 296 });
        }
        295 => {
            let _ = free(&[(l.v187.wrapping_add(1_i64))]);
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if ((((l.v180 as i64) as u8) as i64) == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return None;
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v193 = ((l.v4.wrapping_add(443_i64)) as i128);
            l.v180 = (((l.v4.wrapping_add(435_i64)).wrapping_add((l.v4.wrapping_add(447_i64)))) as f64);
            let _ = ((l.v4.wrapping_add(4591_i64)), (l.v4.wrapping_add(4583_i64)));
            let _ = ((l.v4.wrapping_add(509_i64)), sub_b68290(&[l.v17, l.v18, l.v15, l.v16, l.v19]));
            let _ = ((l.v4.wrapping_add(510_i64)), ((l.v4.wrapping_add(510_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v110 = (l.v4.wrapping_add(404_i64));
            return Some(if (l.v110 != 0_i64) { 301 } else { 302 });
        }
        301 => {
            l.v111 = (l.v110.wrapping_add(16_i64));
            return Some(305);
        }
        302 => {
            l.v111 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 303 } else { 304 });
        }
        303 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            let _ = sub_a06f70(&[(l.v194 as i64), (l.v111.wrapping_add(24_i64))]);
            l.v112 = (l.v111.wrapping_add(28_i64));
            l.v188 = l.v111;
            return Some(if (l.v112 == 0_i64) { 306 } else { 316 });
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v124 = (l.v4.wrapping_add(415_i64));
            return Some(if (l.v124 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(367);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v125 = (l.v124.wrapping_add(16_i64));
            l.v126 = (l.v125.wrapping_add(28_i64));
            return Some(if (l.v126 == 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(426);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(372);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v177 = (l.v111.wrapping_add(29_i64));
            l.v9 = (0_i64 as u64);
            return Some(317);
        }
        317 => {
            return Some(if (2_i64 != 0_i64) { 318 } else { 363 });
        }
        318 => {
            l.v113 = (l.v112.wrapping_add(360_i64));
            l.v171 = l.v112;
            l.v181 = (l.v112.wrapping_add(313_i64));
            l.v114 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v181))));
            l.v115 = -1_i64;
            return Some(319);
        }
        319 => {
            return Some(if (l.v114 == 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part8(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v115 = l.v181;
            return Some(358);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v116 = (l.v113.wrapping_add(24_i64));
            l.v117 = ((l.v113.wrapping_add(2_i64)) as u64);
            l.v118 = (((l.v117 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v117 as i64) >= 7_i64) { 323 } else { 324 });
        }
        323 => {
            l.v117 = (7_i64 as u64);
            return Some(324);
        }
        324 => {
            l.v119 = ((l.v118 as i64).wrapping_neg());
            l.v120 = (memcmp(&[0_i64, (l.v113.wrapping_add(1_i64)), (l.v117 as i64)]) as i32);
            return Some(if ((l.v120 as i64) != 0_i64) { 325 } else { 326 });
        }
        325 => {
            l.v119 = (l.v120 as i64);
            return Some(326);
        }
        326 => {
            l.v121 = (((if (l.v119 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v119 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v115 = (l.v115 as i64).wrapping_add(1_i64) as i64;
            l.v114 = (l.v114 as i64).wrapping_sub(24_i64);
            l.v113 = l.v116;
            return Some(if ((l.v121 as i64) == 1_i64) { 319 } else { 327 });
        }
        327 => {
            return Some(if ((l.v121 as i64) == 0_i64) { 328 } else { 357 });
        }
        328 => {
            l.v122 = (32_i64.wrapping_mul(l.v115));
            l.v123 = (l.v171.wrapping_add(l.v122));
            l.v4 = l.v174;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(match (l.v171.wrapping_add(l.v122)) {
                0_i64 => 330, /* unrecovered variant at 0x1000740 */
                1_i64 => 332, /* unrecovered variant at 0x1000740 */
                2_i64 => 337, /* unrecovered variant at 0x1000740 */
                3_i64 => 345, /* unrecovered variant at 0x1000740 */
                _ => 347, /* unrecovered default arm at 0x1000740 */
            });
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(307);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | (((l.v123.wrapping_add(1_i64)) as u32) as i64)));
            l.v124 = (l.v174.wrapping_add(415_i64));
            return Some(if (l.v124 == 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(367);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(311);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v128 = (l.v123.wrapping_add(1_i64));
            return Some(if (l.v128 != 0_i64) { 338 } else { 342 });
        }
        338 => {
            return Some(if (l.v128 == 1_i64) { 339 } else { 340 });
        }
        339 => {
            l.v129 = ((l.v123.wrapping_add(2_i64)) as f64);
            return Some(341);
        }
        340 => {
            l.v129 = ((l.v123.wrapping_add(2_i64)) as f64);
            return Some(341);
        }
        341 => {
            return Some(343);
        }
        342 => {
            l.v133 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v123.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v129 = (((_mm_unpackhi_pd(&[(l.v133 as i64), (l.v133 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v133 as i64).wrapping_add(0_i64)))) as f64);
            return Some(343);
        }
        343 => {
            l.v130 = ((if ((l.v129 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(352);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v130 = ((if ((l.v123.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(352);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v114 = (((((l.v114 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v4 = l.v174;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            l.v124 = (l.v174.wrapping_add(415_i64));
            return Some(if (l.v124 == 0_i64) { 348 } else { 350 });
        }
        348 => {
            return Some(367);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(311);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v114 = (((((l.v114 as i64) >> 8) << 8) | (((if (l.v130 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v124 = (l.v174.wrapping_add(415_i64));
            return Some(if (l.v124 != 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(311);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(367);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v177 != 0_i64) { 359 } else { 361 });
        }
        359 => {
            l.v177 = (l.v177.wrapping_sub(1_i64));
            l.v112 = (l.v171.wrapping_add(((8_i64.wrapping_mul(l.v115)).wrapping_add(632_i64))));
            return Some(317);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part9(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(363);
        }
        362 => {
            return Some(317);
        }
        363 => {
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v4 = l.v174;
            l.v124 = (l.v174.wrapping_add(415_i64));
            return Some(if (l.v124 != 0_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(311);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v125 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 368 } else { 422 });
        }
        368 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.src, 0_i64, 0_i64]);
            l.v126 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(426);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v183 = (l.v114 as i32);
            l.v177 = (l.v125.wrapping_add(29_i64));
            l.v9 = (0_i64 as u64);
            return Some(373);
        }
        373 => {
            return Some(if (2_i64 != 0_i64) { 374 } else { 420 });
        }
        374 => {
            l.v134 = (l.v126.wrapping_add(360_i64));
            l.v172 = l.v126;
            l.v181 = (l.v126.wrapping_add(313_i64));
            l.v135 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v181))));
            l.v136 = -1_i64;
            return Some(375);
        }
        375 => {
            return Some(if (l.v135 == 0_i64) { 376 } else { 378 });
        }
        376 => {
            l.v136 = l.v181;
            return Some(415);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v137 = (l.v134.wrapping_add(24_i64));
            l.v138 = ((l.v134.wrapping_add(2_i64)) as u64);
            l.v139 = (((l.v138 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v138 as i64) >= 6_i64) { 379 } else { 380 });
        }
        379 => {
            l.v138 = (6_i64 as u64);
            return Some(380);
        }
        380 => {
            l.v140 = ((l.v139 as i64).wrapping_neg());
            l.v141 = (memcmp(&[0_i64, (l.v134.wrapping_add(1_i64)), (l.v138 as i64)]) as i32);
            return Some(if ((l.v141 as i64) != 0_i64) { 381 } else { 382 });
        }
        381 => {
            l.v140 = (l.v141 as i64);
            return Some(382);
        }
        382 => {
            l.v142 = (((if (l.v140 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v140 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v136 = (l.v136 as i64).wrapping_add(1_i64) as i64;
            l.v135 = (l.v135 as i64).wrapping_sub(24_i64);
            l.v134 = l.v137;
            return Some(if ((l.v142 as i64) == 1_i64) { 375 } else { 383 });
        }
        383 => {
            return Some(if ((l.v142 as i64) == 0_i64) { 384 } else { 414 });
        }
        384 => {
            l.v143 = (32_i64.wrapping_mul(l.v136));
            l.v4 = l.v174;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            l.v114 = (((((l.v114 as i64) >> 8) << 8) | (((l.v183 as i64) as u8) as i64)));
            l.v144 = (l.v172.wrapping_add(l.v143));
            l.v127 = -1_i64;
            return Some(match (l.v172.wrapping_add(l.v143)) {
                0_i64 => 386, /* unrecovered variant at 0x1000740 */
                1_i64 => 388, /* unrecovered variant at 0x1000740 */
                2_i64 => 393, /* unrecovered variant at 0x1000740 */
                3_i64 => 404, /* unrecovered variant at 0x1000740 */
                _ => 409, /* unrecovered default arm at 0x1000740 */
            });
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(427);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(if ((l.v144.wrapping_add(1_i64)) != 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(410);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(412);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v145 = (l.v144.wrapping_add(1_i64));
            return Some(if (l.v145 == 2_i64) { 394 } else { 395 });
        }
        394 => {
            l.v146 = ((l.v144.wrapping_add(2_i64)) as f64);
            return Some(399);
        }
        395 => {
            return Some(if (l.v145 == 1_i64) { 396 } else { 397 });
        }
        396 => {
            l.v146 = ((l.v144.wrapping_add(2_i64)) as f64);
            return Some(398);
        }
        397 => {
            l.v147 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v144.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v146 = (((_mm_unpackhi_pd(&[(l.v147 as i64), (l.v147 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v147 as i64).wrapping_add(0_i64)))) as f64);
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(if ((l.v146 as i64) != ((0.0_f64).to_bits() as i64)) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part10(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(410);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(412);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if ((l.v144.wrapping_add(3_i64)) != 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(410);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(412);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            let _ = sub_b765a0(&[l.src]);
            l.v190 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v127 = ((l.src.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v189 = ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(412);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(427);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(if (l.v177 != 0_i64) { 416 } else { 418 });
        }
        416 => {
            l.v177 = (l.v177.wrapping_sub(1_i64));
            l.v126 = (l.v172.wrapping_add(((8_i64.wrapping_mul(l.v136)).wrapping_add(632_i64))));
            return Some(373);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(420);
        }
        419 => {
            return Some(373);
        }
        420 => {
            l.v127 = -1_i64;
            l.v4 = l.v174;
            l.v3 = (((l.v179 as i64).wrapping_add(0_i64)) as f64);
            l.v114 = (((((l.v114 as i64) >> 8) << 8) | (((l.v183 as i64) as u8) as i64)));
            return Some(427);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v126 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(372);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v127 = -1_i64;
            return Some(427);
        }
        427 => {
            let _ = ((l.v187.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v187.wrapping_add(2_i64)), 0_i64);
            l.v148 = malloc(&[1_i64]);
            l.v149 = l.v188;
            return Some(if (l.v148 != 0_i64) { 428 } else { 437 });
        }
        428 => {
            let _ = (l.v148, 100_i64);
            l.v184 = (0_i64.wrapping_add(1_i64));
            l.ptr = l.v148;
            l.v186 = (0_i64.wrapping_add(1_i64));
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v178 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 429 } else { 430 });
        }
        429 => {
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[((l.src.wrapping_add(0_i64)).wrapping_add(2_i64))]));
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), (((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), (((l.src.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(15_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add(15_i64)));
            return Some(431);
        }
        430 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v178 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = sub_1776f90(&[l.src]);
            return Some(431);
        }
        431 => {
            let _ = sub_c00d10(&[l.src, l.v187, l.v184, 0_i64]);
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 432 } else { 433 });
        }
        432 => {
            let _ = sub_f40b00(&[l.src]);
            return Some(433);
        }
        433 => {
            l.v150 = malloc(&[1_i64]);
            return Some(if (l.v150 != 0_i64) { 434 } else { 436 });
        }
        434 => {
            return Some(440);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            l.v24 = (0_i64 as f64);
            return Some(66);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x1000740 | source=crates/kr-sim/src/game/actions.rs:? | blocks=440..474
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1000740_part11(l: &mut Locals1000740, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100d2a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_100fa20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f653b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v151 = (fmax(&[(l.v178 as i64), ((0.3_f64).to_bits() as i64)]) as f64);
            let _ = (l.v150, 118_i64);
            l.v184 = (0_i64.wrapping_add(1_i64));
            l.ptr = l.v150;
            l.v186 = (0_i64.wrapping_add(1_i64));
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (l.v151 as i64));
            return Some(if ((l.v151 as i64) == 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = (0_i64, (l.src.wrapping_add(0_i64)));
            return Some(443);
        }
        442 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v151 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = sub_1776f90(&[l.src]);
            return Some(443);
        }
        443 => {
            let _ = sub_c00d10(&[l.src, l.v187, l.v184, 0_i64]);
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = sub_f40b00(&[l.src]);
            return Some(445);
        }
        445 => {
            l.v152 = l.v114;
            let _ = qmemcpy(&[((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v187, 24_i64]);
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_100d2a0(&[l.v196, l.src]);
            let _ = sub_f40b00(&[l.src]);
            let _ = sub_100fa20(&[l.src, l.v149]);
            l.v153 = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 446 } else { 451 });
        }
        446 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = (0_i64, ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)));
            return Some(if ((l.v201 as i64) != -1_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(462);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(464);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v157 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 452 } else { 456 });
        }
        452 => {
            l.v166 = ((((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v166.wrapping_sub(2_i64)) >= 2_i64) && (l.v166 != 0_i64)) { 453 } else { 455 });
        }
        453 => {
            l.v158 = l.v127;
            l.v159 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = ((((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(454);
        }
        454 => {
            l.v157 = l.v159;
            l.v127 = l.v158;
            return Some(455);
        }
        455 => {
            return Some(460);
        }
        456 => {
            return Some(if ((((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)) == 0_i64) && ((((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 457 } else { 459 });
        }
        457 => {
            l.v158 = l.v127;
            l.v159 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = free(&[(((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(454);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(460);
        }
        460 => {
            let _ = free(&[l.v157]);
            return Some(if ((l.v201 as i64) != -1_i64) { 461 } else { 463 });
        }
        461 => {
            return Some(462);
        }
        462 => {
            let _ = sub_f40b00(&[(l.v201 as i64)]);
            return Some(463);
        }
        463 => {
            return Some(464);
        }
        464 => {
            l.v201 = ((l.v153 as i64) as i8);
            let _ = ((l.v202.wrapping_add(0_i64)), 0_i64);
            l.v154 = ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64));
            let _ = ((l.v202.wrapping_add(15_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            l.v175 = l.v152;
            l.v197 = l.v152;
            l.v198 = 0_i64;
            l.v155 = l.v127;
            return Some(if (l.v127 == -1_i64) { 465 } else { 466 });
        }
        465 => {
            l.v156 = 0_i64;
            return Some(467);
        }
        466 => {
            let _ = sub_35b2c0(&[l.src, l.v190, l.v189]);
            l.v154 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v156 = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)) ^ 1_i64);
            return Some(467);
        }
        467 => {
            l.v180 = (((l.v180 as i64).wrapping_add(((-1.5_f64).to_bits() as i64))) as f64);
            l.v199 = l.v156;
            l.v200 = l.v154;
            l.v160 = ((l.v3 as i64).wrapping_add(88_i64));
            l.v177 = (l.v4.wrapping_add(434_i64));
            l.v173 = (l.v4.wrapping_add(436_i64));
            l.v181 = (l.v4.wrapping_add(510_i64));
            let _ = sub_f653b0(&[l.src, ((l.v182.wrapping_add(376_i64)).wrapping_add(16_i64))]);
            l.v161 = (l.v160.wrapping_add(2_i64));
            l.v162 = l.v4;
            return Some(if (l.v161 == l.v160) { 468 } else { 469 });
        }
        468 => {
            let _ = sub_1ca6a0(&[l.v160]);
            return Some(469);
        }
        469 => {
            l.v163 = (l.v160.wrapping_add(1_i64));
            l.v164 = (896_i64.wrapping_mul(l.v161));
            let _ = ((l.v163.wrapping_add(l.v164)), 1_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(32_i64)))), 1_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(40_i64)))), l.v181);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(48_i64)))), 1_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(56_i64)))), (l.v178 as i64));
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(64_i64)))), 1_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(72_i64)))), ((l.v179 as i64).wrapping_add(0_i64)));
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(80_i64)))), l.v175);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(88_i64)))), 0_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(96_i64)))), (l.v194 as i64));
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(112_i64)))), l.v195);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(120_i64)))), l.v155);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(128_i64)))), l.v190);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(136_i64)))), l.v189);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(144_i64)))), -2_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(184_i64)))), 1_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(192_i64)))), -4616189618054758400_i64);
            let _ = memcpy(&[(l.v163.wrapping_add(((896_i64.wrapping_mul(l.v161)).wrapping_add(200_i64)))), l.src, 336_i64]);
            let _ = memcpy(&[(l.v163.wrapping_add(((896_i64.wrapping_mul(l.v161)).wrapping_add(536_i64)))), l.v196, 296_i64]);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(832_i64)))), 0_i64);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(840_i64)))), l.v177);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(848_i64)))), (l.v180 as i64));
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(856_i64)))), l.v173);
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(864_i64)))), (l.v193 as i64));
            let _ = ((l.v163.wrapping_add((l.v164.wrapping_add(880_i64)))), 0_i64);
            let _ = ((l.v160.wrapping_add(2_i64)), (l.v161.wrapping_add(1_i64)));
            return Some(if ((l.v162.wrapping_add(4546_i64)) != 0_i64) { 470 } else { 473 });
        }
        470 => {
            let _ = ((l.v162.wrapping_add(4592_i64)), (l.v162.wrapping_add(4591_i64)));
            l.v165 = (l.v160.wrapping_add(2_i64));
            return Some(if (l.v165 == l.v160) { 471 } else { 472 });
        }
        471 => {
            let _ = sub_1ca6a0(&[l.v160]);
            return Some(472);
        }
        472 => {
            let _ = (((l.v160.wrapping_add(1_i64)).wrapping_add((896_i64.wrapping_mul(l.v165)))), 64_i64);
            let _ = ((l.v160.wrapping_add(2_i64)), (l.v165.wrapping_add(1_i64)));
            return Some(473);
        }
        473 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1000740 | size=7990B | source=crates/kr-sim/src/game/actions.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1000740(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = Locals1000740 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i32,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0.0_f64,
        v130: false,
        v131: 0_i64,
        v132: 0.0_f64,
        v133: 0_i128,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_u64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i32,
        v142: 0_i8,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0.0_f64,
        v147: 0_i128,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0.0_f64,
        v152: 0_i64,
        v153: 0_i8,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v177: 0_i64,
        v178: 0.0_f64,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i32,
        v184: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0.0_f64,
        v200: 0_i64,
        v201: 0_i8,
        v202: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0.0_f64,
        v24: 0.0_f64,
        v25: 0_i128,
        v26: 0_i64,
        v27: false,
        v28: 0_i8,
        v29: 0_i128,
        v3: 0.0_f64,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i16,
        v53: 0_i128,
        v54: 0.0_f64,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i128,
        v61: 0_i128,
        v62: false,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0.0_f64,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_u64,
        v88: 0.0_f64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i32,
        v99: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1000740_part0(&mut l, _pc),
            1 => sub_1000740_part1(&mut l, _pc),
            2 => sub_1000740_part2(&mut l, _pc),
            3 => sub_1000740_part3(&mut l, _pc),
            4 => sub_1000740_part4(&mut l, _pc),
            5 => sub_1000740_part5(&mut l, _pc),
            6 => sub_1000740_part6(&mut l, _pc),
            7 => sub_1000740_part7(&mut l, _pc),
            8 => sub_1000740_part8(&mut l, _pc),
            9 => sub_1000740_part9(&mut l, _pc),
            10 => sub_1000740_part10(&mut l, _pc),
            11 => sub_1000740_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=570 | chunks=15
#[allow(dead_code)]
struct LocalsFFCE00 {
    a1: i64,
    a2: i64,
    a3: i32,
    cosx: f64,
    epi16: i8,
    sinx: f64,
    v10: u64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: f64,
    v109: f64,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: f64,
    v114: f64,
    v115: f64,
    v116: i128,
    v117: i128,
    v118: f64,
    v119: f64,
    v12: u64,
    v120: i128,
    v121: i128,
    v122: f64,
    v123: i128,
    v124: f64,
    v125: i128,
    v126: i128,
    v127: i64,
    v128: i128,
    v129: f64,
    v13: i64,
    v130: i64,
    v131: i128,
    v132: i8,
    v133: i64,
    v134: i64,
    v135: f64,
    v136: i8,
    v137: i8,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: f64,
    v146: f64,
    v147: i128,
    v148: f64,
    v149: i128,
    v15: i128,
    v150: f64,
    v151: i128,
    v152: f64,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: f64,
    v159: i128,
    v16: i128,
    v160: i128,
    v161: f64,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: f64,
    v169: i128,
    v17: i128,
    v170: i64,
    v171: i128,
    v172: i8,
    v173: i64,
    v174: i64,
    v175: f64,
    v176: i128,
    v177: i128,
    v178: f64,
    v179: i128,
    v18: u64,
    v180: f64,
    v181: i128,
    v182: f64,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: i128,
    v189: f64,
    v190: f64,
    v191: i128,
    v192: f64,
    v193: i128,
    v194: u32,
    v195: i128,
    v196: i128,
    v197: f64,
    v198: i128,
    v199: i128,
    v20: u32,
    v200: i64,
    v201: i64,
    v202: f64,
    v203: i128,
    v204: i128,
    v205: f64,
    v206: i128,
    v207: i128,
    v208: i128,
    v209: i128,
    v21: i128,
    v210: f64,
    v211: i128,
    v212: i8,
    v213: i128,
    v214: i128,
    v215: i8,
    v216: i128,
    v217: i8,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i128,
    v223: i128,
    v224: i128,
    v225: f64,
    v226: f64,
    v227: f64,
    v228: i128,
    v229: f64,
    v23: i64,
    v230: f64,
    v231: f64,
    v232: i128,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: f64,
    v238: i128,
    v239: f64,
    v24: i64,
    v240: f64,
    v241: i128,
    v242: f64,
    v243: f64,
    v244: i128,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: i128,
    v249: f64,
    v25: i128,
    v250: i128,
    v251: f64,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i8,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i128,
    v260: i128,
    v261: i128,
    v262: f64,
    v263: f64,
    v264: f64,
    v265: i128,
    v266: f64,
    v267: i128,
    v268: f64,
    v269: i128,
    v27: bool,
    v270: i128,
    v271: i128,
    v272: i128,
    v273: i128,
    v274: i128,
    v275: f64,
    v276: i128,
    v277: f64,
    v278: i128,
    v279: f64,
    v28: i128,
    v280: i128,
    v281: i128,
    v282: i128,
    v283: i128,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i8,
    v288: f64,
    v289: f64,
    v29: i128,
    v290: f64,
    v291: f64,
    v292: i128,
    v293: i8,
    v294: i128,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i128,
    v30: i8,
    v300: i64,
    v301: i128,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: u64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i128,
    v314: i8,
    v315: i64,
    v316: i128,
    v317: i128,
    v318: i128,
    v319: i64,
    v32: f64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i128,
    v330: i64,
    v331: i128,
    v332: f64,
    v333: i128,
    v334: i32,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: f64,
    v339: f64,
    v34: i128,
    v340: f64,
    v341: f64,
    v342: f64,
    v343: f64,
    v344: i128,
    v345: i128,
    v346: i128,
    v347: f64,
    v348: i64,
    v349: u64,
    v35: i64,
    v350: i128,
    v351: i128,
    v352: i128,
    v353: bool,
    v354: f64,
    v355: f64,
    v356: f64,
    v357: f64,
    v358: f64,
    v359: f64,
    v36: i64,
    v360: f64,
    v361: f64,
    v362: f64,
    v363: f64,
    v364: i128,
    v365: f64,
    v366: f64,
    v367: f64,
    v368: f64,
    v369: f64,
    v37: i64,
    v370: f64,
    v371: i64,
    v372: u8,
    v373: f64,
    v374: f64,
    v375: f64,
    v376: f64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i128,
    v380: u8,
    v381: f64,
    v382: i64,
    v383: i64,
    v384: f64,
    v385: f64,
    v386: f64,
    v387: i64,
    v388: i8,
    v389: i64,
    v39: i64,
    v390: u64,
    v391: u8,
    v392: f64,
    v393: f64,
    v394: f64,
    v395: f64,
    v396: f64,
    v397: f64,
    v398: i128,
    v399: i128,
    v4: i128,
    v40: i128,
    v400: f64,
    v401: i128,
    v402: i128,
    v403: f64,
    v404: f64,
    v405: f64,
    v406: f64,
    v407: i8,
    v408: f64,
    v409: i128,
    v41: i128,
    v410: bool,
    v411: f64,
    v412: i128,
    v413: f64,
    v414: f64,
    v415: f64,
    v416: u64,
    v417: i128,
    v418: i128,
    v419: i128,
    v42: i128,
    v420: i128,
    v421: f64,
    v424: i128,
    v425: f64,
    v426: i128,
    v427: i128,
    v428: f64,
    v429: i128,
    v43: i128,
    v430: f64,
    v431: i128,
    v432: f64,
    v433: i128,
    v434: f64,
    v435: i128,
    v437: i128,
    v438: i128,
    v439: i128,
    v44: i128,
    v440: i128,
    v441: i128,
    v442: i128,
    v443: f64,
    v444: i64,
    v445: i64,
    v446: f64,
    v447: i128,
    v448: i64,
    v449: i64,
    v45: f64,
    v450: f64,
    v451: f64,
    v452: f64,
    v453: i64,
    v454: f64,
    v455: i64,
    v456: f64,
    v457: i64,
    v458: f64,
    v459: f64,
    v46: i128,
    v460: f64,
    v463: u64,
    v464: u64,
    v465: i128,
    v466: i128,
    v467: i128,
    v468: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: f64,
    v55: i128,
    v56: i8,
    v57: i128,
    v58: i128,
    v59: i128,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: f64,
    v66: f64,
    v67: i128,
    v68: i128,
    v69: f64,
    v7: i64,
    v70: f64,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: f64,
    v82: i128,
    v83: i8,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: f64,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: f64,
    v97: i128,
    v98: i8,
    v99: i128,
    x: f64,
    xa: f64,
}

// split-helper 1/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part0(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a1.wrapping_add(4595_i64)) != 0_i64) { 4 } else { 6 });
        }
        4 => {
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v7 = (l.a2.wrapping_add(9_i64));
            return Some(if (l.v7 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v8 = l.v7;
            l.v9 = ((l.a2.wrapping_add(8_i64)).wrapping_add(336_i64));
            l.v10 = ((l.a1.wrapping_add(3944_i64)) as u64);
            return Some(if (((l.v10 as i64) < (l.a1.wrapping_add(720_i64))) && ((((l.a1.wrapping_add(712_i64)).wrapping_add((4_i64.wrapping_mul((l.v10 as i64))))) != 0_i64) && ((l.v10 as i64) < (l.a1.wrapping_add(696_i64))))) { 10 } else { 20 });
        }
        10 => {
            l.v11 = ((l.a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v10 as i64)))));
            return Some(if (l.v11 == (l.a1.wrapping_add(3952_i64))) { 11 } else { 19 });
        }
        11 => {
            l.v12 = (0_i64 as u64);
            return Some(if (l.v11 > 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v12 = (l.v11 as u64);
            return Some(13);
        }
        13 => {
            return Some(if (0_i64 != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.v448.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.v448, 0_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            return Some(if ((l.v12 as i64) < 0_i64) { 16 } else { 18 });
        }
        16 => {
            l.v13 = (0_i64.wrapping_add((2696_i64.wrapping_mul((l.v12 as i64)))));
            return Some(34);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v14 = (l.a1.wrapping_add(3952_i64));
            return Some(if ((l.v14 < 0_i64) || (l.v14 >= (l.v9.wrapping_add(32_i64)))) { 21 } else { 29 });
        }
        21 => {
            l.v13 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 22 } else { 28 });
        }
        22 => {
            let _ = (0_i64, 0_i64);
            return Some(23);
        }
        23 => {
            let _ = ((l.v448.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, l.v448, 0_i64, 0_i64]);
            l.v15 = ((l.a1.wrapping_add(3480_i64)) as i128);
            return Some(if ((l.v13.wrapping_add(60_i64)) == 1_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(36);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(39);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(33);
        }
        29 => {
            l.v13 = ((l.v9.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v14))));
            return Some(if (0_i64 != 0_i64) { 30 } else { 32 });
        }
        30 => {
            let _ = (0_i64, 0_i64);
            return Some(23);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v15 = ((l.a1.wrapping_add(3480_i64)) as i128);
            return Some(if ((l.v13.wrapping_add(60_i64)) == 1_i64) { 35 } else { 38 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v16 = ((l.v13.wrapping_add(31_i64)) as i128);
            return Some(40);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v16 = (0_i64 as i128);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part1(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f646b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v427 = ((l.v16 as i64) as i128);
            let _ = (((l.v15 as i64).wrapping_add(0_i64)), (((l.v15 as i64).wrapping_add(0_i64)).wrapping_add((l.a1.wrapping_add(3576_i64)))));
            l.v409 = ((l.a1.wrapping_add(3472_i64)) as i128);
            l.v403 = ((l.a1.wrapping_add(3488_i64)) as f64);
            l.v17 = ((l.a1.wrapping_add(3544_i64)) as i128);
            l.x = ((l.a1.wrapping_add(3552_i64)) as f64);
            l.v18 = ((l.a1.wrapping_add(4112_i64)) as u64);
            l.v460 = ((l.a1.wrapping_add(3432_i64)) as f64);
            l.v447 = ((l.v17 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.v448.wrapping_add(0_i64)), 0_i64);
            l.v401 = ((l.v15 as i64) as i128);
            let _ = sub_225270(&[0_i64, 1_i64, l.v448, 0_i64, 0_i64]);
            l.v15 = ((l.v401 as i64) as i128);
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), ((l.v447 as i64).wrapping_add(0_i64)));
            return Some(42);
        }
        42 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ let _ = 0_i64; 0_i64 }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 43 } else { 44 });
        }
        43 => {
            l.v398 = ((l.v15 as i64) as i128);
            let _ = sub_1a1370(&[0_i64]);
            l.v15 = ((l.v398 as i64) as i128);
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), ((l.v447 as i64).wrapping_add(0_i64)));
            return Some(44);
        }
        44 => {
            l.v416 = ((l.v18 as i64) as u64);
            l.v20 = (0_i64 as u32);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 45 } else { 46 });
        }
        45 => {
            l.v402 = ((l.v15 as i64) as i128);
            let _ = sub_1a1100(&[0_i64]);
            l.v15 = ((l.v402 as i64) as i128);
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), ((l.v447 as i64).wrapping_add(0_i64)));
            return Some(46);
        }
        46 => {
            let _ = (((l.v15 as i64).wrapping_add(0_i64)), (((l.v15 as i64).wrapping_add(0_i64)).wrapping_add(((-1.5_f64).to_bits() as i64))));
            l.v399 = ((l.v15 as i64) as i128);
            let _ = sincos(&[(((l.v17 as i64).wrapping_add(0_i64)).wrapping_add(((3.141592653589793_f64).to_bits() as i64))), (l.sinx as i64), (l.cosx as i64)]);
            let _ = (((l.v439 as i64).wrapping_add(0_i64)), (l.cosx as i64));
            let _ = (((l.v21 as i64).wrapping_add(1_i64)), ((l.v427 as i64).wrapping_add(1_i64)));
            l.v446 = ((l.sinx as i64) as f64);
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), (((l.v427 as i64).wrapping_add(0_i64)).wrapping_mul((l.sinx as i64))));
            l.v437 = ((l.v21 as i64) as i128);
            let _ = sincos(&[(l.x as i64), (l.v464 as i64), (l.v463 as i64)]);
            l.v25 = (0_i64 as i128);
            l.v468 = ((l.v463 as i64) as i128);
            l.v467 = ((l.v464 as i64) as i128);
            l.v26 = (_mm_div_pd(&[0_i64, _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v463 as i64), (l.v464 as i64)]), _mm_unpacklo_pd(&[(l.v437 as i64), (l.v427 as i64)])])]) as i128);
            l.v27 = ((if ((l.v8.wrapping_add(150_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v28 = (_mm_unpackhi_pd(&[(l.v26 as i64), (l.v26 as i64)]) as i128);
            l.xa = (({ let _d = (((l.v427 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v439 as i64).wrapping_add(0_i64)).wrapping_mul((l.v463 as i64))))); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v437 = ((l.v26 as i64) as i128);
            l.v442 = ((l.v28 as i64) as i128);
            return Some(if (((l.v27 as i64) != 0_i64) || ({ let _ = ({ let _ = ((l.v25 as i64).wrapping_add(0_i64)); ({ let _d = (((l.v427 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v439 as i64).wrapping_add(0_i64)).wrapping_mul((l.v463 as i64))))); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) }); ({ let _ = ({ l.v29 = (_mm_div_pd(&[0_i64, _mm_unpacklo_pd(&[(l.v26 as i64), (l.v25 as i64)])]) as i128); (l.v29 as i64) }); ({ let _ = sub_f646b0(&[l.v448, (l.v8.wrapping_add(150_i64)), 0_i64, ((l.v409 as i64).wrapping_add(0_i64)), ((l.v403 as i64).wrapping_neg()), ((l.v399 as i64).wrapping_add(0_i64)), ((l.v29 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v29 as i64), (l.v29 as i64)]).wrapping_add(0_i64)), ({ let _d = ((l.v28 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } })]); ((((l.v448.wrapping_add(0_i64)) as u32) as i64) == 2_i64) }) }) })) { 47 } else { 48 });
        }
        47 => {
            l.v30 = (-1_i64 as i8);
            l.v31 = ((l.v18 as i64) as u64);
            l.v32 = ((l.v403 as i64) as f64);
            l.v33 = ((l.v399 as i64) as i128);
            l.v34 = ((l.v409 as i64) as i128);
            return Some(49);
        }
        48 => {
            l.v34 = ((l.v409 as i64) as i128);
            l.v33 = ((l.v399 as i64) as i128);
            l.v32 = ((l.v403 as i64) as f64);
            l.v443 = (({ let _d = ((l.v427 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { sqrt(&[((((l.v451 as i64).wrapping_add((l.v403 as i64))).wrapping_mul(((l.v451 as i64).wrapping_add((l.v403 as i64))))).wrapping_add((((((l.v399 as i64).wrapping_add(0_i64)).wrapping_sub((l.v452 as i64))).wrapping_mul((((l.v399 as i64).wrapping_add(0_i64)).wrapping_sub((l.v452 as i64))))).wrapping_add(((((l.v409 as i64).wrapping_add(0_i64)).wrapping_sub((l.v450 as i64))).wrapping_mul((((l.v409 as i64).wrapping_add(0_i64)).wrapping_sub((l.v450 as i64)))))))))]).wrapping_div(_d) } }) as f64);
            l.v30 = (2_i64 as i8);
            l.v31 = ((l.v18 as i64) as u64);
            return Some(49);
        }
        49 => {
            l.v35 = (l.v8.wrapping_add(1_i64));
            l.v36 = (l.v8.wrapping_add(2_i64));
            l.v445 = (792_i64.wrapping_mul(l.v36));
            return Some(if (l.v36 != 0_i64) { 50 } else { 336 });
        }
        50 => {
            l.v37 = ((792_i64.wrapping_mul(l.v36)).wrapping_add(l.v35));
            l.v38 = (_mm_unpacklo_pd(&[(l.v34 as i64), (l.v33 as i64)]) as i128);
            l.v466 = (_mm_unpacklo_pd(&[(l.v33 as i64), (l.v33 as i64)]) as i128);
            l.v39 = l.v449;
            l.v40 = (0_i64 as i128);
            l.v22 = l.v35;
            return Some(51);
        }
        51 => {
            return Some(if true { 52 } else { 335 });
        }
        52 => {
            l.v22 = (l.v22 as i64).wrapping_add(792_i64);
            return Some(53);
        }
        53 => {
            return Some(if (((l.v22.wrapping_sub(74_i64)) != 1_i64) || ((l.v22.wrapping_sub(67_i64)) != 0_i64)) { 54 } else { 58 });
        }
        54 => {
            l.v27 = ((if (l.v22 == l.v37) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v22 = (l.v22 as i64).wrapping_add(792_i64);
            return Some(if ((l.v27 as i64) != 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(337);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(53);
        }
        58 => {
            l.v41 = ((l.v22.wrapping_sub(464_i64)) as i128);
            l.v408 = ((l.v22.wrapping_sub(448_i64)) as f64);
            l.v42 = ((l.v22.wrapping_sub(440_i64)) as i128);
            l.v441 = ((l.v22.wrapping_sub(424_i64)) as i128);
            l.v411 = ((l.v22.wrapping_sub(432_i64)) as f64);
            l.v23 = (l.v22.wrapping_sub(76_i64));
            l.v24 = (l.v22.wrapping_sub(75_i64));
            l.v431 = ((l.v42 as i64) as i128);
            return Some(if (l.v23 != 1_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(157);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (l.v24 == 2_i64) { 62 } else { 175 });
        }
        62 => {
            return Some(if ((l.v31 as i64) != 2_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(157);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v73 = ((l.v408 as i64) as i128);
            l.v72 = ((l.v408 as i64) as i128);
            let _ = (((l.v72 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            let _ = (((l.v73 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_add(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v74 = (_mm_unpacklo_pd(&[(l.v42 as i64), (l.v441 as i64)]) as i128);
            l.v75 = (_mm_mul_pd(&[_mm_sub_pd(&[_mm_sub_pd(&[(l.v41 as i64), (l.v74 as i64)]), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v424 = ((l.v38 as i64) as i128);
            l.v76 = (_mm_mul_pd(&[_mm_sub_pd(&[_mm_add_pd(&[(l.v74 as i64), (l.v41 as i64)]), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v77 = (_mm_cmpunord_pd(&[(l.v75 as i64), (l.v76 as i64)]) as i128);
            l.v78 = (_mm_or_pd(&[_mm_and_pd(&[(l.v77 as i64), 0_i64]), _mm_andn_pd(&[(l.v77 as i64), _mm_min_pd(&[(l.v75 as i64), (l.v76 as i64)])])]) as i128);
            l.v79 = ((l.v40 as i64) as i128);
            let _ = (((l.v80 as i64).wrapping_add(0_i64)), fmin(&[((l.v72 as i64).wrapping_add(0_i64)), ((l.v73 as i64).wrapping_add(0_i64))]));
            l.v81 = (fmax(&[(l.v78 as i64), _mm_shuffle_epi32(&[(l.v78 as i64), 238_i64])]) as f64);
            return Some(if ((l.v81 as i64) > ((l.v80 as i64).wrapping_add(0_i64))) { 66 } else { 67 });
        }
        66 => {
            let _ = (((l.v80 as i64).wrapping_add(0_i64)), (l.v81 as i64));
            return Some(67);
        }
        67 => {
            return Some(if (((l.v75 as i64).wrapping_add(0_i64)) <= ((l.v76 as i64).wrapping_add(0_i64))) { 68 } else { 72 });
        }
        68 => {
            l.v82 = ((l.v76 as i64) as i128);
            l.epi16 = (_mm_extract_epi16(&[(l.v77 as i64), 4_i64]) as i8);
            l.v84 = ((l.v40 as i64) as i128);
            return Some(if (((l.epi16 as i64) & 1_i64) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(79);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(76);
        }
        72 => {
            l.v82 = ((l.v75 as i64) as i128);
            l.v83 = (_mm_extract_epi16(&[(l.v77 as i64), 4_i64]) as i8);
            l.v84 = ((l.v40 as i64) as i128);
            return Some(if (((l.v83 as i64) & 1_i64) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(79);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v85 = (_mm_unpackhi_pd(&[(l.v75 as i64), (l.v75 as i64)]) as i128);
            let _ = (((l.v85 as i64).wrapping_add(0_i64)), fmax(&[((l.v85 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v76 as i64), (l.v76 as i64)]).wrapping_add(0_i64))]));
            l.v84 = ((l.v82 as i64) as i128);
            return Some(if (((l.v85 as i64).wrapping_add(0_i64)) <= ((l.v82 as i64).wrapping_add(0_i64))) { 77 } else { 78 });
        }
        77 => {
            l.v84 = ((l.v85 as i64) as i128);
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v433 = ((l.v41 as i64) as i128);
            l.v420 = ((l.v3 as i64) as i128);
            let _ = (((l.v139 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), fmax(&[((l.v72 as i64).wrapping_add(0_i64)), ((l.v73 as i64).wrapping_add(0_i64))]));
            l.v140 = ((l.v84 as i64) as i128);
            return Some(if (((l.v139 as i64).wrapping_add(0_i64)) <= ((l.v84 as i64).wrapping_add(0_i64))) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part2(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        80 => {
            l.v140 = ((l.v139 as i64) as i128);
            return Some(81);
        }
        81 => {
            l.v393 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v440 as i64).wrapping_add(0_i64)), ((l.v80 as i64).wrapping_add(0_i64)));
            l.v141 = ((((_mm_cmpge_sd(&[(l.v140 as i64), (l.v71 as i64)]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v140 as i64), (l.v80 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            let _ = (((l.v142 as i64).wrapping_add(1_i64)), ((l.v431 as i64).wrapping_add(1_i64)));
            l.v144 = (_mm_unpackhi_pd(&[(l.v41 as i64), (l.v41 as i64)]) as i128);
            let _ = (((l.v143 as i64).wrapping_add(1_i64)), ((l.v144 as i64).wrapping_add(1_i64)));
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), ((((l.v144 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v441 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub(((l.v399 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v144 as i64).wrapping_add(0_i64)), ((((l.v144 as i64).wrapping_add(0_i64)).wrapping_add(((((l.v441 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub(((l.v399 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            l.v145 = ((_mm_cmpunord_sd(&[(l.v143 as i64), (l.v144 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v146 as i64), (((l.v145 as i64) & 9221120237041090560_i64) | ((!(l.v145 as i64)) & fmin(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))]))));
            return Some(if (((l.v431 as i64).wrapping_add(0_i64)) <= (l.v411 as i64)) { 82 } else { 118 });
        }
        82 => {
            let _ = (((l.v177 as i64).wrapping_add(1_i64)), ((l.v431 as i64).wrapping_add(1_i64)));
            let _ = (((l.v176 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v177 as i64).wrapping_add(0_i64)), (((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v178 = ((_mm_cmpunord_sd(&[(l.v176 as i64), (l.v177 as i64)]).wrapping_add(0_i64)) as f64);
            l.v179 = ((l.v408 as i64) as i128);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_add((l.v411 as i64))).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))));
            l.v180 = ((((l.v411 as i64).wrapping_add(((l.v411 as i64).wrapping_add(((l.v408 as i64).wrapping_sub((l.v403 as i64))))))).wrapping_mul((l.xa as i64))) as f64);
            let _ = (((l.v181 as i64).wrapping_add(0_i64)), fmin(&[((l.v179 as i64).wrapping_add(0_i64)), (l.v180 as i64)]));
            l.v182 = (fmax(&[(((l.v178 as i64) & 9221120237041090560_i64) | ((!(l.v178 as i64)) & fmin(&[((l.v176 as i64).wrapping_add(0_i64)), ((l.v177 as i64).wrapping_add(0_i64))]))), (l.v146 as i64)]) as f64);
            return Some(if ((l.v182 as i64) > ((l.v181 as i64).wrapping_add(0_i64))) { 83 } else { 84 });
        }
        83 => {
            let _ = (((l.v181 as i64).wrapping_add(0_i64)), (l.v182 as i64));
            return Some(84);
        }
        84 => {
            l.v183 = ((l.v176 as i64) as i128);
            return Some(if (((l.v176 as i64).wrapping_add(0_i64)) <= ((l.v177 as i64).wrapping_add(0_i64))) { 85 } else { 86 });
        }
        85 => {
            l.v183 = ((l.v177 as i64) as i128);
            return Some(86);
        }
        86 => {
            let _ = (((l.v184 as i64).wrapping_add(1_i64)), ((l.v144 as i64).wrapping_add(1_i64)));
            let _ = (((l.v184 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))]));
            l.v185 = ((l.v183 as i64) as i128);
            return Some(if (((l.v184 as i64).wrapping_add(0_i64)) <= ((l.v183 as i64).wrapping_add(0_i64))) { 87 } else { 88 });
        }
        87 => {
            l.v185 = ((l.v184 as i64) as i128);
            return Some(88);
        }
        88 => {
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), fmax(&[((l.v179 as i64).wrapping_add(0_i64)), (l.v180 as i64)]));
            l.v186 = ((l.v185 as i64) as i128);
            return Some(if (((l.v179 as i64).wrapping_add(0_i64)) <= ((l.v185 as i64).wrapping_add(0_i64))) { 89 } else { 90 });
        }
        89 => {
            l.v186 = ((l.v179 as i64) as i128);
            return Some(90);
        }
        90 => {
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), ((l.v433 as i64).wrapping_add(1_i64)));
            let _ = (((l.v188 as i64).wrapping_add(1_i64)), ((l.v433 as i64).wrapping_add(1_i64)));
            let _ = (((l.v187 as i64).wrapping_add(0_i64)), ((((l.v433 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v411 as i64).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v188 as i64).wrapping_add(0_i64)), ((((l.v433 as i64).wrapping_add(0_i64)).wrapping_add(((l.v411 as i64).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v189 = ((_mm_cmpunord_sd(&[(l.v187 as i64), (l.v188 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v190 as i64), (((l.v189 as i64) & 9221120237041090560_i64) | ((!(l.v189 as i64)) & fmin(&[((l.v187 as i64).wrapping_add(0_i64)), ((l.v188 as i64).wrapping_add(0_i64))]))));
            let _ = (((l.v191 as i64).wrapping_add(0_i64)), ((l.v72 as i64).wrapping_add(0_i64)));
            l.v192 = (fmax(&[(l.v190 as i64), (l.v146 as i64)]) as f64);
            return Some(if ((l.v192 as i64) > ((l.v72 as i64).wrapping_add(0_i64))) { 91 } else { 92 });
        }
        91 => {
            let _ = (((l.v191 as i64).wrapping_add(0_i64)), (l.v192 as i64));
            return Some(92);
        }
        92 => {
            l.v193 = ((l.v187 as i64) as i128);
            return Some(if (((l.v187 as i64).wrapping_add(0_i64)) <= ((l.v188 as i64).wrapping_add(0_i64))) { 93 } else { 94 });
        }
        93 => {
            l.v193 = ((l.v188 as i64) as i128);
            return Some(94);
        }
        94 => {
            l.v194 = ((l.v20 as i64) as u32);
            let _ = (((l.v193 as i64).wrapping_add(0_i64)), fmin(&[((l.v193 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))])]));
            l.v195 = ((l.v193 as i64) as i128);
            return Some(if (((l.v72 as i64).wrapping_add(0_i64)) <= ((l.v193 as i64).wrapping_add(0_i64))) { 95 } else { 96 });
        }
        95 => {
            l.v195 = ((l.v72 as i64) as i128);
            return Some(96);
        }
        96 => {
            let _ = (((l.v196 as i64).wrapping_add(0_i64)), ((l.v73 as i64).wrapping_add(0_i64)));
            l.v197 = (fmax(&[(l.v190 as i64), (l.v146 as i64)]) as f64);
            l.v40 = ((l.v79 as i64) as i128);
            return Some(if ((l.v197 as i64) > ((l.v73 as i64).wrapping_add(0_i64))) { 97 } else { 98 });
        }
        97 => {
            let _ = (((l.v196 as i64).wrapping_add(0_i64)), (l.v197 as i64));
            return Some(98);
        }
        98 => {
            l.v38 = ((l.v424 as i64) as i128);
            l.v198 = ((l.v187 as i64) as i128);
            return Some(if (((l.v187 as i64).wrapping_add(0_i64)) <= ((l.v188 as i64).wrapping_add(0_i64))) { 99 } else { 100 });
        }
        99 => {
            l.v198 = ((l.v188 as i64) as i128);
            return Some(100);
        }
        100 => {
            l.v170 = l.v39;
            l.v41 = ((l.v433 as i64) as i128);
            let _ = (((l.v198 as i64).wrapping_add(0_i64)), fmin(&[((l.v198 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))])]));
            l.v199 = ((l.v198 as i64) as i128);
            return Some(if (((l.v73 as i64).wrapping_add(0_i64)) <= ((l.v198 as i64).wrapping_add(0_i64))) { 101 } else { 102 });
        }
        101 => {
            l.v199 = ((l.v73 as i64) as i128);
            return Some(102);
        }
        102 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v449 = ((((_mm_and_pd(&[_mm_cmpge_sd(&[(l.v186 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v186 as i64), (l.v181 as i64)])]).wrapping_add(0_i64)) as u8) as i64) & 1_i64);
            l.v450 = (((l.v181 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((l.v451 as i64), ((((_mm_cmpge_sd(&[(l.v195 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v195 as i64), (l.v191 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64)));
            l.v452 = (((l.v191 as i64).wrapping_add(0_i64)) as f64);
            l.v453 = ((((_mm_and_pd(&[_mm_cmpge_sd(&[(l.v199 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v199 as i64), (l.v196 as i64)])]).wrapping_add(0_i64)) as u8) as i64) & 1_i64);
            l.v454 = (((l.v196 as i64).wrapping_add(0_i64)) as f64);
            l.v455 = l.v141;
            l.v456 = (((l.v440 as i64).wrapping_add(0_i64)) as f64);
            l.v172 = (0_i64 as i8);
            l.v200 = 0_i64;
            l.v4 = ((l.v393 as i64) as i128);
            l.v3 = ((l.v420 as i64) as i128);
            l.v32 = ((l.v403 as i64) as f64);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v42 = ((l.v431 as i64) as i128);
            return Some(103);
        }
        103 => {
            l.v201 = (l.v170.wrapping_add((2_i64.wrapping_mul(l.v200))));
            return Some(104);
        }
        104 => {
            return Some(if true { 105 } else { 112 });
        }
        105 => {
            l.v200 = (l.v200 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v201 == 1_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(112);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v201 = (l.v201 as i64).wrapping_add(2_i64);
            return Some(if (l.v200 == 4_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(153);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(104);
        }
        112 => {
            l.v202 = ((l.v201.wrapping_add(1_i64)) as f64);
            return Some(if ((l.v202 as i64) != ((0.0_f64).to_bits() as i64)) { 113 } else { 116 });
        }
        113 => {
            return Some(if (((if (((l.v53 as i64).wrapping_add(0_i64)) <= (l.v202 as i64)) { 1_i64 } else { 0_i64 }) & (l.v172 as i64)) == 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v201.wrapping_add(1_i64)));
            l.v172 = (1_i64 as i8);
            return Some(115);
        }
        115 => {
            l.v20 = ((l.v194 as i64) as u32);
            return Some(116);
        }
        116 => {
            return Some(if (l.v200 != 4_i64) { 103 } else { 117 });
        }
        117 => {
            return Some(152);
        }
        118 => {
            let _ = (((l.v147 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            let _ = (((l.v147 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v431 as i64).wrapping_add(0_i64)).wrapping_add(((l.v431 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v142 as i64).wrapping_add(0_i64)), ((((l.v431 as i64).wrapping_add(0_i64)).wrapping_add((((l.v431 as i64).wrapping_add(0_i64)).wrapping_add((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v148 = ((_mm_cmpunord_sd(&[(l.v147 as i64), (l.v142 as i64)]).wrapping_add(0_i64)) as f64);
            l.v149 = ((l.v408 as i64) as i128);
            let _ = (((l.v149 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))));
            l.v150 = (((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add(((l.v408 as i64).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            let _ = (((l.v151 as i64).wrapping_add(0_i64)), fmin(&[((l.v149 as i64).wrapping_add(0_i64)), (l.v150 as i64)]));
            l.v152 = (fmax(&[(((l.v148 as i64) & 9221120237041090560_i64) | ((!(l.v148 as i64)) & fmin(&[((l.v147 as i64).wrapping_add(0_i64)), ((l.v142 as i64).wrapping_add(0_i64))]))), (l.v146 as i64)]) as f64);
            return Some(if ((l.v152 as i64) > ((l.v151 as i64).wrapping_add(0_i64))) { 119 } else { 120 });
        }
        119 => {
            let _ = (((l.v151 as i64).wrapping_add(0_i64)), (l.v152 as i64));
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part3(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        120 => {
            l.v153 = ((l.v147 as i64) as i128);
            return Some(if (((l.v147 as i64).wrapping_add(0_i64)) <= ((l.v142 as i64).wrapping_add(0_i64))) { 121 } else { 122 });
        }
        121 => {
            l.v153 = ((l.v142 as i64) as i128);
            return Some(122);
        }
        122 => {
            let _ = (((l.v154 as i64).wrapping_add(1_i64)), ((l.v144 as i64).wrapping_add(1_i64)));
            let _ = (((l.v154 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))]));
            l.v155 = ((l.v153 as i64) as i128);
            return Some(if (((l.v154 as i64).wrapping_add(0_i64)) <= ((l.v153 as i64).wrapping_add(0_i64))) { 123 } else { 124 });
        }
        123 => {
            l.v155 = ((l.v154 as i64) as i128);
            return Some(124);
        }
        124 => {
            let _ = (((l.v149 as i64).wrapping_add(0_i64)), fmax(&[((l.v149 as i64).wrapping_add(0_i64)), (l.v150 as i64)]));
            l.v156 = ((l.v155 as i64) as i128);
            return Some(if (((l.v149 as i64).wrapping_add(0_i64)) <= ((l.v155 as i64).wrapping_add(0_i64))) { 125 } else { 126 });
        }
        125 => {
            l.v156 = ((l.v149 as i64) as i128);
            return Some(126);
        }
        126 => {
            l.v157 = ((l.v408 as i64) as i128);
            let _ = (((l.v157 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v431 as i64).wrapping_add(0_i64)).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))));
            l.v158 = ((((l.v408 as i64).wrapping_add((((l.v431 as i64).wrapping_add(0_i64)).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            l.v159 = (_mm_cmpunord_sd(&[(l.v76 as i64), (l.v76 as i64)]) as i128);
            l.v160 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v159 as i64), (l.v76 as i64)]), _mm_and_pd(&[(l.v159 as i64), 0_i64])]) as i128);
            let _ = (((l.v76 as i64).wrapping_add(0_i64)), fmin(&[((l.v157 as i64).wrapping_add(0_i64)), (l.v158 as i64)]));
            l.v161 = (fmax(&[((l.v160 as i64).wrapping_add(0_i64)), (l.v146 as i64)]) as f64);
            return Some(if ((l.v161 as i64) > ((l.v76 as i64).wrapping_add(0_i64))) { 127 } else { 128 });
        }
        127 => {
            let _ = (((l.v76 as i64).wrapping_add(0_i64)), (l.v161 as i64));
            return Some(128);
        }
        128 => {
            let _ = (((l.v162 as i64).wrapping_add(1_i64)), ((l.v144 as i64).wrapping_add(1_i64)));
            let _ = (((l.v162 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))]));
            l.v163 = ((l.v160 as i64) as i128);
            return Some(if (((l.v162 as i64).wrapping_add(0_i64)) <= ((l.v160 as i64).wrapping_add(0_i64))) { 129 } else { 130 });
        }
        129 => {
            l.v163 = ((l.v162 as i64) as i128);
            return Some(130);
        }
        130 => {
            let _ = (((l.v164 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v164 as i64).wrapping_add(0_i64)), fmax(&[((l.v157 as i64).wrapping_add(0_i64)), (l.v158 as i64)]));
            l.v165 = ((l.v163 as i64) as i128);
            return Some(if (((l.v164 as i64).wrapping_add(0_i64)) <= ((l.v163 as i64).wrapping_add(0_i64))) { 131 } else { 132 });
        }
        131 => {
            l.v165 = ((l.v164 as i64) as i128);
            return Some(132);
        }
        132 => {
            l.v166 = (_mm_cmpunord_sd(&[(l.v75 as i64), (l.v75 as i64)]) as i128);
            l.v167 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v166 as i64), (l.v75 as i64)]), _mm_and_pd(&[(l.v166 as i64), 0_i64])]) as i128);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), fmin(&[((l.v157 as i64).wrapping_add(0_i64)), (l.v158 as i64)]));
            l.v168 = (fmax(&[((l.v167 as i64).wrapping_add(0_i64)), (l.v146 as i64)]) as f64);
            l.v40 = ((l.v79 as i64) as i128);
            return Some(if ((l.v168 as i64) > ((l.v75 as i64).wrapping_add(0_i64))) { 133 } else { 134 });
        }
        133 => {
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (l.v168 as i64));
            return Some(134);
        }
        134 => {
            l.v38 = ((l.v424 as i64) as i128);
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), fmax(&[((l.v143 as i64).wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(0_i64))]));
            l.v169 = ((l.v167 as i64) as i128);
            return Some(if (((l.v143 as i64).wrapping_add(0_i64)) <= ((l.v167 as i64).wrapping_add(0_i64))) { 135 } else { 136 });
        }
        135 => {
            l.v169 = ((l.v143 as i64) as i128);
            return Some(136);
        }
        136 => {
            l.v170 = l.v39;
            let _ = (((l.v157 as i64).wrapping_add(0_i64)), fmax(&[((l.v157 as i64).wrapping_add(0_i64)), (l.v158 as i64)]));
            l.v171 = ((l.v169 as i64) as i128);
            return Some(if (((l.v157 as i64).wrapping_add(0_i64)) <= ((l.v169 as i64).wrapping_add(0_i64))) { 137 } else { 138 });
        }
        137 => {
            l.v171 = ((l.v157 as i64) as i128);
            return Some(138);
        }
        138 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v449 = ((((_mm_cmpge_sd(&[(l.v156 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v156 as i64), (l.v151 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            l.v450 = (((l.v151 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((l.v451 as i64), ((((_mm_and_pd(&[_mm_cmpge_sd(&[(l.v165 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v165 as i64), (l.v76 as i64)])]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            l.v452 = (((l.v76 as i64).wrapping_add(0_i64)) as f64);
            l.v453 = ((((_mm_and_pd(&[_mm_cmpge_sd(&[(l.v171 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v171 as i64), (l.v75 as i64)])]).wrapping_add(0_i64)) as u8) as i64) & 1_i64);
            l.v454 = (((l.v75 as i64).wrapping_add(0_i64)) as f64);
            l.v455 = l.v141;
            l.v456 = (((l.v440 as i64).wrapping_add(0_i64)) as f64);
            l.v172 = (0_i64 as i8);
            l.v173 = 0_i64;
            l.v4 = ((l.v393 as i64) as i128);
            l.v3 = ((l.v420 as i64) as i128);
            l.v32 = ((l.v403 as i64) as f64);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v42 = ((l.v431 as i64) as i128);
            return Some(139);
        }
        139 => {
            l.v174 = (l.v170.wrapping_add((2_i64.wrapping_mul(l.v173))));
            return Some(140);
        }
        140 => {
            return Some(if true { 141 } else { 148 });
        }
        141 => {
            l.v173 = (l.v173 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v174 == 1_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(148);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v174 = (l.v174 as i64).wrapping_add(2_i64);
            return Some(if (l.v173 == 4_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(153);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(140);
        }
        148 => {
            l.v175 = ((l.v174.wrapping_add(1_i64)) as f64);
            return Some(if (((l.v175 as i64) != ((0.0_f64).to_bits() as i64)) && (((if (((l.v53 as i64).wrapping_add(0_i64)) <= (l.v175 as i64)) { 1_i64 } else { 0_i64 }) & (l.v172 as i64)) == 0_i64)) { 149 } else { 150 });
        }
        149 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v174.wrapping_add(1_i64)));
            l.v172 = (1_i64 as i8);
            return Some(150);
        }
        150 => {
            return Some(if (l.v173 != 4_i64) { 139 } else { 151 });
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v31 = ((l.v416 as i64) as u64);
            l.v39 = l.v170;
            l.v23 = 1_i64;
            return Some(if (((l.v172 as i64) & 1_i64) != 0_i64) { 154 } else { 156 });
        }
        154 => {
            l.v137 = (1_i64 as i8);
            l.v136 = (2_i64 as i8);
            return Some(325);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v203 = (_mm_unpacklo_pd(&[(l.v42 as i64), (l.v441 as i64)]) as i128);
            l.v204 = ((l.v408 as i64) as i128);
            let _ = (((l.v204 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v205 = ((((l.v408 as i64).wrapping_add(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            l.v206 = (_mm_mul_pd(&[_mm_sub_pd(&[_mm_sub_pd(&[(l.v41 as i64), (l.v203 as i64)]), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v207 = (_mm_mul_pd(&[_mm_sub_pd(&[_mm_add_pd(&[(l.v203 as i64), (l.v41 as i64)]), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v208 = (_mm_cmpunord_pd(&[(l.v206 as i64), (l.v207 as i64)]) as i128);
            l.v209 = (_mm_or_pd(&[_mm_and_pd(&[(l.v208 as i64), 0_i64]), _mm_andn_pd(&[(l.v208 as i64), _mm_min_pd(&[(l.v206 as i64), (l.v207 as i64)])])]) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), fmin(&[((l.v204 as i64).wrapping_add(0_i64)), (l.v205 as i64)]));
            l.v210 = (fmax(&[(l.v209 as i64), _mm_shuffle_epi32(&[(l.v209 as i64), 238_i64])]) as f64);
            return Some(if ((l.v210 as i64) > ((l.v53 as i64).wrapping_add(0_i64))) { 158 } else { 159 });
        }
        158 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v210 as i64));
            return Some(159);
        }
        159 => {
            return Some(if (((l.v206 as i64).wrapping_add(0_i64)) <= ((l.v207 as i64).wrapping_add(0_i64))) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part4(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        160 => {
            l.v211 = ((l.v207 as i64) as i128);
            l.v215 = (_mm_extract_epi16(&[(l.v208 as i64), 4_i64]) as i8);
            l.v213 = ((l.v40 as i64) as i128);
            return Some(if (((l.v215 as i64) & 1_i64) != 0_i64) { 161 } else { 166 });
        }
        161 => {
            return Some(162);
        }
        162 => {
            let _ = (((l.v204 as i64).wrapping_add(0_i64)), fmax(&[((l.v204 as i64).wrapping_add(0_i64)), (l.v205 as i64)]));
            l.v216 = ((l.v213 as i64) as i128);
            return Some(if (((l.v204 as i64).wrapping_add(0_i64)) <= ((l.v213 as i64).wrapping_add(0_i64))) { 163 } else { 164 });
        }
        163 => {
            l.v216 = ((l.v204 as i64) as i128);
            return Some(164);
        }
        164 => {
            l.v137 = (_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpge_sd(&[(l.v216 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v216 as i64), (l.v53 as i64)])])]) as i8);
            l.v136 = (l.v24 as i8);
            return Some(321);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(171);
        }
        167 => {
            l.v211 = ((l.v206 as i64) as i128);
            l.v212 = (_mm_extract_epi16(&[(l.v208 as i64), 4_i64]) as i8);
            l.v213 = ((l.v40 as i64) as i128);
            return Some(if (((l.v212 as i64) & 1_i64) != 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(162);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v214 = (_mm_unpackhi_pd(&[(l.v206 as i64), (l.v206 as i64)]) as i128);
            let _ = (((l.v214 as i64).wrapping_add(0_i64)), fmax(&[((l.v214 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v207 as i64), (l.v207 as i64)]).wrapping_add(0_i64))]));
            l.v213 = ((l.v211 as i64) as i128);
            return Some(if (((l.v214 as i64).wrapping_add(0_i64)) <= ((l.v211 as i64).wrapping_add(0_i64))) { 172 } else { 173 });
        }
        172 => {
            l.v213 = ((l.v214 as i64) as i128);
            return Some(173);
        }
        173 => {
            return Some(162);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if (l.v24 == 1_i64) { 176 } else { 271 });
        }
        176 => {
            return Some(if ((l.v31 as i64) == 1_i64) { 177 } else { 215 });
        }
        177 => {
            l.v419 = ((l.v3 as i64) as i128);
            l.v87 = ((l.v408 as i64) as i128);
            let _ = (((l.v87 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v88 = ((((l.v408 as i64).wrapping_add(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            l.v89 = (_mm_unpacklo_pd(&[(l.v42 as i64), (l.v441 as i64)]) as i128);
            l.v90 = (_mm_sub_pd(&[(l.v41 as i64), (l.v89 as i64)]) as i128);
            l.v91 = (_mm_add_pd(&[(l.v89 as i64), (l.v41 as i64)]) as i128);
            l.v92 = (_mm_mul_pd(&[_mm_sub_pd(&[(l.v90 as i64), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v93 = (_mm_mul_pd(&[_mm_sub_pd(&[(l.v91 as i64), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v94 = (_mm_cmpunord_pd(&[(l.v92 as i64), (l.v93 as i64)]) as i128);
            l.v95 = (_mm_or_pd(&[_mm_and_pd(&[(l.v94 as i64), 0_i64]), _mm_andn_pd(&[(l.v94 as i64), _mm_min_pd(&[(l.v92 as i64), (l.v93 as i64)])])]) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), fmin(&[((l.v87 as i64).wrapping_add(0_i64)), (l.v88 as i64)]));
            l.v96 = (fmax(&[(l.v95 as i64), _mm_shuffle_epi32(&[(l.v95 as i64), 238_i64])]) as f64);
            return Some(if ((l.v96 as i64) > ((l.v53 as i64).wrapping_add(0_i64))) { 178 } else { 179 });
        }
        178 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v96 as i64));
            return Some(179);
        }
        179 => {
            return Some(if (((l.v92 as i64).wrapping_add(0_i64)) <= ((l.v93 as i64).wrapping_add(0_i64))) { 180 } else { 207 });
        }
        180 => {
            l.v97 = ((l.v93 as i64) as i128);
            l.v256 = (_mm_extract_epi16(&[(l.v94 as i64), 4_i64]) as i8);
            l.v99 = ((l.v40 as i64) as i128);
            return Some(if (((l.v256 as i64) & 1_i64) != 0_i64) { 181 } else { 206 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v395 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v87 as i64).wrapping_add(0_i64)), fmax(&[((l.v87 as i64).wrapping_add(0_i64)), (l.v88 as i64)]));
            l.v257 = ((l.v99 as i64) as i128);
            return Some(if (((l.v87 as i64).wrapping_add(0_i64)) <= ((l.v99 as i64).wrapping_add(0_i64))) { 183 } else { 184 });
        }
        183 => {
            l.v257 = ((l.v87 as i64) as i128);
            return Some(184);
        }
        184 => {
            l.v259 = ((l.v431 as i64) as i128);
            let _ = (((l.v259 as i64).wrapping_add(0_i64)), (((l.v259 as i64).wrapping_add(0_i64)).wrapping_add(((l.v259 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v258 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            l.v260 = (_mm_unpackhi_pd(&[(l.v90 as i64), (l.v90 as i64)]) as i128);
            l.v261 = (_mm_unpackhi_pd(&[(l.v91 as i64), (l.v91 as i64)]) as i128);
            let _ = (((l.v258 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v259 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v259 as i64).wrapping_add(0_i64)), ((((l.v259 as i64).wrapping_add(0_i64)).wrapping_add((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v260 as i64).wrapping_add(0_i64)), ((((l.v260 as i64).wrapping_add(0_i64)).wrapping_add((((0.0001_f64).to_bits() as i64).wrapping_sub(((l.v33 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), ((((l.v261 as i64).wrapping_add(0_i64)).wrapping_add((((-0.0001_f64).to_bits() as i64).wrapping_sub(((l.v33 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            l.v262 = ((_mm_cmpunord_sd(&[(l.v258 as i64), (l.v259 as i64)]).wrapping_add(0_i64)) as f64);
            l.v263 = ((_mm_cmpunord_sd(&[(l.v260 as i64), (l.v261 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v264 as i64), (((l.v263 as i64) & 9221120237041090560_i64) | ((!(l.v263 as i64)) & fmin(&[((l.v260 as i64).wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(0_i64))]))));
            l.v265 = ((l.v408 as i64) as i128);
            let _ = (((l.v265 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v266 = (((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add(((l.v408 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            let _ = (((l.v267 as i64).wrapping_add(0_i64)), fmin(&[((l.v265 as i64).wrapping_add(0_i64)), (l.v266 as i64)]));
            l.v268 = (fmax(&[(((l.v262 as i64) & 9221120237041090560_i64) | ((!(l.v262 as i64)) & fmin(&[((l.v258 as i64).wrapping_add(0_i64)), ((l.v259 as i64).wrapping_add(0_i64))]))), (l.v264 as i64)]) as f64);
            return Some(if ((l.v268 as i64) > ((l.v267 as i64).wrapping_add(0_i64))) { 185 } else { 186 });
        }
        185 => {
            let _ = (((l.v267 as i64).wrapping_add(0_i64)), (l.v268 as i64));
            return Some(186);
        }
        186 => {
            l.v269 = ((l.v258 as i64) as i128);
            return Some(if (((l.v258 as i64).wrapping_add(0_i64)) <= ((l.v259 as i64).wrapping_add(0_i64))) { 187 } else { 188 });
        }
        187 => {
            l.v269 = ((l.v259 as i64) as i128);
            return Some(188);
        }
        188 => {
            let _ = (((l.v270 as i64).wrapping_add(1_i64)), ((l.v260 as i64).wrapping_add(1_i64)));
            let _ = (((l.v270 as i64).wrapping_add(0_i64)), fmax(&[((l.v260 as i64).wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(0_i64))]));
            l.v271 = ((l.v269 as i64) as i128);
            return Some(if (((l.v270 as i64).wrapping_add(0_i64)) <= ((l.v269 as i64).wrapping_add(0_i64))) { 189 } else { 190 });
        }
        189 => {
            l.v271 = ((l.v270 as i64) as i128);
            return Some(190);
        }
        190 => {
            let _ = (((l.v265 as i64).wrapping_add(0_i64)), fmax(&[((l.v265 as i64).wrapping_add(0_i64)), (l.v266 as i64)]));
            l.v272 = ((l.v271 as i64) as i128);
            return Some(if (((l.v265 as i64).wrapping_add(0_i64)) <= ((l.v271 as i64).wrapping_add(0_i64))) { 191 } else { 192 });
        }
        191 => {
            l.v272 = ((l.v265 as i64) as i128);
            return Some(192);
        }
        192 => {
            let _ = (((l.v274 as i64).wrapping_add(1_i64)), ((l.v431 as i64).wrapping_add(1_i64)));
            let _ = (((l.v273 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            l.v435 = ((l.v41 as i64) as i128);
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v274 as i64).wrapping_add(0_i64)), (((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v275 = ((_mm_cmpunord_sd(&[(l.v273 as i64), (l.v274 as i64)]).wrapping_add(0_i64)) as f64);
            l.v276 = ((l.v408 as i64) as i128);
            let _ = (((l.v276 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_add((l.v411 as i64))).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))));
            l.v277 = ((((l.v411 as i64).wrapping_add(((l.v411 as i64).wrapping_add(((l.v408 as i64).wrapping_sub((l.v403 as i64))))))).wrapping_mul((l.xa as i64))) as f64);
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), fmin(&[((l.v276 as i64).wrapping_add(0_i64)), (l.v277 as i64)]));
            l.v279 = (fmax(&[(((l.v275 as i64) & 9221120237041090560_i64) | ((!(l.v275 as i64)) & fmin(&[((l.v273 as i64).wrapping_add(0_i64)), ((l.v274 as i64).wrapping_add(0_i64))]))), (l.v264 as i64)]) as f64);
            return Some(if ((l.v279 as i64) > ((l.v278 as i64).wrapping_add(0_i64))) { 193 } else { 194 });
        }
        193 => {
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), (l.v279 as i64));
            return Some(194);
        }
        194 => {
            l.v280 = ((l.v273 as i64) as i128);
            return Some(if (((l.v273 as i64).wrapping_add(0_i64)) <= ((l.v274 as i64).wrapping_add(0_i64))) { 195 } else { 196 });
        }
        195 => {
            l.v280 = ((l.v274 as i64) as i128);
            return Some(196);
        }
        196 => {
            l.v41 = ((l.v435 as i64) as i128);
            let _ = (((l.v260 as i64).wrapping_add(0_i64)), fmax(&[((l.v260 as i64).wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(0_i64))]));
            l.v281 = ((l.v280 as i64) as i128);
            return Some(if (((l.v260 as i64).wrapping_add(0_i64)) <= ((l.v280 as i64).wrapping_add(0_i64))) { 197 } else { 198 });
        }
        197 => {
            l.v281 = ((l.v260 as i64) as i128);
            return Some(198);
        }
        198 => {
            l.v32 = ((l.v403 as i64) as f64);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v276 as i64).wrapping_add(0_i64)), fmax(&[((l.v276 as i64).wrapping_add(0_i64)), (l.v277 as i64)]));
            l.v282 = ((l.v281 as i64) as i128);
            return Some(if (((l.v276 as i64).wrapping_add(0_i64)) <= ((l.v281 as i64).wrapping_add(0_i64))) { 199 } else { 200 });
        }
        199 => {
            l.v282 = ((l.v276 as i64) as i128);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part5(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        200 => {
            let _ = (((l.v283 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v24 = _mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmplt_sd(&[(l.v257 as i64), 0_i64]), _mm_cmplt_sd(&[(l.v257 as i64), (l.v53 as i64)])])]);
            l.v24 = (((((l.v24 as i64) >> 8) << 8) | (((l.v24 ^ 1_i64) as u8) as i64)));
            l.v136 = (1_i64 as i8);
            l.v137 = (1_i64 as i8);
            l.v4 = ((l.v395 as i64) as i128);
            l.v3 = ((l.v419 as i64) as i128);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v42 = ((l.v431 as i64) as i128);
            return Some(if ((l.v24 & (if (((l.v53 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) == 0_i64) { 201 } else { 204 });
        }
        201 => {
            l.v24 = _mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmplt_sd(&[(l.v272 as i64), (l.v283 as i64)]), _mm_cmplt_sd(&[(l.v272 as i64), (l.v267 as i64)])])]);
            l.v24 = (((((l.v24 as i64) >> 8) << 8) | (((l.v24 ^ 1_i64) as u8) as i64)));
            l.v136 = (1_i64 as i8);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v267 as i64).wrapping_add(0_i64)));
            l.v137 = (1_i64 as i8);
            return Some(if ((l.v24 & (if (((l.v267 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) == 0_i64) { 202 } else { 203 });
        }
        202 => {
            l.v137 = (_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpge_sd(&[(l.v282 as i64), (l.v283 as i64)]), _mm_cmpge_sd(&[(l.v282 as i64), (l.v278 as i64)])])]) as i8);
            l.v136 = (1_i64 as i8);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(325);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(211);
        }
        207 => {
            l.v97 = ((l.v92 as i64) as i128);
            l.v98 = (_mm_extract_epi16(&[(l.v94 as i64), 4_i64]) as i8);
            l.v99 = ((l.v40 as i64) as i128);
            return Some(if (((l.v98 as i64) & 1_i64) != 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(182);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v100 = (_mm_unpackhi_pd(&[(l.v92 as i64), (l.v92 as i64)]) as i128);
            let _ = (((l.v100 as i64).wrapping_add(0_i64)), fmax(&[((l.v100 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v93 as i64), (l.v93 as i64)]).wrapping_add(0_i64))]));
            l.v99 = ((l.v97 as i64) as i128);
            return Some(if (((l.v100 as i64).wrapping_add(0_i64)) <= ((l.v97 as i64).wrapping_add(0_i64))) { 212 } else { 213 });
        }
        212 => {
            l.v99 = ((l.v100 as i64) as i128);
            return Some(213);
        }
        213 => {
            return Some(182);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(if ((l.v31 as i64) == 2_i64) { 216 } else { 269 });
        }
        216 => {
            l.v418 = ((l.v3 as i64) as i128);
            l.v392 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v42 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v34 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v59 = (_mm_unpackhi_pd(&[(l.v41 as i64), (l.v41 as i64)]) as i128);
            let _ = (((l.v60 as i64).wrapping_add(1_i64)), ((-30.0_f64).to_bits() as i64));
            let _ = (((l.v60 as i64).wrapping_add(0_i64)), ((l.v441 as i64).wrapping_add(0_i64)));
            l.v61 = (_mm_mul_pd(&[_mm_sub_pd(&[_mm_sub_pd(&[(l.v59 as i64), (l.v60 as i64)]), (l.v466 as i64)]), (l.v442 as i64)]) as i128);
            l.v62 = (_mm_unpackhi_pd(&[(l.v61 as i64), (l.v61 as i64)]) as i128);
            l.v63 = (_mm_cmpunord_sd(&[(l.v58 as i64), (l.v58 as i64)]) as i128);
            l.v64 = (_mm_or_pd(&[_mm_and_pd(&[(l.v63 as i64), 0_i64]), _mm_andn_pd(&[(l.v63 as i64), (l.v58 as i64)])]) as i128);
            l.v65 = ((_mm_cmpunord_sd(&[(l.v61 as i64), (l.v62 as i64)]).wrapping_add(0_i64)) as f64);
            l.v68 = ((l.v408 as i64) as i128);
            l.v67 = ((l.v408 as i64) as i128);
            let _ = ((l.v66 as i64), (((l.v65 as i64) & 9221120237041090560_i64) | ((!(l.v65 as i64)) & fmin(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))]))));
            let _ = (((l.v67 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_add(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v69 = (fmin(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]) as f64);
            l.v70 = (fmax(&[((l.v64 as i64).wrapping_add(0_i64)), (l.v66 as i64)]) as f64);
            return Some(if ((l.v70 as i64) <= (l.v69 as i64)) { 217 } else { 218 });
        }
        217 => {
            l.v432 = ((l.v69 as i64) as f64);
            return Some(219);
        }
        218 => {
            l.v432 = ((l.v70 as i64) as f64);
            return Some(219);
        }
        219 => {
            let _ = (((l.v101 as i64).wrapping_add(1_i64)), ((l.v61 as i64).wrapping_add(1_i64)));
            let _ = (((l.v101 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))]));
            l.v102 = ((l.v64 as i64) as i128);
            return Some(if (((l.v101 as i64).wrapping_add(0_i64)) <= ((l.v64 as i64).wrapping_add(0_i64))) { 220 } else { 221 });
        }
        220 => {
            l.v102 = ((l.v101 as i64) as i128);
            return Some(221);
        }
        221 => {
            let _ = (((l.v103 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), fmax(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]));
            l.v104 = ((l.v102 as i64) as i128);
            return Some(if (((l.v103 as i64).wrapping_add(0_i64)) <= ((l.v102 as i64).wrapping_add(0_i64))) { 222 } else { 223 });
        }
        222 => {
            l.v104 = ((l.v103 as i64) as i128);
            return Some(223);
        }
        223 => {
            l.v465 = ((l.v104 as i64) as i128);
            let _ = (((l.v105 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            let _ = (((l.v105 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_add((((l.v431 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v106 = (_mm_cmpunord_sd(&[(l.v105 as i64), (l.v105 as i64)]) as i128);
            l.v107 = (_mm_or_pd(&[_mm_and_pd(&[(l.v106 as i64), 0_i64]), _mm_andn_pd(&[(l.v106 as i64), (l.v105 as i64)])]) as i128);
            l.v108 = (fmin(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]) as f64);
            l.v109 = (fmax(&[((l.v107 as i64).wrapping_add(0_i64)), (l.v66 as i64)]) as f64);
            return Some(if ((l.v109 as i64) <= (l.v108 as i64)) { 224 } else { 225 });
        }
        224 => {
            l.v425 = ((l.v108 as i64) as f64);
            return Some(226);
        }
        225 => {
            l.v425 = ((l.v109 as i64) as f64);
            return Some(226);
        }
        226 => {
            let _ = (((l.v110 as i64).wrapping_add(1_i64)), ((l.v61 as i64).wrapping_add(1_i64)));
            let _ = (((l.v110 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))]));
            l.v111 = ((l.v107 as i64) as i128);
            return Some(if (((l.v110 as i64).wrapping_add(0_i64)) <= ((l.v107 as i64).wrapping_add(0_i64))) { 227 } else { 228 });
        }
        227 => {
            l.v111 = ((l.v110 as i64) as i128);
            return Some(228);
        }
        228 => {
            let _ = (((l.v112 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v112 as i64).wrapping_add(0_i64)), fmax(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]));
            l.v53 = ((l.v111 as i64) as i128);
            return Some(if (((l.v112 as i64).wrapping_add(0_i64)) <= ((l.v111 as i64).wrapping_add(0_i64))) { 229 } else { 230 });
        }
        229 => {
            l.v53 = ((l.v112 as i64) as i128);
            return Some(230);
        }
        230 => {
            l.v113 = ((_mm_cmpunord_sd(&[(l.v58 as i64), (l.v105 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v114 as i64), (((l.v113 as i64) & 9221120237041090560_i64) | ((!(l.v113 as i64)) & fmin(&[((l.v58 as i64).wrapping_add(0_i64)), ((l.v105 as i64).wrapping_add(0_i64))]))));
            l.v115 = (fmax(&[(l.v114 as i64), (l.v66 as i64)]) as f64);
            return Some(if ((l.v115 as i64) <= ((l.v67 as i64).wrapping_add(0_i64))) { 231 } else { 232 });
        }
        231 => {
            let _ = (((l.v440 as i64).wrapping_add(0_i64)), ((l.v67 as i64).wrapping_add(0_i64)));
            return Some(233);
        }
        232 => {
            let _ = (((l.v440 as i64).wrapping_add(0_i64)), (l.v115 as i64));
            return Some(233);
        }
        233 => {
            l.v116 = ((l.v58 as i64) as i128);
            return Some(if (((l.v58 as i64).wrapping_add(0_i64)) <= ((l.v105 as i64).wrapping_add(0_i64))) { 234 } else { 235 });
        }
        234 => {
            l.v116 = ((l.v105 as i64) as i128);
            return Some(235);
        }
        235 => {
            let _ = (((l.v116 as i64).wrapping_add(0_i64)), fmin(&[((l.v116 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))])]));
            l.v117 = ((l.v116 as i64) as i128);
            return Some(if (((l.v67 as i64).wrapping_add(0_i64)) <= ((l.v116 as i64).wrapping_add(0_i64))) { 236 } else { 237 });
        }
        236 => {
            l.v117 = ((l.v67 as i64) as i128);
            return Some(237);
        }
        237 => {
            l.v118 = (((l.v68 as i64).wrapping_add(0_i64)) as f64);
            l.v119 = (fmax(&[(l.v114 as i64), (l.v66 as i64)]) as f64);
            return Some(if ((l.v119 as i64) > ((l.v68 as i64).wrapping_add(0_i64))) { 238 } else { 239 });
        }
        238 => {
            l.v118 = ((l.v119 as i64) as f64);
            return Some(239);
        }
        239 => {
            l.v459 = ((l.v118 as i64) as f64);
            l.v120 = ((l.v58 as i64) as i128);
            return Some(if (((l.v58 as i64).wrapping_add(0_i64)) <= ((l.v105 as i64).wrapping_add(0_i64))) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part6(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        240 => {
            l.v120 = ((l.v105 as i64) as i128);
            return Some(241);
        }
        241 => {
            let _ = (((l.v120 as i64).wrapping_add(0_i64)), fmin(&[((l.v120 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))])]));
            l.v121 = ((l.v120 as i64) as i128);
            return Some(if (((l.v68 as i64).wrapping_add(0_i64)) <= ((l.v120 as i64).wrapping_add(0_i64))) { 242 } else { 243 });
        }
        242 => {
            l.v121 = ((l.v68 as i64) as i128);
            return Some(243);
        }
        243 => {
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), ((((l.v59 as i64).wrapping_add(0_i64)).wrapping_add((((l.v441 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v399 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            l.v122 = ((_mm_cmpunord_sd(&[(l.v61 as i64), (l.v59 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), fmin(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]));
            l.v124 = (fmax(&[(l.v114 as i64), (((l.v122 as i64) & 9221120237041090560_i64) | ((!(l.v122 as i64)) & fmin(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v59 as i64).wrapping_add(0_i64))])))]) as f64);
            return Some(if ((l.v124 as i64) > ((l.v123 as i64).wrapping_add(0_i64))) { 244 } else { 245 });
        }
        244 => {
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (l.v124 as i64));
            return Some(245);
        }
        245 => {
            l.v32 = ((l.v403 as i64) as f64);
            l.v125 = ((l.v58 as i64) as i128);
            return Some(if (((l.v58 as i64).wrapping_add(0_i64)) <= ((l.v105 as i64).wrapping_add(0_i64))) { 246 } else { 247 });
        }
        246 => {
            l.v125 = ((l.v105 as i64) as i128);
            return Some(247);
        }
        247 => {
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), fmax(&[((l.v61 as i64).wrapping_add(0_i64)), ((l.v59 as i64).wrapping_add(0_i64))]));
            l.v126 = ((l.v125 as i64) as i128);
            return Some(if (((l.v61 as i64).wrapping_add(0_i64)) <= ((l.v125 as i64).wrapping_add(0_i64))) { 248 } else { 249 });
        }
        248 => {
            l.v126 = ((l.v61 as i64) as i128);
            return Some(249);
        }
        249 => {
            l.v127 = l.v39;
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v67 as i64).wrapping_add(0_i64)), fmax(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]));
            l.v128 = ((l.v126 as i64) as i128);
            return Some(if (((l.v67 as i64).wrapping_add(0_i64)) <= ((l.v126 as i64).wrapping_add(0_i64))) { 250 } else { 251 });
        }
        250 => {
            l.v128 = ((l.v67 as i64) as i128);
            return Some(251);
        }
        251 => {
            let _ = ((l.v129 as i64), ((((_mm_cmpge_sd(&[(l.v53 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v53 as i64), (l.v425 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64)));
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v440 as i64).wrapping_add(0_i64)));
            l.v130 = ((((_mm_cmpge_sd(&[(l.v117 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v117 as i64), ((l.v440 as i64).wrapping_add(0_i64))]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), (l.v459 as i64));
            l.v449 = ((((_mm_cmpge_sd(&[(l.v465 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v465 as i64), (l.v432 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            l.v450 = ((l.v432 as i64) as f64);
            l.v451 = ((l.v129 as i64) as f64);
            l.v452 = ((l.v425 as i64) as f64);
            l.v453 = l.v130;
            l.v454 = (((l.v440 as i64).wrapping_add(0_i64)) as f64);
            l.v455 = ((((_mm_and_pd(&[_mm_cmpge_sd(&[(l.v121 as i64), 0_i64]), _mm_cmpge_sd(&[(l.v121 as i64), (l.v131 as i64)])]).wrapping_add(0_i64)) as u8) as i64) & 1_i64);
            l.v456 = ((l.v459 as i64) as f64);
            l.v457 = ((((_mm_cmpge_sd(&[(l.v128 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & ((((_mm_cmpge_sd(&[(l.v128 as i64), (l.v123 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64));
            l.v458 = (((l.v123 as i64).wrapping_add(0_i64)) as f64);
            l.v132 = (0_i64 as i8);
            l.v133 = 0_i64;
            l.v4 = ((l.v392 as i64) as i128);
            l.v3 = ((l.v418 as i64) as i128);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v42 = ((l.v431 as i64) as i128);
            return Some(252);
        }
        252 => {
            l.v134 = (l.v127.wrapping_add((2_i64.wrapping_mul(l.v133))));
            return Some(253);
        }
        253 => {
            return Some(if true { 254 } else { 261 });
        }
        254 => {
            l.v133 = (l.v133 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v134 == 1_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(261);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v134 = (l.v134 as i64).wrapping_add(2_i64);
            return Some(if (l.v133 == 5_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(265);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(253);
        }
        261 => {
            l.v135 = ((l.v134.wrapping_add(1_i64)) as f64);
            return Some(if (((l.v135 as i64) != ((0.0_f64).to_bits() as i64)) && (((if (((l.v53 as i64).wrapping_add(0_i64)) <= (l.v135 as i64)) { 1_i64 } else { 0_i64 }) & (l.v132 as i64)) == 0_i64)) { 262 } else { 263 });
        }
        262 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v134.wrapping_add(1_i64)));
            l.v132 = (1_i64 as i8);
            return Some(263);
        }
        263 => {
            return Some(if (l.v133 != 5_i64) { 252 } else { 264 });
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v136 = (1_i64 as i8);
            l.v137 = (1_i64 as i8);
            l.v27 = ((if (((l.v132 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v31 = ((l.v416 as i64) as u64);
            l.v39 = l.v127;
            l.v23 = 1_i64;
            return Some(if (!((l.v27 as i64) != 0_i64)) { 266 } else { 268 });
        }
        266 => {
            return Some(325);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(157);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if ((l.v24 != 0_i64) || ((l.v31 as i64) != 0_i64)) { 272 } else { 274 });
        }
        272 => {
            return Some(157);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v417 = ((l.v3 as i64) as i128);
            l.v43 = ((l.v42 as i64) as i128);
            l.v44 = ((l.v408 as i64) as i128);
            let _ = (((l.v44 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v45 = ((((l.v408 as i64).wrapping_add(((l.v411 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            l.v46 = (_mm_unpacklo_pd(&[(l.v43 as i64), (l.v441 as i64)]) as i128);
            l.v47 = (_mm_sub_pd(&[(l.v41 as i64), (l.v46 as i64)]) as i128);
            l.v48 = (_mm_add_pd(&[(l.v46 as i64), (l.v41 as i64)]) as i128);
            l.v49 = (_mm_mul_pd(&[_mm_sub_pd(&[(l.v47 as i64), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v50 = (_mm_mul_pd(&[_mm_sub_pd(&[(l.v48 as i64), (l.v38 as i64)]), (l.v437 as i64)]) as i128);
            l.v51 = (_mm_cmpunord_pd(&[(l.v49 as i64), (l.v50 as i64)]) as i128);
            l.v52 = (_mm_or_pd(&[_mm_and_pd(&[(l.v51 as i64), 0_i64]), _mm_andn_pd(&[(l.v51 as i64), _mm_min_pd(&[(l.v49 as i64), (l.v50 as i64)])])]) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), fmin(&[((l.v44 as i64).wrapping_add(0_i64)), (l.v45 as i64)]));
            l.v54 = (fmax(&[(l.v52 as i64), _mm_shuffle_epi32(&[(l.v52 as i64), 238_i64])]) as f64);
            return Some(if ((l.v54 as i64) > ((l.v53 as i64).wrapping_add(0_i64))) { 275 } else { 276 });
        }
        275 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v54 as i64));
            return Some(276);
        }
        276 => {
            return Some(if (((l.v49 as i64).wrapping_add(0_i64)) <= ((l.v50 as i64).wrapping_add(0_i64))) { 277 } else { 281 });
        }
        277 => {
            l.v55 = ((l.v50 as i64) as i128);
            l.v217 = (_mm_extract_epi16(&[(l.v51 as i64), 4_i64]) as i8);
            l.v57 = ((l.v40 as i64) as i128);
            return Some(if (((l.v217 as i64) & 1_i64) != 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(288);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part7(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        280 => {
            return Some(285);
        }
        281 => {
            l.v55 = ((l.v49 as i64) as i128);
            l.v56 = (_mm_extract_epi16(&[(l.v51 as i64), 4_i64]) as i8);
            l.v57 = ((l.v40 as i64) as i128);
            return Some(if (((l.v56 as i64) & 1_i64) != 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(288);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v86 = (_mm_unpackhi_pd(&[(l.v49 as i64), (l.v49 as i64)]) as i128);
            let _ = (((l.v86 as i64).wrapping_add(0_i64)), fmax(&[((l.v86 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v50 as i64), (l.v50 as i64)]).wrapping_add(0_i64))]));
            l.v57 = ((l.v55 as i64) as i128);
            return Some(if (((l.v86 as i64).wrapping_add(0_i64)) <= ((l.v55 as i64).wrapping_add(0_i64))) { 286 } else { 287 });
        }
        286 => {
            l.v57 = ((l.v86 as i64) as i128);
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v426 = ((l.v38 as i64) as i128);
            let _ = (((l.v44 as i64).wrapping_add(0_i64)), fmax(&[((l.v44 as i64).wrapping_add(0_i64)), (l.v45 as i64)]));
            l.v218 = ((l.v57 as i64) as i128);
            return Some(if (((l.v44 as i64).wrapping_add(0_i64)) <= ((l.v57 as i64).wrapping_add(0_i64))) { 289 } else { 290 });
        }
        289 => {
            l.v218 = ((l.v44 as i64) as i128);
            return Some(290);
        }
        290 => {
            l.v219 = ((l.v40 as i64) as i128);
            l.v222 = ((l.v431 as i64) as i128);
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), (((l.v222 as i64).wrapping_add(0_i64)).wrapping_add(((l.v222 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), ((l.v41 as i64).wrapping_add(1_i64)));
            l.v223 = (_mm_unpackhi_pd(&[(l.v47 as i64), (l.v47 as i64)]) as i128);
            l.v220 = ((l.v41 as i64) as i128);
            l.v224 = (_mm_unpackhi_pd(&[(l.v48 as i64), (l.v48 as i64)]) as i128);
            let _ = (((l.v221 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v222 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), ((((l.v222 as i64).wrapping_add(0_i64)).wrapping_add((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), ((((l.v223 as i64).wrapping_add(0_i64)).wrapping_add((((0.0001_f64).to_bits() as i64).wrapping_sub(((l.v33 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v224 as i64).wrapping_add(0_i64)), ((((l.v224 as i64).wrapping_add(0_i64)).wrapping_add((((-0.0001_f64).to_bits() as i64).wrapping_sub(((l.v33 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            l.v225 = ((_mm_cmpunord_sd(&[(l.v221 as i64), (l.v222 as i64)]).wrapping_add(0_i64)) as f64);
            l.v226 = ((_mm_cmpunord_sd(&[(l.v223 as i64), (l.v224 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v227 as i64), (((l.v226 as i64) & 9221120237041090560_i64) | ((!(l.v226 as i64)) & fmin(&[((l.v223 as i64).wrapping_add(0_i64)), ((l.v224 as i64).wrapping_add(0_i64))]))));
            l.v228 = ((l.v408 as i64) as i128);
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))));
            l.v229 = (((((l.v411 as i64).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add(((l.v408 as i64).wrapping_sub((l.v32 as i64))))).wrapping_mul((l.xa as i64))) as f64);
            l.v230 = (fmin(&[((l.v228 as i64).wrapping_add(0_i64)), (l.v229 as i64)]) as f64);
            l.v231 = (fmax(&[(((l.v225 as i64) & 9221120237041090560_i64) | ((!(l.v225 as i64)) & fmin(&[((l.v221 as i64).wrapping_add(0_i64)), ((l.v222 as i64).wrapping_add(0_i64))]))), (l.v227 as i64)]) as f64);
            return Some(if ((l.v231 as i64) > (l.v230 as i64)) { 291 } else { 292 });
        }
        291 => {
            l.v230 = ((l.v231 as i64) as f64);
            return Some(292);
        }
        292 => {
            l.v434 = ((l.v230 as i64) as f64);
            l.v232 = ((l.v221 as i64) as i128);
            return Some(if (((l.v221 as i64).wrapping_add(0_i64)) <= ((l.v222 as i64).wrapping_add(0_i64))) { 293 } else { 294 });
        }
        293 => {
            l.v232 = ((l.v222 as i64) as i128);
            return Some(294);
        }
        294 => {
            let _ = (((l.v233 as i64).wrapping_add(1_i64)), ((l.v223 as i64).wrapping_add(1_i64)));
            let _ = (((l.v233 as i64).wrapping_add(0_i64)), fmax(&[((l.v223 as i64).wrapping_add(0_i64)), ((l.v224 as i64).wrapping_add(0_i64))]));
            l.v234 = ((l.v232 as i64) as i128);
            return Some(if (((l.v233 as i64).wrapping_add(0_i64)) <= ((l.v232 as i64).wrapping_add(0_i64))) { 295 } else { 296 });
        }
        295 => {
            l.v234 = ((l.v233 as i64) as i128);
            return Some(296);
        }
        296 => {
            l.v394 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v235 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v235 as i64).wrapping_add(0_i64)), fmax(&[((l.v228 as i64).wrapping_add(0_i64)), (l.v229 as i64)]));
            l.v236 = ((l.v234 as i64) as i128);
            return Some(if (((l.v235 as i64).wrapping_add(0_i64)) <= ((l.v234 as i64).wrapping_add(0_i64))) { 297 } else { 298 });
        }
        297 => {
            l.v236 = ((l.v235 as i64) as i128);
            return Some(298);
        }
        298 => {
            l.v440 = ((l.v236 as i64) as i128);
            let _ = (((l.v238 as i64).wrapping_add(1_i64)), ((l.v431 as i64).wrapping_add(1_i64)));
            l.v237 = (((l.v41 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v41 as i64).wrapping_add(0_i64)), ((((l.v41 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v238 as i64).wrapping_add(0_i64)), (((((l.v431 as i64).wrapping_add(0_i64)).wrapping_mul(((0.98_f64).to_bits() as i64))).wrapping_add(((l.v237 as i64).wrapping_sub(((l.v409 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v437 as i64).wrapping_add(0_i64)))));
            l.v239 = ((_mm_cmpunord_sd(&[(l.v41 as i64), (l.v238 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v240 as i64), (((l.v239 as i64) & 9221120237041090560_i64) | ((!(l.v239 as i64)) & fmin(&[((l.v41 as i64).wrapping_add(0_i64)), ((l.v238 as i64).wrapping_add(0_i64))]))));
            l.v241 = ((l.v408 as i64) as i128);
            let _ = (((l.v241 as i64).wrapping_add(0_i64)), (((l.v408 as i64).wrapping_sub((((l.v411 as i64).wrapping_add((l.v411 as i64))).wrapping_sub((l.v403 as i64))))).wrapping_mul((l.xa as i64))));
            l.v242 = ((((l.v411 as i64).wrapping_add(((l.v411 as i64).wrapping_add(((l.v408 as i64).wrapping_sub((l.v403 as i64))))))).wrapping_mul((l.xa as i64))) as f64);
            let _ = (((l.v236 as i64).wrapping_add(0_i64)), fmin(&[((l.v241 as i64).wrapping_add(0_i64)), (l.v242 as i64)]));
            l.v243 = (fmax(&[(l.v240 as i64), (l.v227 as i64)]) as f64);
            return Some(if ((l.v243 as i64) > ((l.v236 as i64).wrapping_add(0_i64))) { 299 } else { 300 });
        }
        299 => {
            let _ = (((l.v236 as i64).wrapping_add(0_i64)), (l.v243 as i64));
            return Some(300);
        }
        300 => {
            l.v244 = ((l.v41 as i64) as i128);
            return Some(if (((l.v41 as i64).wrapping_add(0_i64)) <= ((l.v238 as i64).wrapping_add(0_i64))) { 301 } else { 302 });
        }
        301 => {
            l.v244 = ((l.v238 as i64) as i128);
            return Some(302);
        }
        302 => {
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), fmax(&[((l.v223 as i64).wrapping_add(0_i64)), ((l.v224 as i64).wrapping_add(0_i64))]));
            l.v245 = ((l.v244 as i64) as i128);
            return Some(if (((l.v223 as i64).wrapping_add(0_i64)) <= ((l.v244 as i64).wrapping_add(0_i64))) { 303 } else { 304 });
        }
        303 => {
            l.v245 = ((l.v223 as i64) as i128);
            return Some(304);
        }
        304 => {
            let _ = (((l.v241 as i64).wrapping_add(0_i64)), fmax(&[((l.v241 as i64).wrapping_add(0_i64)), (l.v242 as i64)]));
            l.v246 = ((l.v245 as i64) as i128);
            return Some(if (((l.v241 as i64).wrapping_add(0_i64)) <= ((l.v245 as i64).wrapping_add(0_i64))) { 305 } else { 306 });
        }
        305 => {
            l.v246 = ((l.v241 as i64) as i128);
            return Some(306);
        }
        306 => {
            l.v248 = (_mm_unpackhi_pd(&[(l.v220 as i64), (l.v220 as i64)]) as i128);
            let _ = (((l.v247 as i64).wrapping_add(1_i64)), ((l.v248 as i64).wrapping_add(1_i64)));
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), ((((l.v248 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v441 as i64).wrapping_add(0_i64)).wrapping_mul(((1.5_f64).to_bits() as i64))).wrapping_sub(((l.v399 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v248 as i64).wrapping_add(0_i64)), ((((l.v248 as i64).wrapping_add(0_i64)).wrapping_add(((((l.v441 as i64).wrapping_add(0_i64)).wrapping_mul(((1.5_f64).to_bits() as i64))).wrapping_sub(((l.v399 as i64).wrapping_add(0_i64)))))).wrapping_mul(((l.v442 as i64).wrapping_add(0_i64)))));
            l.v249 = ((_mm_cmpunord_sd(&[(l.v247 as i64), (l.v248 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v250 as i64).wrapping_add(0_i64)), fmin(&[((l.v228 as i64).wrapping_add(0_i64)), (l.v229 as i64)]));
            l.v251 = (fmax(&[(l.v240 as i64), (((l.v249 as i64) & 9221120237041090560_i64) | ((!(l.v249 as i64)) & fmin(&[((l.v247 as i64).wrapping_add(0_i64)), ((l.v248 as i64).wrapping_add(0_i64))])))]) as f64);
            return Some(if ((l.v251 as i64) > ((l.v250 as i64).wrapping_add(0_i64))) { 307 } else { 308 });
        }
        307 => {
            let _ = (((l.v250 as i64).wrapping_add(0_i64)), (l.v251 as i64));
            return Some(308);
        }
        308 => {
            l.v32 = ((l.v403 as i64) as f64);
            l.v252 = ((l.v41 as i64) as i128);
            return Some(if (((l.v41 as i64).wrapping_add(0_i64)) <= ((l.v238 as i64).wrapping_add(0_i64))) { 309 } else { 310 });
        }
        309 => {
            l.v252 = ((l.v238 as i64) as i128);
            return Some(310);
        }
        310 => {
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), fmax(&[((l.v247 as i64).wrapping_add(0_i64)), ((l.v248 as i64).wrapping_add(0_i64))]));
            l.v253 = ((l.v252 as i64) as i128);
            return Some(if (((l.v247 as i64).wrapping_add(0_i64)) <= ((l.v252 as i64).wrapping_add(0_i64))) { 311 } else { 312 });
        }
        311 => {
            l.v253 = ((l.v247 as i64) as i128);
            return Some(312);
        }
        312 => {
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), fmax(&[((l.v228 as i64).wrapping_add(0_i64)), (l.v229 as i64)]));
            l.v254 = ((l.v253 as i64) as i128);
            return Some(if (((l.v228 as i64).wrapping_add(0_i64)) <= ((l.v253 as i64).wrapping_add(0_i64))) { 313 } else { 314 });
        }
        313 => {
            l.v254 = ((l.v228 as i64) as i128);
            return Some(314);
        }
        314 => {
            let _ = (((l.v255 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v24 = _mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmplt_sd(&[(l.v218 as i64), 0_i64]), _mm_cmplt_sd(&[(l.v218 as i64), (l.v53 as i64)])])]);
            l.v24 = (((((l.v24 as i64) >> 8) << 8) | (((l.v24 ^ 1_i64) as u8) as i64)));
            l.v137 = (1_i64 as i8);
            l.v4 = ((l.v394 as i64) as i128);
            l.v41 = ((l.v220 as i64) as i128);
            return Some(if ((l.v24 & (if (((l.v53 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) != 0_i64) { 315 } else { 316 });
        }
        315 => {
            l.v136 = (0_i64 as i8);
            l.v3 = ((l.v417 as i64) as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v42 = ((l.v431 as i64) as i128);
            l.v40 = ((l.v219 as i64) as i128);
            l.v38 = ((l.v426 as i64) as i128);
            return Some(324);
        }
        316 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (l.v434 as i64));
            l.v24 = _mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmplt_sd(&[(l.v440 as i64), (l.v255 as i64)]), _mm_cmplt_sd(&[(l.v440 as i64), (l.v434 as i64)])])]);
            l.v24 = (((((l.v24 as i64) >> 8) << 8) | (((l.v24 ^ 1_i64) as u8) as i64)));
            l.v3 = ((l.v417 as i64) as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), ((l.v399 as i64).wrapping_add(0_i64)));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v409 as i64).wrapping_add(0_i64)));
            l.v40 = ((l.v219 as i64) as i128);
            return Some(if ((l.v24 & (if ((l.v434 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) == 0_i64) { 317 } else { 323 });
        }
        317 => {
            l.v24 = _mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmplt_sd(&[(l.v246 as i64), (l.v255 as i64)]), _mm_cmplt_sd(&[(l.v246 as i64), (l.v236 as i64)])])]);
            l.v24 = (((((l.v24 as i64) >> 8) << 8) | (((l.v24 ^ 1_i64) as u8) as i64)));
            l.v38 = ((l.v426 as i64) as i128);
            return Some(if ((l.v24 & (if (((l.v236 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) != 0_i64) { 318 } else { 319 });
        }
        318 => {
            l.v136 = (0_i64 as i8);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v236 as i64).wrapping_add(0_i64)));
            return Some(320);
        }
        319 => {
            l.v137 = (_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpge_sd(&[(l.v254 as i64), (l.v255 as i64)]), _mm_cmpge_sd(&[(l.v254 as i64), (l.v250 as i64)])])]) as i8);
            l.v136 = (0_i64 as i8);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((l.v250 as i64).wrapping_add(0_i64)));
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part8(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v42 = ((l.v431 as i64) as i128);
            return Some(325);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v136 = (0_i64 as i8);
            l.v42 = ((l.v431 as i64) as i128);
            l.v38 = ((l.v426 as i64) as i128);
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(if ((((l.v137 as i64) & 1_i64) != 0_i64) && ((((l.v53 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) && ((((l.v53 as i64).wrapping_add(0_i64)) <= ((1.0_f64).to_bits() as i64)) && (((l.v30 as i64) == -1_i64) || ((l.v443 as i64) > ((l.v53 as i64).wrapping_add(0_i64))))))) { 326 } else { 330 });
        }
        326 => {
            l.v438 = (_mm_unpackhi_pd(&[(l.v41 as i64), (l.v41 as i64)]) as i128);
            l.v30 = (0_i64 as i8);
            l.v4 = ((l.v41 as i64) as i128);
            l.v414 = ((l.v408 as i64) as f64);
            l.v3 = ((l.v42 as i64) as i128);
            l.v397 = (((l.v441 as i64).wrapping_add(0_i64)) as f64);
            l.v412 = ((l.v411 as i64) as i128);
            l.v443 = (((l.v53 as i64).wrapping_add(0_i64)) as f64);
            l.v391 = (l.v23 as u8);
            l.v407 = ((l.v136 as i64) as i8);
            return Some(if (l.v22 == l.v37) { 327 } else { 329 });
        }
        327 => {
            return Some(335);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(334);
        }
        330 => {
            return Some(if (l.v22 == l.v37) { 331 } else { 333 });
        }
        331 => {
            return Some(335);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(51);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(if (((l.v30 as i64) != -1_i64) && ((l.v31 as i64) < 4_i64)) { 338 } else { 569 });
        }
        338 => {
            l.v284 = (88_i64.wrapping_mul((l.v31 as i64)));
            l.v285 = (l.v20 as i64);
            l.v286 = (0_i64.wrapping_add((11_i64.wrapping_mul((l.v31 as i64)))));
            l.v410 = ((if ((l.v30 as i64) != 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v287 = ((if ((l.v285 == 0_i64) || ((l.v460 as i64) >= (l.v286.wrapping_add(4_i64)))) { 1_i64 } else { 0_i64 }) as i8);
            l.v288 = (((((l.v427 as i64).wrapping_add(0_i64)).wrapping_mul((l.v443 as i64))).wrapping_add(((-0.0001_f64).to_bits() as i64))) as f64);
            l.v289 = ((((l.v34 as i64).wrapping_add(0_i64)).wrapping_add(((l.v446 as i64).wrapping_mul(((l.v288 as i64).wrapping_mul((l.v468 as i64))))))) as f64);
            l.v290 = ((((l.v33 as i64).wrapping_add(0_i64)).wrapping_add(((l.v467 as i64).wrapping_mul((l.v288 as i64))))) as f64);
            l.v291 = (((l.v32 as i64).wrapping_add((((l.v439 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v288 as i64).wrapping_mul((l.v468 as i64))))))) as f64);
            l.v444 = l.v13;
            return Some(if ((l.v30 as i64) == 2_i64) { 339 } else { 343 });
        }
        339 => {
            l.v428 = (sub_1fa22b0(&[l.v22, (l.v31 as i64), l.v285, l.v284, l.v23, l.v24, ((l.v289 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]) as f64);
            let _ = (((l.v301 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v297, l.v298, l.v295, l.v296, l.v299, l.v300, ((l.v290 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]));
            l.v438 = ((l.v301 as i64) as i128);
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v304, l.v305, l.v302, l.v303, l.v306, l.v307, ((l.v291 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]));
            l.v293 = (-1_i64 as i8);
            return Some(if ((l.v286.wrapping_add(78_i64)) == 0_i64) { 340 } else { 342 });
        }
        340 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            l.v314 = ((l.v416 as i64) as i8);
            l.v315 = (((((l.v315 as i64) >> 8) << 8) | (((l.v391 as i64) as u8) as i64)));
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), ((l.v438 as i64).wrapping_add(0_i64)));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v428 as i64));
            return Some(448);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v314 = ((l.v416 as i64) as i8);
            l.v315 = (l.v391 as i64);
            l.v316 = ((l.v438 as i64) as i128);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v428 as i64));
            return Some(560);
        }
        343 => {
            let _ = (((l.v292 as i64).wrapping_add(1_i64)), ((l.v4 as i64).wrapping_add(1_i64)));
            let _ = (((l.v292 as i64).wrapping_add(0_i64)), (((l.v4 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v3 as i64).wrapping_add(0_i64)))));
            l.v439 = ((l.v292 as i64) as i128);
            l.v396 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v3 as i64).wrapping_add(0_i64)))) >= (l.v289 as i64)) { 344 } else { 345 });
        }
        344 => {
            l.v293 = (0_i64 as i8);
            l.v294 = ((l.v438 as i64) as i128);
            return Some(354);
        }
        345 => {
            l.v293 = (1_i64 as i8);
            l.v294 = ((l.v438 as i64) as i128);
            return Some(if ((l.v289 as i64) < (((l.v4 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64))))) { 346 } else { 353 });
        }
        346 => {
            l.v293 = (2_i64 as i8);
            return Some(if (((l.v414 as i64).wrapping_sub((l.v412 as i64))) < (l.v291 as i64)) { 347 } else { 352 });
        }
        347 => {
            l.v293 = (3_i64 as i8);
            return Some(if ((l.v291 as i64) < ((l.v414 as i64).wrapping_add((l.v412 as i64)))) { 348 } else { 351 });
        }
        348 => {
            l.v293 = (4_i64 as i8);
            return Some(if ((l.v290 as i64) < (((l.v438 as i64).wrapping_add(0_i64)).wrapping_add((l.v397 as i64)))) { 349 } else { 350 });
        }
        349 => {
            l.v293 = ((if ((((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))) < (l.v290 as i64)) { -1_i64 } else { 5_i64 }) as i8);
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v438 = ((l.v294 as i64) as i128);
            let _ = (((l.v318 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v22, (l.v31 as i64), l.v285, l.v284, l.v23, l.v24, ((l.v289 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]));
            l.v429 = ((l.v318 as i64) as i128);
            l.v400 = (sub_1fa22b0(&[l.v321, l.v322, l.v319, l.v320, l.v323, l.v324, ((l.v290 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]) as f64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v327, l.v328, l.v325, l.v326, l.v329, l.v330, ((l.v291 as i64).wrapping_add(((0.5_f64).to_bits() as i64)))]));
            l.v313 = ((l.v331 as i64) as i128);
            l.v315 = (l.v391 as i64);
            return Some(if (((l.v293 as i64) != -1_i64) && (((l.v391 as i64) & 1_i64) != 0_i64)) { 355 } else { 552 });
        }
        355 => {
            return Some(if ((l.v407 as i64) != 2_i64) { 356 } else { 487 });
        }
        356 => {
            l.v314 = ((l.v416 as i64) as i8);
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), ((l.v438 as i64).wrapping_add(0_i64)));
            l.v332 = ((l.v414 as i64) as f64);
            let _ = (((l.v333 as i64).wrapping_add(1_i64)), ((l.v3 as i64).wrapping_add(1_i64)));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), ((l.v429 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v407 as i64) == 1_i64) { 357 } else { 419 });
        }
        357 => {
            return Some(match (l.v416 as i64) {
                0_i64 => 359, /* unrecovered variant at 0xffce00 */
                _ => 417, /* unrecovered default arm at 0xffce00 */
            });
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(if (((l.v293 as i64) & 6_i64) != 4_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part9(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa25a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(542);
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v338 = (({ let _d = (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))); if _d == 0 { 0_i64 } else { fabs(&[(((l.v439 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v429 as i64).wrapping_add(0_i64))))]).wrapping_div(_d) } }) as f64);
            return Some(if ((l.v338 as i64) <= ((0.0_f64).to_bits() as i64)) { 363 } else { 367 });
        }
        363 => {
            return Some(if ((l.v338 as i64) >= ((0.0_f64).to_bits() as i64)) { 364 } else { 366 });
        }
        364 => {
            return Some(369);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v405 = (((l.v313 as i64).wrapping_add(0_i64)) as f64);
            l.v339 = (sub_1fa22b0(&[l.v310, (l.v391 as i64), l.v308, l.v309, l.v311, l.v312, ({ let _d = ((0.3333333333333333_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v338 as i64).wrapping_div(_d) } })]) as f64);
            return Some(368);
        }
        367 => {
            l.v405 = (((l.v313 as i64).wrapping_add(0_i64)) as f64);
            l.v339 = (sub_1fa25a0(&[({ let _d = ((0.3333333333333333_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v338 as i64).wrapping_div(_d) } })]) as f64);
            return Some(368);
        }
        368 => {
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v405 as i64));
            l.v332 = ((l.v414 as i64) as f64);
            l.v338 = (((l.v339 as i64).wrapping_mul(((0.3333333333333333_f64).to_bits() as i64))) as f64);
            return Some(369);
        }
        369 => {
            return Some(if ((l.v293 as i64) == 5_i64) { 370 } else { 371 });
        }
        370 => {
            l.v363 = (((10.0_f64).to_bits() as i64) as f64);
            return Some(372);
        }
        371 => {
            l.v363 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(372);
        }
        372 => {
            let _ = (((l.v364 as i64).wrapping_add(1_i64)), ((l.v439 as i64).wrapping_add(1_i64)));
            let _ = (((l.v364 as i64).wrapping_add(0_i64)), (((l.v439 as i64).wrapping_add(0_i64)).wrapping_add(((-5.0_f64).to_bits() as i64))));
            l.v439 = ((l.v364 as i64) as i128);
            l.v365 = (((((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_mul((l.v338 as i64))) as f64);
            l.v366 = (((l.v332 as i64).wrapping_sub((l.v412 as i64))) as f64);
            l.v367 = (((l.v412 as i64).wrapping_add((l.v412 as i64))) as f64);
            l.v368 = (({ let _d = ((l.v412 as i64).wrapping_add((l.v412 as i64))); if _d == 0 { 0_i64 } else { fabs(&[((l.v366 as i64).wrapping_sub(((l.v313 as i64).wrapping_add(0_i64))))]).wrapping_div(_d) } }) as f64);
            return Some(if ((l.v368 as i64) <= ((0.0_f64).to_bits() as i64)) { 373 } else { 377 });
        }
        373 => {
            return Some(if ((l.v368 as i64) >= ((0.0_f64).to_bits() as i64)) { 374 } else { 376 });
        }
        374 => {
            return Some(379);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v415 = ((l.v366 as i64) as f64);
            l.v413 = (((l.v412 as i64).wrapping_add((l.v412 as i64))) as f64);
            l.v421 = ((l.v365 as i64) as f64);
            l.v406 = ((l.v363 as i64) as f64);
            l.v369 = (sub_1fa22b0(&[l.v310, l.v315, l.v308, l.v309, l.v311, l.v312, ({ let _d = ((0.3333333333333333_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v368 as i64).wrapping_div(_d) } })]) as f64);
            return Some(378);
        }
        377 => {
            l.v415 = ((l.v366 as i64) as f64);
            l.v413 = (((l.v412 as i64).wrapping_add((l.v412 as i64))) as f64);
            l.v421 = ((l.v365 as i64) as f64);
            l.v406 = ((l.v363 as i64) as f64);
            l.v369 = (sub_1fa25a0(&[({ let _d = ((0.3333333333333333_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v368 as i64).wrapping_div(_d) } })]) as f64);
            return Some(378);
        }
        378 => {
            l.v363 = ((l.v406 as i64) as f64);
            l.v365 = ((l.v421 as i64) as f64);
            l.v367 = ((l.v413 as i64) as f64);
            l.v366 = ((l.v415 as i64) as f64);
            l.v368 = (((l.v369 as i64).wrapping_mul(((0.3333333333333333_f64).to_bits() as i64))) as f64);
            return Some(379);
        }
        379 => {
            l.v315 = (((((l.v315 as i64) >> 8) << 8) | (((l.v391 as i64) as u8) as i64)));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (((l.v439 as i64).wrapping_add(0_i64)).wrapping_add((l.v365 as i64))));
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), ((l.v400 as i64).wrapping_sub((l.v363 as i64))));
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (((l.v367 as i64).wrapping_mul((l.v368 as i64))).wrapping_add(((l.v366 as i64).wrapping_add(((-5.0_f64).to_bits() as i64))))));
            return Some(417);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(match (l.v293 as i64) {
                0_i64 => 383, /* unrecovered variant at 0xffce00 */
                1_i64 => 386, /* unrecovered variant at 0xffce00 */
                2_i64 => 389, /* unrecovered variant at 0xffce00 */
                3_i64 => 392, /* unrecovered variant at 0xffce00 */
                4_i64 => 395, /* unrecovered variant at 0xffce00 */
                5_i64 => 397, /* unrecovered variant at 0xffce00 */
                _ => 400, /* unrecovered default arm at 0xffce00 */
            });
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v357 = (((l.v396 as i64).wrapping_sub((((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(402);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v357 = (((l.v396 as i64).wrapping_add((((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(402);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            l.v332 = (((l.v414 as i64).wrapping_sub(((l.v412 as i64).wrapping_add((l.v412 as i64))))) as f64);
            return Some(447);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(393);
        }
        393 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            l.v332 = (((l.v414 as i64).wrapping_add(((l.v412 as i64).wrapping_add((l.v412 as i64))))) as f64);
            return Some(447);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(445);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(398);
        }
        398 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_add(((l.v397 as i64).wrapping_mul(((-3.0_f64).to_bits() as i64))))));
            return Some(447);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part10(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpge_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        400 => {
            return Some(553);
        }
        401 => {
            return Some(402);
        }
        402 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v357 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v414 as i64));
            return Some(448);
        }
        403 => {
            return Some(404);
        }
        404 => {
            let _ = (((l.v333 as i64).wrapping_add(0_i64)), (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add((l.v396 as i64))));
            let _ = (((l.v344 as i64).wrapping_add(1_i64)), ((l.v412 as i64).wrapping_add(1_i64)));
            let _ = (((l.v344 as i64).wrapping_add(0_i64)), ((l.v412 as i64).wrapping_add((l.v414 as i64))));
            l.v345 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v333 as i64), (l.v439 as i64)]), _mm_unpacklo_pd(&[(l.v429 as i64), (l.v429 as i64)])]) as i128);
            l.v346 = (_mm_sqrt_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(((l.v414 as i64).wrapping_sub(((l.v331 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v414 as i64).wrapping_sub(((l.v331 as i64).wrapping_add(0_i64)))))), (((l.v414 as i64).wrapping_sub(((l.v331 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v414 as i64).wrapping_sub(((l.v331 as i64).wrapping_add(0_i64))))))]), _mm_mul_pd(&[(l.v345 as i64), (l.v345 as i64)])])]) as i128);
            let _ = (((l.v345 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v346 as i64), (l.v346 as i64)]).wrapping_add(0_i64)));
            l.v347 = (fmin(&[((l.v346 as i64).wrapping_add(0_i64)), ((l.v345 as i64).wrapping_add(0_i64))]) as f64);
            let _ = (((l.v346 as i64).wrapping_add(0_i64)), (_mm_cmpge_sd(&[(l.v346 as i64), (l.v345 as i64)]).wrapping_add(0_i64)));
            l.v348 = (((l.v439 as i64).wrapping_add(0_i64)) & ((l.v346 as i64).wrapping_add(0_i64)));
            l.v349 = (((!((l.v346 as i64).wrapping_add(0_i64))) & (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add((l.v396 as i64)))) as u64);
            l.v350 = ((l.v396 as i64) as i128);
            let _ = (((l.v350 as i64).wrapping_add(0_i64)), (((l.v396 as i64).wrapping_sub(((l.v429 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v396 as i64).wrapping_sub(((l.v429 as i64).wrapping_add(0_i64)))))));
            l.v351 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[((l.v414 as i64).wrapping_sub((l.v412 as i64))), (l.v344 as i64)]), _mm_unpacklo_pd(&[(l.v313 as i64), (l.v313 as i64)])]) as i128);
            l.v352 = (_mm_sqrt_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v350 as i64), (l.v350 as i64)]), _mm_mul_pd(&[(l.v351 as i64), (l.v351 as i64)])])]) as i128);
            l.v353 = ((if ((l.v347 as i64) <= ((l.v352 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v354 = (fmin(&[((l.v352 as i64).wrapping_add(0_i64)), (l.v347 as i64)]) as f64);
            return Some(if ((l.v347 as i64) > ((l.v352 as i64).wrapping_add(0_i64))) { 405 } else { 406 });
        }
        405 => {
            l.v332 = (((l.v414 as i64).wrapping_sub((l.v412 as i64))) as f64);
            return Some(406);
        }
        406 => {
            l.v355 = ((_mm_unpackhi_pd(&[(l.v352 as i64), (l.v352 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v356 as i64), ((l.v349 as i64) | l.v348));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v332 as i64));
            return Some(if ((l.v354 as i64) > (l.v355 as i64)) { 407 } else { 408 });
        }
        407 => {
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), ((l.v412 as i64).wrapping_add((l.v414 as i64))));
            return Some(408);
        }
        408 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | (((if (((l.v353 as i64) != 0_i64) && ((l.v354 as i64) <= (l.v355 as i64))) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            return Some(if ((l.v334 as i64) == 0_i64) { 409 } else { 410 });
        }
        409 => {
            l.v356 = ((l.v396 as i64) as f64);
            return Some(410);
        }
        410 => {
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v356 as i64));
            return Some(448);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(if ((l.v400 as i64) >= ((l.v438 as i64).wrapping_add(0_i64))) { 413 } else { 415 });
        }
        413 => {
            return Some(445);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v287 = (0_i64 as i8);
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (l.v400 as i64));
            return Some(543);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(448);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(if ((l.v407 as i64) == 0_i64) { 420 } else { 485 });
        }
        420 => {
            return Some(if ((l.v416 as i64) == 0_i64) { 421 } else { 438 });
        }
        421 => {
            return Some(match (l.v293 as i64) {
                0_i64 => 423, /* unrecovered variant at 0xffce00 */
                1_i64 => 425, /* unrecovered variant at 0xffce00 */
                2_i64 => 427, /* unrecovered variant at 0xffce00 */
                3_i64 => 429, /* unrecovered variant at 0xffce00 */
                4_i64 => 431, /* unrecovered variant at 0xffce00 */
                5_i64 => 433, /* unrecovered variant at 0xffce00 */
                _ => 435, /* unrecovered default arm at 0xffce00 */
            });
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(384);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(387);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(390);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(393);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(445);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(398);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(553);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(if ((l.v416 as i64) == 1_i64) { 439 } else { 484 });
        }
        439 => {
            return Some(if ((l.v293 as i64) == 5_i64) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part11(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            return Some(446);
        }
        441 => {
            return Some(if ((l.v293 as i64) != 4_i64) { 442 } else { 444 });
        }
        442 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v396 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v414 as i64));
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (l.v400 as i64));
            return Some(448);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_add((l.v397 as i64))));
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v396 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v332 as i64));
            return Some(448);
        }
        448 => {
            l.v371 = 0_i64;
            return Some(if ((l.v286.wrapping_add(79_i64)) != 0_i64) { 449 } else { 452 });
        }
        449 => {
            l.v372 = (((l.v293 as i64).wrapping_sub(1_i64)) as u8);
            return Some(if ((l.v372 as i64) <= 2_i64) { 450 } else { 451 });
        }
        450 => {
            l.v371 = (0_i64.wrapping_add((l.v372 as i64)));
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v373 = ((l.v286.wrapping_add(((2_i64.wrapping_mul((if (((l.v334 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(6_i64)))) as f64);
            l.v374 = ((l.v286.wrapping_add(7_i64)) as f64);
            l.v375 = ((l.v286.wrapping_add(((2_i64.wrapping_mul(((l.v334 as i64) & 1_i64))).wrapping_add(6_i64)))) as f64);
            return Some(if ((l.v287 as i64) != 0_i64) { 453 } else { 480 });
        }
        453 => {
            l.v376 = ((((l.v316 as i64).wrapping_add(0_i64)).wrapping_add(((l.v374 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))) as f64);
            return Some(if ((l.v315 & (l.v410 as i64)) != 0_i64) { 454 } else { 461 });
        }
        454 => {
            l.v377 = 0_i64;
            l.v378 = l.v35;
            l.v379 = l.v444;
            return Some(455);
        }
        455 => {
            return Some(if (l.v445 != l.v377) { 456 } else { 460 });
        }
        456 => {
            l.v380 = ((l.v378.wrapping_add(716_i64)) as u8);
            return Some(if ((((l.v380 as i64) & (l.v378.wrapping_add(718_i64))) != 0_i64) && (((l.v380 as i64) != 0_i64) && (((l.v35.wrapping_add((l.v377.wrapping_add(717_i64)))) == (l.v314 as i64)) && (((l.v35.wrapping_add((l.v377.wrapping_add(328_i64)))) == ((l.v317 as i64).wrapping_add(0_i64))) && (((l.v35.wrapping_add((l.v377.wrapping_add(344_i64)))) == ((l.v313 as i64).wrapping_add(0_i64))) && ((l.v35.wrapping_add((l.v377.wrapping_add(336_i64)))) == (l.v376 as i64))))))) { 457 } else { 459 });
        }
        457 => {
            return Some(481);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v378 = (l.v378 as i64).wrapping_add(792_i64);
            l.v377 = (l.v377 as i64).wrapping_add(792_i64);
            return Some(455);
        }
        460 => {
            return Some(474);
        }
        461 => {
            l.v381 = (((l.v376 as i64).wrapping_add(((-0.01_f64).to_bits() as i64))) as f64);
            l.v382 = 0_i64;
            l.v383 = l.v35;
            l.v379 = l.v444;
            return Some(462);
        }
        462 => {
            return Some(if (l.v445 != l.v382) { 463 } else { 473 });
        }
        463 => {
            return Some(if (((l.v383.wrapping_add(718_i64)) & (l.v383.wrapping_add(716_i64))) != 0_i64) { 464 } else { 472 });
        }
        464 => {
            l.v384 = ((l.v35.wrapping_add((l.v382.wrapping_add(328_i64)))) as f64);
            return Some(if ((((l.v35.wrapping_add((l.v382.wrapping_add(352_i64)))).wrapping_add((l.v384 as i64))) >= ((((l.v317 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v375 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.01_f64).to_bits() as i64)))) && ((((l.v375 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add((((l.v317 as i64).wrapping_add(0_i64)).wrapping_add(((-0.01_f64).to_bits() as i64))))) >= ((l.v384 as i64).wrapping_sub((l.v35.wrapping_add((l.v382.wrapping_add(352_i64)))))))) { 465 } else { 471 });
        }
        465 => {
            l.v385 = ((l.v35.wrapping_add((l.v382.wrapping_add(344_i64)))) as f64);
            return Some(if ((((l.v35.wrapping_add((l.v382.wrapping_add(360_i64)))).wrapping_add((l.v385 as i64))) >= ((((l.v313 as i64).wrapping_add(0_i64)).wrapping_sub((((0.5_f64).to_bits() as i64).wrapping_mul((l.v373 as i64))))).wrapping_add(((0.01_f64).to_bits() as i64)))) && (((((0.5_f64).to_bits() as i64).wrapping_mul((l.v373 as i64))).wrapping_add((((l.v313 as i64).wrapping_add(0_i64)).wrapping_add(((-0.01_f64).to_bits() as i64))))) >= ((l.v385 as i64).wrapping_sub((l.v35.wrapping_add((l.v382.wrapping_add(360_i64)))))))) { 466 } else { 470 });
        }
        466 => {
            l.v386 = ((l.v35.wrapping_add((l.v382.wrapping_add(336_i64)))) as f64);
            return Some(if ((((l.v35.wrapping_add((l.v382.wrapping_add(368_i64)))).wrapping_add((l.v386 as i64))) >= ((((l.v316 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v374 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))).wrapping_add(((0.01_f64).to_bits() as i64)))) && ((l.v381 as i64) >= ((l.v386 as i64).wrapping_sub((l.v35.wrapping_add((l.v382.wrapping_add(368_i64)))))))) { 467 } else { 469 });
        }
        467 => {
            return Some(481);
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
            return Some(472);
        }
        472 => {
            l.v383 = (l.v383 as i64).wrapping_add(792_i64);
            l.v382 = (l.v382 as i64).wrapping_add(792_i64);
            return Some(462);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(if ((l.v379.wrapping_add(432_i64)) != 0_i64) { 475 } else { 476 });
        }
        475 => {
            l.v389 = (l.v379.wrapping_add(55_i64));
            return Some(477);
        }
        476 => {
            l.v389 = 9221120237041090560_i64;
            return Some(477);
        }
        477 => {
            l.v387 = (l.v286.wrapping_add(4_i64));
            l.v390 = ((l.a1.wrapping_add(3944_i64)) as u64);
            return Some(if ((l.v390 as i64) < (l.a1.wrapping_add(816_i64))) { 478 } else { 479 });
        }
        478 => {
            let _ = (((l.a1.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul((l.v390 as i64))))), l.v389);
            return Some(479);
        }
        479 => {
            let _ = ((l.a1.wrapping_add(4590_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(4586_i64)), 1_i64);
            l.v388 = (1_i64 as i8);
            return Some(482);
        }
        _ => None,
    }
}

// split-helper 13/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part12(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v387 = (l.v286.wrapping_add(4_i64));
            l.v388 = (0_i64 as i8);
            return Some(482);
        }
        482 => {
            let _ = ((l.a1.wrapping_add(2536_i64)), ((l.v317 as i64).wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(2544_i64)), ((l.v316 as i64).wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(2552_i64)), ((l.v313 as i64).wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(2560_i64)), (l.v375 as i64));
            let _ = ((l.a1.wrapping_add(2568_i64)), (l.v374 as i64));
            let _ = ((l.a1.wrapping_add(2576_i64)), (l.v373 as i64));
            let _ = ((l.a1.wrapping_add(2584_i64)), l.v371);
            let _ = ((l.a1.wrapping_add(2592_i64)), l.v387);
            let _ = ((l.a1.wrapping_add(2600_i64)), (l.v314 as i64));
            let _ = ((l.a1.wrapping_add(2601_i64)), (l.v388 as i64));
            return None;
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(542);
        }
        486 => {
            return Some(487);
        }
        487 => {
            l.v314 = ((l.v416 as i64) as i8);
            l.v340 = ((l.v414 as i64) as f64);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), ((l.v429 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v416 as i64) != 2_i64) { 488 } else { 519 });
        }
        488 => {
            return Some(if ((l.v416 as i64) == 3_i64) { 489 } else { 517 });
        }
        489 => {
            return Some(match (l.v293 as i64) {
                0_i64 => 491, /* unrecovered variant at 0xffce00 */
                1_i64 => 496, /* unrecovered variant at 0xffce00 */
                2_i64 => 501, /* unrecovered variant at 0xffce00 */
                3_i64 => 506, /* unrecovered variant at 0xffce00 */
                _ => 513, /* unrecovered default arm at 0xffce00 */
            });
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(if ((l.v412 as i64) <= ((l.v3 as i64).wrapping_add(0_i64))) { 492 } else { 494 });
        }
        492 => {
            return Some(542);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v341 = ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_add(((-15.0_f64).to_bits() as i64))) as f64);
            return Some(511);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(if ((l.v412 as i64) <= ((l.v3 as i64).wrapping_add(0_i64))) { 497 } else { 499 });
        }
        497 => {
            return Some(542);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v341 = ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_add(((15.0_f64).to_bits() as i64))) as f64);
            return Some(511);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(if (((l.v3 as i64).wrapping_add(0_i64)) <= (l.v412 as i64)) { 502 } else { 504 });
        }
        502 => {
            return Some(542);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v340 = (((l.v414 as i64).wrapping_add(((-15.0_f64).to_bits() as i64))) as f64);
            return Some(510);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(if (((l.v3 as i64).wrapping_add(0_i64)) <= (l.v412 as i64)) { 507 } else { 509 });
        }
        507 => {
            return Some(542);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v340 = (((l.v414 as i64).wrapping_add(((15.0_f64).to_bits() as i64))) as f64);
            return Some(510);
        }
        510 => {
            l.v341 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            return Some(511);
        }
        511 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_add((((1.0_f64).to_bits() as i64).wrapping_sub((l.v397 as i64))))));
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v341 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v340 as i64));
            return Some(515);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(542);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(448);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(542);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(if (((l.v3 as i64).wrapping_add(0_i64)) > (l.v412 as i64)) { 520 } else { 535 });
        }
        _ => None,
    }
}

// split-helper 14/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part13(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(if (((l.v331 as i64).wrapping_add(0_i64)) <= ((l.v412 as i64).wrapping_add((l.v414 as i64)))) { 521 } else { 532 });
        }
        521 => {
            return Some(if (((l.v414 as i64).wrapping_sub((l.v412 as i64))) <= ((l.v331 as i64).wrapping_add(0_i64))) { 522 } else { 531 });
        }
        522 => {
            l.v370 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((l.v429 as i64).wrapping_add(0_i64)) > (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v4 as i64).wrapping_add(0_i64))))) { 523 } else { 525 });
        }
        523 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add((((l.v3 as i64).wrapping_add(0_i64)).wrapping_add((l.v370 as i64))))));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v414 as i64));
            return Some(448);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(if (((l.v439 as i64).wrapping_add(0_i64)) <= ((l.v429 as i64).wrapping_add(0_i64))) { 526 } else { 528 });
        }
        526 => {
            return Some(542);
        }
        527 => {
            return Some(528);
        }
        528 => {
            l.v343 = ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))))) as f64);
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(529);
        }
        529 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v343 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v340 as i64));
            return Some(448);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v361 = ((_mm_cmplt_sd(&[((l.v4 as i64).wrapping_add(0_i64)), (l.v317 as i64)]).wrapping_add(0_i64)) as f64);
            l.v343 = (((((!(l.v361 as i64)) & (((l.v3 as i64).wrapping_add(0_i64)).wrapping_neg())) | ((l.v361 as i64) & ((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v4 as i64).wrapping_add(0_i64)))) as f64);
            l.v340 = (((l.v414 as i64).wrapping_sub(((l.v3 as i64).wrapping_add(0_i64)))) as f64);
            return Some(533);
        }
        532 => {
            l.v342 = ((_mm_cmplt_sd(&[((l.v4 as i64).wrapping_add(0_i64)), (l.v317 as i64)]).wrapping_add(0_i64)) as f64);
            l.v343 = (((((!(l.v342 as i64)) & (((l.v3 as i64).wrapping_add(0_i64)).wrapping_neg())) | ((l.v342 as i64) & ((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v4 as i64).wrapping_add(0_i64)))) as f64);
            l.v340 = (((l.v414 as i64).wrapping_add(((l.v3 as i64).wrapping_add(0_i64)))) as f64);
            return Some(533);
        }
        533 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(529);
        }
        534 => {
            return Some(535);
        }
        535 => {
            l.v358 = (((l.v4 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((l.v429 as i64).wrapping_add(0_i64)) <= (((l.v3 as i64).wrapping_add(0_i64)).wrapping_add(((l.v4 as i64).wrapping_add(0_i64))))) { 536 } else { 549 });
        }
        536 => {
            return Some(if (((l.v439 as i64).wrapping_add(0_i64)) <= ((l.v429 as i64).wrapping_add(0_i64))) { 537 } else { 548 });
        }
        537 => {
            return Some(if (((l.v331 as i64).wrapping_add(0_i64)) <= ((l.v412 as i64).wrapping_add((l.v414 as i64)))) { 538 } else { 545 });
        }
        538 => {
            return Some(if (((l.v414 as i64).wrapping_sub((l.v412 as i64))) > ((l.v331 as i64).wrapping_add(0_i64))) { 539 } else { 541 });
        }
        539 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v396 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), ((l.v414 as i64).wrapping_sub(((l.v412 as i64).wrapping_add((l.v412 as i64))))));
            return Some(448);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.v287 = (0_i64 as i8);
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (l.v400 as i64));
            return Some(543);
        }
        543 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(448);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v360 = (((l.v412 as i64).wrapping_add(((l.v412 as i64).wrapping_add((l.v414 as i64))))) as f64);
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(546);
        }
        546 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (((l.v438 as i64).wrapping_add(0_i64)).wrapping_sub((l.v397 as i64))));
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v358 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v360 as i64));
            return Some(448);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v362 = ((_mm_cmplt_sd(&[(l.v414 as i64), (l.v331 as i64)]).wrapping_add(0_i64)) as f64);
            l.v360 = (((((!(l.v362 as i64)) & ((l.v412 as i64).wrapping_neg())) | ((l.v362 as i64) & (l.v412 as i64))).wrapping_add((l.v414 as i64))) as f64);
            l.v358 = ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_sub((l.v412 as i64))) as f64);
            return Some(550);
        }
        549 => {
            l.v359 = ((_mm_cmplt_sd(&[(l.v414 as i64), (l.v331 as i64)]).wrapping_add(0_i64)) as f64);
            l.v360 = (((((!(l.v359 as i64)) & ((l.v412 as i64).wrapping_neg())) | ((l.v359 as i64) & (l.v412 as i64))).wrapping_add((l.v414 as i64))) as f64);
            l.v358 = ((((l.v4 as i64).wrapping_add(0_i64)).wrapping_add((l.v412 as i64))) as f64);
            return Some(550);
        }
        550 => {
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(546);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v287 = (((l.v287 as i64) & ((l.v286.wrapping_add(77_i64)) ^ 1_i64)) as i8);
            l.v334 = ((((((l.v334 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(if ((l.v286.wrapping_add(78_i64)) != 1_i64) { 554 } else { 556 });
        }
        554 => {
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), (l.v400 as i64));
            l.v314 = ((l.v416 as i64) as i8);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), ((l.v429 as i64).wrapping_add(0_i64)));
            return Some(448);
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v316 = ((l.v400 as i64) as i128);
            l.v314 = ((l.v416 as i64) as i8);
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), ((l.v429 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v391 as i64) & 1_i64) != 0_i64) { 557 } else { 559 });
        }
        557 => {
            return Some(448);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/15 | addr=0xffce00 | source=crates/kr-sim/src/game/actions.rs:? | blocks=560..570
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffce00_part14(l: &mut LocalsFFCE00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa25a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v335 = ((l.v447 as i64) as i128);
            return Some(if (((l.v447 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 561 } else { 566 });
        }
        561 => {
            return Some(if (((l.v447 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 562 } else { 565 });
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v336 = (_mm_and_pd(&[(l.v335 as i64), 0_i64]) as i128);
            let _ = (((l.v336 as i64).wrapping_add(0_i64)), ({ let _d = ((0.7853981633974483_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v336 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), ((5.0_f64).to_bits() as i64));
            l.v334 = ((_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpneq_sd(&[0_i64, (l.v336 as i64)]), _mm_cmpneq_sd(&[0_i64, (l.v336 as i64)])])]) & _mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpneq_sd(&[(l.v336 as i64), (l.v337 as i64)]), _mm_cmpneq_sd(&[0_i64, (l.v336 as i64)])])])) as i32);
            return Some(448);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v438 = ((l.v316 as i64) as i128);
            l.v404 = (((l.v313 as i64).wrapping_add(0_i64)) as f64);
            l.v430 = (((l.v317 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v335 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[l.v310, l.v315, l.v308, l.v309, l.v311, l.v312, ({ let _d = ((0.7853981633974483_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v447 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]));
            return Some(567);
        }
        566 => {
            l.v438 = ((l.v316 as i64) as i128);
            l.v404 = (((l.v313 as i64).wrapping_add(0_i64)) as f64);
            l.v430 = (((l.v317 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v335 as i64).wrapping_add(0_i64)), sub_1fa25a0(&[({ let _d = ((0.7853981633974483_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v447 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]));
            return Some(567);
        }
        567 => {
            let _ = (((l.v317 as i64).wrapping_add(0_i64)), (l.v430 as i64));
            let _ = (((l.v313 as i64).wrapping_add(0_i64)), (l.v404 as i64));
            let _ = (((l.v316 as i64).wrapping_add(0_i64)), ((l.v438 as i64).wrapping_add(0_i64)));
            l.v315 = (((((l.v315 as i64) >> 8) << 8) | (((l.v391 as i64) as u8) as i64)));
            let _ = (((l.v335 as i64).wrapping_add(0_i64)), (((l.v335 as i64).wrapping_add(0_i64)).wrapping_mul(((0.7853981633974483_f64).to_bits() as i64))));
            return Some(563);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xffce00 | size=14652B | source=crates/kr-sim/src/game/actions.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ffce00(mut a1: i64, mut a2: i64, mut a3: i32) {
    let mut l = LocalsFFCE00 {
        a1,
        a2,
        a3,
        cosx: 0.0_f64,
        epi16: 0_i8,
        sinx: 0.0_f64,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0.0_f64,
        v109: 0.0_f64,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0.0_f64,
        v114: 0.0_f64,
        v115: 0.0_f64,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0.0_f64,
        v119: 0.0_f64,
        v12: 0_u64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0.0_f64,
        v123: 0_i128,
        v124: 0.0_f64,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0.0_f64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i128,
        v132: 0_i8,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0.0_f64,
        v136: 0_i8,
        v137: 0_i8,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0.0_f64,
        v146: 0.0_f64,
        v147: 0_i128,
        v148: 0.0_f64,
        v149: 0_i128,
        v15: 0_i128,
        v150: 0.0_f64,
        v151: 0_i128,
        v152: 0.0_f64,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0.0_f64,
        v159: 0_i128,
        v16: 0_i128,
        v160: 0_i128,
        v161: 0.0_f64,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0.0_f64,
        v169: 0_i128,
        v17: 0_i128,
        v170: 0_i64,
        v171: 0_i128,
        v172: 0_i8,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0.0_f64,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0.0_f64,
        v179: 0_i128,
        v18: 0_u64,
        v180: 0.0_f64,
        v181: 0_i128,
        v182: 0.0_f64,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0.0_f64,
        v190: 0.0_f64,
        v191: 0_i128,
        v192: 0.0_f64,
        v193: 0_i128,
        v194: 0_u32,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0.0_f64,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_u32,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0.0_f64,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0.0_f64,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0_i128,
        v21: 0_i128,
        v210: 0.0_f64,
        v211: 0_i128,
        v212: 0_i8,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i8,
        v216: 0_i128,
        v217: 0_i8,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0.0_f64,
        v226: 0.0_f64,
        v227: 0.0_f64,
        v228: 0_i128,
        v229: 0.0_f64,
        v23: 0_i64,
        v230: 0.0_f64,
        v231: 0.0_f64,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0.0_f64,
        v238: 0_i128,
        v239: 0.0_f64,
        v24: 0_i64,
        v240: 0.0_f64,
        v241: 0_i128,
        v242: 0.0_f64,
        v243: 0.0_f64,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0.0_f64,
        v25: 0_i128,
        v250: 0_i128,
        v251: 0.0_f64,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i8,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i128,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0.0_f64,
        v263: 0.0_f64,
        v264: 0.0_f64,
        v265: 0_i128,
        v266: 0.0_f64,
        v267: 0_i128,
        v268: 0.0_f64,
        v269: 0_i128,
        v27: false,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0.0_f64,
        v276: 0_i128,
        v277: 0.0_f64,
        v278: 0_i128,
        v279: 0.0_f64,
        v28: 0_i128,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i8,
        v288: 0.0_f64,
        v289: 0.0_f64,
        v29: 0_i128,
        v290: 0.0_f64,
        v291: 0.0_f64,
        v292: 0_i128,
        v293: 0_i8,
        v294: 0_i128,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i128,
        v30: 0_i8,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i128,
        v314: 0_i8,
        v315: 0_i64,
        v316: 0_i128,
        v317: 0_i128,
        v318: 0_i128,
        v319: 0_i64,
        v32: 0.0_f64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i128,
        v330: 0_i64,
        v331: 0_i128,
        v332: 0.0_f64,
        v333: 0_i128,
        v334: 0_i32,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0.0_f64,
        v339: 0.0_f64,
        v34: 0_i128,
        v340: 0.0_f64,
        v341: 0.0_f64,
        v342: 0.0_f64,
        v343: 0.0_f64,
        v344: 0_i128,
        v345: 0_i128,
        v346: 0_i128,
        v347: 0.0_f64,
        v348: 0_i64,
        v349: 0_u64,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_i128,
        v352: 0_i128,
        v353: false,
        v354: 0.0_f64,
        v355: 0.0_f64,
        v356: 0.0_f64,
        v357: 0.0_f64,
        v358: 0.0_f64,
        v359: 0.0_f64,
        v36: 0_i64,
        v360: 0.0_f64,
        v361: 0.0_f64,
        v362: 0.0_f64,
        v363: 0.0_f64,
        v364: 0_i128,
        v365: 0.0_f64,
        v366: 0.0_f64,
        v367: 0.0_f64,
        v368: 0.0_f64,
        v369: 0.0_f64,
        v37: 0_i64,
        v370: 0.0_f64,
        v371: 0_i64,
        v372: 0_u8,
        v373: 0.0_f64,
        v374: 0.0_f64,
        v375: 0.0_f64,
        v376: 0.0_f64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i128,
        v380: 0_u8,
        v381: 0.0_f64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0.0_f64,
        v385: 0.0_f64,
        v386: 0.0_f64,
        v387: 0_i64,
        v388: 0_i8,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_u64,
        v391: 0_u8,
        v392: 0.0_f64,
        v393: 0.0_f64,
        v394: 0.0_f64,
        v395: 0.0_f64,
        v396: 0.0_f64,
        v397: 0.0_f64,
        v398: 0_i128,
        v399: 0_i128,
        v4: 0_i128,
        v40: 0_i128,
        v400: 0.0_f64,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0.0_f64,
        v404: 0.0_f64,
        v405: 0.0_f64,
        v406: 0.0_f64,
        v407: 0_i8,
        v408: 0.0_f64,
        v409: 0_i128,
        v41: 0_i128,
        v410: false,
        v411: 0.0_f64,
        v412: 0_i128,
        v413: 0.0_f64,
        v414: 0.0_f64,
        v415: 0.0_f64,
        v416: 0_u64,
        v417: 0_i128,
        v418: 0_i128,
        v419: 0_i128,
        v42: 0_i128,
        v420: 0_i128,
        v421: 0.0_f64,
        v424: 0_i128,
        v425: 0.0_f64,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0.0_f64,
        v429: 0_i128,
        v43: 0_i128,
        v430: 0.0_f64,
        v431: 0_i128,
        v432: 0.0_f64,
        v433: 0_i128,
        v434: 0.0_f64,
        v435: 0_i128,
        v437: 0_i128,
        v438: 0_i128,
        v439: 0_i128,
        v44: 0_i128,
        v440: 0_i128,
        v441: 0_i128,
        v442: 0_i128,
        v443: 0.0_f64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0.0_f64,
        v447: 0_i128,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0.0_f64,
        v450: 0.0_f64,
        v451: 0.0_f64,
        v452: 0.0_f64,
        v453: 0_i64,
        v454: 0.0_f64,
        v455: 0_i64,
        v456: 0.0_f64,
        v457: 0_i64,
        v458: 0.0_f64,
        v459: 0.0_f64,
        v46: 0_i128,
        v460: 0.0_f64,
        v463: 0_u64,
        v464: 0_u64,
        v465: 0_i128,
        v466: 0_i128,
        v467: 0_i128,
        v468: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0.0_f64,
        v55: 0_i128,
        v56: 0_i8,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0.0_f64,
        v7: 0_i64,
        v70: 0.0_f64,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0.0_f64,
        v82: 0_i128,
        v83: 0_i8,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0.0_f64,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0.0_f64,
        v97: 0_i128,
        v98: 0_i8,
        v99: 0_i128,
        x: 0.0_f64,
        xa: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ffce00_part0(&mut l, _pc),
            1 => sub_ffce00_part1(&mut l, _pc),
            2 => sub_ffce00_part2(&mut l, _pc),
            3 => sub_ffce00_part3(&mut l, _pc),
            4 => sub_ffce00_part4(&mut l, _pc),
            5 => sub_ffce00_part5(&mut l, _pc),
            6 => sub_ffce00_part6(&mut l, _pc),
            7 => sub_ffce00_part7(&mut l, _pc),
            8 => sub_ffce00_part8(&mut l, _pc),
            9 => sub_ffce00_part9(&mut l, _pc),
            10 => sub_ffce00_part10(&mut l, _pc),
            11 => sub_ffce00_part11(&mut l, _pc),
            12 => sub_ffce00_part12(&mut l, _pc),
            13 => sub_ffce00_part13(&mut l, _pc),
            14 => sub_ffce00_part14(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
