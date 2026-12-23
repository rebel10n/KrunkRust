// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/manager.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x849550 | source=crates/kr-audio/src/manager.rs:539 | blocks=114 | chunks=3
#[allow(dead_code)]
struct Locals849550 {
    a1: i64,
    a2: i64,
    a3: i32,
    a4: i64,
    a5: f64,
    a6: i64,
    a7: i64,
    n: u64,
    ptr: i64,
    result: i64,
    s1: i64,
    s1a: f32,
    s1b: f64,
    si128: i128,
    v11: i64,
    v13: i64,
    v14: i64,
    v15: i128,
    v16: i64,
    v17: i64,
    v18: f64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v24: f64,
    v25: i64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: u64,
    v40: i128,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i32,
    v47: i64,
    v48: i64,
    v50: u32,
    v51: i64,
    v52: u8,
    v53: f64,
    v54: f32,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: f64,
    v59: f64,
    v60: i64,
    v61: i64,
    v62: i64,
    v66: i128,
    v67: f64,
    v73: i64,
    v74: u32,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v80: i64,
    v81: i64,
    v82: u64,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x849550 | source=crates/kr-audio/src/manager.rs:539 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_849550_part0(l: &mut Locals849550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18aac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            l.v83 = l.a2;
            l.result = (l.a1.wrapping_add(55576_i64));
            l.v11 = (l.a1.wrapping_add(55568_i64));
            return Some(if (((l.v11 != l.a2) || (l.result == 2_i64)) && ((0_i64.wrapping_add(l.a1)) != -1_i64)) { 1 } else { 112 });
        }
        1 => {
            l.v67 = ((l.a5 as i64) as f64);
            return Some(if (l.result == 2_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(8);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v84 = l.v11;
            l.v13 = (l.a1.wrapping_add(55584_i64));
            l.v14 = (l.a1.wrapping_add(55592_i64));
            l.v15 = ((l.a1.wrapping_add(55588_i64)) as i128);
            let _ = ((l.a1.wrapping_add(55584_i64)), 0_i64);
            return Some(if ((l.a4 == 1_i64) && ((l.v13 & 1_i64) != 0_i64)) { 5 } else { 101 });
        }
        5 => {
            l.v66 = ((l.v15 as i64) as i128);
            l.v16 = (l.a1.wrapping_add(84816_i64));
            l.v17 = (l.a1.wrapping_add(84824_i64));
            l.n = (l.v14 as u64);
            l.ptr = (l.a5 as i64);
            let _ = (((0_i64 as u32) as i64), 20_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v18 = ((sub_b68380(&[]).wrapping_add((l.v67 as i64))) as f64);
            l.v19 = (l.a1.wrapping_add(55512_i64));
            return Some(if (l.v19 == (l.a1.wrapping_add(55496_i64))) { 6 } else { 7 });
        }
        6 => {
            l.s1b = ((l.v18 as i64) as f64);
            let _ = sub_18aac0(&[(0_i64.wrapping_add(55496_i64))]);
            l.v18 = ((l.s1b as i64) as f64);
            return Some(7);
        }
        7 => {
            l.v20 = (l.a1.wrapping_add(55504_i64));
            l.v21 = (16_i64.wrapping_mul(l.v19));
            let _ = ((l.v20.wrapping_add(l.v21)), (l.v66 as i64));
            let _ = ((l.v20.wrapping_add((l.v21.wrapping_add(8_i64)))), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(55512_i64)), (l.v19.wrapping_add(1_i64)));
            return Some(8);
        }
        8 => {
            let _ = ((l.a1.wrapping_add(55568_i64)), l.a2);
            let _ = ((l.a1.wrapping_add(55576_i64)), (l.a3 as i64));
            l.v24 = (l.a2 as f64);
            return Some(if (0_i64 != 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v66 as i64), l.a2);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v24 = (l.a2 as f64);
            return Some(10);
        }
        10 => {
            let _ = (0_i64, 0_i64);
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.n = (0_i64 as u64);
            let _ = sub_a07480(&[0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            l.v28 = l.ptr;
            l.v29 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            return Some(50);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v66 = ((((((l.v66 as i64) >> 32) << 32) | (((l.a3 as i64) as u32) as i64))) as i128);
            l.v30 = ((l.n as i64) as u64);
            return Some(if (0_i64 == 1_i64) { 14 } else { 22 });
        }
        14 => {
            l.v25 = 0_i64;
            return Some(if ((l.n as i64) != (0_i64.wrapping_add(16_i64))) { 15 } else { 17 });
        }
        15 => {
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((l.v66 as i64) as u8) as i64))) as i32);
            return Some(50);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = (0_i64, 0_i64);
            l.v76 = 0_i64;
            l.s1 = l.ptr;
            l.v31 = (0_i64 as u64);
            return Some(if (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(0_i64.wrapping_add(8_i64))]); 0_i64 }), (l.n as i64)]) != 0_i64) { 18 } else { 21 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((l.v66 as i64) as u8) as i64))) as i32);
            return Some(49);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((l.v66 as i64) as u8) as i64))) as i32);
            l.v33 = l.v76;
            return Some(48);
        }
        22 => {
            let _ = (0_i64, 0_i64);
            l.v77 = l.a4;
            l.s1 = l.ptr;
            l.v32 = (sub_a15f70(&[0_i64, 0_i64, 0_i64, 0_i64]) as u64);
            l.v33 = 0_i64;
            l.v25 = 0_i64;
            l.v34 = 0_i64;
            l.v35 = (_mm_cvtsi32_si128(&[((l.v32 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v35 as i64), (l.v35 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v36 = 0_i64;
            l.v37 = (-1_i64 as i128);
            l.v38 = 0_i64;
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 32 });
        }
        24 => {
            l.v39 = ((l.v25 & (l.v32 as i64)) as u64);
            l.v40 = (_mm_loadu_si128(&[(l.v34.wrapping_add((l.v39 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v40 as i64), (l.si128 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(32);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v40 as i64), (l.v37 as i64)])]) != 0_i64) { 29 } else { 31 });
        }
        29 => {
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.a4 = l.v77;
            return Some(19);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v32 = ((l.v36.wrapping_add(((l.v39 as i64).wrapping_add(16_i64)))) as u64);
            l.v36 = (l.v36 as i64).wrapping_add(16_i64);
            return Some(23);
        }
        32 => {
            l.v80 = l.v25;
            l.v79 = l.v34;
            let _ = ((l.v86.wrapping_add(0_i64)), (l.si128 as i64));
            l.v78 = l.v36;
            l.v85 = ((l.v40 as i64) as i128);
            return Some(33);
        }
        33 => {
            return Some(if true { 34 } else { 45 });
        }
        34 => {
            l.v81 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v42 = (8_i64.wrapping_mul((l.v25 & ((l.v39 as i64).wrapping_add(0_i64)))));
            l.v31 = ((l.v34.wrapping_sub((l.v42.wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v31 as i64) >= (l.v29 as i64)) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v34.wrapping_sub((l.v42.wrapping_sub(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            return Some(if ((l.v30 as i64) == (l.v33.wrapping_add(((40_i64.wrapping_mul((l.v31 as i64))).wrapping_add(16_i64))))) { 37 } else { 41 });
        }
        37 => {
            l.v76 = l.v33;
            l.v43 = (l.v33.wrapping_add(((40_i64.wrapping_mul((l.v31 as i64))).wrapping_add(8_i64))));
            l.v44 = ((l.v30 as i64) as u64);
            l.v82 = ((l.v30 as i64) as u64);
            l.v45 = l.v38;
            l.v46 = (({ let _ = (0_i64, [l.s1, 0_i64, 0_i64]); 0_i64 }) as i32);
            l.v38 = l.v45;
            l.v30 = ((l.v82 as i64) as u64);
            l.v33 = l.v76;
            return Some(if ((l.v46 as i64) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(45);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x849550 | source=crates/kr-audio/src/manager.rs:539 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_849550_part1(l: &mut Locals849550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c55a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = (0_i64, (l.v81.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (l.v81 & (l.v81.wrapping_sub(1_i64))));
            l.v25 = l.v80;
            l.v34 = l.v79;
            l.si128 = (_mm_load_si128(&[l.v86]) as i128);
            l.v36 = l.v78;
            l.v37 = (-1_i64 as i128);
            l.v40 = (_mm_load_si128(&[(l.v85 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(28);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(33);
        }
        45 => {
            l.a4 = l.v77;
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((l.v66 as i64) as u8) as i64))) as i32);
            return Some(if ((l.v31 as i64) >= (l.v29 as i64)) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), (l.v33.wrapping_add(((40_i64.wrapping_mul((l.v31 as i64))).wrapping_add(32_i64)))));
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(49);
        }
        49 => {
            l.v28 = l.s1;
            let _ = (0_i64, 0_i64);
            return Some(50);
        }
        50 => {
            return Some(if (0_i64 != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = ((l.v66 as i64), ((l.si128 as i64).wrapping_add(0_i64)));
            let _ = free(&[0_i64]);
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), (l.v66 as i64));
            return Some(52);
        }
        52 => {
            return Some(if ((l.si128 as i64) == ((0.0_f64).to_bits() as i64)) { 53 } else { 95 });
        }
        53 => {
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), 1039516303_i64);
            return Some(if ((l.v31 as i64) != 0_i64) { 54 } else { 94 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v47 = ((l.si128 as i64).wrapping_add(0_i64));
            return Some(if (l.a4 != 0_i64) { 56 } else { 60 });
        }
        56 => {
            l.v47 = 981668463_i64;
            l.s1a = (((0.001_f64).to_bits() as i64) as f32);
            l.v66 = ((((((l.v66 as i64) >> 32) << 32) | ((((l.si128 as i64).wrapping_add(0_i64)) as u32) as i64))) as i128);
            return Some(if ((l.a3 as i64) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(62);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(84);
        }
        60 => {
            l.s1a = ((l.si128 as i64) as f32);
            l.v66 = ((((((l.v66 as i64) >> 32) << 32) | ((((l.si128 as i64).wrapping_add(0_i64)) as u32) as i64))) as i128);
            return Some(if ((l.a3 as i64) == 0_i64) { 61 } else { 83 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = (0_i64, l.v83);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v48 = l.ptr;
            let _ = (0_i64, 0_i64);
            let _ = sub_9c9ac0(&[0_i64, (0_i64.wrapping_add(l.a1)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[0_i64]);
            return Some(64);
        }
        64 => {
            return Some(if ((l.a4 != 1_i64) || ((l.v73 & 1_i64) == 0_i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(81);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v50 = ((l.v74 as i64) as u32);
            let _ = (0_i64, l.v83);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v51 = l.ptr;
            return Some(if ((sub_9c55a0(&[0_i64, (l.n as i64)]) & 1_i64) != 0_i64) { 68 } else { 74 });
        }
        68 => {
            l.v53 = ((l.v67 as i64) as f64);
            return Some(if ((l.v52 as i64) > 8_i64) { 69 } else { 70 });
        }
        69 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(70);
        }
        70 => {
            l.v54 = (((l.v66 as i64).wrapping_mul((l.a1.wrapping_add(((4_i64.wrapping_mul((l.v52 as i64))).wrapping_add(84992_i64)))))) as f32);
            return Some(if (0_i64 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(80);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(78);
        }
        74 => {
            l.v53 = ((l.v67 as i64) as f64);
            l.v54 = (((l.v66 as i64).wrapping_mul(((1.0_f64).to_bits() as i64))) as f32);
            return Some(if (0_i64 == 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(80);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = ((l.v66 as i64), (l.v54 as i64));
            let _ = free(&[0_i64]);
            l.v54 = ((((((l.v54 as i64) >> 32) << 32) | (((l.v66 as i64) as u32) as i64))) as f32);
            l.v53 = ((l.v67 as i64) as f64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x849550 | source=crates/kr-audio/src/manager.rs:539 | blocks=80..114
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_849550_part2(l: &mut Locals849550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_656280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v60 = (l.a1.wrapping_add(84816_i64));
            l.v61 = (l.a1.wrapping_add(84824_i64));
            l.n = (__PAIR64__(&[(((l.v54 as i64) as u32) as i64), (l.v50 as i64)]) as u64);
            l.ptr = (l.v53 as i64);
            let _ = (((0_i64 as u32) as i64), 20_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(81);
        }
        81 => {
            let _ = ((l.a1.wrapping_add(55592_i64)), (l.v74 as i64));
            l.result = l.v73;
            let _ = ((l.a1.wrapping_add(55584_i64)), l.v73);
            l._ret = l.result;
            return None;
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = sub_656280(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v55 = l.ptr;
            let _ = sub_9c9ac0(&[0_i64, (0_i64.wrapping_add(l.a1)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = free(&[0_i64]);
            return Some(86);
        }
        86 => {
            return Some(if ((l.a4 != 1_i64) || ((l.v73 & 1_i64) == 0_i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(81);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v50 = ((l.v74 as i64) as u32);
            let _ = sub_656280(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v51 = l.ptr;
            l.v53 = ((l.v67 as i64) as f64);
            l.v54 = (((l.v66 as i64).wrapping_mul((l.a1.wrapping_add(85016_i64)))) as f32);
            return Some(if (0_i64 == 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(80);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(79);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            let _ = ((l.si128 as i64), (l.si128 as i64));
            return Some(if ((l.v31 as i64) != 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(55);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), 1039516303_i64);
            return Some(55);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(if ((l.result & 1_i64) != 0_i64) { 102 } else { 106 });
        }
        102 => {
            let _ = sub_656280(&[0_i64, 0_i64, 0_i64, 0_i64, (l.a5 as i64), 0_i64]);
            l.v22 = l.ptr;
            let _ = sub_9c8470(&[(0_i64.wrapping_add(l.a1)), 0_i64, 0_i64, 0_i64]);
            return Some(if (0_i64 == 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(8);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(110);
        }
        106 => {
            let _ = (0_i64, l.v84);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v22 = l.ptr;
            let _ = (0_i64, 0_i64);
            let _ = sub_9c8470(&[(0_i64.wrapping_add(l.a1)), 0_i64, 0_i64, 0_i64]);
            return Some(if (0_i64 == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(8);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = free(&[0_i64]);
            return Some(8);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l._ret = l.result;
            return None;
        }
        113 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x849550 | size=1954B | source=crates/kr-audio/src/manager.rs:539
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_849550(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: i64, mut a5: f64, mut a6: i64, mut a7: i64) -> i64 {
    let mut l = Locals849550 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        n: 0_u64,
        ptr: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        s1a: 0.0_f32,
        s1b: 0.0_f64,
        si128: 0_i128,
        v11: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0.0_f64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v24: 0.0_f64,
        v25: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_i64,
        v48: 0_i64,
        v50: 0_u32,
        v51: 0_i64,
        v52: 0_u8,
        v53: 0.0_f64,
        v54: 0.0_f32,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v66: 0_i128,
        v67: 0.0_f64,
        v73: 0_i64,
        v74: 0_u32,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_849550_part0(&mut l, _pc),
            1 => sub_849550_part1(&mut l, _pc),
            2 => sub_849550_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x9c9ac0 | size=837B | source=crates/kr-audio/src/manager.rs:539
// attributed_module=kr_audio::manager | attr_crate=kr-audio | attr_source=crates/kr-audio/src/manager.rs:539 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9c9ac0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i8, mut a6: u8, mut a7: f32, mut a8: f32) -> i64 {
    let mut i: i64 = 0_i64;
    let mut v13: f32 = 0.0_f32;
    let mut v14: f32 = 0.0_f32;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i32 = 0_i32;
    let mut v18: u32 = 0_u32;
    let mut v19: bool = false;
    let mut v20: u64 = 0_u64;
    let mut v22: f32 = 0.0_f32;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v28: u64 = 0_u64;
    let mut v29: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: f32 = 0.0_f32;
    let mut v35: i8 = 0_i8;
    let mut v36: u8 = 0_u8;
    let mut v37: i128 = 0_i128;
    let mut v38: i32 = 0_i32;
    let mut v39: f32 = 0.0_f32;
    let mut v40: f32 = 0.0_f32;
    let mut v41: u32 = 0_u32;
    let mut v43: f32 = 0.0_f32;
    let mut v44: i8 = 0_i8;
    let mut v45: u8 = 0_u8;
    let mut v47: f32 = 0.0_f32;
    let mut v48: i64 = 0_i64;
    let mut v49: i8 = 0_i8;
    let mut v50: i8 = 0_i8;
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9c55a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c5c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c94d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v13 = (((1.0_f64).to_bits() as i64) as f32);
                v14 = (((1.0_f64).to_bits() as i64) as f32);
                _pc = if ((a7 as i64) != ((0.0_f64).to_bits() as i64)) { 1 } else { 2 };
            }
            1 => {
                v14 = ((a7 as i64) as f32);
                _pc = 2;
            }
            2 => {
                _pc = if ((a8 as i64) != ((0.0_f64).to_bits() as i64)) { 3 } else { 4 };
            }
            3 => {
                v13 = ((a8 as i64) as f32);
                _pc = 4;
            }
            4 => {
                let _ = ((v48.wrapping_add(0_i64)), 0_i64);
                v43 = ((v14 as i64) as f32);
                v47 = ((v13 as i64) as f32);
                let _ = sub_9c8560(&[0_i64, 0_i64, a3, (a4 as i64), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((a4 as i64) == 10_i64) { 5 } else { 10 };
            }
            5 => {
                v15 = 10_i64;
                _pc = if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 6 } else { 9 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v17 = (0_i64 as i32);
                _pc = 56;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 16;
            }
            10 => {
                v15 = (a4 as i64);
                _pc = if ((a4 as i64) == 9_i64) { 11 } else { 15 };
            }
            11 => {
                v15 = 9_i64;
                _pc = if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 7;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v44 = ((a5 as i64) as i8);
                v45 = ((a6 as i64) as u8);
                v16 = (a6 as i64);
                v17 = (0_i64 as i32);
                v18 = (sub_9c94d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as u32);
                _pc = if ((a2.wrapping_add(336_i64)) != 0_i64) { 17 } else { 55 };
            }
            17 => {
                v19 = ((if (((a2.wrapping_add(412_i64)) == ((0.0_f64).to_bits() as i64)) && ((v47 as i64) >= ((0.0_f64).to_bits() as i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
                v20 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
                v22 = ((v47 as i64) as f32);
                v23 = (a2.wrapping_add(312_i64));
                v24 = (a2.wrapping_add(320_i64));
                v25 = (_mm_cvtsi32_si128(&[((v20 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v26 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v25 as i64), (v25 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 18;
            }
            18 => {
                _pc = if true { 19 } else { 28 };
            }
            19 => {
                v28 = ((v24 & (v20 as i64)) as u64);
                v29 = (_mm_loadu_si128(&[(v23.wrapping_add((v28 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v29 as i64), (v26 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 21 } else { 23 };
            }
            20 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 18;
            }
            21 => {
                _pc = 28;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v29 as i64), -1_i64])]) != 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 7;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v20 = ((i.wrapping_add(((v28 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 18;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if true { 30 } else { 37 };
            }
            30 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v31 = (-104_i64.wrapping_mul((v24 & ((v28 as i64).wrapping_add(0_i64)))));
                _pc = if ((v18 as i64) == (v23.wrapping_add((v31.wrapping_sub(104_i64))))) { 31 } else { 33 };
            }
            31 => {
                _pc = 37;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 34 } else { 36 };
            }
            34 => {
                _pc = 24;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 29;
            }
            37 => {
                v17 = (0_i64 as i32);
                _pc = if (!((v19 as i64) != 0_i64)) { 38 } else { 54 };
            }
            38 => {
                v32 = (v31.wrapping_add(v23));
                _pc = if (((v44 as i64) == 0_i64) || ((v32.wrapping_sub(6_i64)) == 0_i64)) { 39 } else { 53 };
            }
            39 => {
                let _ = ((v32.wrapping_sub(6_i64)), 1_i64);
                let _ = ((v32.wrapping_sub(24_i64)), 1_i64);
                v33 = ((((v43 as i64) as u32) as i64) as i128);
                let _ = ((v32.wrapping_sub(20_i64)), (v43 as i64));
                _pc = if ((v45 as i64) != 0_i64) { 40 } else { 41 };
            }
            40 => {
                v34 = ((a2.wrapping_add(400_i64)) as f32);
                v35 = ((v44 as i64) as i8);
                _pc = 47;
            }
            41 => {
                _pc = if ((sub_9c55a0(&[0_i64, 0_i64]) & 1_i64) != 0_i64) { 42 } else { 45 };
            }
            42 => {
                v22 = ((v47 as i64) as f32);
                _pc = if ((v36 as i64) > 8_i64) { 43 } else { 44 };
            }
            43 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 44;
            }
            44 => {
                v34 = ((a2.wrapping_add(((4_i64.wrapping_mul((v36 as i64))).wrapping_add(376_i64)))) as f32);
                v35 = ((v44 as i64) as i8);
                _pc = 46;
            }
            45 => {
                v34 = (((1.0_f64).to_bits() as i64) as f32);
                v35 = ((v44 as i64) as i8);
                v22 = ((v47 as i64) as f32);
                _pc = 46;
            }
            46 => {
                v33 = ((((v43 as i64) as u32) as i64) as i128);
                _pc = 47;
            }
            47 => {
                let _ = (((v33 as i64).wrapping_add(0_i64)), (((v33 as i64).wrapping_add(0_i64)).wrapping_mul((v34 as i64))));
                let _ = (((v37 as i64).wrapping_add(0_i64)), 1065353216_i64);
                v38 = ((_mm_cvtsi128_si32(&[_mm_and_ps(&[_mm_cmple_ss(&[0_i64, (v33 as i64)]), _mm_cmple_ss(&[(v33 as i64), (v37 as i64)])])]) & 1_i64) as i32);
                _pc = if ((v22 as i64) < ((0.0_f64).to_bits() as i64)) { 48 } else { 49 };
            }
            48 => {
                v40 = (((v22 as i64).wrapping_neg()) as f32);
                _pc = 52;
            }
            49 => {
                v39 = ((a2.wrapping_add(412_i64)) as f32);
                _pc = if ((v39 as i64) == ((0.0_f64).to_bits() as i64)) { 50 } else { 51 };
            }
            50 => {
                v39 = (((1.0_f64).to_bits() as i64) as f32);
                _pc = 51;
            }
            51 => {
                v40 = (((v22 as i64).wrapping_mul((v39 as i64))) as f32);
                _pc = 52;
            }
            52 => {
                v41 = ((a2.wrapping_add(424_i64)) as u32);
                let _ = ((a2.wrapping_add(424_i64)), ((if ((v41 as i64) == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(((v41 as i64).wrapping_add(1_i64)))));
                let _ = ((v48.wrapping_add(0_i64)), (v38 as i64));
                let _ = ((v48.wrapping_add(1_i64)), ((v33 as i64).wrapping_add(0_i64)));
                let _ = ((v48.wrapping_add(2_i64)), 1_i64);
                let _ = ((v48.wrapping_add(3_i64)), (v40 as i64));
                v50 = ((v35 as i64) as i8);
                v49 = (-1_i64 as i8);
                let _ = sub_9c5c80(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = ((a1.wrapping_add(1_i64)), (v18 as i64));
                let _ = ((a1.wrapping_add(2_i64)), (v41 as i64));
                v17 = (1_i64 as i32);
                _pc = 53;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                _pc = 56;
            }
            56 => {
                let _ = (a1, (v17 as i64));
                return a1;
            }
            57 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x9c9e10 | source=crates/kr-audio/src/manager.rs:539 | blocks=111 | chunks=3
#[allow(dead_code)]
struct Locals9C9E10 {
    a1: i64,
    a10: f32,
    a11: f32,
    a12: f32,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: u32,
    a6: f32,
    a7: f32,
    a8: f32,
    a9: f32,
    i: i64,
    j: i64,
    n: u64,
    na: f32,
    result: i64,
    s1: i64,
    v16: f32,
    v17: f32,
    v18: i32,
    v19: u32,
    v20: i8,
    v21: u64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i128,
    v28: u64,
    v29: i128,
    v31: i64,
    v32: i8,
    v33: u32,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i32,
    v45: i128,
    v46: u64,
    v47: i128,
    v49: i32,
    v50: f32,
    v51: i8,
    v52: u8,
    v53: u64,
    v55: i64,
    v56: i64,
    v57: i128,
    v58: i128,
    v60: u64,
    v61: i128,
    v63: i64,
    v64: i64,
    v65: i32,
    v66: i32,
    v69: f32,
    v70: f32,
    v71: i32,
    v72: f32,
    v76: i8,
    v79: f32,
    v80: i32,
    v81: f32,
    v82: i32,
    v83: f32,
    v84: f32,
    v85: f32,
    v86: f32,
    v87: i32,
    v88: i32,
    v89: i32,
    v90: i8,
    v91: i32,
    v93: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x9c9e10 | source=crates/kr-audio/src/manager.rs:539 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9c9e10_part0(l: &mut Locals9C9E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_197940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c94d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v93 = l.a1;
            l.v16 = (((1.0_f64).to_bits() as i64) as f32);
            l.v17 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.a9 as i64) != ((0.0_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            l.v17 = ((l.a9 as i64) as f32);
            return Some(2);
        }
        2 => {
            l.v72 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.a10 as i64) != ((0.0_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v72 = ((l.a10 as i64) as f32);
            return Some(4);
        }
        4 => {
            l.v81 = ((l.a6 as i64) as f32);
            l.v82 = ((((l.a7 as i64) as u32) as i64) as i32);
            l.v83 = ((l.a8 as i64) as f32);
            l.v80 = (1_i64 as i32);
            return Some(if ((l.a11 as i64) == ((0.0_f64).to_bits() as i64)) { 5 } else { 6 });
        }
        5 => {
            l.a11 = (((25.0_f64).to_bits() as i64) as f32);
            return Some(6);
        }
        6 => {
            return Some(if ((l.a12 as i64) != ((0.0_f64).to_bits() as i64)) { 7 } else { 8 });
        }
        7 => {
            l.v16 = ((l.a12 as i64) as f32);
            return Some(8);
        }
        8 => {
            l.v69 = ((l.v17 as i64) as f32);
            l.v79 = ((l.a11 as i64) as f32);
            l.v71 = ((((l.v16 as i64) as u32) as i64) as i32);
            let _ = sub_9c8560(&[0_i64, 0_i64, l.a3, (l.a4 as i64), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = ((l.a2.wrapping_add(420_i64)) as i32);
            l.v19 = (sub_9c94d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as u32);
            l.v20 = (1_i64 as i8);
            return Some(if ((l.a2.wrapping_add(420_i64)) == (l.v18 as i64)) { 9 } else { 34 });
        }
        9 => {
            return Some(if ((l.a2.wrapping_add(336_i64)) != 0_i64) { 10 } else { 31 });
        }
        10 => {
            l.v21 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v23 = (l.a2.wrapping_add(312_i64));
            l.v24 = (l.a2.wrapping_add(320_i64));
            l.v25 = (_mm_cvtsi32_si128(&[((l.v21 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v26 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v25 as i64), (l.v25 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 21 });
        }
        12 => {
            l.v28 = ((l.v24 & (l.v21 as i64)) as u64);
            l.v29 = (_mm_loadu_si128(&[(l.v23.wrapping_add((l.v28 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v29 as i64), (l.v26 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 14 } else { 16 });
        }
        13 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(11);
        }
        14 => {
            return Some(21);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v29 as i64), -1_i64])]) != 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(32);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v21 = ((l.i.wrapping_add(((l.v28 as i64).wrapping_add(16_i64)))) as u64);
            return Some(11);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 30 });
        }
        23 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v31 = (-104_i64.wrapping_mul((l.v24 & ((l.v28 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v19 as i64) == (l.v23.wrapping_add((l.v31.wrapping_sub(104_i64))))) { 24 } else { 26 });
        }
        24 => {
            return Some(30);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(17);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(22);
        }
        30 => {
            l.v20 = ((l.v31.wrapping_add((l.v23.wrapping_sub(4_i64)))) as i8);
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v20 = (0_i64 as i8);
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v76 = ((l.v20 as i64) as i8);
            l.s1 = l.a3;
            l.n = ((l.a4 as i64) as u64);
            l.v32 = ((l.a5 as i64) as i8);
            l.v70 = (((l.v69 as i64).wrapping_mul((l.a2.wrapping_add(96_i64)))) as f32);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(416_i64))]); 0_i64 });
            l.v33 = ((l.a2.wrapping_add(424_i64)) as u32);
            let _ = ((l.a2.wrapping_add(424_i64)), ((if ((l.v33 as i64) == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(((l.v33 as i64).wrapping_add(1_i64)))));
            l.v36 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(248_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(256_i64))]); 0_i64 }), 0_i64]) as u64);
            return Some(if ((l.a2.wrapping_add(232_i64)) == 0_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_197940(&[(0_i64.wrapping_add(216_i64)), (0_i64.wrapping_add(248_i64))]);
            return Some(36);
        }
        36 => {
            l.v37 = (l.a2.wrapping_add(216_i64));
            l.v38 = (l.a2.wrapping_add(224_i64));
            l.v39 = (((l.v36 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v40 = (_mm_cvtsi32_si128(&[((l.v36 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v41 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v40 as i64), (l.v40 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v42 = 0_i64;
            l.v43 = 0_i64;
            l.v44 = ((l.v71 as i64) as i32);
            l.v45 = ((((l.v70 as i64) as u32) as i64) as i128);
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 61 });
        }
        38 => {
            l.v46 = ((l.v38 & (l.v36 as i64)) as u64);
            l.v47 = (_mm_loadu_si128(&[(l.v37.wrapping_add((l.v46 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v47 as i64), (l.v41 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(61);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x9c9e10 | source=crates/kr-audio/src/manager.rs:539 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9c9e10_part1(l: &mut Locals9C9E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9c55a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if (l.v42 != 1_i64) { 43 } else { 47 });
        }
        43 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v47 as i64)]));
            return Some(if (0_i64 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            l.v42 = 0_i64;
            return Some(60);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v38 & ((l.v46 as i64).wrapping_add(0_i64))));
            return Some(47);
        }
        47 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v47 as i64), -1_i64])]) != 0_i64) { 48 } else { 59 });
        }
        48 => {
            l.v51 = ((l.v37.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v51 as i64) >= 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v37])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v51 = ((l.v37.wrapping_add(0_i64)) as i8);
            return Some(50);
        }
        50 => {
            let _ = ((l.v37.wrapping_add(0_i64)), (l.v39 as i64));
            let _ = (((l.v37.wrapping_add(1_i64)).wrapping_add((l.v38 & (0_i64.wrapping_sub(16_i64))))), (l.v39 as i64));
            let _ = ((l.a2.wrapping_add(232_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.a2.wrapping_add(232_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v51 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            let _ = ((l.v37.wrapping_add(((-2_i64.wrapping_mul(0_i64)).wrapping_sub(2_i64)))), (l.v33 as i64));
            let _ = ((l.v37.wrapping_add(((-2_i64.wrapping_mul(0_i64)).wrapping_sub(1_i64)))), (l.v19 as i64));
            return Some(if ((l.v32 as i64) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(74);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v50 = ((l.a2.wrapping_add(400_i64)) as f32);
            return Some(if ((l.a2.wrapping_add(336_i64)) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(107);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(86);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v42 = 1_i64;
            return Some(60);
        }
        60 => {
            l.v36 = ((l.v43.wrapping_add(((l.v46 as i64).wrapping_add(16_i64)))) as u64);
            l.v43 = (l.v43 as i64).wrapping_add(16_i64);
            return Some(37);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if true { 63 } else { 70 });
        }
        63 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v38 & ((l.v46 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v33 as i64) == (l.v37.wrapping_add(((-2_i64.wrapping_mul(0_i64)).wrapping_sub(2_i64))))) { 64 } else { 66 });
        }
        64 => {
            return Some(70);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v49 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v49 = ((((((l.v49 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v49 as i64));
            return Some(if ((l.v49 as i64) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(42);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(62);
        }
        70 => {
            let _ = ((l.v37.wrapping_add(((-2_i64.wrapping_mul(0_i64)).wrapping_sub(1_i64)))), (l.v19 as i64));
            return Some(if ((l.v32 as i64) != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(54);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if ((sub_9c55a0(&[l.s1, (l.n as i64)]) & 1_i64) != 0_i64) { 75 } else { 81 });
        }
        75 => {
            l.v44 = ((l.v71 as i64) as i32);
            l.v45 = ((((l.v70 as i64) as u32) as i64) as i128);
            return Some(if ((l.v52 as i64) > 8_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(77);
        }
        77 => {
            l.v50 = ((l.a2.wrapping_add(((4_i64.wrapping_mul((l.v52 as i64))).wrapping_add(376_i64)))) as f32);
            return Some(if ((l.a2.wrapping_add(336_i64)) == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(107);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x9c9e10 | source=crates/kr-audio/src/manager.rs:539 | blocks=80..111
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9c9e10_part2(l: &mut Locals9C9E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c5c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(85);
        }
        81 => {
            l.v50 = (((1.0_f64).to_bits() as i64) as f32);
            l.v44 = ((l.v71 as i64) as i32);
            l.v45 = ((((l.v70 as i64) as u32) as i64) as i128);
            return Some(if ((l.a2.wrapping_add(336_i64)) == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(107);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.na = ((l.v50 as i64) as f32);
            l.v53 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v50 = ((l.na as i64) as f32);
            l.v45 = ((((l.v70 as i64) as u32) as i64) as i128);
            l.v44 = ((l.v71 as i64) as i32);
            l.v55 = (l.a2.wrapping_add(312_i64));
            l.v56 = (l.a2.wrapping_add(320_i64));
            l.v57 = (_mm_cvtsi32_si128(&[((l.v53 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v58 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v57 as i64), (l.v57 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(87);
        }
        87 => {
            return Some(if true { 88 } else { 97 });
        }
        88 => {
            l.v60 = ((l.v56 & (l.v53 as i64)) as u64);
            l.v61 = (_mm_loadu_si128(&[(l.v55.wrapping_add((l.v60 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v61 as i64), (l.v58 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 90 } else { 92 });
        }
        89 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(87);
        }
        90 => {
            return Some(97);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v61 as i64), -1_i64])]) != 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(107);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v53 = ((l.j.wrapping_add(((l.v60 as i64).wrapping_add(16_i64)))) as u64);
            return Some(87);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if true { 99 } else { 106 });
        }
        99 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v63 = (-104_i64.wrapping_mul((l.v56 & ((l.v60 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v19 as i64) == (l.v55.wrapping_add((l.v63.wrapping_sub(104_i64))))) { 100 } else { 102 });
        }
        100 => {
            return Some(106);
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(93);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(98);
        }
        106 => {
            l.v64 = (l.v63.wrapping_add(l.v55));
            let _ = ((l.v64.wrapping_sub(24_i64)), 1_i64);
            let _ = ((l.v64.wrapping_sub(20_i64)), (l.v70 as i64));
            return Some(107);
        }
        107 => {
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), (((l.v45 as i64).wrapping_add(0_i64)).wrapping_mul((l.v50 as i64))));
            l.v65 = ((_mm_cvtsi128_si32(&[_mm_and_ps(&[_mm_cmple_ss(&[0_i64, (l.v45 as i64)]), _mm_cmple_ss(&[(l.v45 as i64), 1065353216_i64])])]) & 1_i64) as i32);
            l.v66 = ((((l.v79 as i64) as u32) as i64) as i32);
            return Some(if ((l.v76 as i64) == 0_i64) { 108 } else { 109 });
        }
        108 => {
            l.v66 = (1065353216_i64 as i32);
            l.v44 = (1065353216_i64 as i32);
            return Some(109);
        }
        109 => {
            l.v80 = ((l.v65 as i64) as i32);
            l.v81 = (((l.v45 as i64).wrapping_add(0_i64)) as f32);
            l.v82 = (1_i64 as i32);
            l.v83 = ((l.v72 as i64) as f32);
            l.v84 = ((l.a6 as i64) as f32);
            l.v85 = ((l.a7 as i64) as f32);
            l.v86 = ((l.a8 as i64) as f32);
            l.v87 = ((l.v66 as i64) as i32);
            l.v88 = ((l.v44 as i64) as i32);
            l.v89 = (1176256512_i64 as i32);
            l.v90 = (0_i64 as i8);
            l.v91 = (0_i64 as i32);
            let _ = sub_9c5c80(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.result = l.v93;
            let _ = ((l.v93.wrapping_add(1_i64)), (l.v19 as i64));
            let _ = ((l.result.wrapping_add(2_i64)), (l.v33 as i64));
            let _ = (l.result, 1_i64);
            l._ret = l.result;
            return None;
        }
        110 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9c9e10 | size=1495B | source=crates/kr-audio/src/manager.rs:539
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9c9e10(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: u32, mut a6: f32, mut a7: f32, mut a8: f32, mut a9: f32, mut a10: f32, mut a11: f32, mut a12: f32) -> i64 {
    let mut l = Locals9C9E10 {
        a1,
        a10,
        a11,
        a12,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        i: 0_i64,
        j: 0_i64,
        n: 0_u64,
        na: 0.0_f32,
        result: 0_i64,
        s1: 0_i64,
        v16: 0.0_f32,
        v17: 0.0_f32,
        v18: 0_i32,
        v19: 0_u32,
        v20: 0_i8,
        v21: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i128,
        v28: 0_u64,
        v29: 0_i128,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_u32,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i128,
        v46: 0_u64,
        v47: 0_i128,
        v49: 0_i32,
        v50: 0.0_f32,
        v51: 0_i8,
        v52: 0_u8,
        v53: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v60: 0_u64,
        v61: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i32,
        v69: 0.0_f32,
        v70: 0.0_f32,
        v71: 0_i32,
        v72: 0.0_f32,
        v76: 0_i8,
        v79: 0.0_f32,
        v80: 0_i32,
        v81: 0.0_f32,
        v82: 0_i32,
        v83: 0.0_f32,
        v84: 0.0_f32,
        v85: 0.0_f32,
        v86: 0.0_f32,
        v87: 0_i32,
        v88: 0_i32,
        v89: 0_i32,
        v90: 0_i8,
        v91: 0_i32,
        v93: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9c9e10_part0(&mut l, _pc),
            1 => sub_9c9e10_part1(&mut l, _pc),
            2 => sub_9c9e10_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x9ca3f0 | source=crates/kr-audio/src/manager.rs:539 | blocks=109 | chunks=3
#[allow(dead_code)]
struct Locals9CA3F0 {
    a1: i64,
    a10: f32,
    a11: f32,
    a12: f32,
    a13: f32,
    a14: i8,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: u32,
    a6: i8,
    a7: f32,
    a8: f32,
    a9: f32,
    i: i64,
    j: i64,
    k: i64,
    v19: f32,
    v20: f32,
    v21: i32,
    v22: u32,
    v23: u32,
    v24: u64,
    v26: i64,
    v27: i64,
    v28: i128,
    v29: i128,
    v31: u64,
    v32: i128,
    v34: i64,
    v35: i32,
    v36: i128,
    v37: u64,
    v39: i64,
    v40: i64,
    v41: i128,
    v42: i128,
    v44: u64,
    v45: i128,
    v47: i64,
    v48: i64,
    v49: u32,
    v50: f32,
    v51: u8,
    v52: i32,
    v53: i8,
    v54: i8,
    v55: i32,
    v56: u64,
    v58: i64,
    v59: i64,
    v60: i128,
    v61: i128,
    v63: u64,
    v64: i128,
    v66: i64,
    v67: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: f32,
    v73: i32,
    v74: i8,
    v75: f32,
    v80: f32,
    v81: i8,
    v82: i32,
    v83: f32,
    v84: i32,
    v85: f32,
    v86: f32,
    v87: f32,
    v88: i32,
    v89: i32,
    v90: i32,
    v91: i32,
    v92: i8,
    v93: i32,
    _ret: i64,
}

// split-helper 1/3 | addr=0x9ca3f0 | source=crates/kr-audio/src/manager.rs:539 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9ca3f0_part0(l: &mut Locals9CA3F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c94d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v19 = (((1.0_f64).to_bits() as i64) as f32);
            l.v20 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.a10 as i64) != ((0.0_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            l.v20 = ((l.a10 as i64) as f32);
            return Some(2);
        }
        2 => {
            l.v75 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.a11 as i64) != ((0.0_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v75 = ((l.a11 as i64) as f32);
            return Some(4);
        }
        4 => {
            l.v83 = ((l.a7 as i64) as f32);
            l.v84 = ((((l.a8 as i64) as u32) as i64) as i32);
            l.v85 = ((l.a9 as i64) as f32);
            l.v82 = (1_i64 as i32);
            return Some(if ((l.a12 as i64) == ((0.0_f64).to_bits() as i64)) { 5 } else { 6 });
        }
        5 => {
            l.a12 = (((25.0_f64).to_bits() as i64) as f32);
            return Some(6);
        }
        6 => {
            return Some(if ((l.a13 as i64) != ((0.0_f64).to_bits() as i64)) { 7 } else { 8 });
        }
        7 => {
            l.v19 = ((l.a13 as i64) as f32);
            return Some(8);
        }
        8 => {
            l.v72 = ((l.v20 as i64) as f32);
            l.v80 = ((l.a12 as i64) as f32);
            l.v73 = ((((l.v19 as i64) as u32) as i64) as i32);
            let _ = sub_9c8560(&[0_i64, 0_i64, l.a3, (l.a4 as i64), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = ((l.a2.wrapping_add(420_i64)) as i32);
            l.v81 = ((l.a5 as i64) as i8);
            l.v22 = (sub_9c94d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as u32);
            l.v23 = ((l.v22 as i64) as u32);
            return Some(if ((l.a2.wrapping_add(420_i64)) == (l.v21 as i64)) { 9 } else { 33 });
        }
        9 => {
            return Some(if ((l.a2.wrapping_add(336_i64)) == 0_i64) { 10 } else { 12 });
        }
        10 => {
            l.v74 = (0_i64 as i8);
            l.v35 = ((l.v73 as i64) as i32);
            l.v36 = ((((l.v72 as i64) as u32) as i64) as i128);
            return Some(67);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v24 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v26 = (l.a2.wrapping_add(312_i64));
            l.v27 = (l.a2.wrapping_add(320_i64));
            l.v28 = (_mm_cvtsi32_si128(&[((l.v24 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v29 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v28 as i64), (l.v28 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 23 });
        }
        14 => {
            l.v31 = ((l.v27 & (l.v24 as i64)) as u64);
            l.v32 = (_mm_loadu_si128(&[(l.v26.wrapping_add((l.v31 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v32 as i64), (l.v29 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 16 } else { 18 });
        }
        15 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(13);
        }
        16 => {
            return Some(23);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v32 as i64), -1_i64])]) != 0_i64) { 20 } else { 22 });
        }
        20 => {
            l.v74 = (0_i64 as i8);
            return Some(38);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v24 = ((l.i.wrapping_add(((l.v31 as i64).wrapping_add(16_i64)))) as u64);
            return Some(13);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if true { 25 } else { 32 });
        }
        25 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v34 = (-104_i64.wrapping_mul((l.v27 & ((l.v31 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v23 as i64) == (l.v26.wrapping_add((l.v34.wrapping_sub(104_i64))))) { 26 } else { 28 });
        }
        26 => {
            return Some(32);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(19);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(24);
        }
        32 => {
            l.v74 = ((l.v34.wrapping_add((l.v26.wrapping_sub(4_i64)))) as i8);
            return Some(37);
        }
        33 => {
            l.v74 = (0_i64 as i8);
            l.v35 = ((l.v73 as i64) as i32);
            l.v36 = ((((l.v72 as i64) as u32) as i64) as i128);
            return Some(if ((l.a2.wrapping_add(336_i64)) == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(67);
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
            l.v37 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v36 = ((((l.v72 as i64) as u32) as i64) as i128);
            l.v35 = ((l.v73 as i64) as i32);
            l.v39 = (l.a2.wrapping_add(312_i64));
            l.v40 = (l.a2.wrapping_add(320_i64));
            l.v41 = (_mm_cvtsi32_si128(&[((l.v37 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v42 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v41 as i64), (l.v41 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 49 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x9ca3f0 | source=crates/kr-audio/src/manager.rs:539 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9ca3f0_part1(l: &mut Locals9CA3F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9c55a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v44 = ((l.v40 & (l.v37 as i64)) as u64);
            l.v45 = (_mm_loadu_si128(&[(l.v39.wrapping_add((l.v44 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v45 as i64), (l.v42 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        41 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(39);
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
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v45 as i64), -1_i64])]) != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(67);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v37 = ((l.j.wrapping_add(((l.v44 as i64).wrapping_add(16_i64)))) as u64);
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if true { 51 } else { 58 });
        }
        51 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v47 = (-104_i64.wrapping_mul((l.v40 & ((l.v44 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v23 as i64) == (l.v39.wrapping_add((l.v47.wrapping_sub(104_i64))))) { 52 } else { 54 });
        }
        52 => {
            return Some(58);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(45);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(50);
        }
        58 => {
            l.v48 = (l.v47.wrapping_add(l.v39));
            return Some(if (((l.v48.wrapping_sub(4_i64)) != 1_i64) && (((l.v48.wrapping_sub(3_i64)) == 0_i64) && ((l.v48.wrapping_sub(11_i64)) == 0_i64))) { 59 } else { 66 });
        }
        59 => {
            l.v69 = (l.v48.wrapping_sub(40_i64));
            l.v49 = ((l.v48.wrapping_sub(16_i64)) as u32);
            l.v70 = ((l.v48.wrapping_sub(32_i64)).wrapping_shl((6_i64 as u32)));
            return Some(60);
        }
        60 => {
            return Some(if (l.v70 != 0_i64) { 61 } else { 65 });
        }
        61 => {
            l.v71 = l.v69;
            l.v69 = (l.v69 as i64).wrapping_add(16_i64);
            l.v70 = (l.v70 as i64).wrapping_sub(64_i64);
            return Some(if ((l.v71 == (l.v49 as i64)) && ((l.v71.wrapping_add(2_i64)) <= 1_i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(103);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(60);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v49 = ((l.a2.wrapping_add(424_i64)) as u32);
            let _ = ((l.a2.wrapping_add(424_i64)), ((if ((l.v49 as i64) == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(((l.v49 as i64).wrapping_add(1_i64)))));
            return Some(if ((l.v81 as i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v50 = ((l.a2.wrapping_add(400_i64)) as f32);
            return Some(75);
        }
        69 => {
            return Some(if ((sub_9c55a0(&[0_i64, 0_i64]) & 1_i64) != 0_i64) { 70 } else { 73 });
        }
        70 => {
            l.v35 = ((l.v73 as i64) as i32);
            l.v36 = ((((l.v72 as i64) as u32) as i64) as i128);
            return Some(if ((l.v51 as i64) > 8_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(72);
        }
        72 => {
            l.v50 = ((l.a2.wrapping_add(((4_i64.wrapping_mul((l.v51 as i64))).wrapping_add(376_i64)))) as f32);
            return Some(74);
        }
        73 => {
            l.v50 = (((1.0_f64).to_bits() as i64) as f32);
            l.v35 = ((l.v73 as i64) as i32);
            l.v36 = ((((l.v72 as i64) as u32) as i64) as i128);
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), (((l.v36 as i64).wrapping_add(0_i64)).wrapping_mul((l.v50 as i64))));
            l.v52 = ((_mm_cvtsi128_si32(&[_mm_and_ps(&[_mm_cmple_ss(&[0_i64, (l.v36 as i64)]), _mm_cmple_ss(&[(l.v36 as i64), 1065353216_i64])])]) & 1_i64) as i32);
            l.v53 = (1_i64 as i8);
            return Some(if ((l.a6 as i64) != 1_i64) { 76 } else { 77 });
        }
        76 => {
            l.v53 = ((2_i64.wrapping_mul((if ((l.a6 as i64) == 2_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(77);
        }
        77 => {
            l.v54 = (0_i64 as i8);
            l.v55 = ((((l.v80 as i64) as u32) as i64) as i32);
            return Some(if ((l.v74 as i64) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v54 = ((l.v53 as i64) as i8);
            return Some(80);
        }
        79 => {
            l.v55 = (1065353216_i64 as i32);
            l.v35 = (1065353216_i64 as i32);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x9ca3f0 | source=crates/kr-audio/src/manager.rs:539 | blocks=80..109
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9ca3f0_part2(l: &mut Locals9CA3F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c5c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v82 = ((l.v52 as i64) as i32);
            l.v83 = (((l.v36 as i64).wrapping_add(0_i64)) as f32);
            l.v84 = (1_i64 as i32);
            l.v85 = ((l.v75 as i64) as f32);
            l.v86 = ((l.a7 as i64) as f32);
            l.v87 = ((l.a8 as i64) as f32);
            l.v88 = (_mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(((l.a9 as i64) as u32) as i64)])]) as i32);
            l.v89 = ((l.v55 as i64) as i32);
            l.v90 = ((l.v35 as i64) as i32);
            l.v91 = (1176256512_i64 as i32);
            l.v92 = ((l.v54 as i64) as i8);
            l.v93 = (16777216_i64 as i32);
            let _ = sub_9c5c80(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.a2.wrapping_add(336_i64)) != 0_i64) { 81 } else { 102 });
        }
        81 => {
            l.v56 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(344_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(352_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v58 = (l.a2.wrapping_add(312_i64));
            l.v59 = (l.a2.wrapping_add(320_i64));
            l.v60 = (_mm_cvtsi32_si128(&[((l.v56 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v61 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v60 as i64), (l.v60 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = 0_i64;
            return Some(82);
        }
        82 => {
            return Some(if true { 83 } else { 92 });
        }
        83 => {
            l.v63 = ((l.v59 & (l.v56 as i64)) as u64);
            l.v64 = (_mm_loadu_si128(&[(l.v58.wrapping_add((l.v63 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v64 as i64), (l.v61 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 85 } else { 87 });
        }
        84 => {
            l.k = (l.k as i64).wrapping_add(16_i64);
            return Some(82);
        }
        85 => {
            return Some(92);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v64 as i64), -1_i64])]) != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(103);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v56 = ((l.k.wrapping_add(((l.v63 as i64).wrapping_add(16_i64)))) as u64);
            return Some(82);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if true { 94 } else { 101 });
        }
        94 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v66 = (-104_i64.wrapping_mul((l.v59 & ((l.v63 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v23 as i64) == (l.v58.wrapping_add((l.v66.wrapping_sub(104_i64))))) { 95 } else { 97 });
        }
        95 => {
            return Some(101);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(88);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(93);
        }
        101 => {
            let _ = ((l.v66.wrapping_add((l.v58.wrapping_sub(6_i64)))), 1_i64);
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if ((l.a14 as i64) == 0_i64) { 104 } else { 107 });
        }
        104 => {
            l.v67 = (l.a2.wrapping_add(144_i64));
            return Some(if (l.v67 == (l.a2.wrapping_add(128_i64))) { 105 } else { 106 });
        }
        105 => {
            let _ = sub_44f42a(&[(0_i64.wrapping_add(128_i64))]);
            return Some(106);
        }
        106 => {
            let _ = (((l.a2.wrapping_add(136_i64)).wrapping_add((4_i64.wrapping_mul(l.v67)))), (l.v23 as i64));
            let _ = ((l.a2.wrapping_add(144_i64)), (l.v67.wrapping_add(1_i64)));
            return Some(107);
        }
        107 => {
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v23 as i64));
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v49 as i64));
            let _ = (l.a1, 1_i64);
            l._ret = l.a1;
            return None;
        }
        108 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9ca3f0 | size=1397B | source=crates/kr-audio/src/manager.rs:539
// attributed_module=kr_audio::manager | attr_crate=kr-audio | attr_source=crates/kr-audio/src/manager.rs:539 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9ca3f0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: u32, mut a6: i8, mut a7: f32, mut a8: f32, mut a9: f32, mut a10: f32, mut a11: f32, mut a12: f32, mut a13: f32, mut a14: i8) -> i64 {
    let mut l = Locals9CA3F0 {
        a1,
        a10,
        a11,
        a12,
        a13,
        a14,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        v19: 0.0_f32,
        v20: 0.0_f32,
        v21: 0_i32,
        v22: 0_u32,
        v23: 0_u32,
        v24: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i128,
        v29: 0_i128,
        v31: 0_u64,
        v32: 0_i128,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i128,
        v37: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v42: 0_i128,
        v44: 0_u64,
        v45: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u32,
        v50: 0.0_f32,
        v51: 0_u8,
        v52: 0_i32,
        v53: 0_i8,
        v54: 0_i8,
        v55: 0_i32,
        v56: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v63: 0_u64,
        v64: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0.0_f32,
        v73: 0_i32,
        v74: 0_i8,
        v75: 0.0_f32,
        v80: 0.0_f32,
        v81: 0_i8,
        v82: 0_i32,
        v83: 0.0_f32,
        v84: 0_i32,
        v85: 0.0_f32,
        v86: 0.0_f32,
        v87: 0.0_f32,
        v88: 0_i32,
        v89: 0_i32,
        v90: 0_i32,
        v91: 0_i32,
        v92: 0_i8,
        v93: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9ca3f0_part0(&mut l, _pc),
            1 => sub_9ca3f0_part1(&mut l, _pc),
            2 => sub_9ca3f0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
