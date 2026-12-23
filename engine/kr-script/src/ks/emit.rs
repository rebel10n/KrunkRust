// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/ks/emit.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xe3fd10 | source=crates/kr-script/src/ks/emit.rs:115 | blocks=138 | chunks=4
#[allow(dead_code)]
struct LocalsE3FD10 {
    a1: i64,
    ptr: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v11: i32,
    v12: i64,
    v13: u64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: u64,
    v24: i64,
    v25: u64,
    v26: f64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v37: i64,
    v38: i64,
    v4: u64,
    v5: f64,
    v6: i64,
    v7: u64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xe3fd10 | source=crates/kr-script/src/ks/emit.rs:115 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e3fd10_part0(l: &mut LocalsE3FD10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v1 = (l.a1.wrapping_add(8_i64));
            l.v34 = l.a1;
            return Some(if (l.v1 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v3 = ((l.a1.wrapping_add(2_i64)) as u64);
            return Some(78);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = (l.a1.wrapping_add(1_i64));
            l.v3 = ((l.a1.wrapping_add(2_i64)) as u64);
            l.v4 = ((l.v3 as i64) as u64);
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 20 });
        }
        5 => {
            return Some(if (sub_352d40(&[0_i64, 0_i64, 0_i64]) != 1_i64) { 6 } else { 13 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_a05910(&[0_i64, 0_i64]);
            return Some(if (l.v6 == 0_i64) { 8 } else { 11 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.a1 = l.v34;
            return Some(78);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(33);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.v2.wrapping_add((l.v4 as i64))) == 10_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(20);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.v4 as i64) > (l.v3 as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(7);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(4);
        }
        20 => {
            l.v7 = (((l.v4 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v3 as i64) <= (l.v7 as i64)) { 21 } else { 25 });
        }
        21 => {
            return Some(if ((l.v3 as i64) != (l.v7 as i64)) { 22 } else { 24 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(24);
        }
        24 => {
            return Some(29);
        }
        25 => {
            return Some(if ((l.v2.wrapping_add((l.v7 as i64))) < -64_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(23);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            let _ = sub_a05910(&[(0_i64.wrapping_add((l.v7 as i64))), (0_i64.wrapping_sub((l.v7 as i64)))]);
            return Some(if (l.v8 == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(9);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.a1 = l.v34;
            l.v9 = (l.v34.wrapping_add(6_i64));
            l.v10 = (l.v34.wrapping_add(7_i64));
            let _ = ((l.v34.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v34.wrapping_add(7_i64)), 8_i64);
            let _ = ((l.v34.wrapping_add(8_i64)), 0_i64);
            l.v37 = l.v9;
            return Some(if ((l.v3 as i64) != 0_i64) { 34 } else { 44 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if true { 36 } else { 43 });
        }
        36 => {
            l.v11 = ((l.v2.wrapping_add(((l.v3 as i64).wrapping_sub(1_i64)))) as i32);
            return Some(if (((l.v11 as i64) != 9_i64) && ((l.v11 as i64) != 32_i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(43);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = ((l.v34.wrapping_add(2_i64)), (((l.v3 as i64).wrapping_neg()).wrapping_neg()));
            return Some(if ((l.v3 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xe3fd10 | source=crates/kr-script/src/ks/emit.rs:115 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e3fd10_part1(l: &mut LocalsE3FD10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(45);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(35);
        }
        43 => {
            return Some(46);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v3 = (0_i64 as u64);
            return Some(46);
        }
        46 => {
            l.v12 = (8_i64.wrapping_mul(l.v1));
            l.v35 = (l.v10.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (3_i64.wrapping_mul(l.v12)).wrapping_div(_d) } })));
            l.v13 = (((3_i64.wrapping_mul(l.v12)).wrapping_sub(24_i64)) as u64);
            l.ptr = l.v10;
            l.v14 = (l.v10.wrapping_add(4_i64));
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 67 });
        }
        48 => {
            l.v15 = (l.v14.wrapping_sub(4_i64));
            return Some(if (l.v15 == -1_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(67);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v16 = (l.v14.wrapping_sub(3_i64));
            l.v17 = ((l.v14.wrapping_sub(2_i64)) as u64);
            return Some(if ((l.a1.wrapping_sub((l.v3 as i64))) <= 2_i64) { 52 } else { 53 });
        }
        52 => {
            l.v21 = (l.v14.wrapping_sub(3_i64));
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = l.v21;
            l.a1 = l.v34;
            l.v2 = (l.v34.wrapping_add(1_i64));
            l.v3 = ((l.v34.wrapping_add(2_i64)) as u64);
            return Some(53);
        }
        53 => {
            let _ = ((l.v2.wrapping_add(((l.v3 as i64).wrapping_add(2_i64)))), 45_i64);
            let _ = ((l.v2.wrapping_add((l.v3 as i64))), 11552_i64);
            l.v18 = (((l.v3 as i64).wrapping_add(3_i64)) as u64);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v18 as i64));
            return Some(if ((l.v17 as i64) > (l.a1.wrapping_sub((l.v18 as i64)))) { 54 } else { 57 });
        }
        54 => {
            l.v22 = l.v16;
            let _ = sub_1c1e70(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = l.v22;
            l.a1 = l.v34;
            l.v18 = ((l.v34.wrapping_add(2_i64)) as u64);
            return Some(55);
        }
        55 => {
            l.v38 = l.v15;
            l.v19 = (l.a1.wrapping_add(1_i64));
            l.v20 = l.v16;
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add((l.v18 as i64)))]); 0_i64 }), 0_i64, 0_i64]);
            l.v16 = l.v20;
            l.v2 = l.v19;
            l.v15 = l.v38;
            l.a1 = l.v34;
            return Some(61);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if ((l.v17 as i64) != 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(55);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v3 = (((l.v17 as i64).wrapping_add((l.v18 as i64))) as u64);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v3 as i64));
            return Some(if (l.v15 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[0_i64]);
            l.a1 = l.v34;
            return Some(63);
        }
        63 => {
            l.v13 = ((l.v13 as i64).wrapping_sub(24_i64) as u64);
            l.v14 = (l.v14 as i64).wrapping_add(3_i64);
            return Some(if ((l.v13 as i64) == -24_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(74);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(47);
        }
        67 => {
            return Some(if (l.v35 != (l.v14.wrapping_sub(1_i64))) { 68 } else { 73 });
        }
        68 => {
            l.v23 = (({ let _d = 24_i64; if _d == 0 { 0_i64 } else { (l.v13 as i64).wrapping_div(_d) } }) as u64);
            return Some(69);
        }
        69 => {
            return Some(if ((l.v14.wrapping_sub(1_i64)) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[0_i64]);
            return Some(71);
        }
        71 => {
            l.v14 = (l.v14 as i64).wrapping_add(3_i64);
            l.v23 = (l.v23 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v23 as i64) != 0_i64) { 69 } else { 72 });
        }
        72 => {
            l.a1 = l.v34;
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (l.v37 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            let _ = free(&[l.ptr]);
            return Some(9);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v24 = (l.a1.wrapping_add(1_i64));
            l.v25 = ((l.v3 as i64) as u64);
            return Some(79);
        }
        79 => {
            return Some(if (sub_352d40(&[0_i64, 0_i64, 0_i64]) == 1_i64) { 80 } else { 112 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xe3fd10 | source=crates/kr-script/src/ks/emit.rs:115 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e3fd10_part2(l: &mut LocalsE3FD10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v24.wrapping_add((l.v25 as i64))) == 10_i64) { 81 } else { 108 });
        }
        81 => {
            l.v30 = (((l.v25 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v3 as i64) <= (l.v30 as i64)) { 82 } else { 86 });
        }
        82 => {
            return Some(if ((l.v3 as i64) != (l.v30 as i64)) { 83 } else { 85 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(85);
        }
        85 => {
            return Some(90);
        }
        86 => {
            return Some(if ((l.v24.wrapping_add((l.v30 as i64))) < -64_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(84);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.result = sub_a05910(&[(0_i64.wrapping_add((l.v30 as i64))), (0_i64.wrapping_sub((l.v30 as i64)))]);
            return Some(if (l.v31 == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(116);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v29 = l.v34;
            return Some(if ((l.v3 as i64) != 0_i64) { 95 } else { 102 });
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if ((l.v24.wrapping_add(((l.v3 as i64).wrapping_sub(1_i64)))) == 32_i64) { 97 } else { 101 });
        }
        97 => {
            let _ = ((l.v34.wrapping_add(2_i64)), (((l.v3 as i64).wrapping_neg()).wrapping_neg()));
            return Some(if ((l.v3 as i64) == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(103);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(96);
        }
        101 => {
            return Some(104);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v3 = (0_i64 as u64);
            return Some(104);
        }
        104 => {
            return Some(if (l.v34 == (l.v3 as i64)) { 105 } else { 106 });
        }
        105 => {
            l.result = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v29 = l.v34;
            l.v24 = (l.v34.wrapping_add(1_i64));
            return Some(106);
        }
        106 => {
            let _ = ((l.v24.wrapping_add(0_i64)), 10_i64);
            let _ = ((l.v29.wrapping_add(2_i64)), (l.v3 as i64));
            return Some(130);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if ((l.v25 as i64) > (l.v3 as i64)) { 109 } else { 111 });
        }
        109 => {
            return Some(112);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(79);
        }
        112 => {
            l.result = sub_a05910(&[0_i64, 0_i64]);
            return Some(if (l.v28 != 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(94);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v29 = l.v34;
            return Some(if ((l.v3 as i64) != 0_i64) { 117 } else { 127 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(if true { 119 } else { 126 });
        }
        119 => {
            l.result = (l.v24.wrapping_add(((l.v3 as i64).wrapping_sub(1_i64))));
            return Some(if ((l.result != 9_i64) && (l.result != 32_i64)) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xe3fd10 | source=crates/kr-script/src/ks/emit.rs:115 | blocks=120..138
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e3fd10_part3(l: &mut LocalsE3FD10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(126);
        }
        121 => {
            return Some(122);
        }
        122 => {
            let _ = ((l.v34.wrapping_add(2_i64)), (((l.v3 as i64).wrapping_neg()).wrapping_neg()));
            return Some(if ((l.v3 as i64) == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(128);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(118);
        }
        126 => {
            return Some(129);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v3 = (0_i64 as u64);
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v32 = (l.v29.wrapping_add(9_i64));
            return Some(if (l.v32 != 0_i64) { 131 } else { 136 });
        }
        131 => {
            l.v33 = l.v29;
            return Some(132);
        }
        132 => {
            return Some(if ((l.v3 as i64) == l.v33) { 133 } else { 134 });
        }
        133 => {
            l.result = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v29 = l.v34;
            l.v33 = l.v34;
            l.v24 = (l.v34.wrapping_add(1_i64));
            return Some(134);
        }
        134 => {
            let _ = ((l.v24.wrapping_add(0_i64)), 9_i64);
            let _ = ((l.v29.wrapping_add(2_i64)), (l.v3 as i64));
            l.v32 = (l.v32 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v32 != 0_i64) { 132 } else { 135 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            l._ret = l.result;
            return None;
        }
        137 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe3fd10 | size=1014B | source=crates/kr-script/src/ks/emit.rs:115
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:115 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e3fd10(mut a1: i64) -> i64 {
    let mut l = LocalsE3FD10 {
        a1,
        ptr: 0_i64,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0.0_f64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_u64,
        v5: 0.0_f64,
        v6: 0_i64,
        v7: 0_u64,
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
            0 => sub_e3fd10_part0(&mut l, _pc),
            1 => sub_e3fd10_part1(&mut l, _pc),
            2 => sub_e3fd10_part2(&mut l, _pc),
            3 => sub_e3fd10_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xe41310 | source=crates/kr-script/src/ks/emit.rs:470 | blocks=64 | chunks=2
#[allow(dead_code)]
struct LocalsE41310 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    a5: u32,
    a6: i64,
    a8: i64,
    n: u64,
    ptr: i64,
    s1: i64,
    v14: i64,
    v15: i128,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i128,
    v29: i64,
    v30: i128,
    v31: i64,
    v32: i32,
    v33: u64,
    v34: i128,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: i64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: bool,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: f64,
    v48: i32,
    v49: i32,
    v50: i64,
    v52: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i64,
    v8: i64,
}

// split-helper 1/2 | addr=0xe41310 | source=crates/kr-script/src/ks/emit.rs:470 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e41310_part0(l: &mut LocalsE41310, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4cf00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v8 = l.a6;
            let _ = ((l.v59.wrapping_add(0_i64)), l.a6);
            let _ = ((l.v59.wrapping_add(1_i64)), (l.n as i64));
            let _ = sub_e4cf00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 1 } else { 7 });
        }
        1 => {
            l.v15 = (_mm_loadu_si128(&[l.ptr]) as i128);
            let _ = ((l.a1.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v61 as i64)]));
            let _ = (l.a1, (l.v15 as i64));
            l.v16 = l.a8;
            let _ = sub_e37020(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if (l.a8 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v48 = ((l.a4 as i64) as i32);
            l.v55 = l.a1;
            l.v49 = ((l.a5 as i64) as i32);
            return Some(if (l.a3 == 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(9);
        }
        9 => {
            l.v17 = l.a2;
            l.v18 = (48_i64.wrapping_mul(l.a3));
            l.v19 = l.a2;
            l.v43 = ((if ((l.a2.wrapping_add(((48_i64.wrapping_mul(l.a3)).wrapping_sub(24_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = (l.n as i64);
            l.v54 = (48_i64.wrapping_mul(l.a3));
            return Some(if ((l.v43 as i64) != 0_i64) { 10 } else { 36 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if (l.v20 == 4_i64) { 12 } else { 25 });
        }
        12 => {
            l.v16 = l.a8;
            l.v32 = ((l.v48 as i64) as i32);
            return Some(if (l.v8 == 1162690887_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(58);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v39 = malloc(&[0_i64]);
            return Some(if (l.v39 != 0_i64) { 16 } else { 24 });
        }
        16 => {
            l.v40 = l.v39;
            l.v41 = ((l.n as i64) as u64);
            return Some(17);
        }
        17 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v20 = (l.n as i64);
            l.v19 = l.v17;
            l.v18 = l.v54;
            return Some(18);
        }
        18 => {
            l.v50 = l.v20;
            let _ = (0_i64, l.v40);
            l.v52 = l.v20;
            let _ = sub_e36d00(&[0_i64, (0_i64.wrapping_add((l.v18.wrapping_sub(48_i64)))), 0_i64, 0_i64]);
            l.v45 = (l.ptr.wrapping_add(0_i64));
            l.v46 = l.v55;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 19 } else { 22 });
        }
        19 => {
            let _ = sub_e37020(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v45 != 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            let _ = (l.v46, -1_i64);
            return None;
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(34);
        }
        25 => {
            l.v43 = ((if (l.v20 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v16 = l.a8;
            return Some(if (l.v20 < 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(27);
        }
        27 => {
            return Some(if ((l.v43 as i64) != 0_i64) { 28 } else { 30 });
        }
        28 => {
            l.v40 = (0_i64.wrapping_add(1_i64));
            return Some(18);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v44 = malloc(&[0_i64]);
            return Some(if (l.v44 != 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v40 = l.v44;
            l.v41 = ((l.n as i64) as u64);
            return Some(17);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v47 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_e41700(&[0_i64]);
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v21 = (l.a2.wrapping_add(l.v18));
            l.v22 = (l.a2.wrapping_add((l.v18.wrapping_sub(16_i64))));
            l.v23 = (l.a2.wrapping_add((l.v18.wrapping_sub(8_i64))));
            l.s1 = l.v8;
            l.v24 = (sub_a34590(&[0_i64, 0_i64]) as u64);
            l.v25 = (l.v21.wrapping_sub(48_i64));
            l.v26 = (l.v21.wrapping_sub(40_i64));
            l.v27 = (_mm_cvtsi32_si128(&[((l.v24 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v28 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v27 as i64), (l.v27 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v29 = 0_i64;
            l.v30 = (-1_i64 as i128);
            l.v31 = 0_i64;
            l.v32 = ((l.v48 as i64) as i32);
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 46 });
        }
        38 => {
            l.v33 = ((l.v26 & (l.v24 as i64)) as u64);
            l.v34 = (_mm_loadu_si128(&[(l.v25.wrapping_add((l.v33 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v34 as i64), (l.v28 as i64)])]));
            l.v16 = l.a8;
            l.v20 = (l.n as i64);
            return Some(if (0_i64 != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xe41310 | source=crates/kr-script/src/ks/emit.rs:470 | blocks=40..64
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e41310_part1(l: &mut LocalsE41310, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v19 = l.v17;
            l.v8 = l.s1;
            l.v18 = l.v54;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v34 as i64), (l.v30 as i64)])]) != 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(11);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v24 = ((l.v29.wrapping_add(((l.v33 as i64).wrapping_add(16_i64)))) as u64);
            l.v29 = (l.v29 as i64).wrapping_add(16_i64);
            return Some(37);
        }
        46 => {
            l.v57 = l.v26;
            l.v63 = ((l.v28 as i64) as i128);
            l.v56 = l.v29;
            l.v62 = ((l.v34 as i64) as i128);
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 57 });
        }
        48 => {
            l.v58 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v36 = (-88_i64.wrapping_mul((l.v26 & ((l.v33 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v20 == (l.v25.wrapping_add((l.v36.wrapping_sub(72_i64))))) { 49 } else { 53 });
        }
        49 => {
            l.v37 = l.v31;
            l.v38 = (({ let _ = (0_i64, [l.s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v25.wrapping_add((l.v36.wrapping_sub(80_i64))))]); 0_i64 }), 0_i64]); 0_i64 }) as i32);
            l.v31 = l.v37;
            l.v20 = (l.n as i64);
            return Some(if ((l.v38 as i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(57);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = (0_i64, (l.v58.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (l.v58 & (l.v58.wrapping_sub(1_i64))));
            l.v26 = l.v57;
            l.v28 = (_mm_load_si128(&[(l.v63 as i64)]) as i128);
            l.v29 = l.v56;
            l.v30 = (-1_i64 as i128);
            l.v34 = (_mm_load_si128(&[(l.v62 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(42);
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
            l.v50 = l.v59;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v50 = l.ptr;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(60);
        }
        60 => {
            l.v42 = l.v55;
            let _ = (((l.v55.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v65);
            let _ = (l.v42, _mm_loadu_si128(&[(l.v64 as i64)]));
            let _ = (((l.v42.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v32 as i64));
            let _ = (((l.v42.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v49 as i64));
            let _ = sub_e37020(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if (l.v16 != 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(5);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe41310 | size=999B | source=crates/kr-script/src/ks/emit.rs:470
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:470 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e41310(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32, mut a5: u32, mut a6: i64, mut n: u64, mut a8: i64) {
    let mut l = LocalsE41310 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a8,
        n,
        ptr: 0_i64,
        s1: 0_i64,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_u64,
        v34: 0_i128,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: false,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0.0_f64,
        v48: 0_i32,
        v49: 0_i32,
        v50: 0_i64,
        v52: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i64,
        v8: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e41310_part0(&mut l, _pc),
            1 => sub_e41310_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1495 | chunks=38
#[allow(dead_code)]
struct LocalsE373D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    data_ptr: i64,
    i: i64,
    ii: i64,
    j: i64,
    jj: i64,
    k: u64,
    length: u64,
    m: u64,
    m512i_i64: i64,
    n: u64,
    size: i64,
    src: i64,
    v10: u64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: i64,
    v11: i32,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i64,
    v118: i128,
    v119: i64,
    v12: u32,
    v120: i64,
    v121: i128,
    v122: u64,
    v123: u64,
    v124: u64,
    v125: i64,
    v126: u64,
    v127: u64,
    v128: i32,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: u64,
    v134: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i32,
    v14: i64,
    v140: i8,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: u64,
    v154: i64,
    v155: u64,
    v156: u64,
    v157: u64,
    v158: u64,
    v159: u64,
    v16: u32,
    v160: i64,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: i8,
    v166: i64,
    v167: i64,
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
    v178: i64,
    v179: i64,
    v18: i64,
    v180: u64,
    v181: i64,
    v182: u64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: u64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: u64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: u64,
    v196: i64,
    v197: i128,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: u64,
    v216: bool,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i128,
    v225: i64,
    v226: i64,
    v227: bool,
    v228: i64,
    v229: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: u64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i128,
    v24: i64,
    v240: i128,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: u64,
    v254: i64,
    v255: u64,
    v256: i64,
    v257: u64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i32,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: u64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i128,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i128,
    v305: i64,
    v306: i64,
    v307: u64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: u64,
    v311: i64,
    v312: u64,
    v313: u64,
    v314: i64,
    v315: u64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i128,
    v325: i128,
    v326: i64,
    v327: i128,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: u64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v338: u64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: u64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: u64,
    v350: u64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: u64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: u64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: u64,
    v37: i32,
    v370: u64,
    v371: i64,
    v372: i64,
    v373: u64,
    v374: i64,
    v375: u64,
    v377: i64,
    v378: u64,
    v379: i64,
    v38: u64,
    v380: i64,
    v381: i64,
    v382: u64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: u64,
    v390: i64,
    v391: i64,
    v392: u64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: u64,
    v398: i64,
    v399: i32,
    v4: i64,
    v400: i8,
    v401: u64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: bool,
    v409: i64,
    v41: u64,
    v410: i64,
    v411: i64,
    v412: u64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: u64,
    v417: i64,
    v418: i32,
    v419: i8,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: u64,
    v431: u64,
    v432: i64,
    v433: i32,
    v434: u8,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v445: i64,
    v446: i64,
    v447: u64,
    v448: i64,
    v449: i32,
    v45: u64,
    v450: i8,
    v451: u64,
    v453: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: u64,
    v459: u64,
    v46: i64,
    v460: i64,
    v461: i32,
    v462: u8,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: u64,
    v471: u64,
    v472: i64,
    v473: i32,
    v474: i8,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: u32,
    v480: u64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i32,
    v489: i32,
    v49: i64,
    v490: i32,
    v491: i32,
    v492: i8,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: u64,
    v501: i64,
    v503: i64,
    v504: u64,
    v505: u64,
    v506: u64,
    v507: u64,
    v508: i64,
    v509: u64,
    v51: i64,
    v510: u64,
    v511: u64,
    v512: u64,
    v513: u64,
    v514: u64,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: u64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: u32,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: bool,
    v546: i64,
    v547: u32,
    v548: i64,
    v549: i64,
    v55: i128,
    v550: i64,
    v551: i8,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: u64,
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
    v57: i64,
    v570: i64,
    v571: i64,
    v572: i8,
    v573: i64,
    v574: i64,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: u64,
    v586: i64,
    v587: i64,
    v588: u64,
    v589: i64,
    v59: u64,
    v591: i64,
    v594: i64,
    v595: u64,
    v596: u32,
    v598: i64,
    v599: i64,
    v6: i64,
    v60: i64,
    v600: i64,
    v601: i64,
    v602: i32,
    v604: i64,
    v605: u32,
    v606: i64,
    v607: i64,
    v608: i128,
    v609: u64,
    v61: u32,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i32,
    v618: i64,
    v62: i64,
    v620: i64,
    v621: i64,
    v622: i64,
    v623: i128,
    v624: i64,
    v625: u64,
    v626: u64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: f64,
    v630: u64,
    v631: i64,
    v632: u64,
    v633: i64,
    v634: i64,
    v64: f64,
    v65: u64,
    v66: i64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: u32,
    v81: i64,
    v82: u32,
    v83: i64,
    v84: i64,
    v85: u32,
    v86: i64,
    v87: i64,
    v88: i32,
    v89: i64,
    v9: i64,
    v90: u32,
    v91: u32,
    v92: i64,
    v93: i64,
    v94: bool,
    v95: u64,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part0(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fd10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // usize v452;
            // __m512i v590;
            // __m512i ptr;
            // __m256i v603;
            // __m256i v635;
            l.v5 = l.a3;
            l.v6 = l.a2;
            l.v630 = (384307168202282326_i64 as u64);
            l.v610 = l.a1;
            return Some(if (l.a4 == 0_i64) { 1 } else { 695 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if ((l.v6.wrapping_add(96_i64)) == 1_i64) { 3 } else { 34 });
        }
        3 => {
            l.v257 = ((l.v6.wrapping_add(80_i64)) as u64);
            return Some(if ((l.v257 as i64) < (l.v6.wrapping_add(40_i64))) { 4 } else { 32 });
        }
        4 => {
            l.v503 = (l.v6.wrapping_add(48_i64));
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 29 });
        }
        6 => {
            l.v261 = (l.v6.wrapping_add(32_i64));
            l.v262 = ((l.v261.wrapping_add(((32_i64.wrapping_mul((l.v257 as i64))).wrapping_add(24_i64)))) as i32);
            l.v24 = (l.v261.wrapping_add(((32_i64.wrapping_mul((l.v257 as i64))).wrapping_add(16_i64))));
            l.v8 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v24 != 0_i64) { 7 } else { 11 });
        }
        7 => {
            l.v263 = (l.v261.wrapping_add(((32_i64.wrapping_mul((l.v257 as i64))).wrapping_add(8_i64))));
            l.v264 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v261.wrapping_add(((32_i64.wrapping_mul((l.v257 as i64))).wrapping_add(16_i64))))]); 0_i64 })]);
            return Some(if (l.v264 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(938);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v8 = l.v264;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(11);
        }
        11 => {
            let _ = ((l.a2.wrapping_add(80_i64)), ((l.v257 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v262 as i64) == (l.a2.wrapping_add(92_i64))) { 12 } else { 16 });
        }
        12 => {
            l.v258 = (l.a2.wrapping_add(64_i64));
            return Some(if (l.v258 == (l.a2.wrapping_add(48_i64))) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_224400(&[0_i64]);
            return Some(14);
        }
        14 => {
            l.v259 = (l.a2.wrapping_add(56_i64));
            l.v260 = (3_i64.wrapping_mul(l.v258));
            let _ = ((l.v259.wrapping_add((8_i64.wrapping_mul(l.v260)))), l.v24);
            let _ = ((l.v259.wrapping_add(((8_i64.wrapping_mul(l.v260)).wrapping_add(8_i64)))), l.v8);
            let _ = ((l.v259.wrapping_add(((8_i64.wrapping_mul(l.v260)).wrapping_add(16_i64)))), l.v24);
            l.v6 = l.a2;
            let _ = ((l.a2.wrapping_add(64_i64)), (l.v258.wrapping_add(1_i64)));
            return Some(25);
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = sub_e3fd10(&[0_i64]);
            l.v265 = (l.a2.wrapping_add(16_i64));
            return Some(if ((l.a2.wrapping_sub(l.v265)) <= 1_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v265 = (l.a2.wrapping_add(16_i64));
            return Some(18);
        }
        18 => {
            let _ = (((l.a2.wrapping_add(8_i64)).wrapping_add(l.v265)), 11565_i64);
            l.v266 = (l.v265.wrapping_add(2_i64));
            let _ = ((l.a2.wrapping_add(16_i64)), l.v266);
            return Some(if (l.v24 > (l.a2.wrapping_sub(l.v266))) { 19 } else { 21 });
        }
        19 => {
            return Some(29);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v6 = l.a2;
            return Some(if (l.v24 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(30);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v257 = ((l.v6.wrapping_add(80_i64)) as u64);
            return Some(if ((l.v257 as i64) >= (l.v6.wrapping_add(40_i64))) { 26 } else { 28 });
        }
        26 => {
            return Some(33);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(5);
        }
        29 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v6 = l.a2;
            l.v266 = (l.a2.wrapping_add(16_i64));
            return Some(30);
        }
        30 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v266.wrapping_add((l.v6.wrapping_add(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v24.wrapping_add(l.v266)));
            let _ = free(&[0_i64]);
            l.v6 = l.a2;
            return Some(25);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = sub_e3fd10(&[0_i64]);
            l.v6 = l.a2;
            return Some(34);
        }
        34 => {
            let _ = ((l.v623 as i64), 0_i64);
            let _ = (((l.v623 as i64).wrapping_add(1_i64)), 8_i64);
            l.v624 = 0_i64;
            l.v267 = (l.v6.wrapping_add(152_i64));
            l.v268 = (l.v6.wrapping_add(160_i64));
            l.v269 = l.v6;
            l.v270 = (l.v6.wrapping_add(168_i64));
            let _ = ((l.v269.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v269.wrapping_add(20_i64)), 8_i64);
            let _ = ((l.v269.wrapping_add(21_i64)), 0_i64);
            l.v271 = (l.v268.wrapping_add((5_i64.wrapping_mul(l.v270))));
            l.v272 = l.v268;
            return Some(if (l.v270 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(240);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v531 = (l.v269.wrapping_add(40_i64));
            l.v8 = 0_i64;
            l.v630 = (l.v630 as i64).wrapping_sub(1_i64) as u64;
            l.m = (0_i64 as u64);
            l.v273 = l.v268;
            return Some(38);
        }
        38 => {
            return Some(if true { 39 } else { 239 });
        }
        39 => {
            l.v274 = l.v273;
            let _ = (l.size, (l.v273.wrapping_add(3_i64)));
            l.v543 = (l.v273.wrapping_add(5_i64));
            let _ = (l.src, (l.v273.wrapping_add(1_i64)));
            return Some(if (l.v274 == -1_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part1(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(239);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v274);
            let _ = ((0_i64.wrapping_add(3_i64)), l.size);
            let _ = ((0_i64.wrapping_add(1_i64)), l.src);
            l.v38 = ((l.a2.wrapping_add(346_i64)) as u64);
            l.v39 = ((l.size.wrapping_add(1_i64)) as u64);
            l.v275 = (((l.size.wrapping_add(0_i64)).wrapping_add(56_i64)) as u64);
            return Some(if ((l.v275 as i64) < (l.size.wrapping_add(1_i64))) { 43 } else { 44 });
        }
        43 => {
            l.v39 = (((0_i64.wrapping_add(3_i64)).wrapping_add(56_i64)) as u64);
            return Some(44);
        }
        44 => {
            l.v550 = (l.v39 as i64);
            return Some(if ((l.v275 as i64) != 0_i64) { 45 } else { 57 });
        }
        45 => {
            return Some(if ((l.v275 as i64) > (l.v630 as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(922);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v572 = ((l.a2.wrapping_add(346_i64)) as i8);
            l.v583 = (0_i64.wrapping_add(3_i64));
            l.v594 = l.v271;
            l.v595 = (l.v267 as u64);
            l.v589 = l.v268;
            l.v600 = (l.v275 as i64);
            l.v24 = (24_i64.wrapping_mul((l.v275 as i64)));
            l.v522 = sub_308640(&[(0_i64.wrapping_mul((l.v275 as i64))), 0_i64]);
            return Some(if (l.v522 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(940);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (l.v600 == (0_i64.wrapping_add(1_i64))) { 52 } else { 53 });
        }
        52 => {
            l.v276 = 0_i64;
            return Some(56);
        }
        53 => {
            l.v321 = (l.v600.wrapping_sub(1_i64));
            l.v322 = l.v522;
            l.v276 = 0_i64;
            return Some(54);
        }
        54 => {
            let _ = ((l.v601.wrapping_add(0_i64)), (l.v276.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v601);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v322.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v322, 0_i64);
            l.v322 = (l.v322 as i64).wrapping_add(3_i64);
            l.v276 = (l.v276 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v321 != l.v276) { 54 } else { 55 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = ((l.v601.wrapping_add(0_i64)), l.v600);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v601);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v8 = 0_i64;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v323 = (3_i64.wrapping_mul(l.v276));
            l.v277 = l.v522;
            let _ = ((l.v522.wrapping_add((l.v323.wrapping_add(2_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v522.wrapping_add(l.v323)), 0_i64);
            l.v503 = (l.v276.wrapping_add(1_i64));
            l.v278 = (l.v583.wrapping_add(7_i64));
            l.v268 = l.v589;
            l.v267 = (l.v595 as i64);
            l.v271 = l.v594;
            return Some(58);
        }
        57 => {
            l.v572 = ((l.a2.wrapping_add(346_i64)) as i8);
            l.v583 = (0_i64.wrapping_add(3_i64));
            l.v600 = 0_i64;
            l.v277 = 8_i64;
            l.v278 = 0_i64;
            l.v503 = 0_i64;
            return Some(58);
        }
        58 => {
            let _ = ((l.v608 as i64), 0_i64);
            let _ = (((l.v608 as i64).wrapping_add(1_i64)), 8_i64);
            l.v609 = (0_i64 as u64);
            l.v523 = l.v277;
            l.v589 = l.v268;
            l.v595 = (l.v267 as u64);
            l.v594 = l.v271;
            return Some(if (l.v550 != 0_i64) { 59 } else { 128 });
        }
        59 => {
            return Some(if ((l.v572 as i64) != 0_i64) { 60 } else { 85 });
        }
        60 => {
            l.v562 = (24_i64.wrapping_mul(l.v278));
            l.v279 = 8_i64;
            l.v280 = 0_i64;
            l.v281 = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 84 });
        }
        62 => {
            return Some(if (l.v562 == l.v280) { 63 } else { 65 });
        }
        63 => {
            return Some(130);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if (l.v503 == l.v281) { 66 } else { 68 });
        }
        66 => {
            return Some(941);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v277.wrapping_add(l.v280)));
            l.v283 = l.v277;
            l.v24 = (l.v277.wrapping_add((l.v280.wrapping_add(16_i64))));
            return Some(if (l.v24 != 0_i64) { 69 } else { 76 });
        }
        69 => {
            l.v284 = (l.v283.wrapping_add((l.v280.wrapping_add(8_i64))));
            l.v285 = malloc(&[0_i64]);
            return Some(if (l.v285 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(938);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v282 = l.v285;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v281 == (l.v608 as i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_224400(&[0_i64]);
            l.v279 = ((l.v608 as i64).wrapping_add(1_i64));
            return Some(75);
        }
        75 => {
            return Some(80);
        }
        76 => {
            l.v282 = 1_i64;
            return Some(if (l.v281 == (l.v608 as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(74);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part2(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v281 = (l.v281.wrapping_add(1_i64));
            let _ = ((l.v279.wrapping_add(l.v280)), l.v24);
            let _ = ((l.v279.wrapping_add((l.v280.wrapping_add(8_i64)))), l.v282);
            let _ = ((l.v279.wrapping_add((l.v280.wrapping_add(16_i64)))), l.v24);
            l.v609 = (l.v281 as u64);
            l.v280 = (l.v280 as i64).wrapping_add(24_i64);
            l.v8 = 0_i64;
            l.v277 = l.v523;
            return Some(if (l.v550 == l.v281) { 81 } else { 83 });
        }
        81 => {
            return Some(130);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(61);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v292 = (l.v583.wrapping_add(6_i64));
            l.v563 = (24_i64.wrapping_mul(l.v278));
            l.v293 = 8_i64;
            l.v294 = 0_i64;
            l.v281 = 0_i64;
            return Some(86);
        }
        86 => {
            return Some(if (2_i64 != 0_i64) { 87 } else { 127 });
        }
        87 => {
            return Some(if (l.v563 != l.v294) { 88 } else { 125 });
        }
        88 => {
            return Some(if (l.v503 == l.v281) { 89 } else { 91 });
        }
        89 => {
            return Some(941);
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v277.wrapping_add(l.v294)));
            return Some(match (l.v292.wrapping_add(16_i64)) {
                0_i64 => 93, /* unrecovered variant at 0xe373d0 */
                1_i64 => 108, /* unrecovered variant at 0xe373d0 */
                2_i64 => 110, /* unrecovered variant at 0xe373d0 */
                3_i64 => 112, /* unrecovered variant at 0xe373d0 */
                4_i64 => 114, /* unrecovered variant at 0xe373d0 */
                5_i64 => 116, /* unrecovered variant at 0xe373d0 */
                6_i64 => 118, /* unrecovered variant at 0xe373d0 */
                _ => 124, /* unrecovered default arm at 0xe373d0 */
            });
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v296 = l.v277;
            l.v24 = (l.v277.wrapping_add((l.v294.wrapping_add(16_i64))));
            return Some(if (l.v24 != 0_i64) { 94 } else { 98 });
        }
        94 => {
            l.v559 = (l.v296.wrapping_add((l.v294.wrapping_add(8_i64))));
            l.v297 = malloc(&[0_i64]);
            return Some(if (l.v297 == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(938);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v298 = l.v297;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(99);
        }
        98 => {
            l.v298 = (0_i64.wrapping_add(1_i64));
            return Some(99);
        }
        99 => {
            let _ = ((l.v606.wrapping_add(0_i64)), l.v24);
            let _ = ((l.v606.wrapping_add(1_i64)), l.v298);
            let _ = ((l.v606.wrapping_add(2_i64)), l.v24);
            l.v8 = 0_i64;
            l.v277 = l.v523;
            return Some(if (l.v281 == (l.v608 as i64)) { 100 } else { 102 });
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = sub_224400(&[0_i64]);
            l.v293 = ((l.v608 as i64).wrapping_add(1_i64));
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v292 = (l.v292 as i64).wrapping_add(24_i64);
            l.v281 = (l.v281.wrapping_add(1_i64));
            let _ = qmemcpy(&[(l.v293.wrapping_add(l.v294)), l.v606, 24_i64]);
            l.v609 = (l.v281 as u64);
            l.v294 = (l.v294 as i64).wrapping_add(24_i64);
            return Some(if (l.v550 != l.v281) { 104 } else { 106 });
        }
        104 => {
            return Some(86);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(130);
        }
        107 => {
            return Some(108);
        }
        108 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v295 = 0_i64;
            return Some(119);
        }
        119 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v281 != (l.v608 as i64)) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part3(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(103);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(101);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(127);
        }
        126 => {
            return Some(86);
        }
        127 => {
            return Some(129);
        }
        128 => {
            l.v281 = 0_i64;
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            l.v286 = 9_i64;
            l.v287 = 0_i64;
            return Some(if ((l.a2.wrapping_add(355_i64)) == 2_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            l.v286 = 19_i64;
            l.v287 = 0_i64;
            return Some(132);
        }
        132 => {
            return Some(if (l.v281 != 0_i64) { 133 } else { 139 });
        }
        133 => {
            let _ = sub_e42200(&[0_i64, ({ let _ = (0_i64, [((l.v608 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, (0_i64.wrapping_add(48588876_i64)), 0_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 134 } else { 135 });
        }
        134 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(135);
        }
        135 => {
            let _ = qmemcpy(&[l.v604, l.v601, 0_i64]);
            l.v288 = l.v583;
            return Some(if ((l.v583.wrapping_add(5_i64)) != 4_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(147);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(150);
        }
        139 => {
            l.v18 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 140 } else { 144 });
        }
        140 => {
            l.v289 = (0_i64.wrapping_add(1_i64));
            l.v290 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v290 == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(1175);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v291 = l.v290;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(145);
        }
        144 => {
            l.v291 = (0_i64.wrapping_add(1_i64));
            return Some(145);
        }
        145 => {
            let _ = ((l.v604.wrapping_add(0_i64)), l.v18);
            let _ = ((l.v604.wrapping_add(1_i64)), l.v291);
            let _ = ((l.v604.wrapping_add(2_i64)), l.v18);
            l.v288 = l.v583;
            return Some(if ((l.v583.wrapping_add(5_i64)) != 4_i64) { 146 } else { 149 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v604);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v300 = 0_i64;
            return Some(152);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v299 = (l.v288.wrapping_add(4_i64));
            return Some(if (l.v299 == 1684631414_i64) { 151 } else { 157 });
        }
        151 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v604);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v300 = 0_i64;
            return Some(152);
        }
        152 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v587, 0_i64);
            l.v588 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v572 as i64) != 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(162);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(165);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (l.v299 != 1819242338_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(147);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part4(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v572 as i64) != 0_i64) { 161 } else { 164 });
        }
        161 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v604);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v587, 0_i64);
            l.v588 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(162);
        }
        162 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v288);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v599, 0_i64, 24_i64]);
            return Some(177);
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v604);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v587, 0_i64);
            l.v588 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(165);
        }
        165 => {
            l.v18 = (l.v288.wrapping_add(3_i64));
            return Some(if (l.v18 < 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(922);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(if (l.v18 != 0_i64) { 169 } else { 173 });
        }
        169 => {
            l.v301 = (l.v288.wrapping_add(2_i64));
            l.v302 = malloc(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if (l.v302 == 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(1175);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v303 = l.v302;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(174);
        }
        173 => {
            l.v303 = (0_i64.wrapping_add(1_i64));
            return Some(174);
        }
        174 => {
            let _ = ((l.v599.wrapping_add(0_i64)), l.v18);
            let _ = ((l.v599.wrapping_add(1_i64)), l.v303);
            let _ = ((l.v599.wrapping_add(2_i64)), l.v18);
            return Some(if ((l.a2.wrapping_add(352_i64)) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            l.v287 = (0_i64.wrapping_add(1_i64));
            l.v286 = 0_i64;
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v620 = l.v287;
            l.v621 = l.v286;
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(48588876_i64)), 0_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v599);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), l.v620);
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), l.v587);
            let _ = ((0_i64.wrapping_add(7_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(179);
        }
        179 => {
            l.v304 = (l.v601 as i128);
            l.v305 = (l.v601.wrapping_add(2_i64));
            let _ = ((l.v601.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v601.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v601.wrapping_add(2_i64)), 0_i64);
            l.v573 = l.v305;
            let _ = sub_351dc0(&[0_i64, ({ let _ = (0_i64, [((l.v304 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v306 = 1_i64;
            l.v307 = (0_i64 as u64);
            l.v308 = 0_i64;
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 180 } else { 198 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if true { 182 } else { 195 });
        }
        182 => {
            l.v309 = (0_i64.wrapping_add(2_i64));
            l.v310 = (((0_i64.wrapping_add(1_i64)).wrapping_sub(l.v308)) as u64);
            l.v311 = (l.v601.wrapping_add(0_i64));
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_sub(l.v308)) > ((l.v601.wrapping_add(0_i64)).wrapping_sub((l.v307 as i64)))) { 183 } else { 185 });
        }
        183 => {
            return Some(195);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != l.v308) { 186 } else { 188 });
        }
        186 => {
            return Some(196);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v312 = (((l.v310 as i64).wrapping_add((l.v307 as i64))) as u64);
            let _ = ((l.v601.wrapping_add(2_i64)), (l.v312 as i64));
            return Some(if (l.v311 == (l.v312 as i64)) { 190 } else { 191 });
        }
        190 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v306 = (l.v601.wrapping_add(1_i64));
            l.v312 = ((l.v601.wrapping_add(2_i64)) as u64);
            return Some(191);
        }
        191 => {
            let _ = ((l.v306.wrapping_add((l.v312 as i64))), 32_i64);
            l.v307 = (((l.v312 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v601.wrapping_add(2_i64)), (l.v307 as i64));
            l.v308 = l.v309;
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 1_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(199);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(181);
        }
        195 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_sub(l.v308)), 0_i64, 0_i64]);
            l.v307 = ((l.v601.wrapping_add(2_i64)) as u64);
            l.v306 = (l.v601.wrapping_add(1_i64));
            l.v311 = (l.v601.wrapping_add(0_i64));
            return Some(196);
        }
        196 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v307 as i64).wrapping_add(l.v306))]); 0_i64 }), (0_i64.wrapping_add(((l.v304 as i64).wrapping_add(1_i64)))), 0_i64]);
            return Some(189);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v313 = ((l.v573.wrapping_sub(l.v308)) as u64);
            return Some(if ((l.v573.wrapping_sub(l.v308)) > ((l.v601.wrapping_add(0_i64)).wrapping_sub((l.v307 as i64)))) { 200 } else { 203 });
        }
        _ => None,
    }
}

// split-helper 6/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part5(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, (0_i64.wrapping_sub(l.v308)), 0_i64, 0_i64]);
            l.v306 = (l.v601.wrapping_add(1_i64));
            l.v307 = ((l.v601.wrapping_add(2_i64)) as u64);
            return Some(201);
        }
        201 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v307 as i64).wrapping_add(l.v306))]); 0_i64 }), (0_i64.wrapping_add(((l.v304 as i64).wrapping_add(1_i64)))), 0_i64]);
            return Some(207);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(if (l.v573 != l.v308) { 204 } else { 206 });
        }
        204 => {
            return Some(201);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = (0_i64, l.v601);
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v313 as i64).wrapping_add((l.v307 as i64))));
            return Some(if ((l.v599.wrapping_add(0_i64)) != 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(209);
        }
        209 => {
            l.v268 = l.v589;
            l.v267 = (l.v595 as i64);
            l.v271 = l.v594;
            return Some(if ((l.v587.wrapping_add(0_i64)) != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(211);
        }
        211 => {
            return Some(if ((l.v604.wrapping_add(0_i64)) != 0_i64) { 212 } else { 213 });
        }
        212 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(213);
        }
        213 => {
            l.v314 = ((l.v608 as i64).wrapping_add(1_i64));
            l.v315 = ((l.v609 as i64) as u64);
            return Some(if ((l.v609 as i64) != 0_i64) { 214 } else { 219 });
        }
        214 => {
            l.v316 = (((l.v608 as i64).wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(215);
        }
        215 => {
            return Some(if ((l.v316.wrapping_sub(1_i64)) != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[0_i64]);
            return Some(217);
        }
        217 => {
            l.v316 = (l.v316 as i64).wrapping_add(3_i64);
            l.v315 = (l.v315 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v315 as i64) != 0_i64) { 215 } else { 218 });
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if ((l.v608 as i64) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = free(&[0_i64]);
            return Some(221);
        }
        221 => {
            l.v8 = 0_i64;
            return Some(if (l.v503 != 0_i64) { 222 } else { 227 });
        }
        222 => {
            l.v317 = (l.v523.wrapping_add(1_i64));
            return Some(223);
        }
        223 => {
            return Some(if ((l.v317.wrapping_sub(1_i64)) != 0_i64) { 224 } else { 225 });
        }
        224 => {
            let _ = free(&[0_i64]);
            return Some(225);
        }
        225 => {
            l.v317 = (l.v317 as i64).wrapping_add(3_i64);
            l.v503 = (l.v503.wrapping_sub(1_i64));
            return Some(if (l.v503 != 0_i64) { 223 } else { 226 });
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if (l.v600 != 0_i64) { 228 } else { 229 });
        }
        228 => {
            let _ = free(&[0_i64]);
            return Some(229);
        }
        229 => {
            return Some(if ((l.v304 as i64) != 0_i64) { 230 } else { 231 });
        }
        230 => {
            let _ = free(&[({ let _ = (0_i64, [((l.v304 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(231);
        }
        231 => {
            l.v318 = l.v624;
            return Some(if (l.v624 == (l.v623 as i64)) { 232 } else { 233 });
        }
        232 => {
            let _ = sub_224400(&[0_i64]);
            return Some(233);
        }
        233 => {
            l.v319 = ((l.v623 as i64).wrapping_add(1_i64));
            l.v320 = (3_i64.wrapping_mul(l.v318));
            let _ = ((((l.v623 as i64).wrapping_add(1_i64)).wrapping_add(((8_i64.wrapping_mul(l.v320)).wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v319.wrapping_add((8_i64.wrapping_mul(l.v320)))), 0_i64);
            l.v624 = (l.v318.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(235);
        }
        235 => {
            l.v273 = l.v543;
            l.m = (0_i64 as u64);
            return Some(if (l.v543 == l.v271) { 236 } else { 238 });
        }
        236 => {
            l.v332 = l.a2;
            return Some(247);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(38);
        }
        239 => {
            l.v269 = l.a2;
            l.v272 = (l.v273.wrapping_add(5_i64));
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part6(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e47750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v332 = l.v269;
            return Some(if (l.v271 != l.v272) { 241 } else { 246 });
        }
        241 => {
            l.v330 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v271.wrapping_sub(l.v272)).wrapping_div(_d) } }) as u64);
            l.v331 = (l.v272.wrapping_add(1_i64));
            return Some(242);
        }
        242 => {
            return Some(if ((l.v331.wrapping_sub(1_i64)) != 0_i64) { 243 } else { 244 });
        }
        243 => {
            let _ = free(&[0_i64]);
            l.v332 = l.a2;
            return Some(244);
        }
        244 => {
            l.v331 = (l.v331 as i64).wrapping_add(5_i64);
            l.v330 = (l.v330 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v330 as i64) != 0_i64) { 242 } else { 245 });
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(if (l.v267 != 0_i64) { 248 } else { 249 });
        }
        248 => {
            let _ = free(&[0_i64]);
            l.v332 = l.a2;
            return Some(249);
        }
        249 => {
            l.v18 = (l.v332.wrapping_add(346_i64));
            let _ = qmemcpy(&[l.v599, l.v332, 24_i64]);
            let _ = (l.v332, 0_i64);
            let _ = ((l.v332.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v332.wrapping_add(2_i64)), 0_i64);
            l.v506 = ((l.v332.wrapping_add(33_i64)) as u64);
            return Some(if ((l.v506 as i64) != 0_i64) { 250 } else { 307 });
        }
        250 => {
            l.v551 = (l.v18 as i8);
            l.v333 = (l.a2.wrapping_add(256_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v599.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v599.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), (l.v599.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(6_i64)), 42949672970_i64);
            let _ = ((0_i64.wrapping_add(56_i64)), 1_i64);
            l.v598 = (((((l.v598 as i64) >> 16) << 16) | ((1_i64 as u16) as i64)));
            let _ = sub_e47750(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 251 } else { 252 });
        }
        251 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v338 = (0_i64 as u64);
            return Some(265);
        }
        252 => {
            l.v334 = malloc(&[0_i64]);
            return Some(if (l.v334 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(717);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v335 = l.v334;
            let _ = ((l.v334.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v334, 0_i64);
            let _ = ((l.v601.wrapping_add(0_i64)), 4_i64);
            let _ = ((l.v601.wrapping_add(1_i64)), l.v334);
            let _ = ((l.v601.wrapping_add(2_i64)), 1_i64);
            l.v591 = l.v598;
            let _ = (0_i64, 0_i64);
            l.v336 = 1_i64;
            l.i = 0_i64;
            return Some(256);
        }
        256 => {
            return Some(if true { 257 } else { 264 });
        }
        257 => {
            let _ = sub_e47750(&[0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 259 } else { 261 });
        }
        258 => {
            l.i = (l.i as i64).wrapping_add(3_i64);
            return Some(256);
        }
        259 => {
            return Some(264);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(if (l.v336 == (l.v601.wrapping_add(0_i64))) { 262 } else { 263 });
        }
        262 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v335 = (l.v601.wrapping_add(1_i64));
            return Some(263);
        }
        263 => {
            let _ = ((l.v335.wrapping_add((l.i.wrapping_add(5_i64)))), (l.size.wrapping_add(0_i64)));
            let _ = ((l.v335.wrapping_add((l.i.wrapping_add(3_i64)))), l.src);
            let _ = ((l.v601.wrapping_add(2_i64)), 0_i64);
            return Some(256);
        }
        264 => {
            let _ = qmemcpy(&[0_i64, l.v601, 24_i64]);
            l.v338 = ((l.v601.wrapping_add(2_i64)) as u64);
            return Some(265);
        }
        265 => {
            l.v507 = ((l.v333.wrapping_add((32_i64.wrapping_mul((l.v506 as i64))))) as u64);
            return Some(266);
        }
        266 => {
            return Some(if (2_i64 != 0_i64) { 267 } else { 305 });
        }
        267 => {
            l.v341 = ((l.v333.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v338 as i64) <= ((l.v341 as i64).wrapping_sub(1_i64))) { 268 } else { 273 });
        }
        268 => {
            l.v343 = (0_i64.wrapping_add(0_i64));
            l.v344 = ((24_i64.wrapping_mul((l.v338 as i64))).wrapping_add(16_i64));
            return Some(269);
        }
        269 => {
            return Some(if ((l.v338 as i64) == l.v343) { 270 } else { 271 });
        }
        270 => {
            let _ = sub_224400(&[0_i64]);
            l.v343 = (0_i64.wrapping_add(0_i64));
            return Some(271);
        }
        271 => {
            l.v342 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v344.wrapping_sub(16_i64)))), 0_i64);
            let _ = ((l.v342.wrapping_add((l.v344.wrapping_sub(8_i64)))), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v342.wrapping_add(l.v344)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v344 = (l.v344 as i64).wrapping_add(24_i64);
            return Some(if ((l.v341 as i64) != (l.v338 as i64)) { 269 } else { 272 });
        }
        272 => {
            l.v338 = ((l.v341 as i64) as u64);
            return Some(274);
        }
        273 => {
            l.v342 = (0_i64.wrapping_add(1_i64));
            return Some(274);
        }
        274 => {
            l.v345 = (l.v342.wrapping_add(((3_i64.wrapping_mul((l.v341 as i64))).wrapping_sub(3_i64))));
            l.v346 = (l.v345.wrapping_add(2_i64));
            return Some(if (l.v346 != 0_i64) { 275 } else { 280 });
        }
        275 => {
            l.v347 = (l.v345.wrapping_add(1_i64));
            return Some(if ((l.v346.wrapping_add((l.v347.wrapping_sub(1_i64)))) != 32_i64) { 276 } else { 279 });
        }
        276 => {
            return Some(if (l.v345 == l.v346) { 277 } else { 278 });
        }
        277 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v347 = (l.v345.wrapping_add(1_i64));
            return Some(278);
        }
        278 => {
            let _ = ((0_i64.wrapping_add(l.v347)), 32_i64);
            let _ = ((l.v345.wrapping_add(2_i64)), l.v346);
            return Some(279);
        }
        279 => {
            return Some(281);
        }
        _ => None,
    }
}

// split-helper 8/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part7(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v346 = 0_i64;
            return Some(281);
        }
        281 => {
            return Some(if ((l.v345.wrapping_sub(l.v346)) <= 1_i64) { 282 } else { 283 });
        }
        282 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v346 = (l.v345.wrapping_add(2_i64));
            return Some(283);
        }
        283 => {
            let _ = ((l.v346.wrapping_add((l.v345.wrapping_add(1_i64)))), 11565_i64);
            l.v340 = (l.v346.wrapping_add(2_i64));
            let _ = ((l.v345.wrapping_add(2_i64)), l.v340);
            l.v339 = (l.v333.wrapping_add(8_i64));
            l.v348 = ((l.v333.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v348 as i64) > (l.v345.wrapping_sub(l.v340))) { 284 } else { 285 });
        }
        284 => {
            l.v524 = (l.v333.wrapping_add(8_i64));
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v339 = l.v524;
            l.v340 = (l.v345.wrapping_add(2_i64));
            return Some(303);
        }
        285 => {
            return Some(if ((l.v348 as i64) == 0_i64) { 286 } else { 302 });
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v333 = (l.v333 as i64).wrapping_add(32_i64);
            let _ = ((l.v345.wrapping_add(2_i64)), (l.v340.wrapping_add((l.v348 as i64))));
            return Some(if (l.v333 == (l.v507 as i64)) { 288 } else { 300 });
        }
        288 => {
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v338 as i64) != 0_i64) { 289 } else { 294 });
        }
        289 => {
            l.v349 = (l.v342.wrapping_add(1_i64));
            return Some(290);
        }
        290 => {
            return Some(if ((l.v349.wrapping_sub(1_i64)) != 0_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = free(&[0_i64]);
            return Some(292);
        }
        292 => {
            l.v349 = (l.v349 as i64).wrapping_add(3_i64);
            l.v338 = (l.v338 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v338 as i64) != 0_i64) { 290 } else { 293 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 295 } else { 296 });
        }
        295 => {
            let _ = free(&[0_i64]);
            return Some(296);
        }
        296 => {
            l.v18 = (((((l.v18 as i64) >> 8) << 8) | (((l.v551 as i64) as u8) as i64)));
            return Some(if ((l.v599.wrapping_add(0_i64)) != 0_i64) { 297 } else { 298 });
        }
        297 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(298);
        }
        298 => {
            let _ = qmemcpy(&[l.v599, 0_i64, 24_i64]);
            return Some(308);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(266);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(305);
        }
        304 => {
            return Some(266);
        }
        305 => {
            let _ = memcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add(l.v340)), 0_i64, 0_i64]);
            return Some(287);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(if (l.v18 != 0_i64) { 309 } else { 314 });
        }
        309 => {
            l.v350 = ((16_i64.wrapping_sub((l.a2.wrapping_add(352_i64)))) as u64);
            l.v351 = 0_i64;
            return Some(if ((l.a2.wrapping_add(352_i64)) != 0_i64) { 310 } else { 311 });
        }
        310 => {
            l.v351 = 0_i64;
            return Some(311);
        }
        311 => {
            l.v352 = (l.v599.wrapping_add(2_i64));
            return Some(if ((l.v350 as i64) > ((l.v599.wrapping_add(0_i64)).wrapping_sub((l.v599.wrapping_add(2_i64))))) { 312 } else { 313 });
        }
        312 => {
            l.v501 = l.v351;
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v351 = l.v501;
            l.v352 = (l.v599.wrapping_add(2_i64));
            return Some(313);
        }
        313 => {
            let _ = memcpy(&[(0_i64.wrapping_add((l.v599.wrapping_add(1_i64)))), 0_i64, 0_i64]);
            let _ = ((l.v599.wrapping_add(2_i64)), (l.v352.wrapping_add((l.v350 as i64))));
            return Some(314);
        }
        314 => {
            l.v353 = ((l.v623 as i64).wrapping_add(1_i64));
            l.v552 = (l.v623 as i64);
            l.v354 = (((l.v623 as i64).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(l.v624))));
            l.v508 = ((l.v623 as i64).wrapping_add(1_i64));
            return Some(if (l.v624 != 0_i64) { 315 } else { 338 });
        }
        315 => {
            l.v353 = (((l.v623 as i64).wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(316);
        }
        316 => {
            return Some(if true { 317 } else { 335 });
        }
        317 => {
            l.v356 = (l.v353.wrapping_sub(24_i64));
            return Some(if (l.v356 == -1_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(339);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part8(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e479f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v357 = (l.v353.wrapping_sub(16_i64));
            l.v358 = ((l.v353.wrapping_sub(8_i64)) as u64);
            l.v359 = (l.v599.wrapping_add(0_i64));
            l.v360 = (l.v599.wrapping_add(2_i64));
            return Some(if ((l.v599.wrapping_add(0_i64)) == (l.v599.wrapping_add(2_i64))) { 321 } else { 322 });
        }
        321 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v359 = (l.v599.wrapping_add(0_i64));
            return Some(322);
        }
        322 => {
            l.v361 = (l.v599.wrapping_add(1_i64));
            let _ = (((l.v599.wrapping_add(1_i64)).wrapping_add(l.v360)), 10_i64);
            l.v362 = (l.v360.wrapping_add(1_i64));
            let _ = ((l.v599.wrapping_add(2_i64)), l.v362);
            return Some(if ((l.v358 as i64) > (l.v359.wrapping_sub(l.v362))) { 323 } else { 325 });
        }
        323 => {
            return Some(335);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(if ((l.v358 as i64) != 0_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(336);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            let _ = ((l.v599.wrapping_add(2_i64)), (l.v362.wrapping_add((l.v358 as i64))));
            return Some(if (l.v356 != 0_i64) { 330 } else { 331 });
        }
        330 => {
            let _ = free(&[0_i64]);
            return Some(331);
        }
        331 => {
            l.v355 = (l.v353.wrapping_sub(24_i64));
            l.v353 = (l.v353 as i64).wrapping_add(24_i64);
            return Some(if ((l.v355.wrapping_add(24_i64)) == l.v354) { 332 } else { 334 });
        }
        332 => {
            return Some(346);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(316);
        }
        335 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v361 = (l.v599.wrapping_add(1_i64));
            l.v362 = (l.v599.wrapping_add(2_i64));
            return Some(336);
        }
        336 => {
            let _ = memcpy(&[(0_i64.wrapping_add(l.v362)), 0_i64, 0_i64]);
            return Some(329);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (l.v354 != l.v353) { 340 } else { 345 });
        }
        340 => {
            l.v363 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v354.wrapping_sub(l.v353)).wrapping_div(_d) } }) as u64);
            l.v364 = (l.v353.wrapping_add(8_i64));
            return Some(341);
        }
        341 => {
            return Some(if ((l.v364.wrapping_sub(1_i64)) != 0_i64) { 342 } else { 343 });
        }
        342 => {
            let _ = free(&[0_i64]);
            return Some(343);
        }
        343 => {
            l.v364 = (l.v364 as i64).wrapping_add(3_i64);
            l.v363 = (l.v363 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v363 as i64) != 0_i64) { 341 } else { 344 });
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if (l.v552 != 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = free(&[0_i64]);
            return Some(348);
        }
        348 => {
            l.v365 = (l.v599.wrapping_add(2_i64));
            return Some(if ((l.v599.wrapping_add(0_i64)) == (l.v599.wrapping_add(2_i64))) { 349 } else { 350 });
        }
        349 => {
            let _ = sub_1c1e70(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(350);
        }
        350 => {
            let _ = (((l.v599.wrapping_add(1_i64)).wrapping_add(l.v365)), 10_i64);
            l.v18 = (l.v365.wrapping_add(1_i64));
            let _ = ((l.v599.wrapping_add(2_i64)), l.v18);
            return Some(if ((l.a2.wrapping_add(336_i64)) != 0_i64) { 351 } else { 354 });
        }
        351 => {
            l.v366 = (l.a2.wrapping_add(320_i64));
            return Some(if (l.v366 == 0_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(353);
        }
        353 => {
            let _ = sub_e479f0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(328_i64))]); 0_i64 })]);
            return Some(355);
        }
        354 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(355);
        }
        355 => {
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.src, 0_i64);
            return Some(356);
        }
        356 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v574 = (l.src.wrapping_add(1_i64));
            l.v544 = (l.src.wrapping_add(0_i64));
            return Some(if (((l.src.wrapping_add(0_i64)) == 0_i64) || ({ let _ = ({ l.v367 = (l.size.wrapping_add(0_i64)); (l.v367 as i64) }); ((l.size.wrapping_add(0_i64)) == 0_i64) })) { 357 } else { 362 });
        }
        357 => {
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 358 } else { 360 });
        }
        358 => {
            l.v407 = 0_i64;
            l.v565 = 0_i64;
            l.v408 = (1_i64 != 0_i64);
            l.v409 = l.a2;
            return Some(518);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part9(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(455);
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v600 = 0_i64;
            l.v368 = 0_i64;
            l.v369 = ((l.src.wrapping_add(0_i64)) as u64);
            l.v370 = ((l.src.wrapping_add(1_i64)) as u64);
            l.v371 = 0_i64;
            return Some(363);
        }
        363 => {
            return Some(if true { 364 } else { 687 });
        }
        364 => {
            return Some(if (l.v371 != 0_i64) { 365 } else { 370 });
        }
        365 => {
            return Some(if ((l.v370 as i64) < ((l.v371.wrapping_add(2_i64)).wrapping_add(29_i64))) { 366 } else { 368 });
        }
        366 => {
            return Some(384);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(388);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(if ((l.v370 as i64) == 0_i64) { 371 } else { 373 });
        }
        371 => {
            l.v371 = (l.v369 as i64);
            return Some(382);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v371 = (l.v369 as i64);
            return Some(if (((l.v370 as i64) & 7_i64) == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(687);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v374 = 0_i64;
            return Some(377);
        }
        377 => {
            l.v371 = ((l.v371.wrapping_add(3_i64)).wrapping_add(0_i64));
            l.v374 = (l.v374 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v370 as i64) & 7_i64) != l.v374) { 377 } else { 378 });
        }
        378 => {
            l.v375 = (((l.v370 as i64).wrapping_sub(l.v374)) as u64);
            return Some(if ((l.v370 as i64) >= 8_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(692);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v370 = (0_i64 as u64);
            l.v369 = (0_i64 as u64);
            return Some(if (((l.v371.wrapping_add(2_i64)).wrapping_add(29_i64)) != 0_i64) { 383 } else { 386 });
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v372 = l.v371;
            l.v373 = ((l.v370 as i64) as u64);
            return Some(392);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v372 = ((l.v371.wrapping_add(2_i64)).wrapping_add(6_i64));
            return Some(if (l.v372 == 0_i64) { 389 } else { 390 });
        }
        389 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(390);
        }
        390 => {
            l.v369 = (l.v369 as i64).wrapping_add(1_i64) as u64;
            l.v373 = (((l.v371.wrapping_add(2_i64)).wrapping_add(28_i64)) as u64);
            l.v371 = ((l.v371.wrapping_add(2_i64)).wrapping_add(6_i64));
            return Some(if ((l.v373 as i64) >= ((l.v372.wrapping_add(2_i64)).wrapping_add(29_i64))) { 387 } else { 391 });
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v584 = l.v368;
            return Some(if ((l.v369 as i64) == 0_i64) { 393 } else { 395 });
        }
        393 => {
            l.v594 = ((l.v373 as i64).wrapping_add(1_i64));
            l.v595 = (l.v372 as u64);
            return Some(411);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.m512i_i64 = ((l.v372.wrapping_add(3_i64)).wrapping_add(((l.v373 as i64).wrapping_add(1_i64))));
            return Some(if (((l.v369 as i64) & 7_i64) != 0_i64) { 396 } else { 405 });
        }
        396 => {
            l.v377 = 0_i64;
            return Some(397);
        }
        397 => {
            l.v4 = l.m512i_i64;
            l.m512i_i64 = (l.m512i_i64.wrapping_add(192_i64));
            l.v377 = (l.v377 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v369 as i64) & 7_i64) != l.v377) { 397 } else { 398 });
        }
        398 => {
            l.v378 = (((l.v369 as i64).wrapping_sub(l.v377)) as u64);
            return Some(if ((l.v369 as i64) >= 8_i64) { 399 } else { 404 });
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part10(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v379 = (((((((l.m512i_i64.wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64));
            l.m512i_i64 = (l.v379.wrapping_add(3_i64));
            l.v378 = ((l.v378 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v378 as i64) != 0_i64) { 400 } else { 402 });
        }
        402 => {
            l.v595 = (l.v379 as u64);
            return Some(410);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(409);
        }
        405 => {
            l.v378 = ((l.v369 as i64) as u64);
            return Some(if ((l.v369 as i64) >= 8_i64) { 406 } else { 408 });
        }
        406 => {
            return Some(401);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v595 = (l.v4 as u64);
            return Some(410);
        }
        410 => {
            l.v594 = 0_i64;
            return Some(411);
        }
        411 => {
            l.v589 = (l.v367.wrapping_sub(1_i64));
            l.v380 = (2_i64.wrapping_mul((l.v373 as i64)));
            l.v381 = (l.v372.wrapping_add(l.v380));
            l.v382 = ((l.v372.wrapping_add((l.v380.wrapping_add(1_i64)))) as u64);
            l.v383 = 0_i64;
            return Some(412);
        }
        412 => {
            return Some(if (((0_i64.wrapping_add(l.v383)) != (l.v382 as i64)) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(0_i64.wrapping_add(l.v383))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)) { 413 } else { 417 });
        }
        413 => {
            l.v383 = (l.v383 as i64).wrapping_add(48_i64);
            return Some(if (l.v383 == 1968_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(444);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(412);
        }
        417 => {
            l.v386 = (0_i64.wrapping_add((l.v383.wrapping_add(24_i64))));
            return Some(if (l.v386 != 0_i64) { 418 } else { 443 });
        }
        418 => {
            l.v387 = (0_i64.wrapping_add((l.v383.wrapping_add(16_i64))));
            l.v564 = (l.v387.wrapping_add((2_i64.wrapping_mul(l.v386))));
            return Some(419);
        }
        419 => {
            l.v391 = l.v387;
            l.v392 = ((l.v387.wrapping_add(1_i64)) as u64);
            l.v532 = (l.v387.wrapping_add(2_i64));
            l.v509 = (l.v574 as u64);
            l.v393 = l.v544;
            return Some(420);
        }
        420 => {
            l.v525 = (l.v393.wrapping_add(93_i64));
            l.v394 = (16_i64.wrapping_mul(l.v525));
            l.v395 = -1_i64;
            l.v553 = l.v393;
            return Some(421);
        }
        421 => {
            return Some(if (l.v394 == 0_i64) { 422 } else { 428 });
        }
        422 => {
            l.v395 = l.v525;
            l.v401 = (((l.v509 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v509 as i64) == 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(438);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v509 = ((l.v401 as i64) as u64);
            l.v393 = (l.v553.wrapping_add((l.v395.wrapping_add(24_i64))));
            return Some(420);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v396 = (l.v393.wrapping_add(2_i64));
            l.v397 = ((l.v393.wrapping_add(1_i64)) as u64);
            l.v398 = ((l.v392 as i64).wrapping_sub((l.v397 as i64)));
            return Some(if ((l.v392 as i64) < (l.v397 as i64)) { 429 } else { 430 });
        }
        429 => {
            l.v397 = ((l.v392 as i64) as u64);
            return Some(430);
        }
        430 => {
            l.v399 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v399 as i64) != 0_i64) { 431 } else { 432 });
        }
        431 => {
            l.v398 = (l.v399 as i64);
            return Some(432);
        }
        432 => {
            l.v400 = (((if (l.v398 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v398 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v395 = (l.v395 as i64).wrapping_add(1_i64) as i64;
            l.v394 = (l.v394 as i64).wrapping_sub(16_i64);
            l.v393 = l.v396;
            return Some(if ((l.v400 as i64) == 1_i64) { 421 } else { 433 });
        }
        433 => {
            return Some(if ((l.v400 as i64) != 0_i64) { 434 } else { 441 });
        }
        434 => {
            l.v401 = (((l.v509 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v509 as i64) != 0_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(426);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v388 = l.v584;
            return Some(if (l.v584 == (0_i64.wrapping_add(0_i64))) { 439 } else { 440 });
        }
        439 => {
            let _ = sub_1c2930(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v600 = (0_i64.wrapping_add(1_i64));
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part11(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v389 = (16_i64.wrapping_mul(l.v584));
            l.v390 = l.v600;
            let _ = ((l.v600.wrapping_add(l.v389)), l.v391);
            let _ = ((l.v390.wrapping_add((l.v389.wrapping_add(8_i64)))), (l.v392 as i64));
            l.v584 = (l.v584 as i64).wrapping_add(1_i64) as i64;
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v388.wrapping_add(1_i64)));
            return Some(441);
        }
        441 => {
            l.v387 = l.v532;
            return Some(if (l.v532 != l.v564) { 419 } else { 442 });
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v369 = (0_i64 as u64);
            l.v367 = l.v589;
            l.v368 = l.v584;
            l.v371 = (l.v595 as i64);
            l.v370 = (l.v594 as u64);
            return Some(if (l.v589 == 0_i64) { 445 } else { 686 });
        }
        445 => {
            l.v18 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v584 != 0_i64) { 446 } else { 452 });
        }
        446 => {
            l.v402 = (0_i64.wrapping_add(1_i64));
            l.v403 = ((0_i64.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul(l.v584))));
            l.v404 = (0_i64.wrapping_add(1_i64));
            return Some(447);
        }
        447 => {
            l.v405 = l.v404;
            l.v406 = (l.v404.wrapping_add(1_i64));
            l.v404 = (l.v404 as i64).wrapping_add(2_i64);
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v404 != l.v403) { 447 } else { 448 });
        }
        448 => {
            return Some(if (l.v18 != 0_i64) { 449 } else { 450 });
        }
        449 => {
            let _ = free(&[0_i64]);
            return Some(450);
        }
        450 => {
            return Some(356);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v410 = 0_i64;
            return Some(456);
        }
        456 => {
            l.v533 = (l.v410.wrapping_add(48_i64));
            l.v411 = (0_i64.wrapping_add(l.v410));
            l.v566 = l.v410;
            l.v412 = ((0_i64.wrapping_add(l.v410)) as u64);
            l.v510 = (l.v574 as u64);
            l.v413 = l.v544;
            return Some(457);
        }
        457 => {
            l.v526 = (l.v413.wrapping_add(93_i64));
            l.v414 = (16_i64.wrapping_mul(l.v526));
            l.v415 = -1_i64;
            l.v554 = l.v413;
            return Some(458);
        }
        458 => {
            return Some(if (l.v414 == 0_i64) { 459 } else { 468 });
        }
        459 => {
            l.v415 = l.v526;
            return Some(460);
        }
        460 => {
            l.v409 = l.a2;
            return Some(if ((l.v510 as i64) != 0_i64) { 461 } else { 463 });
        }
        461 => {
            l.v510 = (l.v510 as i64).wrapping_sub(1_i64) as u64;
            l.v413 = (l.v554.wrapping_add((l.v415.wrapping_add(24_i64))));
            return Some(457);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v408 = (1_i64 != 0_i64);
            l.v565 = 0_i64;
            l.v410 = l.v533;
            l.v407 = 0_i64;
            return Some(if (l.v533 == 0_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(518);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(456);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v18 = (l.v413.wrapping_add(2_i64));
            l.v416 = ((l.v413.wrapping_add(1_i64)) as u64);
            l.v417 = ((l.v412 as i64).wrapping_sub((l.v416 as i64)));
            return Some(if ((l.v412 as i64) < (l.v416 as i64)) { 469 } else { 470 });
        }
        469 => {
            l.v416 = ((l.v412 as i64) as u64);
            return Some(470);
        }
        470 => {
            l.v418 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v418 as i64) != 0_i64) { 471 } else { 472 });
        }
        471 => {
            l.v417 = (l.v418 as i64);
            return Some(472);
        }
        472 => {
            l.v419 = (((if (l.v417 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v417 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v415 = (l.v415 as i64).wrapping_add(1_i64) as i64;
            l.v414 = (l.v414 as i64).wrapping_sub(16_i64);
            l.v413 = l.v18;
            return Some(if ((l.v419 as i64) == 1_i64) { 458 } else { 473 });
        }
        473 => {
            return Some(if ((l.v419 as i64) != 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(460);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v18 = (0_i64.wrapping_add((l.v566.wrapping_add(32_i64))));
            l.v420 = (0_i64.wrapping_add((l.v566.wrapping_add(40_i64))));
            l.v421 = malloc(&[0_i64]);
            return Some(if (l.v421 == 0_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(716);
        }
        478 => {
            return Some(479);
        }
        479 => {
            let _ = (l.v421, l.v18);
            let _ = ((l.v421.wrapping_add(1_i64)), l.v420);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v421);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            l.v407 = 1_i64;
            l.v409 = l.a2;
            return Some(if (l.v533 == 0_i64) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part12(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(517);
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v560 = (0_i64.wrapping_add(l.v533));
            return Some(483);
        }
        483 => {
            l.v440 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 484 } else { 486 });
        }
        484 => {
            return Some(516);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v546 = l.v421;
            l.v536 = l.v407;
            l.v441 = (l.src.wrapping_add(1_i64));
            l.v442 = l.v560;
            l.v576 = (l.src.wrapping_add(0_i64));
            l.v586 = (l.src.wrapping_add(1_i64));
            return Some(487);
        }
        487 => {
            return Some(if true { 488 } else { 513 });
        }
        488 => {
            l.v560 = (l.v442.wrapping_add(3_i64));
            l.data_ptr = l.v442;
            l.v567 = l.v442;
            l.length = (l.v442 as u64);
            l.v512 = (l.v441 as u64);
            return Some(489);
        }
        489 => {
            l.v528 = (l.v440.wrapping_add(93_i64));
            l.v18 = (16_i64.wrapping_mul(l.v528));
            l.v445 = -1_i64;
            l.v556 = l.v440;
            return Some(490);
        }
        490 => {
            return Some(if (l.v18 == 0_i64) { 491 } else { 497 });
        }
        491 => {
            l.v445 = l.v528;
            l.v409 = l.a2;
            l.v451 = (((l.v512 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v512 as i64) == 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(509);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v512 = ((l.v451 as i64) as u64);
            l.v440 = (l.v556.wrapping_add((l.v445.wrapping_add(24_i64))));
            return Some(489);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v446 = (l.v440.wrapping_add(2_i64));
            l.v447 = ((l.v440.wrapping_add(1_i64)) as u64);
            l.v448 = ((l.length as i64).wrapping_sub((l.v447 as i64)));
            return Some(if ((l.length as i64) < (l.v447 as i64)) { 498 } else { 499 });
        }
        498 => {
            l.v447 = ((l.length as i64) as u64);
            return Some(499);
        }
        499 => {
            l.v449 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v449 as i64) != 0_i64) { 500 } else { 501 });
        }
        500 => {
            l.v448 = (l.v449 as i64);
            return Some(501);
        }
        501 => {
            l.v450 = (((if (l.v448 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v448 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v445 = (l.v445 as i64).wrapping_add(1_i64) as i64;
            l.v18 = (l.v18 as i64).wrapping_sub(16_i64);
            l.v440 = l.v446;
            return Some(if ((l.v450 as i64) == 1_i64) { 490 } else { 502 });
        }
        502 => {
            return Some(if ((l.v450 as i64) == 0_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(513);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v409 = l.a2;
            l.v451 = (((l.v512 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v512 as i64) != 0_i64) { 506 } else { 508 });
        }
        506 => {
            return Some(495);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v442 = l.v560;
            l.v440 = l.v576;
            l.v441 = l.v586;
            return Some(if (l.v560 == 0_i64) { 510 } else { 512 });
        }
        510 => {
            l.v407 = l.v536;
            return Some(517);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(487);
        }
        513 => {
            l.v18 = (l.v567.wrapping_add(2_i64));
            let _ = (0_i64, (l.v567.wrapping_add(2_i64)));
            l.v421 = l.v546;
            return Some(if (l.v536 == (0_i64.wrapping_add(0_i64))) { 514 } else { 515 });
        }
        514 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v421 = (0_i64.wrapping_add(1_i64));
            return Some(515);
        }
        515 => {
            l.v453 = (2_i64.wrapping_mul(l.v536));
            let _ = ((l.v421.wrapping_add(l.v453)), l.v18);
            let _ = ((l.v421.wrapping_add((l.v453.wrapping_add(1_i64)))), 0_i64);
            l.v407 = (l.v536.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v536.wrapping_add(1_i64)));
            l.v409 = l.a2;
            return Some(if (l.v560 != 0_i64) { 483 } else { 516 });
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v565 = (0_i64.wrapping_add(1_i64));
            l.v408 = ((if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(518);
        }
        518 => {
            l.v545 = ((l.v408 as i64) != 0_i64);
            l.v534 = l.v407;
            return Some(if ((l.v409.wrapping_add(352_i64)) != 0_i64) { 519 } else { 644 });
        }
        519 => {
            l.v422 = 25_i64;
            l.v423 = malloc(&[0_i64]);
            return Some(if (l.v423 == 0_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part13(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(715);
        }
        521 => {
            return Some(522);
        }
        522 => {
            let _ = qmemcpy(&[l.v423, ("local GAME = KrunkScript\n".as_ptr() as i64), 25_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 25_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v423);
            let _ = ((0_i64.wrapping_add(2_i64)), 25_i64);
            l.v424 = l.a2;
            l.v425 = (l.a2.wrapping_add(320_i64));
            return Some(if (l.v425 == 0_i64) { 523 } else { 525 });
        }
        523 => {
            return Some(564);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v589 = l.v423;
            l.v585 = ((l.a2.wrapping_add(328_i64)) as u64);
            l.v511 = ((l.v585 as i64) as u64);
            l.v575 = l.v425;
            l.v426 = l.v425;
            return Some(526);
        }
        526 => {
            return Some(if (2_i64 != 0_i64) { 527 } else { 622 });
        }
        527 => {
            l.v527 = (l.v426.wrapping_add(93_i64));
            l.v427 = (16_i64.wrapping_mul(l.v527));
            l.v428 = -1_i64;
            l.v555 = l.v426;
            return Some(528);
        }
        528 => {
            return Some(if (2_i64 != 0_i64) { 529 } else { 617 });
        }
        529 => {
            return Some(if (l.v427 != 0_i64) { 530 } else { 614 });
        }
        530 => {
            l.v429 = (l.v426.wrapping_add(2_i64));
            l.v430 = ((l.v426.wrapping_add(1_i64)) as u64);
            l.v431 = (((l.v430 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v430 as i64) >= 5_i64) { 531 } else { 532 });
        }
        531 => {
            l.v430 = (5_i64 as u64);
            return Some(532);
        }
        532 => {
            l.v432 = ((l.v431 as i64).wrapping_neg());
            l.v433 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v433 as i64) != 0_i64) { 533 } else { 534 });
        }
        533 => {
            l.v432 = (l.v433 as i64);
            return Some(534);
        }
        534 => {
            l.v434 = (((if (l.v432 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v432 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8);
            l.v428 = (l.v428 as i64).wrapping_add(1_i64) as i64;
            l.v427 = (l.v427 as i64).wrapping_sub(16_i64);
            l.v426 = l.v429;
            return Some(if ((l.v434 as i64) == 1_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(528);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if ((l.v434 as i64) != 255_i64) { 538 } else { 613 });
        }
        538 => {
            return Some(539);
        }
        539 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v464 = (0_i64.wrapping_add(2_i64));
            l.v463 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(((0_i64.wrapping_add(2_i64)).wrapping_add(9_i64)))), (0_i64.wrapping_add(9_i64)));
            let _ = ((l.v463.wrapping_add(l.v464)), 0_i64);
            l.v422 = (l.v464.wrapping_add(25_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v422);
            l.v424 = l.a2;
            l.v465 = (l.a2.wrapping_add(320_i64));
            l.v585 = ((l.a2.wrapping_add(328_i64)) as u64);
            l.v407 = l.v534;
            return Some(if (l.v465 == 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(564);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v589 = l.v463;
            return Some(544);
        }
        544 => {
            l.v466 = l.v465;
            l.v514 = ((l.v465.wrapping_add(93_i64)) as u64);
            l.v467 = (16_i64.wrapping_mul((l.v514 as i64)));
            l.v468 = -1_i64;
            l.v577 = l.v465;
            return Some(545);
        }
        545 => {
            return Some(if (l.v467 == 0_i64) { 546 } else { 552 });
        }
        546 => {
            l.v468 = (l.v514 as i64);
            return Some(547);
        }
        547 => {
            l.v407 = l.v534;
            l.v227 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v424 = l.a2;
            return Some(if ((l.v227 as i64) != 0_i64) { 548 } else { 550 });
        }
        548 => {
            return Some(564);
        }
        549 => {
            return Some(550);
        }
        550 => {
            l.v465 = (l.v577.wrapping_add(((4_i64.wrapping_mul(l.v468)).wrapping_add(96_i64))));
            return Some(544);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v469 = (l.v466.wrapping_add(8_i64));
            l.v470 = ((l.v466.wrapping_add(1_i64)) as u64);
            l.v471 = (((l.v470 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v470 as i64) >= 4_i64) { 553 } else { 554 });
        }
        553 => {
            l.v470 = (4_i64 as u64);
            return Some(554);
        }
        554 => {
            l.v472 = ((l.v471 as i64).wrapping_neg());
            l.v473 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v473 as i64) != 0_i64) { 555 } else { 556 });
        }
        555 => {
            l.v472 = (l.v473 as i64);
            return Some(556);
        }
        556 => {
            l.v474 = (((if (l.v472 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v472 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v468 = (l.v468 as i64).wrapping_add(1_i64) as i64;
            l.v467 = (l.v467 as i64).wrapping_sub(16_i64);
            l.v466 = l.v469;
            return Some(if ((l.v474 as i64) == 1_i64) { 545 } else { 557 });
        }
        557 => {
            return Some(if ((l.v474 as i64) != 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(547);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part14(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v407 = l.v534;
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v422)) <= 23_i64) { 561 } else { 562 });
        }
        561 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v422 = (0_i64.wrapping_add(2_i64));
            l.v475 = (0_i64.wrapping_add(1_i64));
            return Some(563);
        }
        562 => {
            l.v475 = l.v589;
            return Some(563);
        }
        563 => {
            let _ = qmemcpy(&[(l.v475.wrapping_add(l.v422)), ("local Math = UTILS.math\n".as_ptr() as i64), 24_i64]);
            l.v422 = (l.v422 as i64).wrapping_add(24_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v422);
            l.v424 = l.a2;
            return Some(564);
        }
        564 => {
            return Some(if ((l.v424.wrapping_add(353_i64)) != 0_i64) { 565 } else { 568 });
        }
        565 => {
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v422)) <= 14_i64) { 566 } else { 567 });
        }
        566 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v422 = (0_i64.wrapping_add(2_i64));
            return Some(567);
        }
        567 => {
            l.v476 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v422.wrapping_add(7_i64)))), 755895690862810207_i64);
            let _ = ((l.v476.wrapping_add(l.v422)), 6872247206253129580_i64);
            l.v422 = (l.v422 as i64).wrapping_add(15_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v422);
            return Some(568);
        }
        568 => {
            return Some(if (l.v407 == 0_i64) { 569 } else { 596 });
        }
        569 => {
            return Some(570);
        }
        570 => {
            return Some(if (!((l.v545 as i64) != 0_i64)) { 571 } else { 572 });
        }
        571 => {
            let _ = free(&[0_i64]);
            return Some(572);
        }
        572 => {
            l.v483 = (l.v599.wrapping_add(1_i64));
            l.v484 = 0_i64;
            return Some(573);
        }
        573 => {
            return Some(if (l.v484 != (l.v599.wrapping_add(2_i64))) { 574 } else { 587 });
        }
        574 => {
            l.v486 = l.v484;
            l.v487 = ((l.v599.wrapping_add(1_i64)).wrapping_add(l.v484));
            l.v488 = (l.v487 as i32);
            return Some(if (((l.v488 as i64) & 128_i64) == 0_i64) { 575 } else { 576 });
        }
        575 => {
            l.v485 = (l.v487.wrapping_add(1_i64));
            return Some(583);
        }
        576 => {
            l.v489 = (((l.v488 as i64) & 31_i64) as i32);
            l.v490 = (((l.v487.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v488 as i64) <= 223_i64) { 577 } else { 578 });
        }
        577 => {
            l.v485 = (l.v487.wrapping_add(2_i64));
            l.v488 = (((l.v490 as i64) | ((l.v489 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(582);
        }
        578 => {
            l.v491 = ((((l.v490 as i64).wrapping_shl((6_i64 as u32))) | ((l.v487.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v488 as i64) < 240_i64) { 579 } else { 580 });
        }
        579 => {
            l.v485 = (l.v487.wrapping_add(3_i64));
            l.v488 = ((((l.v489 as i64).wrapping_shl((12_i64 as u32))) | (l.v491 as i64)) as i32);
            return Some(581);
        }
        580 => {
            l.v492 = ((l.v487.wrapping_add(3_i64)) as i8);
            l.v485 = (l.v487.wrapping_add(4_i64));
            l.v488 = (((((l.v489 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v491 as i64).wrapping_shl((6_i64 as u32))) | ((l.v492 as i64) & 63_i64))) as i32);
            return Some(581);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(583);
        }
        583 => {
            l.v484 = (l.v485.wrapping_sub((l.v599.wrapping_add(1_i64))));
            return Some(if ((l.v488 as i64) != 10_i64) { 584 } else { 586 });
        }
        584 => {
            return Some(588);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(573);
        }
        587 => {
            l.v486 = (l.v599.wrapping_add(2_i64));
            return Some(588);
        }
        588 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v599.wrapping_add(1_i64)).wrapping_add(l.v486)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v599.wrapping_add(2_i64)).wrapping_sub(l.v486)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v493 = l.v610;
            let _ = sub_30d440(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = (l.v493, -1_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 589 } else { 590 });
        }
        589 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(590);
        }
        590 => {
            let _ = sub_e3f8f0(&[0_i64]);
            return Some(if ((l.v599.wrapping_add(0_i64)) == 0_i64) { 591 } else { 593 });
        }
        591 => {
            return None;
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v329 = l.v483;
            return Some(594);
        }
        594 => {
            let _ = free(&[0_i64]);
            return None;
        }
        595 => {
            return Some(596);
        }
        596 => {
            l.v477 = l.v565;
            l.v478 = (0_i64.wrapping_add(0_i64));
            return Some(597);
        }
        597 => {
            return Some(if (2_i64 != 0_i64) { 598 } else { 612 });
        }
        598 => {
            l.v479 = l.v477;
            l.v480 = ((l.v477.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v480 as i64) > (l.v478.wrapping_sub(l.v422))) { 599 } else { 601 });
        }
        599 => {
            l.v482 = l.v477;
            let _ = sub_1c1e70(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v477.wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v479 = l.v482;
            l.v478 = (0_i64.wrapping_add(0_i64));
            l.v422 = (0_i64.wrapping_add(2_i64));
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part15(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v422.wrapping_add((0_i64.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(605);
        }
        601 => {
            return Some(if ((l.v480 as i64) != 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(600);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v481 = ((l.v480 as i64).wrapping_add(l.v422));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v481);
            return Some(if (l.v478 == l.v481) { 606 } else { 607 });
        }
        606 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v478 = (0_i64.wrapping_add(0_i64));
            return Some(607);
        }
        607 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v481)), 10_i64);
            l.v422 = (l.v481.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v422);
            l.v477 = (l.v477 as i64).wrapping_add(16_i64);
            return Some(if (l.v477 == (l.v565.wrapping_add((16_i64.wrapping_mul(l.v534))))) { 608 } else { 610 });
        }
        608 => {
            return Some(570);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(597);
        }
        611 => {
            return Some(597);
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(615);
        }
        614 => {
            l.v428 = l.v527;
            return Some(615);
        }
        615 => {
            return Some(617);
        }
        616 => {
            return Some(528);
        }
        617 => {
            return Some(if ((l.v511 as i64) != 0_i64) { 618 } else { 620 });
        }
        618 => {
            l.v511 = (l.v511 as i64).wrapping_sub(1_i64) as u64;
            l.v426 = (l.v555.wrapping_add((l.v428.wrapping_add(24_i64))));
            return Some(526);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(622);
        }
        621 => {
            return Some(526);
        }
        622 => {
            l.v513 = ((l.v585 as i64) as u64);
            l.j = l.v575;
            return Some(623);
        }
        623 => {
            return Some(if true { 624 } else { 642 });
        }
        624 => {
            l.v529 = (l.j.wrapping_add(93_i64));
            l.v455 = (16_i64.wrapping_mul(l.v529));
            l.v456 = -1_i64;
            l.v557 = l.j;
            return Some(626);
        }
        625 => {
            l.j = (l.v557.wrapping_add((l.v456.wrapping_add(24_i64))));
            return Some(623);
        }
        626 => {
            return Some(if (l.v455 == 0_i64) { 627 } else { 629 });
        }
        627 => {
            l.v456 = l.v529;
            return Some(638);
        }
        628 => {
            return Some(629);
        }
        629 => {
            l.v457 = (l.j.wrapping_add(2_i64));
            l.v458 = ((l.j.wrapping_add(1_i64)) as u64);
            l.v459 = (((l.v458 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v458 as i64) >= 4_i64) { 630 } else { 631 });
        }
        630 => {
            l.v458 = (4_i64 as u64);
            return Some(631);
        }
        631 => {
            l.v460 = ((l.v459 as i64).wrapping_neg());
            l.v461 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v461 as i64) != 0_i64) { 632 } else { 633 });
        }
        632 => {
            l.v460 = (l.v461 as i64);
            return Some(633);
        }
        633 => {
            l.v462 = (((if (l.v460 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v460 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8);
            l.v456 = (l.v456 as i64).wrapping_add(1_i64) as i64;
            l.v455 = (l.v455 as i64).wrapping_sub(16_i64);
            l.j = l.v457;
            return Some(if ((l.v462 as i64) == 1_i64) { 626 } else { 634 });
        }
        634 => {
            return Some(if ((l.v462 as i64) != 255_i64) { 635 } else { 637 });
        }
        635 => {
            return Some(539);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(if ((l.v513 as i64) == 0_i64) { 639 } else { 641 });
        }
        639 => {
            return Some(642);
        }
        _ => None,
    }
}

// split-helper 17/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part16(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v513 = (l.v513 as i64).wrapping_sub(1_i64) as u64;
            return Some(623);
        }
        642 => {
            l.v422 = 25_i64;
            l.v463 = l.v589;
            l.v465 = l.v575;
            return Some(543);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v435 = 25_i64;
            l.v436 = malloc(&[0_i64]);
            return Some(if (l.v436 == 0_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(715);
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v437 = l.v436;
            let _ = qmemcpy(&[l.v436, ("local GAME = KrunkScript;".as_ptr() as i64), 25_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 25_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v436);
            let _ = ((0_i64.wrapping_add(2_i64)), 25_i64);
            return Some(if ((l.a2.wrapping_add(353_i64)) == 0_i64) { 648 } else { 664 });
        }
        648 => {
            return Some(if (l.v407 != 0_i64) { 649 } else { 651 });
        }
        649 => {
            return Some(668);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(if (!((l.v545 as i64) != 0_i64)) { 653 } else { 654 });
        }
        653 => {
            let _ = free(&[0_i64]);
            return Some(654);
        }
        654 => {
            return Some(if (((l.v599.wrapping_add(2_i64)) != 0_i64) && ((l.v599.wrapping_add(1_i64)) == 10_i64)) { 655 } else { 656 });
        }
        655 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v599);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v495 = l.v610;
            l.v496 = (l.v610.wrapping_add(8_i64));
            l.v497 = 0_i64;
            return Some(657);
        }
        656 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v599);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v495 = l.v610;
            l.v496 = (l.v610.wrapping_add(8_i64));
            l.v497 = 0_i64;
            return Some(657);
        }
        657 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v495, -1_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 658 } else { 659 });
        }
        658 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(659);
        }
        659 => {
            let _ = sub_e3f8f0(&[0_i64]);
            return Some(if ((l.v599.wrapping_add(0_i64)) == 0_i64) { 660 } else { 662 });
        }
        660 => {
            return None;
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v329 = (l.v599.wrapping_add(1_i64));
            return Some(594);
        }
        663 => {
            return Some(664);
        }
        664 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v494 = (0_i64.wrapping_add(2_i64));
            l.v437 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)))), 4286717798721279071_i64);
            let _ = ((l.v437.wrapping_add(l.v494)), 6872247206253129580_i64);
            l.v435 = (l.v494.wrapping_add(15_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v435);
            return Some(if (l.v407 == 0_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(652);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v438 = l.v565;
            l.v535 = (l.v565.wrapping_add((16_i64.wrapping_mul(l.v407))));
            l.v439 = (0_i64.wrapping_add(0_i64));
            return Some(669);
        }
        669 => {
            return Some(if (2_i64 != 0_i64) { 670 } else { 684 });
        }
        670 => {
            l.v499 = l.v438;
            l.v500 = ((l.v438.wrapping_add(1_i64)) as u64);
            return Some(if (l.v439 == l.v435) { 671 } else { 672 });
        }
        671 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v437 = (0_i64.wrapping_add(1_i64));
            return Some(672);
        }
        672 => {
            let _ = ((l.v437.wrapping_add(l.v435)), 32_i64);
            l.v498 = (l.v435.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v498);
            l.v439 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v500 as i64) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v498))) { 673 } else { 674 });
        }
        673 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v439 = (0_i64.wrapping_add(0_i64));
            l.v498 = (0_i64.wrapping_add(2_i64));
            return Some(682);
        }
        674 => {
            return Some(if ((l.v500 as i64) == 0_i64) { 675 } else { 681 });
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v435 = ((l.v500 as i64).wrapping_add(l.v498));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v435);
            l.v438 = (l.v438 as i64).wrapping_add(16_i64);
            return Some(if (l.v438 == l.v535) { 677 } else { 679 });
        }
        677 => {
            return Some(652);
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(669);
        }
        _ => None,
    }
}

// split-helper 18/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part17(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e40110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e47070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(684);
        }
        683 => {
            return Some(669);
        }
        684 => {
            l.v437 = (0_i64.wrapping_add(1_i64));
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(1_i64)).wrapping_add(l.v498))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(676);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(363);
        }
        687 => {
            l.v375 = ((l.v370 as i64) as u64);
            return Some(if ((l.v370 as i64) < 8_i64) { 688 } else { 690 });
        }
        688 => {
            return Some(382);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(692);
        }
        692 => {
            l.v371 = (((((((((l.v371.wrapping_add(3_i64)).wrapping_add(0_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64)).wrapping_add(192_i64));
            l.v375 = ((l.v375 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v375 as i64) != 0_i64) { 691 } else { 693 });
        }
        693 => {
            return Some(382);
        }
        694 => {
            return Some(695);
        }
        695 => {
            l.v634 = (l.a3.wrapping_add((104_i64.wrapping_mul(l.a4))));
            l.v631 = (l.a2.wrapping_add(320_i64));
            l.v629 = (l.a2.wrapping_add(272_i64));
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            l.v632 = (384307168202282325_i64 as u64);
            return Some(696);
        }
        696 => {
            return Some(if (l.v5 == -1_i64) { 697 } else { 768 });
        }
        697 => {
            l.v12 = ((l.v5.wrapping_add(22_i64)) as u32);
            l.v13 = l.v6;
            let _ = sub_e40110(&[0_i64, 0_i64]);
            let _ = sub_e47070(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = qmemcpy(&[0_i64, 0_i64, 32_i64]);
            return Some(if ((0_i64.wrapping_add(4_i64)) == -1_i64) { 698 } else { 700 });
        }
        698 => {
            l.v324 = (0_i64 as i128);
            l.v325 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(1494);
        }
        699 => {
            return Some(700);
        }
        700 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(4_i64)));
            l.v14 = (l.v5.wrapping_add(2_i64));
            l.v15 = (l.v5.wrapping_add(3_i64));
            l.v503 = l.v14;
            return Some(if ((l.v13.wrapping_add(353_i64)) != 0_i64) { 701 } else { 705 });
        }
        701 => {
            let _ = sub_e41230(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = ((l.v5.wrapping_add(23_i64)) as u32);
            l.v17 = (l.size.wrapping_add(0_i64));
            return Some(if ((l.size.wrapping_add(0_i64)) == 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(707);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(710);
        }
        705 => {
            let _ = sub_e41130(&[0_i64, 0_i64, 0_i64]);
            l.v16 = ((l.v5.wrapping_add(23_i64)) as u32);
            l.v17 = (l.size.wrapping_add(0_i64));
            return Some(if ((l.size.wrapping_add(0_i64)) == 0_i64) { 706 } else { 709 });
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v22 = 1_i64;
            return Some(720);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v547 = ((l.v12 as i64) as u32);
            l.v18 = l.v15;
            l.v19 = l.v5;
            l.v20 = (l.src.wrapping_add(1_i64));
            l.v21 = malloc(&[0_i64]);
            return Some(if (l.v21 == 0_i64) { 711 } else { 719 });
        }
        711 => {
            return Some(712);
        }
        712 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(713);
        }
        713 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(714);
        }
        714 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(715);
        }
        715 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(716);
        }
        716 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(717);
        }
        717 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1175);
        }
        718 => {
            return Some(719);
        }
        719 => {
            l.v22 = l.v21;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v5 = l.v19;
            l.v15 = l.v18;
            l.v12 = ((l.v547 as i64) as u32);
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part18(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v17);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v22);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v17);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(56_i64)), 2_i64);
            let _ = sub_e41310(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(112_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(120_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 721 } else { 728 });
        }
        721 => {
            l.v327 = (0_i64 as i128);
            l.v328 = l.v610;
            let _ = ((l.v610.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v328, (l.v327 as i64));
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 722 } else { 723 });
        }
        722 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(723);
        }
        723 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 724 } else { 726 });
        }
        724 => {
            return None;
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v329 = (0_i64.wrapping_add(1_i64));
            return Some(594);
        }
        727 => {
            return Some(728);
        }
        728 => {
            l.v52 = ((l.a2.wrapping_add(352_i64)) ^ 1_i64);
            l.v53 = 0_i64;
            return Some(if ((l.a2.wrapping_add(352_i64)) != 0_i64) { 729 } else { 730 });
        }
        729 => {
            l.v53 = (0_i64.wrapping_add(1_i64));
            return Some(730);
        }
        730 => {
            let _ = ((l.v601.wrapping_add(0_i64)), l.v53);
            let _ = ((l.v601.wrapping_add(1_i64)), l.v52);
            return Some(if ((l.a2.wrapping_add(353_i64)) != 0_i64) { 731 } else { 732 });
        }
        731 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.src);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), l.v601);
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            l.v54 = 0_i64;
            return Some(733);
        }
        732 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.src);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), l.v601);
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            l.v54 = 0_i64;
            return Some(733);
        }
        733 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v55 = (0_i64 as i128);
            l.v56 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v57 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v57 != 0_i64) { 734 } else { 748 });
        }
        734 => {
            l.v58 = (l.a2.wrapping_add(8_i64));
            l.v59 = ((l.v58.wrapping_add((l.v57.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v59 as i64) <= 32_i64) && ({ let _ = ({ l.v60 = 4294968832_i64; (l.v60 as i64) }); (_bittest64(&[l.v60, (l.v59 as i64)]) != 0_i64) })) { 735 } else { 739 });
        }
        735 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) > (l.a2.wrapping_sub(l.v57))) { 736 } else { 738 });
        }
        736 => {
            return Some(743);
        }
        737 => {
            return Some(738);
        }
        738 => {
            return Some(747);
        }
        739 => {
            return Some(if (l.a2 == l.v57) { 740 } else { 741 });
        }
        740 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v58 = (l.a2.wrapping_add(8_i64));
            return Some(741);
        }
        741 => {
            let _ = ((l.v58.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v57);
            return Some(if ((l.v56 as i64) > (l.a2.wrapping_sub(l.v57))) { 742 } else { 746 });
        }
        742 => {
            return Some(743);
        }
        743 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v6 = l.a2;
            l.v57 = (l.a2.wrapping_add(16_i64));
            return Some(744);
        }
        744 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v57.wrapping_add((l.v6.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (0_i64, [((l.v55 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            l.v6 = l.a2;
            return Some(756);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(752);
        }
        748 => {
            l.v57 = 0_i64;
            return Some(if ((0_i64.wrapping_add(2_i64)) > l.a2) { 749 } else { 751 });
        }
        749 => {
            return Some(743);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(752);
        }
        752 => {
            l.v6 = l.a2;
            return Some(if ((l.v56 as i64) != 0_i64) { 753 } else { 755 });
        }
        753 => {
            return Some(744);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(756);
        }
        756 => {
            let _ = ((l.v6.wrapping_add(16_i64)), ((l.v56 as i64).wrapping_add(l.v57)));
            l.v7 = 0_i64;
            return Some(if ((l.v55 as i64) != 0_i64) { 757 } else { 758 });
        }
        757 => {
            let _ = free(&[({ let _ = (0_i64, [((l.v55 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v6 = l.a2;
            return Some(758);
        }
        758 => {
            l.v8 = 0_i64;
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 759 } else { 760 });
        }
        759 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v6 = l.a2;
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part19(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e403f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e405c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e407c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 761 } else { 763 });
        }
        761 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1491);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(764);
        }
        764 => {
            l.v5 = (l.v5 as i64).wrapping_add(104_i64);
            return Some(if (l.v5 == l.v634) { 765 } else { 767 });
        }
        765 => {
            return Some(2);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(696);
        }
        768 => {
            l.v596 = ((l.v5.wrapping_add(20_i64)) as u32);
            let _ = sub_e40110(&[0_i64, 0_i64]);
            l.v9 = (l.v5.wrapping_add(76_i64));
            return Some(if (l.v9 == 255_i64) { 769 } else { 770 });
        }
        769 => {
            l.v10 = (-9223372036854775803_i64 as u64);
            l.v11 = (0_i64 as i32);
            return Some(771);
        }
        770 => {
            l.v10 = ((l.v9 | -9223372036854775808_i64) as u64);
            l.v11 = ((l.v5.wrapping_add(18_i64)) as i32);
            return Some(771);
        }
        771 => {
            let _ = ((l.v601.wrapping_add(0_i64)), (l.v10 as i64));
            l.v602 = ((l.v11 as i64) as i32);
            l.v568 = (l.v5.wrapping_add(4_i64));
            let _ = (0_i64, (l.v5.wrapping_add(5_i64)));
            l.v530 = (0_i64 as u64);
            l.v558 = l.v5;
            l.v617 = ((l.v11 as i64) as i32);
            return Some(if (0_i64 != 0_i64) { 772 } else { 781 });
        }
        772 => {
            l.v24 = (32_i64.wrapping_mul(0_i64));
            l.v25 = malloc(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 773 } else { 775 });
        }
        773 => {
            return Some(940);
        }
        774 => {
            return Some(775);
        }
        775 => {
            l.v26 = (l.v568.wrapping_add(24_i64));
            l.v561 = l.v25;
            l.v27 = l.v25;
            let _ = (0_i64, 0_i64);
            return Some(776);
        }
        776 => {
            let _ = sub_e403f0(&[0_i64, 0_i64]);
            l.v29 = (0_i64 as i128);
            let _ = ((l.v27.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v27, (l.v29 as i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v27 = (l.v27 as i64).wrapping_add(32_i64);
            l.v26 = (l.v26 as i64).wrapping_add(64_i64);
            return Some(if ((l.v530 as i64) != 0_i64) { 776 } else { 777 });
        }
        777 => {
            let _ = sub_e405c0(&[0_i64, 0_i64, 0_i64]);
            l.v8 = 0_i64;
            l.v11 = ((l.v617 as i64) as i32);
            l.v30 = malloc(&[0_i64]);
            return Some(if (l.v30 == 0_i64) { 778 } else { 780 });
        }
        778 => {
            return Some(779);
        }
        779 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(780);
        }
        780 => {
            return Some(785);
        }
        781 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v561 = 0_i64;
            l.v30 = malloc(&[0_i64]);
            return Some(if (l.v30 == 0_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(779);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v633 = (l.v5.wrapping_add(80_i64));
            l.v626 = (((l.v10 as i64) & 127_i64) as u64);
            let _ = ((l.v30.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v30, 0_i64);
            let _ = ((l.v30.wrapping_add(3_i64)), (l.v10 as i64));
            let _ = ((l.v30.wrapping_add(12_i64)), (l.v11 as i64));
            let _ = ((l.v30.wrapping_add(28_i64)), 0_i64);
            l.v616 = -9223372036854775801_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775801_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v30);
            let _ = ((0_i64.wrapping_add(6_i64)), 0_i64);
            l.v31 = (l.a2.wrapping_add(355_i64));
            l.v32 = (0_i64.wrapping_add(l.v31));
            l.v33 = (0_i64.wrapping_add(l.v31));
            l.v34 = (l.v5.wrapping_add(1_i64));
            l.v35 = ((l.v5.wrapping_add(2_i64)) as u64);
            l.v503 = (l.v35 as i64);
            l.v548 = l.v34;
            return Some(786);
        }
        786 => {
            return Some(if (2_i64 != 0_i64) { 787 } else { 929 });
        }
        787 => {
            return Some(if ((l.v33.wrapping_add(8_i64)) == (l.v35 as i64)) { 788 } else { 924 });
        }
        788 => {
            l.v36 = l.v33;
            l.v37 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v34 = l.v548;
            l.v35 = (l.v503 as u64);
            return Some(if ((l.v37 as i64) == 0_i64) { 789 } else { 923 });
        }
        789 => {
            return Some(if ((l.v5.wrapping_add(96_i64)) == 0_i64) { 790 } else { 797 });
        }
        790 => {
            l.v18 = (l.v5.wrapping_add(21_i64));
            l.v97 = malloc(&[0_i64]);
            return Some(if (l.v97 == 0_i64) { 791 } else { 793 });
        }
        791 => {
            return Some(714);
        }
        792 => {
            return Some(793);
        }
        793 => {
            let _ = qmemcpy(&[l.v97, ("Hook is not \"public action\".".as_ptr() as i64), 28_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 28_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v97);
            let _ = ((0_i64.wrapping_add(2_i64)), 28_i64);
            l.v7 = 0_i64;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 794 } else { 795 });
        }
        794 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(795);
        }
        795 => {
            let _ = qmemcpy(&[l.v599, 0_i64, 24_i64]);
            let _ = ((l.v599.wrapping_add(3_i64)), __PAIR64__(&[l.v18, (l.v596 as i64)]));
            return Some(888);
        }
        796 => {
            return Some(797);
        }
        797 => {
            let _ = sub_e407c0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v33.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v33.wrapping_add(40_i64))]); 0_i64 }), 0_i64]);
            l.v41 = ((l.v33.wrapping_add(56_i64)) as u64);
            l.v42 = l.v33;
            l.v24 = (32_i64.wrapping_mul((l.v41 as i64)));
            return Some(if ((32_i64.wrapping_mul((l.v41 as i64))) <= 9223372036854775800_i64) { 798 } else { 921 });
        }
        798 => {
            l.v615 = l.v42;
            l.v43 = (l.v42.wrapping_add(6_i64));
            return Some(if (l.v24 != 0_i64) { 799 } else { 911 });
        }
        799 => {
            l.v44 = malloc(&[0_i64]);
            l.v45 = ((l.v41 as i64) as u64);
            l.v515 = l.v44;
            return Some(if (l.v44 == 0_i64) { 800 } else { 802 });
        }
        _ => None,
    }
}

// split-helper 21/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part20(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(940);
        }
        801 => {
            return Some(802);
        }
        802 => {
            l.v537 = (l.v41 as i64);
            l.v8 = 0_i64;
            return Some(if ((l.v41 as i64) == 0_i64) { 803 } else { 910 });
        }
        803 => {
            return Some(804);
        }
        804 => {
            let _ = qmemcpy(&[0_i64, 0_i64, 32_i64]);
            l.v119 = malloc(&[0_i64]);
            return Some(if (l.v119 == 0_i64) { 805 } else { 807 });
        }
        805 => {
            return Some(779);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v120 = l.v119;
            let _ = (l.v119, l.v537);
            let _ = ((l.v119.wrapping_add(1_i64)), l.v515);
            let _ = ((l.v119.wrapping_add(2_i64)), (l.v41 as i64));
            l.v121 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v119.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v119.wrapping_add(40_i64)), (l.v121 as i64));
            let _ = ((l.v119.wrapping_add(28_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(0_i64)), -9223372036854775801_i64);
            let _ = ((l.src.wrapping_add(1_i64)), l.v119);
            let _ = ((((l.size.wrapping_add(1_i64)) as u32) as i64), 0_i64);
            l.v5 = l.v558;
            return Some(if ((((l.v530 as i64) == (l.v41 as i64)) || (((l.a2.wrapping_add(347_i64)) == 0_i64) && ((l.v530 as i64) < (l.v41 as i64)))) && (sub_e40910(&[(0_i64.wrapping_add(24_i64)), 0_i64]) != 0_i64)) { 808 } else { 882 });
        }
        808 => {
            l.v122 = ((l.v120.wrapping_add(2_i64)) as u64);
            l.v123 = ((l.v530 as i64) as u64);
            l.v124 = ((l.v530 as i64) as u64);
            return Some(if ((l.v122 as i64) < (l.v530 as i64)) { 809 } else { 810 });
        }
        809 => {
            l.v124 = ((l.v120.wrapping_add(2_i64)) as u64);
            return Some(810);
        }
        810 => {
            return Some(if ((l.v124 as i64) != 0_i64) { 811 } else { 826 });
        }
        811 => {
            l.v8 = (l.v120.wrapping_add(1_i64));
            l.v125 = l.v561;
            return Some(812);
        }
        812 => {
            return Some(if (sub_e40910(&[0_i64, 0_i64]) == 0_i64) { 813 } else { 824 });
        }
        813 => {
            l.v126 = ((l.v125 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v125 >= 0_i64) { 814 } else { 815 });
        }
        814 => {
            l.v126 = (6_i64 as u64);
            return Some(815);
        }
        815 => {
            return Some(if (((l.v126 as i64) != 6_i64) && ((l.v126 as i64) != 3_i64)) { 816 } else { 818 });
        }
        816 => {
            return Some(883);
        }
        817 => {
            return Some(818);
        }
        818 => {
            l.v127 = ((l.v8 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v8 >= 0_i64) { 819 } else { 820 });
        }
        819 => {
            l.v127 = (6_i64 as u64);
            return Some(820);
        }
        820 => {
            return Some(if ((((l.v127 as i64) != 6_i64) && ((l.v127 as i64) != 3_i64)) || ((l.v125.wrapping_add(6_i64)) != (l.v8.wrapping_add(24_i64)))) { 821 } else { 823 });
        }
        821 => {
            return Some(883);
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            l.v8 = (l.v8 as i64).wrapping_add(32_i64);
            l.v125 = (l.v125 as i64).wrapping_add(32_i64);
            l.v124 = (l.v124 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v124 as i64) != 0_i64) { 812 } else { 825 });
        }
        825 => {
            l.v122 = ((l.v120.wrapping_add(2_i64)) as u64);
            l.v123 = ((l.v530 as i64) as u64);
            return Some(826);
        }
        826 => {
            return Some(if ((l.v123 as i64) < (l.v122 as i64)) { 827 } else { 828 });
        }
        827 => {
            let _ = sub_e37100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(828);
        }
        828 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if (((l.a2.wrapping_add(352_i64)) != 1_i64) || ((l.a2.wrapping_add(346_i64)) != 0_i64)) { 829 } else { 831 });
        }
        829 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(852);
        }
        830 => {
            return Some(831);
        }
        831 => {
            l.v165 = ((l.a2.wrapping_add(355_i64)) as i8);
            return Some(if (l.v503 == (0_i64.wrapping_add(4_i64))) { 832 } else { 845 });
        }
        832 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 833 } else { 838 });
        }
        833 => {
            return Some(if ((l.v165 as i64) == 2_i64) { 834 } else { 836 });
        }
        834 => {
            return Some(851);
        }
        835 => {
            return Some(836);
        }
        836 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 13_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), 1_i64);
            l.v177 = 0_i64;
            return Some(859);
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 839 } else { 844 });
        }
        839 => {
            return Some(if ((l.v165 as i64) == 2_i64) { 840 } else { 842 });
        }
        _ => None,
    }
}

// split-helper 22/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part21(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(851);
        }
        841 => {
            return Some(842);
        }
        842 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(7_i64)), 2_i64);
            return Some(852);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(862);
        }
        845 => {
            return Some(if (l.v503 == 0_i64) { 846 } else { 861 });
        }
        846 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 847 } else { 854 });
        }
        847 => {
            return Some(if (((l.v165 as i64) == 0_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64)) { 848 } else { 850 });
        }
        848 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 13_i64);
            return Some(858);
        }
        849 => {
            return Some(850);
        }
        850 => {
            return Some(851);
        }
        851 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(852);
        }
        852 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v615);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            l.v7 = 0_i64;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v618, 0_i64);
            l.n = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v46 = (((((l.v46 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(933);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(if ((l.v165 as i64) == 2_i64) { 855 } else { 857 });
        }
        855 => {
            return Some(851);
        }
        856 => {
            return Some(857);
        }
        857 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 9_i64);
            return Some(858);
        }
        858 => {
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), 1_i64);
            l.v177 = 0_i64;
            return Some(859);
        }
        859 => {
            let _ = ((0_i64.wrapping_add(6_i64)), l.v177);
            let _ = ((0_i64.wrapping_add(7_i64)), 1_i64);
            return Some(852);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(if ((l.v165 as i64) != 1_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(851);
        }
        864 => {
            return Some(865);
        }
        865 => {
            return Some(if (l.v503 == 0_i64) { 866 } else { 870 });
        }
        866 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 867 } else { 869 });
        }
        867 => {
            return Some(851);
        }
        868 => {
            return Some(869);
        }
        869 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 5_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 5_i64);
            return Some(880);
        }
        870 => {
            return Some(if (l.v503 != (0_i64.wrapping_add(5_i64))) { 871 } else { 873 });
        }
        871 => {
            return Some(851);
        }
        872 => {
            return Some(873);
        }
        873 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 874 } else { 876 });
        }
        874 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 13_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(7_i64)), 3_i64);
            return Some(852);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 877 } else { 879 });
        }
        877 => {
            return Some(851);
        }
        878 => {
            return Some(879);
        }
        879 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 5_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 7_i64);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part22(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e407c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            let _ = ((0_i64.wrapping_add(4_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), 8_i64);
            return Some(852);
        }
        881 => {
            return Some(882);
        }
        882 => {
            return Some(883);
        }
        883 => {
            l.v128 = ((l.v558.wrapping_add(21_i64)) as i32);
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            l.v7 = 0_i64;
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 884 } else { 885 });
        }
        884 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(885);
        }
        885 => {
            l.v8 = 0_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 886 } else { 887 });
        }
        886 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(887);
        }
        887 => {
            let _ = sub_e37020(&[0_i64]);
            l.v5 = l.v558;
            return Some(888);
        }
        888 => {
            let _ = sub_e37020(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(if ((l.v530 as i64) == 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(1489);
        }
        890 => {
            return Some(891);
        }
        891 => {
            return Some(892);
        }
        892 => {
            l.v129 = (l.v561.wrapping_add(8_i64));
            l.v130 = l.v5;
            return Some(893);
        }
        893 => {
            return Some(if (2_i64 != 0_i64) { 894 } else { 909 });
        }
        894 => {
            l.v132 = (l.v129.wrapping_sub(1_i64));
            l.v133 = ((l.v132 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v132 >= 0_i64) { 895 } else { 896 });
        }
        895 => {
            l.v133 = (6_i64 as u64);
            return Some(896);
        }
        896 => {
            return Some(if ((l.v133 as i64) >= 6_i64) { 897 } else { 904 });
        }
        897 => {
            return Some(if ((l.v133 as i64) != 6_i64) { 898 } else { 900 });
        }
        898 => {
            l.v131 = ((l.v65 as i64) as u64);
            let _ = sub_e46fc0(&[0_i64]);
            return Some(902);
        }
        899 => {
            return Some(900);
        }
        900 => {
            return Some(if (l.v132 != 0_i64) { 901 } else { 903 });
        }
        901 => {
            l.v131 = ((l.v65 as i64) as u64);
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            return Some(902);
        }
        902 => {
            l.v65 = ((l.v131 as i64) as u64);
            l.v5 = l.v130;
            return Some(903);
        }
        903 => {
            return Some(904);
        }
        904 => {
            l.v129 = (l.v129 as i64).wrapping_add(4_i64);
            return Some(if ((((l.v65 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 905 } else { 907 });
        }
        905 => {
            return Some(1435);
        }
        906 => {
            return Some(907);
        }
        907 => {
            return Some(893);
        }
        908 => {
            return Some(893);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(915);
        }
        911 => {
            l.v515 = 0_i64;
            l.v45 = (0_i64 as u64);
            l.v537 = 0_i64;
            l.v8 = 0_i64;
            return Some(if ((l.v41 as i64) == 0_i64) { 912 } else { 914 });
        }
        912 => {
            return Some(804);
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(915);
        }
        915 => {
            l.v115 = (l.v43.wrapping_add(8_i64));
            l.v116 = l.v515;
            l.k = ((l.v41 as i64) as u64);
            return Some(916);
        }
        916 => {
            return Some(if ((l.k as i64) != 0_i64) { 917 } else { 919 });
        }
        917 => {
            let _ = sub_e407c0(&[0_i64, ({ let _ = (0_i64, [(l.v115.wrapping_sub(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v118 = (0_i64 as i128);
            let _ = ((l.v116.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v116, (l.v118 as i64));
            l.v116 = (l.v116 as i64).wrapping_add(2_i64);
            l.v115 = (l.v115 as i64).wrapping_add(3_i64);
            return Some(916);
        }
        918 => {
            l.k = (l.k as i64).wrapping_sub(1_i64) as u64;
            return Some(916);
        }
        919 => {
            return Some(804);
        }
        _ => None,
    }
}

// split-helper 24/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part23(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            return Some(922);
        }
        922 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(923);
        }
        923 => {
            return Some(924);
        }
        924 => {
            l.v33 = (l.v33 as i64).wrapping_add(64_i64);
            l.v32 = (l.v32 as i64).wrapping_sub(64_i64);
            return Some(if (l.v32 != 0_i64) { 925 } else { 927 });
        }
        925 => {
            return Some(786);
        }
        926 => {
            return Some(927);
        }
        927 => {
            return Some(929);
        }
        928 => {
            return Some(786);
        }
        929 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(353_i64)) != 0_i64) { 930 } else { 931 });
        }
        930 => {
            let _ = sub_e41230(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(932);
        }
        931 => {
            let _ = sub_e41130(&[0_i64, 0_i64, 0_i64]);
            return Some(932);
        }
        932 => {
            l.v615 = 0_i64;
            l.v46 = 0_i64;
            l.v7 = 0_i64;
            return Some(933);
        }
        933 => {
            l.v47 = (l.v5.wrapping_add(21_i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v24 = (l.n as i64);
            l.v627 = l.v46;
            return Some(if ((l.n as i64) != 0_i64) { 934 } else { 942 });
        }
        934 => {
            l.v48 = (l.v47 as u32);
            l.v49 = (l.v618.wrapping_add(1_i64));
            l.v50 = malloc(&[0_i64]);
            return Some(if (l.v50 != 0_i64) { 935 } else { 937 });
        }
        935 => {
            l.v51 = l.v50;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v46 = (((((l.v46 as i64) >> 8) << 8) | ((l.v627 as u8) as i64)));
            l.v47 = (l.v48 as i64);
            l.v7 = 0_i64;
            l.v5 = l.v558;
            return Some(943);
        }
        936 => {
            return Some(937);
        }
        937 => {
            return Some(938);
        }
        938 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(939);
        }
        939 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(940);
        }
        940 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(941);
        }
        941 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(942);
        }
        942 => {
            l.v51 = 1_i64;
            return Some(943);
        }
        943 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v24);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v51);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v24);
            let _ = ((0_i64.wrapping_add(56_i64)), (l.v5.wrapping_add(96_i64)));
            let _ = ((0_i64.wrapping_add(57_i64)), l.v46);
            l.v61 = (l.v47 as u32);
            let _ = sub_e41310(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(112_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(120_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != -1_i64) { 944 } else { 946 });
        }
        944 => {
            let _ = ((l.v599.wrapping_add(2_i64)), l.size);
            let _ = (l.v599, l.src);
            return Some(1483);
        }
        945 => {
            return Some(946);
        }
        946 => {
            l.v605 = ((l.v61 as i64) as u32);
            l.m = ((l.v530 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 947 } else { 948 });
        }
        947 => {
            l.v66 = __readfsqword(&[4294967272_i64]);
            l.v67 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(949);
        }
        948 => {
            l.v66 = sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.m = ((l.v530 as i64) as u64);
            l.v67 = ((l.v38 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v38 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(949);
        }
        949 => {
            l.v68 = l.v66;
            let _ = __writefsqword(&[4294967272_i64, (l.v66.wrapping_add(1_i64))]);
            l.v69 = l.a2;
            l.v70 = (l.a2.wrapping_add(120_i64));
            return Some(if (l.v70 == (l.a2.wrapping_add(104_i64))) { 950 } else { 951 });
        }
        950 => {
            let _ = sub_1c2360(&[(0_i64.wrapping_add(104_i64)), 0_i64]);
            l.m = ((l.v530 as i64) as u64);
            return Some(951);
        }
        951 => {
            l.v71 = (48_i64.wrapping_mul(l.v70));
            l.v72 = (l.a2.wrapping_add(112_i64));
            let _ = ((l.v72.wrapping_add((l.v71.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v72.wrapping_add(l.v71)), 0_i64);
            let _ = ((l.v72.wrapping_add((l.v71.wrapping_add(32_i64)))), l.v68);
            let _ = ((l.v72.wrapping_add((l.v71.wrapping_add(40_i64)))), (l.v67 as i64));
            let _ = ((l.a2.wrapping_add(120_i64)), (l.v70.wrapping_add(1_i64)));
            l.v611 = 0_i64;
            l.v612 = 0_i64;
            l.v613 = 0_i64;
            return Some(if ((l.m as i64) != 0_i64) { 952 } else { 1003 });
        }
        952 => {
            l.v73 = l.v561;
            l.v614 = (l.v561.wrapping_add(8_i64));
            l.v607 = 0_i64;
            l.v74 = 0_i64;
            l.v24 = 0_i64;
            l.v18 = 0_i64;
            return Some(953);
        }
        953 => {
            return Some(if (2_i64 != 0_i64) { 954 } else { 1002 });
        }
        954 => {
            let _ = sub_e41130(&[0_i64, (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(8_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(16_i64))))]);
            l.v75 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(56_i64))));
            l.v76 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(60_i64))));
            l.v77 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(8_i64))));
            l.v78 = (((l.v73.wrapping_add(l.v24)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v73.wrapping_add(l.v24)) >= 0_i64) { 955 } else { 956 });
        }
        955 => {
            l.v78 = (6_i64 as u64);
            return Some(956);
        }
        956 => {
            l.v79 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(16_i64))));
            l.v7 = -9223372036854775808_i64;
            return Some(match (l.v78 as i64) {
                0_i64 => 958, /* unrecovered variant at 0xe373d0 */
                _ => 1000, /* unrecovered default arm at 0xe373d0 */
            });
        }
        957 => {
            return Some(958);
        }
        958 => {
            return Some(977);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part24(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e417f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v7 = -9223372036854775807_i64;
            return Some(977);
        }
        961 => {
            return Some(962);
        }
        962 => {
            l.v7 = -9223372036854775806_i64;
            return Some(977);
        }
        963 => {
            return Some(964);
        }
        964 => {
            l.v7 = -9223372036854775805_i64;
            return Some(977);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v7 = -9223372036854775804_i64;
            return Some(977);
        }
        967 => {
            return Some(968);
        }
        968 => {
            l.v7 = -9223372036854775803_i64;
            return Some(977);
        }
        969 => {
            return Some(970);
        }
        970 => {
            l.v7 = (l.v73.wrapping_add((l.v24.wrapping_add(16_i64))));
            return Some(if (l.v7 != 0_i64) { 971 } else { 975 });
        }
        971 => {
            l.v517 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(16_i64))));
            l.v589 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(8_i64))));
            l.v538 = (l.v76 as u32);
            l.v85 = (l.v75 as u32);
            l.v86 = (l.v73.wrapping_add((l.v24.wrapping_add(8_i64))));
            l.v87 = malloc(&[0_i64]);
            return Some(if (l.v87 == 0_i64) { 972 } else { 974 });
        }
        972 => {
            return Some(713);
        }
        973 => {
            return Some(974);
        }
        974 => {
            l.v594 = l.v87;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v73 = l.v561;
            l.v75 = (l.v85 as i64);
            l.v76 = (l.v538 as i64);
            l.v77 = l.v589;
            l.v79 = l.v517;
            return Some(976);
        }
        975 => {
            l.v594 = (0_i64.wrapping_add(1_i64));
            l.v7 = 0_i64;
            return Some(976);
        }
        976 => {
            return Some(977);
        }
        977 => {
            l.v88 = ((l.v73.wrapping_add((l.v24.wrapping_add(24_i64)))) as i32);
            l.v539 = (l.v587.wrapping_add(1_i64));
            l.v8 = (l.v588 as i64);
            return Some(if ((l.v588 as i64) != 0_i64) { 978 } else { 982 });
        }
        978 => {
            l.v600 = (((((l.v600 as i64) >> 32) << 32) | (((l.v88 as i64) as u32) as i64)));
            l.v595 = (l.v7 as u64);
            l.v518 = l.v79;
            l.v589 = l.v77;
            l.v579 = l.v18;
            l.v89 = l.v74;
            l.v90 = (l.v76 as u32);
            l.v91 = (l.v75 as u32);
            l.v92 = malloc(&[0_i64]);
            return Some(if (l.v92 == 0_i64) { 979 } else { 981 });
        }
        979 => {
            return Some(939);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v93 = l.v92;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v75 = (l.v91 as i64);
            l.v76 = (l.v90 as i64);
            l.v74 = l.v89;
            l.v18 = l.v579;
            l.v77 = l.v589;
            l.v79 = l.v518;
            l.v7 = (l.v595 as i64);
            l.v88 = (l.v600 as i32);
            return Some(983);
        }
        982 => {
            l.v93 = 1_i64;
            return Some(983);
        }
        983 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v8);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v93);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v8);
            l.v73 = l.v561;
            l.v94 = ((if ((l.v561.wrapping_add(l.v24)) != -9223372036854775801_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v7);
            let _ = ((0_i64.wrapping_add(4_i64)), l.v594);
            let _ = ((0_i64.wrapping_add(5_i64)), l.v7);
            let _ = ((0_i64.wrapping_add(12_i64)), (l.v88 as i64));
            let _ = ((0_i64.wrapping_add(28_i64)), (2_i64.wrapping_mul((l.v94 as i64))));
            l.v7 = 0_i64;
            let _ = sub_e41310(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(112_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(120_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != -1_i64) { 984 } else { 991 });
        }
        984 => {
            let _ = ((l.v599.wrapping_add(2_i64)), l.size);
            let _ = (l.v599, l.src);
            return Some(if ((l.v587.wrapping_add(0_i64)) != 0_i64) { 985 } else { 986 });
        }
        985 => {
            let _ = free(&[0_i64]);
            return Some(986);
        }
        986 => {
            l.v5 = l.v558;
            l.v98 = l.v612;
            l.v99 = l.v613;
            return Some(if (l.v613 != 0_i64) { 987 } else { 989 });
        }
        987 => {
            return Some(1474);
        }
        988 => {
            return Some(989);
        }
        989 => {
            return Some(1480);
        }
        990 => {
            return Some(991);
        }
        991 => {
            l.v95 = ((l.v530 as i64) as u64);
            return Some(if (l.v18 == l.v611) { 992 } else { 993 });
        }
        992 => {
            let _ = sub_224400(&[0_i64]);
            l.v95 = ((l.v530 as i64) as u64);
            l.v607 = l.v612;
            return Some(993);
        }
        993 => {
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as i64;
            l.v96 = (l.v587 as i128);
            l.v38 = (l.v607 as u64);
            let _ = ((l.v607.wrapping_add((l.v74.wrapping_add(16_i64)))), (l.v588 as i64));
            let _ = (((l.v38 as i64).wrapping_add(l.v74)), (l.v96 as i64));
            l.v613 = l.v18;
            l.v24 = (l.v24 as i64).wrapping_add(32_i64);
            l.v74 = (l.v74 as i64).wrapping_add(24_i64);
            return Some(if ((l.v95 as i64) != l.v18) { 994 } else { 996 });
        }
        994 => {
            return Some(953);
        }
        995 => {
            return Some(996);
        }
        996 => {
            l.v100 = ((l.v95 as i64) as u64);
            l.v69 = l.a2;
            l.v7 = 0_i64;
            return Some(1000);
        }
        997 => {
            return Some(998);
        }
        998 => {
            l.v516 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(16_i64))));
            l.v80 = ((l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(56_i64)))) as u32);
            l.v578 = l.v18;
            l.v81 = l.v74;
            l.v82 = ((l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(60_i64)))) as u32);
            l.v83 = (l.v568.wrapping_add(((2_i64.wrapping_mul(l.v24)).wrapping_add(8_i64))));
            l.v84 = sub_e417f0(&[(0_i64.wrapping_add(l.v24))]);
            l.v79 = l.v516;
            l.v77 = l.v83;
            l.v76 = (l.v82 as i64);
            l.v74 = l.v81;
            l.v18 = l.v578;
            l.v75 = (l.v80 as i64);
            l.v594 = l.v84;
            l.v7 = l.v616;
            return Some(977);
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part25(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1002);
        }
        1001 => {
            return Some(953);
        }
        1002 => {
            return Some(1004);
        }
        1003 => {
            l.v100 = (0_i64 as u64);
            return Some(1004);
        }
        1004 => {
            l.v620 = 0_i64;
            l.v621 = 8_i64;
            l.v622 = 0_i64;
            l.v18 = 0_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1005 } else { 1020 });
        }
        1005 => {
            return Some(if ((l.v627 != 0_i64) || ((l.v69.wrapping_add(353_i64)) == 0_i64)) { 1006 } else { 1010 });
        }
        1006 => {
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(48588876_i64)), 0_i64]);
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.src, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v618);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.src);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 1007 } else { 1009 });
        }
        1007 => {
            return Some(1012);
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            return Some(1018);
        }
        1010 => {
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(48588876_i64)), 0_i64]);
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.src, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v618);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.src);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 0_i64) { 1011 } else { 1017 });
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            l.v595 = ((l.v587.wrapping_add(0_i64)) as u64);
            l.v107 = (l.v587.wrapping_add(1_i64));
            l.v108 = ((l.v588 as i64) as u64);
            l.v519 = 0_i64;
            l.v109 = 0_i64;
            l.v110 = l.a2;
            l.v111 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v111 == 0_i64) { 1013 } else { 1015 });
        }
        1013 => {
            return Some(1192);
        }
        1014 => {
            return Some(1015);
        }
        1015 => {
            return Some(1195);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1012);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v101 = l.v612;
            l.v600 = (l.v100 as i64);
            return Some(if ((l.v100 as i64) == 0_i64) { 1021 } else { 1026 });
        }
        1021 => {
            let _ = ((l.v606.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v606.wrapping_add(2_i64)), 0_i64);
            l.v8 = (0_i64.wrapping_add(5_i64));
            return Some(if ((0_i64.wrapping_add(5_i64)) <= (l.v632 as i64)) { 1022 } else { 1024 });
        }
        1022 => {
            return Some(1046);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            return Some(922);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            l.v24 = (16_i64.wrapping_mul((l.v100 as i64)));
            l.v102 = malloc(&[(0_i64.wrapping_mul((l.v100 as i64)))]);
            return Some(if (l.v102 == 0_i64) { 1027 } else { 1029 });
        }
        1027 => {
            return Some(940);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(if ((l.v530 as i64) == 1_i64) { 1030 } else { 1032 });
        }
        1030 => {
            l.v103 = 0_i64;
            return Some(1036);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            l.v104 = (l.v101.wrapping_add(40_i64));
            l.v105 = (l.v102.wrapping_add(24_i64));
            l.v103 = 0_i64;
            return Some(1033);
        }
        1033 => {
            let _ = ((l.v105.wrapping_sub(24_i64)), (l.v104.wrapping_sub(2_i64)));
            let _ = ((l.v105.wrapping_sub(8_i64)), (l.v104.wrapping_sub(8_i64)));
            l.v103 = (l.v103 as i64).wrapping_add(2_i64);
            l.v104 = (l.v104 as i64).wrapping_add(48_i64);
            l.v105 = (l.v105 as i64).wrapping_add(32_i64);
            return Some(if (((l.v530 as i64) & -2_i64) != l.v103) { 1033 } else { 1034 });
        }
        1034 => {
            return Some(if (((l.v530 as i64) & 1_i64) != 0_i64) { 1035 } else { 1037 });
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            let _ = ((l.v102.wrapping_add(l.v103)), (l.v101.wrapping_add(((24_i64.wrapping_mul(l.v103)).wrapping_add(8_i64)))));
            return Some(1037);
        }
        1037 => {
            return Some(if ((l.v100 as i64) != 1_i64) { 1038 } else { 1042 });
        }
        1038 => {
            l.v18 = l.v102;
            return Some(if ((l.v100 as i64) >= 21_i64) { 1039 } else { 1040 });
        }
        1039 => {
            let _ = sub_e41920(&[0_i64, 0_i64]);
            return Some(1041);
        }
        _ => None,
    }
}

// split-helper 27/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part26(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41b10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = sub_e41a20(&[0_i64, 0_i64]);
            return Some(1041);
        }
        1041 => {
            l.v102 = l.v18;
            return Some(1042);
        }
        1042 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v102);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v100 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v102);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v102.wrapping_add(l.v24)));
            let _ = sub_e41b10(&[0_i64, 0_i64]);
            l.v8 = (0_i64.wrapping_add(5_i64));
            return Some(if ((0_i64.wrapping_add(5_i64)) > (l.v632 as i64)) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(922);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            l.v594 = (0_i64.wrapping_add(4_i64));
            l.v24 = (24_i64.wrapping_mul(l.v8));
            l.v614 = l.v101;
            return Some(if ((24_i64.wrapping_mul(l.v8)) == 0_i64) { 1047 } else { 1052 });
        }
        1047 => {
            l.v589 = 0_i64;
            l.v628 = 0_i64;
            l.v607 = l.v8;
            return Some(if (l.v8 == 0_i64) { 1048 } else { 1050 });
        }
        1048 => {
            return Some(1095);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            return Some(1057);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            l.v106 = malloc(&[(0_i64.wrapping_mul(l.v8))]);
            l.v628 = l.v8;
            l.v589 = l.v106;
            return Some(if (l.v106 == 0_i64) { 1053 } else { 1055 });
        }
        1053 => {
            return Some(940);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            l.v607 = l.v8;
            return Some(if (l.v8 != 0_i64) { 1056 } else { 1094 });
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            l.v580 = (l.v606.wrapping_add(0_i64));
            l.v616 = (l.v606.wrapping_add(1_i64));
            l.m = (0_i64 as u64);
            return Some(1058);
        }
        1058 => {
            return Some(if ((l.m as i64) != l.v8) { 1059 } else { 1093 });
        }
        1059 => {
            l.v595 = ((l.m as i64) as u64);
            l.v38 = (l.v594 as u64);
            let _ = ((l.v587.wrapping_add(0_i64)), (l.v594.wrapping_add((16_i64.wrapping_mul((l.m as i64))))));
            l.v134 = (l.v587.wrapping_add(0_i64));
            l.v17 = ((l.v587.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v580 != 0_i64) { 1061 } else { 1082 });
        }
        1060 => {
            l.m = ((l.v142.wrapping_add(1_i64)) as u64);
            return Some(1058);
        }
        1061 => {
            l.v520 = l.v616;
            l.ii = l.v580;
            return Some(1062);
        }
        1062 => {
            return Some(if true { 1063 } else { 1081 });
        }
        1063 => {
            l.v569 = ((l.ii.wrapping_add(2_i64)).wrapping_add(29_i64));
            l.v136 = (16_i64.wrapping_mul(l.v569));
            l.v18 = -1_i64;
            l.v540 = l.ii;
            return Some(1065);
        }
        1064 => {
            l.ii = (l.v540.wrapping_add((l.v18.wrapping_add(24_i64))));
            return Some(1062);
        }
        1065 => {
            return Some(if (l.v136 == 0_i64) { 1066 } else { 1068 });
        }
        1066 => {
            l.v18 = l.v569;
            return Some(1077);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            l.v7 = (l.ii.wrapping_add(2_i64));
            l.v137 = ((l.ii.wrapping_add(1_i64)) as u64);
            l.v138 = (l.v17.wrapping_sub((l.v137 as i64)));
            return Some(if (l.v17 < (l.v137 as i64)) { 1069 } else { 1070 });
        }
        1069 => {
            l.v137 = (l.v17 as u64);
            return Some(1070);
        }
        1070 => {
            l.v139 = (memcmp(&[0_i64, ({ let _ = (0_i64.wrapping_add(0_i64)); 0_i64 })]) as i32);
            return Some(if ((l.v139 as i64) != 0_i64) { 1071 } else { 1072 });
        }
        1071 => {
            l.v138 = (l.v139 as i64);
            return Some(1072);
        }
        1072 => {
            l.v140 = (((if (l.v138 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v138 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as i64;
            l.v136 = (l.v136 as i64).wrapping_sub(16_i64);
            l.ii = l.v7;
            return Some(if ((l.v140 as i64) == 1_i64) { 1065 } else { 1073 });
        }
        1073 => {
            return Some(if ((l.v140 as i64) == 0_i64) { 1074 } else { 1076 });
        }
        1074 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v587);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(1092);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            return Some(if (l.v520 == 0_i64) { 1078 } else { 1080 });
        }
        1078 => {
            return Some(1081);
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part27(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            l.v520 = (l.v520.wrapping_sub(1_i64));
            return Some(1062);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            return Some(if (l.v17 < 0_i64) { 1083 } else { 1085 });
        }
        1083 => {
            return Some(922);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            return Some(if (l.v17 != 0_i64) { 1086 } else { 1090 });
        }
        1086 => {
            l.v141 = malloc(&[0_i64]);
            return Some(if (l.v141 == 0_i64) { 1087 } else { 1089 });
        }
        1087 => {
            return Some(712);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            l.v18 = l.v141;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(1091);
        }
        1090 => {
            l.v18 = 1_i64;
            return Some(1091);
        }
        1091 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v17);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v18);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v17);
            return Some(1092);
        }
        1092 => {
            l.v8 = l.v607;
            l.v142 = (l.v595 as i64);
            l.v143 = (3_i64.wrapping_mul((l.v595 as i64)));
            l.v144 = l.v589;
            let _ = ((l.v589.wrapping_add((l.v143.wrapping_add(2_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v144.wrapping_add((8_i64.wrapping_mul(l.v143)))), 0_i64);
            return Some(1058);
        }
        1093 => {
            return Some(1094);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            return Some(if (l.v600 == 0_i64) { 1096 } else { 1098 });
        }
        1096 => {
            l.v519 = 0_i64;
            l.v109 = 0_i64;
            return Some(1170);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            l.v145 = l.v614;
            l.v38 = ((l.v614.wrapping_add((24_i64.wrapping_mul(l.v600)))) as u64);
            l.v109 = 0_i64;
            l.m = (0_i64 as u64);
            l.v616 = (l.v38 as i64);
            return Some(1099);
        }
        1099 => {
            return Some(if (2_i64 != 0_i64) { 1100 } else { 1169 });
        }
        1100 => {
            l.v614 = l.v145;
            let _ = ((l.v608 as i64), l.v145);
            l.v24 = 3_i64;
            l.v146 = 0_i64;
            return Some(if ((l.m as i64) >= (0_i64.wrapping_add(7_i64))) { 1101 } else { 1106 });
        }
        1101 => {
            return Some(1102);
        }
        1102 => {
            l.v625 = ((l.m as i64) as u64);
            l.v147 = malloc(&[0_i64]);
            return Some(if (l.v147 == 0_i64) { 1103 } else { 1105 });
        }
        1103 => {
            return Some(938);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            l.v148 = l.v147;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(1113);
        }
        1106 => {
            l.v24 = ((0_i64.wrapping_add(6_i64)).wrapping_add(((16_i64.wrapping_mul((l.m as i64))).wrapping_add(8_i64))));
            return Some(if (l.v24 < 0_i64) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(922);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            l.v625 = ((l.m as i64) as u64);
            return Some(if (l.v24 != 0_i64) { 1110 } else { 1112 });
        }
        1110 => {
            l.v146 = ((16_i64.wrapping_mul((l.m as i64))).wrapping_add((0_i64.wrapping_add(6_i64))));
            l.m = ((l.v625 as i64) as u64);
            return Some(1102);
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            l.v148 = (0_i64.wrapping_add(1_i64));
            l.v24 = 0_i64;
            return Some(1113);
        }
        1113 => {
            let _ = ((l.v604.wrapping_add(0_i64)), l.v24);
            let _ = ((l.v604.wrapping_add(1_i64)), l.v148);
            let _ = ((l.v604.wrapping_add(2_i64)), l.v24);
            l.v149 = (0_i64.wrapping_add(5_i64));
            l.v8 = l.v607;
            return Some(if (l.v607 < (0_i64.wrapping_add(5_i64))) { 1114 } else { 1115 });
        }
        1114 => {
            l.v149 = l.v607;
            return Some(1115);
        }
        1115 => {
            l.v594 = l.v149;
            return Some(if (l.v149 == 0_i64) { 1116 } else { 1118 });
        }
        1116 => {
            return Some(1160);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            l.v600 = (0_i64.wrapping_add(4_i64));
            l.v150 = 0_i64;
            return Some(1119);
        }
        1119 => {
            return Some(if (2_i64 != 0_i64) { 1120 } else { 1159 });
        }
        _ => None,
    }
}

// split-helper 29/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part28(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v151 = (16_i64.wrapping_mul(l.v150));
            l.v581 = l.v150;
            l.v152 = (3_i64.wrapping_mul(l.v150));
            l.v8 = (l.v600.wrapping_add(l.v151));
            l.v153 = ((l.v600.wrapping_add((l.v151.wrapping_add(8_i64)))) as u64);
            l.v154 = (l.v589.wrapping_add((l.v152.wrapping_add(1_i64))));
            l.v155 = ((l.v589.wrapping_add((l.v152.wrapping_add(2_i64)))) as u64);
            return Some(if (((l.v153 as i64) == (l.v155 as i64)) && (bcmp(&[0_i64, ({ let _ = (0_i64, [(l.v589.wrapping_add((l.v152.wrapping_add(1_i64))))]); 0_i64 }), 0_i64]) == 0_i64)) { 1121 } else { 1123 });
        }
        1121 => {
            return Some(1154);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            l.v541 = l.v154;
            let _ = ((l.v587.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v587.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.v588 = (0_i64 as u64);
            l.v570 = (l.v604.wrapping_add(1_i64));
            l.v595 = ((l.v604.wrapping_add(2_i64)) as u64);
            let _ = sub_351dc0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            l.v521 = (0_i64.wrapping_add(1_i64));
            l.v156 = (0_i64 as u64);
            l.v157 = (0_i64 as u64);
            return Some(1124);
        }
        1124 => {
            return Some(if (2_i64 != 0_i64) { 1125 } else { 1144 });
        }
        1125 => {
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 1126 } else { 1142 });
        }
        1126 => {
            l.v159 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v160 = ((l.src.wrapping_add(1_i64)).wrapping_sub((l.v157 as i64)));
            l.v161 = (l.v587.wrapping_add(0_i64));
            return Some(if (((l.src.wrapping_add(1_i64)).wrapping_sub((l.v157 as i64))) > ((l.v587.wrapping_add(0_i64)).wrapping_sub((l.v156 as i64)))) { 1127 } else { 1129 });
        }
        1127 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_sub((l.v157 as i64))), 0_i64, 0_i64]);
            l.v156 = ((l.v588 as i64) as u64);
            l.v161 = (l.v587.wrapping_add(0_i64));
            l.v521 = (l.v587.wrapping_add(1_i64));
            return Some(1128);
        }
        1128 => {
            let _ = memcpy(&[(0_i64.wrapping_add((l.v156 as i64))), (0_i64.wrapping_add((l.v157 as i64))), 0_i64]);
            return Some(1133);
        }
        1129 => {
            return Some(if ((l.src.wrapping_add(1_i64)) != (l.v157 as i64)) { 1130 } else { 1132 });
        }
        1130 => {
            return Some(1128);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            return Some(1133);
        }
        1133 => {
            l.v158 = ((l.v160.wrapping_add((l.v156 as i64))) as u64);
            l.v588 = ((l.v158 as i64) as u64);
            return Some(if ((l.v155 as i64) > (l.v161.wrapping_add(((l.v158 as i64).wrapping_neg())))) { 1134 } else { 1135 });
        }
        1134 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v521 = (l.v587.wrapping_add(1_i64));
            l.v158 = ((l.v588 as i64) as u64);
            return Some(1139);
        }
        1135 => {
            return Some(if ((l.v155 as i64) == 0_i64) { 1136 } else { 1138 });
        }
        1136 => {
            return Some(1140);
        }
        1137 => {
            return Some(1138);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            let _ = memcpy(&[(0_i64.wrapping_add((l.v158 as i64))), 0_i64, 0_i64]);
            return Some(1140);
        }
        1140 => {
            l.v156 = (((l.v155 as i64).wrapping_add((l.v158 as i64))) as u64);
            l.v588 = ((l.v156 as i64) as u64);
            l.v157 = ((l.v159 as i64) as u64);
            return Some(1124);
        }
        1141 => {
            return Some(1142);
        }
        1142 => {
            return Some(1144);
        }
        1143 => {
            return Some(1124);
        }
        1144 => {
            l.v162 = (((l.v595 as i64).wrapping_sub((l.v157 as i64))) as u64);
            return Some(if (((l.v595 as i64).wrapping_sub((l.v157 as i64))) > ((l.v587.wrapping_add(0_i64)).wrapping_sub((l.v156 as i64)))) { 1145 } else { 1147 });
        }
        1145 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, (0_i64.wrapping_sub((l.v157 as i64))), 0_i64, 0_i64]);
            l.v521 = (l.v587.wrapping_add(1_i64));
            l.v156 = ((l.v588 as i64) as u64);
            return Some(1146);
        }
        1146 => {
            let _ = memcpy(&[(0_i64.wrapping_add((l.v156 as i64))), (0_i64.wrapping_add((l.v157 as i64))), 0_i64]);
            return Some(1151);
        }
        1147 => {
            return Some(if ((l.v595 as i64) != (l.v157 as i64)) { 1148 } else { 1150 });
        }
        1148 => {
            return Some(1146);
        }
        1149 => {
            return Some(1150);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            l.v8 = ((l.v162 as i64).wrapping_add((l.v156 as i64)));
            let _ = (0_i64, l.v587);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v8);
            return Some(if ((l.v604.wrapping_add(0_i64)) != 0_i64) { 1152 } else { 1153 });
        }
        1152 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1153);
        }
        1153 => {
            let _ = qmemcpy(&[l.v604, 0_i64, 0_i64]);
            return Some(1154);
        }
        1154 => {
            l.v150 = (l.v581.wrapping_add(1_i64));
            return Some(if ((l.v581.wrapping_add(1_i64)) != l.v594) { 1155 } else { 1157 });
        }
        1155 => {
            return Some(1119);
        }
        1156 => {
            return Some(1157);
        }
        1157 => {
            return Some(1159);
        }
        1158 => {
            return Some(1119);
        }
        1159 => {
            l.v109 = l.v622;
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part29(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v608 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v604);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v109 == l.v620) { 1161 } else { 1162 });
        }
        1161 => {
            let _ = sub_224400(&[0_i64]);
            return Some(1162);
        }
        1162 => {
            l.v163 = l.v621;
            l.v164 = (3_i64.wrapping_mul(l.v109));
            let _ = ((l.v621.wrapping_add(((8_i64.wrapping_mul(l.v164)).wrapping_add(16_i64)))), l.v624);
            l.v519 = l.v163;
            let _ = ((l.v163.wrapping_add(l.v164)), (l.v623 as i64));
            l.v109 = (l.v109.wrapping_add(1_i64));
            l.v622 = l.v109;
            return Some(if ((l.v604.wrapping_add(0_i64)) != 0_i64) { 1163 } else { 1164 });
        }
        1163 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1164);
        }
        1164 => {
            l.v145 = (l.v614.wrapping_add(24_i64));
            l.m = (((l.v625 as i64).wrapping_add(1_i64)) as u64);
            l.v38 = (l.v616 as u64);
            return Some(if ((l.v614.wrapping_add(24_i64)) != l.v616) { 1165 } else { 1167 });
        }
        1165 => {
            return Some(1099);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(1169);
        }
        1168 => {
            return Some(1099);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            l.v18 = l.v503;
            return Some(if (l.v503 != 0_i64) { 1171 } else { 1177 });
        }
        1171 => {
            l.v166 = malloc(&[0_i64]);
            return Some(if (l.v166 != 0_i64) { 1172 } else { 1174 });
        }
        1172 => {
            l.v167 = l.v166;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(1178);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1308);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            l.v167 = 1_i64;
            return Some(1178);
        }
        1178 => {
            l.v168 = l.a2;
            l.v169 = (l.a2.wrapping_add(192_i64));
            return Some(if (l.v169 == (l.a2.wrapping_add(176_i64))) { 1179 } else { 1180 });
        }
        1179 => {
            let _ = sub_224400(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(176_i64))]); 0_i64 })]);
            l.v168 = l.a2;
            return Some(1180);
        }
        1180 => {
            l.v170 = l.v168;
            l.v171 = (l.v168.wrapping_add(184_i64));
            l.v172 = (3_i64.wrapping_mul(l.v169));
            let _ = ((l.v171.wrapping_add((8_i64.wrapping_mul(l.v172)))), l.v503);
            let _ = ((l.v171.wrapping_add(((8_i64.wrapping_mul(l.v172)).wrapping_add(8_i64)))), l.v167);
            let _ = ((l.v171.wrapping_add(((8_i64.wrapping_mul(l.v172)).wrapping_add(16_i64)))), l.v503);
            let _ = ((l.v170.wrapping_add(192_i64)), (l.v169.wrapping_add(1_i64)));
            let _ = sub_e42200(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(48588876_i64)), 0_i64]);
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.src, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), l.src);
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 1181 } else { 1182 });
        }
        1181 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1182);
        }
        1182 => {
            l.v595 = ((l.v587.wrapping_add(0_i64)) as u64);
            l.v107 = (l.v587.wrapping_add(1_i64));
            l.v108 = ((l.v588 as i64) as u64);
            l.v173 = l.v607;
            return Some(if (l.v607 != 0_i64) { 1183 } else { 1188 });
        }
        1183 => {
            l.v174 = (l.v589.wrapping_add(8_i64));
            return Some(1184);
        }
        1184 => {
            return Some(if ((l.v174.wrapping_sub(1_i64)) != 0_i64) { 1185 } else { 1186 });
        }
        1185 => {
            let _ = free(&[0_i64]);
            return Some(1186);
        }
        1186 => {
            l.v174 = (l.v174 as i64).wrapping_add(3_i64);
            l.v173 = (l.v173 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v173 != 0_i64) { 1184 } else { 1187 });
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            return Some(if (l.v628 != 0_i64) { 1189 } else { 1190 });
        }
        1189 => {
            let _ = free(&[0_i64]);
            return Some(1190);
        }
        1190 => {
            let _ = sub_e3f8f0(&[0_i64]);
            l.v110 = l.a2;
            l.v111 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v111 == 0_i64) { 1191 } else { 1194 });
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            l.v111 = 0_i64;
            return Some(1201);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            return Some(1195);
        }
        1195 => {
            l.v112 = (l.v110.wrapping_add(1_i64));
            l.v113 = ((l.v112.wrapping_add((l.v111.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v113 as i64) <= 32_i64) && ({ let _ = ({ l.v114 = 4294968832_i64; (l.v114 as i64) }); (_bittest64(&[l.v114, (l.v113 as i64)]) != 0_i64) })) { 1196 } else { 1197 });
        }
        1196 => {
            l.v110 = l.a2;
            return Some(1200);
        }
        1197 => {
            l.v110 = l.a2;
            return Some(if (l.a2 == l.v111) { 1198 } else { 1199 });
        }
        1198 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v112 = (l.a2.wrapping_add(8_i64));
            return Some(1199);
        }
        1199 => {
            let _ = ((l.v112.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v111);
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part30(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fd10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v108 as i64) > (l.v110.wrapping_sub(l.v111))) { 1202 } else { 1204 });
        }
        1202 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v175 = l.a2;
            l.v111 = (l.a2.wrapping_add(16_i64));
            return Some(1203);
        }
        1203 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v111.wrapping_add((l.v175.wrapping_add(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            l.v175 = l.a2;
            return Some(1208);
        }
        1204 => {
            l.v175 = l.a2;
            return Some(if ((l.v108 as i64) != 0_i64) { 1205 } else { 1207 });
        }
        1205 => {
            return Some(1203);
        }
        1206 => {
            return Some(1207);
        }
        1207 => {
            return Some(1208);
        }
        1208 => {
            l.v594 = l.v107;
            let _ = ((l.v175.wrapping_add(16_i64)), ((l.v108 as i64).wrapping_add(l.v111)));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v175.wrapping_add(72_i64))]); 0_i64 });
            return Some(if (l.v109 != 0_i64) { 1209 } else { 1237 });
        }
        1209 => {
            l.v175 = l.a2;
            l.jj = 0_i64;
            return Some(1210);
        }
        1210 => {
            return Some(if ((3_i64.wrapping_mul(l.v109)) != l.jj) { 1211 } else { 1236 });
        }
        1211 => {
            let _ = sub_e3fd10(&[0_i64]);
            l.v178 = (l.v519.wrapping_add((l.jj.wrapping_add(1_i64))));
            l.v180 = ((l.v519.wrapping_add((l.jj.wrapping_add(2_i64)))) as u64);
            l.v179 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v179 != 0_i64) { 1213 } else { 1229 });
        }
        1212 => {
            l.jj = (l.jj as i64).wrapping_add(3_i64);
            return Some(1210);
        }
        1213 => {
            l.v181 = (l.a2.wrapping_add(8_i64));
            l.v182 = ((l.v181.wrapping_add((l.v179.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v182 as i64) <= 32_i64) && ({ let _ = ({ l.v183 = 4294968832_i64; (l.v183 as i64) }); (_bittest64(&[l.v183, (l.v182 as i64)]) != 0_i64) })) { 1214 } else { 1218 });
        }
        1214 => {
            return Some(if ((l.v180 as i64) <= (l.a2.wrapping_sub(l.v179))) { 1215 } else { 1217 });
        }
        1215 => {
            return Some(1222);
        }
        1216 => {
            return Some(1217);
        }
        1217 => {
            return Some(1228);
        }
        1218 => {
            return Some(if (l.a2 == l.v179) { 1219 } else { 1220 });
        }
        1219 => {
            l.v505 = ((l.v519.wrapping_add((l.jj.wrapping_add(1_i64)))) as u64);
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v178 = (l.v505 as i64);
            l.v181 = (l.a2.wrapping_add(8_i64));
            return Some(1220);
        }
        1220 => {
            let _ = ((l.v181.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v179);
            return Some(if ((l.v180 as i64) <= (l.a2.wrapping_sub(l.v179))) { 1221 } else { 1227 });
        }
        1221 => {
            return Some(1222);
        }
        1222 => {
            l.v175 = l.a2;
            return Some(if ((l.v180 as i64) == 0_i64) { 1223 } else { 1225 });
        }
        1223 => {
            return Some(1235);
        }
        1224 => {
            return Some(1225);
        }
        1225 => {
            return Some(1234);
        }
        1226 => {
            return Some(1227);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            return Some(1233);
        }
        1229 => {
            l.v179 = 0_i64;
            return Some(if ((l.v180 as i64) <= l.a2) { 1230 } else { 1232 });
        }
        1230 => {
            return Some(1222);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            return Some(1233);
        }
        1233 => {
            l.v504 = (l.v178 as u64);
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v175 = l.a2;
            l.v178 = (l.v504 as i64);
            l.v179 = (l.a2.wrapping_add(16_i64));
            return Some(1234);
        }
        1234 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v179.wrapping_add((l.v175.wrapping_add(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            l.v175 = l.a2;
            return Some(1235);
        }
        1235 => {
            let _ = ((l.v175.wrapping_add(16_i64)), ((l.v180 as i64).wrapping_add(l.v179)));
            return Some(1210);
        }
        1236 => {
            return Some(1237);
        }
        1237 => {
            return Some(if (((l.v175.wrapping_add(355_i64)) != 2_i64) || ((l.v175.wrapping_add(352_i64)) != 0_i64)) { 1238 } else { 1240 });
        }
        1238 => {
            return Some(1258);
        }
        1239 => {
            return Some(1240);
        }
        _ => None,
    }
}

// split-helper 32/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part31(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e417f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v184 = l.v631;
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e45e10(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v633);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v558.wrapping_add(84_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v185 = l.a2;
            l.v186 = (l.src.wrapping_add(0_i64));
            l.v187 = (l.src.wrapping_add(1_i64));
            l.v188 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v189 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v189 != 0_i64) { 1241 } else { 1247 });
        }
        1241 => {
            l.v190 = (l.a2.wrapping_add(8_i64));
            l.v191 = ((l.v190.wrapping_add((l.v189.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v191 as i64) <= 32_i64) && ({ let _ = ({ l.v192 = 4294968832_i64; (l.v192 as i64) }); (_bittest64(&[l.v192, (l.v191 as i64)]) != 0_i64) })) { 1242 } else { 1243 });
        }
        1242 => {
            l.v185 = l.a2;
            return Some(1246);
        }
        1243 => {
            l.v185 = l.a2;
            return Some(if (l.a2 == l.v189) { 1244 } else { 1245 });
        }
        1244 => {
            let _ = sub_1c1e70(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v190 = (l.a2.wrapping_add(8_i64));
            return Some(1245);
        }
        1245 => {
            let _ = ((l.v190.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v189);
            return Some(1246);
        }
        1246 => {
            return Some(1248);
        }
        1247 => {
            l.v189 = 0_i64;
            return Some(1248);
        }
        1248 => {
            return Some(if ((l.v188 as i64) > (l.v185.wrapping_sub(l.v189))) { 1249 } else { 1251 });
        }
        1249 => {
            l.v193 = l.a2;
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v189 = (l.a2.wrapping_add(16_i64));
            return Some(1250);
        }
        1250 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v189.wrapping_add((l.v193.wrapping_add(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(1255);
        }
        1251 => {
            l.v193 = l.a2;
            return Some(if ((l.v188 as i64) != 0_i64) { 1252 } else { 1254 });
        }
        1252 => {
            return Some(1250);
        }
        1253 => {
            return Some(1254);
        }
        1254 => {
            return Some(1255);
        }
        1255 => {
            let _ = ((l.v193.wrapping_add(16_i64)), ((l.v188 as i64).wrapping_add(l.v189)));
            return Some(if (l.v186 != 0_i64) { 1256 } else { 1257 });
        }
        1256 => {
            let _ = free(&[0_i64]);
            l.v194 = 0_i64;
            l.v195 = (-9223372036854775808_i64 as u64);
            l.v196 = l.v558;
            return Some(1259);
        }
        1257 => {
            return Some(1258);
        }
        1258 => {
            l.v194 = 0_i64;
            l.v195 = (-9223372036854775808_i64 as u64);
            l.v196 = l.v558;
            return Some(1259);
        }
        1259 => {
            return Some(match (l.v626 as i64) {
                0_i64 => 1261, /* unrecovered variant at 0xe373d0 */
                _ => 1281, /* unrecovered default arm at 0xe373d0 */
            });
        }
        1260 => {
            return Some(1261);
        }
        1261 => {
            return Some(1276);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            l.v195 = (-9223372036854775807_i64 as u64);
            return Some(1276);
        }
        1264 => {
            return Some(1265);
        }
        1265 => {
            l.v195 = (-9223372036854775806_i64 as u64);
            return Some(1276);
        }
        1266 => {
            return Some(1267);
        }
        1267 => {
            l.v195 = (-9223372036854775805_i64 as u64);
            return Some(1276);
        }
        1268 => {
            return Some(1269);
        }
        1269 => {
            l.v195 = (-9223372036854775804_i64 as u64);
            return Some(1276);
        }
        1270 => {
            return Some(1271);
        }
        1271 => {
            l.v195 = (-9223372036854775803_i64 as u64);
            return Some(1276);
        }
        1272 => {
            return Some(1273);
        }
        1273 => {
            return Some(1310);
        }
        1274 => {
            return Some(1275);
        }
        1275 => {
            l.v194 = sub_e417f0(&[(0_i64.wrapping_add(1_i64))]);
            l.v195 = (-9223372036854775801_i64 as u64);
            return Some(1276);
        }
        1276 => {
            l.v197 = (l.v629 as i128);
            let _ = (l.size, (l.v629.wrapping_add(1_i64)));
            let _ = (l.src, (l.v197 as i64));
            l.v198 = l.a2;
            let _ = ((l.a2.wrapping_add(272_i64)), (l.v195 as i64));
            let _ = ((l.a2.wrapping_add(280_i64)), l.v194);
            let _ = ((l.a2.wrapping_add(296_i64)), (l.v617 as i64));
            l.v589 = (l.a2.wrapping_add(200_i64));
            l.v571 = (l.a2.wrapping_add(208_i64));
            l.v199 = (l.a2.wrapping_add(216_i64));
            let _ = ((l.a2.wrapping_add(200_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(208_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(216_i64)), 0_i64);
            l.v582 = (l.a2.wrapping_add(128_i64));
            l.v200 = (l.a2.wrapping_add(136_i64));
            l.v201 = (l.a2.wrapping_add(144_i64));
            let _ = ((l.a2.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(136_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(144_i64)), 0_i64);
            l.v503 = (l.v196.wrapping_add(7_i64));
            l.v202 = (l.v196.wrapping_add(8_i64));
            l.v549 = (120_i64.wrapping_mul(l.v202));
            l.v542 = l.v200;
            return Some(if (l.v202 == 0_i64) { 1277 } else { 1279 });
        }
        1277 => {
            let _ = (l.v587, (0_i64.wrapping_add(2_i64)));
            l.v588 = ((0_i64.wrapping_add(4_i64)) as u64);
            l.v205 = -1_i64;
            return Some(1298);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            l.v203 = 1_i64;
            l.v204 = (0_i64 as u64);
            return Some(1282);
        }
        _ => None,
    }
}

// split-helper 33/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part32(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let abort = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(1281);
        }
        1281 => {
            let _ = abort(&[]);
            return Some(1282);
        }
        1282 => {
            return Some(1283);
        }
        1283 => {
            return Some(if (2_i64 != 0_i64) { 1284 } else { 1294 });
        }
        1284 => {
            let _ = ((l.v198.wrapping_add(354_i64)), (if (l.v202 == l.v203) { 1_i64 } else { 0_i64 }));
            let _ = sub_e42460(&[0_i64, 0_i64, (0_i64.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v204 as i64).wrapping_div(_d) } })))]);
            l.v205 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 1285 } else { 1289 });
        }
        1285 => {
            let _ = ((l.v599.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v599.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(1286);
        }
        1286 => {
            let _ = ((l.v599.wrapping_add(0_i64)), l.v205);
            l.v5 = l.v558;
            return Some(1287);
        }
        1287 => {
            l.v200 = l.v542;
            return Some(1446);
        }
        1288 => {
            return Some(1289);
        }
        1289 => {
            l.v204 = ((l.v204 as i64).wrapping_add(120_i64) as u64);
            l.v203 = (l.v203 as i64).wrapping_add(1_i64) as i64;
            l.v198 = l.a2;
            return Some(if (l.v549 != (l.v204 as i64)) { 1290 } else { 1292 });
        }
        1290 => {
            return Some(1283);
        }
        1291 => {
            return Some(1292);
        }
        1292 => {
            return Some(1294);
        }
        1293 => {
            return Some(1283);
        }
        1294 => {
            let _ = sub_e46770(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(208_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(216_i64))]); 0_i64 })]);
            l.v205 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v587, (0_i64.wrapping_add(2_i64)));
            l.v588 = ((0_i64.wrapping_add(4_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 1295 } else { 1297 });
        }
        1295 => {
            let _ = ((l.v599.wrapping_add(3_i64)), (l.v588 as i64));
            let _ = ((l.v599.wrapping_add(1_i64)), l.v587);
            return Some(1286);
        }
        1296 => {
            return Some(1297);
        }
        1297 => {
            l.v200 = l.v542;
            return Some(1298);
        }
        1298 => {
            l.v609 = ((l.v588 as i64) as u64);
            l.v608 = (l.v587 as i128);
            return Some(if ((l.v626 as i64) == 5_i64) { 1299 } else { 1311 });
        }
        1299 => {
            return Some(if (l.v205 == -1_i64) { 1300 } else { 1302 });
        }
        1300 => {
            return Some(1333);
        }
        1301 => {
            return Some(1302);
        }
        1302 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v205);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v609 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v608 as i64));
            l.v206 = malloc(&[0_i64]);
            return Some(if (l.v206 != 0_i64) { 1303 } else { 1307 });
        }
        1303 => {
            l.v207 = l.v206;
            let _ = (l.v206, 1684631414_i64);
            let _ = ((l.v606.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v606.wrapping_add(1_i64)), l.v206);
            let _ = ((l.v606.wrapping_add(2_i64)), 0_i64);
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            let _ = ((l.v604.wrapping_add(2_i64)), (l.v588 as i64));
            let _ = (l.v604, l.v587);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v5 = l.v558;
            return Some(if ((l.v604.wrapping_add(0_i64)) != 0_i64) { 1304 } else { 1305 });
        }
        1304 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1305);
        }
        1305 => {
            let _ = free(&[0_i64]);
            let _ = sub_e37020(&[0_i64]);
            return Some(1287);
        }
        1306 => {
            return Some(1307);
        }
        1307 => {
            return Some(1308);
        }
        1308 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1309);
        }
        1309 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1310);
        }
        1310 => {
            let _ = BUG(&[]);
            return Some(1311);
        }
        1311 => {
            return Some(if (l.v205 == -1_i64) { 1312 } else { 1319 });
        }
        1312 => {
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            l.v588 = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = (l.v587, 0_i64);
            l.v209 = malloc(&[0_i64]);
            return Some(if (l.v209 == 0_i64) { 1313 } else { 1315 });
        }
        1313 => {
            return Some(1308);
        }
        1314 => {
            return Some(1315);
        }
        1315 => {
            l.v210 = l.v209;
            let _ = (l.v209, 1684631414_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v209);
            let _ = ((0_i64.wrapping_add(2_i64)), 4_i64);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            l.v5 = l.v558;
            return Some(if ((l.v587.wrapping_add(0_i64)) != 0_i64) { 1316 } else { 1317 });
        }
        1316 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1317);
        }
        1317 => {
            return Some(1287);
        }
        1318 => {
            return Some(1319);
        }
        1319 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v205);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v609 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v608 as i64));
            return Some(if (l.v205 < 0_i64) { 1320 } else { 1439 });
        }
        _ => None,
    }
}

// split-helper 34/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part33(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fd10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(if (sub_e46b00(&[0_i64, 0_i64]) == 0_i64) { 1321 } else { 1327 });
        }
        1321 => {
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            let _ = ((l.v606.wrapping_add(2_i64)), (l.v588 as i64));
            let _ = (l.v606, l.v587);
            let _ = sub_e40a30(&[0_i64, 0_i64]);
            let _ = ((l.v604.wrapping_add(2_i64)), (l.v588 as i64));
            let _ = (l.v604, l.v587);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v604.wrapping_add(0_i64)) != 0_i64) { 1322 } else { 1323 });
        }
        1322 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1323);
        }
        1323 => {
            l.v5 = l.v558;
            l.v200 = l.v542;
            return Some(if ((l.v606.wrapping_add(0_i64)) != 0_i64) { 1324 } else { 1325 });
        }
        1324 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1325);
        }
        1325 => {
            return Some(1445);
        }
        1326 => {
            return Some(1327);
        }
        1327 => {
            l.v215 = (0_i64 as u64);
            l.v200 = l.v542;
            return Some(1328);
        }
        1328 => {
            return Some(if (l.v549 == (l.v215 as i64)) { 1329 } else { 1331 });
        }
        1329 => {
            let _ = sub_e46d30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v5 = l.v558;
            return Some(1445);
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            l.v216 = ((if ((((l.v503.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v215 as i64).wrapping_div(_d) } }))) as u8) as i64) == 9_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v215 = ((l.v215 as i64).wrapping_add(120_i64) as u64);
            return Some(if (!((l.v216 as i64) != 0_i64)) { 1328 } else { 1332 });
        }
        1332 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(1333);
        }
        1333 => {
            l.v600 = (l.a2.wrapping_add(208_i64));
            l.v217 = (l.a2.wrapping_add(216_i64));
            return Some(if (l.v217 != 0_i64) { 1334 } else { 1337 });
        }
        1334 => {
            l.v218 = (l.v600.wrapping_add(8_i64));
            return Some(1335);
        }
        1335 => {
            let _ = sub_e37020(&[0_i64]);
            l.v218 = (l.v218 as i64).wrapping_add(40_i64);
            l.v217 = (l.v217 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v217 != 0_i64) { 1335 } else { 1336 });
        }
        1336 => {
            return Some(1337);
        }
        1337 => {
            l.v219 = l.a2;
            return Some(if ((l.a2.wrapping_add(200_i64)) != 0_i64) { 1338 } else { 1339 });
        }
        1338 => {
            let _ = free(&[0_i64]);
            l.v219 = l.a2;
            return Some(1339);
        }
        1339 => {
            let _ = ((l.v219.wrapping_add(200_i64)), l.v589);
            let _ = ((l.v219.wrapping_add(208_i64)), l.v571);
            let _ = ((l.v219.wrapping_add(216_i64)), l.v199);
            l.v220 = (l.v219.wrapping_add(136_i64));
            l.v221 = (l.v219.wrapping_add(144_i64));
            return Some(if (l.v221 != 0_i64) { 1340 } else { 1345 });
        }
        1340 => {
            l.v222 = (l.v220.wrapping_add(1_i64));
            return Some(1341);
        }
        1341 => {
            return Some(if ((l.v222.wrapping_sub(1_i64)) > 0_i64) { 1342 } else { 1343 });
        }
        1342 => {
            let _ = free(&[0_i64]);
            l.v219 = l.a2;
            return Some(1343);
        }
        1343 => {
            l.v222 = (l.v222 as i64).wrapping_add(3_i64);
            l.v221 = (l.v221 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v221 != 0_i64) { 1341 } else { 1344 });
        }
        1344 => {
            return Some(1345);
        }
        1345 => {
            return Some(if ((l.v219.wrapping_add(128_i64)) != 0_i64) { 1346 } else { 1347 });
        }
        1346 => {
            let _ = free(&[0_i64]);
            l.v219 = l.a2;
            return Some(1347);
        }
        1347 => {
            let _ = ((l.v219.wrapping_add(128_i64)), l.v582);
            let _ = ((l.v219.wrapping_add(136_i64)), l.v542);
            let _ = ((l.v219.wrapping_add(144_i64)), l.v201);
            l.v223 = l.v629;
            l.v7 = 0_i64;
            return Some(if ((l.v219.wrapping_add(272_i64)) != -1_i64) { 1348 } else { 1349 });
        }
        1348 => {
            let _ = sub_e37020(&[0_i64]);
            l.v219 = l.a2;
            return Some(1349);
        }
        1349 => {
            l.v224 = (l.src as i128);
            let _ = ((l.v223.wrapping_add(1_i64)), l.size);
            let _ = (l.v223, (l.v224 as i64));
            l.v225 = l.v615;
            return Some(if (((l.v219.wrapping_add(355_i64)) == 2_i64) && (((l.v219.wrapping_add(352_i64)) == 0_i64) && ((l.v202 == 0_i64) || ((((l.v503.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v549.wrapping_div(_d) } }).wrapping_sub(15_i64)))) as u8) as i64) != 9_i64)))) { 1350 } else { 1351 });
        }
        1350 => {
            let _ = sub_e46e00(&[0_i64, 0_i64, 0_i64]);
            l.v219 = l.a2;
            return Some(1351);
        }
        1351 => {
            l.v5 = l.v558;
            return Some(if ((l.v219.wrapping_add(96_i64)) == 0_i64) { 1352 } else { 1353 });
        }
        1352 => {
            let _ = sub_e40110(&[0_i64, ({ let _ = (0_i64, [(l.v558.wrapping_add(22_i64))]); 0_i64 })]);
            l.v219 = l.a2;
            return Some(1353);
        }
        1353 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1354 } else { 1369 });
        }
        1354 => {
            l.v226 = (l.a2.wrapping_add(72_i64));
            l.v227 = ((if (l.v226 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v228 = (l.v226.wrapping_sub(1_i64));
            l.v229 = 0_i64;
            return Some(if (!((l.v227 as i64) != 0_i64)) { 1355 } else { 1356 });
        }
        1355 => {
            l.v229 = l.v228;
            return Some(1356);
        }
        1356 => {
            l.v230 = l.a2;
            let _ = ((l.a2.wrapping_add(72_i64)), l.v229);
            return Some(if ((l.a2.wrapping_add(96_i64)) != 0_i64) { 1357 } else { 1358 });
        }
        1357 => {
            let _ = sub_e3fd10(&[0_i64]);
            l.v230 = l.a2;
            return Some(1358);
        }
        1358 => {
            l.v231 = (l.v230.wrapping_add(2_i64));
            return Some(if (l.v231 != 0_i64) { 1359 } else { 1365 });
        }
        1359 => {
            l.v232 = (l.v230.wrapping_add(1_i64));
            l.v233 = ((l.v232.wrapping_add((l.v231.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v233 as i64) <= 32_i64) && ({ let _ = ({ l.v234 = 4294968832_i64; (l.v234 as i64) }); (_bittest64(&[l.v234, (l.v233 as i64)]) != 0_i64) })) { 1360 } else { 1361 });
        }
        _ => None,
    }
}

// split-helper 35/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part34(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c25c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fbf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            l.v230 = l.a2;
            return Some(1364);
        }
        1361 => {
            return Some(if (l.a2 == l.v231) { 1362 } else { 1363 });
        }
        1362 => {
            l.v256 = (l.v230.wrapping_add(2_i64));
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v231 = l.v256;
            l.v225 = l.v615;
            l.v232 = (l.a2.wrapping_add(8_i64));
            return Some(1363);
        }
        1363 => {
            let _ = ((l.v232.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v231);
            l.v230 = l.a2;
            return Some(1364);
        }
        1364 => {
            return Some(1366);
        }
        1365 => {
            l.v231 = 0_i64;
            return Some(1366);
        }
        1366 => {
            return Some(if ((l.v230.wrapping_sub(l.v231)) <= 3_i64) { 1367 } else { 1368 });
        }
        1367 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v231 = (l.a2.wrapping_add(16_i64));
            return Some(1368);
        }
        1368 => {
            let _ = (((l.a2.wrapping_add(8_i64)).wrapping_add(l.v231)), 694447717_i64);
            l.v235 = l.a2;
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v231.wrapping_add(4_i64)));
            return Some(1370);
        }
        1369 => {
            let _ = sub_e46ed0(&[0_i64, 0_i64, 0_i64]);
            l.v235 = l.a2;
            return Some(1370);
        }
        1370 => {
            l.v236 = (l.v235.wrapping_add(120_i64));
            l.v65 = ((l.v530 as i64) as u64);
            return Some(if (l.v236 != 0_i64) { 1371 } else { 1374 });
        }
        1371 => {
            l.v237 = (l.v236.wrapping_sub(1_i64));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v237);
            l.v238 = (l.a2.wrapping_add(112_i64));
            l.v237 = (l.v237 as i64).wrapping_mul(48_i64);
            l.v239 = ((l.v238.wrapping_add((l.v237.wrapping_add(16_i64)))) as i128);
            l.v240 = ((l.v238.wrapping_add((l.v237.wrapping_add(32_i64)))) as i128);
            let _ = (0_i64, (l.v238.wrapping_add(l.v237)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v240 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v239 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1372 } else { 1373 });
        }
        1372 => {
            let _ = sub_e3fbf0(&[0_i64, 0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1373);
        }
        1373 => {
            return Some(1374);
        }
        1374 => {
            return Some(if (((if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) & l.v627) != 0_i64) { 1375 } else { 1396 });
        }
        1375 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.n as i64));
            let _ = (0_i64, l.v618);
            l.v241 = (l.a2.wrapping_add(168_i64));
            return Some(if (l.v241 == (l.a2.wrapping_add(152_i64))) { 1376 } else { 1377 });
        }
        1376 => {
            let _ = sub_1c25c0(&[(0_i64.wrapping_add(152_i64))]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1377);
        }
        1377 => {
            l.v242 = (l.a2.wrapping_add(160_i64));
            l.v243 = (5_i64.wrapping_mul(l.v241));
            let _ = ((l.v242.wrapping_add(((8_i64.wrapping_mul(l.v243)).wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v242.wrapping_add((8_i64.wrapping_mul(l.v243)))), 0_i64);
            let _ = ((l.v242.wrapping_add(((8_i64.wrapping_mul(l.v243)).wrapping_add(24_i64)))), l.v225);
            let _ = ((l.v242.wrapping_add(((8_i64.wrapping_mul(l.v243)).wrapping_add(32_i64)))), (l.v65 as i64));
            let _ = ((l.a2.wrapping_add(168_i64)), (l.v241.wrapping_add(1_i64)));
            let _ = ((l.v599.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v595 as i64) != 0_i64) { 1378 } else { 1379 });
        }
        1378 => {
            let _ = free(&[0_i64]);
            return Some(1379);
        }
        1379 => {
            return Some(if (l.v109 != 0_i64) { 1380 } else { 1385 });
        }
        1380 => {
            l.v244 = (l.v519.wrapping_add(1_i64));
            return Some(1381);
        }
        1381 => {
            return Some(if ((l.v244.wrapping_sub(1_i64)) != 0_i64) { 1382 } else { 1383 });
        }
        1382 => {
            let _ = free(&[0_i64]);
            return Some(1383);
        }
        1383 => {
            l.v244 = (l.v244 as i64).wrapping_add(3_i64);
            l.v109 = (l.v109.wrapping_sub(1_i64));
            return Some(if (l.v109 != 0_i64) { 1381 } else { 1384 });
        }
        1384 => {
            return Some(1385);
        }
        1385 => {
            return Some(if (l.v620 != 0_i64) { 1386 } else { 1387 });
        }
        1386 => {
            let _ = free(&[0_i64]);
            return Some(1387);
        }
        1387 => {
            l.v246 = l.v612;
            l.v247 = l.v613;
            return Some(if (l.v613 != 0_i64) { 1388 } else { 1393 });
        }
        1388 => {
            l.v248 = (l.v612.wrapping_add(8_i64));
            return Some(1389);
        }
        1389 => {
            return Some(if ((l.v248.wrapping_sub(1_i64)) != 0_i64) { 1390 } else { 1391 });
        }
        1390 => {
            let _ = free(&[0_i64]);
            return Some(1391);
        }
        1391 => {
            l.v248 = (l.v248 as i64).wrapping_add(3_i64);
            l.v247 = (l.v247 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v247 != 0_i64) { 1389 } else { 1392 });
        }
        1392 => {
            return Some(1393);
        }
        1393 => {
            return Some(if (l.v611 != 0_i64) { 1394 } else { 1395 });
        }
        1394 => {
            let _ = free(&[0_i64]);
            return Some(1395);
        }
        1395 => {
            l.v8 = 0_i64;
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1417);
        }
        1396 => {
            let _ = ((l.v599.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v595 as i64) != 0_i64) { 1397 } else { 1398 });
        }
        1397 => {
            let _ = free(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1398);
        }
        1398 => {
            return Some(if (l.v109 != 0_i64) { 1399 } else { 1404 });
        }
        1399 => {
            l.v245 = (l.v519.wrapping_add(1_i64));
            return Some(1400);
        }
        _ => None,
    }
}

// split-helper 36/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part35(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(if ((l.v245.wrapping_sub(1_i64)) != 0_i64) { 1401 } else { 1402 });
        }
        1401 => {
            let _ = free(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1402);
        }
        1402 => {
            l.v245 = (l.v245 as i64).wrapping_add(3_i64);
            l.v109 = (l.v109.wrapping_sub(1_i64));
            return Some(if (l.v109 != 0_i64) { 1400 } else { 1403 });
        }
        1403 => {
            return Some(1404);
        }
        1404 => {
            return Some(if (l.v620 != 0_i64) { 1405 } else { 1406 });
        }
        1405 => {
            let _ = free(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1406);
        }
        1406 => {
            l.v249 = l.v612;
            l.v250 = l.v613;
            return Some(if (l.v613 != 0_i64) { 1407 } else { 1412 });
        }
        1407 => {
            l.v251 = (l.v612.wrapping_add(8_i64));
            return Some(1408);
        }
        1408 => {
            return Some(if ((l.v251.wrapping_sub(1_i64)) != 0_i64) { 1409 } else { 1410 });
        }
        1409 => {
            let _ = free(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1410);
        }
        1410 => {
            l.v251 = (l.v251 as i64).wrapping_add(3_i64);
            l.v250 = (l.v250 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v250 != 0_i64) { 1408 } else { 1411 });
        }
        1411 => {
            return Some(1412);
        }
        1412 => {
            return Some(if (l.v611 != 0_i64) { 1413 } else { 1414 });
        }
        1413 => {
            let _ = free(&[0_i64]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1414);
        }
        1414 => {
            l.v8 = 0_i64;
            return Some(if ((l.v618.wrapping_add(0_i64)) != 0_i64) { 1415 } else { 1416 });
        }
        1415 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v65 = ((l.v530 as i64) as u64);
            return Some(1416);
        }
        1416 => {
            return Some(1417);
        }
        1417 => {
            return Some(if ((l.v65 as i64) == 0_i64) { 1418 } else { 1420 });
        }
        1418 => {
            return Some(1489);
        }
        1419 => {
            return Some(1420);
        }
        1420 => {
            l.v252 = (l.v561.wrapping_add(8_i64));
            return Some(1421);
        }
        1421 => {
            return Some(if true { 1422 } else { 1438 });
        }
        1422 => {
            l.v254 = (l.v252.wrapping_sub(1_i64));
            l.v255 = ((l.v254 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v254 >= 0_i64) { 1423 } else { 1424 });
        }
        1423 => {
            l.v255 = (6_i64 as u64);
            return Some(1424);
        }
        1424 => {
            return Some(if ((l.v255 as i64) >= 6_i64) { 1425 } else { 1432 });
        }
        1425 => {
            return Some(if ((l.v255 as i64) == 6_i64) { 1426 } else { 1430 });
        }
        1426 => {
            return Some(if (l.v254 == 0_i64) { 1427 } else { 1429 });
        }
        1427 => {
            return Some(1433);
        }
        1428 => {
            return Some(1429);
        }
        1429 => {
            l.v253 = ((l.v65 as i64) as u64);
            let _ = free(&[0_i64]);
            return Some(1431);
        }
        1430 => {
            l.v253 = ((l.v65 as i64) as u64);
            let _ = sub_e46fc0(&[0_i64]);
            return Some(1431);
        }
        1431 => {
            l.v65 = ((l.v253 as i64) as u64);
            l.v5 = l.v558;
            return Some(1432);
        }
        1432 => {
            return Some(1433);
        }
        1433 => {
            l.v252 = (l.v252 as i64).wrapping_add(4_i64);
            return Some(if ((((l.v65 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 1434 } else { 1437 });
        }
        1434 => {
            return Some(1435);
        }
        1435 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            l.v7 = 0_i64;
            return Some(1489);
        }
        1436 => {
            return Some(1437);
        }
        1437 => {
            return Some(1421);
        }
        1438 => {
            return Some(1439);
        }
        1439 => {
            l.v208 = malloc(&[0_i64]);
            l.v5 = l.v558;
            return Some(if (l.v208 == 0_i64) { 1440 } else { 1442 });
        }
        _ => None,
    }
}

// split-helper 37/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part36(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            return Some(1309);
        }
        1441 => {
            return Some(1442);
        }
        1442 => {
            let _ = qmemcpy(&[l.v208, ("Cannot return \"static obj\" from \"action\".".as_ptr() as i64), 41_i64]);
            let _ = ((l.v587.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v587.wrapping_add(1_i64)), l.v208);
            l.v588 = (41_i64 as u64);
            let _ = ((l.v606.wrapping_add(0_i64)), l.v587);
            let _ = ((l.v606.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v587.wrapping_add(0_i64)) != 0_i64) { 1443 } else { 1444 });
        }
        1443 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1444);
        }
        1444 => {
            let _ = ((l.v599.wrapping_add(3_i64)), __PAIR64__(&[(l.v605 as i64), (l.v596 as i64)]));
            let _ = qmemcpy(&[l.v599, l.v604, 24_i64]);
            return Some(1445);
        }
        1445 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(1446);
        }
        1446 => {
            return Some(if (l.v201 != 0_i64) { 1447 } else { 1452 });
        }
        1447 => {
            l.v211 = (l.v200.wrapping_add(1_i64));
            return Some(1448);
        }
        1448 => {
            return Some(if ((l.v211.wrapping_sub(1_i64)) > 0_i64) { 1449 } else { 1450 });
        }
        1449 => {
            let _ = free(&[0_i64]);
            return Some(1450);
        }
        1450 => {
            l.v211 = (l.v211 as i64).wrapping_add(3_i64);
            l.v201 = (l.v201 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v201 != 0_i64) { 1448 } else { 1451 });
        }
        1451 => {
            return Some(1452);
        }
        1452 => {
            return Some(if (l.v582 != 0_i64) { 1453 } else { 1454 });
        }
        1453 => {
            let _ = free(&[0_i64]);
            return Some(1454);
        }
        1454 => {
            return Some(if (l.v199 != 0_i64) { 1455 } else { 1458 });
        }
        1455 => {
            l.v212 = (l.v571.wrapping_add(8_i64));
            return Some(1456);
        }
        1456 => {
            let _ = sub_e37020(&[0_i64]);
            l.v212 = (l.v212 as i64).wrapping_add(40_i64);
            l.v199 = (l.v199 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v199 != 0_i64) { 1456 } else { 1457 });
        }
        1457 => {
            return Some(1458);
        }
        1458 => {
            return Some(if (l.v589 != 0_i64) { 1459 } else { 1460 });
        }
        1459 => {
            let _ = free(&[0_i64]);
            return Some(1460);
        }
        1460 => {
            l.v7 = 0_i64;
            return Some(if ((l.src.wrapping_add(0_i64)) != -1_i64) { 1461 } else { 1462 });
        }
        1461 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(1462);
        }
        1462 => {
            return Some(if ((l.v595 as i64) != 0_i64) { 1463 } else { 1464 });
        }
        1463 => {
            let _ = free(&[0_i64]);
            return Some(1464);
        }
        1464 => {
            return Some(if (l.v109 != 0_i64) { 1465 } else { 1470 });
        }
        1465 => {
            l.v213 = (l.v519.wrapping_add(1_i64));
            return Some(1466);
        }
        1466 => {
            return Some(if ((l.v213.wrapping_sub(1_i64)) != 0_i64) { 1467 } else { 1468 });
        }
        1467 => {
            let _ = free(&[0_i64]);
            return Some(1468);
        }
        1468 => {
            l.v213 = (l.v213 as i64).wrapping_add(3_i64);
            l.v109 = (l.v109.wrapping_sub(1_i64));
            return Some(if (l.v109 != 0_i64) { 1466 } else { 1469 });
        }
        1469 => {
            return Some(1470);
        }
        1470 => {
            return Some(if (l.v620 != 0_i64) { 1471 } else { 1472 });
        }
        1471 => {
            let _ = free(&[0_i64]);
            return Some(1472);
        }
        1472 => {
            l.v98 = l.v612;
            l.v99 = l.v613;
            return Some(if (l.v613 != 0_i64) { 1473 } else { 1479 });
        }
        1473 => {
            return Some(1474);
        }
        1474 => {
            l.v214 = (l.v98.wrapping_add(1_i64));
            return Some(1475);
        }
        1475 => {
            return Some(if ((l.v214.wrapping_sub(1_i64)) != 0_i64) { 1476 } else { 1477 });
        }
        1476 => {
            let _ = free(&[0_i64]);
            return Some(1477);
        }
        1477 => {
            l.v214 = (l.v214 as i64).wrapping_add(3_i64);
            l.v99 = (l.v99 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v99 != 0_i64) { 1475 } else { 1478 });
        }
        1478 => {
            return Some(1479);
        }
        1479 => {
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/38 | addr=0xe373d0 | source=crates/kr-script/src/ks/emit.rs:587 | blocks=1480..1495
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e373d0_part37(l: &mut LocalsE373D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            return Some(if (l.v611 != 0_i64) { 1481 } else { 1482 });
        }
        1481 => {
            let _ = free(&[0_i64]);
            return Some(1482);
        }
        1482 => {
            return Some(1483);
        }
        1483 => {
            l.v8 = 0_i64;
            return Some(if ((l.v618.wrapping_add(0_i64)) != 0_i64) { 1484 } else { 1485 });
        }
        1484 => {
            let _ = (0_i64.wrapping_add(1_i64));
            return Some(1485);
        }
        1485 => {
            l.v65 = ((l.v530 as i64) as u64);
            return Some(if ((l.v530 as i64) != 0_i64) { 1486 } else { 1488 });
        }
        1486 => {
            return Some(892);
        }
        1487 => {
            return Some(1488);
        }
        1488 => {
            return Some(1489);
        }
        1489 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if ((l.v599.wrapping_add(0_i64)) == -1_i64) { 1490 } else { 1493 });
        }
        1490 => {
            return Some(1491);
        }
        1491 => {
            l.v6 = l.a2;
            return Some(764);
        }
        1492 => {
            return Some(1493);
        }
        1493 => {
            l.v324 = (l.v599 as i128);
            l.v325 = ((l.v599.wrapping_add(2_i64)) as i128);
            return Some(1494);
        }
        1494 => {
            l.v326 = l.v610;
            let _ = ((l.v610.wrapping_add(16_i64)), (l.v325 as i64));
            let _ = (l.v326, (l.v324 as i64));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe373d0 | size=25256B | source=crates/kr-script/src/ks/emit.rs:587
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:587 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e373d0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = LocalsE373D0 {
        a1,
        a2,
        a3,
        a4,
        data_ptr: 0_i64,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_u64,
        length: 0_u64,
        m: 0_u64,
        m512i_i64: 0_i64,
        n: 0_u64,
        size: 0_i64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i32,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0_u32,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_u64,
        v123: 0_u64,
        v124: 0_u64,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_u64,
        v128: 0_i32,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i8,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_u64,
        v156: 0_u64,
        v157: 0_u64,
        v158: 0_u64,
        v159: 0_u64,
        v16: 0_u32,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i8,
        v166: 0_i64,
        v167: 0_i64,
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
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_i64,
        v182: 0_u64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_u64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_u64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_u64,
        v216: false,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i64,
        v226: 0_i64,
        v227: false,
        v228: 0_i64,
        v229: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i128,
        v24: 0_i64,
        v240: 0_i128,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_u64,
        v254: 0_i64,
        v255: 0_u64,
        v256: 0_i64,
        v257: 0_u64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i32,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_u64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i128,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i128,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_u64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_u64,
        v314: 0_i64,
        v315: 0_u64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i64,
        v327: 0_i128,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_u64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v338: 0_u64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_u64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_u64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_u64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_u64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_u64,
        v37: 0_i32,
        v370: 0_u64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_u64,
        v374: 0_i64,
        v375: 0_u64,
        v377: 0_i64,
        v378: 0_u64,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_u64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_u64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_u64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_u64,
        v398: 0_i64,
        v399: 0_i32,
        v4: 0_i64,
        v400: 0_i8,
        v401: 0_u64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: false,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_u64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_u64,
        v417: 0_i64,
        v418: 0_i32,
        v419: 0_i8,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_u64,
        v431: 0_u64,
        v432: 0_i64,
        v433: 0_i32,
        v434: 0_u8,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_u64,
        v448: 0_i64,
        v449: 0_i32,
        v45: 0_u64,
        v450: 0_i8,
        v451: 0_u64,
        v453: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_u64,
        v459: 0_u64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i32,
        v462: 0_u8,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_u64,
        v471: 0_u64,
        v472: 0_i64,
        v473: 0_i32,
        v474: 0_i8,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_u32,
        v480: 0_u64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i32,
        v489: 0_i32,
        v49: 0_i64,
        v490: 0_i32,
        v491: 0_i32,
        v492: 0_i8,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_u64,
        v501: 0_i64,
        v503: 0_i64,
        v504: 0_u64,
        v505: 0_u64,
        v506: 0_u64,
        v507: 0_u64,
        v508: 0_i64,
        v509: 0_u64,
        v51: 0_i64,
        v510: 0_u64,
        v511: 0_u64,
        v512: 0_u64,
        v513: 0_u64,
        v514: 0_u64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_u64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_u32,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: false,
        v546: 0_i64,
        v547: 0_u32,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i128,
        v550: 0_i64,
        v551: 0_i8,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_u64,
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
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i8,
        v573: 0_i64,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_u64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_u64,
        v589: 0_i64,
        v59: 0_u64,
        v591: 0_i64,
        v594: 0_i64,
        v595: 0_u64,
        v596: 0_u32,
        v598: 0_i64,
        v599: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i32,
        v604: 0_i64,
        v605: 0_u32,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i128,
        v609: 0_u64,
        v61: 0_u32,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i32,
        v618: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_i128,
        v624: 0_i64,
        v625: 0_u64,
        v626: 0_u64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0.0_f64,
        v630: 0_u64,
        v631: 0_i64,
        v632: 0_u64,
        v633: 0_i64,
        v634: 0_i64,
        v64: 0.0_f64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u32,
        v81: 0_i64,
        v82: 0_u32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u32,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u32,
        v91: 0_u32,
        v92: 0_i64,
        v93: 0_i64,
        v94: false,
        v95: 0_u64,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e373d0_part0(&mut l, _pc),
            1 => sub_e373d0_part1(&mut l, _pc),
            2 => sub_e373d0_part2(&mut l, _pc),
            3 => sub_e373d0_part3(&mut l, _pc),
            4 => sub_e373d0_part4(&mut l, _pc),
            5 => sub_e373d0_part5(&mut l, _pc),
            6 => sub_e373d0_part6(&mut l, _pc),
            7 => sub_e373d0_part7(&mut l, _pc),
            8 => sub_e373d0_part8(&mut l, _pc),
            9 => sub_e373d0_part9(&mut l, _pc),
            10 => sub_e373d0_part10(&mut l, _pc),
            11 => sub_e373d0_part11(&mut l, _pc),
            12 => sub_e373d0_part12(&mut l, _pc),
            13 => sub_e373d0_part13(&mut l, _pc),
            14 => sub_e373d0_part14(&mut l, _pc),
            15 => sub_e373d0_part15(&mut l, _pc),
            16 => sub_e373d0_part16(&mut l, _pc),
            17 => sub_e373d0_part17(&mut l, _pc),
            18 => sub_e373d0_part18(&mut l, _pc),
            19 => sub_e373d0_part19(&mut l, _pc),
            20 => sub_e373d0_part20(&mut l, _pc),
            21 => sub_e373d0_part21(&mut l, _pc),
            22 => sub_e373d0_part22(&mut l, _pc),
            23 => sub_e373d0_part23(&mut l, _pc),
            24 => sub_e373d0_part24(&mut l, _pc),
            25 => sub_e373d0_part25(&mut l, _pc),
            26 => sub_e373d0_part26(&mut l, _pc),
            27 => sub_e373d0_part27(&mut l, _pc),
            28 => sub_e373d0_part28(&mut l, _pc),
            29 => sub_e373d0_part29(&mut l, _pc),
            30 => sub_e373d0_part30(&mut l, _pc),
            31 => sub_e373d0_part31(&mut l, _pc),
            32 => sub_e373d0_part32(&mut l, _pc),
            33 => sub_e373d0_part33(&mut l, _pc),
            34 => sub_e373d0_part34(&mut l, _pc),
            35 => sub_e373d0_part35(&mut l, _pc),
            36 => sub_e373d0_part36(&mut l, _pc),
            37 => sub_e373d0_part37(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe56970 | size=622B | source=crates/kr-script/src/ks/emit.rs:838
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:838 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e56970(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) -> i8 {
    let mut i: i64 = 0_i64;
    let mut result: i8 = 0_i8;
    let mut si128: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: u64 = 0_u64;
    let mut v19: i32 = 0_i32;
    let mut v20: bool = false;
    let mut v21: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: i128 = 0_i128;
    let mut v26: i32 = 0_i32;
    let mut v27: i128 = 0_i128;
    let mut v29: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: u64 = 0_u64;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a2 == 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v6 = a1;
                _pc = if ((a1.wrapping_add(3_i64)) != 0_i64) { 3 } else { 25 };
            }
            3 => {
                v7 = (sub_a34590(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]) as u64);
                let _ = (0_i64, ((v7 as i64).wrapping_shr((57_i64 as u32))));
                v9 = v6;
                v10 = (v6.wrapping_add(1_i64));
                v11 = (_mm_cvtsi32_si128(&[((v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v11 as i64), (v11 as i64)]), 0_i64]), 68_i64]) as i128);
                v13 = 0_i64;
                v14 = (-1_i64 as i128);
                _pc = 4;
            }
            4 => {
                _pc = if true { 5 } else { 13 };
            }
            5 => {
                v15 = ((v10 & (v7 as i64)) as u64);
                si128 = (_mm_loadu_si128(&[(v9.wrapping_add((v15 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(si128 as i64), (v12 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 13;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(si128 as i64), (v14 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 26;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v7 = ((v13.wrapping_add(((v15 as i64).wrapping_add(16_i64)))) as u64);
                v13 = (v13 as i64).wrapping_add(16_i64);
                _pc = 4;
            }
            13 => {
                v36 = ((v15 as i64) as u64);
                v39 = ((v12 as i64) as i128);
                v34 = v13;
                let _ = (((v38 as i64).wrapping_add(0_i64)), v10);
                let _ = ((v40.wrapping_add(0_i64)), (si128 as i64));
                _pc = 14;
            }
            14 => {
                _pc = if true { 15 } else { 24 };
            }
            15 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, ((v10 & ((v15 as i64).wrapping_add(0_i64))).wrapping_neg()));
                _pc = if ((a4 as i64) == (v9.wrapping_add(((88_i64.wrapping_mul(0_i64)).wrapping_sub(72_i64))))) { 16 } else { 20 };
            }
            16 => {
                let _ = (0_i64, bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v9.wrapping_add(((88_i64.wrapping_mul(0_i64)).wrapping_sub(80_i64))))]); 0_i64 }), 0_i64]));
                result = (1_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 24;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v19 = ((0_i64.wrapping_sub(1_i64)) as i32);
                v19 = ((((((v19 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
                v20 = ((if ((v19 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (0_i64, (v19 as i64));
                v15 = ((v36 as i64) as u64);
                v12 = (_mm_load_si128(&[(v39 as i64)]) as i128);
                v13 = v34;
                v14 = (-1_i64 as i128);
                v10 = ((v38 as i64).wrapping_add(0_i64));
                si128 = (_mm_load_si128(&[v40]) as i128);
                _pc = if ((v20 as i64) != 0_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 9;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 14;
            }
            24 => {
                _pc = 54;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v21 = (v6.wrapping_add((6_i64.wrapping_mul(a2))));
                _pc = 27;
            }
            27 => {
                _pc = if ((v6.wrapping_add(3_i64)) == 0_i64) { 28 } else { 33 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v6 = (v6 as i64).wrapping_add(6_i64);
                _pc = if (v6 == v21) { 30 } else { 32 };
            }
            30 => {
                return (1_i64 as i8);
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 27;
            }
            33 => {
                v29 = (sub_a34590(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]) as u64);
                let _ = (0_i64, ((v29 as i64).wrapping_shr((57_i64 as u32))));
                v30 = v6;
                v31 = (v6.wrapping_add(1_i64));
                v32 = (_mm_cvtsi32_si128(&[((v29 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v27 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v32 as i64), (v32 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 34;
            }
            34 => {
                _pc = if true { 35 } else { 44 };
            }
            35 => {
                v22 = ((v31 & (v29 as i64)) as u64);
                v23 = (_mm_loadu_si128(&[(v30.wrapping_add((v22 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v23 as i64), (v27 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 37 } else { 39 };
            }
            36 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 34;
            }
            37 => {
                _pc = 44;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v23 as i64), -1_i64])]));
                _pc = if (0_i64 != 0_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 29;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v29 = ((i.wrapping_add(((v22 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 34;
            }
            44 => {
                v37 = ((v22 as i64) as u64);
                v39 = ((v27 as i64) as i128);
                v35 = i;
                v38 = ((v23 as i64) as i128);
                _pc = 45;
            }
            45 => {
                _pc = if true { 46 } else { 53 };
            }
            46 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, ((v31 & ((v22 as i64).wrapping_add(0_i64))).wrapping_neg()));
                _pc = if (((a4 as i64) == (v30.wrapping_add(((88_i64.wrapping_mul(0_i64)).wrapping_sub(72_i64))))) && (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v30.wrapping_add(((88_i64.wrapping_mul(0_i64)).wrapping_sub(80_i64))))]); 0_i64 }), 0_i64]) == 0_i64)) { 47 } else { 49 };
            }
            47 => {
                return (0_i64 as i8);
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v26 = ((0_i64.wrapping_sub(1_i64)) as i32);
                v26 = ((((((v26 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
                v20 = ((if ((v26 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (0_i64, (v26 as i64));
                v22 = ((v37 as i64) as u64);
                v27 = (_mm_load_si128(&[(v39 as i64)]) as i128);
                i = v35;
                v23 = (_mm_load_si128(&[(v38 as i64)]) as i128);
                _pc = if ((v20 as i64) != 0_i64) { 50 } else { 52 };
            }
            50 => {
                _pc = 40;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                _pc = 45;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                return ((result as i64) as i8);
            }
            55 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0xe54950 | source=crates/kr-script/src/ks/emit.rs:1151 | blocks=103 | chunks=3
#[allow(dead_code)]
struct LocalsE54950 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i8,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: f64,
    v16: f64,
    v17: i128,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: bool,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: f64,
    v47: f64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: i128,
    v65: i128,
    v66: u64,
    v67: u64,
    v68: i64,
    v69: i64,
    v71: i128,
    v73: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0xe54950 | source=crates/kr-script/src/ks/emit.rs:1151 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e54950_part0(l: &mut LocalsE54950, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e54f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e57020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i src;
            return Some(if (l.a3 != 3_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            let _ = sub_e54f20(&[0_i64, l.a2, (0_i64.wrapping_add(16_i64))]);
            l.v8 = (0_i64.wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v68, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 3 } else { 5 });
        }
        3 => {
            let _ = qmemcpy(&[(l.a1.wrapping_add(1_i64)), l.v68, 24_i64]);
            let _ = (l.a1, l.v8);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = qmemcpy(&[l.ptr, l.v68, 24_i64]);
            l.v69 = l.a1;
            return Some(if ((l.a4 as i64) == 0_i64) { 6 } else { 25 });
        }
        6 => {
            let _ = ((l.v68.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v68.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v17 = (0_i64 as i128);
            l.v18 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v19 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.v19 != 0_i64) { 7 } else { 12 });
        }
        7 => {
            l.v20 = (l.a2.wrapping_add(8_i64));
            l.v12 = ((l.v20.wrapping_add((l.v19.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v12 as i64) > 32_i64) || ({ let _ = ({ l.v11 = 4294968832_i64; (l.v11 as i64) }); (!(_bittest64(&[l.v11, (l.v12 as i64)]) != 0_i64)) })) { 8 } else { 11 });
        }
        8 => {
            return Some(if (l.a2 == l.v19) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_1c1e70(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v20 = (l.a2.wrapping_add(8_i64));
            return Some(10);
        }
        10 => {
            let _ = ((l.v20.wrapping_add(0_i64)), 32_i64);
            let _ = ((l.a2.wrapping_add(16_i64)), l.v19);
            return Some(11);
        }
        11 => {
            return Some(13);
        }
        12 => {
            l.v19 = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if ((l.v18 as i64) > (l.a2.wrapping_sub(l.v19))) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v19 = (l.a2.wrapping_add(16_i64));
            return Some(19);
        }
        15 => {
            return Some(if ((l.v18 as i64) == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(20);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add((l.a2.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (0_i64, [((l.v17 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(20);
        }
        20 => {
            let _ = ((l.a2.wrapping_add(16_i64)), ((l.v18 as i64).wrapping_add(l.v19)));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(72_i64))]); 0_i64 });
            return Some(if ((l.v17 as i64) == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(29);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(27);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = ((l.v68.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v68.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v9 = (0_i64.wrapping_add(1_i64));
            l.v10 = (0_i64.wrapping_add(0_i64));
            let _ = sub_e57020(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), l.v9);
            return Some(if (l.v10 != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = free(&[({ let _ = (0_i64, [((l.v17 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v21 = (l.a3.wrapping_add(96_i64));
            l.v22 = (l.a3.wrapping_add(104_i64));
            l.v73 = l.a3;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 30 } else { 31 });
        }
        30 => {
            l.v23 = __readfsqword(&[4294967272_i64]);
            l.v24 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(32);
        }
        31 => {
            l.v23 = sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v24 = ((l.v66 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v66 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(32);
        }
        32 => {
            l.v25 = l.v23;
            let _ = __writefsqword(&[4294967272_i64, (l.v23.wrapping_add(1_i64))]);
            l.v26 = (l.a2.wrapping_add(120_i64));
            return Some(if (l.v26 == (l.a2.wrapping_add(104_i64))) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_1c2360(&[(0_i64.wrapping_add(104_i64)), 0_i64]);
            return Some(34);
        }
        34 => {
            l.v27 = (l.a2.wrapping_add(112_i64));
            l.v28 = (48_i64.wrapping_mul(l.v26));
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add(l.v28)), 0_i64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(32_i64)))), l.v25);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(40_i64)))), (l.v24 as i64));
            l.v29 = (l.v26.wrapping_add(1_i64));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v29);
            return Some(if (l.v22 == 0_i64) { 35 } else { 40 });
        }
        35 => {
            l.v33 = -1_i64;
            return Some(if (l.v29 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(56);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(52);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xe54950 | source=crates/kr-script/src/ks/emit.rs:1151 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e54950_part1(l: &mut LocalsE54950, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fbf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e54950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e57020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v30 = (120_i64.wrapping_mul(l.v22));
            l.v31 = (l.v22.wrapping_sub(1_i64));
            return Some(41);
        }
        41 => {
            return Some(if true { 42 } else { 49 });
        }
        42 => {
            l.v32 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.a2.wrapping_add(354_i64)), (l.v32 as i64));
            let _ = sub_e42460(&[0_i64, l.a2, 0_i64]);
            l.v33 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(49);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v21 = (l.v21 as i64).wrapping_add(120_i64);
            l.v30 = (l.v30 as i64).wrapping_sub(120_i64);
            return Some(if (l.v30 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            l.v33 = -1_i64;
            return Some(50);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(41);
        }
        49 => {
            let _ = qmemcpy(&[l.v68, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(50);
        }
        50 => {
            l.v29 = (l.a2.wrapping_add(120_i64));
            return Some(if (l.v29 != 0_i64) { 51 } else { 55 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v34 = (l.v29.wrapping_sub(1_i64));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v34);
            l.v35 = (l.a2.wrapping_add(112_i64));
            l.v36 = ((l.v35.wrapping_add(((48_i64.wrapping_mul(l.v34)).wrapping_add(16_i64)))) as i128);
            l.v37 = ((l.v35.wrapping_add(((48_i64.wrapping_mul(l.v34)).wrapping_add(32_i64)))) as i128);
            let _ = (0_i64, (l.v35.wrapping_add((48_i64.wrapping_mul(l.v34)))));
            l.v71 = ((l.v37 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v36 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_e3fbf0(&[0_i64, 0_i64]);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if (l.v33 != -1_i64) { 57 } else { 60 });
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v38 = l.v69;
            let _ = (l.v69, l.v33);
            let _ = qmemcpy(&[(l.v38.wrapping_add(1_i64)), l.v68, 24_i64]);
            return Some(100);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v39 = l.v73;
            l.v40 = (l.v73.wrapping_add(64_i64));
            return Some(if (l.v40 == -1_i64) { 61 } else { 70 });
        }
        61 => {
            l.v59 = (l.v73.wrapping_add(72_i64));
            l.v41 = l.v69;
            return Some(if ((l.a2.wrapping_add(96_i64)) == 0_i64) { 62 } else { 65 });
        }
        62 => {
            l.v60 = (l.v59.wrapping_add(4_i64));
            return Some(if (l.v59 == 0_i64) { 63 } else { 64 });
        }
        63 => {
            l.v60 = (l.v59.wrapping_add(88_i64));
            return Some(64);
        }
        64 => {
            let _ = sub_e40110(&[0_i64, 0_i64]);
            return Some(65);
        }
        65 => {
            let _ = sub_e54950(&[0_i64, l.a2, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 66 } else { 68 });
        }
        66 => {
            l.v61 = (0_i64 as i128);
            let _ = ((l.v41.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v41, (l.v61 as i64));
            return Some(100);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(72);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v41 = l.v69;
            return Some(if (l.v40 == -2_i64) { 71 } else { 74 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = (l.v41, -1_i64);
            return Some(100);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_e57020(&[0_i64, 0_i64, 0_i64]);
            l.v48 = (l.v39.wrapping_add(72_i64));
            l.v49 = (l.v39.wrapping_add(80_i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 75 } else { 76 });
        }
        75 => {
            l.v50 = __readfsqword(&[4294967272_i64]);
            l.v51 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(77);
        }
        76 => {
            l.v50 = sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v51 = ((l.v67 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v67 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(77);
        }
        77 => {
            l.v52 = l.v50;
            let _ = __writefsqword(&[4294967272_i64, (l.v50.wrapping_add(1_i64))]);
            l.v53 = (l.a2.wrapping_add(120_i64));
            return Some(if (l.v53 == (l.a2.wrapping_add(104_i64))) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_1c2360(&[(0_i64.wrapping_add(104_i64)), 0_i64]);
            return Some(79);
        }
        79 => {
            l.v54 = (l.a2.wrapping_add(112_i64));
            l.v55 = (48_i64.wrapping_mul(l.v53));
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v54.wrapping_add(l.v55)), 0_i64);
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(32_i64)))), l.v52);
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(40_i64)))), (l.v51 as i64));
            l.v56 = (l.v53.wrapping_add(1_i64));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v56);
            return Some(if (l.v49 != 0_i64) { 80 } else { 91 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xe54950 | source=crates/kr-script/src/ks/emit.rs:1151 | blocks=80..103
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e54950_part2(l: &mut LocalsE54950, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e3fbf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e42460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v57 = (120_i64.wrapping_mul(l.v49));
            l.v58 = (l.v49.wrapping_sub(1_i64));
            return Some(81);
        }
        81 => {
            return Some(if true { 82 } else { 89 });
        }
        82 => {
            l.v32 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.a2.wrapping_add(354_i64)), (l.v32 as i64));
            let _ = sub_e42460(&[0_i64, l.a2, 0_i64]);
            l.v33 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(89);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v48 = (l.v48 as i64).wrapping_add(120_i64);
            l.v57 = (l.v57 as i64).wrapping_sub(120_i64);
            return Some(if (l.v57 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            l.v33 = -1_i64;
            return Some(90);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(81);
        }
        89 => {
            let _ = qmemcpy(&[l.v68, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(90);
        }
        90 => {
            l.v56 = (l.a2.wrapping_add(120_i64));
            return Some(92);
        }
        91 => {
            l.v33 = -1_i64;
            return Some(92);
        }
        92 => {
            return Some(if (l.v56 != 0_i64) { 93 } else { 96 });
        }
        93 => {
            l.v62 = (l.v56.wrapping_sub(1_i64));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v62);
            l.v63 = (l.a2.wrapping_add(112_i64));
            l.v64 = ((l.v63.wrapping_add(((48_i64.wrapping_mul(l.v62)).wrapping_add(16_i64)))) as i128);
            l.v65 = ((l.v63.wrapping_add(((48_i64.wrapping_mul(l.v62)).wrapping_add(32_i64)))) as i128);
            let _ = (0_i64, (l.v63.wrapping_add((48_i64.wrapping_mul(l.v62)))));
            l.v71 = ((l.v65 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v64 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = sub_e3fbf0(&[0_i64, 0_i64]);
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if (l.v33 != -1_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(58);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (l.v69, -1_i64);
            return Some(100);
        }
        100 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(102);
        }
        102 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe54950 | size=1481B | source=crates/kr-script/src/ks/emit.rs:1151
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:1151 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e54950(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i8) {
    let mut l = LocalsE54950 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0.0_f64,
        v16: 0.0_f64,
        v17: 0_i128,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: false,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v71: 0_i128,
        v73: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e54950_part0(&mut l, _pc),
            1 => sub_e54950_part1(&mut l, _pc),
            2 => sub_e54950_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=211 | chunks=6
#[allow(dead_code)]
struct LocalsE4D1B0 {
    a1: i64,
    a2: i64,
    a3: u32,
    a4: i64,
    a5: u32,
    a6: i32,
    dest: i64,
    ptr: i64,
    src: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i128,
    v16: i32,
    v17: u64,
    v18: i8,
    v19: i64,
    v20: i8,
    v21: i64,
    v22: bool,
    v23: i64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i128,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i8,
    v40: i64,
    v41: i8,
    v42: i128,
    v43: i8,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i32,
    v54: i128,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: f64,
    v66: i128,
    v67: i64,
    v69: i64,
    v7: i64,
    v70: i32,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: i64,
    v77: i128,
    v78: i64,
    v79: i64,
    v80: i64,
    v81: i128,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: i64,
    v87: i64,
    v88: i64,
    v89: i64,
}

// split-helper 1/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part0(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e41230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e47eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e481b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4c5d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4ecd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v7 = l.a4;
            return Some(if ((l.a3 as i64) == 6_i64) { 1 } else { 54 });
        }
        1 => {
            return Some(if (l.a4 == 3_i64) { 2 } else { 43 });
        }
        2 => {
            l.v12 = (l.dest.wrapping_add(1_i64));
            let _ = sub_e47eb0(&[l.dest]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != -1_i64) { 3 } else { 41 });
        }
        3 => {
            let _ = qmemcpy(&[l.v69, l.dest, 136_i64]);
            l.v13 = (l.v7.wrapping_add(3_i64));
            l.v14 = (l.v7.wrapping_add(4_i64));
            let _ = sub_e4ecd0(&[0_i64, (0_i64.wrapping_add(347_i64)), (0_i64.wrapping_add(355_i64)), (0_i64.wrapping_add(12_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v83 as i64) == 1_i64) { 4 } else { 8 });
        }
        4 => {
            l.v15 = (l.v84 as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v84.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v15 as i64));
            let _ = (l.a1, -1_i64);
            return Some(5);
        }
        5 => {
            l.v35 = l.v69;
            return Some(6);
        }
        6 => {
            let _ = sub_e481b0(&[0_i64]);
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_e37020(&[0_i64]);
            return Some(if ((((((l.v69.wrapping_add(16_i64)) as u64) >> 16) as u8) as i64) == 0_i64) { 9 } else { 29 });
        }
        9 => {
            let _ = (l.v72, l.v69);
            let _ = ((l.v72.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.a2.wrapping_add(352_i64)) == 0_i64) { 10 } else { 18 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.v69.wrapping_add(12_i64)) < 0_i64) { 12 } else { 17 });
        }
        12 => {
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = sub_e4c5d0(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v72, l.v69);
            let _ = ((l.v72.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v72.wrapping_add(16_i64)), l.ptr);
            let _ = ((l.v72.wrapping_add(24_i64)), 0_i64);
            l.v44 = l.v89;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(21);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v45 = (l.ptr.wrapping_add(1_i64));
            return Some(27);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = sub_e41230(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v72);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v44 = l.v88;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v72 == 0_i64) { 20 } else { 26 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v44.wrapping_add(2_i64)));
            let _ = (l.a1, l.v44);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -2_i64);
            let _ = ((l.a1.wrapping_add(96_i64)), -9223372036854775808_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(130_i64)), 1_i64);
            return Some(if ((l.v67.wrapping_add(0_i64)) == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(5);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v34 = (l.v67.wrapping_add(1_i64));
            return Some(195);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v45 = (l.v72.wrapping_add(8_i64));
            return Some(27);
        }
        27 => {
            let _ = free(&[0_i64]);
            return Some(21);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v17 = ((l.v69.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v69.wrapping_add(2_i64)) == 0_i64) { 30 } else { 36 });
        }
        30 => {
            l.v30 = (0_i64.wrapping_add(1_i64));
            return Some(31);
        }
        31 => {
            let _ = ((l.v67.wrapping_add(0_i64)), (l.v69.wrapping_add(2_i64)));
            let _ = ((l.v67.wrapping_add(1_i64)), l.v30);
            let _ = ((l.v67.wrapping_add(2_i64)), (l.v69.wrapping_add(2_i64)));
            return Some(if ((l.a2.wrapping_add(352_i64)) != 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(19);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(11);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.src = (l.v69.wrapping_add(1_i64));
            l.v29 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v29 != 0_i64) { 37 } else { 39 });
        }
        37 => {
            l.v30 = l.v29;
            let _ = memcpy(&[0_i64, l.src, (0_i64.wrapping_add(2_i64))]);
            return Some(31);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(208);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part1(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e47eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e48230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e52f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(172);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v17 = ((l.v85.wrapping_add(1_i64)) as u64);
            let _ = sub_e48230(&[0_i64, l.a2, 0_i64]);
            return Some(if ((l.v85.wrapping_add(0_i64)) == -1_i64) { 44 } else { 46 });
        }
        44 => {
            l.v27 = ((l.v85.wrapping_add(1_i64)) as i128);
            l.v28 = ((l.v85.wrapping_add(3_i64)) as i128);
            return Some(173);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = qmemcpy(&[l.v69, l.v85, 136_i64]);
            l.v25 = malloc(&[0_i64]);
            return Some(if (l.v25 != 0_i64) { 47 } else { 52 });
        }
        47 => {
            l.v26 = l.v25;
            let _ = qmemcpy(&[l.v25, ("object property".as_ptr() as i64), 15_i64]);
            let _ = ((l.v67.wrapping_add(0_i64)), (0_i64.wrapping_add(6_i64)));
            let _ = ((l.v67.wrapping_add(1_i64)), l.v25);
            let _ = ((l.v67.wrapping_add(2_i64)), (0_i64.wrapping_add(6_i64)));
            let _ = sub_e40a30(&[0_i64, (0_i64.wrapping_add(12_i64))]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            l.v33 = (l.v72 as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v72.wrapping_add(16_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v33 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(50);
        }
        50 => {
            l.v34 = l.v26;
            return Some(195);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(207);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.src = (((((l.src as i64) >> 32) << 32) | (((l.a6 as i64) as u32) as i64)));
            return Some(if ((((l.a3 as i64) & 14_i64) != 2_i64) || ((l.a4 != 5_i64) || ((l.a4.wrapping_add(1_i64)) != (l.a3 as i64)))) { 55 } else { 163 });
        }
        55 => {
            l.v20 = ((l.a3 as i64) as i8);
            let _ = sub_e47eb0(&[0_i64]);
            let _ = (l.ptr, (l.v69.wrapping_add(1_i64)));
            l.v66 = ((l.v69.wrapping_add(3_i64)) as i128);
            return Some(if ((l.v69.wrapping_add(0_i64)) == -1_i64) { 56 } else { 58 });
        }
        56 => {
            l.v27 = (l.ptr as i128);
            l.v28 = ((l.v66 as i64) as i128);
            return Some(173);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v77 = ((l.v69.wrapping_add(15_i64)) as i128);
            let _ = qmemcpy(&[l.v76, (l.v69.wrapping_add(11_i64)), 0_i64]);
            l.v75 = ((l.v69.wrapping_add(9_i64)) as i128);
            let _ = (l.v74, (l.v69.wrapping_add(7_i64)));
            let _ = (l.v73, (l.v69.wrapping_add(5_i64)));
            let _ = ((l.v72.wrapping_add(8_i64)), l.ptr);
            let _ = ((l.v72.wrapping_add(24_i64)), (l.v66 as i64));
            let _ = (l.v72, (l.v69.wrapping_add(0_i64)));
            return Some(match (l.v20 as i64) {
                0_i64 => 60, /* unrecovered variant at 0xe4d1b0 */
                1_i64 => 67, /* unrecovered variant at 0xe4d1b0 */
                2_i64 => 72, /* unrecovered variant at 0xe4d1b0 */
                3_i64 => 77, /* unrecovered variant at 0xe4d1b0 */
                4_i64 => 83, /* unrecovered variant at 0xe4d1b0 */
                5_i64 => 101, /* unrecovered variant at 0xe4d1b0 */
                7_i64 => 111, /* unrecovered variant at 0xe4d1b0 */
                8_i64 => 112, /* unrecovered variant at 0xe4d1b0 */
                _ => 162, /* unrecovered default arm at 0xe4d1b0 */
            });
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if ((l.v77 as i64) == 0_i64) { 61 } else { 65 });
        }
        61 => {
            l.v21 = -9223372036854775808_i64;
            return Some(if ((l.v76.wrapping_add(1_i64)) == -9223372036854775808_i64) { 62 } else { 64 });
        }
        62 => {
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            l.v40 = 0_i64;
            return Some(137);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v21 = -9223372036854775808_i64;
            return Some(138);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = sub_e52f60(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v69.wrapping_add(0_i64)) != -1_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(81);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v21 = -9223372036854775807_i64;
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            l.v40 = 0_i64;
            return Some(137);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = sub_e52f60(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v69.wrapping_add(0_i64)) != -1_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(81);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v21 = -9223372036854775807_i64;
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            l.v40 = 0_i64;
            return Some(137);
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = sub_e52f60(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v69.wrapping_add(0_i64)) == -1_i64) { 78 } else { 80 });
        }
        78 => {
            l.v21 = -9223372036854775807_i64;
            let _ = qmemcpy(&[l.v71, l.v72, 0_i64]);
            return Some(135);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part2(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4cb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4eac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e53060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v42 = (l.v69 as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v69.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v42 as i64));
            let _ = (l.a1, -1_i64);
            l.v35 = l.v72;
            return Some(6);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v21 = -9223372036854775807_i64;
            return Some(if (((l.v77 as i64) != 0_i64) || (((l.v76.wrapping_add(1_i64)) == -9223372036854775804_i64) || ({ let _ = ({ let _ = (l.v69.wrapping_add(0_i64)); -9223372036854775806_i64 }); ({ let _ = ({ let _ = (((l.v69.wrapping_add(3_i64)) as u32) as i64); 0_i64 }); ({ let _ = ({ l.v17 = (sub_e46b00(&[(0_i64.wrapping_add(1_i64)), 0_i64]) as u64); (l.v17 as i64) }); ({ let _ = sub_e37020(&[0_i64]); ((l.v17 as i64) != 0_i64) }) }) }) }))) { 84 } else { 91 });
        }
        84 => {
            return Some(if (((l.a2.wrapping_add(352_i64)) == 0_i64) || (((l.v77 as i64) == 0_i64) && ({ let _ = ({ let _ = (l.v69.wrapping_add(0_i64)); -9223372036854775806_i64 }); ({ let _ = ({ let _ = (((l.v69.wrapping_add(3_i64)) as u32) as i64); 0_i64 }); ({ let _ = ({ l.v39 = (sub_e53060(&[(0_i64.wrapping_add(1_i64)), 0_i64]) as i8); (l.v39 as i64) }); ({ let _ = sub_e37020(&[0_i64]); ((l.v39 as i64) == 0_i64) }) }) }) }))) { 85 } else { 87 });
        }
        85 => {
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            l.v40 = 0_i64;
            return Some(137);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = sub_e4cb10(&[0_i64, 0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v69);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v69.wrapping_add(0_i64)) != 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(89);
        }
        89 => {
            let _ = ((l.a1.wrapping_add(16_i64)), l.v82);
            let _ = (l.a1, (l.v81 as i64));
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -2_i64);
            let _ = ((l.a1.wrapping_add(96_i64)), -9223372036854775807_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(130_i64)), 0_i64);
            l.v35 = l.v72;
            return Some(6);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v50 = malloc(&[0_i64]);
            return Some(if (l.v50 == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(207);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v51 = l.v50;
            let _ = ((l.v50.wrapping_add(2_i64)), 114_i64);
            let _ = (l.v50, 29811_i64);
            l.v52 = malloc(&[0_i64]);
            l.v53 = (l.src as i32);
            return Some(if (l.v52 != 0_i64) { 95 } else { 99 });
        }
        95 => {
            let _ = ((l.v52.wrapping_add(4_i64)), 121_i64);
            let _ = (l.v52, 1634890337_i64);
            let _ = ((l.v69.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(1_i64)), l.v51);
            let _ = ((l.v69.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(4_i64)), l.v52);
            let _ = ((l.v69.wrapping_add(5_i64)), 0_i64);
            let _ = sub_e40a30(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v54 = (l.ptr as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v66 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v54 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if ((l.v67.wrapping_add(0_i64)) != 0_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(97);
        }
        97 => {
            let _ = sub_e4eac0(&[0_i64]);
            l.v35 = l.v72;
            return Some(6);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(209);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = ((l.v69.wrapping_add(0_i64)), -9223372036854775805_i64);
            let _ = ((((l.v69.wrapping_add(3_i64)) as u32) as i64), 0_i64);
            l.v17 = (l.v69 as u64);
            l.v43 = (sub_e46b00(&[(0_i64.wrapping_add(1_i64)), 0_i64]) as i8);
            let _ = sub_e37020(&[0_i64]);
            return Some(if ((l.v43 as i64) != 0_i64) { 102 } else { 104 });
        }
        102 => {
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = ((l.v69.wrapping_add(0_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v21 = -9223372036854775808_i64;
            return Some(138);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v46 = malloc(&[0_i64]);
            return Some(if (l.v46 == 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(207);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v47 = l.v46;
            let _ = ((l.v46.wrapping_add(2_i64)), 106_i64);
            let _ = (l.v46, 25199_i64);
            let _ = ((l.v67.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v67.wrapping_add(1_i64)), l.v46);
            let _ = ((l.v67.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = sub_e40a30(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v48 = (l.v69 as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v69.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v48 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(109);
        }
        109 => {
            let _ = free(&[0_i64]);
            l.v35 = l.v72;
            return Some(6);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = ((l.v69.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((((l.v69.wrapping_add(3_i64)) as u32) as i64), 0_i64);
            let _ = ((l.v69.wrapping_add(4_i64)), -9223372036854775807_i64);
            let _ = ((((l.v69.wrapping_add(7_i64)) as u32) as i64), 0_i64);
            l.v21 = -9223372036854775806_i64;
            let _ = ((l.v69.wrapping_add(8_i64)), -9223372036854775806_i64);
            let _ = ((((l.v69.wrapping_add(11_i64)) as u32) as i64), 0_i64);
            let _ = ((l.v69.wrapping_add(12_i64)), -9223372036854775805_i64);
            let _ = ((((l.v69.wrapping_add(15_i64)) as u32) as i64), 0_i64);
            let _ = ((l.v69.wrapping_add(16_i64)), -9223372036854775804_i64);
            l.v70 = (0_i64 as i32);
            return Some(if ((sub_e46b00(&[(0_i64.wrapping_add(1_i64)), 0_i64]) == 0_i64) && ((sub_e46b00(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(4_i64))]) == 0_i64) && ((sub_e46b00(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(8_i64))]) == 0_i64) && ((sub_e46b00(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(12_i64))]) == 0_i64) && (sub_e46b00(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(16_i64))]) == 0_i64))))) { 113 } else { 129 });
        }
        113 => {
            l.v55 = malloc(&[0_i64]);
            return Some(if (l.v55 == 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(210);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v17 = (l.v55 as u64);
            let _ = (l.v55, 1819242338_i64);
            l.v56 = malloc(&[0_i64]);
            return Some(if (l.v56 != 0_i64) { 117 } else { 127 });
        }
        117 => {
            l.v57 = l.v56;
            let _ = ((l.v56.wrapping_add(2_i64)), 109_i64);
            let _ = (l.v56, 30062_i64);
            l.v58 = malloc(&[0_i64]);
            return Some(if (l.v58 != 0_i64) { 118 } else { 126 });
        }
        118 => {
            let _ = ((l.v58.wrapping_add(2_i64)), 114_i64);
            l.v78 = l.v58;
            let _ = (l.v58, 29811_i64);
            l.v59 = malloc(&[0_i64]);
            return Some(if (l.v59 != 0_i64) { 119 } else { 125 });
        }
        119 => {
            l.v60 = l.v59;
            let _ = ((l.v59.wrapping_add(2_i64)), 106_i64);
            let _ = (l.v59, 25199_i64);
            l.v61 = malloc(&[0_i64]);
            return Some(if (l.v61 != 0_i64) { 120 } else { 124 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part3(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e45e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e53060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v62 = l.v61;
            let _ = ((l.v61.wrapping_add(2_i64)), 121_i64);
            let _ = (l.v61, 28257_i64);
            let _ = ((l.v69.wrapping_add(0_i64)), 0_i64);
            l.v79 = (l.v17 as i64);
            let _ = ((l.v69.wrapping_add(1_i64)), (l.v17 as i64));
            let _ = ((l.v69.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(4_i64)), l.v57);
            let _ = ((l.v69.wrapping_add(5_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(6_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(7_i64)), l.v78);
            let _ = ((l.v69.wrapping_add(8_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(9_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(10_i64)), l.v60);
            let _ = ((l.v69.wrapping_add(11_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(12_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v69.wrapping_add(13_i64)), l.v61);
            let _ = ((l.v69.wrapping_add(14_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = sub_e40a30(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v63 = (l.ptr as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v66 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v63 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if ((l.v67.wrapping_add(0_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(122);
        }
        122 => {
            let _ = free(&[0_i64]);
            let _ = free(&[0_i64]);
            let _ = free(&[0_i64]);
            let _ = free(&[0_i64]);
            let _ = free(&[0_i64]);
            l.v35 = l.v72;
            return Some(6);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(207);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v22 = ((if ((l.v20 as i64) == 7_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v20 as i64) == 7_i64) { 130 } else { 131 });
        }
        130 => {
            l.v21 = -9223372036854775807_i64;
            return Some(131);
        }
        131 => {
            l.v23 = 0_i64;
            return Some(if ((l.v22 as i64) != 0_i64) { 132 } else { 133 });
        }
        132 => {
            l.v23 = 0_i64;
            return Some(133);
        }
        133 => {
            let _ = ((l.v67.wrapping_add(0_i64)), l.v23);
            let _ = ((l.v67.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v21);
            let _ = (DWORD2(&[(l.v66 as i64)]), 0_i64);
            return Some(if (sub_e53060(&[(0_i64.wrapping_add(1_i64)), 0_i64]) != 0_i64) { 134 } else { 136 });
        }
        134 => {
            let _ = qmemcpy(&[l.v71, l.v72, 0_i64]);
            return Some(135);
        }
        135 => {
            l.v41 = (BYTE10(&[(l.v77 as i64)]) as i8);
            let _ = qmemcpy(&[l.a1, l.v71, 24_i64]);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -2_i64);
            let _ = ((l.a1.wrapping_add(96_i64)), l.v21);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(130_i64)), (l.v41 as i64));
            return Some(141);
        }
        136 => {
            let _ = sub_e45e10(&[(0_i64.wrapping_add(320_i64)), 0_i64, 0_i64]);
            let _ = ((l.v69.wrapping_add(0_i64)), l.v67);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(2_i64)), l.v72);
            let _ = ((l.v69.wrapping_add(3_i64)), 0_i64);
            l.v40 = 0_i64;
            return Some(137);
        }
        137 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(138);
        }
        138 => {
            let _ = qmemcpy(&[l.a1, l.v71, 24_i64]);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -2_i64);
            let _ = ((l.a1.wrapping_add(96_i64)), l.v21);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(130_i64)), 1_i64);
            return Some(if (l.v72 != 0_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = sub_e37020(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v73.wrapping_add(1_i64)) == -2_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(155);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if ((l.v73.wrapping_add(1_i64)) == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(153);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if ((l.v73.wrapping_add(1_i64)) == -1_i64) { 148 } else { 152 });
        }
        148 => {
            l.v49 = 2_i64;
            return Some(if ((l.v74.wrapping_add(0_i64)) == 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(155);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(160);
        }
        152 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(153);
        }
        153 => {
            l.v49 = 4_i64;
            return Some(if ((l.v75 as i64) == 0_i64) { 154 } else { 159 });
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(if ((l.v72.wrapping_add(24_i64)) > 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = free(&[(0_i64.wrapping_add(32_i64))]);
            return Some(157);
        }
        157 => {
            return None;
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

// split-helper 5/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part4(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e37100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e46b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e51850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e52d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[(0_i64.wrapping_add((l.v49.wrapping_add(1_i64))))]);
            return Some(155);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v12 = (l.v87.wrapping_add(1_i64));
            return Some(164);
        }
        164 => {
            l.v7 = (l.v7.wrapping_add(1_i64));
            l.v16 = (l.v7 as i32);
            return Some(if ((l.v16 as i64) == 13_i64) { 164 } else { 165 });
        }
        165 => {
            return Some(if (((l.v16 as i64).wrapping_sub(1_i64)) >= 3_i64) { 166 } else { 170 });
        }
        166 => {
            l.v31 = 0_i64;
            return Some(if ((l.a3 as i64) == 3_i64) { 167 } else { 168 });
        }
        167 => {
            l.v31 = 0_i64;
            return Some(168);
        }
        168 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v31);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v72, l.ptr);
            let _ = ((l.v72.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.a1.wrapping_add(8_i64)), l.v69, 24_i64]);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.a5 as i64));
            let _ = ((l.a1.wrapping_add(36_i64)), l.src);
            let _ = (l.a1, -1_i64);
            return None;
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v17 = ((l.a3 as i64) as u64);
            let _ = sub_e51850(&[0_i64]);
            return Some(if ((l.v87.wrapping_add(0_i64)) == -1_i64) { 171 } else { 175 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v27 = (l.v12 as i128);
            l.v28 = ((l.v12.wrapping_add(1_i64)) as i128);
            return Some(173);
        }
        173 => {
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v28 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v27 as i64));
            let _ = (l.a1, -1_i64);
            return None;
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = qmemcpy(&[l.v69, l.v87, 136_i64]);
            let _ = (l.v72, -9223372036854775807_i64);
            let _ = ((l.v72.wrapping_add(24_i64)), 0_i64);
            l.v18 = (sub_e46b00(&[(0_i64.wrapping_add(12_i64)), 0_i64]) as i8);
            let _ = sub_e37020(&[0_i64]);
            return Some(if ((l.v18 as i64) != 0_i64) { 176 } else { 203 });
        }
        176 => {
            let _ = sub_e37100(&[0_i64, 0_i64, 0_i64, 0_i64, (l.a5 as i64), 0_i64, 0_i64]);
            l.v19 = 0_i64;
            return Some(if ((l.v17 as i64) == 3_i64) { 177 } else { 178 });
        }
        177 => {
            l.v19 = 0_i64;
            return Some(178);
        }
        178 => {
            let _ = ((l.v80.wrapping_add(0_i64)), l.v19);
            let _ = ((l.v80.wrapping_add(1_i64)), 1_i64);
            return Some(if ((l.v69.wrapping_add(6_i64)) == -2_i64) { 179 } else { 180 });
        }
        179 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = (l.v72, -1_i64);
            let _ = ((l.v72.wrapping_add(8_i64)), l.ptr);
            let _ = ((l.v72.wrapping_add(24_i64)), (l.v66 as i64));
            return Some(184);
        }
        180 => {
            return Some(if ((l.v69.wrapping_add(6_i64)) == -1_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(9_i64))]);
            let _ = (l.v72, -1_i64);
            return Some(183);
        }
        182 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(7_i64)), (0_i64.wrapping_add(8_i64))]);
            let _ = sub_30da80(&[(0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v69);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v66 as i64), l.v80);
            let _ = (((l.v66 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v36 = (l.v67.wrapping_add(1_i64));
            l.v37 = (l.v67.wrapping_add(0_i64));
            let _ = sub_e52d60(&[0_i64, l.a2, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v37 != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = free(&[0_i64]);
            return Some(186);
        }
        186 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v71);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v66 as i64), l.v69);
            let _ = (((l.v66 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[l.a1, l.v67, 24_i64]);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -2_i64);
            let _ = ((l.a1.wrapping_add(96_i64)), -9223372036854775807_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(128_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(130_i64)), 1_i64);
            return Some(if ((l.v71.wrapping_add(0_i64)) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(188);
        }
        188 => {
            return Some(if (l.v72 != 0_i64) { 189 } else { 198 });
        }
        189 => {
            return Some(if (l.v72 == -1_i64) { 190 } else { 197 });
        }
        190 => {
            l.v38 = (l.v72.wrapping_add(16_i64));
            return Some(if ((l.v72.wrapping_add(8_i64)) == 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(5);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v34 = l.v38;
            return Some(195);
        }
        195 => {
            let _ = free(&[0_i64]);
            return Some(5);
        }
        196 => {
            return Some(197);
        }
        197 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(198);
        }
        198 => {
            l.v38 = (l.v72.wrapping_add(32_i64));
            return Some(if ((l.v72.wrapping_add(24_i64)) == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(5);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xe4d1b0 | source=crates/kr-script/src/ks/emit.rs:1737 | blocks=200..211
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e4d1b0_part5(l: &mut LocalsE4D1B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e40a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e40e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4e720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(194);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v32 = malloc(&[0_i64]);
            return Some(if (l.v32 != 0_i64) { 204 } else { 206 });
        }
        204 => {
            l.v26 = l.v32;
            let _ = ((l.v32.wrapping_add(2_i64)), 109_i64);
            let _ = (l.v32, 30062_i64);
            let _ = ((l.v67.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v67.wrapping_add(1_i64)), l.v32);
            let _ = ((l.v67.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = sub_e40a30(&[0_i64, (0_i64.wrapping_add(12_i64))]);
            let _ = sub_e40e30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(208);
        }
        208 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(209);
        }
        209 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(210);
        }
        210 => {
            l.v64 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_e4e720(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe4d1b0 | size=5479B | source=crates/kr-script/src/ks/emit.rs:1737
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e4d1b0(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i64, mut a5: u32, mut a6: i32) {
    let mut l = LocalsE4D1B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest: 0_i64,
        ptr: 0_i64,
        src: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i32,
        v17: 0_u64,
        v18: 0_i8,
        v19: 0_i64,
        v20: 0_i8,
        v21: 0_i64,
        v22: false,
        v23: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i8,
        v40: 0_i64,
        v41: 0_i8,
        v42: 0_i128,
        v43: 0_i8,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i128,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0.0_f64,
        v66: 0_i128,
        v67: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e4d1b0_part0(&mut l, _pc),
            1 => sub_e4d1b0_part1(&mut l, _pc),
            2 => sub_e4d1b0_part2(&mut l, _pc),
            3 => sub_e4d1b0_part3(&mut l, _pc),
            4 => sub_e4d1b0_part4(&mut l, _pc),
            5 => sub_e4d1b0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe501b0 | source=crates/kr-script/src/ks/emit.rs:1796 | blocks=70 | chunks=2
#[allow(dead_code)]
struct LocalsE501B0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: i32,
    v13: i32,
    v14: i32,
    v15: i32,
    v16: bool,
    v18: i64,
    v19: u64,
    v20: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v5: i64,
    v6: i8,
    v7: i8,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xe501b0 | source=crates/kr-script/src/ks/emit.rs:1796 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e501b0_part0(l: &mut LocalsE501B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = 1_i64;
            return Some(if (l.a3 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(61);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a2 != 40_i64) || ((l.a2.wrapping_add((l.a3.wrapping_sub(1_i64)))) != 41_i64)) { 4 } else { 13 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (l.a3 >= 0_i64) { 6 } else { 11 });
        }
        6 => {
            l.v22 = l.a1;
            l.v19 = (l.a3 as u64);
            l.v23 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v23 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(68);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v5 = l.v23;
            l.result = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.a1 = l.v22;
            return Some(62);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(13);
        }
        13 => {
            l.result = 0_i64;
            l.v6 = (0_i64 as i8);
            l.v7 = (0_i64 as i8);
            l.v8 = l.a2;
            l.v9 = 0_i64;
            return Some(14);
        }
        14 => {
            l.v10 = l.v9;
            l.v11 = l.v8;
            l.v12 = (l.v8 as i32);
            return Some(if (((l.v12 as i64) & 128_i64) != 0_i64) { 15 } else { 22 });
        }
        15 => {
            l.v13 = (((l.v12 as i64) & 31_i64) as i32);
            l.v14 = (((l.v8.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v12 as i64) <= 223_i64) { 16 } else { 17 });
        }
        16 => {
            l.v8 = (l.v8 as i64).wrapping_add(2_i64);
            l.v12 = (((l.v14 as i64) | ((l.v13 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(21);
        }
        17 => {
            l.v15 = ((((l.v14 as i64).wrapping_shl((6_i64 as u32))) | ((l.v8.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v12 as i64) < 240_i64) { 18 } else { 19 });
        }
        18 => {
            l.v8 = (l.v8 as i64).wrapping_add(3_i64);
            l.v12 = ((((l.v13 as i64).wrapping_shl((12_i64 as u32))) | (l.v15 as i64)) as i32);
            return Some(20);
        }
        19 => {
            l.v8 = (l.v8 as i64).wrapping_add(4_i64);
            l.v12 = (((((l.v12 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v15 as i64).wrapping_shl((6_i64 as u32))) | ((l.v11.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(23);
        }
        22 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            return Some(23);
        }
        23 => {
            l.v9 = (l.v8.wrapping_add((l.v10.wrapping_sub(l.v11))));
            return Some(if (((l.v6 as i64) & 1_i64) != 0_i64) { 24 } else { 36 });
        }
        24 => {
            l.v6 = (1_i64 as i8);
            return Some(if (((l.v7 as i64) & 1_i64) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(33);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.v12 as i64) == 34_i64) { 28 } else { 31 });
        }
        28 => {
            l.v7 = (0_i64 as i8);
            return Some(29);
        }
        29 => {
            l.v6 = (0_i64 as i8);
            return Some(14);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v12 as i64) != 92_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v7 = (0_i64 as i8);
            return Some(35);
        }
        34 => {
            l.v7 = (1_i64 as i8);
            l.v6 = (1_i64 as i8);
            return Some(35);
        }
        35 => {
            return Some(48);
        }
        36 => {
            return Some(if ((l.v12 as i64) != 34_i64) { 37 } else { 47 });
        }
        37 => {
            return Some(if ((l.v12 as i64) == 40_i64) { 38 } else { 39 });
        }
        38 => {
            l.result = (l.result.wrapping_add(1_i64));
            return Some(45);
        }
        39 => {
            return Some(if ((l.v12 as i64) == 41_i64) { 40 } else { 44 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xe501b0 | source=crates/kr-script/src/ks/emit.rs:1796 | blocks=40..70
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e501b0_part1(l: &mut LocalsE501B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e50420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.result = (l.result.wrapping_sub(1_i64));
            return Some(if ((l.result == 0_i64) && ((l.v10.wrapping_add(1_i64)) < l.a3)) { 41 } else { 43 });
        }
        41 => {
            return Some(5);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(29);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v6 = (1_i64 as i8);
            return Some(48);
        }
        48 => {
            return Some(if (l.v8 != (l.a2.wrapping_add(l.a3))) { 14 } else { 49 });
        }
        49 => {
            return Some(if (l.result != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(5);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (l.a3 == 1_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(54);
        }
        54 => {
            return Some(if ((l.a2.wrapping_add(1_i64)) <= -65_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_sub(1_i64)), 0_i64, 0_i64]);
            return Some(56);
        }
        56 => {
            l.v16 = ((if (l.a3 == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a3 = (l.a3 as i64).wrapping_sub(2_i64);
            return Some(if (l.a3 < 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(12);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 60 } else { 64 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v19 = (0_i64 as u64);
            return Some(62);
        }
        62 => {
            let _ = (l.a1, (l.v19 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v5);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v19 as i64));
            l._ret = l.result;
            return None;
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v18 = l.a1;
            l.v19 = (l.a3 as u64);
            l.v20 = malloc(&[0_i64]);
            return Some(if (l.v20 != 0_i64) { 65 } else { 67 });
        }
        65 => {
            l.v5 = l.v20;
            l.result = memcpy(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.a1 = l.v18;
            return Some(62);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v24 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            l._ret = sub_e50420(&[0_i64]);
            return None;
        }
        69 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe501b0 | size=616B | source=crates/kr-script/src/ks/emit.rs:1796
// attributed_module=kr_script::ks::emit | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/emit.rs:1796 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e501b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) -> i64 {
    let mut l = LocalsE501B0 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i32,
        v14: 0_i32,
        v15: 0_i32,
        v16: false,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v5: 0_i64,
        v6: 0_i8,
        v7: 0_i8,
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
            0 => sub_e501b0_part0(&mut l, _pc),
            1 => sub_e501b0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
