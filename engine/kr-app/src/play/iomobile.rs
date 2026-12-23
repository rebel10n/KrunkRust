// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/iomobile.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x6d6fc0 | source=crates/kr-app/src/play/iomobile.rs:70 | blocks=114 | chunks=3
#[allow(dead_code)]
struct Locals6D6FC0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: bool,
    v29: f64,
    v30: i8,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: f64,
    v35: i8,
    v36: i64,
    v37: i64,
    v38: f64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i64,
    v48: f64,
    v49: i64,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i128,
    v57: i64,
    v58: i64,
    v6: i8,
    v60: i128,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i128,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x6d6fc0 | source=crates/kr-app/src/play/iomobile.rs:70 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6d6fc0_part0(l: &mut Locals6D6FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let SDWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6be820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_6b9aa0(&[0_i64, 0_i64]);
            l.v6 = ((l.v73.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v73.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 1 } else { 111 });
        }
        1 => {
            l.v60 = ((l.v73.wrapping_add(3_i64)) as i128);
            let _ = (l.ptr, (l.v73.wrapping_add(1_i64)));
            l.v8 = l.a2;
            return Some(if (sub_6be820(&[0_i64, 0_i64]) != 0_i64) { 2 } else { 3 });
        }
        2 => {
            l.v9 = ((l.v60 as i64).wrapping_add(1_i64));
            return Some(89);
        }
        3 => {
            return Some(if (((l.v60 as i64).wrapping_add(1_i64)) == 0_i64) { 4 } else { 9 });
        }
        4 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(109);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(107);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v20 = (l.v60 as i64);
            l.v21 = 0_i64;
            return Some(if (((l.v60 as i64).wrapping_add(1_i64)) >= (l.ptr.wrapping_add(0_i64))) { 10 } else { 11 });
        }
        10 => {
            l.v21 = (l.ptr.wrapping_add(0_i64));
            return Some(11);
        }
        11 => {
            let _ = ((l.v60 as i64), (((l.v60 as i64).wrapping_sub(l.v21)).wrapping_add(1_i64)));
            l.v9 = ((((l.v60 as i64).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg());
            l.v22 = (5_i64.wrapping_mul(l.v20));
            l.v23 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(((8_i64.wrapping_mul(l.v22)).wrapping_add(16_i64)))) as i128);
            let _ = (l.v71, ((l.ptr.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v22)))));
            let _ = ((l.v71.wrapping_add(2_i64)), (l.v23 as i64));
            l.v72 = ((l.ptr.wrapping_add(1_i64)).wrapping_add((l.v22.wrapping_add(4_i64))));
            return Some(if ((((l.v71.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 12 } else { 88 });
        }
        12 => {
            l.v53 = l.v9;
            return Some(if ((((l.v71.wrapping_add(0_i64)) as u8) as i64) == 7_i64) { 13 } else { 86 });
        }
        13 => {
            let _ = qmemcpy(&[l.v70, ((l.ptr.wrapping_add(1_i64)).wrapping_add(((8_i64.wrapping_mul(l.v22)).wrapping_add(8_i64)))), 24_i64]);
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 14 } else { 15 });
        }
        14 => {
            l.v51 = l.v57;
            l.v50 = ((l.v56 as i64) as i128);
            let _ = (l.v49, (l.v55 as i64));
            let _ = sub_62cab0(&[0_i64]);
            return Some(16);
        }
        15 => {
            l.v51 = l.v47;
            l.v50 = ((l.v46 as i64) as i128);
            let _ = (l.v49, (l.v45 as i64));
            let _ = sub_62d220(&[0_i64]);
            return Some(16);
        }
        16 => {
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 7_i64) { 17 } else { 34 });
        }
        17 => {
            l.v24 = (l.v49.wrapping_add(1_i64));
            let _ = sub_6490f0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 18 } else { 19 });
        }
        18 => {
            l.v44 = l.v57;
            l.v43 = ((l.v56 as i64) as i128);
            l.v42 = ((l.v55 as i64) as i128);
            let _ = sub_62cab0(&[0_i64]);
            return Some(20);
        }
        19 => {
            l.v44 = l.v47;
            l.v43 = ((l.v46 as i64) as i128);
            l.v42 = ((l.v45 as i64) as i128);
            let _ = sub_62d220(&[0_i64]);
            return Some(20);
        }
        20 => {
            return Some(if ((l.v42 as i64) == 6_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_631a50(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(23);
        }
        22 => {
            l.v61 = -1_i64;
            return Some(23);
        }
        23 => {
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_6490f0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v44 = l.v57;
            l.v43 = ((l.v56 as i64) as i128);
            l.v42 = ((l.v55 as i64) as i128);
            let _ = sub_62cab0(&[0_i64]);
            return Some(26);
        }
        25 => {
            l.v44 = l.v47;
            l.v43 = ((l.v46 as i64) as i128);
            l.v42 = ((l.v45 as i64) as i128);
            let _ = sub_62d220(&[0_i64]);
            return Some(26);
        }
        26 => {
            return Some(if ((l.v42 as i64) == 6_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_631a50(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(29);
        }
        28 => {
            l.v67 = -1_i64;
            return Some(29);
        }
        29 => {
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v24 != -1_i64) { 30 } else { 33 });
        }
        30 => {
            l.v28 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v28 as i64) != 0_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = free(&[0_i64]);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v27 = l.v67;
            l.v66 = l.v68;
            l.v64 = l.v69;
            l.v25 = l.v61;
            l.v26 = l.v62;
            l.v65 = l.v63;
            return Some(35);
        }
        34 => {
            l.v67 = -1_i64;
            l.v61 = -1_i64;
            l.v62 = l.v68;
            l.v65 = l.v69;
            l.v63 = l.v69;
            l.v25 = -1_i64;
            l.v26 = l.v68;
            let _ = sub_62cab0(&[0_i64]);
            l.v27 = -1_i64;
            return Some(35);
        }
        35 => {
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 36 } else { 37 });
        }
        36 => {
            l.v44 = l.v57;
            l.v43 = ((l.v56 as i64) as i128);
            l.v42 = ((l.v55 as i64) as i128);
            let _ = sub_62cab0(&[0_i64]);
            return Some(38);
        }
        37 => {
            l.v44 = l.v47;
            l.v43 = ((l.v46 as i64) as i128);
            l.v42 = ((l.v45 as i64) as i128);
            let _ = sub_62d220(&[0_i64]);
            return Some(38);
        }
        38 => {
            return Some(if ((l.v42 as i64) == 3_i64) { 39 } else { 40 });
        }
        39 => {
            l.v30 = (1_i64 as i8);
            l.v29 = (SDWORD2(&[(l.v42 as i64)]) as f64);
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x6d6fc0 | source=crates/kr-app/src/play/iomobile.rs:70 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6d6fc0_part1(l: &mut Locals6D6FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let SDWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v42 as i64) == 4_i64) { 41 } else { 42 });
        }
        41 => {
            l.v30 = (1_i64 as i8);
            l.v29 = (((l.v42 as i64).wrapping_add(1_i64)) as f64);
            return Some(43);
        }
        42 => {
            l.v30 = (0_i64 as i8);
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v29 as i64) == ((0.0_f64).to_bits() as i64)) { 45 } else { 46 });
        }
        45 => {
            l.v29 = (((50.0_f64).to_bits() as i64) as f64);
            return Some(46);
        }
        46 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 47 } else { 48 });
        }
        47 => {
            l.v29 = (((50.0_f64).to_bits() as i64) as f64);
            return Some(48);
        }
        48 => {
            l.v48 = ((l.v29 as i64) as f64);
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 49 } else { 50 });
        }
        49 => {
            l.v51 = l.v57;
            l.v50 = ((l.v56 as i64) as i128);
            let _ = (l.v49, (l.v55 as i64));
            let _ = sub_62cab0(&[0_i64]);
            return Some(51);
        }
        50 => {
            l.v51 = l.v47;
            l.v50 = ((l.v46 as i64) as i128);
            let _ = (l.v49, (l.v45 as i64));
            let _ = sub_62d220(&[0_i64]);
            return Some(51);
        }
        51 => {
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 7_i64) { 52 } else { 66 });
        }
        52 => {
            l.v58 = l.v27;
            l.v31 = l.v25;
            l.v32 = l.v26;
            l.v33 = (l.v49.wrapping_add(1_i64));
            let _ = sub_6490f0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 53 } else { 54 });
        }
        53 => {
            l.v44 = l.v57;
            l.v43 = ((l.v56 as i64) as i128);
            l.v42 = ((l.v55 as i64) as i128);
            let _ = sub_62cab0(&[0_i64]);
            return Some(55);
        }
        54 => {
            l.v44 = l.v47;
            l.v43 = ((l.v46 as i64) as i128);
            l.v42 = ((l.v45 as i64) as i128);
            let _ = sub_62d220(&[0_i64]);
            return Some(55);
        }
        55 => {
            return Some(if ((l.v42 as i64) == 3_i64) { 56 } else { 57 });
        }
        56 => {
            l.v34 = (SDWORD2(&[(l.v42 as i64)]) as f64);
            return Some(61);
        }
        57 => {
            return Some(if ((l.v42 as i64) == 4_i64) { 58 } else { 59 });
        }
        58 => {
            l.v34 = (((l.v42 as i64).wrapping_add(1_i64)) as f64);
            return Some(60);
        }
        59 => {
            l.v34 = (0_i64 as f64);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v52 = (l.v34 as i64);
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v33 != -1_i64) { 62 } else { 65 });
        }
        62 => {
            l.v28 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v28 as i64) != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[0_i64]);
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v26 = l.v32;
            l.v25 = l.v31;
            l.v27 = l.v58;
            return Some(67);
        }
        66 => {
            let _ = sub_62cab0(&[0_i64]);
            l.v52 = 9221120237041090560_i64;
            return Some(67);
        }
        67 => {
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((l.v54.wrapping_add(0_i64)) == -1_i64) { 68 } else { 69 });
        }
        68 => {
            l.v44 = l.v57;
            l.v43 = ((l.v56 as i64) as i128);
            l.v42 = ((l.v55 as i64) as i128);
            let _ = sub_62cab0(&[0_i64]);
            return Some(70);
        }
        69 => {
            l.v44 = l.v47;
            l.v43 = ((l.v46 as i64) as i128);
            l.v42 = ((l.v45 as i64) as i128);
            let _ = sub_62d220(&[0_i64]);
            return Some(70);
        }
        70 => {
            l.v35 = ((l.v42 as i64) as i8);
            let _ = sub_62cab0(&[0_i64]);
            return Some(if ((l.v35 as i64) == 7_i64) { 71 } else { 76 });
        }
        71 => {
            return Some(if ((l.v8.wrapping_add(2_i64)) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(73);
        }
        73 => {
            let _ = ((l.v8.wrapping_add(2_i64)), -1_i64);
            l.v36 = (l.v8.wrapping_add(114_i64));
            l.v37 = l.v64;
            l.v38 = ((l.v48 as i64) as f64);
            return Some(if (l.v36 == (l.v8.wrapping_add(112_i64))) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_18c310(&[(0_i64.wrapping_add(112_i64))]);
            l.v38 = ((l.v48 as i64) as f64);
            l.v37 = l.v64;
            return Some(75);
        }
        75 => {
            l.v39 = (l.v8.wrapping_add(113_i64));
            l.v40 = (l.v36.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v39.wrapping_add(l.v40)), l.v25);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(8_i64)))), l.v26);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(16_i64)))), l.v65);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(24_i64)))), l.v27);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(32_i64)))), l.v66);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(40_i64)))), l.v37);
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(48_i64)))), (l.v38 as i64));
            let _ = ((l.v39.wrapping_add((l.v40.wrapping_add(56_i64)))), l.v52);
            let _ = ((l.v8.wrapping_add(114_i64)), (l.v36.wrapping_add(1_i64)));
            let _ = (0_i64.wrapping_add(2_i64));
            return Some(81);
        }
        76 => {
            return Some(if ((l.v27.wrapping_sub(1_i64)) <= -3_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[0_i64]);
            return Some(78);
        }
        78 => {
            return Some(if ((l.v25.wrapping_sub(1_i64)) <= -3_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = free(&[0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x6d6fc0 | source=crates/kr-app/src/play/iomobile.rs:70 | blocks=80..114
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6d6fc0_part2(l: &mut Locals6D6FC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v41 = (l.v70.wrapping_add(0_i64));
            return Some(if ((l.v70.wrapping_add(0_i64)) != -1_i64) { 82 } else { 85 });
        }
        82 => {
            l.v28 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v28 as i64) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = free(&[0_i64]);
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v9 = l.v53;
            return Some(87);
        }
        86 => {
            let _ = sub_62cab0(&[0_i64]);
            l.v9 = l.v53;
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v10 = (l.ptr.wrapping_add(0_i64));
            return Some(if (l.v9 != 0_i64) { 90 } else { 105 });
        }
        90 => {
            l.v48 = (l.a1 as f64);
            l.v11 = (l.ptr.wrapping_add(1_i64));
            l.v12 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.v60 as i64) < (l.ptr.wrapping_add(0_i64))) { 91 } else { 92 });
        }
        91 => {
            l.v12 = 0_i64;
            return Some(92);
        }
        92 => {
            l.v13 = ((l.v60 as i64).wrapping_sub(l.v12));
            l.v14 = ((l.ptr.wrapping_add(0_i64)).wrapping_sub(((l.v60 as i64).wrapping_sub(l.v12))));
            l.v15 = (l.v9.wrapping_add(((l.v60 as i64).wrapping_sub(l.v12))));
            l.v53 = l.v9;
            l.v16 = (l.v9.wrapping_sub(l.v14));
            return Some(if (l.v9 < l.v14) { 93 } else { 94 });
        }
        93 => {
            l.v16 = 0_i64;
            return Some(94);
        }
        94 => {
            return Some(if (l.v9 > ((l.ptr.wrapping_add(0_i64)).wrapping_sub(l.v13))) { 95 } else { 96 });
        }
        95 => {
            l.v15 = (l.ptr.wrapping_add(0_i64));
            return Some(96);
        }
        96 => {
            l.v17 = (l.v15.wrapping_add((l.v13.wrapping_neg())));
            return Some(if (l.v17 != 0_i64) { 97 } else { 100 });
        }
        97 => {
            l.v18 = ((l.ptr.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(l.v13))));
            return Some(98);
        }
        98 => {
            let _ = sub_62cab0(&[0_i64]);
            l.v18 = (l.v18 as i64).wrapping_add(40_i64);
            l.v17 = (l.v17 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v17 != 0_i64) { 98 } else { 99 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(if (l.v14 < l.v53) { 101 } else { 104 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = sub_62cab0(&[0_i64]);
            l.v11 = (l.v11 as i64).wrapping_add(40_i64);
            l.v16 = (l.v16 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v16 != 0_i64) { 102 } else { 103 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = (l.a1, (l.v48 as i64));
            return Some(105);
        }
        105 => {
            return Some(if (l.v10 != 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = ((l.a1.wrapping_add(4_i64)), 0_i64);
            l.v6 = (-1_i64 as i8);
            return Some(112);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v7 = ((l.v74 as i64) as i128);
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v75 as i64));
            let _ = ((l.a1.wrapping_add(40_i64)), (l.v7 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(1_i64)), (l.v73.wrapping_add(1_i64)), 39_i64]);
            return Some(112);
        }
        112 => {
            let _ = (l.a1, (l.v6 as i64));
            l._ret = l.a1;
            return None;
        }
        113 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6d6fc0 | size=2812B | source=crates/kr-app/src/play/iomobile.rs:70
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:70 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6fc0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut l = Locals6D6FC0 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: false,
        v29: 0.0_f64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v6: 0_i8,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i128,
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
            0 => sub_6d6fc0_part0(&mut l, _pc),
            1 => sub_6d6fc0_part1(&mut l, _pc),
            2 => sub_6d6fc0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6d6df0 | size=412B | source=crates/kr-app/src/play/iomobile.rs:77
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:77 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6df0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v6: i8 = 0_i8;
    let mut v7: i32 = 0_i32;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v6 = ((v24 as i64) as i8);
                _pc = if ((v24 as i64) == -1_i64) { 1 } else { 24 };
            }
            1 => {
                v11 = a2;
                _pc = if ((v11.wrapping_add(2_i64)) != 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v12 = ((v26 as i64) as i128);
                v13 = ((v27 as i64) as i128);
                let _ = ((v11.wrapping_add(2_i64)), -1_i64);
                v14 = (v11.wrapping_add(114_i64));
                _pc = if (v14 == (v11.wrapping_add(112_i64))) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_18c310(&[(0_i64.wrapping_add(112_i64))]);
                _pc = 5;
            }
            5 => {
                let _ = (((v11.wrapping_add(113_i64)).wrapping_add((v14.wrapping_shl((6_i64 as u32))))), -9223372036854775808_i64);
                let _ = ((v11.wrapping_add(114_i64)), (v14.wrapping_add(1_i64)));
                let _ = (0_i64.wrapping_add(2_i64));
                _pc = if (((v13 as i64).wrapping_add(1_i64)) != 0_i64) { 6 } else { 21 };
            }
            6 => {
                v15 = (v12 as i64);
                _pc = if ((v13 as i64) < (v12 as i64)) { 7 } else { 8 };
            }
            7 => {
                v15 = 0_i64;
                _pc = 8;
            }
            8 => {
                v16 = ((v13 as i64).wrapping_sub(v15));
                v17 = (((v12 as i64).wrapping_sub(((v13 as i64).wrapping_sub(v15)))) as u64);
                v18 = (((v13 as i64).wrapping_sub(v15)).wrapping_add(((v13 as i64).wrapping_add(1_i64))));
                v19 = ((((v13 as i64).wrapping_add(1_i64)).wrapping_sub((v17 as i64))) as u64);
                _pc = if (((v13 as i64).wrapping_add(1_i64)) < (v17 as i64)) { 9 } else { 10 };
            }
            9 => {
                v19 = (0_i64 as u64);
                _pc = 10;
            }
            10 => {
                _pc = if (((v13 as i64).wrapping_add(1_i64)) > ((v12 as i64).wrapping_sub((v13 as i64)))) { 11 } else { 12 };
            }
            11 => {
                v18 = (v12 as i64);
                _pc = 12;
            }
            12 => {
                v20 = (v18.wrapping_sub(v16));
                _pc = if (v20 != 0_i64) { 13 } else { 16 };
            }
            13 => {
                v21 = (((v12 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(v16))));
                _pc = 14;
            }
            14 => {
                let _ = sub_62cab0(&[0_i64]);
                v21 = (v21 as i64).wrapping_add(40_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v20 != 0_i64) { 14 } else { 15 };
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v17 as i64) < ((v13 as i64).wrapping_add(1_i64))) { 17 } else { 20 };
            }
            17 => {
                v22 = ((v12 as i64).wrapping_add(1_i64));
                _pc = 18;
            }
            18 => {
                let _ = sub_62cab0(&[0_i64]);
                v22 = (v22 as i64).wrapping_add(40_i64);
                v19 = (v19 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v19 as i64) != 0_i64) { 18 } else { 19 };
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((v12 as i64) != 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = free(&[({ let _ = (0_i64, [((v12 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 23;
            }
            23 => {
                let _ = ((a1.wrapping_add(4_i64)), 0_i64);
                let _ = (a1, -1_i64);
                _pc = 25;
            }
            24 => {
                v7 = (v25 as i32);
                let _ = ((a1.wrapping_add(4_i64)), (v25.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v7 as i64));
                v8 = ((v26 as i64) as i128);
                v9 = ((v29 as i64) as i128);
                let _ = ((a1.wrapping_add(40_i64)), (v28 as i64));
                let _ = ((a1.wrapping_add(56_i64)), (v9 as i64));
                v10 = ((v27 as i64) as i128);
                let _ = (a1, (v6 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v8 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v10 as i64));
                _pc = 25;
            }
            25 => {
                return a1;
            }
            26 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d6c30 | size=397B | source=crates/kr-app/src/play/iomobile.rs:81
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:81 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6c30(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: u64 = 0_u64;
    let mut v15: u32 = 0_u32;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: bool = false;
    let mut v24: i64 = 0_i64;
    let mut v26: u32 = 0_u32;
    let mut v27: i64 = 0_i64;
    let mut v28: i8 = 0_i8;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v7: i8 = 0_i8;
    let mut v8: i32 = 0_i32;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v7 = ((v28 as i64) as i8);
                _pc = if ((v28 as i64) == -1_i64) { 1 } else { 22 };
            }
            1 => {
                v12 = a2;
                _pc = if ((a2.wrapping_add(16_i64)) >= 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v13 = ((v30 as i64) as i128);
                v14 = (((v31 as i64).wrapping_add(1_i64)) as u64);
                v15 = ((v12.wrapping_add(1045_i64)) as u32);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) != 0_i64) { 4 } else { 19 };
            }
            4 => {
                v26 = ((v12.wrapping_add(1045_i64)) as u32);
                v27 = a3;
                v16 = (v30 as i64);
                _pc = if ((v31 as i64) < (v30 as i64)) { 5 } else { 6 };
            }
            5 => {
                v16 = 0_i64;
                _pc = 6;
            }
            6 => {
                v17 = ((v31 as i64).wrapping_sub(v16));
                v18 = (((v30 as i64).wrapping_sub(((v31 as i64).wrapping_sub(v16)))) as u64);
                v19 = (((v31 as i64).wrapping_sub(v16)).wrapping_add(((v31 as i64).wrapping_add(1_i64))));
                v20 = ((((v31 as i64).wrapping_add(1_i64)).wrapping_sub((v18 as i64))) as u64);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) < (v18 as i64)) { 7 } else { 8 };
            }
            7 => {
                v20 = (0_i64 as u64);
                _pc = 8;
            }
            8 => {
                _pc = if (((v31 as i64).wrapping_add(1_i64)) > ((v30 as i64).wrapping_sub(v17))) { 9 } else { 10 };
            }
            9 => {
                v19 = (v30 as i64);
                _pc = 10;
            }
            10 => {
                v21 = (v19.wrapping_sub(v17));
                _pc = if (v21 != 0_i64) { 11 } else { 14 };
            }
            11 => {
                v22 = (((v30 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(v17))));
                _pc = 12;
            }
            12 => {
                let _ = sub_62cab0(&[0_i64]);
                v22 = (v22 as i64).wrapping_add(40_i64);
                v21 = (v21 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v21 != 0_i64) { 12 } else { 13 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v23 = ((if ((v18 as i64) < (v14 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                a3 = v27;
                v15 = ((v26 as i64) as u32);
                _pc = if ((v23 as i64) != 0_i64) { 15 } else { 18 };
            }
            15 => {
                v24 = ((v13 as i64).wrapping_add(1_i64));
                _pc = 16;
            }
            16 => {
                let _ = sub_62cab0(&[0_i64]);
                v24 = (v24 as i64).wrapping_add(40_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v20 as i64) != 0_i64) { 16 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((v13 as i64) != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[({ let _ = (0_i64, [((v13 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 21;
            }
            21 => {
                let _ = sub_1e49860(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a3.wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
                let _ = ((a1.wrapping_add(4_i64)), 1_i64);
                let _ = (a1, -1_i64);
                _pc = 23;
            }
            22 => {
                v8 = (v29 as i32);
                let _ = ((a1.wrapping_add(4_i64)), (v29.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v8 as i64));
                v9 = ((v30 as i64) as i128);
                v10 = ((v33 as i64) as i128);
                let _ = ((a1.wrapping_add(40_i64)), (v32 as i64));
                let _ = ((a1.wrapping_add(56_i64)), (v10 as i64));
                v11 = ((v31 as i64) as i128);
                let _ = (a1, (v7 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v9 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v11 as i64));
                _pc = 23;
            }
            23 => {
                return a1;
            }
            24 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d6a70 | size=397B | source=crates/kr-app/src/play/iomobile.rs:83
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:83 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6a70(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: u64 = 0_u64;
    let mut v15: u32 = 0_u32;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: bool = false;
    let mut v24: i64 = 0_i64;
    let mut v26: u32 = 0_u32;
    let mut v27: i64 = 0_i64;
    let mut v28: i8 = 0_i8;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v7: i8 = 0_i8;
    let mut v8: i32 = 0_i32;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v7 = ((v28 as i64) as i8);
                _pc = if ((v28 as i64) == -1_i64) { 1 } else { 22 };
            }
            1 => {
                v12 = a2;
                _pc = if ((a2.wrapping_add(16_i64)) >= 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v13 = ((v30 as i64) as i128);
                v14 = (((v31 as i64).wrapping_add(1_i64)) as u64);
                v15 = ((v12.wrapping_add(1046_i64)) as u32);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) != 0_i64) { 4 } else { 19 };
            }
            4 => {
                v26 = ((v12.wrapping_add(1046_i64)) as u32);
                v27 = a3;
                v16 = (v30 as i64);
                _pc = if ((v31 as i64) < (v30 as i64)) { 5 } else { 6 };
            }
            5 => {
                v16 = 0_i64;
                _pc = 6;
            }
            6 => {
                v17 = ((v31 as i64).wrapping_sub(v16));
                v18 = (((v30 as i64).wrapping_sub(((v31 as i64).wrapping_sub(v16)))) as u64);
                v19 = (((v31 as i64).wrapping_sub(v16)).wrapping_add(((v31 as i64).wrapping_add(1_i64))));
                v20 = ((((v31 as i64).wrapping_add(1_i64)).wrapping_sub((v18 as i64))) as u64);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) < (v18 as i64)) { 7 } else { 8 };
            }
            7 => {
                v20 = (0_i64 as u64);
                _pc = 8;
            }
            8 => {
                _pc = if (((v31 as i64).wrapping_add(1_i64)) > ((v30 as i64).wrapping_sub(v17))) { 9 } else { 10 };
            }
            9 => {
                v19 = (v30 as i64);
                _pc = 10;
            }
            10 => {
                v21 = (v19.wrapping_sub(v17));
                _pc = if (v21 != 0_i64) { 11 } else { 14 };
            }
            11 => {
                v22 = (((v30 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(v17))));
                _pc = 12;
            }
            12 => {
                let _ = sub_62cab0(&[0_i64]);
                v22 = (v22 as i64).wrapping_add(40_i64);
                v21 = (v21 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v21 != 0_i64) { 12 } else { 13 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v23 = ((if ((v18 as i64) < (v14 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                a3 = v27;
                v15 = ((v26 as i64) as u32);
                _pc = if ((v23 as i64) != 0_i64) { 15 } else { 18 };
            }
            15 => {
                v24 = ((v13 as i64).wrapping_add(1_i64));
                _pc = 16;
            }
            16 => {
                let _ = sub_62cab0(&[0_i64]);
                v24 = (v24 as i64).wrapping_add(40_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v20 as i64) != 0_i64) { 16 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((v13 as i64) != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[({ let _ = (0_i64, [((v13 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 21;
            }
            21 => {
                let _ = sub_1e49860(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a3.wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
                let _ = ((a1.wrapping_add(4_i64)), 1_i64);
                let _ = (a1, -1_i64);
                _pc = 23;
            }
            22 => {
                v8 = (v29 as i32);
                let _ = ((a1.wrapping_add(4_i64)), (v29.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v8 as i64));
                v9 = ((v30 as i64) as i128);
                v10 = ((v33 as i64) as i128);
                let _ = ((a1.wrapping_add(40_i64)), (v32 as i64));
                let _ = ((a1.wrapping_add(56_i64)), (v10 as i64));
                v11 = ((v31 as i64) as i128);
                let _ = (a1, (v7 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v9 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v11 as i64));
                _pc = 23;
            }
            23 => {
                return a1;
            }
            24 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d68b0 | size=397B | source=crates/kr-app/src/play/iomobile.rs:85
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:85 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d68b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: u64 = 0_u64;
    let mut v15: u32 = 0_u32;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: bool = false;
    let mut v24: i64 = 0_i64;
    let mut v26: u32 = 0_u32;
    let mut v27: i64 = 0_i64;
    let mut v28: i8 = 0_i8;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v7: i8 = 0_i8;
    let mut v8: i32 = 0_i32;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v7 = ((v28 as i64) as i8);
                _pc = if ((v28 as i64) == -1_i64) { 1 } else { 22 };
            }
            1 => {
                v12 = a2;
                _pc = if ((a2.wrapping_add(16_i64)) >= 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v13 = ((v30 as i64) as i128);
                v14 = (((v31 as i64).wrapping_add(1_i64)) as u64);
                v15 = ((v12.wrapping_add(1047_i64)) as u32);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) != 0_i64) { 4 } else { 19 };
            }
            4 => {
                v26 = ((v12.wrapping_add(1047_i64)) as u32);
                v27 = a3;
                v16 = (v30 as i64);
                _pc = if ((v31 as i64) < (v30 as i64)) { 5 } else { 6 };
            }
            5 => {
                v16 = 0_i64;
                _pc = 6;
            }
            6 => {
                v17 = ((v31 as i64).wrapping_sub(v16));
                v18 = (((v30 as i64).wrapping_sub(((v31 as i64).wrapping_sub(v16)))) as u64);
                v19 = (((v31 as i64).wrapping_sub(v16)).wrapping_add(((v31 as i64).wrapping_add(1_i64))));
                v20 = ((((v31 as i64).wrapping_add(1_i64)).wrapping_sub((v18 as i64))) as u64);
                _pc = if (((v31 as i64).wrapping_add(1_i64)) < (v18 as i64)) { 7 } else { 8 };
            }
            7 => {
                v20 = (0_i64 as u64);
                _pc = 8;
            }
            8 => {
                _pc = if (((v31 as i64).wrapping_add(1_i64)) > ((v30 as i64).wrapping_sub(v17))) { 9 } else { 10 };
            }
            9 => {
                v19 = (v30 as i64);
                _pc = 10;
            }
            10 => {
                v21 = (v19.wrapping_sub(v17));
                _pc = if (v21 != 0_i64) { 11 } else { 14 };
            }
            11 => {
                v22 = (((v30 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(v17))));
                _pc = 12;
            }
            12 => {
                let _ = sub_62cab0(&[0_i64]);
                v22 = (v22 as i64).wrapping_add(40_i64);
                v21 = (v21 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v21 != 0_i64) { 12 } else { 13 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v23 = ((if ((v18 as i64) < (v14 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                a3 = v27;
                v15 = ((v26 as i64) as u32);
                _pc = if ((v23 as i64) != 0_i64) { 15 } else { 18 };
            }
            15 => {
                v24 = ((v13 as i64).wrapping_add(1_i64));
                _pc = 16;
            }
            16 => {
                let _ = sub_62cab0(&[0_i64]);
                v24 = (v24 as i64).wrapping_add(40_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v20 as i64) != 0_i64) { 16 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((v13 as i64) != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[({ let _ = (0_i64, [((v13 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 21;
            }
            21 => {
                let _ = sub_1e49860(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a3.wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
                let _ = ((a1.wrapping_add(4_i64)), 1_i64);
                let _ = (a1, -1_i64);
                _pc = 23;
            }
            22 => {
                v8 = (v29 as i32);
                let _ = ((a1.wrapping_add(4_i64)), (v29.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v8 as i64));
                v9 = ((v30 as i64) as i128);
                v10 = ((v33 as i64) as i128);
                let _ = ((a1.wrapping_add(40_i64)), (v32 as i64));
                let _ = ((a1.wrapping_add(56_i64)), (v10 as i64));
                v11 = ((v31 as i64) as i128);
                let _ = (a1, (v7 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v9 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v11 as i64));
                _pc = 23;
            }
            23 => {
                return a1;
            }
            24 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d66e0 | size=412B | source=crates/kr-app/src/play/iomobile.rs:88
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:88 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d66e0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v6: i8 = 0_i8;
    let mut v7: i32 = 0_i32;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v6 = ((v24 as i64) as i8);
                _pc = if ((v24 as i64) == -1_i64) { 1 } else { 24 };
            }
            1 => {
                v11 = a2;
                _pc = if ((v11.wrapping_add(2_i64)) != 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v12 = ((v26 as i64) as i128);
                v13 = ((v27 as i64) as i128);
                let _ = ((v11.wrapping_add(2_i64)), -1_i64);
                v14 = (v11.wrapping_add(114_i64));
                _pc = if (v14 == (v11.wrapping_add(112_i64))) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_18c310(&[(0_i64.wrapping_add(112_i64))]);
                _pc = 5;
            }
            5 => {
                let _ = (((v11.wrapping_add(113_i64)).wrapping_add((v14.wrapping_shl((6_i64 as u32))))), -9223372036854775805_i64);
                let _ = ((v11.wrapping_add(114_i64)), (v14.wrapping_add(1_i64)));
                let _ = (0_i64.wrapping_add(2_i64));
                _pc = if (((v13 as i64).wrapping_add(1_i64)) != 0_i64) { 6 } else { 21 };
            }
            6 => {
                v15 = (v12 as i64);
                _pc = if ((v13 as i64) < (v12 as i64)) { 7 } else { 8 };
            }
            7 => {
                v15 = 0_i64;
                _pc = 8;
            }
            8 => {
                v16 = ((v13 as i64).wrapping_sub(v15));
                v17 = (((v12 as i64).wrapping_sub(((v13 as i64).wrapping_sub(v15)))) as u64);
                v18 = (((v13 as i64).wrapping_sub(v15)).wrapping_add(((v13 as i64).wrapping_add(1_i64))));
                v19 = ((((v13 as i64).wrapping_add(1_i64)).wrapping_sub((v17 as i64))) as u64);
                _pc = if (((v13 as i64).wrapping_add(1_i64)) < (v17 as i64)) { 9 } else { 10 };
            }
            9 => {
                v19 = (0_i64 as u64);
                _pc = 10;
            }
            10 => {
                _pc = if (((v13 as i64).wrapping_add(1_i64)) > ((v12 as i64).wrapping_sub((v13 as i64)))) { 11 } else { 12 };
            }
            11 => {
                v18 = (v12 as i64);
                _pc = 12;
            }
            12 => {
                v20 = (v18.wrapping_sub(v16));
                _pc = if (v20 != 0_i64) { 13 } else { 16 };
            }
            13 => {
                v21 = (((v12 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(v16))));
                _pc = 14;
            }
            14 => {
                let _ = sub_62cab0(&[0_i64]);
                v21 = (v21 as i64).wrapping_add(40_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v20 != 0_i64) { 14 } else { 15 };
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v17 as i64) < ((v13 as i64).wrapping_add(1_i64))) { 17 } else { 20 };
            }
            17 => {
                v22 = ((v12 as i64).wrapping_add(1_i64));
                _pc = 18;
            }
            18 => {
                let _ = sub_62cab0(&[0_i64]);
                v22 = (v22 as i64).wrapping_add(40_i64);
                v19 = (v19 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v19 as i64) != 0_i64) { 18 } else { 19 };
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((v12 as i64) != 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = free(&[({ let _ = (0_i64, [((v12 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 23;
            }
            23 => {
                let _ = ((a1.wrapping_add(4_i64)), 0_i64);
                let _ = (a1, -1_i64);
                _pc = 25;
            }
            24 => {
                v7 = (v25 as i32);
                let _ = ((a1.wrapping_add(4_i64)), (v25.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v7 as i64));
                v8 = ((v26 as i64) as i128);
                v9 = ((v29 as i64) as i128);
                let _ = ((a1.wrapping_add(40_i64)), (v28 as i64));
                let _ = ((a1.wrapping_add(56_i64)), (v9 as i64));
                v10 = ((v27 as i64) as i128);
                let _ = (a1, (v6 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v8 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v10 as i64));
                _pc = 25;
            }
            25 => {
                return a1;
            }
            26 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d64c0 | size=494B | source=crates/kr-app/src/play/iomobile.rs:96
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:96 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d64c0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6cae90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v7 = ((v24.wrapping_add(0_i64)) as i8);
                _pc = if ((v24.wrapping_add(0_i64)) != 255_i64) { 1 } else { 3 };
            }
            1 => {
                v8 = ((v25 as i64) as i128);
                let _ = ((a1.wrapping_add(56_i64)), (v26 as i64));
                let _ = ((a1.wrapping_add(40_i64)), (v8 as i64));
                let _ = qmemcpy(&[(a1.wrapping_add(1_i64)), (v24.wrapping_add(1_i64)), 39_i64]);
                _pc = 22;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v30, (v24.wrapping_add(8_i64)), 32_i64]);
                v29 = (a3.wrapping_add(448_i64));
                v9 = a2;
                let _ = sub_6cae90(&[0_i64, 0_i64]);
                v10 = ptr;
                v11 = ((v21 as i64) as u64);
                _pc = if ((v21 as i64) >= 2_i64) { 4 } else { 17 };
            }
            4 => {
                let _ = sub_63f3d0(&[0_i64, (0_i64.wrapping_add(40_i64))]);
                _pc = if ((v27.wrapping_add(0_i64)) == 6_i64) { 5 } else { 15 };
            }
            5 => {
                let _ = sub_631a50(&[0_i64, 0_i64]);
                v12 = (v22 as i64);
                let _ = sub_62cab0(&[0_i64]);
                _pc = if (v12 != -1_i64) { 6 } else { 14 };
            }
            6 => {
                _pc = if (((v11 as i64) == 2_i64) || ((v10.wrapping_add(80_i64)) != 1_i64)) { 7 } else { 8 };
            }
            7 => {
                v13 = (0_i64 as i8);
                _pc = 9;
            }
            8 => {
                v13 = ((v10.wrapping_add(81_i64)) as i8);
                _pc = 9;
            }
            9 => {
                _pc = if ((v9.wrapping_add(2_i64)) != 0_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                let _ = ((v9.wrapping_add(2_i64)), -1_i64);
                v14 = (v9.wrapping_add(114_i64));
                _pc = if (v14 == (v9.wrapping_add(112_i64))) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_18c310(&[(0_i64.wrapping_add(112_i64))]);
                _pc = 13;
            }
            13 => {
                v15 = (v9.wrapping_add(113_i64));
                v16 = (v14.wrapping_shl((6_i64 as u32)));
                let _ = ((v15.wrapping_add(v16)), -9223372036854775807_i64);
                let _ = ((v15.wrapping_add((v16.wrapping_add(8_i64)))), (v22 as i64));
                let _ = ((v15.wrapping_add((v16.wrapping_add(24_i64)))), v23);
                let _ = ((v15.wrapping_add((v16.wrapping_add(32_i64)))), (v13 as i64));
                let _ = ((v9.wrapping_add(114_i64)), (v14.wrapping_add(1_i64)));
                let _ = (0_i64.wrapping_add(2_i64));
                _pc = 14;
            }
            14 => {
                _pc = 16;
            }
            15 => {
                let _ = sub_62cab0(&[0_i64]);
                _pc = 16;
            }
            16 => {
                _pc = 25;
            }
            17 => {
                _pc = if ((v21 as i64) == 0_i64) { 18 } else { 24 };
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if (v19 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[0_i64]);
                _pc = 21;
            }
            21 => {
                let _ = ((a1.wrapping_add(4_i64)), 0_i64);
                v7 = (-1_i64 as i8);
                _pc = 22;
            }
            22 => {
                let _ = (a1, (v7 as i64));
                return a1;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v17 = v10;
                _pc = 26;
            }
            26 => {
                let _ = sub_62cab0(&[0_i64]);
                v17 = (v17 as i64).wrapping_add(40_i64);
                v11 = (v11 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v11 as i64) != 0_i64) { 26 } else { 27 };
            }
            27 => {
                _pc = 19;
            }
            28 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d62a0 | size=482B | source=crates/kr-app/src/play/iomobile.rs:104
// attributed_module=kr_app::play::iomobile | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iomobile.rs:104 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d62a0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: i32 = 0_i32;
    let mut v14: i32 = 0_i32;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6b9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6cae90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_6b9aa0(&[0_i64, 0_i64]);
                v7 = ((v26.wrapping_add(0_i64)) as i8);
                _pc = if ((v26.wrapping_add(0_i64)) != 255_i64) { 1 } else { 3 };
            }
            1 => {
                v8 = ((v27 as i64) as i128);
                let _ = ((a1.wrapping_add(56_i64)), (v28 as i64));
                let _ = ((a1.wrapping_add(40_i64)), (v8 as i64));
                let _ = qmemcpy(&[(a1.wrapping_add(1_i64)), (v26.wrapping_add(1_i64)), 39_i64]);
                _pc = 33;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v30, (v26.wrapping_add(8_i64)), 32_i64]);
                v29 = (a3.wrapping_add(448_i64));
                v9 = a2;
                let _ = sub_6cae90(&[0_i64, 0_i64]);
                v10 = ((v25 as i64) as u64);
                v11 = (((0.0_f64).to_bits() as i64) as f64);
                v12 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((v25 as i64) >= 2_i64) { 4 } else { 21 };
            }
            4 => {
                v13 = ((ptr.wrapping_add(40_i64)) as i32);
                _pc = if ((v13 as i64) != 3_i64) { 5 } else { 12 };
            }
            5 => {
                _pc = if ((v13 as i64) == 4_i64) { 6 } else { 7 };
            }
            6 => {
                v11 = ((ptr.wrapping_add(6_i64)) as f64);
                _pc = 7;
            }
            7 => {
                _pc = if ((v25 as i64) == 2_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 22;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 14;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v11 = ((ptr.wrapping_add(6_i64)) as f64);
                _pc = if ((v25 as i64) != 2_i64) { 13 } else { 20 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v14 = ((ptr.wrapping_add(80_i64)) as i32);
                _pc = if ((v14 as i64) == 3_i64) { 15 } else { 16 };
            }
            15 => {
                v12 = ((ptr.wrapping_add(11_i64)) as f64);
                _pc = 19;
            }
            16 => {
                _pc = if ((v14 as i64) == 4_i64) { 17 } else { 18 };
            }
            17 => {
                v12 = ((ptr.wrapping_add(11_i64)) as f64);
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if ((v9.wrapping_add(2_i64)) != 0_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 24;
            }
            24 => {
                let _ = ((v9.wrapping_add(2_i64)), -1_i64);
                v15 = (v9.wrapping_add(114_i64));
                _pc = if (v15 == (v9.wrapping_add(112_i64))) { 25 } else { 26 };
            }
            25 => {
                v22 = ((v11 as i64) as f64);
                v21 = ((v12 as i64) as f64);
                let _ = sub_18c310(&[(0_i64.wrapping_add(112_i64))]);
                v12 = ((v21 as i64) as f64);
                v11 = ((v22 as i64) as f64);
                _pc = 26;
            }
            26 => {
                v16 = (v9.wrapping_add(113_i64));
                v17 = (v15.wrapping_shl((6_i64 as u32)));
                let _ = ((v16.wrapping_add(v17)), -9223372036854775806_i64);
                let _ = ((v16.wrapping_add((v17.wrapping_add(8_i64)))), (v11 as i64));
                let _ = ((v16.wrapping_add((v17.wrapping_add(16_i64)))), (v12 as i64));
                let _ = ((v9.wrapping_add(114_i64)), (v15.wrapping_add(1_i64)));
                let _ = (0_i64.wrapping_add(2_i64));
                v18 = ptr;
                _pc = if ((v10 as i64) != 0_i64) { 27 } else { 30 };
            }
            27 => {
                v19 = ptr;
                _pc = 28;
            }
            28 => {
                let _ = sub_62cab0(&[0_i64]);
                v19 = (v19 as i64).wrapping_add(40_i64);
                v10 = (v10 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v10 as i64) != 0_i64) { 28 } else { 29 };
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = if (v23 != 0_i64) { 31 } else { 32 };
            }
            31 => {
                let _ = free(&[0_i64]);
                _pc = 32;
            }
            32 => {
                let _ = ((a1.wrapping_add(4_i64)), 0_i64);
                v7 = (-1_i64 as i8);
                _pc = 33;
            }
            33 => {
                let _ = (a1, (v7 as i64));
                return a1;
            }
            34 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6d6490 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6490(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d64c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d64c0(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d66b0 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d66b0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d66e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d66e0(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d6880 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6880(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d68b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d68b0(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d6a40 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6a40(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d6a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d6a70(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d6c00 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6c00(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d6c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d6c30(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d6dc0 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6dc0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d6df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d6df0(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x6d6f90 | size=46B | source=crates/kr-app/src/play/iomobile.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6d6f90(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_667af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d6fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v7 = v2;
    v7 = a2;
    v4 = v7;
    let _ = sub_6d6fc0(&[a1, v7]);
    if (0_i64 == 1_i64) {
        let _ = sub_667af0(&[v4]);
    }
    return a1;
    0_i64
}
