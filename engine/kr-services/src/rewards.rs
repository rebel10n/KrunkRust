// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/rewards.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xef7e6c | source=crates/kr-services/src/rewards.rs:211 | blocks=126 | chunks=4
#[allow(dead_code)]
struct LocalsEF7E6C {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    v10: i64,
    v11: i64,
    v12: i8,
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
    v26: i64,
    v27: f64,
    v28: f64,
    v29: f64,
    v30: i64,
    v31: i8,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: f64,
    v38: f64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: f64,
    v5: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: f64,
    v61: i64,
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
    v72: f64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xef7e6c | source=crates/kr-services/src/rewards.rs:211 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ef7e6c_part0(l: &mut LocalsEF7E6C, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb3f19 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef17c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef91a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v71;
            l.v79 = 0_i64;
            l.v80 = 8_i64;
            l.v81 = 0_i64;
            l.v75 = l.a2;
            return Some(if ((l.a1.wrapping_add(3936_i64)) != 5_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = sub_eb3f19(&[0_i64]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v4 = l.a1;
            l.v77 = (l.a1.wrapping_add(3944_i64));
            l.v5 = sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(493_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(5);
        }
        5 => {
            l.v83 = (l.v75.wrapping_add((344_i64.wrapping_mul(l.a3))));
            l.v6 = l.v82;
            l.v73 = l.v4;
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 106 });
        }
        8 => {
            l.v7 = l.v75;
            return Some(if (l.v75 == l.v83) { 9 } else { 11 });
        }
        9 => {
            return Some(106);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v8 = l.v6;
            l.v75 = (l.v75 as i64).wrapping_add(344_i64);
            l.v9 = (l.v7.wrapping_add(208_i64));
            l.v10 = (l.v7.wrapping_add(216_i64));
            return Some(if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 12 } else { 34 });
        }
        12 => {
            l.v6 = l.v8;
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(248_i64))]);
            return Some(if ((l.v82.wrapping_add(0_i64)) == -1_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            return Some(15);
        }
        14 => {
            let _ = qmemcpy(&[l.v74, l.v82, 0_i64]);
            return Some(15);
        }
        15 => {
            return Some(if (l.v7 != 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v16 = (l.v7.wrapping_add(8_i64));
            return Some(18);
        }
        17 => {
            let _ = (l.v16, 0_i64);
            return Some(18);
        }
        18 => {
            l.v72 = (l.v16 as f64);
            l.v17 = sub_ef91a9(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v17 == 0_i64) || ({ let _ = ({ l.v18 = l.v17; (l.v18 as i64) }); (l.v17 != 5_i64) })) { 19 } else { 21 });
        }
        19 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(7);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v19 = sub_ef17c2(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v19 != 0_i64) { 22 } else { 25 });
        }
        22 => {
            l.v20 = l.v19;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v20 = 0_i64;
            return Some(24);
        }
        24 => {
            return Some(26);
        }
        25 => {
            l.v20 = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if ((sub_d0a0ab(&[0_i64]) & 1_i64) == 0_i64) { 27 } else { 28 });
        }
        27 => {
            l.v38 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(28);
        }
        28 => {
            let _ = qmemcpy(&[l.v78, l.v74, 24_i64]);
            let _ = sub_177cc50(&[0_i64, (0_i64.wrapping_add((l.v38 as i64)))]);
            return Some(if ((((l.v82.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 29 } else { 32 });
        }
        29 => {
            let _ = qmemcpy(&[l.v76, l.v82, 0_i64]);
            l.v39 = l.v8;
            l.v40 = (l.v18.wrapping_add(8_i64));
            return Some(30);
        }
        30 => {
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(7);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((l.v76.wrapping_add(0_i64)), (l.v82.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(98);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 35 } else { 45 });
        }
        35 => {
            l.v11 = sub_edd1a4(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            l.v6 = l.v8;
            return Some(if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(2_i64)), 8_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 4_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(37);
        }
        37 => {
            l.v12 = (-1_i64 as i8);
            return Some(if ((l.v7.wrapping_add(64_i64)) != 2_i64) { 38 } else { 41 });
        }
        38 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(80_i64))]);
            return Some(if ((l.v74.wrapping_add(0_i64)) != -1_i64) { 39 } else { 40 });
        }
        39 => {
            let _ = qmemcpy(&[(l.v82.wrapping_add(7_i64)), l.v74, 24_i64]);
            let _ = ((l.v76.wrapping_add(2_i64)), (l.v74.wrapping_add(1_i64)));
            let _ = ((l.v76.wrapping_add(1_i64)), l.v82);
            l.v12 = (3_i64 as i8);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xef7e6c | source=crates/kr-services/src/rewards.rs:211 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ef7e6c_part1(l: &mut LocalsEF7E6C, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cebbd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d051e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d4dcdb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e62 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef91a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = ((((l.v76.wrapping_add(0_i64)) as u8) as i64), (l.v12 as i64));
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_cebbd7(&[0_i64, 0_i64, 0_i64]);
            l.v4 = l.v73;
            l.v13 = sub_ef91a9(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v13 != 0_i64) && (l.v13 == 4_i64)) { 42 } else { 43 });
        }
        42 => {
            let _ = qmemcpy(&[l.v82, l.v78, 32_i64]);
            let _ = sub_d4dcdb(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            return Some(44);
        }
        43 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(44);
        }
        44 => {
            return Some(105);
        }
        45 => {
            return Some(if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 46 } else { 72 });
        }
        46 => {
            l.v14 = sub_edd1a4(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            l.v6 = l.v8;
            return Some(if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(2_i64)), 8_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 4_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(48);
        }
        48 => {
            l.v15 = (l.v7.wrapping_add(64_i64));
            return Some(if (l.v15 == 2_i64) { 49 } else { 50 });
        }
        49 => {
            l.v15 = 0_i64;
            return Some(51);
        }
        50 => {
            l.v72 = ((l.v7.wrapping_add(72_i64)) as f64);
            return Some(51);
        }
        51 => {
            l.v22 = sub_ef91a9(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v22 != 0_i64) && (l.v22 == 4_i64)) { 52 } else { 71 });
        }
        52 => {
            l.v23 = (l.v22.wrapping_add(8_i64));
            l.v24 = (l.v22.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.i = (32_i64.wrapping_mul((l.v22.wrapping_add(24_i64))));
            return Some(53);
        }
        53 => {
            return Some(if (l.i != 0_i64) { 54 } else { 66 });
        }
        54 => {
            l.v26 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if ((l.v26 != 0_i64) && ({ let _ = ({ l.v29 = (sub_d051e8(&[0_i64, 0_i64, 0_i64]) as f64); (l.v29 as i64) }); (l.v30 == 1_i64) })) { 56 } else { 60 });
        }
        55 => {
            l.i = (l.i as i64).wrapping_sub(32_i64);
            return Some(53);
        }
        56 => {
            return Some(if (((if ((l.v29 as i64) == (l.v72 as i64)) { 1_i64 } else { 0_i64 }) & l.v15) != 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(62);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(65);
        }
        60 => {
            return Some(if ((l.v15 & 1_i64) == 0_i64) { 61 } else { 64 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v4 = l.v73;
            l.v6 = l.v8;
            return Some(6);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v24 = (l.v24 as i64).wrapping_add(32_i64);
            return Some(53);
        }
        66 => {
            let _ = ((l.v84 as i64), 0_i64);
            l.v85 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            l.v6 = l.v8;
            let _ = sub_ef8e62(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.v82.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 67 } else { 69 });
        }
        67 => {
            let _ = qmemcpy(&[l.v76, l.v82, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v78.wrapping_add(3_i64)), l.v85);
            let _ = ((l.v78.wrapping_add(1_i64)), (l.v84 as i64));
            let _ = ((((l.v78.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_d4dcdb(&[0_i64, 0_i64]);
            l.v4 = l.v73;
            return Some(7);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = ((l.v76.wrapping_add(0_i64)), (l.v82.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(98);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(104);
        }
        72 => {
            return Some(if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 73 } else { 81 });
        }
        73 => {
            l.v21 = sub_edd1a4(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            l.v6 = l.v8;
            return Some(if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(75);
        }
        75 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(272_i64))]);
            return Some(if ((l.v82.wrapping_add(0_i64)) == -1_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            return Some(78);
        }
        77 => {
            let _ = qmemcpy(&[l.v74, l.v82, 0_i64]);
            return Some(78);
        }
        78 => {
            l.v41 = sub_ef91a9(&[(0_i64.wrapping_add(493_i64)), (0_i64.wrapping_add(494_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v41 != 0_i64) && (l.v41 == 5_i64)) { 79 } else { 80 });
        }
        79 => {
            l.v42 = (l.v41.wrapping_add(8_i64));
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xef7e6c | source=crates/kr-services/src/rewards.rs:211 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ef7e6c_part2(l: &mut LocalsEF7E6C, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb78ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eebc18 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8edf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef91a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_eb78ba(&[0_i64, 0_i64]);
            return Some(103);
        }
        81 => {
            l.v31 = (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v6 = l.v8;
            return Some(if ((l.v31 as i64) != 0_i64) { 82 } else { 102 });
        }
        82 => {
            l.v32 = sub_cd54ad(&[(0_i64.wrapping_add(296_i64))]);
            return Some(if (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 83 } else { 101 });
        }
        83 => {
            l.v34 = (l.v4.wrapping_add(493_i64));
            l.v35 = (l.v4.wrapping_add(494_i64));
            l.v36 = sub_edd1a4(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((((l.v82.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            l.v34 = (l.v4.wrapping_add(493_i64));
            l.v35 = (l.v4.wrapping_add(494_i64));
            return Some(85);
        }
        85 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v37 = ((if ((l.v7.wrapping_add(32_i64)) != 0_i64) { (l.v7.wrapping_add(40_i64)) } else { 0_i64 }) as f64);
            l.v72 = ((l.v37 as i64) as f64);
            l.v43 = sub_ef91a9(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v6 = l.v8;
            return Some(if (l.v43 != 0_i64) { 86 } else { 100 });
        }
        86 => {
            l.v44 = l.v43;
            return Some(if (l.v43 == 5_i64) { 87 } else { 99 });
        }
        87 => {
            l.v45 = sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v43.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v43.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (l.v45 != 0_i64) { 88 } else { 91 });
        }
        88 => {
            l.v46 = l.v45;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v46 = 0_i64;
            return Some(90);
        }
        90 => {
            return Some(92);
        }
        91 => {
            l.v46 = 0_i64;
            return Some(92);
        }
        92 => {
            return Some(if (sub_d0a0ab(&[0_i64]) != 1_i64) { 93 } else { 94 });
        }
        93 => {
            l.v49 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            return Some(94);
        }
        94 => {
            l.v72 = (((l.v72 as i64).wrapping_add((l.v49 as i64))) as f64);
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            return Some(if ((((l.v82.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 95 } else { 97 });
        }
        95 => {
            let _ = qmemcpy(&[l.v76, l.v82, 0_i64]);
            l.v39 = l.v8;
            l.v40 = (l.v44.wrapping_add(8_i64));
            return Some(30);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = ((l.v76.wrapping_add(0_i64)), (l.v82.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(98);
        }
        98 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(7);
        }
        106 => {
            l.v51 = l.v80;
            l.v52 = (24_i64.wrapping_mul(l.v81));
            let _ = ((l.v82.wrapping_add(0_i64)), l.v80);
            let _ = ((l.v82.wrapping_add(2_i64)), l.v79);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v75 = (l.v80.wrapping_add((24_i64.wrapping_mul(l.v81))));
            let _ = ((l.v82.wrapping_add(3_i64)), l.v75);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v53 = (l.v80.wrapping_add(24_i64));
            return Some(107);
        }
        107 => {
            return Some(if (l.v52 != 0_i64) { 108 } else { 123 });
        }
        108 => {
            l.v54 = l.v51;
            return Some(if (l.v51 == -1_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(124);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v55 = (l.v51.wrapping_add(1_i64));
            l.v56 = (l.v51.wrapping_add(2_i64));
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 112 } else { 113 });
        }
        112 => {
            l.v61 = sub_eebc18(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_ef8edf(&[0_i64, 0_i64, 0_i64]);
            return Some(122);
        }
        113 => {
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_eec73d(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(121);
        }
        115 => {
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            let _ = sub_eec73d(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(120);
        }
        117 => {
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_eec73d(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xef7e6c | source=crates/kr-services/src/rewards.rs:211 | blocks=120..126
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ef7e6c_part3(l: &mut LocalsEF7E6C, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_3b7aeb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v51 = (l.v51 as i64).wrapping_add(3_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v53 = (l.v53 as i64).wrapping_add(24_i64);
            l.v52 = (l.v52 as i64).wrapping_sub(24_i64);
            return Some(107);
        }
        123 => {
            l.v53 = l.v75;
            return Some(124);
        }
        124 => {
            let _ = ((l.v82.wrapping_add(1_i64)), l.v53);
            let _ = sub_3b7aeb(&[0_i64]);
            let _ = ((l.v82.wrapping_add(0_i64)), -9223372036854775808_i64);
            l._ret = sub_eef81c(&[0_i64, 0_i64]);
            return None;
        }
        125 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xef7e6c | size=3056B | source=crates/kr-services/src/rewards.rs:211
// attributed_module=kr_services::rewards | attr_crate=kr-services | attr_source=crates/kr-services/src/rewards.rs:211 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef7e6c(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsEF7E6C {
        a1,
        a2,
        a3,
        i: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i8,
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
        v26: 0_i64,
        v27: 0.0_f64,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v30: 0_i64,
        v31: 0_i8,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0.0_f64,
        v5: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0.0_f64,
        v61: 0_i64,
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
        v72: 0.0_f64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ef7e6c_part0(&mut l, _pc),
            1 => sub_ef7e6c_part1(&mut l, _pc),
            2 => sub_ef7e6c_part2(&mut l, _pc),
            3 => sub_ef7e6c_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
