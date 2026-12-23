// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/airdrop.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x103b530 | source=crates/kr-sim/src/world/airdrop.rs:134 | blocks=116 | chunks=3
#[allow(dead_code)]
struct Locals103B530 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    src: i64,
    srca: i64,
    srcb: i64,
    v10: i64,
    v11: i8,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u8,
    v17: u8,
    v18: i64,
    v19: bool,
    v20: i8,
    v21: i64,
    v22: i8,
    v23: i8,
    v24: i64,
    v25: i8,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: f64,
    v35: u64,
    v36: i64,
    v37: f64,
    v38: bool,
    v39: i64,
    v40: u64,
    v41: u64,
    v42: i64,
    v43: u8,
    v44: f64,
    v45: i64,
    v46: u8,
    v47: i64,
    v48: i64,
    v49: i128,
    v50: i128,
    v51: f64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: f64,
    v57: i64,
    v58: u8,
    v6: i64,
    v62: i64,
    v63: f64,
    v64: i128,
    v65: i128,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v8: f64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0x103b530 | source=crates/kr-sim/src/world/airdrop.rs:134 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_103b530_part0(l: &mut Locals103B530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ca520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v6 = l.a1;
            l.v69 = l.a2;
            l.v7 = (l.a2.wrapping_add(1_i64));
            l.v64 = ((l.a2.wrapping_add(1_i64)) as i128);
            l.v62 = (l.a2.wrapping_add(4_i64));
            l.v8 = ((l.a2.wrapping_add(5_i64)) as f64);
            l.v9 = (l.a1.wrapping_add(8_i64));
            l.v10 = (l.v6.wrapping_add(16_i64));
            return Some(if (l.v10 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v58 = ((l.v6.wrapping_add(48_i64)) as u8);
            return Some(29);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.a6 = ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((336_i64.wrapping_mul(l.v10)).wrapping_sub(336_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 3_i64);
            return Some(if (((336_i64.wrapping_mul(l.v10)).wrapping_sub(336_i64)) < 1008_i64) { 4 } else { 11 });
        }
        4 => {
            l.v11 = (0_i64 as i8);
            l.v12 = l.v9;
            l.v13 = 0_i64;
            return Some(5);
        }
        5 => {
            l.v24 = (336_i64.wrapping_mul(l.a6));
            l.a6 = 0_i64;
            return Some(6);
        }
        6 => {
            l.v25 = ((l.v12.wrapping_add((l.a6.wrapping_add(328_i64)))) as i8);
            return Some(if ((l.v25 as i64) == 0_i64) { 7 } else { 8 });
        }
        7 => {
            l.a5 = l.v13;
            return Some(8);
        }
        8 => {
            l.v13 = (l.v13.wrapping_add(1_i64));
            l.v11 = (((l.v11 as i64) | ((l.v25 as i64) ^ 1_i64)) as i8);
            l.a6 = (l.a6 as i64).wrapping_add(336_i64);
            return Some(if (l.v24 != l.a6) { 6 } else { 9 });
        }
        9 => {
            return Some(25);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v14 = l.v6;
            l.v11 = (0_i64 as i8);
            l.v12 = l.v9;
            l.v13 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v15 = l.v13;
            l.v16 = ((l.v12.wrapping_add(328_i64)) as u8);
            l.v17 = ((l.v12.wrapping_add(664_i64)) as u8);
            return Some(if ((l.v16 as i64) == 0_i64) { 13 } else { 14 });
        }
        13 => {
            l.a5 = l.v15;
            return Some(14);
        }
        14 => {
            l.v18 = (l.v15.wrapping_add(1_i64));
            return Some(if ((l.v17 as i64) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v18 = l.a5;
            return Some(16);
        }
        16 => {
            l.v19 = ((if (((l.v16 as i64) & (l.v17 as i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = ((l.v12.wrapping_add(1000_i64)) as i8);
            l.v21 = (l.v15.wrapping_add(2_i64));
            return Some(if ((l.v20 as i64) != 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v21 = l.v18;
            return Some(18);
        }
        18 => {
            l.v22 = (((l.v20 as i64) ^ 1_i64) as i8);
            l.v13 = (l.v15.wrapping_add(1_i64));
            l.v23 = ((l.v12.wrapping_add(1336_i64)) as i8);
            l.v12 = (l.v12 as i64).wrapping_add(1344_i64);
            l.a5 = (l.v15.wrapping_add(3_i64));
            return Some(if ((l.v23 as i64) != 0_i64) { 19 } else { 20 });
        }
        19 => {
            l.a5 = l.v21;
            return Some(20);
        }
        20 => {
            l.v11 = (((l.v11 as i64) | ((l.v19 as i64) | ((l.v22 as i64) | ((l.v23 as i64) ^ 1_i64)))) as i8);
            return Some(if (l.v13 != ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((336_i64.wrapping_mul(l.v10)).wrapping_sub(336_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & -4_i64)) { 12 } else { 21 });
        }
        21 => {
            l.v6 = l.v14;
            return Some(if (((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((336_i64.wrapping_mul(l.v10)).wrapping_sub(336_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(5);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v58 = ((l.v6.wrapping_add(48_i64)) as u8);
            return Some(if (((l.v11 as i64) & 1_i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            l.v26 = l.v10;
            l.v10 = l.a5;
            return Some(35);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if (l.v10 == l.v6) { 30 } else { 31 });
        }
        30 => {
            l.v63 = ((l.v8 as i64) as f64);
            l.v67 = l.v7;
            let _ = sub_1ca520(&[0_i64]);
            l.v7 = l.v67;
            l.v8 = ((l.v63 as i64) as f64);
            l.v9 = (l.v6.wrapping_add(8_i64));
            return Some(31);
        }
        31 => {
            l.v27 = (336_i64.wrapping_mul(l.v10));
            let _ = ((l.v9.wrapping_add(l.v27)), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(32_i64)))), 2_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(168_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(176_i64)))), 1_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(200_i64)))), 7_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(208_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(224_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(240_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(256_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(272_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(288_i64)))), 4587366580439587226_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(296_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(312_i64)))), 4659365240654266368_i64);
            l.v26 = (l.v10.wrapping_add(1_i64));
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(320_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(327_i64)))), 0_i64);
            let _ = ((l.v6.wrapping_add(16_i64)), (l.v10.wrapping_add(1_i64)));
            return Some(if (l.v10 == -1_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(34);
        }
        34 => {
            let _ = ((l.v9.wrapping_add((l.v27.wrapping_add(208_i64)))), l.v26);
            return Some(35);
        }
        35 => {
            l.v68 = l.v6;
            return Some(if (l.v10 >= l.v26) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(37);
        }
        37 => {
            l.v28 = (l.v9.wrapping_add((336_i64.wrapping_mul(l.v10))));
            let _ = ((l.v28.wrapping_add(216_i64)), (l.v64 as i64));
            let _ = ((l.v28.wrapping_add(29_i64)), l.v62);
            let _ = (l.v28, 0_i64);
            let _ = ((l.v28.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(34_i64)), 4618441417868443648_i64);
            let _ = ((l.v28.wrapping_add(164_i64)), 1_i64);
            l.v29 = (l.v8 as i64);
            return Some(if ((l.v8 as i64) < ((0.0_f64).to_bits() as i64)) { 38 } else { 39 });
        }
        38 => {
            l.v29 = 0_i64;
            return Some(39);
        }
        39 => {
            l.v30 = -1_i64;
            return Some(if ((l.v8 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x103b530 | source=crates/kr-sim/src/world/airdrop.rs:134 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_103b530_part1(l: &mut Locals103B530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v30 = l.v29;
            return Some(41);
        }
        41 => {
            let _ = ((l.v28.wrapping_add(35_i64)), l.v7);
            let _ = ((l.v28.wrapping_add(36_i64)), 4587366580439587226_i64);
            return Some(if ((l.v8 as i64) == ((0.0_f64).to_bits() as i64)) { 42 } else { 43 });
        }
        42 => {
            l.v30 = 0_i64;
            return Some(43);
        }
        43 => {
            let _ = ((l.v28.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(37_i64)), l.v30);
            return Some(if (0_i64 != 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.v65 as i64), 0_i64);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            return Some(45);
        }
        45 => {
            l.v31 = (0_i64 as u64);
            l.v32 = ((l.v28.wrapping_add(37_i64)) as u64);
            l.v33 = (0_i64.wrapping_add(((l.v32 as i64).wrapping_shl((7_i64 as u32)))));
            return Some(if ((l.v32 as i64) >= 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = ((l.v28.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(330_i64)), 0_i64);
            return Some(61);
        }
        47 => {
            l.v34 = ((l.v33.wrapping_add(96_i64)) as f64);
            return Some(if ((l.v34 as i64) == ((0.0_f64).to_bits() as i64)) { 48 } else { 49 });
        }
        48 => {
            l.v34 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(49);
        }
        49 => {
            let _ = ((l.v28.wrapping_add(38_i64)), (l.v34 as i64));
            let _ = ((l.v28.wrapping_add(330_i64)), (l.v33.wrapping_add(121_i64)));
            l.v35 = ((l.v33.wrapping_add(32_i64)) as u64);
            return Some(if ((l.v35 as i64) != 0_i64) { 50 } else { 60 });
        }
        50 => {
            l.src = (l.v33.wrapping_add(24_i64));
            l.v36 = malloc(&[0_i64]);
            return Some(if (l.v36 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(92);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v10 = l.v36;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(if ((l.v35 as i64) != -1_i64) { 54 } else { 59 });
        }
        54 => {
            return Some(if ((l.v28.wrapping_add(21_i64)) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(68);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(66);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v35 = (4_i64 as u64);
            l.v39 = malloc(&[0_i64]);
            return Some(if (l.v39 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(33);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v10 = l.v39;
            let _ = (l.v39, 1886351940_i64);
            return Some(if ((l.v28.wrapping_add(21_i64)) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v28.wrapping_add(22_i64))]); 0_i64 })]);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.v28.wrapping_add(21_i64)), (l.v35 as i64));
            let _ = ((l.v28.wrapping_add(22_i64)), l.v10);
            let _ = ((l.v28.wrapping_add(23_i64)), (l.v35 as i64));
            return Some(if ((l.v32 as i64) >= (l.v31 as i64)) { 69 } else { 70 });
        }
        69 => {
            l.v38 = (0_i64 != 0_i64);
            return Some(71);
        }
        70 => {
            l.v37 = ((l.v33.wrapping_add(88_i64)) as f64);
            l.v38 = ((if ((l.v37 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(71);
        }
        71 => {
            l.v40 = ((l.v37 as i64) as u64);
            return Some(if ((l.v37 as i64) < ((0.0_f64).to_bits() as i64)) { 72 } else { 73 });
        }
        72 => {
            l.v40 = (0_i64 as u64);
            return Some(73);
        }
        73 => {
            l.v41 = (-1_i64 as u64);
            return Some(if ((l.v37 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 74 } else { 75 });
        }
        74 => {
            l.v41 = ((l.v40 as i64) as u64);
            return Some(75);
        }
        75 => {
            return Some(if (!((l.v38 as i64) != 0_i64)) { 76 } else { 77 });
        }
        76 => {
            l.v41 = (0_i64 as u64);
            return Some(77);
        }
        77 => {
            return Some(if ((l.v41 as i64) > 6_i64) { 78 } else { 79 });
        }
        78 => {
            l.v42 = 0_i64;
            return Some(80);
        }
        79 => {
            l.v42 = (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v41 as i64))).wrapping_add(2_i64))));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x103b530 | source=crates/kr-sim/src/world/airdrop.rs:134 | blocks=80..116
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_103b530_part2(l: &mut Locals103B530, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_103be00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c9440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v43 = ((l.v58 as i64) as u8);
            let _ = ((l.v28.wrapping_add(24_i64)), l.v42);
            let _ = ((l.v28.wrapping_add(25_i64)), 7_i64);
            return Some(if ((l.v32 as i64) < (l.v31 as i64)) { 81 } else { 102 });
        }
        81 => {
            l.v44 = ((l.v33.wrapping_add(104_i64)) as f64);
            return Some(if ((l.v44 as i64) == ((0.0_f64).to_bits() as i64)) { 82 } else { 83 });
        }
        82 => {
            l.v44 = (((3250.0_f64).to_bits() as i64) as f64);
            return Some(83);
        }
        83 => {
            let _ = ((l.v28.wrapping_add(39_i64)), (l.v44 as i64));
            return Some(if ((l.v58 as i64) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(106);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = ((l.v28.wrapping_add(40_i64)), 0_i64);
            l.v45 = (l.v28.wrapping_add(30_i64));
            l.v46 = ((l.v28.wrapping_add(330_i64)) as u8);
            return Some(if ((l.v33.wrapping_add(64_i64)) != -1_i64) { 87 } else { 99 });
        }
        87 => {
            l.v35 = ((l.v33.wrapping_add(80_i64)) as u64);
            return Some(if ((l.v35 as i64) != 0_i64) { 88 } else { 94 });
        }
        88 => {
            l.srca = (l.v28.wrapping_add(30_i64));
            l.v47 = (l.v33.wrapping_add(72_i64));
            l.v48 = malloc(&[0_i64]);
            return Some(if (l.v48 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            l.v10 = l.v48;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v58 as i64) as u8);
            l.v45 = l.srca;
            return Some(95);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v55 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            l.v52 = (((((l.v52 as i64) >> 8) << 8) | ((sub_103be00(&[0_i64]) as u8) as i64)));
            l._ret = (l.v52 as i8);
            return None;
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v10 = 1_i64;
            l.v35 = (0_i64 as u64);
            return Some(95);
        }
        95 => {
            let _ = ((l.v49 as i64), 0_i64);
            l.v65 = (0_i64 as i128);
            l.v66 = 0_i64;
            return Some(if (((l.v28.wrapping_add(8_i64)) != 2_i64) && ((l.v28.wrapping_add(6_i64)) > 0_i64)) { 96 } else { 97 });
        }
        96 => {
            l.srcb = l.v45;
            let _ = free(&[({ let _ = (0_i64, [(l.v28.wrapping_add(7_i64))]); 0_i64 })]);
            let _ = ((l.v49 as i64), 0_i64);
            l.v45 = l.srcb;
            l.v43 = ((l.v58 as i64) as u8);
            return Some(97);
        }
        97 => {
            let _ = ((l.v28.wrapping_add(4_i64)), (l.v46 as i64));
            let _ = ((l.v28.wrapping_add(5_i64)), 4602678819172646912_i64);
            let _ = ((l.v28.wrapping_add(6_i64)), (l.v35 as i64));
            let _ = ((l.v28.wrapping_add(7_i64)), l.v10);
            let _ = ((l.v28.wrapping_add(8_i64)), (l.v35 as i64));
            let _ = ((l.v28.wrapping_add(72_i64)), (l.v64 as i64));
            let _ = ((l.v28.wrapping_add(11_i64)), l.v62);
            let _ = ((l.v28.wrapping_add(6_i64)), (l.v65 as i64));
            let _ = ((l.v28.wrapping_add(14_i64)), l.v66);
            let _ = ((l.v28.wrapping_add(15_i64)), l.v45);
            let _ = ((l.v50 as i64), 0_i64);
            let _ = (((l.v50 as i64).wrapping_add(1_i64)), ((-1.5_f64).to_bits() as i64));
            let _ = (((l.v49 as i64).wrapping_add(1_i64)), ((1.570796326794897_f64).to_bits() as i64));
            let _ = ((l.v28.wrapping_add(8_i64)), (l.v50 as i64));
            let _ = ((l.v28.wrapping_add(9_i64)), (l.v49 as i64));
            let _ = ((l.v28.wrapping_add(80_i64)), 1_i64);
            let _ = ((l.v28.wrapping_add(162_i64)), (l.v46 as i64));
            return Some(106);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v35 = (-1_i64 as u64);
            return Some(95);
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = ((l.v28.wrapping_add(39_i64)), 4659365240654266368_i64);
            return Some(if ((l.v58 as i64) != 0_i64) { 103 } else { 105 });
        }
        103 => {
            let _ = ((l.v28.wrapping_add(40_i64)), 0_i64);
            l.v45 = (l.v28.wrapping_add(30_i64));
            l.v46 = ((l.v28.wrapping_add(330_i64)) as u8);
            return Some(100);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = ((l.v28.wrapping_add(26_i64)), l.v69);
            l.v51 = ((l.v28.wrapping_add(35_i64)) as f64);
            return Some(if ((l.v51 as i64) <= ((0.0_f64).to_bits() as i64)) { 107 } else { 110 });
        }
        107 => {
            let _ = ((l.v28.wrapping_add(329_i64)), 1_i64);
            return Some(if ((l.v28.wrapping_add(8_i64)) != 2_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = ((l.v28.wrapping_add(161_i64)), 1_i64);
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v52 = (((((l.v52 as i64) >> 8) << 8) | (((if ((l.v51 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if (((if ((l.v51 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.v43 as i64)) != 0_i64) { 111 } else { 114 });
        }
        111 => {
            l.v53 = l.v68;
            l.v54 = (l.v68.wrapping_add(40_i64));
            return Some(if (l.v54 == (l.v68.wrapping_add(24_i64))) { 112 } else { 113 });
        }
        112 => {
            let _ = sub_1c9440(&[(0_i64.wrapping_add(24_i64))]);
            return Some(113);
        }
        113 => {
            l.v52 = (l.v53.wrapping_add(32_i64));
            let _ = ((l.v52.wrapping_add((16_i64.wrapping_mul(l.v54)))), 0_i64);
            let _ = ((l.v53.wrapping_add(40_i64)), (l.v54.wrapping_add(1_i64)));
            return Some(114);
        }
        114 => {
            l._ret = (l.v52 as i8);
            return None;
        }
        115 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x103b530 | size=2252B | source=crates/kr-sim/src/world/airdrop.rs:134
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_103b530(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i8 {
    let mut l = Locals103B530 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        v10: 0_i64,
        v11: 0_i8,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u8,
        v17: 0_u8,
        v18: 0_i64,
        v19: false,
        v20: 0_i8,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_i8,
        v24: 0_i64,
        v25: 0_i8,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: false,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_u8,
        v44: 0.0_f64,
        v45: 0_i64,
        v46: 0_u8,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i128,
        v50: 0_i128,
        v51: 0.0_f64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0.0_f64,
        v57: 0_i64,
        v58: 0_u8,
        v6: 0_i64,
        v62: 0_i64,
        v63: 0.0_f64,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v8: 0.0_f64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_103b530_part0(&mut l, _pc),
            1 => sub_103b530_part1(&mut l, _pc),
            2 => sub_103b530_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
