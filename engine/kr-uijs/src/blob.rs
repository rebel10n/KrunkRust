// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-uijs/src/blob.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1332580 | size=465B | source=crates/kr-uijs/src/blob.rs:13
// attributed_module=kr_uijs::blob | attr_crate=kr-uijs | attr_source=crates/kr-uijs/src/blob.rs:13 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1332580(mut a1: i64, mut a2: u64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut s1: i64 = 0_i64;
    let mut si128: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i32 = 0_i32;
    let mut v22: i32 = 0_i32;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i32 = 0_i32;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (__readfsbyte(&[4294966920_i64]) == 1_i64) { 1 } else { 2 };
            }
            1 => {
                v4 = (__readfsqword(&[0_i64]).wrapping_sub(440_i64));
                _pc = 5;
            }
            2 => {
                v4 = sub_1e5470(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(440_i64))]);
                _pc = if (v4 == 0_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v5 = v4;
                _pc = if (v4 >= 9223372036854775807_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = (v4, (v5.wrapping_add(1_i64)));
                _pc = if ((v4.wrapping_add(5_i64)) != 0_i64) { 8 } else { 33 };
            }
            8 => {
                v6 = (sub_a34590(&[(0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(7_i64))]) as u64);
                v7 = (v4.wrapping_add(2_i64));
                v8 = (v4.wrapping_add(3_i64));
                v9 = (_mm_cvtsi32_si128(&[((v6 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v9 as i64), (v9 as i64)]), 0_i64]), 68_i64]) as i128);
                result = 0_i64;
                v12 = (-1_i64 as i128);
                v13 = 0_i64;
                i = 0_i64;
                _pc = 9;
            }
            9 => {
                _pc = if true { 10 } else { 19 };
            }
            10 => {
                v15 = ((v8 & (v6 as i64)) as u64);
                v16 = (_mm_loadu_si128(&[(v7.wrapping_add((v15 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v16 as i64), (si128 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 12 } else { 14 };
            }
            11 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 9;
            }
            12 => {
                _pc = 19;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v16 as i64), (v12 as i64)])]) != 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 35;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v6 = ((i.wrapping_add(((v15 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 9;
            }
            19 => {
                v26 = ((v15 as i64) as u64);
                s1 = a1;
                v25 = v8;
                let _ = ((v29.wrapping_add(0_i64)), (si128 as i64));
                v24 = i;
                v28 = ((v16 as i64) as i128);
                _pc = 20;
            }
            20 => {
                _pc = if true { 21 } else { 30 };
            }
            21 => {
                v27 = (0_i64 as i32);
                let _ = ({ let _ = 0_i64; 0_i64 });
                v18 = (-5_i64.wrapping_mul((v8 & ((v15 as i64).wrapping_add(result)))));
                _pc = if ((a2 as i64) == (v7.wrapping_add(((8_i64.wrapping_mul(v18)).wrapping_sub(24_i64))))) { 22 } else { 26 };
            }
            22 => {
                v19 = (v7.wrapping_add((8_i64.wrapping_mul(v18))));
                v20 = v13;
                v21 = (({ let _ = (0_i64, [s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v19.wrapping_sub(32_i64))]); 0_i64 }), 0_i64]); 0_i64 }) as i32);
                v13 = v20;
                _pc = if ((v21 as i64) == 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 30;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v22 = (((v27 as i64).wrapping_sub(1_i64)) as i32);
                v22 = ((((((v22 as i64) >> 16) << 16) | ((((v27 as i64) & ((v27 as i64).wrapping_sub(1_i64))) as u16) as i64))) as i32);
                let _ = (0_i64, (v22 as i64));
                result = 0_i64;
                v15 = ((v26 as i64) as u64);
                a1 = s1;
                v8 = v25;
                si128 = (_mm_load_si128(&[v29]) as i128);
                v12 = (-1_i64 as i128);
                i = v24;
                v16 = (_mm_load_si128(&[(v28 as i64)]) as i128);
                _pc = if (((v27 as i64) & ((v27 as i64).wrapping_sub(1_i64))) == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 15;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 20;
            }
            30 => {
                _pc = if (_InterlockedIncrement64(&[(v19.wrapping_sub(8_i64))]) <= 0_i64) { 31 } else { 32 };
            }
            31 => {
                let _ = BUG(&[]);
                _pc = 32;
            }
            32 => {
                result = (v19.wrapping_sub(8_i64));
                v5 = (v4.wrapping_sub(1_i64));
                _pc = 34;
            }
            33 => {
                result = 0_i64;
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = (v4, v5);
                return result;
            }
            36 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x13a3be0 | size=99B | source=crates/kr-uijs/src/blob.rs:18
// attributed_module=kr_uijs::blob | attr_crate=kr-uijs | attr_source=crates/kr-uijs/src/blob.rs:18 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_13a3be0() -> i64 {
    let mut v0: i64 = 0_i64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (__readfsbyte(&[4294966920_i64]) == 1_i64) {
        v0 = (__readfsqword(&[0_i64]).wrapping_sub(440_i64));
    } else {
        v0 = sub_1e5470(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(440_i64))]);
        if (v0 == 0_i64) {
            let _ = sub_225610(&[0_i64]);
        }
    }
    if (v0 >= 0_i64) {
        let _ = sub_172700(&[0_i64]);
    }
    return (v0.wrapping_add(5_i64));
    0_i64
}

// split-locals | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=175 | chunks=5
#[allow(dead_code)]
struct Locals135D490 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i32,
    i: i64,
    n: i64,
    n_8: i64,
    ptr: i64,
    s1: bool,
    s1a: i64,
    s2: i64,
    si128: i128,
    size: i64,
    sizea: i64,
    sizeb: i64,
    src: i64,
    v10: i128,
    v100: i64,
    v101: i128,
    v102: i8,
    v103: i128,
    v104: i64,
    v105: i128,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: i64,
    v11: i128,
    v110: i64,
    v111: i64,
    v112: u64,
    v113: u64,
    v114: i64,
    v115: i128,
    v116: i64,
    v117: i128,
    v118: i64,
    v12: i64,
    v13: i64,
    v15: i64,
    v16: u32,
    v17: i8,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: bool,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i32,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v48: i64,
    v49: i64,
    v50: u64,
    v51: i128,
    v53: i64,
    v54: i128,
    v56: u64,
    v57: i128,
    v59: i64,
    v60: i64,
    v61: i32,
    v62: i32,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i8,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: u64,
    v78: f64,
    v8: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v95: i128,
    v96: i128,
    v98: i64,
    _ret: i64,
}

// split-helper 1/5 | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135d490_part0(l: &mut Locals135D490, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133ebb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1353f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cf680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = ((l.a4 as i64) as i32);
            return Some(if ((l.a4 as i64) > 0_i64) { 1 } else { 11 });
        }
        1 => {
            let _ = sub_13eb6b0(&[0_i64, 0_i64, l.a3]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 255_i64) { 2 } else { 4 });
        }
        2 => {
            l.v4 = (l.v4 as i64).wrapping_sub(1_i64) as i32;
            return Some(15);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v8 = malloc(&[0_i64]);
            return Some(if (l.v8 != 0_i64) { 6 } else { 9 });
        }
        6 => {
            let _ = ((l.v8.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v8.wrapping_add(1_i64)), 1_i64);
            l.v9 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(16_i64))]) as i128);
            l.v10 = (_mm_loadu_si128(&[(l.v101 as i64)]) as i128);
            l.v11 = (_mm_loadu_si128(&[(l.v102 as i64)]) as i128);
            let _ = ((l.v8.wrapping_add(1_i64)), l.ptr);
            let _ = ((l.v8.wrapping_add(2_i64)), (l.v9 as i64));
            let _ = ((l.v8.wrapping_add(3_i64)), (l.v10 as i64));
            let _ = ((l.v8.wrapping_add(4_i64)), (l.v11 as i64));
            let _ = (((l.v8.wrapping_add(5_i64)).wrapping_add(0_i64)), ((l.v103 as i64).wrapping_add(1_i64)));
            l.v12 = ((l.v101 as i64).wrapping_add(0_i64));
            l.v115 = ((l.v103 as i64) as i128);
            let _ = (l.v84, (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.v84.wrapping_add(3_i64)), (l.ptr.wrapping_add(4_i64)));
            l.v13 = 1_i64;
            return Some(7);
        }
        7 => {
            let _ = (l.a1, 9_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v84);
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v84.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(32_i64)), l.v12);
            let _ = ((l.a1.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), _mm_load_si128(&[(l.v115 as i64)]));
            l._ret = l.a1;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(11);
        }
        11 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_1353f50(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 })]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(5);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v89 = l.a2;
            return Some(if ((l.v4 as i64) != 0_i64) { 16 } else { 30 });
        }
        16 => {
            l.v15 = (l.ptr.wrapping_add(8_i64));
            l.v16 = (((l.v4 as i64).wrapping_neg()) as u32);
            return Some(if (sub_1e472d0(&[(0_i64.wrapping_add(1_i64)), 0_i64]) != 0_i64) { 17 } else { 28 });
        }
        17 => {
            let _ = sub_133ebb0(&[0_i64, 0_i64, l.a3]);
            l.v17 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 18 } else { 27 });
        }
        18 => {
            let _ = (l.size, (l.v95 as i64));
            l.v105 = ((l.v96 as i64) as i128);
            let _ = (l.v85, (l.src.wrapping_add(1_i64)));
            let _ = ((l.v85.wrapping_add(3_i64)), ((((l.src.wrapping_add(0_i64)) as u64) >> 32) as i64));
            l.v18 = (l.src.wrapping_add(1_i64));
            l.v19 = l.n;
            l.v12 = (l.n_8.wrapping_add(1_i64));
            let _ = (l.v104, l.n_8);
            l.v20 = malloc(&[0_i64]);
            return Some(if (l.v20 != 0_i64) { 19 } else { 25 });
        }
        19 => {
            let _ = (l.v20, 1_i64);
            let _ = ((l.v20.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v20.wrapping_add(16_i64)), (l.v17 as i64));
            let _ = ((l.v20.wrapping_add(17_i64)), l.v85);
            let _ = ((l.v20.wrapping_add(5_i64)), (l.v85.wrapping_add(3_i64)));
            let _ = ((l.v20.wrapping_add(3_i64)), l.v18);
            let _ = ((l.v20.wrapping_add(4_i64)), l.v19);
            let _ = ((l.v20.wrapping_add(40_i64)), l.v104);
            let _ = ((l.v20.wrapping_add(56_i64)), l.size);
            l.v21 = l.v20;
            let _ = ((l.v20.wrapping_add(72_i64)), (l.v105 as i64));
            let _ = (l.v84, l.v85);
            let _ = ((l.v84.wrapping_add(3_i64)), (l.v85.wrapping_add(3_i64)));
            l.v115 = ((l.v105 as i64) as i128);
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(8_i64))]);
            l.v13 = 2_i64;
            return Some(if (l.v15 != -1_i64) { 20 } else { 23 });
        }
        20 => {
            l.v22 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = free(&[0_i64]);
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v8 = l.v21;
            return Some(7);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(10);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v91 = (l.src.wrapping_add(1_i64));
            l.s2 = l.n;
            l.s1 = ((if ((l.n_8.wrapping_add(0_i64)) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(29);
        }
        28 => {
            l.v91 = -1_i64;
            l.s1 = (0_i64 != 0_i64);
            return Some(29);
        }
        29 => {
            l.v98 = l.a3;
            return Some(31);
        }
        30 => {
            l.v98 = l.a3;
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_e78350(&[0_i64]);
            l.v91 = -1_i64;
            l.s1 = (0_i64 != 0_i64);
            return Some(31);
        }
        31 => {
            l.v23 = (l.ptr.wrapping_add(8_i64));
            l.v25 = (l.v100 as i32);
            l.v24 = (l.ptr.wrapping_add(16_i64));
            l.v105 = ((l.ptr.wrapping_add(8_i64)) as i128);
            l.v106 = l.v100;
            let _ = sub_13cf680(&[0_i64, 0_i64]);
            l.v29 = l.v23;
            l.v30 = (l.src.wrapping_add(0_i64));
            l.sizea = (l.src.wrapping_add(1_i64));
            l.v31 = l.n;
            l.v32 = (((l.n_8.wrapping_add(0_i64)) as u8) as i64);
            return Some(if (l.v29 != -1_i64) { 32 } else { 36 });
        }
        32 => {
            l.v22 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(42);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = ((l.v104.wrapping_add(0_i64)), l.v29);
            return Some(if (l.v24 != 0_i64) { 37 } else { 46 });
        }
        37 => {
            return Some(if (l.v24 != (0_i64.wrapping_add(1_i64))) { 38 } else { 43 });
        }
        38 => {
            l.v22 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v22 as i64) != 0_i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(47);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135d490_part1(l: &mut Locals135D490, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = BUG(&[]);
            return Some(43);
        }
        43 => {
            l.v33 = malloc(&[0_i64]);
            return Some(if (l.v33 == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(45);
        }
        45 => {
            let _ = ((l.v33.wrapping_add(1_i64)), 1_i64);
            l.v24 = (l.v33.wrapping_add(2_i64));
            let _ = (((l.v105 as i64).wrapping_add(1_i64)), (l.v33.wrapping_add(2_i64)));
            let _ = (l.v33, 2_i64);
            l.v29 = (l.v104.wrapping_add(0_i64));
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = (l.ptr, l.v30);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.sizea);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v29);
            l.v100 = l.v24;
            let _ = (((l.v101 as i64).wrapping_add(0_i64)), (l.v25 as i64));
            let _ = (((l.v101 as i64).wrapping_add(1_i64)), l.v31);
            l.v102 = (l.v32 as i8);
            return Some(if (l.sizea < 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(49);
        }
        49 => {
            return Some(if (l.sizea != 0_i64) { 50 } else { 55 });
        }
        50 => {
            l.v34 = malloc(&[0_i64]);
            return Some(if (l.v34 == 0_i64) { 51 } else { 54 });
        }
        51 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(53);
        }
        53 => {
            l.v78 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(54);
        }
        54 => {
            l.v81 = l.v34;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(56);
        }
        55 => {
            l.v81 = (0_i64.wrapping_add(1_i64));
            return Some(56);
        }
        56 => {
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(16_i64))]);
            l.v35 = (l.v104.wrapping_add(0_i64));
            return Some(if (((l.v104.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ l.v22 = ((if (((l.v104.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v22 as i64) }); ({ let _ = ((((l.v104.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg()); (!((l.v22 as i64) != 0_i64)) }) })) { 57 } else { 73 });
        }
        57 => {
            l.v22 = ((if (l.v32 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v32 = l.v81;
            return Some(if ((l.v22 as i64) != 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(77);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (((l.v31.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(63);
        }
        63 => {
            l.v36 = (l.v31.wrapping_add(4_i64));
            return Some(if (l.v36 == 0_i64) { 64 } else { 65 });
        }
        64 => {
            l.v36 = (l.v31.wrapping_add(3_i64));
            return Some(65);
        }
        65 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 66 } else { 70 });
        }
        66 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(77);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(71);
        }
        70 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            return Some(71);
        }
        71 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(77);
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = free(&[0_i64]);
            l.v22 = ((if (l.v32 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v32 = l.v81;
            return Some(if (!((l.v22 as i64) != 0_i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(61);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v22 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_13ccd50(&[(0_i64.wrapping_add(1_i64))]);
            return Some(79);
        }
        79 => {
            l.v37 = (__readfsqword(&[0_i64]).wrapping_sub(440_i64));
            l.v83 = l.v37;
            return Some(if (__readfsbyte(&[4294966920_i64]) != 1_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135d490_part2(l: &mut Locals135D490, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f92e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1336e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v37 = sub_1e5470(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(440_i64))]);
            return Some(if (l.v37 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(88);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.v37.wrapping_add(0_i64)) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(86);
        }
        86 => {
            let _ = ((l.v37.wrapping_add(0_i64)), -1_i64);
            let _ = (0_i64.wrapping_add(1_i64));
            let _ = (l.ptr, (l.v37.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (0_i64.wrapping_add(0_i64));
            l.v38 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = sub_225610(&[0_i64]);
            return Some(89);
        }
        89 => {
            l.v39 = (l.src.wrapping_add(1_i64));
            l.v31 = l.n;
            return Some(if (((l.s1 as i64) != 0_i64) || ((l.v91 == -1_i64) || (bcmp(&[0_i64, l.s2, 0_i64]) != 0_i64))) { 90 } else { 100 });
        }
        90 => {
            return Some(if (l.sizea >= 4_i64) { 91 } else { 95 });
        }
        91 => {
            return Some(if ((l.v32 != 1196314761_i64) && ((l.v32 != 55551_i64) && ((l.v32 != 944130375_i64) && ((l.sizea < 13_i64) || ((l.v32 != 1179011410_i64) || ((l.v32.wrapping_add(2_i64)) != 1346520407_i64)))))) { 92 } else { 94 });
        }
        92 => {
            return Some(109);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            return Some(if ((l.sizea < 2_i64) || (l.v32 != 55551_i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(109);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v40 = __readfsqword(&[4294966816_i64]);
            return Some(if (l.v40 != 0_i64) { 101 } else { 108 });
        }
        101 => {
            let _ = sub_1336e80(&[0_i64]);
            l.v32 = l.sizea;
            return Some(if (l.sizea != 0_i64) { 102 } else { 106 });
        }
        102 => {
            l.v41 = malloc(&[0_i64]);
            return Some(if (l.v41 == 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(53);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.sizea);
            let _ = ((l.src.wrapping_add(1_i64)), l.v41);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.n = l.sizea;
            return Some(107);
        }
        106 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.n = 0_i64;
            return Some(107);
        }
        107 => {
            let _ = sub_12f92e0(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64, 0_i64]);
            l.v32 = l.v81;
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (__readfsbyte(&[4294966920_i64]) != 1_i64) { 110 } else { 116 });
        }
        110 => {
            l.v83 = sub_1e5470(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(440_i64))]);
            return Some(if (l.v83 == 0_i64) { 111 } else { 115 });
        }
        111 => {
            return Some(if (l.sizea != 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = free(&[0_i64]);
            return Some(113);
        }
        113 => {
            return Some(88);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v83.wrapping_add(0_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(118);
        }
        118 => {
            let _ = ((l.v83.wrapping_add(0_i64)), -1_i64);
            return Some(if (l.v31 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            l.s1a = (0_i64.wrapping_add(1_i64));
            return Some(125);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135d490_part3(l: &mut Locals135D490, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e4360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v42 = malloc(&[0_i64]);
            return Some(if (l.v42 == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(52);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.s1a = l.v42;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            l.v90 = l.v89;
            l.v43 = malloc(&[0_i64]);
            return Some(if (l.v43 == 0_i64) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(127);
        }
        127 => {
            l.v44 = l.v43;
            l.v114 = l.v39;
            l.v82 = l.v38;
            let _ = (l.v43, 1_i64);
            let _ = ((l.v43.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v43.wrapping_add(2_i64)), l.sizea);
            let _ = ((l.v43.wrapping_add(3_i64)), l.v32);
            let _ = ((l.v43.wrapping_add(4_i64)), l.sizea);
            l.v45 = l.v83;
            l.sizeb = l.v31;
            l.v46 = (sub_a15f70(&[((0_i64.wrapping_add(3_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) as u64);
            return Some(if (((l.v83.wrapping_add(2_i64)).wrapping_add(0_i64)) == 0_i64) { 128 } else { 129 });
        }
        128 => {
            l.v76 = ((l.v46 as i64) as u64);
            let _ = sub_1e4360(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64))]);
            l.v46 = ((l.v76 as i64) as u64);
            l.v45 = l.v83;
            return Some(129);
        }
        129 => {
            l.v48 = ((l.v45.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v49 = ((l.v45.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v50 = (((l.v46 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v51 = (_mm_cvtsi32_si128(&[((l.v46 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v51 as i64), (l.v51 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v53 = 0_i64;
            l.v54 = (-1_i64 as i128);
            l.i = 0_i64;
            return Some(130);
        }
        130 => {
            return Some(if true { 131 } else { 148 });
        }
        131 => {
            l.v56 = ((l.v49 & (l.v46 as i64)) as u64);
            l.v57 = (_mm_loadu_si128(&[(l.v48.wrapping_add((l.v56 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v57 as i64), (l.si128 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 133 } else { 135 });
        }
        132 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(130);
        }
        133 => {
            return Some(148);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v22 = ((if (l.v53 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v108 as i64));
            return Some(if (!((l.v22 as i64) != 0_i64)) { 137 } else { 141 });
        }
        137 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v57 as i64)]));
            return Some(if (0_i64 == 0_i64) { 138 } else { 140 });
        }
        138 => {
            l.v53 = 0_i64;
            return Some(147);
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v49 & ((l.v56 as i64).wrapping_add(0_i64))));
            return Some(141);
        }
        141 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v57 as i64), (l.v54 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 142 } else { 146 });
        }
        142 => {
            l.v69 = ((l.v48.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v69 as i64) >= 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v48])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v69 = ((l.v48.wrapping_add(0_i64)) as i8);
            return Some(144);
        }
        144 => {
            let _ = ((l.v48.wrapping_add(0_i64)), (l.v50 as i64));
            let _ = (((l.v48.wrapping_add(1_i64)).wrapping_add((l.v49 & (0_i64.wrapping_sub(16_i64))))), (l.v50 as i64));
            let _ = ((l.v45.wrapping_add(2_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v45.wrapping_add(2_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v69 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v70 = (-5_i64.wrapping_mul(0_i64));
            let _ = (((l.v48.wrapping_add(-2_i64)).wrapping_add((l.v70.wrapping_sub(1_i64)))), l.v31);
            let _ = (((l.v48.wrapping_add(-2_i64)).wrapping_add(l.v70)), l.s1a);
            let _ = (((l.v48.wrapping_add(-1_i64)).wrapping_add((l.v70.wrapping_sub(1_i64)))), l.v31);
            let _ = (((l.v48.wrapping_add(-1_i64)).wrapping_add(l.v70)), l.v90);
            let _ = ((l.v48.wrapping_add((l.v70.wrapping_sub(1_i64)))), l.v44);
            let _ = (0_i64.wrapping_add(0_i64));
            l.v66 = l.v98;
            l.v67 = l.s2;
            l.v68 = l.v82;
            return Some(164);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v108 = (0_i64 as u64);
            l.v53 = 1_i64;
            return Some(147);
        }
        147 => {
            l.v46 = ((l.i.wrapping_add(((l.v56 as i64).wrapping_add(16_i64)))) as u64);
            l.v45 = l.v83;
            l.v54 = (-1_i64 as i128);
            return Some(130);
        }
        148 => {
            l.v113 = ((l.v56 as i64) as u64);
            l.v112 = ((l.v50 as i64) as u64);
            l.v111 = l.v49;
            let _ = ((l.v118.wrapping_add(0_i64)), (l.si128 as i64));
            l.v107 = l.v44;
            l.v110 = l.i;
            l.v109 = l.v53;
            l.v117 = ((l.v57 as i64) as i128);
            return Some(149);
        }
        149 => {
            return Some(if true { 150 } else { 159 });
        }
        150 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v49 & ((l.v56 as i64).wrapping_add(0_i64))).wrapping_neg()));
            return Some(if (l.v31 == ((l.v48.wrapping_add(-1_i64)).wrapping_add(((5_i64.wrapping_mul(0_i64)).wrapping_sub(1_i64))))) { 151 } else { 155 });
        }
        151 => {
            l.v59 = (l.v48.wrapping_add((5_i64.wrapping_mul(0_i64))));
            l.v60 = l.v48;
            l.v61 = (bcmp(&[0_i64, ({ let _ = (0_i64, [(l.v59.wrapping_sub(4_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v48 = l.v60;
            return Some(if ((l.v61 as i64) == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(159);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v62 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v62 = ((((((l.v62 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v22 = ((if ((l.v62 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v62 as i64));
            l.v56 = ((l.v113 as i64) as u64);
            l.v45 = l.v83;
            l.v50 = ((l.v112 as i64) as u64);
            l.v49 = l.v111;
            l.si128 = (_mm_load_si128(&[l.v118]) as i128);
            l.v54 = (-1_i64 as i128);
            l.v44 = l.v107;
            l.i = l.v110;
            l.v53 = l.v109;
            l.v57 = (_mm_load_si128(&[(l.v117 as i64)]) as i128);
            return Some(if ((l.v22 as i64) != 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(136);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(149);
        }
        159 => {
            l.v64 = (l.v59.wrapping_sub(1_i64));
            let _ = ((l.v59.wrapping_sub(2_i64)), l.v90);
            let _ = ((l.v59.wrapping_sub(1_i64)), l.v107);
            return Some(if (l.v31 != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x135d490 | source=crates/kr-uijs/src/blob.rs:33 | blocks=160..175
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135d490_part4(l: &mut Locals135D490, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133dcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[0_i64]);
            return Some(161);
        }
        161 => {
            let _ = (0_i64.wrapping_add(0_i64));
            l.v65 = _InterlockedDecrement64(&[l.v64]);
            l.v66 = l.v98;
            l.v67 = l.s2;
            l.v68 = l.v82;
            return Some(if (l.v65 == 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = sub_903f50(&[0_i64]);
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(if ((l.v91.wrapping_sub(1_i64)) <= -3_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = free(&[0_i64]);
            let _ = ((l.v104.wrapping_add(0_i64)), ((l.v105 as i64).wrapping_add(0_i64)));
            return Some(166);
        }
        166 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v71 = (l.v104.wrapping_add(0_i64));
            l.v72 = l.v114;
            return Some(if ((l.v104.wrapping_add(0_i64)) != -1_i64) { 167 } else { 170 });
        }
        167 => {
            l.v22 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = free(&[0_i64]);
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = ((l.v116.wrapping_add(0_i64)), l.v68);
            let _ = ((l.v116.wrapping_add(1_i64)), l.v72);
            let _ = ((l.v116.wrapping_add(2_i64)), l.sizeb);
            let _ = sub_133dcc0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = ((l.a1.wrapping_add(4_i64)), 1_i64);
            let _ = (l.a1, -1_i64);
            return Some(173);
        }
        172 => {
            let _ = ((l.a1.wrapping_add(64_i64)), ((l.v96 as i64).wrapping_add(1_i64)));
            l.v73 = (_mm_loadu_si128(&[l.src]) as i128);
            l.v74 = (_mm_loadu_si128(&[l.n]) as i128);
            l.v75 = (_mm_loadu_si128(&[(l.n_8.wrapping_add(1_i64))]) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), _mm_loadu_si128(&[((l.v95 as i64).wrapping_add(8_i64))]));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v75 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v74 as i64));
            let _ = (l.a1, (l.v73 as i64));
            return Some(173);
        }
        173 => {
            l._ret = l.a1;
            return None;
        }
        174 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x135d490 | size=3063B | source=crates/kr-uijs/src/blob.rs:33
// attributed_module=kr_uijs::blob | attr_crate=kr-uijs | attr_source=crates/kr-uijs/src/blob.rs:33 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_135d490(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i32) -> i64 {
    let mut l = Locals135D490 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        n: 0_i64,
        n_8: 0_i64,
        ptr: 0_i64,
        s1: false,
        s1a: 0_i64,
        s2: 0_i64,
        si128: 0_i128,
        size: 0_i64,
        sizea: 0_i64,
        sizeb: 0_i64,
        src: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i8,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i64,
        v117: 0_i128,
        v118: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v15: 0_i64,
        v16: 0_u32,
        v17: 0_i8,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: false,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u64,
        v51: 0_i128,
        v53: 0_i64,
        v54: 0_i128,
        v56: 0_u64,
        v57: 0_i128,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i32,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i8,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_u64,
        v78: 0.0_f64,
        v8: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v95: 0_i128,
        v96: 0_i128,
        v98: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_135d490_part0(&mut l, _pc),
            1 => sub_135d490_part1(&mut l, _pc),
            2 => sub_135d490_part2(&mut l, _pc),
            3 => sub_135d490_part3(&mut l, _pc),
            4 => sub_135d490_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x135d150 | size=770B | source=crates/kr-uijs/src/blob.rs:46
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_135d150(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut i: i64 = 0_i64;
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut s1: i64 = 0_i64;
    let mut si128: i128 = 0_i128;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v20: u64 = 0_u64;
    let mut v21: i128 = 0_i128;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i32 = 0_i32;
    let mut v26: i32 = 0_i32;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: u16 = 0_u16;
    let mut v32: i8 = 0_i8;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: u64 = 0_u64;
    let mut v42: i32 = 0_i32;
    let mut v43: i64 = 0_i64;
    let mut v45: i8 = 0_i8;
    let mut v47: u64 = 0_u64;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i8 = 0_i8;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1348da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_1348da0(&[0_i64, 0_i64, 0_i64, 0_i64]);
                v5 = ((v45 as i64) as i8);
                _pc = if ((v45 as i64) == -1_i64) { 1 } else { 44 };
            }
            1 => {
                v9 = (ptr.wrapping_add(15_i64));
                let _ = (0_i64, (ptr.wrapping_add(7_i64)));
                v10 = ((v47 as i64) as u64);
                _pc = if (__readfsbyte(&[4294966920_i64]) == 1_i64) { 2 } else { 3 };
            }
            2 => {
                v11 = (__readfsqword(&[0_i64]).wrapping_sub(440_i64));
                _pc = 6;
            }
            3 => {
                v36 = ((v47 as i64) as u64);
                v37 = sub_1e5470(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(440_i64))]);
                v10 = ((v36 as i64) as u64);
                v11 = v37;
                _pc = if (v37 == 0_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = if (v11 != 0_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = (v11, -1_i64);
                n = ((v10 as i64) as u64);
                v12 = (sub_a15f70(&[(0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(7_i64)), 0_i64, 0_i64]) as u64);
                v13 = (v11.wrapping_add(2_i64));
                v14 = (v11.wrapping_add(3_i64));
                v15 = (_mm_cvtsi32_si128(&[((v12 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v15 as i64), (v15 as i64)]), 0_i64]), 68_i64]) as i128);
                v17 = 0_i64;
                v18 = (-1_i64 as i128);
                i = 0_i64;
                _pc = 9;
            }
            9 => {
                _pc = if true { 10 } else { 19 };
            }
            10 => {
                v20 = ((v14 & (v12 as i64)) as u64);
                v21 = (_mm_loadu_si128(&[(v13.wrapping_add((v20 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v21 as i64), (si128 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 12 } else { 14 };
            }
            11 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 9;
            }
            12 => {
                _pc = 19;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v21 as i64), (v18 as i64)])]) != 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 35;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v12 = ((i.wrapping_add(((v20 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 9;
            }
            19 => {
                v41 = ((v20 as i64) as u64);
                s1 = v9;
                v39 = 0_i64;
                let _ = ((v52.wrapping_add(0_i64)), (si128 as i64));
                v40 = i;
                v51 = ((v21 as i64) as i128);
                _pc = 20;
            }
            20 => {
                _pc = if true { 21 } else { 30 };
            }
            21 => {
                v42 = (0_i64 as i32);
                let _ = ({ let _ = 0_i64; 0_i64 });
                v23 = ((v14 & ((v20 as i64).wrapping_add(0_i64))) as u64);
                _pc = if ((n as i64) == (v13.wrapping_sub(((40_i64.wrapping_mul((v23 as i64))).wrapping_sub(24_i64))))) { 22 } else { 26 };
            }
            22 => {
                v24 = (v13.wrapping_sub((40_i64.wrapping_mul((v23 as i64)))));
                v43 = v14;
                v25 = (bcmp(&[s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v24.wrapping_sub(32_i64))]); 0_i64 }), (n as i64)]) as i32);
                v14 = v43;
                _pc = if ((v25 as i64) == 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 30;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v26 = (((v42 as i64).wrapping_sub(1_i64)) as i32);
                v26 = ((((((v26 as i64) >> 16) << 16) | ((((v42 as i64) & ((v42 as i64).wrapping_sub(1_i64))) as u16) as i64))) as i32);
                let _ = (0_i64, (v26 as i64));
                v20 = ((v41 as i64) as u64);
                v9 = s1;
                let _ = (0_i64, v39);
                v17 = 0_i64;
                si128 = (_mm_load_si128(&[v52]) as i128);
                v18 = (-1_i64 as i128);
                i = v40;
                v21 = (_mm_load_si128(&[(v51 as i64)]) as i128);
                _pc = if (((v42 as i64) & ((v42 as i64).wrapping_sub(1_i64))) == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 15;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 20;
            }
            30 => {
                v27 = (8_i64.wrapping_mul((v23 as i64)));
                v28 = ((v43 & ((-3689348814741910323_i64.wrapping_mul(((5_i64.wrapping_mul(v27)).wrapping_shr((3_i64 as u32))))).wrapping_sub(16_i64))) as u64);
                let _ = _BitScanReverse(&[(v29 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(v13.wrapping_add((v28 as i64)))]), -1_i64])])]);
                let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(v13.wrapping_sub((3689348814741910323_i64.wrapping_mul(((5_i64.wrapping_mul(v27)).wrapping_shr((3_i64 as u32)))))))]); -1_i64 })])]) | 65536_i64));
                let _ = ({ let _ = 0_i64; 0_i64 });
                v32 = (128_i64 as i8);
                _pc = if ((((v29 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 31 } else { 32 };
            }
            31 => {
                let _ = (0_i64.wrapping_add(4_i64));
                v32 = (-1_i64 as i8);
                _pc = 32;
            }
            32 => {
                let _ = ((v13.wrapping_sub((3689348814741910323_i64.wrapping_mul(((5_i64.wrapping_mul(v27)).wrapping_shr((3_i64 as u32))))))), (v32 as i64));
                let _ = ((v13.wrapping_add(((v28 as i64).wrapping_add(16_i64)))), (v32 as i64));
                let _ = (((v11.wrapping_add(5_i64)).wrapping_neg()).wrapping_neg());
                v33 = (v24.wrapping_sub(40_i64));
                v34 = (v24.wrapping_sub(8_i64));
                let _ = (0_i64, v39);
                _pc = if (v33 != 0_i64) { 33 } else { 38 };
            }
            33 => {
                _pc = if (v33 == -1_i64) { 34 } else { 37 };
            }
            34 => {
                v17 = (v11.wrapping_add(1_i64));
                v9 = s1;
                _pc = 35;
            }
            35 => {
                let _ = (v11, v17);
                _pc = 41;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v24.wrapping_sub(32_i64))]); 0_i64 })]);
                _pc = 38;
            }
            38 => {
                // ++*v11;
                v9 = s1;
                _pc = if ((v34 != 0_i64) && (_InterlockedDecrement64(&[v34]) == 0_i64)) { 39 } else { 40 };
            }
            39 => {
                let _ = sub_903f50(&[0_i64]);
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = if (0_i64 != 0_i64) { 42 } else { 43 };
            }
            42 => {
                let _ = free(&[0_i64]);
                _pc = 43;
            }
            43 => {
                let _ = ((a1.wrapping_add(4_i64)), 0_i64);
                v5 = (-1_i64 as i8);
                _pc = 45;
            }
            44 => {
                let _ = ((a1.wrapping_add(64_i64)), v50);
                v6 = ((v48 as i64) as i128);
                let _ = ((a1.wrapping_add(48_i64)), (v49 as i64));
                let _ = ((a1.wrapping_add(32_i64)), (v6 as i64));
                v7 = (_mm_loadu_si128(&[(ptr.wrapping_add(15_i64))]) as i128);
                let _ = ((a1.wrapping_add(1_i64)), _mm_loadu_si128(&[ptr]));
                let _ = ((a1.wrapping_add(16_i64)), (v7 as i64));
                _pc = 45;
            }
            45 => {
                let _ = (a1, (v5 as i64));
                return a1;
            }
            46 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x135d460 | size=35B | source=crates/kr-uijs/src/blob.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_135d460(mut a1: i64, mut a2: i64) -> i64 {
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_135d490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a2;
    let _ = sub_135d490(&[a1, v4]);
    return a1;
    0_i64
}
