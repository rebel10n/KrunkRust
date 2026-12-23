// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/voice.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x7fdb60 | source=crates/kr-app/src/play/voice.rs:107 | blocks=126 | chunks=4
#[allow(dead_code)]
struct Locals7FDB60 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i32,
    a5: i8,
    i: i64,
    m128i_i8: i64,
    ptr: i64,
    si128: i128,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i64,
    v108: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i128,
    v20: i64,
    v21: f64,
    v22: u32,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i128,
    v29: i128,
    v30: i128,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v51: i128,
    v52: i64,
    v53: i64,
    v54: i128,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: u32,
    v62: u64,
    v64: i64,
    v65: i64,
    v66: i128,
    v67: i128,
    v69: u64,
    v70: i128,
    v72: i64,
    v73: i32,
    v74: i64,
    v75: u16,
    v78: i8,
    v79: u64,
    v80: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: f64,
    v87: i64,
    v88: i64,
    v89: u32,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/4 | addr=0x7fdb60 | source=crates/kr-app/src/play/voice.rs:107 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7fdb60_part0(l: &mut Locals7FDB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v9 = l.a1;
            l.v86 = (sub_b68380(&[l.a1]) as f64);
            l.v92 = 0_i64;
            l.v93 = 8_i64;
            l.v94 = 0_i64;
            l.v10 = (l.v9.wrapping_add(10476_i64));
            return Some(if (l.v10 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = ({ let _ = (0_i64, [(l.v9.wrapping_add(20994_i64))]); 0_i64 });
            l._ret = sub_873aa0(&[l.v9]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v96 = (((((l.v96 as i64) >> 32) << 32) | (((l.a4 as i64) as u32) as i64)));
            l.v85 = l.v9;
            l.v11 = (0_i64.wrapping_add(l.v9));
            l.v95 = l.v10;
            l.v12 = (48_i64.wrapping_mul(l.v10));
            l.v83 = 0_i64;
            l.v88 = (48_i64.wrapping_mul(l.v10));
            l.v13 = l.v11;
            return Some(4);
        }
        4 => {
            return Some(if (((l.v13.wrapping_add(16_i64)) != (l.a3 as i64)) || (bcmp(&[(l.v13.wrapping_add(8_i64)), l.a2, (l.a3 as i64)]) != 0_i64)) { 5 } else { 9 });
        }
        5 => {
            l.v13 = (l.v13 as i64).wrapping_add(48_i64);
            l.v12 = (l.v12 as i64).wrapping_sub(48_i64);
            return Some(if (l.v12 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            l.v22 = (2_i64 as u32);
            l.ptr = 0_i64;
            l.v91 = (0_i64 as u64);
            return Some(39);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(4);
        }
        9 => {
            l.v14 = (l.v13.wrapping_add(40_i64));
            return Some(if (l.v14 == 0_i64) { 10 } else { 13 });
        }
        10 => {
            l.ptr = 0_i64;
            l.v83 = 0_i64;
            l.v91 = (0_i64 as u64);
            return Some(11);
        }
        11 => {
            l.v22 = (2_i64 as u32);
            return Some(39);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.a5 as i64) == 0_i64) { 14 } else { 22 });
        }
        14 => {
            l.v23 = (l.v13.wrapping_add(32_i64));
            l.v17 = l.v23;
            l.v107 = (l.v23.wrapping_add(9_i64));
            l.v106 = ((l.v23.wrapping_add(7_i64)) as i128);
            l.v105 = ((l.v23.wrapping_add(5_i64)) as i128);
            l.v104 = ((l.v23.wrapping_add(3_i64)) as i128);
            l.v103 = ((l.v23.wrapping_add(1_i64)) as i128);
            let _ = memmove(&[l.v23, (l.v23.wrapping_add(10_i64)), ((80_i64.wrapping_mul(l.v14)).wrapping_sub(80_i64))]);
            l.v24 = (l.v14.wrapping_sub(1_i64));
            let _ = ((l.v13.wrapping_add(40_i64)), l.v24);
            return Some(if (l.v17 == 2_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_16cbb7(&[0_i64, l.v24, 0_i64]);
            return Some(16);
        }
        16 => {
            l.v102 = l.v107;
            l.v101 = ((l.v106 as i64) as i128);
            l.v100 = (_mm_load_si128(&[(l.v105 as i64)]) as i128);
            l.v99 = ((l.v104 as i64) as i128);
            l.v98 = ((l.v103 as i64) as i128);
            return Some(17);
        }
        17 => {
            let _ = sub_18ae00(&[l.v92, 0_i64, 1_i64, 8_i64, 80_i64]);
            l.v25 = l.v93;
            l.v26 = l.v94;
            l.v27 = (80_i64.wrapping_mul(l.v94));
            let _ = ((l.v93.wrapping_add(l.v27)), l.v17);
            let _ = ((l.v25.wrapping_add((l.v27.wrapping_add(72_i64)))), l.v102);
            l.v28 = ((l.v98 as i64) as i128);
            l.v29 = ((l.v99 as i64) as i128);
            l.v30 = (_mm_load_si128(&[(l.v100 as i64)]) as i128);
            let _ = ((l.v25.wrapping_add((l.v27.wrapping_add(56_i64)))), (l.v101 as i64));
            let _ = ((l.v25.wrapping_add((l.v27.wrapping_add(40_i64)))), (l.v30 as i64));
            let _ = ((l.v25.wrapping_add((l.v27.wrapping_add(24_i64)))), (l.v29 as i64));
            l.ptr = l.v25;
            let _ = ((l.v25.wrapping_add((l.v27.wrapping_add(8_i64)))), (l.v28 as i64));
            l.v31 = (l.v13.wrapping_add(40_i64));
            l.v94 = (l.v26.wrapping_add(1_i64));
            l.v83 = (l.v26.wrapping_add(1_i64));
            return Some(if (l.v31 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(27);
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
            l.v15 = (l.v14.wrapping_sub(1_i64));
            let _ = ((l.v13.wrapping_add(40_i64)), l.v15);
            l.v16 = (l.v13.wrapping_add(32_i64));
            l.v17 = (l.v16.wrapping_add((80_i64.wrapping_mul(l.v15))));
            l.v102 = (l.v16.wrapping_add(((80_i64.wrapping_mul(l.v15)).wrapping_add(72_i64))));
            l.v18 = ((l.v16.wrapping_add(((80_i64.wrapping_mul(l.v15)).wrapping_add(8_i64)))) as i128);
            l.v19 = ((l.v16.wrapping_add(((80_i64.wrapping_mul(l.v15)).wrapping_add(24_i64)))) as i128);
            l.v101 = ((l.v16.wrapping_add(((80_i64.wrapping_mul(l.v15)).wrapping_add(56_i64)))) as i128);
            l.v100 = (_mm_loadu_si128(&[(l.v16.wrapping_add(((80_i64.wrapping_mul(l.v15)).wrapping_add(40_i64))))]) as i128);
            l.v99 = ((l.v19 as i64) as i128);
            l.v98 = ((l.v18 as i64) as i128);
            return Some(if (l.v17 != 2_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(17);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.ptr = 0_i64;
            l.v94 = 0_i64;
            l.v83 = 0_i64;
            return Some(if (l.v15 == 0_i64) { 26 } else { 29 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v91 = (0_i64 as u64);
            return Some(11);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v20 = (l.v13.wrapping_add(32_i64));
            return Some(if ((l.v20.wrapping_add(76_i64)) != 1_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(27);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v21 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v20 == 1_i64) { 34 } else { 35 });
        }
        34 => {
            l.v21 = (((l.v20.wrapping_add(8_i64)).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(35);
        }
        35 => {
            let _ = ((l.v20.wrapping_add(16_i64)), 1_i64);
            let _ = ((l.v20.wrapping_add(24_i64)), ((l.v86 as i64).wrapping_add((l.v21 as i64))));
            l.v22 = (2_i64 as u32);
            return Some(if ((l.v20.wrapping_add(56_i64)) == 1_i64) { 36 } else { 37 });
        }
        36 => {
            l.v22 = ((l.v20.wrapping_add(64_i64)) as u32);
            l.v86 = ((((((l.v86 as i64) >> 32) << 32) | (((l.v20.wrapping_add(68_i64)) as u32) as i64))) as f64);
            l.v91 = (((l.v20.wrapping_add(60_i64)) | ((l.v20.wrapping_add(72_i64)).wrapping_shl((32_i64 as u32)))) as u64);
            return Some(38);
        }
        37 => {
            l.v91 = (0_i64 as u64);
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v32 = l.v88;
            l.v33 = l.v11;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x7fdb60 | source=crates/kr-app/src/play/voice.rs:107 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7fdb60_part1(l: &mut Locals7FDB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_876dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (((l.v33.wrapping_add(16_i64)) != (l.a3 as i64)) || (bcmp(&[(l.v33.wrapping_add(8_i64)), l.a2, (l.a3 as i64)]) != 0_i64)) { 41 } else { 45 });
        }
        41 => {
            l.v33 = (l.v33 as i64).wrapping_add(48_i64);
            l.v32 = (l.v32 as i64).wrapping_sub(48_i64);
            return Some(if (l.v32 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(50);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(40);
        }
        45 => {
            return Some(if ((l.v96 == 0_i64) && ((l.v33.wrapping_add(40_i64)) != 0_i64)) { 46 } else { 49 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v34 = l.v85;
            return Some(76);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v35 = 0_i64;
            l.v36 = 0_i64;
            return Some(51);
        }
        51 => {
            return Some(if (((l.v11.wrapping_add((l.v36.wrapping_add(16_i64)))) != (l.a3 as i64)) || (bcmp(&[(l.v11.wrapping_add((l.v36.wrapping_add(8_i64)))), l.a2, (l.a3 as i64)]) != 0_i64)) { 52 } else { 56 });
        }
        52 => {
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as i64;
            l.v36 = (l.v36 as i64).wrapping_add(48_i64);
            return Some(if (l.v88 == l.v36) { 53 } else { 55 });
        }
        53 => {
            return Some(47);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(51);
        }
        56 => {
            l.v89 = ((l.v22 as i64) as u32);
            l.v37 = (l.v11.wrapping_add((48_i64.wrapping_mul(l.v35))));
            l.v38 = l.v37;
            l.v39 = (l.v37.wrapping_add(1_i64));
            l.v96 = (l.v37.wrapping_add(3_i64));
            l.v40 = (l.v37.wrapping_add(4_i64));
            l.v41 = (l.v37.wrapping_add(5_i64));
            l.v42 = l.v95;
            let _ = memmove(&[l.v37, (l.v37.wrapping_add(6_i64)), (48_i64.wrapping_mul((l.v95.wrapping_add((!l.v35)))))]);
            l.v43 = (l.v42.wrapping_sub(1_i64));
            let _ = ((l.v85.wrapping_add(10476_i64)), l.v43);
            return Some(if (l.v38 == -1_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_16cbb7(&[l.v35, l.v43, 0_i64]);
            return Some(58);
        }
        58 => {
            return Some(if (l.v38 != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[l.v39]);
            return Some(60);
        }
        60 => {
            return Some(if (l.v41 != 0_i64) { 61 } else { 73 });
        }
        61 => {
            l.m128i_i8 = (l.v40.wrapping_add((5_i64.wrapping_mul(l.v41))));
            l.v45 = l.v40;
            return Some(62);
        }
        62 => {
            l.v46 = l.v45;
            l.v47 = ((l.v45.wrapping_add(2_i64)).wrapping_add(0_i64));
            l.v48 = ((l.v45.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v45 = (l.v45 as i64).wrapping_add(5_i64);
            return Some(if (((l.v46.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 63 } else { 66 });
        }
        63 => {
            return Some(if (l.v47 != 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = free(&[l.v48]);
            return Some(65);
        }
        65 => {
            return Some(71);
        }
        66 => {
            return Some(if ((l.v46.wrapping_add(0_i64)) != 2_i64) { 67 } else { 70 });
        }
        67 => {
            l.v49 = ((l.v46.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.si128 = (_mm_loadu_si128(&[l.v46]) as i128);
            l.v51 = ((l.v46.wrapping_add(3_i64)) as i128);
            l.v104 = ((l.v46.wrapping_add(4_i64)) as i128);
            l.v103 = ((l.v51 as i64) as i128);
            l.v52 = l.v83;
            return Some(if (l.v83 == l.v92) { 68 } else { 69 });
        }
        68 => {
            l.v97 = l.v49;
            l.v95 = l.v48;
            let _ = ((l.v108.wrapping_add(0_i64)), (l.si128 as i64));
            let _ = sub_18ae00(&[l.v92, l.v83, 1_i64, 8_i64, 80_i64]);
            l.si128 = (_mm_load_si128(&[l.v108]) as i128);
            l.v49 = l.v97;
            l.v48 = l.v95;
            l.ptr = l.v93;
            return Some(69);
        }
        69 => {
            l.v53 = (80_i64.wrapping_mul(l.v83));
            let _ = ((l.ptr.wrapping_add(l.v53)), (l.si128 as i64));
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(24_i64)))), l.v49);
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(32_i64)))), l.v47);
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(40_i64)))), l.v48);
            l.v54 = ((l.v104 as i64) as i128);
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(48_i64)))), (l.v103 as i64));
            let _ = ((l.ptr.wrapping_add((l.v53.wrapping_add(64_i64)))), (l.v54 as i64));
            l.v83 = (l.v83 as i64).wrapping_add(1_i64) as i64;
            l.v94 = (l.v52.wrapping_add(1_i64));
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if (l.v45 != l.m128i_i8) { 62 } else { 72 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (l.v96 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[l.v40]);
            return Some(75);
        }
        75 => {
            l.ptr = l.v93;
            l.v34 = l.v85;
            l.v22 = ((l.v89 as i64) as u32);
            return Some(76);
        }
        76 => {
            l.v55 = (((l.v86 as i64) as u32) as i64);
            let _ = ({ let _ = (0_i64, [(l.v34.wrapping_add(20994_i64))]); 0_i64 });
            l.v87 = l.v92;
            return Some(if ((l.v22 as i64) != 2_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_876dc0(&[l.v34, (l.v91 as i64), (l.v22 as i64), l.v55, _mm_cvtsi32_si128(&[((((l.v91 as i64) as u64) >> 32) as i64)])]);
            return Some(78);
        }
        78 => {
            l.v56 = l.ptr;
            l.v57 = (l.ptr.wrapping_add((80_i64.wrapping_mul(l.v83))));
            return Some(if (l.v83 != 0_i64) { 79 } else { 116 });
        }
        79 => {
            l.v90 = (l.v85.wrapping_add(10577_i64));
            l.v58 = l.ptr;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x7fdb60 | source=crates/kr-app/src/play/voice.rs:107 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7fdb60_part2(l: &mut Locals7FDB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v56 = (l.v58.wrapping_add(80_i64));
            return Some(if (l.v58 == 2_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(115);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v59 = (l.v58.wrapping_add(4_i64));
            l.v60 = (l.v58.wrapping_add(5_i64));
            return Some(if (((l.v58.wrapping_add(56_i64)) & 1_i64) != 0_i64) { 84 } else { 112 });
        }
        84 => {
            l.v84 = (l.v58.wrapping_add(6_i64));
            l.v61 = ((l.v58.wrapping_add(15_i64)) as u32);
            l.v62 = (sub_109d660(&[(0_i64.wrapping_add(l.v85)), (l.v85.wrapping_add(10488_i64)), (l.v61 as i64), l.v84]) as u64);
            l.v64 = (l.v85.wrapping_add(10483_i64));
            l.v65 = (0_i64.wrapping_add(l.v85));
            l.v66 = (_mm_cvtsi32_si128(&[((l.v62 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v67 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v66 as i64), (l.v66 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(85);
        }
        85 => {
            return Some(if true { 86 } else { 95 });
        }
        86 => {
            l.v69 = ((l.v65 & (l.v62 as i64)) as u64);
            l.v70 = (_mm_loadu_si128(&[(l.v64.wrapping_add((l.v69 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v70 as i64), (l.v67 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 88 } else { 90 });
        }
        87 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(85);
        }
        88 => {
            return Some(95);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v70 as i64), -1_i64])]) != 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(109);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v62 = ((l.i.wrapping_add(((l.v69 as i64).wrapping_add(16_i64)))) as u64);
            return Some(85);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if true { 97 } else { 104 });
        }
        97 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v65 & ((l.v69 as i64).wrapping_add(0_i64))));
            l.v72 = (l.v64.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v61 as i64) == (l.v72.wrapping_sub(32_i64))) { 98 } else { 100 });
        }
        98 => {
            return Some(104);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v73 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v73 = ((((((l.v73 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v73 as i64));
            return Some(if ((l.v73 as i64) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(91);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(96);
        }
        104 => {
            l.v74 = (l.v65 & (0_i64.wrapping_sub(16_i64)));
            let _ = _BitScanReverse(&[(l.v75 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v64.wrapping_add(l.v74))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v64.wrapping_add(0_i64))]), -1_i64])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v78 = (128_i64 as i8);
            return Some(if ((((l.v75 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = (0_i64.wrapping_add(10485_i64));
            l.v78 = (-1_i64 as i8);
            return Some(106);
        }
        106 => {
            let _ = ((l.v64.wrapping_add(0_i64)), (l.v78 as i64));
            let _ = ((l.v64.wrapping_add((l.v74.wrapping_add(16_i64)))), (l.v78 as i64));
            let _ = (((l.v85.wrapping_add(10486_i64)).wrapping_neg()).wrapping_neg());
            return Some(if (((l.v72.wrapping_sub(24_i64)).wrapping_sub(1_i64)) <= -3_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[(l.v72.wrapping_sub(16_i64))]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (l.v90 != -1_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = sub_9c8100(&[l.v90, l.v60, l.v84]);
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (l.v59 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[l.v60]);
            return Some(114);
        }
        114 => {
            l.v58 = l.v56;
            return Some(if (l.v56 != l.v57) { 80 } else { 115 });
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (l.v57 != l.v56) { 117 } else { 122 });
        }
        117 => {
            l.v79 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v57.wrapping_sub(l.v56)).wrapping_div(_d) } }) as u64);
            l.v80 = (l.v56.wrapping_add(40_i64));
            return Some(118);
        }
        118 => {
            return Some(if ((l.v80.wrapping_sub(1_i64)) != 0_i64) { 119 } else { 120 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x7fdb60 | source=crates/kr-app/src/play/voice.rs:107 | blocks=120..126
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7fdb60_part3(l: &mut Locals7FDB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v80 = (l.v80 as i64).wrapping_add(10_i64);
            l.v79 = (l.v79 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v79 as i64) != 0_i64) { 118 } else { 121 });
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v9 = l.v85;
            return Some(if (l.v87 != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[l.ptr]);
            return Some(124);
        }
        124 => {
            l._ret = sub_873aa0(&[l.v9]);
            return None;
        }
        125 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7fdb60 | size=2171B | source=crates/kr-app/src/play/voice.rs:107
// attributed_module=kr_app::play::voice | attr_crate=kr-app | attr_source=crates/kr-app/src/play/voice.rs:96 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_7fdb60(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i32, mut a5: i8) -> i64 {
    let mut l = Locals7FDB60 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        m128i_i8: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i128,
        v20: 0_i64,
        v21: 0.0_f64,
        v22: 0_u32,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i128,
        v29: 0_i128,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v51: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i128,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_u32,
        v62: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i128,
        v69: 0_u64,
        v70: 0_i128,
        v72: 0_i64,
        v73: 0_i32,
        v74: 0_i64,
        v75: 0_u16,
        v78: 0_i8,
        v79: 0_u64,
        v80: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0.0_f64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u32,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7fdb60_part0(&mut l, _pc),
            1 => sub_7fdb60_part1(&mut l, _pc),
            2 => sub_7fdb60_part2(&mut l, _pc),
            3 => sub_7fdb60_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x873d60 | source=crates/kr-app/src/play/voice.rs:250 | blocks=68 | chunks=2
#[allow(dead_code)]
struct Locals873D60 {
    a1: i64,
    a2: u32,
    a3: f64,
    a4: i64,
    a5: i64,
    i: i64,
    v10: i64,
    v11: i128,
    v12: i128,
    v14: u64,
    v15: i128,
    v17: i64,
    v18: u32,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: f64,
    v36: i64,
    v37: i64,
    v38: f64,
    v39: f64,
    v41: f64,
    v7: u64,
    v9: i64,
}

// split-helper 1/2 | addr=0x873d60 | source=crates/kr-app/src/play/voice.rs:250 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_873d60_part0(l: &mut Locals873D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            return Some(if ((l.a1.wrapping_add(10486_i64)) != 0_i64) { 1 } else { 67 });
        }
        1 => {
            l.v7 = (sub_109d660(&[(0_i64.wrapping_add(l.a1)), (l.a1.wrapping_add(10488_i64)), (l.a2 as i64), l.a5]) as u64);
            l.v9 = (l.a1.wrapping_add(10483_i64));
            l.v10 = (0_i64.wrapping_add(l.a1));
            l.v11 = (_mm_cvtsi32_si128(&[((l.v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v11 as i64), (l.v11 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            l.v14 = ((l.v10 & (l.v7 as i64)) as u64);
            l.v15 = (_mm_loadu_si128(&[(l.v9.wrapping_add((l.v14 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v15 as i64), (l.v12 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 5 } else { 7 });
        }
        4 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(2);
        }
        5 => {
            return Some(12);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v15 as i64), -1_i64])]) != 0_i64) { 9 } else { 11 });
        }
        9 => {
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v7 = ((l.i.wrapping_add(((l.v14 as i64).wrapping_add(16_i64)))) as u64);
            return Some(2);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 21 });
        }
        14 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v10 & ((l.v14 as i64).wrapping_add(0_i64))))));
            l.v17 = (l.v9.wrapping_sub(0_i64));
            return Some(if ((l.a2 as i64) == (l.v9.wrapping_sub((0_i64.wrapping_sub(32_i64))))) { 15 } else { 17 });
        }
        15 => {
            return Some(21);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v18 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v18 = ((((((l.v18 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v18 as i64));
            return Some(if ((l.v18 as i64) == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(8);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(13);
        }
        21 => {
            l.v19 = ((l.v17.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v19 as i64) != 0_i64) { 22 } else { 61 });
        }
        22 => {
            l.v20 = (l.v17.wrapping_sub(16_i64));
            l.v21 = malloc(&[(l.v17.wrapping_sub(8_i64))]);
            return Some(if (l.v21 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            let _ = sub_16c973(&[1_i64, (l.v19 as i64)]);
            return Some(59);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v22 = l.v21;
            let _ = memcpy(&[l.v21, l.v20, (l.v19 as i64)]);
            return Some(if (0_i64 == 0_i64) { 26 } else { 60 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v38 = (0_i64 as f64);
            l.v41 = (sub_b68380(&[0_i64]) as f64);
            l.v23 = (l.a1.wrapping_add(10476_i64));
            return Some(if (l.v23 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(47);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v39 = (((l.v38 as i64).wrapping_mul(((1.2_f64).to_bits() as i64))) as f64);
            l.v24 = (0_i64.wrapping_add(l.a1));
            l.v25 = (48_i64.wrapping_mul(l.v23));
            return Some(31);
        }
        31 => {
            return Some(if (((l.v24.wrapping_add(16_i64)) != (l.v19 as i64)) || (bcmp(&[(l.v24.wrapping_add(8_i64)), l.v22, (l.v19 as i64)]) != 0_i64)) { 32 } else { 36 });
        }
        32 => {
            l.v24 = (l.v24 as i64).wrapping_add(48_i64);
            l.v25 = (l.v25 as i64).wrapping_sub(48_i64);
            return Some(if (l.v25 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(47);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(31);
        }
        36 => {
            l.v26 = (l.v24.wrapping_add(40_i64));
            return Some(if (l.v26 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(47);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v27 = (l.v24.wrapping_add(32_i64));
            l.v28 = (80_i64.wrapping_mul(l.v26));
            l.v29 = (0_i64 as u64);
            l.v30 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x873d60 | source=crates/kr-app/src/play/voice.rs:250 | blocks=40..68
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_873d60_part1(l: &mut Locals873D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7fdb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_876dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (((l.v27.wrapping_add((l.v30.wrapping_add(56_i64)))) != 1_i64) || ((l.v27.wrapping_add((l.v30.wrapping_add(60_i64)))) != (l.a2 as i64))) { 41 } else { 45 });
        }
        41 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as u64;
            l.v30 = (l.v30 as i64).wrapping_add(80_i64);
            return Some(if (l.v28 == l.v30) { 42 } else { 44 });
        }
        42 => {
            return Some(47);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(40);
        }
        45 => {
            l.v31 = (80_i64.wrapping_mul((l.v29 as i64)));
            return Some(if (((l.v39 as i64) < (l.a3 as i64)) && ((l.v27.wrapping_add((l.v31.wrapping_add(77_i64)))) == 0_i64)) { 46 } else { 51 });
        }
        46 => {
            let _ = sub_7fdb60(&[l.a1, l.v22, (l.v19 as i64), 0_i64, 1_i64]);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[l.v22]);
            return Some(49);
        }
        49 => {
            return None;
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v32 = (l.v31.wrapping_add(l.v27));
            let _ = (l.v32, 1_i64);
            let _ = ((l.v32.wrapping_add(8_i64)), (l.a3 as i64));
            l.v33 = ((l.v24.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v29 as i64) < (l.v33 as i64)) { 52 } else { 58 });
        }
        52 => {
            let _ = (((l.v24.wrapping_add(32_i64)).wrapping_add((l.v31.wrapping_add(76_i64)))), 1_i64);
            return Some(if ((l.v29 as i64) == 0_i64) { 53 } else { 56 });
        }
        53 => {
            return Some(if ((l.v24.wrapping_add(40_i64)) == 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(55);
        }
        55 => {
            l.v34 = (l.v24.wrapping_add(32_i64));
            let _ = ((l.v35 as i64), (l.v34.wrapping_add(72_i64)));
            l.v36 = (l.v34.wrapping_add(64_i64));
            l.v37 = (l.v34.wrapping_add(68_i64));
            let _ = ((l.v34.wrapping_add(16_i64)), 1_i64);
            let _ = ((l.v34.wrapping_add(24_i64)), (((l.a3 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))).wrapping_add((l.v41 as i64))));
            let _ = sub_876dc0(&[l.a1, (l.a2 as i64), l.v36, l.v37, (l.v35 as i64)]);
            return Some(56);
        }
        56 => {
            return Some(47);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_172658(&[(l.v29 as i64), (l.v33 as i64), 0_i64]);
            return Some(60);
        }
        60 => {
            return Some(65);
        }
        61 => {
            l.v22 = (0_i64.wrapping_add(1_i64));
            return Some(if (0_i64 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(27);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(27);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x873d60 | size=823B | source=crates/kr-app/src/play/voice.rs:250
// attributed_module=kr_app::play::voice | attr_crate=kr-app | attr_source=crates/kr-app/src/play/voice.rs:250 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_873d60(mut a1: i64, mut a2: u32, mut a3: f64, mut a4: i64, mut a5: i64) {
    let mut l = Locals873D60 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        v10: 0_i64,
        v11: 0_i128,
        v12: 0_i128,
        v14: 0_u64,
        v15: 0_i128,
        v17: 0_i64,
        v18: 0_u32,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v41: 0.0_f64,
        v7: 0_u64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_873d60_part0(&mut l, _pc),
            1 => sub_873d60_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
