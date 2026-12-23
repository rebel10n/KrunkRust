// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/image.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x98c4b0 | source=crates/kr-assets/src/loaders/image.rs:97 | blocks=103 | chunks=3
#[allow(dead_code)]
struct Locals98C4B0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    i: i64,
    n: i64,
    ptr: i64,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i32,
    v13: i32,
    v14: i32,
    v15: i32,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: bool,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v41: i64,
    v42: u64,
    v43: u64,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: u64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i128,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i8,
    v61: i16,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0x98c4b0 | source=crates/kr-assets/src/loaders/image.rs:97 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98c4b0_part0(l: &mut Locals98C4B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_a6ea00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v7 = (l.a1.wrapping_add(16_i64));
            l.v8 = (l.v7.wrapping_add(l.v6));
            l.v9 = 0_i64;
            l.v10 = l.v6;
            return Some(1);
        }
        1 => {
            return Some(if (l.v10 != l.v8) { 2 } else { 27 });
        }
        2 => {
            l.v11 = l.v9;
            l.v12 = (l.v10 as i32);
            return Some(if (((l.v12 as i64) & 128_i64) != 0_i64) { 3 } else { 19 });
        }
        3 => {
            l.v13 = (((l.v12 as i64) & 31_i64) as i32);
            l.v14 = (((l.v10.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v12 as i64) <= 223_i64) { 4 } else { 8 });
        }
        4 => {
            l.a5 = (l.v10.wrapping_add(2_i64));
            l.v12 = (((l.v14 as i64) | ((l.v13 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(if ((l.v12 as i64) == 63_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(28);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(18);
        }
        8 => {
            l.v15 = ((((l.v14 as i64).wrapping_shl((6_i64 as u32))) | ((l.v10.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v12 as i64) < 240_i64) { 9 } else { 13 });
        }
        9 => {
            l.a5 = (l.v10.wrapping_add(3_i64));
            l.v12 = ((((l.v13 as i64).wrapping_shl((12_i64 as u32))) | (l.v15 as i64)) as i32);
            return Some(if ((l.v12 as i64) == 63_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(28);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(17);
        }
        13 => {
            l.a5 = (l.v10.wrapping_add(4_i64));
            l.v12 = (((((l.v12 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v15 as i64).wrapping_shl((6_i64 as u32))) | ((l.v10.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(if ((l.v12 as i64) == 63_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(28);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(23);
        }
        19 => {
            l.a5 = (l.v10.wrapping_add(1_i64));
            return Some(if ((l.v12 as i64) == 63_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(28);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v9 = (l.a5.wrapping_add((l.v11.wrapping_sub(l.v10))));
            l.v10 = l.a5;
            return Some(if ((l.v12 as i64) == 35_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(28);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(1);
        }
        27 => {
            l.v11 = l.v7;
            return Some(28);
        }
        28 => {
            l.v54 = 0_i64;
            l.v55 = l.v11;
            l.ptr = l.v6;
            l.v57 = (l.v11 as i128);
            l.v58 = l.v11;
            l.v59 = 197568495662_i64;
            l.v60 = (1_i64 as i8);
            l.v61 = (1_i64 as i16);
            l.v16 = sub_a6ea00(&[0_i64, 0_i64, 0_i64, 0_i64, l.a5]);
            l.v20 = l.v17;
            return Some(if (l.v16 == 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v20 = 0_i64;
            return Some(30);
        }
        30 => {
            l.v21 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v16 == 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v16 = (0_i64.wrapping_add(1_i64));
            return Some(32);
        }
        32 => {
            return Some(if (l.v20 < 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(34);
        }
        34 => {
            return Some(if (l.v20 != 0_i64) { 35 } else { 39 });
        }
        35 => {
            l.v22 = l.v17;
            l.v23 = l.v16;
            l.v24 = malloc(&[0_i64]);
            return Some(if (l.v24 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(88);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v21 = l.v24;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(40);
        }
        39 => {
            l.v22 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x98c4b0 | source=crates/kr-assets/src/loaders/image.rs:97 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98c4b0_part1(l: &mut Locals98C4B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_193750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1937a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_94d530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98caa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v25 = (l.a1.wrapping_add(32_i64));
            let _ = sub_94d530(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(40_i64))]); 0_i64 }), 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(56_i64))]); 0_i64 })]);
            l.v53 = l.v25;
            return Some(if (l.v54 != -1_i64) { 41 } else { 72 });
        }
        41 => {
            l.v47 = l.v54;
            l.v26 = l.v55;
            l.v27 = (l.ptr as u64);
            let _ = (l.n, (l.v57 as i64));
            return Some(if ((l.a1.wrapping_add(58_i64)) == 1_i64) { 42 } else { 67 });
        }
        42 => {
            return Some(if (0_i64 == 2_i64) { 43 } else { 47 });
        }
        43 => {
            return Some(if (l.ptr < 4_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(68);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(51);
        }
        47 => {
            l.v38 = l.v6;
            l.v39 = l.ptr;
            let _ = sub_193750(&[]);
            l.v27 = (l.v39 as u64);
            l.v6 = l.v38;
            return Some(if ((l.v27 as i64) < 4_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(68);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.i = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if (((l.v27 as i64) & -4_i64) != l.i) { 53 } else { 66 });
        }
        53 => {
            l.v41 = (l.v26.wrapping_add((l.i.wrapping_add(3_i64))));
            return Some(if (l.v41 != 255_i64) { 55 } else { 65 });
        }
        54 => {
            l.i = (l.i as i64).wrapping_add(4_i64);
            return Some(52);
        }
        55 => {
            l.v42 = ((l.v41.wrapping_shl((8_i64 as u32))) as u64);
            l.v43 = (((l.v42 as i64) | (l.v26.wrapping_add(l.i))) as u64);
            l.v44 = 0_i64;
            return Some(if ((l.v43 as i64) >= 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(63);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = ((l.v26.wrapping_add(l.i)), (0_i64.wrapping_add((l.v43 as i64))));
            l.v43 = (((l.v42 as i64) | (l.v26.wrapping_add((l.i.wrapping_add(1_i64))))) as u64);
            l.v44 = 0_i64;
            return Some(if ((l.v43 as i64) >= 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(63);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = ((l.v26.wrapping_add((l.i.wrapping_add(1_i64)))), (0_i64.wrapping_add((l.v43 as i64))));
            l.v45 = (((l.v26.wrapping_add((l.i.wrapping_add(2_i64)))) | (l.v42 as i64)) as u64);
            l.v44 = 0_i64;
            return Some(if ((l.v45 as i64) >= 0_i64) { 62 } else { 64 });
        }
        62 => {
            l.v43 = ((l.v45 as i64) as u64);
            return Some(63);
        }
        63 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            let _ = ((l.v26.wrapping_add((l.i.wrapping_add(2_i64)))), (0_i64.wrapping_add((l.v45 as i64))));
            return Some(65);
        }
        65 => {
            return Some(52);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v28 = l.v6;
            l.v29 = ((l.v27 as i64) as u64);
            l.v30 = malloc(&[0_i64]);
            return Some(if (l.v30 == 0_i64) { 69 } else { 70 });
        }
        69 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(70);
        }
        70 => {
            let _ = (l.v30, 1_i64);
            let _ = ((l.v30.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v30.wrapping_add(2_i64)), l.v47);
            let _ = ((l.v30.wrapping_add(3_i64)), l.v26);
            let _ = ((l.v30.wrapping_add(4_i64)), (l.v29 as i64));
            let _ = ((l.v30.wrapping_add(40_i64)), l.n);
            l.v50 = (l.v30 as u64);
            l.v49 = 0_i64;
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v31 = (l.a1.wrapping_add(48_i64));
            let _ = sub_98caa0(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            l.v6 = l.v28;
            return Some(94);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v32 = l.ptr;
            l.v48 = l.v55;
            return Some(if ((l.a1.wrapping_add(57_i64)) != 0_i64) { 73 } else { 86 });
        }
        73 => {
            l.v33 = (__OFSUB__(&[0_i64, 2_i64]) != 0_i64);
            return Some(if (0_i64 == 2_i64) { 74 } else { 78 });
        }
        74 => {
            l.v34 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v34 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v33 as i64)) | (if (l.v34 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 75 } else { 77 });
        }
        75 => {
            return Some(80);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(85);
        }
        78 => {
            let _ = sub_1937a0(&[]);
            l.v46 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v46 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v33 as i64)) | (if (l.v46 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 79 } else { 84 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x98c4b0 | source=crates/kr-assets/src/loaders/image.rs:97 | blocks=80..103
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_98c4b0_part2(l: &mut Locals98C4B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9008c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98caa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v50 = (0_i64 as u64);
            l.v49 = 0_i64;
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v31 = (l.a1.wrapping_add(48_i64));
            let _ = sub_98caa0(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(if (l.v48 != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[0_i64]);
            return Some(82);
        }
        82 => {
            return Some(94);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = BUG(&[]);
            return Some(86);
        }
        86 => {
            l.src = l.ptr;
            return Some(if ((l.v57 as i64) > 9223372036854775784_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(89);
        }
        89 => {
            l.v35 = ((((l.v57 as i64).wrapping_add(23_i64)) & 9223372036854775800_i64) as u64);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v57 as i64));
            l.v36 = malloc(&[0_i64]);
            return Some(if (l.v36 == 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(91);
        }
        91 => {
            l.v37 = l.v36;
            let _ = (l.v36, 1_i64);
            let _ = ((l.v36.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), l.src, (0_i64.wrapping_add(0_i64))]);
            return Some(if (l.v48 != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = free(&[0_i64]);
            return Some(93);
        }
        93 => {
            l.v49 = l.v37;
            l.v50 = ((l.n.wrapping_add(0_i64)) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v31 = (l.a1.wrapping_add(48_i64));
            let _ = sub_98caa0(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(94);
        }
        94 => {
            return Some(if (l.v22 != 0_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[0_i64]);
            return Some(96);
        }
        96 => {
            return Some(if (l.a1 != 0_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = free(&[0_i64]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.a1.wrapping_add(24_i64)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = free(&[0_i64]);
            return Some(100);
        }
        100 => {
            return Some(if (_InterlockedDecrement64(&[l.v31]) == 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_9008c0(&[0_i64]);
            return Some(102);
        }
        102 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x98c4b0 | size=1287B | source=crates/kr-assets/src/loaders/image.rs:97
// attributed_module=kr_assets::loaders::image | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/image.rs:97 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_98c4b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = Locals98C4B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i32,
        v14: 0_i32,
        v15: 0_i32,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: false,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i8,
        v61: 0_i16,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_98c4b0_part0(&mut l, _pc),
            1 => sub_98c4b0_part1(&mut l, _pc),
            2 => sub_98c4b0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
