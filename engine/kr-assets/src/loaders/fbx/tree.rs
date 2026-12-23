// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/fbx/tree.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8fce60 | source=crates/kr-assets/src/loaders/fbx/tree.rs:211 | blocks=118 | chunks=3
#[allow(dead_code)]
struct Locals8FCE60 {
    a1: i64,
    a2: i64,
    a3: u64,
    v10: i64,
    v11: u64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: u64,
    v17: u8,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: f64,
    v22: i64,
    v23: i32,
    v24: i32,
    v25: i32,
    v26: u8,
    v27: bool,
    v28: i64,
    v29: u64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v4: i64,
    v6: i64,
    v7: u64,
    v8: u64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0x8fce60 | source=crates/kr-assets/src/loaders/fbx/tree.rs:211 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fce60_part0(l: &mut Locals8FCE60, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v3 = (l.a3 as i64);
            l.v4 = l.a2;
            l.v6 = (l.a2.wrapping_add(8_i64));
            l.v7 = (0_i64 as u64);
            return Some(1);
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 50 });
        }
        3 => {
            l.v8 = (((l.a3 as i64).wrapping_sub((l.v7 as i64))) as u64);
            l.v9 = (l.v4.wrapping_add((l.v7 as i64)));
            return Some(if (((l.a3 as i64).wrapping_sub((l.v7 as i64))) > 15_i64) { 4 } else { 33 });
        }
        4 => {
            l.v11 = ((((l.v9.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v9)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 5 } else { 15 });
        }
        5 => {
            l.v10 = 0_i64;
            return Some(6);
        }
        6 => {
            return Some(if ((l.v9.wrapping_add(l.v10)) != 0_i64) { 7 } else { 14 });
        }
        7 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 8 } else { 13 });
        }
        8 => {
            l.v12 = (((l.v8 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v11 as i64) <= ((l.v8 as i64).wrapping_sub(16_i64))) { 9 } else { 11 });
        }
        9 => {
            return Some(17);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(22);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(6);
        }
        14 => {
            return Some(32);
        }
        15 => {
            l.v12 = (((l.v8 as i64).wrapping_sub(16_i64)) as u64);
            l.v11 = (0_i64 as u64);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((((l.v6.wrapping_add(((l.v7 as i64).wrapping_add((l.v11 as i64))))) | (72340172838076672_i64.wrapping_sub((l.v6.wrapping_add(((l.v7 as i64).wrapping_add((l.v11 as i64)))))))) & (((l.v6.wrapping_add((((l.v7 as i64).wrapping_sub(8_i64)).wrapping_add((l.v11 as i64))))) | (72340172838076672_i64.wrapping_sub((l.v6.wrapping_add((((l.v7 as i64).wrapping_sub(8_i64)).wrapping_add((l.v11 as i64)))))))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v11 = ((l.v11 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v11 as i64) <= (l.v12 as i64)) { 16 } else { 21 });
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v8 as i64) == (l.v11 as i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(57);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v13 = (l.v9.wrapping_add((l.v11 as i64)));
            l.v14 = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if ((l.v13.wrapping_add(l.v14)) != 0_i64) { 27 } else { 31 });
        }
        27 => {
            return Some(if (((l.a3 as i64).wrapping_sub(((l.v11 as i64).wrapping_sub((l.v7 as i64))))) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(57);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(26);
        }
        31 => {
            l.v10 = ((l.v11 as i64).wrapping_add(l.v14));
            return Some(32);
        }
        32 => {
            return Some(43);
        }
        33 => {
            return Some(if ((l.a3 as i64) == (l.v7 as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(57);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v10 = 0_i64;
            return Some(37);
        }
        37 => {
            return Some(if ((l.v9.wrapping_add(l.v10)) != 0_i64) { 38 } else { 42 });
        }
        38 => {
            return Some(if ((l.v8 as i64) == 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(57);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x8fce60 | source=crates/kr-assets/src/loaders/fbx/tree.rs:211 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fce60_part1(l: &mut Locals8FCE60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(37);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v15 = ((l.v10.wrapping_add(((l.v7 as i64).wrapping_add(1_i64)))) as u64);
            l.v16 = (((l.v7 as i64).wrapping_add(l.v10)) as u64);
            return Some(if ((l.v16 as i64) < (l.a3 as i64)) { 44 } else { 46 });
        }
        44 => {
            return Some(50);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v7 = ((l.v15 as i64) as u64);
            return Some(if ((l.v15 as i64) > (l.a3 as i64)) { 47 } else { 49 });
        }
        47 => {
            return Some(57);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(2);
        }
        50 => {
            l.v17 = ((l.v4.wrapping_add((l.v16 as i64))) as u8);
            return Some(if ((l.v15 as i64) > (l.a3 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(54);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v7 = ((l.v15 as i64) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 1 } else { 54 });
        }
        54 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v3 = (l.v16 as i64);
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_351dc0(&[l.v39, l.v4, l.v3, 0_i64, 2_i64]);
            let _ = sub_4b67e0(&[l.v37, l.v39]);
            l.v22 = (((((l.v22 as i64) >> 8) << 8) | ((((l.v37.wrapping_add(0_i64)) & (if ((l.v38 as i64) != 0_i64) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            return Some(if (l.v22 == 1_i64) { 58 } else { 104 });
        }
        58 => {
            return Some(if ((l.v38 as i64) >= l.v3) { 59 } else { 63 });
        }
        59 => {
            return Some(if ((l.v38 as i64) != l.v3) { 60 } else { 62 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = sub_1726a0(&[l.v4, l.v3, 0_i64, (l.v38 as i64), 0_i64, (l.v21 as i64)]);
            return Some(62);
        }
        62 => {
            return Some(67);
        }
        63 => {
            return Some(if ((l.v4.wrapping_add((l.v38 as i64))) <= -65_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(61);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v22 = (l.v4.wrapping_add((l.v38 as i64)));
            l.v18 = l.v4;
            return Some(68);
        }
        68 => {
            return Some(if (l.v18 != l.v22) { 69 } else { 86 });
        }
        69 => {
            l.v20 = l.v18;
            return Some(if ((l.v20 & 128_i64) != 0_i64) { 70 } else { 77 });
        }
        70 => {
            l.v23 = ((l.v20 & 31_i64) as i32);
            l.v24 = (((l.v18.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if (l.v20 <= 223_i64) { 71 } else { 72 });
        }
        71 => {
            l.v18 = (l.v18 as i64).wrapping_add(2_i64);
            l.v20 = ((l.v24 as i64) | ((l.v23 as i64).wrapping_shl((6_i64 as u32))));
            return Some(76);
        }
        72 => {
            l.v25 = ((((l.v24 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if (l.v20 < 240_i64) { 73 } else { 74 });
        }
        73 => {
            l.v18 = (l.v18 as i64).wrapping_add(3_i64);
            l.v20 = (((l.v23 as i64).wrapping_shl((12_i64 as u32))) | (l.v25 as i64));
            return Some(75);
        }
        74 => {
            l.v26 = ((l.v18.wrapping_add(3_i64)) as u8);
            l.v18 = (l.v18 as i64).wrapping_add(4_i64);
            l.v20 = ((((l.v23 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v26 as i64) & 63_i64)));
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(78);
        }
        77 => {
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as i64;
            return Some(78);
        }
        78 => {
            l.v19 = (if (l.v20 >= 123_i64) { 1_i64 } else { 0_i64 });
            l.v27 = ((if ((l.v20.wrapping_sub(58_i64)) < 4294967286_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v20 >= 65_i64) { 79 } else { 80 });
        }
        79 => {
            l.v27 = ((if (l.v20 >= 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x8fce60 | source=crates/kr-assets/src/loaders/fbx/tree.rs:211 | blocks=80..118
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fce60_part2(l: &mut Locals8FCE60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8fd1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (l.v20 < 97_i64) { 81 } else { 82 });
        }
        81 => {
            l.v19 = (l.v27 as i64);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v20 != 95_i64) && (l.v19 != 0_i64)) { 83 } else { 85 });
        }
        83 => {
            return Some(105);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(68);
        }
        86 => {
            l.v29 = (((l.v38 as i64).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v38 as i64) != -2_i64) { 87 } else { 97 });
        }
        87 => {
            return Some(if (l.v3 <= (l.v29 as i64)) { 88 } else { 92 });
        }
        88 => {
            return Some(if (l.v3 != (l.v29 as i64)) { 89 } else { 91 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = sub_1726a0(&[l.v4, l.v3, (l.v29 as i64), l.v3, 0_i64, (l.v21 as i64)]);
            return Some(91);
        }
        91 => {
            return Some(96);
        }
        92 => {
            return Some(if ((l.v4.wrapping_add((l.v29 as i64))) < -64_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(90);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v4 = (l.v4 as i64).wrapping_add((l.v29 as i64));
            l.v3 = (l.v3 as i64).wrapping_sub((l.v29 as i64));
            return Some(if (l.v3 < 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = sub_16c9a0(&[l.v19, l.v20, l.v18]);
            return Some(100);
        }
        100 => {
            l.v28 = 1_i64;
            return Some(if (l.v3 == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(116);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(112);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (l.v3 < 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(99);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (l.v3 == 0_i64) { 109 } else { 111 });
        }
        109 => {
            l.v28 = 1_i64;
            l.v3 = 0_i64;
            return Some(116);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v30 = malloc(&[l.v3]);
            return Some(if (l.v30 == 0_i64) { 113 } else { 115 });
        }
        113 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            l.v22 = (((((l.v22 as i64) >> 8) << 8) | ((sub_8fd1c0(&[l.v33, l.v34, l.v31, l.v32, l.v35]) as u8) as i64)));
            l._ret = (l.v22 as i8);
            return None;
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v28 = l.v30;
            l.v22 = (((((l.v22 as i64) >> 8) << 8) | ((memcpy(&[l.v30, l.v4, l.v3]) as u8) as i64)));
            return Some(116);
        }
        116 => {
            let _ = (l.a1, l.v3);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v28);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v3);
            l._ret = (l.v22 as i8);
            return None;
        }
        117 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8fce60 | size=862B | source=crates/kr-assets/src/loaders/fbx/tree.rs:211
// attributed_module=kr_assets::loaders::fbx::tree | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/fbx/tree.rs:211 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8fce60(mut a1: i64, mut a2: i64, mut a3: u64) -> i8 {
    let mut l = Locals8FCE60 {
        a1,
        a2,
        a3,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u8,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0.0_f64,
        v22: 0_i64,
        v23: 0_i32,
        v24: 0_i32,
        v25: 0_i32,
        v26: 0_u8,
        v27: false,
        v28: 0_i64,
        v29: 0_u64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_i64,
        v6: 0_i64,
        v7: 0_u64,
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
            0 => sub_8fce60_part0(&mut l, _pc),
            1 => sub_8fce60_part1(&mut l, _pc),
            2 => sub_8fce60_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
