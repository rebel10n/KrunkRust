// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/collector.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x2d1b50 | source=crates/kr-app/src/play/collector.rs:12 | blocks=107 | chunks=3
#[allow(dead_code)]
struct Locals2D1B50 {
    a1: i64,
    dest: i64,
    result: i8,
    size: u64,
    src: i64,
    v10: u64,
    v11: i32,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u8,
    v3: u64,
    v30: u64,
    v31: u64,
    v32: i32,
    v33: i64,
    v34: i64,
    v35: f64,
    v36: i64,
    v37: u64,
    v38: u64,
    v4: i64,
    v40: u64,
    v41: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i32,
    _ret: i8,
}

// split-helper 1/3 | addr=0x2d1b50 | source=crates/kr-app/src/play/collector.rs:12 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2d1b50_part0(l: &mut Locals2D1B50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62c670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = (l.a1.wrapping_add(86448_i64));
            l.v3 = (__readfsqword(&[0_i64]) as u64);
            l.v38 = (((l.v3 as i64).wrapping_sub(4720_i64)) as u64);
            l.dest = ((l.v3 as i64).wrapping_sub(4712_i64));
            l.v4 = 39_i64;
            return Some(1);
        }
        1 => {
            return Some(if (2_i64 != 0_i64) { 2 } else { 106 });
        }
        2 => {
            l.result = (sub_62c670(&[l.v2]) as i8);
            return Some(if ((l.result as i64) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v9 = (l.v6 as i32);
            return Some(match l.v6 {
                2_i64 => 7, /* unrecovered variant at 0x2d1b50 */
                15_i64 => 28, /* unrecovered variant at 0x2d1b50 */
                29_i64 => 84, /* unrecovered variant at 0x2d1b50 */
                36_i64 => 92, /* unrecovered variant at 0x2d1b50 */
                37_i64 => 93, /* unrecovered variant at 0x2d1b50 */
                _ => 103, /* unrecovered default arm at 0x2d1b50 */
            });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v12 = (l.a1.wrapping_add(86520_i64));
            return Some(if (l.v12 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(64);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v13 = (l.a1.wrapping_add(86528_i64));
            return Some(if (l.v13 < 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_16c9a0(&[l.v7, l.v8, l.v6]);
            return Some(12);
        }
        12 => {
            return Some(if (l.v13 == 0_i64) { 13 } else { 19 });
        }
        13 => {
            l.v36 = 1_i64;
            l.v15 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v15 != (l.a1.wrapping_add(86424_i64))) { 14 } else { 16 });
        }
        14 => {
            return Some(26);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_18c310(&[(l.a1.wrapping_add(86424_i64))]);
            return Some(26);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v14 = malloc(&[(l.a1.wrapping_add(86528_i64))]);
            return Some(if (l.v14 == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(82);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v36 = l.v14;
            let _ = memcpy(&[l.v14, l.v12, l.v13]);
            l.v15 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v15 == (l.a1.wrapping_add(86424_i64))) { 23 } else { 25 });
        }
        23 => {
            return Some(17);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v16 = (l.a1.wrapping_add(86432_i64));
            l.v17 = (l.v15.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v16.wrapping_add(l.v17)), -9223372036854775803_i64);
            let _ = ((l.v16.wrapping_add((l.v17.wrapping_add(8_i64)))), l.v13);
            let _ = ((l.v16.wrapping_add((l.v17.wrapping_add(16_i64)))), l.v36);
            let _ = ((l.v16.wrapping_add((l.v17.wrapping_add(24_i64)))), l.v13);
            let _ = ((l.v16.wrapping_add((l.v17.wrapping_add(32_i64)))), 1_i64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v15.wrapping_add(1_i64)));
            l.v2 = (l.a1.wrapping_add(86448_i64));
            return Some(64);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v13 = l.v2;
            let _ = sub_b70a60(&[l.v41, 0_i64, 7_i64]);
            let _ = sub_b70d20(&[0_i64, 7_i64]);
            l.v19 = l.v41;
            return Some(if (l.v41 == -1_i64) { 29 } else { 35 });
        }
        29 => {
            l.v23 = -1_i64;
            l.v20 = ((l.v40 as i64) as u64);
            return Some(if ((l.a1.wrapping_add(86288_i64)) <= 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(40);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = free(&[(0_i64.wrapping_add(l.a1))]);
            return Some(40);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v20 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) == 0_i64) { 36 } else { 75 });
        }
        36 => {
            l.v37 = (1_i64 as u64);
            l.v20 = (0_i64 as u64);
            l.v23 = 0_i64;
            return Some(if ((l.a1.wrapping_add(86288_i64)) > 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(33);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x2d1b50 | source=crates/kr-app/src/play/collector.rs:12 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2d1b50_part1(l: &mut Locals2D1B50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6275f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f2740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.a1.wrapping_add(86288_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v37 as i64));
            let _ = ((l.a1.wrapping_add(86304_i64)), (l.v20 as i64));
            return Some(if (l.v19 > 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = free(&[l.src]);
            return Some(42);
        }
        42 => {
            l.v40 = ((l.v20 as i64) as u64);
            l.v24 = (sub_b68380(&[l.v18]) as f64);
            let _ = ((l.a1.wrapping_add(86984_i64)), (l.v24 as i64));
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v24 as i64));
            let _ = ((l.a1.wrapping_add(86976_i64)), sub_b68290(&[]));
            l.v26 = (0_i64.wrapping_add(l.a1));
            l.v2 = l.v13;
            return Some(if (l.v26 == (l.a1.wrapping_add(86424_i64))) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_18c310(&[(l.a1.wrapping_add(86424_i64))]);
            return Some(44);
        }
        44 => {
            let _ = (((l.a1.wrapping_add(86432_i64)).wrapping_add((l.v26.wrapping_shl((6_i64 as u32))))), -9223372036854775796_i64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v26.wrapping_add(1_i64)));
            l.v9 = (15_i64 as i32);
            return Some(if ((l.a1.wrapping_add(57440_i64)) != 2_i64) { 45 } else { 63 });
        }
        45 => {
            l.v27 = (0_i64.wrapping_add(l.a1));
            l.v28 = (l.a1.wrapping_add(85656_i64));
            l.v29 = (__readfsbyte(&[4294962720_i64]) as u8);
            return Some(if ((l.v29 as i64) != 0_i64) { 46 } else { 52 });
        }
        46 => {
            return Some(if ((l.v29 as i64) != 1_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_225610(&[0_i64]);
            return Some(48);
        }
        48 => {
            l.v33 = (l.a1.wrapping_add(85656_i64));
            l.v34 = (0_i64.wrapping_add(l.a1));
            let _ = sub_182f040(&[(l.v38 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294962720_i64, 0_i64]);
            l.v27 = l.v34;
            l.v28 = l.v33;
            l.v2 = l.v13;
            return Some(if (__readfsqword(&[4294962576_i64]) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(51);
        }
        51 => {
            return Some(56);
        }
        52 => {
            return Some(if (__readfsqword(&[4294962576_i64]) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(50);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = __writefsqword(&[4294962576_i64, -1_i64]);
            return Some(if (__readfsdword(&[4294962584_i64]) == 2_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_6275f0(&[l.v41, l.v27, l.v28]);
            let _ = memcpy(&[l.dest, l.v41, 136_i64]);
            return Some(58);
        }
        58 => {
            let _ = ((l.v30 as i64), sub_b68380(&[l.v25]));
            let _ = __writefsqword(&[4294962584_i64, 1_i64]);
            let _ = __writefsqword(&[4294962592_i64, (l.v30 as i64)]);
            let _ = __incfsqword(&[4294962576_i64]);
            let _ = sub_631200(&[l.v41, (l.a1.wrapping_add(57440_i64)), 0_i64, 40_i64]);
            return Some(if (l.v41 > 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[l.src]);
            return Some(60);
        }
        60 => {
            let _ = sub_6f2740(&[(l.a1.wrapping_add(57440_i64)), 0_i64, 17_i64, 8_i64, 0_i64]);
            let _ = sub_631200(&[l.v41, (l.a1.wrapping_add(57440_i64)), 0_i64, 40_i64]);
            return Some(if (l.v41 > 0_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = free(&[l.src]);
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v31 = ((l.a1.wrapping_add(86480_i64)) as u64);
            l.v32 = (38_i64 as i32);
            return Some(if ((l.v31 as i64) < 39_i64) { 65 } else { 66 });
        }
        65 => {
            l.v32 = ((0_i64.wrapping_add((l.v31 as i64))) as i32);
            return Some(66);
        }
        66 => {
            l.result = (2_i64 as i8);
            return Some(if ((l.v32 as i64) == (l.v9 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.a1.wrapping_add(86505_i64)), (l.result as i64));
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if (((l.v4.wrapping_neg()).wrapping_neg()) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(1);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v21 = l.src;
            l.v22 = malloc(&[(l.size as i64)]);
            return Some(if (l.v22 != 0_i64) { 76 } else { 81 });
        }
        76 => {
            l.v37 = (l.v22 as u64);
            let _ = memcpy(&[l.v22, l.v21, (l.v20 as i64)]);
            l.v23 = (l.v20 as i64);
            return Some(if ((l.a1.wrapping_add(86288_i64)) > 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(33);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x2d1b50 | source=crates/kr-app/src/play/collector.rs:12 | blocks=80..107
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2d1b50_part2(l: &mut Locals2D1B50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_2d20b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_16c973(&[1_i64, (l.v20 as i64)]);
            return Some(82);
        }
        82 => {
            l.v35 = (sub_16c973(&[1_i64, l.v13]) as f64);
            l._ret = (sub_2d20b0(&[(l.v35 as i64)]) as i8);
            return None;
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.a1.wrapping_add(85749_i64)) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(64);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.result = (4_i64 as i8);
            return Some(if ((l.a1.wrapping_add(86480_i64)) != 29_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(70);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(68);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if (((l.a1.wrapping_add(86568_i64)) != 0_i64) || ((((l.a1.wrapping_add(85352_i64)) == 7_i64) && (bcmp(&[(l.a1.wrapping_add(85344_i64)), 0_i64, 7_i64]) == 0_i64)) || ((0_i64.wrapping_add(l.a1)) != 0_i64))) { 94 } else { 96 });
        }
        94 => {
            return Some(64);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v10 = ((l.a1.wrapping_add(86480_i64)) as u64);
            l.v11 = (38_i64 as i32);
            return Some(if ((l.v10 as i64) <= 38_i64) { 97 } else { 98 });
        }
        97 => {
            l.v11 = ((0_i64.wrapping_add((l.v10 as i64))) as i32);
            return Some(98);
        }
        98 => {
            l.result = (4_i64 as i8);
            return Some(if ((l.v11 as i64) != (l.v9 as i64)) { 99 } else { 101 });
        }
        99 => {
            return Some(70);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(68);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(64);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(1);
        }
        106 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2d1b50 | size=1367B | source=crates/kr-app/src/play/collector.rs:12
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2d1b50(mut a1: i64) -> i8 {
    let mut l = Locals2D1B50 {
        a1,
        dest: 0_i64,
        result: 0_i8,
        size: 0_u64,
        src: 0_i64,
        v10: 0_u64,
        v11: 0_i32,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u8,
        v3: 0_u64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i32,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2d1b50_part0(&mut l, _pc),
            1 => sub_2d1b50_part1(&mut l, _pc),
            2 => sub_2d1b50_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x625eb0 | source=crates/kr-app/src/play/collector.rs:185 | blocks=121 | chunks=4
#[allow(dead_code)]
struct Locals625EB0 {
    a1: i64,
    a2: i64,
    a3: f64,
    ptr: i64,
    result: i8,
    v10: i128,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i128,
    v15: i128,
    v16: i128,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i32,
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
    v34: i8,
    v35: f64,
    v36: i8,
    v37: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: i128,
    v6: f64,
    v7: i64,
    v8: u64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/4 | addr=0x625eb0 | source=crates/kr-app/src/play/collector.rs:185 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_625eb0_part0(l: &mut Locals625EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v39;
            // __m256i v51;
            l.v46 = l.a2;
            return Some(match (l.a1.wrapping_add(84_i64)) {
                0_i64 => 2, /* unrecovered variant at 0x625eb0 */
                1_i64 => 4, /* unrecovered variant at 0x625eb0 */
                2_i64 => 5, /* unrecovered variant at 0x625eb0 */
                3_i64 => 6, /* unrecovered variant at 0x625eb0 */
                4_i64 => 8, /* unrecovered variant at 0x625eb0 */
                _ => 10, /* unrecovered default arm at 0x625eb0 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = ((l.a1.wrapping_add(72_i64)), 21474836480_i64);
            let _ = ((l.a1.wrapping_add(80_i64)), 0_i64);
            return Some(78);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(5);
        }
        5 => {
            let _ = BUG(&[]);
            return Some(6);
        }
        6 => {
            return Some(100);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(13);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 93 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_5eb560(&[l.ptr, (l.a1.wrapping_add(88_i64)), l.v46]);
            l.v17 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 14 } else { 16 });
        }
        14 => {
            l.result = (1_i64 as i8);
            l.v34 = (4_i64 as i8);
            return Some(102);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v18 = (l.ptr.wrapping_add(1_i64));
            l.v37 = (0_i64.wrapping_add(1_i64));
            l.v47 = (0_i64.wrapping_add(0_i64));
            l.v19 = (0_i64.wrapping_add(3_i64));
            l.v45 = (0_i64.wrapping_add(2_i64));
            l.v20 = (l.v40 as i32);
            let _ = sub_5e8e10(&[(l.a1.wrapping_add(88_i64))]);
            return Some(if (l.v17 == -1_i64) { 17 } else { 21 });
        }
        17 => {
            l.v21 = l.v47;
            return Some(if (l.v18 != 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(57);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(59);
        }
        21 => {
            return Some(if (((l.v20 as i64) | 4_i64) == 204_i64) { 22 } else { 45 });
        }
        22 => {
            l.v27 = l.v45;
            return Some(if (l.v17 != 0_i64) { 23 } else { 24 });
        }
        23 => {
            let _ = free(&[l.v18]);
            return Some(24);
        }
        24 => {
            return Some(if (l.v19 != 0_i64) { 25 } else { 32 });
        }
        25 => {
            l.v28 = (l.v27.wrapping_add(4_i64));
            return Some(26);
        }
        26 => {
            return Some(if ((l.v28.wrapping_sub(4_i64)) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = free(&[(l.v28.wrapping_sub(3_i64))]);
            return Some(28);
        }
        28 => {
            return Some(if ((l.v28.wrapping_sub(1_i64)) != 0_i64) { 29 } else { 30 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v28 = (l.v28 as i64).wrapping_add(6_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v19 != 0_i64) { 26 } else { 31 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (l.v37 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = free(&[l.v27]);
            return Some(34);
        }
        34 => {
            let _ = sub_5946b0(&[(l.a1.wrapping_add(1512_i64))]);
            l.v29 = (l.a1.wrapping_add(48_i64));
            return Some(if (l.v29 != 0_i64) { 35 } else { 36 });
        }
        35 => {
            l.v30 = (l.a1.wrapping_add(56_i64));
            l.v31 = (l.a1.wrapping_add(64_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v30);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v40 = l.v29;
            l.v41 = l.v30;
            l.v32 = (0_i64.wrapping_add(1_i64));
            return Some(37);
        }
        36 => {
            l.v32 = 0_i64;
            l.v31 = 0_i64;
            return Some(37);
        }
        37 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v32);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v32);
            l.v42 = l.v31;
            return Some(38);
        }
        38 => {
            return Some(if true { 39 } else { 43 });
        }
        39 => {
            let _ = sub_17772f0(&[(l.v50 as i64), l.ptr]);
            return Some(if ((l.v50 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x625eb0 | source=crates/kr-app/src/play/collector.rs:185 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_625eb0_part1(l: &mut Locals625EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = sub_594a30(&[(l.v50 as i64)]);
            return Some(38);
        }
        43 => {
            return Some(71);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v21 = l.v45;
            return Some(if (l.v17 != 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = free(&[l.v18]);
            return Some(47);
        }
        47 => {
            return Some(if (l.v19 != 0_i64) { 48 } else { 55 });
        }
        48 => {
            l.v22 = (l.v21.wrapping_add(4_i64));
            return Some(49);
        }
        49 => {
            return Some(if ((l.v22.wrapping_sub(4_i64)) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = free(&[(l.v22.wrapping_sub(3_i64))]);
            return Some(51);
        }
        51 => {
            return Some(if ((l.v22.wrapping_sub(1_i64)) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v22 = (l.v22 as i64).wrapping_add(6_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v19 != 0_i64) { 49 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if (l.v37 != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = free(&[l.v21]);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_5946b0(&[(l.a1.wrapping_add(1512_i64))]);
            return Some(if (((l.a1.wrapping_add(80_i64)) & 1_i64) != 0_i64) { 60 } else { 77 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v23 = (l.a1.wrapping_add(48_i64));
            return Some(if (l.v23 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v24 = (l.a1.wrapping_add(56_i64));
            l.v25 = (l.a1.wrapping_add(64_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v24);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v40 = l.v23;
            l.v41 = l.v24;
            l.v26 = (0_i64.wrapping_add(1_i64));
            return Some(64);
        }
        63 => {
            l.v26 = 0_i64;
            l.v25 = 0_i64;
            return Some(64);
        }
        64 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v26);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v26);
            l.v42 = l.v25;
            return Some(65);
        }
        65 => {
            return Some(if true { 66 } else { 70 });
        }
        66 => {
            let _ = sub_17772f0(&[(l.v50 as i64), l.ptr]);
            return Some(if ((l.v50 as i64) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(70);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_594a30(&[(l.v50 as i64)]);
            return Some(65);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if (l.a1 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = free(&[(l.a1.wrapping_add(8_i64))]);
            return Some(73);
        }
        73 => {
            return Some(if ((l.a1.wrapping_add(24_i64)) != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[(l.a1.wrapping_add(32_i64))]);
            return Some(75);
        }
        75 => {
            l.v34 = (1_i64 as i8);
            l.result = (0_i64 as i8);
            return Some(102);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v4 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v4 > (l.a1.wrapping_add(76_i64))) { 79 } else { 81 });
        }
        79 => {
            return Some(61);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x625eb0 | source=crates/kr-app/src/play/collector.rs:185 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_625eb0_part2(l: &mut Locals625EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_626590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = ((l.a1.wrapping_add(80_i64)), (if (l.v4 == -1_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.a1.wrapping_add(72_i64)), (l.v4.wrapping_add(1_i64)));
            return Some(if (l.v4 != 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(93);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v10 = ((l.a1.wrapping_add(8_i64)) as i128);
            let _ = ((l.a1.wrapping_add(1544_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(1552_i64)), 12_i64);
            let _ = ((l.a1.wrapping_add(1560_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(1568_i64)), 25_i64);
            let _ = ((l.a1.wrapping_add(1576_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(1584_i64)), 10_i64);
            let _ = ((l.a1.wrapping_add(1592_i64)), (l.v10 as i64));
            l.v11 = (l.a1.wrapping_add(32_i64));
            l.v12 = (l.a1.wrapping_add(40_i64));
            return Some(if ((l.a1.wrapping_add(64_i64)) != 0_i64) { 86 } else { 89 });
        }
        86 => {
            l.v13 = (l.a1.wrapping_add(48_i64));
            return Some(if (l.v13 == 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(88);
        }
        88 => {
            let _ = sub_613350(&[l.ptr, l.v13, (l.a1.wrapping_add(56_i64))]);
            return Some(90);
        }
        89 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(90);
        }
        90 => {
            l.v14 = (l.ptr as i128);
            let _ = ((l.a1.wrapping_add(1536_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(1520_i64)), (l.v14 as i64));
            let _ = ((l.a1.wrapping_add(1512_i64)), 5_i64);
            let _ = ((l.v48 as i64), 0_i64);
            let _ = (((l.v48 as i64).wrapping_add(1_i64)), 1_i64);
            l.v49 = 0_i64;
            l.v44 = 1610612768_i64;
            let _ = ((l.v43.wrapping_add(0_i64)), (l.v48 as i64));
            let _ = ((l.v43.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[(l.a1.wrapping_add(1512_i64)), l.v43]) != 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v36 as i64), 0_i64, 0_i64]);
            return Some(92);
        }
        92 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v49);
            l.v15 = ((l.v48 as i64) as i128);
            let _ = memset(&[(0_i64.wrapping_add(1_i64)), 2_i64, 24_i64]);
            l.v50 = ((l.v48 as i64) as i128);
            l.v16 = (0_i64 as i128);
            let _ = (0_i64, 0_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(104_i64)), (l.v16 as i64));
            let _ = ((l.a1.wrapping_add(88_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(136_i64)), l.v11);
            let _ = ((l.a1.wrapping_add(144_i64)), l.v12);
            let _ = ((l.a1.wrapping_add(152_i64)), (l.a1.wrapping_add(1544_i64)));
            let _ = ((l.a1.wrapping_add(160_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(192_i64)), 0_i64);
            return Some(11);
        }
        93 => {
            l.v5 = malloc(&[1_i64]);
            return Some(if (l.v5 != 0_i64) { 94 } else { 119 });
        }
        94 => {
            let _ = (l.v5, 114_i64);
            let _ = ((l.v43.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v43.wrapping_add(1_i64)), l.v5);
            l.v44 = 1_i64;
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v4);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = sub_5944d0(&[(l.v50 as i64), (l.a1.wrapping_add(48_i64)), l.v43, l.ptr]);
            return Some(if ((l.v50 as i64) != 255_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = sub_5946b0(&[(l.v50 as i64)]);
            return Some(96);
        }
        96 => {
            let _ = sub_1fa2620(&[(l.v4.wrapping_sub(1_i64)), ((2.0_f64).to_bits() as i64)]);
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 97 } else { 98 });
        }
        97 => {
            l.v7 = __readfsqword(&[4294965408_i64]);
            l.v8 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(99);
        }
        98 => {
            l.v37 = (l.v6 as i64);
            l.v7 = sub_a6f8f0(&[]);
            l.v6 = (l.v37 as f64);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(99);
        }
        99 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v8 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v7 ^ ((l.v7.wrapping_shl((23_i64 as u32))) ^ ((l.v8 as i64) ^ (((l.v8 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v7 ^ (l.v7.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.a3 = ((((l.v6 as i64).wrapping_add(((((l.v8 as i64).wrapping_add(l.v7)).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64))))).wrapping_mul(((5000.0_f64).to_bits() as i64))) as f64);
            let _ = ((l.a1.wrapping_add(88_i64)), (l.a3 as i64));
            let _ = ((l.a1.wrapping_add(200_i64)), 0_i64);
            return Some(100);
        }
        100 => {
            return Some(if (sub_626590(&[(l.a3 as i64)]) != 0_i64) { 101 } else { 104 });
        }
        101 => {
            l.result = (1_i64 as i8);
            l.v34 = (3_i64 as i8);
            return Some(102);
        }
        102 => {
            let _ = ((l.a1.wrapping_add(84_i64)), (l.v34 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(if ((l.a1.wrapping_add(200_i64)) == 3_i64) { 105 } else { 117 });
        }
        105 => {
            let _ = sub_19d3120(&[(l.a1.wrapping_add(96_i64))]);
            return Some(if ((l.a1.wrapping_add(96_i64)) != 0_i64) { 106 } else { 109 });
        }
        106 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(104_i64))]) == 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = sub_19bfb10(&[(l.a1.wrapping_add(104_i64))]);
            return Some(108);
        }
        108 => {
            return Some(112);
        }
        109 => {
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(104_i64))]) == 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = sub_19bf9c0(&[(l.a1.wrapping_add(104_i64))]);
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.a1.wrapping_add(112_i64)) != 0_i64) { 113 } else { 116 });
        }
        113 => {
            l.v9 = (l.a1.wrapping_add(152_i64));
            return Some(if (l.v9 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = (l.a1.wrapping_add(160_i64));
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(85);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v35 = (sub_16c973(&[1_i64, 1_i64]) as f64);
            l._ret = (sub_626590(&[(l.v35 as i64)]) as i8);
            return None;
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x625eb0 | source=crates/kr-app/src/play/collector.rs:185 | blocks=120..121
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_625eb0_part3(l: &mut Locals625EB0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x625eb0 | size=1752B | source=crates/kr-app/src/play/collector.rs:185
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_625eb0(mut a1: i64, mut a2: i64, mut a3: f64) -> i8 {
    let mut l = Locals625EB0 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i128,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i128,
        v15: 0_i128,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i32,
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
        v34: 0_i8,
        v35: 0.0_f64,
        v36: 0_i8,
        v37: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v6: 0.0_f64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_625eb0_part0(&mut l, _pc),
            1 => sub_625eb0_part1(&mut l, _pc),
            2 => sub_625eb0_part2(&mut l, _pc),
            3 => sub_625eb0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
