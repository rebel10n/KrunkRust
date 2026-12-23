// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/social.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xf208f3 | source=crates/kr-services/src/social.rs:160 | blocks=81 | chunks=3
#[allow(dead_code)]
struct LocalsF208F3 {
    a1: i64,
    i: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i8,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: f64,
    v24: f64,
    v25: f64,
    v26: i64,
    v27: i64,
    v28: f64,
    v29: f64,
    v3: i64,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v4: i8,
    v40: i64,
    v41: i8,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: f64,
    v46: f64,
    v47: i64,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: i128,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: i128,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i128,
    v61: i64,
    v62: i128,
    v63: i64,
    v64: i128,
    v65: i64,
    v66: i128,
    v67: i64,
    v68: i128,
    v69: i64,
    v7: i64,
    v70: i8,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i64,
    v75: i128,
    v76: i64,
    v77: i128,
    v78: i64,
    v79: i128,
    v8: i8,
    v80: i64,
    v81: i128,
    v82: i64,
    v83: i8,
    v9: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0xf208f3 | source=crates/kr-services/src/social.rs:160 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f208f3_part0(l: &mut LocalsF208F3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d051e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f21051 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2107b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = sub_177ccd0(&[0_i64, 0_i64]);
            l.v3 = 0_i64;
            return Some(if (l.v2 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v3 = l.v2;
            return Some(2);
        }
        2 => {
            l.v4 = (l.v3 as i8);
            return Some(if (l.v3 != 5_i64) { 3 } else { 7 });
        }
        3 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(77);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(70);
        }
        7 => {
            return Some(if ((l.v3.wrapping_add(3_i64)) == 0_i64) { 8 } else { 69 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if (((l.v3.wrapping_add(3_i64)) != 0_i64) && ((sub_f2107b(&[0_i64, 0_i64, 0_i64]) != 0_i64) && ((sub_f2107b(&[0_i64, 0_i64, 0_i64]) != 0_i64) && ((sub_f2107b(&[0_i64, 0_i64, 0_i64]) != 0_i64) && (sub_f2107b(&[0_i64, 0_i64, 0_i64]) != 0_i64))))) { 10 } else { 62 });
        }
        10 => {
            l.v5 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if ((l.v5 != 0_i64) && (({ l.v6 = sub_177ccd0(&[0_i64, 0_i64]); (l.v6 as i64) }) != 0_i64)) { 11 } else { 14 });
        }
        11 => {
            l.v7 = l.v6;
            l.v8 = (sub_cf6ddb(&[0_i64]) as i8);
            l.v9 = 0_i64;
            return Some(if ((l.v8 as i64) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v9 = l.v7;
            return Some(13);
        }
        13 => {
            return Some(15);
        }
        14 => {
            l.v9 = 0_i64;
            return Some(15);
        }
        15 => {
            l.v42 = (sub_d00bc3(&[0_i64]) as i8);
            return Some(if ((l.v5 != 0_i64) && ((({ l.v18 = sub_177ccd0(&[0_i64, 0_i64]); (l.v18 as i64) }) != 0_i64) && ({ let _ = ({ l.v19 = l.v18; (l.v19 as i64) }); (sub_cf6ddb(&[0_i64]) != 0_i64) }))) { 16 } else { 17 });
        }
        16 => {
            let _ = sub_f21051(&[0_i64, 0_i64]);
            return Some(18);
        }
        17 => {
            let _ = ((l.v50 as i64), -1_i64);
            return Some(18);
        }
        18 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            return Some(if (sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) { 19 } else { 20 });
        }
        19 => {
            l.v20 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(21);
        }
        20 => {
            l.v20 = 0_i64;
            return Some(21);
        }
        21 => {
            let _ = sub_f21051(&[0_i64, 0_i64]);
            return Some(if (sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v21 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(24);
        }
        23 => {
            l.v21 = 0_i64;
            return Some(24);
        }
        24 => {
            let _ = sub_f21051(&[0_i64, 0_i64]);
            return Some(if ((sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) && (({ l.v22 = sub_177ccd0(&[0_i64, 0_i64]); (l.v22 as i64) }) != 0_i64)) { 25 } else { 26 });
        }
        25 => {
            l.v25 = (sub_d051e8(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v44 = l.v26;
            l.v46 = ((l.v25 as i64) as f64);
            return Some(27);
        }
        26 => {
            l.v44 = 0_i64;
            return Some(27);
        }
        27 => {
            return Some(if ((sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) && (({ l.v27 = sub_177ccd0(&[0_i64, 0_i64]); (l.v27 as i64) }) != 0_i64)) { 28 } else { 29 });
        }
        28 => {
            l.v30 = (sub_d051e8(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v43 = l.v31;
            l.v45 = ((l.v30 as i64) as f64);
            return Some(30);
        }
        29 => {
            l.v43 = 0_i64;
            return Some(30);
        }
        30 => {
            return Some(if (l.v5 != 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v32 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(33);
        }
        32 => {
            l.v32 = 0_i64;
            return Some(33);
        }
        33 => {
            let _ = sub_f21051(&[0_i64, 0_i64]);
            l.v33 = l.v57;
            l.v34 = 0_i64;
            l.v35 = (l.v58.wrapping_add(1_i64));
            return Some(if (l.v57 == -1_i64) { 34 } else { 35 });
        }
        34 => {
            l.v35 = 0_i64;
            return Some(35);
        }
        35 => {
            l.v47 = l.v35;
            l.v36 = 1_i64;
            return Some(if (l.v57 == -1_i64) { 36 } else { 37 });
        }
        36 => {
            l.v33 = 0_i64;
            return Some(38);
        }
        37 => {
            l.v36 = (l.v58.wrapping_add(0_i64));
            return Some(38);
        }
        38 => {
            return Some(if (l.v5 != 0_i64) { 39 } else { 40 });
        }
        39 => {
            l.v34 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xf208f3 | source=crates/kr-services/src/social.rs:160 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f208f3_part1(l: &mut LocalsF208F3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d09f8b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ce1c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1f9e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2102e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f21051 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_f21051(&[(0_i64.wrapping_add(128_i64)), 0_i64]);
            let _ = (l.v71, l.v44);
            let _ = ((l.v71.wrapping_add(8_i64)), (l.v46 as i64));
            let _ = ((l.v71.wrapping_add(16_i64)), l.v43);
            let _ = ((l.v71.wrapping_add(24_i64)), (l.v45 as i64));
            let _ = ((l.v71.wrapping_add(32_i64)), l.v33);
            let _ = ((l.v71.wrapping_add(40_i64)), l.v36);
            let _ = ((l.v71.wrapping_add(48_i64)), l.v47);
            let _ = ((l.v71.wrapping_add(56_i64)), (l.v52 as i64));
            let _ = ((l.v71.wrapping_add(72_i64)), l.v53);
            let _ = ((l.v71.wrapping_add(80_i64)), (l.v54 as i64));
            let _ = ((l.v71.wrapping_add(96_i64)), l.v55);
            let _ = ((l.v71.wrapping_add(104_i64)), (l.v48 as i64));
            let _ = ((l.v71.wrapping_add(120_i64)), l.v49);
            let _ = ((l.v71.wrapping_add(168_i64)), l.v51);
            let _ = ((l.v71.wrapping_add(152_i64)), (l.v50 as i64));
            let _ = ((l.v71.wrapping_add(176_i64)), (l.v42 as i64));
            return Some(if (l.v44 != 2_i64) { 41 } else { 61 });
        }
        41 => {
            let _ = qmemcpy(&[l.v56, l.v71, 0_i64]);
            l.v37 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = sub_f21051(&[0_i64, 0_i64]);
            l.v38 = ((l.a1.wrapping_add(4024_i64)).wrapping_add(184_i64));
            l.i = (336_i64.wrapping_mul((l.a1.wrapping_add(4032_i64))));
            return Some(42);
        }
        42 => {
            return Some(if (l.i != 0_i64) { 43 } else { 56 });
        }
        43 => {
            return Some(if ((l.v38 != -1_i64) && (sub_d0ce1c(&[0_i64, 0_i64]) != 0_i64)) { 45 } else { 55 });
        }
        44 => {
            l.i = (l.i as i64).wrapping_sub(336_i64);
            return Some(42);
        }
        45 => {
            l.v40 = (l.v38.wrapping_sub(23_i64));
            return Some(if ((l.v40 != 2_i64) && (sub_d09f8b(&[(0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(6_i64))]) != 0_i64)) { 46 } else { 53 });
        }
        46 => {
            l.v41 = ((l.v40.wrapping_add(176_i64)) as i8);
            return Some(if (((l.v41 as i64) & 1_i64) != 0_i64) { 47 } else { 50 });
        }
        47 => {
            return Some(if (((l.v56.wrapping_add(22_i64)) & 1_i64) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            l.v41 = ((l.v56.wrapping_add(22_i64)) as i8);
            return Some(49);
        }
        49 => {
            let _ = ((((l.v56.wrapping_add(22_i64)) as u8) as i64), (l.v41 as i64));
            return Some(50);
        }
        50 => {
            return Some(if (((l.v40.wrapping_add(19_i64)) != -1_i64) && ((l.v56.wrapping_add(19_i64)) == -1_i64)) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(19_i64))]);
            let _ = sub_ea9a73(&[(0_i64.wrapping_add(19_i64))]);
            let _ = qmemcpy(&[(l.v56.wrapping_add(19_i64)), l.v71, 24_i64]);
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v38 = (l.v38 as i64).wrapping_add(42_i64);
            return Some(42);
        }
        56 => {
            l.v11 = (l.v56.wrapping_add(0_i64));
            let _ = sub_ea9a73(&[0_i64]);
            return Some(if (l.v11 != -1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(64);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v11 = 2_i64;
            return Some(64);
        }
        64 => {
            l.v12 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = sub_f21051(&[0_i64, 0_i64]);
            l.v13 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v13 != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v15 = sub_ced1b5(&[0_i64]);
            l.v14 = l.v16;
            return Some(67);
        }
        66 => {
            l.v15 = 0_i64;
            return Some(67);
        }
        67 => {
            l.v17 = (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = ((l.v72.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v73 as i64), -1_i64);
            let _ = ((l.v75 as i64), -1_i64);
            let _ = ((l.v77 as i64), -1_i64);
            l.v83 = (2_i64 as i8);
            let _ = ((l.v79 as i64), -1_i64);
            let _ = ((l.v81 as i64), -1_i64);
            let _ = (l.v71, -1_i64);
            let _ = ((l.v58.wrapping_add(22_i64)), (l.v48 as i64));
            l.v59 = l.v49;
            l.v61 = l.v74;
            l.v60 = ((l.v73 as i64) as i128);
            l.v63 = l.v76;
            l.v62 = ((l.v75 as i64) as i128);
            l.v64 = ((l.v77 as i64) as i128);
            l.v65 = l.v78;
            l.v70 = ((l.v17 as i64) as i8);
            l.v67 = l.v80;
            l.v66 = ((l.v79 as i64) as i128);
            l.v68 = ((l.v81 as i64) as i128);
            l.v69 = l.v82;
            l.v57 = l.v11;
            let _ = qmemcpy(&[l.v58, (l.v56.wrapping_add(1_i64)), 176_i64]);
            let _ = sub_f1f9e2(&[l.a1, 0_i64]);
            let _ = sub_ea9a73(&[0_i64]);
            l._ret = (1_i64 as i8);
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((sub_f2102e(&[0_i64, 0_i64, 0_i64]) == 0_i64) && ((sub_f2102e(&[0_i64, 0_i64, 0_i64]) == 0_i64) && ((sub_f2102e(&[0_i64, 0_i64, 0_i64]) == 0_i64) && (sub_f2102e(&[0_i64, 0_i64, 0_i64]) == 0_i64)))) { 71 } else { 76 });
        }
        71 => {
            return Some(if ((l.v4 as i64) != 5_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(63);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(9);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if (0_i64 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = (l.v71, 0_i64);
            let _ = ((l.v71.wrapping_add(8_i64)), 19_i64);
            let _ = ((l.v71.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v71.wrapping_add(24_i64)), 19_i64);
            let _ = ((l.v71.wrapping_add(32_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(79);
        }
        79 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xf208f3 | source=crates/kr-services/src/social.rs:160 | blocks=80..81
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f208f3_part2(l: &mut LocalsF208F3, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf208f3 | size=1822B | source=crates/kr-services/src/social.rs:160
// attributed_module=kr_services::social | attr_crate=kr-services | attr_source=crates/kr-services/src/social.rs:160 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f208f3(mut a1: i64) -> i8 {
    let mut l = LocalsF208F3 {
        a1,
        i: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i8,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0.0_f64,
        v24: 0.0_f64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v3: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_i8,
        v40: 0_i64,
        v41: 0_i8,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i128,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i8,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i128,
        v8: 0_i8,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i64,
        v83: 0_i8,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f208f3_part0(&mut l, _pc),
            1 => sub_f208f3_part1(&mut l, _pc),
            2 => sub_f208f3_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xf1ffda | size=1295B | source=crates/kr-services/src/social.rs:240
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1ffda(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i8 = 0_i8;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i128 = 0_i128;
    let mut v47: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i128 = 0_i128;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i8 = 0_i8;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i128 = 0_i128;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i8 = 0_i8;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1f9e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1ff0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f204e9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f208f3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f21011 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v52 as i64)]), 0_i64])]) == 65535_i64) { 1 } else { 17 };
            }
            1 => {
                v50 = (a1.wrapping_add(6_i64));
                v7 = (a1 as i128);
                v8 = ((a1.wrapping_add(1_i64)) as i128);
                let _ = ((v49.wrapping_add(2_i64)), (a1.wrapping_add(2_i64)));
                let _ = (v49, (v8 as i64));
                v48 = ((v7 as i64) as i128);
                v9 = a3;
                v10 = (a3.wrapping_add(1_i64));
                ptr = a3;
                v11 = (a3.wrapping_add(2_i64));
                let _ = (((v12 as i64).wrapping_add(0_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v46 = ((v12 as i64) as i128);
                v47 = 0_i64;
                let _ = sub_ef0d90(&[0_i64, 0_i64]);
                v13 = v47;
                v30 = a2;
                _pc = if (v11 != 0_i64) { 2 } else { 7 };
            }
            2 => {
                v28 = v47;
                v14 = ((32_i64.wrapping_mul(v47)).wrapping_add((((v46 as i64).wrapping_add(1_i64)).wrapping_add(1_i64))));
                v29 = v11;
                v15 = (v11.wrapping_neg());
                v16 = (v10.wrapping_add(2_i64));
                v17 = 0_i64;
                _pc = 3;
            }
            3 => {
                let _ = ((v44 as i64), 0_i64);
                v45 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, ({ let _ = (0_i64, [(v16.wrapping_sub(1_i64))]); 0_i64 }), 0_i64]);
                _pc = if (((v52 as i64).wrapping_add(0_i64)) == -1_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = ((v60.wrapping_add(0_i64)), ((v52 as i64).wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                let _ = qmemcpy(&[v60, (v52 as i64), 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (((v43.wrapping_add(2_i64)).wrapping_add(7_i64)), v45);
                let _ = ((v43.wrapping_add(7_i64)), (v44 as i64));
                let _ = ((v14.wrapping_sub(1_i64)), 5_i64);
                v18 = (((v43.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
                let _ = (v14, v43);
                let _ = ((v14.wrapping_add(15_i64)), (v18 as i64));
                v17 = (v17 as i64).wrapping_sub(1_i64) as i64;
                v14 = (v14 as i64).wrapping_add(2_i64);
                v16 = (v16 as i64).wrapping_add(6_i64);
                _pc = if (v15 != v17) { 3 } else { 6 };
            }
            6 => {
                v13 = (v28.wrapping_sub(v17));
                a2 = v30;
                v11 = v29;
                _pc = 7;
            }
            7 => {
                v19 = (48_i64.wrapping_mul(v11));
                v47 = v13;
                let _ = ((v51.wrapping_add(3_i64)), v13);
                let _ = ((v51.wrapping_add(1_i64)), _mm_loadu_si128(&[(v46 as i64)]));
                let _ = ((((v51.wrapping_add(0_i64)) as u8) as i64), 4_i64);
                let _ = sub_f204e9(&[0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(0_i64)), v10);
                let _ = ((v43.wrapping_add(2_i64)), v9);
                v33 = (v10.wrapping_add((6_i64.wrapping_mul(v11))));
                let _ = ((v43.wrapping_add(3_i64)), v33);
                v42 = v55;
                v40 = v56;
                v38 = v57;
                v37 = v58;
                v41 = v64;
                v39 = v65;
                v36 = ((v48 as i64).wrapping_add(1_i64));
                v35 = (v49.wrapping_add(0_i64));
                v20 = (v10.wrapping_add(6_i64));
                _pc = 8;
            }
            8 => {
                _pc = if (v19 != 0_i64) { 9 } else { 13 };
            }
            9 => {
                v21 = v10;
                _pc = if (v10 == -1_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 14;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v62 = ((v10.wrapping_add(1_i64)) as i128);
                v32 = (v10.wrapping_add(5_i64));
                v31 = ((v10.wrapping_add(3_i64)) as i128);
                let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v53.wrapping_add(0_i64)), -1_i64);
                let _ = ((v54.wrapping_add(0_i64)), -1_i64);
                v55 = -1_i64;
                v56 = -1_i64;
                v59 = (2_i64 as i8);
                v57 = -1_i64;
                v58 = -1_i64;
                let _ = (((v52 as i64).wrapping_add(0_i64)), -1_i64);
                v61 = v21;
                let _ = ((v63.wrapping_add(5_i64)), v32);
                let _ = ((v63.wrapping_add(3_i64)), (v31 as i64));
                v22 = v40;
                v23 = v41;
                let _ = ((v41.wrapping_add(2_i64)), (v40.wrapping_add(2_i64)));
                let _ = (v23, v22);
                v66 = (2_i64 as i8);
                v24 = v38;
                v25 = v39;
                let _ = ((v39.wrapping_add(2_i64)), (v38.wrapping_add(2_i64)));
                let _ = (v25, v24);
                let _ = ((v65.wrapping_add(5_i64)), ((v37.wrapping_add(1_i64)).wrapping_add(0_i64)));
                let _ = ((v65.wrapping_add(3_i64)), _mm_loadu_si128(&[v37]));
                let _ = qmemcpy(&[v60, (v52 as i64), 0_i64]);
                let _ = sub_f1f9e2(&[0_i64, 0_i64]);
                let _ = sub_ea9a73(&[0_i64]);
                let _ = sub_ea9a73(&[0_i64]);
                let _ = sub_ea9a73(&[0_i64]);
                v20 = (v20 as i64).wrapping_add(6_i64);
                v19 = (v19 as i64).wrapping_sub(48_i64);
                v10 = (v10 as i64).wrapping_add(6_i64);
                _pc = 8;
            }
            13 => {
                v20 = v33;
                _pc = 14;
            }
            14 => {
                let _ = ((v43.wrapping_add(1_i64)), v20);
                let _ = sub_f1ff0d(&[]);
                v26 = (sub_f208f3(&[0_i64, (0_i64.wrapping_add(1_i64))]) as i8);
                v27 = ptr;
                _pc = if ((v26 as i64) != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = (((v52 as i64).wrapping_add(0_i64)), -9223372036854775803_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_f21011(&[0_i64]);
                let _ = free(&[0_i64]);
                _pc = 18;
            }
            17 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f21011(&[a1]);
                _pc = 18;
            }
            18 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf29e22 | size=285B | source=crates/kr-services/src/social.rs:330
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f29e22(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v9.wrapping_add(0_i64)), a1);
    let _ = ((v9.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = v10; a3 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v10]), 0_i64])]) == 65535_i64) {
        if (a3 != -1_i64) {
            v10 = a3;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v8 = ((a3.wrapping_add(24_i64)) as i128);
            v11 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
            v12 = ((v8 as i64) as i128);
            v13 = (a3.wrapping_add(5_i64));
            if (0_i64 != 0_i64) {
                let _ = ((v14.wrapping_add(0_i64)), v10);
                let _ = ((v14.wrapping_add(1_i64)), 0_i64);
                let _ = ((v14.wrapping_add(2_i64)), 0_i64);
                let _ = ((v14.wrapping_add(3_i64)), 19_i64);
                let _ = ((v14.wrapping_add(4_i64)), 0_i64);
                let _ = ((v14.wrapping_add(5_i64)), 19_i64);
                let _ = ((v14.wrapping_add(6_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, v14, 1_i64]);
            }
            let _ = sub_ebd512(&[v10]);
        }
        let _ = sub_ee893f(&[v6, v7, a2]);
        let _ = free(&[a3]);
    } else {
        let _ = sub_cfd355(&[a3]);
        let _ = sub_ee675e(&[v9]);
    }
}

// evidence=ida-playable | addr=0xd54d68 | size=1699B | source=crates/kr-services/src/social.rs:358
// attributed_module=kr_services::social | attr_crate=kr-services | attr_source=crates/kr-services/src/social.rs:358 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d54d68(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v5: i8 = 0_i8;
    let mut v50: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cebaa3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d02a22 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d5540b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f31f45 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v43;
                // __m256i v44;
                let _ = sub_f31f45(&[0_i64, a2]);
                v2 = sub_cd27c1(&[0_i64, 0_i64]);
                v3 = sub_cd27c1(&[0_i64, 0_i64]);
                v4 = sub_cd27c1(&[0_i64, 0_i64]);
                _pc = if ((v48 as i64) == -1_i64) { 1 } else { 2 };
            }
            1 => {
                v5 = (-1_i64 as i8);
                _pc = 3;
            }
            2 => {
                let _ = ((v47.wrapping_add(23_i64)), v49);
                let _ = ((v47.wrapping_add(7_i64)), (v48 as i64));
                v5 = (3_i64 as i8);
                _pc = 3;
            }
            3 => {
                let _ = (v4, 0_i64);
                let _ = ((v4.wrapping_add(8_i64)), 2_i64);
                let _ = ((v4.wrapping_add(16_i64)), (v5 as i64));
                let _ = qmemcpy(&[(v4.wrapping_add(17_i64)), v47, 31_i64]);
                let _ = ((v40.wrapping_add(0_i64)), 1_i64);
                let _ = ((v40.wrapping_add(1_i64)), v4);
                let _ = ((v40.wrapping_add(2_i64)), 1_i64);
                let _ = sub_d5540b(&[0_i64, 0_i64]);
                let _ = (v3, 0_i64);
                let _ = ((v3.wrapping_add(8_i64)), 6_i64);
                v6 = (v42 as i128);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v3.wrapping_add(32_i64)), (v42.wrapping_add(2_i64)));
                let _ = ((v3.wrapping_add(16_i64)), (v6 as i64));
                let _ = ((v40.wrapping_add(0_i64)), 1_i64);
                let _ = ((v40.wrapping_add(1_i64)), v3);
                let _ = ((v40.wrapping_add(2_i64)), 1_i64);
                let _ = sub_d5540b(&[0_i64, 0_i64]);
                let _ = (v2, 0_i64);
                let _ = ((v2.wrapping_add(8_i64)), 17_i64);
                v7 = (v42 as i128);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v2.wrapping_add(32_i64)), (v42.wrapping_add(2_i64)));
                let _ = ((v2.wrapping_add(16_i64)), (v7 as i64));
                let _ = ((v42.wrapping_add(0_i64)), 1_i64);
                let _ = ((v42.wrapping_add(1_i64)), v2);
                let _ = ((v42.wrapping_add(2_i64)), 1_i64);
                let _ = sub_cebaa3(&[0_i64, 0_i64]);
                v8 = a1;
                v34 = ((a1.wrapping_add(16_i64)) as f64);
                v9 = (a2.wrapping_add(702_i64));
                v10 = (a2.wrapping_add(703_i64));
                let _ = sub_eec73d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (sub_a544d0(&[]) == 0_i64) { 4 } else { 34 };
            }
            4 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, 0_i64);
                _pc = if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 5 } else { 8 };
            }
            5 => {
                let _ = ((v42.wrapping_add(1_i64)), 0_i64);
                let _ = ((v42.wrapping_add(0_i64)), a2);
                let _ = sub_d02a22(&[0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                return (0_i64.wrapping_add((((((v8.wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v14 = sub_edd1a4(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                _pc = if ((v14 != 0_i64) && (v14 == 5_i64)) { 9 } else { 10 };
            }
            9 => {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                _pc = 11;
            }
            10 => {
                let _ = ((v45 as i64), 0_i64);
                v46 = 0_i64;
                _pc = 11;
            }
            11 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((((v42.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = ((v40.wrapping_add(0_i64)), (v42.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 13;
            }
            13 => {
                let _ = qmemcpy(&[v40, v42, 32_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v42.wrapping_add(3_i64)), v46);
                let _ = ((v42.wrapping_add(1_i64)), (v45 as i64));
                let _ = ((((v42.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (v42, 0_i64);
                v15 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v15.wrapping_add(1_i64)));
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v16, v42, 32_i64]);
                let _ = ((v16.wrapping_add(4_i64)), (v34 as i64));
                v17 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v18 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v38 = v19;
                let _ = sub_b56ba0(&[]);
                v20 = 0_i64;
                v21 = 0_i64;
                _pc = 14;
            }
            14 => {
                v22 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v22 == 0_i64) { 14 } else { 15 };
            }
            15 => {
                v23 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v20 == 1_i64) { 16 } else { 25 };
            }
            16 => {
                _pc = if (v23 >= 0_i64) { 17 } else { 24 };
            }
            17 => {
                v24 = sub_cd6176(&[0_i64]);
                v35 = v25;
                v26 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v21);
                let _ = ((v26.wrapping_add(40_i64)), v22);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v18);
                let _ = ((v26.wrapping_add(64_i64)), v38);
                let _ = ((v26.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2240_i64)), v15);
                let _ = ((v26.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4456_i64)), v24);
                let _ = ((v26.wrapping_add(4464_i64)), v35);
                v27 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v40.wrapping_add(0_i64)), v22);
                v28 = (v21.wrapping_add(96_i64));
                _pc = if (v28 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v21.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 19;
            }
            19 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v8 = a1;
                _pc = 20;
            }
            20 => {
                _pc = if (_InterlockedCompareExchange64(&[v26, 132_i64, 204_i64]) != 204_i64) { 21 } else { 22 };
            }
            21 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v26 + 16) + 32LL))(a1: v26);
                _pc = 22;
            }
            22 => {
                _pc = 6;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 33;
            }
            25 => {
                _pc = if (v23 >= 0_i64) { 26 } else { 32 };
            }
            26 => {
                v29 = sub_cd279b(&[0_i64]);
                v36 = v30;
                v26 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v21);
                let _ = ((v26.wrapping_add(40_i64)), v22);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v18);
                let _ = ((v26.wrapping_add(64_i64)), v38);
                let _ = ((v26.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2240_i64)), v15);
                let _ = ((v26.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4456_i64)), v29);
                let _ = ((v26.wrapping_add(4464_i64)), v36);
                v31 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v40.wrapping_add(0_i64)), v22);
                v32 = (v21.wrapping_add(64_i64));
                _pc = if (v32 != 0_i64) { 27 } else { 28 };
            }
            27 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v21.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 28;
            }
            28 => {
                v8 = a1;
                _pc = if (v31 != 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 30;
            }
            30 => {
                _pc = 20;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                let _ = BUG(&[]);
                _pc = 34;
            }
            34 => {
                let _ = ((v42.wrapping_add(0_i64)), a2);
                let _ = ((v42.wrapping_add(1_i64)), 0_i64);
                let _ = sub_d02a22(&[0_i64, 0_i64]);
                return (0_i64.wrapping_add((((((v8.wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xd6748d | size=1340B | source=crates/kr-services/src/social.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d6748d(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d021eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d679c9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v30;
                // __m256i v31;
                v36 = a2;
                v37 = (a3 as i128);
                v38 = (a3.wrapping_add(2_i64));
                let _ = sub_d679c9(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ((v35.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v35.wrapping_add(0_i64)) as u8) as i64), 0_i64);
                let _ = sub_ef229e(&[0_i64, 0_i64]);
                _pc = if (sub_a544d0(&[]) == 0_i64) { 1 } else { 31 };
            }
            1 => {
                let _ = ({ let _ = 0_i64; (0_i64.wrapping_add(702_i64)) });
                let _ = (0_i64, 0_i64);
                _pc = if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 2 } else { 5 };
            }
            2 => {
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = sub_d021eb(&[0_i64]);
                _pc = 3;
            }
            3 => {
                let _ = sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                return sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v5 = sub_edd1a4(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                _pc = if ((v5 != 0_i64) && (v5 == 5_i64)) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                _pc = 8;
            }
            7 => {
                let _ = ((v32 as i64), 0_i64);
                v33 = 0_i64;
                _pc = 8;
            }
            8 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((((v35.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = ((v29.wrapping_add(0_i64)), (v35.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            10 => {
                let _ = qmemcpy(&[v29, v35, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v35.wrapping_add(3_i64)), v33);
                let _ = ((v35.wrapping_add(1_i64)), (v32 as i64));
                let _ = ((((v35.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (v35, 0_i64);
                v6 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v6.wrapping_add(1_i64)));
                v7 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v7, v35, 32_i64]);
                v8 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v9 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v27 = v10;
                let _ = sub_b56ba0(&[]);
                v11 = 0_i64;
                v12 = 0_i64;
                _pc = 11;
            }
            11 => {
                v13 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v13 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                v14 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v11 == 1_i64) { 13 } else { 22 };
            }
            13 => {
                _pc = if (v14 >= 0_i64) { 14 } else { 21 };
            }
            14 => {
                v25 = sub_cd6176(&[0_i64]);
                v23 = v15;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v9);
                let _ = ((v16.wrapping_add(64_i64)), v27);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v6);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v25);
                let _ = ((v16.wrapping_add(4464_i64)), v23);
                v17 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v29.wrapping_add(0_i64)), v13);
                v18 = (v12.wrapping_add(96_i64));
                _pc = if (v18 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 16;
            }
            16 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 17;
            }
            17 => {
                _pc = if (_InterlockedCompareExchange64(&[v16, 132_i64, 204_i64]) != 204_i64) { 18 } else { 19 };
            }
            18 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v16 + 16) + 32LL))(a1: v16);
                _pc = 19;
            }
            19 => {
                _pc = 3;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 30;
            }
            22 => {
                _pc = if (v14 >= 0_i64) { 23 } else { 29 };
            }
            23 => {
                v26 = sub_cd279b(&[0_i64]);
                v24 = v19;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v9);
                let _ = ((v16.wrapping_add(64_i64)), v27);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v6);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v26);
                let _ = ((v16.wrapping_add(4464_i64)), v24);
                v20 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v29.wrapping_add(0_i64)), v13);
                v21 = (v12.wrapping_add(64_i64));
                _pc = if (v21 != 0_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 25;
            }
            25 => {
                _pc = if (v20 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 27;
            }
            27 => {
                _pc = 17;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = BUG(&[]);
                _pc = 31;
            }
            31 => {
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = sub_d021eb(&[0_i64]);
                return sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            }
            32 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xdc7197 | size=1340B | source=crates/kr-services/src/social.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_dc7197(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d019e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d679c9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v30;
                // __m256i v31;
                v36 = a2;
                v37 = (a3 as i128);
                v38 = (a3.wrapping_add(2_i64));
                let _ = sub_d679c9(&[0_i64, a2, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ((v35.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v35.wrapping_add(0_i64)) as u8) as i64), 0_i64);
                let _ = sub_ef229e(&[0_i64, 0_i64]);
                _pc = if (sub_a544d0(&[]) == 0_i64) { 1 } else { 31 };
            }
            1 => {
                let _ = ({ let _ = 0_i64; (0_i64.wrapping_add(702_i64)) });
                let _ = (0_i64, 0_i64);
                _pc = if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 2 } else { 5 };
            }
            2 => {
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = sub_d019e1(&[0_i64]);
                _pc = 3;
            }
            3 => {
                let _ = sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                return sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v5 = sub_edd1a4(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                _pc = if ((v5 != 0_i64) && (v5 == 5_i64)) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                _pc = 8;
            }
            7 => {
                let _ = ((v32 as i64), 0_i64);
                v33 = 0_i64;
                _pc = 8;
            }
            8 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((((v35.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = ((v29.wrapping_add(0_i64)), (v35.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            10 => {
                let _ = qmemcpy(&[v29, v35, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v35.wrapping_add(3_i64)), v33);
                let _ = ((v35.wrapping_add(1_i64)), (v32 as i64));
                let _ = ((((v35.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (v35, 0_i64);
                v6 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v6.wrapping_add(1_i64)));
                v7 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v7, v35, 32_i64]);
                v8 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v9 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v27 = v10;
                let _ = sub_b56ba0(&[]);
                v11 = 0_i64;
                v12 = 0_i64;
                _pc = 11;
            }
            11 => {
                v13 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v13 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                v14 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v11 == 1_i64) { 13 } else { 22 };
            }
            13 => {
                _pc = if (v14 >= 0_i64) { 14 } else { 21 };
            }
            14 => {
                v25 = sub_cd6176(&[0_i64]);
                v23 = v15;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v9);
                let _ = ((v16.wrapping_add(64_i64)), v27);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v6);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v25);
                let _ = ((v16.wrapping_add(4464_i64)), v23);
                v17 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v29.wrapping_add(0_i64)), v13);
                v18 = (v12.wrapping_add(96_i64));
                _pc = if (v18 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 16;
            }
            16 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 17;
            }
            17 => {
                _pc = if (_InterlockedCompareExchange64(&[v16, 132_i64, 204_i64]) != 204_i64) { 18 } else { 19 };
            }
            18 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v16 + 16) + 32LL))(a1: v16);
                _pc = 19;
            }
            19 => {
                _pc = 3;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 30;
            }
            22 => {
                _pc = if (v14 >= 0_i64) { 23 } else { 29 };
            }
            23 => {
                v26 = sub_cd279b(&[0_i64]);
                v24 = v19;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v9);
                let _ = ((v16.wrapping_add(64_i64)), v27);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v6);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v26);
                let _ = ((v16.wrapping_add(4464_i64)), v24);
                v20 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v29.wrapping_add(0_i64)), v13);
                v21 = (v12.wrapping_add(64_i64));
                _pc = if (v21 != 0_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 25;
            }
            25 => {
                _pc = if (v20 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 27;
            }
            27 => {
                _pc = 17;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = BUG(&[]);
                _pc = 31;
            }
            31 => {
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = sub_d019e1(&[0_i64]);
                return sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            }
            32 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xdc77c1 | size=1367B | source=crates/kr-services/src/social.rs:358
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_dc77c1(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a544d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cebaa3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d01136 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v28;
                // __m256i v29;
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v2 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(8_i64))]); 0_i64 });
                let _ = ((((v33.wrapping_add(0_i64)) as u8) as i64), 0_i64);
                let _ = sub_ef8e70(&[(0_i64.wrapping_add(702_i64)), (0_i64.wrapping_add(703_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = ((v33.wrapping_add(0_i64)), 0_i64);
                let _ = ((v33.wrapping_add(1_i64)), 8_i64);
                let _ = ((v33.wrapping_add(2_i64)), 0_i64);
                let _ = sub_cebaa3(&[0_i64, 0_i64]);
                let _ = ((v33.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v33.wrapping_add(0_i64)) as u8) as i64), 0_i64);
                let _ = sub_ef229e(&[0_i64, 0_i64]);
                _pc = if (sub_a544d0(&[]) != 0_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = ((v33.wrapping_add(0_i64)), v2);
                let _ = ((v33.wrapping_add(1_i64)), 0_i64);
                return sub_d01136(&[0_i64]);
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = ({ let _ = 0_i64; (0_i64.wrapping_add(702_i64)) });
                let _ = (0_i64, 0_i64);
                _pc = if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 4 } else { 30 };
            }
            4 => {
                v4 = sub_edd1a4(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                _pc = if ((v4 != 0_i64) && (v4 == 5_i64)) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
                _pc = 7;
            }
            6 => {
                let _ = ((v30 as i64), 0_i64);
                v31 = 0_i64;
                _pc = 7;
            }
            7 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ef6369(&[0_i64, 0_i64]);
                _pc = if ((((v33.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = ((v27.wrapping_add(0_i64)), (v33.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 9;
            }
            9 => {
                let _ = qmemcpy(&[v27, v33, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v33.wrapping_add(3_i64)), v31);
                let _ = ((v33.wrapping_add(1_i64)), (v30 as i64));
                let _ = ((((v33.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = (v33, 0_i64);
                v5 = (v2.wrapping_add(117_i64));
                let _ = ((v2.wrapping_add(117_i64)), (v5.wrapping_add(1_i64)));
                v6 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v6, v33, 32_i64]);
                v7 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v8 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v10 = v9;
                let _ = sub_b56ba0(&[]);
                v11 = 0_i64;
                v12 = 0_i64;
                _pc = 10;
            }
            10 => {
                v13 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v13 == 0_i64) { 10 } else { 11 };
            }
            11 => {
                v14 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v11 == 1_i64) { 12 } else { 21 };
            }
            12 => {
                _pc = if (v14 >= 0_i64) { 13 } else { 20 };
            }
            13 => {
                v24 = sub_cd6176(&[0_i64]);
                v22 = v15;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v8);
                let _ = ((v16.wrapping_add(64_i64)), v10);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v5);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v24);
                let _ = ((v16.wrapping_add(4464_i64)), v22);
                v17 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v27.wrapping_add(0_i64)), v13);
                v18 = (v12.wrapping_add(96_i64));
                _pc = if (v18 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 15;
            }
            15 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 16;
            }
            16 => {
                _pc = if (_InterlockedCompareExchange64(&[v16, 132_i64, 204_i64]) != 204_i64) { 17 } else { 18 };
            }
            17 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v16 + 16) + 32LL))(a1: v16);
                _pc = 18;
            }
            18 => {
                return sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 29;
            }
            21 => {
                _pc = if (v14 >= 0_i64) { 22 } else { 28 };
            }
            22 => {
                v25 = sub_cd279b(&[0_i64]);
                v23 = v19;
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, 204_i64);
                let _ = ((v16.wrapping_add(8_i64)), 0_i64);
                let _ = ((v16.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v16.wrapping_add(32_i64)), v12);
                let _ = ((v16.wrapping_add(40_i64)), v13);
                let _ = ((v16.wrapping_add(48_i64)), 0_i64);
                let _ = ((v16.wrapping_add(56_i64)), v8);
                let _ = ((v16.wrapping_add(64_i64)), v10);
                let _ = ((v16.wrapping_add(2232_i64)), 0_i64);
                let _ = ((v16.wrapping_add(2240_i64)), v5);
                let _ = ((v16.wrapping_add(4416_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4440_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4424_i64)), 0_i64);
                let _ = ((v16.wrapping_add(4456_i64)), v25);
                let _ = ((v16.wrapping_add(4464_i64)), v23);
                v20 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v27.wrapping_add(0_i64)), v13);
                v21 = (v12.wrapping_add(64_i64));
                _pc = if (v21 != 0_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v12.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 24;
            }
            24 => {
                _pc = if (v20 != 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = 16;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = BUG(&[]);
                _pc = 30;
            }
            30 => {
                let _ = ((v33.wrapping_add(1_i64)), 0_i64);
                let _ = ((v33.wrapping_add(0_i64)), v2);
                let _ = sub_d01136(&[0_i64]);
                return sub_cf5237(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            }
            31 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xd00eec | size=586B | source=crates/kr-services/src/social.rs:368
// attributed_module=kr_services::social | attr_crate=kr-services | attr_source=crates/kr-services/src/social.rs:368 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d00eec(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d01136 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 != 0_i64) {
        v6 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v6 as i64));
        let _ = (v15, a2);
        let _ = sub_d01136(&[0_i64]);
        v7 = (a3.wrapping_add(8_i64));
        v8 = (a3.wrapping_add(16_i64));
    } else {
        v9 = (a3.wrapping_add(8_i64));
        v10 = (a3.wrapping_add(16_i64));
        if (a1 == 5_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v11 = (a3.wrapping_add(24_i64));
            v12 = sub_edd1a4(&[({ let _ = (0_i64, [(a1.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v12 != 0_i64) && (v12 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v16 as i64), 0_i64);
                v17 = 0_i64;
            }
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v19 as i64), 0_i64);
            v20 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            if ((v15.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v18.wrapping_add(0_i64)), (v15.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v18, v15, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v15.wrapping_add(8_i64)), (v19 as i64));
            let _ = ((v15.wrapping_add(24_i64)), v20);
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v15.wrapping_add(24_i64)), v17);
            let _ = ((v15.wrapping_add(8_i64)), (v16 as i64));
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        v13 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v13 as i64));
        let _ = (v15, a2);
        let _ = sub_d01136(&[0_i64]);
        v7 = v9;
        v8 = v10;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xd01797 | size=586B | source=crates/kr-services/src/social.rs:368
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d01797(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d019e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 != 0_i64) {
        v6 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v6 as i64));
        let _ = (v15, a2);
        let _ = sub_d019e1(&[0_i64]);
        v7 = (a3.wrapping_add(8_i64));
        v8 = (a3.wrapping_add(16_i64));
    } else {
        v9 = (a3.wrapping_add(8_i64));
        v10 = (a3.wrapping_add(16_i64));
        if (a1 == 5_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v11 = (a3.wrapping_add(24_i64));
            v12 = sub_edd1a4(&[({ let _ = (0_i64, [(a1.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v12 != 0_i64) && (v12 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v16 as i64), 0_i64);
                v17 = 0_i64;
            }
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v19 as i64), 0_i64);
            v20 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            if ((v15.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v18.wrapping_add(0_i64)), (v15.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v18, v15, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v15.wrapping_add(8_i64)), (v19 as i64));
            let _ = ((v15.wrapping_add(24_i64)), v20);
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v15.wrapping_add(24_i64)), v17);
            let _ = ((v15.wrapping_add(8_i64)), (v16 as i64));
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        v13 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v13 as i64));
        let _ = (v15, a2);
        let _ = sub_d019e1(&[0_i64]);
        v7 = v9;
        v8 = v10;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xd01fa1 | size=586B | source=crates/kr-services/src/social.rs:368
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d01fa1(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d021eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 != 0_i64) {
        v6 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v6 as i64));
        let _ = (v15, a2);
        let _ = sub_d021eb(&[0_i64]);
        v7 = (a3.wrapping_add(8_i64));
        v8 = (a3.wrapping_add(16_i64));
    } else {
        v9 = (a3.wrapping_add(8_i64));
        v10 = (a3.wrapping_add(16_i64));
        if (a1 == 5_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v11 = (a3.wrapping_add(24_i64));
            v12 = sub_edd1a4(&[({ let _ = (0_i64, [(a1.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v12 != 0_i64) && (v12 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v16 as i64), 0_i64);
                v17 = 0_i64;
            }
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v19 as i64), 0_i64);
            v20 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            if ((v15.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v18.wrapping_add(0_i64)), (v15.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v18, v15, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v15.wrapping_add(8_i64)), (v19 as i64));
            let _ = ((v15.wrapping_add(24_i64)), v20);
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v15.wrapping_add(24_i64)), v17);
            let _ = ((v15.wrapping_add(8_i64)), (v16 as i64));
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        v13 = (a1 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v13 as i64));
        let _ = (v15, a2);
        let _ = sub_d021eb(&[0_i64]);
        v7 = v9;
        v8 = v10;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xd027ca | size=600B | source=crates/kr-services/src/social.rs:368
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d027ca(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v6: f64 = 0.0_f64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d02a22 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 != 0_i64) {
        v6 = ((a1.wrapping_add(4_i64)) as f64);
        v7 = (a1 as i128);
        let _ = ((v17.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v17.wrapping_add(8_i64)), (v7 as i64));
        let _ = (v17, a2);
        let _ = sub_d02a22(&[0_i64, 0_i64]);
        v8 = (a3.wrapping_add(8_i64));
        v9 = (a3.wrapping_add(16_i64));
    } else {
        v10 = (a3.wrapping_add(8_i64));
        v11 = (a3.wrapping_add(16_i64));
        if (a1 == 5_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v12 = (a3.wrapping_add(24_i64));
            v13 = sub_edd1a4(&[({ let _ = (0_i64, [(a1.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v13 != 0_i64) && (v13 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v18 as i64), 0_i64);
                v19 = 0_i64;
            }
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v21 as i64), 0_i64);
            v22 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            if ((v17.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v20.wrapping_add(0_i64)), (v17.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v20, v17, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v17.wrapping_add(8_i64)), (v21 as i64));
            let _ = ((v17.wrapping_add(24_i64)), v22);
            let _ = ((v17.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v17.wrapping_add(24_i64)), v19);
            let _ = ((v17.wrapping_add(8_i64)), (v18 as i64));
            let _ = ((v17.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        v14 = ((a1.wrapping_add(4_i64)) as f64);
        v15 = (a1 as i128);
        let _ = ((v17.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v17.wrapping_add(8_i64)), (v15 as i64));
        let _ = (v17, a2);
        let _ = sub_d02a22(&[0_i64, 0_i64]);
        v8 = v10;
        v9 = v11;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xefd268 | size=610B | source=crates/kr-services/src/social.rs:368
// attributed_module=kr_services::social | attr_crate=kr-services | attr_source=crates/kr-services/src/social.rs:368 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efd268(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcc3f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    v6 = (a1.wrapping_add(24_i64));
    if (a3 != 0_i64) {
        v7 = (v6 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (a1.wrapping_add(40_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v7 as i64));
        let _ = (v15, a2);
        let _ = sub_efcc3f(&[a1, a2]);
        v8 = (a3.wrapping_add(8_i64));
        v9 = (a3.wrapping_add(16_i64));
    } else {
        v10 = (a3.wrapping_add(8_i64));
        v11 = (a3.wrapping_add(16_i64));
        if (v6 == 5_i64) {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            v12 = sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(40_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v12 != 0_i64) && (v12 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v16 as i64), 0_i64);
                v17 = 0_i64;
            }
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v19 as i64), 0_i64);
            v20 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_eba294(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a3.wrapping_add(24_i64))]); 0_i64 })]);
            if ((v15.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v18.wrapping_add(0_i64)), (v15.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v18, v15, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v15.wrapping_add(8_i64)), (v19 as i64));
            let _ = ((v15.wrapping_add(24_i64)), v20);
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v15.wrapping_add(24_i64)), v17);
            let _ = ((v15.wrapping_add(8_i64)), (v16 as i64));
            let _ = ((v15.wrapping_add(0_i64)), 5_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(32_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        let _ = qmemcpy(&[v18, a1, 24_i64]);
        v13 = (v6 as i128);
        let _ = ((v15.wrapping_add(24_i64)), (v6.wrapping_add(1_i64)));
        let _ = ((v15.wrapping_add(8_i64)), (v13 as i64));
        let _ = (v15, a2);
        let _ = sub_efcc3f(&[0_i64, a2]);
        v8 = v10;
        v9 = v11;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xf07e4b | size=584B | source=crates/kr-services/src/social.rs:368
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f07e4b(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f08093 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 != 0_i64) {
        v6 = (a1 as i128);
        let _ = ((v14.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v14.wrapping_add(8_i64)), (v6 as i64));
        let _ = (v14, a2);
        let _ = sub_f08093(&[0_i64]);
        v7 = (a3.wrapping_add(8_i64));
        v8 = (a3.wrapping_add(16_i64));
    } else {
        v9 = (a3.wrapping_add(8_i64));
        v10 = (a3.wrapping_add(16_i64));
        if (a1 == 5_i64) {
            v11 = sub_edd1a4(&[({ let _ = (0_i64, [(a1.wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [(a1.wrapping_add(2_i64))]); 0_i64 }), 0_i64, 0_i64]);
            if ((v11 != 0_i64) && (v11 == 5_i64)) {
                let _ = sub_edd2e8(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            } else {
                let _ = ((v15 as i64), 0_i64);
                v16 = 0_i64;
            }
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v18 as i64), 0_i64);
            v19 = 0_i64;
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_eba294(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a3.wrapping_add(24_i64))]); 0_i64 })]);
            if ((v14.wrapping_add(0_i64)) == 255_i64) {
                let _ = ((v17.wrapping_add(0_i64)), (v14.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            let _ = qmemcpy(&[v17, v14, 0_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((v14.wrapping_add(8_i64)), (v18 as i64));
            let _ = ((v14.wrapping_add(24_i64)), v19);
            let _ = ((v14.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = ((v14.wrapping_add(24_i64)), v16);
            let _ = ((v14.wrapping_add(8_i64)), (v15 as i64));
            let _ = ((v14.wrapping_add(0_i64)), 5_i64);
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
        }
        v12 = (a1 as i128);
        let _ = ((v14.wrapping_add(24_i64)), (a1.wrapping_add(1_i64)));
        let _ = ((v14.wrapping_add(8_i64)), (v12 as i64));
        let _ = (v14, a2);
        let _ = sub_f08093(&[0_i64]);
        v7 = v9;
        v8 = v10;
    }
    return sub_3f795d(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xf21099 | size=977B | source=crates/kr-services/src/social.rs:462
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f21099(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i64 = 0_i64;
    let mut v33: i8 = 0_i8;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i8 = 0_i8;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee9974 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1f9e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f21051 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v21;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v22]), 0_i64])]) == 65535_i64) { 1 } else { 17 };
            }
            1 => {
                v5 = (a3.wrapping_add(1_i64));
                v6 = (a3.wrapping_add(2_i64));
                v7 = (a3.wrapping_add(3_i64));
                _pc = if (a3 == -1_i64) { 2 } else { 13 };
            }
            2 => {
                v8 = (32_i64.wrapping_mul(v7));
                let _ = ((v20.wrapping_add(0_i64)), (a3.wrapping_add(2_i64)));
                let _ = ((v20.wrapping_add(2_i64)), v5);
                v17 = (v6.wrapping_add(v8));
                let _ = ((v20.wrapping_add(3_i64)), (v6.wrapping_add(v8)));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v9 = (v6.wrapping_add(32_i64));
                v10 = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if (v8 != 0_i64) { 4 } else { 11 };
            }
            4 => {
                _pc = if (v6 == 255_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 12;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = ((0_i64.wrapping_add(0_i64)), v6);
                v11 = ((v6.wrapping_add(1_i64)) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (v6.wrapping_add(16_i64)));
                let _ = ((0_i64.wrapping_add(1_i64)), (v11 as i64));
                v12 = v10;
                v13 = sub_177ccd0(&[0_i64, 0_i64]);
                _pc = if ((v13 != 0_i64) && ({ let _ = ({ v14 = v13; (v14 as i64) }); (sub_cf6ddb(&[0_i64]) != 0_i64) })) { 8 } else { 9 };
            }
            8 => {
                let _ = sub_f21051(&[0_i64, 0_i64]);
                _pc = 10;
            }
            9 => {
                let _ = ((v18 as i64), -1_i64);
                _pc = 10;
            }
            10 => {
                v6 = (v6 as i64).wrapping_add(32_i64);
                v10 = v12;
                v15 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_f21051(&[0_i64, 0_i64]);
                let _ = ((v23.wrapping_add(0_i64)), -1_i64);
                let _ = ((v24 as i64), -1_i64);
                let _ = ((v26 as i64), -1_i64);
                let _ = ((v28 as i64), -1_i64);
                v33 = (2_i64 as i8);
                let _ = ((v30.wrapping_add(0_i64)), -1_i64);
                let _ = (((v31 as i64).wrapping_add(0_i64)), -1_i64);
                let _ = ((v22.wrapping_add(0_i64)), -1_i64);
                let _ = ((v35.wrapping_add(5_i64)), v25);
                let _ = ((v35.wrapping_add(3_i64)), (v24 as i64));
                let _ = ((v35.wrapping_add(8_i64)), v27);
                let _ = ((v35.wrapping_add(6_i64)), (v26 as i64));
                let _ = ((v35.wrapping_add(11_i64)), v29);
                let _ = ((v35.wrapping_add(9_i64)), (v28 as i64));
                v36 = (2_i64 as i8);
                let _ = ((v35.wrapping_add(14_i64)), v19);
                let _ = ((v35.wrapping_add(12_i64)), (v18 as i64));
                let _ = ((v35.wrapping_add(17_i64)), v32);
                let _ = ((v35.wrapping_add(15_i64)), _mm_loadu_si128(&[(v31 as i64)]));
                let _ = qmemcpy(&[v34, v22, 0_i64]);
                let _ = sub_f1f9e2(&[0_i64, 0_i64]);
                let _ = sub_ea9a73(&[0_i64]);
                let _ = sub_ea9a73(&[0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                v9 = (v9 as i64).wrapping_add(32_i64);
                v8 = (v8 as i64).wrapping_sub(32_i64);
                _pc = 3;
            }
            11 => {
                v9 = v17;
                _pc = 12;
            }
            12 => {
                let _ = ((v20.wrapping_add(1_i64)), v9);
                let _ = sub_ee9974(&[0_i64]);
                _pc = 16;
            }
            13 => {
                let _ = ((v34.wrapping_add(0_i64)), a3);
                let _ = ((v34.wrapping_add(1_i64)), v5);
                let _ = ((v34.wrapping_add(2_i64)), v6);
                let _ = ((v34.wrapping_add(3_i64)), v7);
                _pc = if (0_i64 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = ((0_i64.wrapping_add(0_i64)), v34);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((v22.wrapping_add(0_i64)), 0_i64);
                let _ = ((v22.wrapping_add(1_i64)), 19_i64);
                let _ = ((v22.wrapping_add(2_i64)), 0_i64);
                let _ = ((v22.wrapping_add(3_i64)), 19_i64);
                let _ = ((v22.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = sub_cd545e(&[0_i64]);
                _pc = 16;
            }
            16 => {
                let _ = ((v22.wrapping_add(0_i64)), -9223372036854775803_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                _pc = 18;
            }
            17 => {
                let _ = sub_cfd355(&[0_i64]);
                _pc = 18;
            }
            18 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf204e9 | size=1034B | source=crates/kr-services/src/social.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f204e9(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a47303 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f21051 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a2 != 4_i64) { 1 } else { 4 };
            }
            1 => {
                v37 = 0_i64;
                v41 = 8_i64;
                _pc = 2;
            }
            2 => {
                v35 = 0_i64;
                _pc = 16;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v3 = (a2.wrapping_add(16_i64));
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v4 = (a2.wrapping_add(24_i64));
                v41 = 8_i64;
                v45 = sub_ea9142(&[v4, 8_i64, 24_i64]);
                v46 = v5;
                v47 = 0_i64;
                let _ = sub_1a47303(&[v45, v4]);
                v6 = v46;
                v7 = v47;
                _pc = if (v4 != 0_i64) { 5 } else { 12 };
            }
            5 => {
                v34 = a1;
                v36 = v47;
                v38 = v46;
                v8 = ((24_i64.wrapping_mul(v47)).wrapping_add((v46.wrapping_add(16_i64))));
                v9 = (v4.wrapping_neg());
                v10 = 0_i64;
                _pc = 6;
            }
            6 => {
                v11 = sub_177ccd0(&[0_i64, 6_i64]);
                let _ = sub_f21051(&[v44, v11]);
                v12 = (v44.wrapping_add(0_i64));
                v13 = (v44.wrapping_add(2_i64));
                _pc = if ((v44.wrapping_add(0_i64)) == -1_i64) { 7 } else { 8 };
            }
            7 => {
                v13 = 0_i64;
                _pc = 8;
            }
            8 => {
                v14 = (v44.wrapping_add(1_i64));
                _pc = if ((v44.wrapping_add(0_i64)) == -1_i64) { 9 } else { 10 };
            }
            9 => {
                v14 = 1_i64;
                v12 = 0_i64;
                _pc = 10;
            }
            10 => {
                let _ = ((v8.wrapping_sub(2_i64)), v12);
                let _ = ((v8.wrapping_sub(1_i64)), v14);
                let _ = (v8, v13);
                v10 = (v10 as i64).wrapping_sub(1_i64) as i64;
                v8 = (v8 as i64).wrapping_add(3_i64);
                v3 = (v3 as i64).wrapping_add(32_i64);
                _pc = if (v9 != v10) { 6 } else { 11 };
            }
            11 => {
                v7 = (v36.wrapping_sub(v10));
                a1 = v34;
                v6 = v38;
                _pc = 12;
            }
            12 => {
                _pc = if (v45 == -1_i64) { 13 } else { 15 };
            }
            13 => {
                v37 = 0_i64;
                _pc = 2;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v35 = v45;
                v37 = v7;
                v41 = v6;
                _pc = 16;
            }
            16 => {
                v15 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v15.wrapping_add(1_i64)));
                v16 = sub_ea9107(&[1_i64, 0_i64]);
                v17 = sub_ee5a44(&[(a1.wrapping_add(105_i64)), v15, v16, 0_i64]);
                let _ = sub_ee5b51(&[v17, v18]);
                v19 = sub_ee5b80(&[(a1.wrapping_add(94_i64)), (a1.wrapping_add(95_i64))]);
                v21 = v20;
                let _ = sub_b56ba0(&[]);
                v22 = 0_i64;
                v23 = 0_i64;
                _pc = 17;
            }
            17 => {
                v24 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v24 == 0_i64) { 17 } else { 18 };
            }
            18 => {
                v25 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v22 == 1_i64) { 19 } else { 26 };
            }
            19 => {
                _pc = if (v25 >= 0_i64) { 20 } else { 24 };
            }
            20 => {
                v39 = sub_cd6176(&[v23]);
                v42 = v26;
                v27 = sub_ea9107(&[128_i64, 4736_i64]);
                let _ = (v27, 204_i64);
                let _ = ((v27.wrapping_add(8_i64)), 0_i64);
                let _ = ((v27.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v27.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v27.wrapping_add(32_i64)), v23);
                let _ = ((v27.wrapping_add(40_i64)), v24);
                let _ = ((v27.wrapping_add(48_i64)), 0_i64);
                let _ = ((v27.wrapping_add(56_i64)), v19);
                let _ = ((v27.wrapping_add(64_i64)), v21);
                let _ = ((v27.wrapping_add(72_i64)), v35);
                let _ = ((v27.wrapping_add(80_i64)), v41);
                let _ = ((v27.wrapping_add(88_i64)), v37);
                let _ = ((v27.wrapping_add(2352_i64)), 0_i64);
                let _ = ((v27.wrapping_add(2360_i64)), v15);
                let _ = ((v27.wrapping_add(4656_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4680_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4664_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4696_i64)), v39);
                let _ = ((v27.wrapping_add(4704_i64)), v42);
                v28 = sub_15fc719(&[(v23.wrapping_add(62_i64)), v27, v27]);
                let _ = ((v44.wrapping_add(0_i64)), v24);
                v29 = (v23.wrapping_add(96_i64));
                _pc = if (v29 != 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = ({ let _ = (v29.wrapping_add((((((v23.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v44 });
                _pc = 22;
            }
            22 => {
                let _ = sub_19d2520(&[(v23.wrapping_add(16_i64)), v28]);
                _pc = 34;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = BUG(&[]);
                _pc = 26;
            }
            26 => {
                _pc = if (v25 < 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 25;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v40 = sub_cd279b(&[v23]);
                v43 = v30;
                v27 = sub_ea9107(&[128_i64, 4736_i64]);
                let _ = (v27, 204_i64);
                let _ = ((v27.wrapping_add(8_i64)), 0_i64);
                let _ = ((v27.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v27.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v27.wrapping_add(32_i64)), v23);
                let _ = ((v27.wrapping_add(40_i64)), v24);
                let _ = ((v27.wrapping_add(48_i64)), 0_i64);
                let _ = ((v27.wrapping_add(56_i64)), v19);
                let _ = ((v27.wrapping_add(64_i64)), v21);
                let _ = ((v27.wrapping_add(72_i64)), v35);
                let _ = ((v27.wrapping_add(80_i64)), v41);
                let _ = ((v27.wrapping_add(88_i64)), v37);
                let _ = ((v27.wrapping_add(2352_i64)), 0_i64);
                let _ = ((v27.wrapping_add(2360_i64)), v15);
                let _ = ((v27.wrapping_add(4656_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4680_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4664_i64)), 0_i64);
                let _ = ((v27.wrapping_add(4696_i64)), v40);
                let _ = ((v27.wrapping_add(4704_i64)), v43);
                v31 = sub_15fc719(&[(v23.wrapping_add(39_i64)), v27, v27]);
                let _ = ((v44.wrapping_add(0_i64)), v24);
                v32 = (v23.wrapping_add(64_i64));
                _pc = if (v32 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = ({ let _ = (v32.wrapping_add((((((v23.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v44 });
                _pc = 31;
            }
            31 => {
                _pc = if (v31 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = sub_19d4920(&[v23, v31]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                result = _InterlockedCompareExchange64(&[v27, 132_i64, 204_i64]);
                _pc = if (result != 204_i64) { 35 } else { 37 };
            }
            35 => {
                return v27;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                return result;
            }
            38 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf21011 | size=29B | source=crates/kr-services/src/social.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f21011(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_3f795d(&[a1, (a1.wrapping_add(1_i64))]);
    return sub_cd6a26(&[(a1.wrapping_add(3_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf2102e | size=35B | source=crates/kr-services/src/social.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f2102e(mut a1: i64, mut a2: i64, mut a3: u64) -> bool {
    let mut v3: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = sub_177ccd0(&[a2, (a3 as i64)]);
    return ((if ((v3 == 0_i64) || (v3 == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
    false
}

// evidence=ida-playable | addr=0xf21051 | size=42B | source=crates/kr-services/src/social.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f21051(mut a1: i64, mut a2: i64) {
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2 != 0_i64) && (a2 != 0_i64)) {
        if (a2 == 3_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_30da80(&[a1, (a2.wrapping_add(16_i64)), (a2.wrapping_add(24_i64))]);
        } else {
            let _ = sub_a06f70(&[a1, a2]);
        }
    } else {
        let _ = (a1, -1_i64);
    }
}

// evidence=ida-playable | addr=0xf2107b | size=30B | source=crates/kr-services/src/social.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f2107b(mut a1: i64, mut a2: i64, mut a3: u64) -> i8 {
    let mut v3: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = sub_177ccd0(&[a2, (a3 as i64)]);
    return ((sub_d00bc3(&[v3]) & 1_i64) as i8);
    0_i8
}
