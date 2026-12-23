// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/tri_grid.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa75620 | size=441B | source=crates/kr-entity/src/tri_grid.rs:66
// attributed_module=kr_entity::tri_grid | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri_grid.rs:66 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a75620(mut a1: u64) -> u32 {
    let mut result: u32 = 0_u32;
    let mut v1: u8 = 0_u8;
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v3: u64 = 0_u64;
    let mut v4: u64 = 0_u64;
    let mut v5: bool = false;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (__readfsbyte(&[4294962768_i64]) as u8);
                _pc = if ((v1 as i64) == 0_i64) { 1 } else { 6 };
            }
            1 => {
                _pc = if (__readfsqword(&[4294962728_i64]) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                _pc = if ((v1 as i64) != 1_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_225610(&[0_i64]);
                _pc = 8;
            }
            8 => {
                v10 = ((a1 as i64) as u64);
                let _ = sub_182f040(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(4568_i64)), 0_i64]);
                a1 = ((v10 as i64) as u64);
                let _ = __writefsbyte(&[4294962768_i64, 0_i64]);
                _pc = if (__readfsqword(&[4294962728_i64]) != 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 5;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = __writefsqword(&[4294962728_i64, -1_i64]);
                result = ((__readfsdword(&[4294962736_i64]).wrapping_add(1_i64)) as u32);
                let _ = __writefsdword(&[4294962736_i64, (result as i64)]);
                _pc = if ((result as i64) != 0_i64) { 13 } else { 29 };
            }
            13 => {
                v3 = (__readfsqword(&[4294962760_i64]) as u64);
                v5 = ((if ((a1 as i64) <= (v3 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                a1 = ((a1 as i64).wrapping_sub((v3 as i64)) as u64);
                _pc = if ((v5 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 33;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = if ((a1 as i64) > (__readfsqword(&[4294962744_i64]).wrapping_sub((v3 as i64)))) { 18 } else { 22 };
            }
            18 => {
                v11 = ((a1 as i64) as u64);
                let _ = sub_1a3c40(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(4552_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
                a1 = ((v11 as i64) as u64);
                v3 = (__readfsqword(&[4294962760_i64]) as u64);
                v6 = (__readfsqword(&[4294962752_i64]) as u64);
                v7 = ((v6 as i64).wrapping_add((4_i64.wrapping_mul((v3 as i64)))));
                _pc = if ((a1 as i64) < 2_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 24;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 27;
            }
            22 => {
                v6 = (__readfsqword(&[4294962752_i64]) as u64);
                v7 = ((v6 as i64).wrapping_add((4_i64.wrapping_mul((v3 as i64)))));
                _pc = if ((a1 as i64) < 2_i64) { 23 } else { 26 };
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = (v7, 0_i64);
                v9 = (__readfsqword(&[4294962728_i64]) as u64);
                result = (__readfsdword(&[4294962736_i64]) as u32);
                let _ = __writefsqword(&[4294962760_i64, ((v3 as i64).wrapping_add(1_i64))]);
                v4 = (((v9 as i64).wrapping_add(1_i64)) as u64);
                _pc = 34;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v8 = ((a1 as i64) as u64);
                let _ = memset(&[0_i64, 0_i64, ((0_i64.wrapping_mul((a1 as i64))).wrapping_sub(4_i64))]);
                v7 = ((v6 as i64).wrapping_add(((4_i64.wrapping_mul(((v3 as i64).wrapping_add((v8 as i64))))).wrapping_sub(4_i64))));
                v3 = (((v8 as i64).wrapping_add(((v3 as i64).wrapping_sub(1_i64)))) as u64);
                _pc = 24;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = __writefsqword(&[4294962760_i64, 0_i64]);
                let _ = __writefsdword(&[4294962736_i64, 1_i64]);
                result = (1_i64 as u32);
                v3 = (0_i64 as u64);
                _pc = if ((a1 as i64) != 0_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 17;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v4 = (0_i64 as u64);
                _pc = 34;
            }
            34 => {
                let _ = __writefsqword(&[4294962728_i64, (v4 as i64)]);
                return ((result as i64) as u32);
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u32
}

// split-locals | addr=0xa74ef0 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=101 | chunks=3
#[allow(dead_code)]
struct LocalsA74EF0 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    i: i64,
    si128: i128,
    v10: u64,
    v11: u8,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i128,
    v19: i64,
    v20: i64,
    v22: u64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u8,
    v30: u64,
    v31: u64,
    v32: i64,
    v33: i128,
    v34: i128,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v41: i64,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: u64,
    v48: i64,
    v51: i64,
    v53: i64,
    v56: i64,
    v58: i64,
    v60: i64,
    v62: i64,
    v63: u64,
    v8: i64,
    v9: i32,
}

// split-helper 1/3 | addr=0xa74ef0 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a74ef0_part0(l: &mut LocalsA74EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a71170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a75620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a757e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v8 = (l.a1.wrapping_add(2_i64));
            return Some(if (l.v8 != 0_i64) { 1 } else { 100 });
        }
        1 => {
            l.v9 = (sub_a75620(&[0_i64]) as i32);
            l.v10 = ((__readfsqword(&[0_i64]).wrapping_sub(4520_i64)) as u64);
            l.v11 = (__readfsbyte(&[4294962808_i64]) as u8);
            return Some(if ((l.v11 as i64) != 0_i64) { 2 } else { 95 });
        }
        2 => {
            return Some(if ((l.v11 as i64) != 1_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_225610(&[0_i64]);
            return Some(5);
        }
        5 => {
            l.v47 = ((l.v10 as i64) as u64);
            let _ = sub_182f040(&[0_i64, 0_i64]);
            l.v10 = ((l.v47 as i64) as u64);
            let _ = __writefsbyte(&[4294962808_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294962776_i64]) == 0_i64) { 6 } else { 94 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = __writefsqword(&[4294962776_i64, -1_i64]);
            return Some(if (sub_a757e0(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 8 } else { 73 });
        }
        8 => {
            l.v12 = (__readfsqword(&[4294962800_i64]) as u64);
            l.v13 = l.a2;
            return Some(if (((l.v12 as i64) != 0_i64) && ((l.a1.wrapping_add(9_i64)) != 0_i64)) { 9 } else { 64 });
        }
        9 => {
            l.v14 = __readfsqword(&[4294962792_i64]);
            l.v56 = (l.v14.wrapping_add((3_i64.wrapping_mul((l.v12 as i64)))));
            l.v63 = ((__readfsqword(&[0_i64]).wrapping_sub(4568_i64)) as u64);
            l.v60 = (l.a1.wrapping_add(10_i64));
            l.v58 = (l.a1.wrapping_add(11_i64));
            l.v15 = (l.a1.wrapping_add(6_i64));
            l.v53 = (l.a1.wrapping_add(7_i64));
            l.v51 = l.v15;
            return Some(10);
        }
        10 => {
            l.v62 = (l.v14.wrapping_add(3_i64));
            l.v22 = (sub_a71170(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v13 = l.a2;
            l.v33 = (_mm_cvtsi32_si128(&[((l.v22 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v34 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v33 as i64), (l.v33 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 21 });
        }
        12 => {
            l.v16 = ((l.v53 & (l.v22 as i64)) as u64);
            l.v17 = (_mm_loadu_si128(&[(l.v15.wrapping_add((l.v16 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v17 as i64), (l.v34 as i64)])]));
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
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v17 as i64), -1_i64])]) != 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(62);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v22 = ((l.i.wrapping_add(((l.v16 as i64).wrapping_add(16_i64)))) as u64);
            l.v15 = l.v51;
            return Some(11);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 32 });
        }
        23 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v19 = (-48_i64.wrapping_mul((l.v53 & ((l.v16 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v14 == (l.v15.wrapping_add((l.v19.wrapping_sub(48_i64))))) { 24 } else { 28 });
        }
        24 => {
            l.v20 = (l.v15.wrapping_add(l.v19));
            return Some(if (((l.v14.wrapping_add(1_i64)) == (l.v20.wrapping_sub(40_i64))) && ((l.v14.wrapping_add(2_i64)) == (l.v20.wrapping_sub(32_i64)))) { 25 } else { 27 });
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
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(17);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(22);
        }
        32 => {
            l.v24 = (l.v20.wrapping_sub(8_i64));
            return Some(if (l.v24 != 0_i64) { 33 } else { 61 });
        }
        33 => {
            l.v25 = (l.v20.wrapping_sub(16_i64));
            l.v26 = (4_i64.wrapping_mul(l.v24));
            l.v27 = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if true { 36 } else { 57 });
        }
        36 => {
            l.v28 = ((l.v25.wrapping_add(l.v27)) as u64);
            l.v29 = (__readfsbyte(&[4294962768_i64]) as u8);
            return Some(if ((l.v29 as i64) != 0_i64) { 37 } else { 44 });
        }
        37 => {
            return Some(if ((l.v29 as i64) == 2_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(4);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa74ef0 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a74ef0_part1(l: &mut LocalsA74EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3e40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294962768_i64, 0_i64]);
            l.v13 = l.a2;
            return Some(if (__readfsqword(&[4294962728_i64]) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(43);
        }
        43 => {
            return Some(48);
        }
        44 => {
            return Some(if (__readfsqword(&[4294962728_i64]) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(42);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = __writefsqword(&[4294962728_i64, -1_i64]);
            l.v30 = (__readfsqword(&[4294962760_i64]) as u64);
            return Some(if ((l.v30 as i64) <= (l.v28 as i64)) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(50);
        }
        50 => {
            l.v31 = (__readfsqword(&[4294962752_i64]) as u64);
            return Some(if (((l.v31 as i64).wrapping_add((4_i64.wrapping_mul((l.v28 as i64))))) != (l.v9 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = __writefsqword(&[4294962728_i64, 0_i64]);
            l.v27 = (l.v27 as i64).wrapping_add(4_i64);
            return Some(if (l.v26 == l.v27) { 54 } else { 56 });
        }
        54 => {
            return Some(62);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(35);
        }
        57 => {
            let _ = (((l.v31 as i64).wrapping_add((4_i64.wrapping_mul((l.v28 as i64))))), (l.v9 as i64));
            let _ = __incfsqword(&[4294962728_i64]);
            l.v32 = (l.v13.wrapping_add(2_i64));
            return Some(if (l.v32 == l.v13) { 58 } else { 59 });
        }
        58 => {
            let _ = sub_1a3e40(&[0_i64]);
            l.v13 = l.a2;
            return Some(59);
        }
        59 => {
            let _ = (((l.v13.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v32)))), (l.v28 as i64));
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v32.wrapping_add(1_i64)));
            l.v27 = (l.v27 as i64).wrapping_add(4_i64);
            return Some(if (l.v26 != l.v27) { 34 } else { 60 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v14 = l.v62;
            l.v15 = l.v51;
            return Some(if (l.v62 != l.v56) { 10 } else { 63 });
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = __incfsqword(&[4294962776_i64]);
            l.v44 = (l.a1.wrapping_add(4_i64));
            l.v45 = ((l.a1.wrapping_add(5_i64)) as u64);
            l.v46 = (l.v13.wrapping_add(2_i64));
            return Some(if ((l.v45 as i64) > (l.v13.wrapping_sub(l.v46))) { 65 } else { 66 });
        }
        65 => {
            l.v48 = (l.a1.wrapping_add(4_i64));
            let _ = sub_1a3c40(&[0_i64, (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(5_i64)), 0_i64, 0_i64]);
            l.v13 = l.a2;
            l.v44 = l.v48;
            l.v46 = (l.a2.wrapping_add(2_i64));
            return Some(71);
        }
        66 => {
            return Some(if ((l.v45 as i64) == 0_i64) { 67 } else { 70 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.v13.wrapping_add(2_i64)), ((l.v45 as i64).wrapping_add(l.v46)));
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v13.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v46))))]); 0_i64 }), 0_i64, (0_i64.wrapping_mul((l.v45 as i64)))]);
            l.v13 = l.a2;
            return Some(68);
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = __incfsqword(&[4294962776_i64]);
            l.v35 = l.a2;
            l.v36 = (l.a2.wrapping_add(2_i64));
            return Some(if ((l.a2.wrapping_sub(l.v36)) < l.v8) { 74 } else { 78 });
        }
        74 => {
            let _ = sub_1a3c40(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v35 = l.a2;
            l.v36 = (l.a2.wrapping_add(2_i64));
            return Some(if (l.v8 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(80);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(92);
        }
        78 => {
            return Some(if (l.v8 != 0_i64) { 79 } else { 91 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa74ef0 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=80..101
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a74ef0_part2(l: &mut LocalsA74EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v37 = (l.v35.wrapping_add(1_i64));
            l.v38 = (((((l.v38 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (l.v8 < 8_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(87);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v38 = (l.v8 & 4294967288_i64);
            l.v39 = (l.v37.wrapping_add(((4_i64.wrapping_mul(l.v36)).wrapping_add(16_i64))));
            l.v36 = (l.v36 as i64).wrapping_add(l.v38);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v41 = 0_i64;
            l.v42 = (_mm_load_si128(&[0_i64]) as i128);
            l.v43 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(84);
        }
        84 => {
            let _ = ((l.v39.wrapping_add(((4_i64.wrapping_mul(l.v41)).wrapping_sub(16_i64)))), (l.si128 as i64));
            let _ = ((l.v39.wrapping_add((4_i64.wrapping_mul(l.v41)))), _mm_add_epi32(&[(l.si128 as i64), (l.v42 as i64)]));
            l.v41 = (l.v41 as i64).wrapping_add(8_i64);
            l.si128 = (_mm_add_epi32(&[(l.si128 as i64), (l.v43 as i64)]) as i128);
            return Some(if (l.v38 != l.v41) { 84 } else { 85 });
        }
        85 => {
            return Some(if (l.v8 != l.v38) { 86 } else { 90 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = ((l.v37.wrapping_add((4_i64.wrapping_mul(l.v36)))), l.v38);
            l.v38 = (((((l.v38 as i64) >> 32) << 32) | (((l.v38.wrapping_add(1_i64)) as u32) as i64)));
            l.v36 = (l.v36 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v8 != l.v38) { 88 } else { 89 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = ((l.v35.wrapping_add(2_i64)), l.v36);
            return None;
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            return Some(if (__readfsqword(&[4294962776_i64]) == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(7);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(100);
        }
        100 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa74ef0 | size=1309B | source=crates/kr-entity/src/tri_grid.rs:81
// attributed_module=kr_entity::tri_grid | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri_grid.rs:122 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a74ef0(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64) {
    let mut l = LocalsA74EF0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        i: 0_i64,
        si128: 0_i128,
        v10: 0_u64,
        v11: 0_u8,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i128,
        v19: 0_i64,
        v20: 0_i64,
        v22: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u8,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i64,
        v51: 0_i64,
        v53: 0_i64,
        v56: 0_i64,
        v58: 0_i64,
        v60: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v8: 0_i64,
        v9: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a74ef0_part0(&mut l, _pc),
            1 => sub_a74ef0_part1(&mut l, _pc),
            2 => sub_a74ef0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa75e50 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsA75E50 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: f64,
    i: i64,
    result: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i128,
    v103: i128,
    v104: i64,
    v105: bool,
    v106: bool,
    v108: i64,
    v109: u32,
    v11: i64,
    v111: u64,
    v113: i64,
    v115: bool,
    v116: i64,
    v118: i64,
    v119: u64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v140: i64,
    v141: i64,
    v15: f64,
    v16: i64,
    v17: f64,
    v18: i64,
    v19: f64,
    v20: i64,
    v21: f64,
    v22: i64,
    v23: u64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: bool,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: u32,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: u64,
    v51: i128,
    v53: i64,
    v54: u64,
    v56: u64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: u64,
    v63: u8,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: f64,
    v70: i64,
    v71: i64,
    v72: i64,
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
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: f64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa75e50 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a75e50_part0(l: &mut LocalsA75E50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a75620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v109 = (sub_a75620(&[(0_i64.wrapping_add(2_i64))]) as u32);
            l.v7 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a3 as i64).wrapping_sub((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v8 = (l.v7 as i64);
            return Some(if ((l.v7 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            l.v8 = 9223372036854775807_i64;
            return Some(2);
        }
        2 => {
            l.v9 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a3 as i64).wrapping_add((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v10 = (l.v9 as i64);
            return Some(if ((l.v9 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v10 = 9223372036854775807_i64;
            return Some(4);
        }
        4 => {
            l.v116 = l.v8;
            l.v128 = l.v10;
            return Some(if (l.v8 <= l.v10) { 5 } else { 73 });
        }
        5 => {
            l.v15 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a4 as i64).wrapping_sub((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v16 = (l.v15 as i64);
            return Some(if ((l.v15 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 6 } else { 7 });
        }
        6 => {
            l.v16 = 9223372036854775807_i64;
            return Some(7);
        }
        7 => {
            l.v17 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a4 as i64).wrapping_add((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v18 = (l.v17 as i64);
            return Some(if ((l.v17 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v18 = 9223372036854775807_i64;
            return Some(9);
        }
        9 => {
            l.v19 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a5 as i64).wrapping_sub((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v20 = (l.v19 as i64);
            return Some(if ((l.v19 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 10 } else { 11 });
        }
        10 => {
            l.v20 = 9223372036854775807_i64;
            return Some(11);
        }
        11 => {
            l.v118 = l.v20;
            l.v21 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((l.a5 as i64).wrapping_add((l.a6 as i64)))]); 0_i64 }).wrapping_mul(((0.03125_f64).to_bits() as i64)))]) as f64);
            l.v22 = (l.v21 as i64);
            return Some(if ((l.v21 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 12 } else { 13 });
        }
        12 => {
            l.v22 = 9223372036854775807_i64;
            return Some(13);
        }
        13 => {
            l.v127 = l.v16;
            l.v129 = l.v18;
            return Some(if ((l.v16 <= l.v18) && ((l.v118 <= l.v22) && ((l.a1.wrapping_add(9_i64)) != 0_i64))) { 14 } else { 72 });
        }
        14 => {
            l.v23 = ((l.a1.wrapping_add(10_i64)) as u64);
            l.v24 = ((l.a1.wrapping_add(11_i64)) as u64);
            l.v25 = ((l.v23 as i64) ^ 7816392313619706465_i64);
            l.v26 = (((l.v24 as i64) ^ 7237128888997146477_i64).wrapping_add(((l.v23 as i64) ^ 8317987319222330741_i64)));
            l.v27 = (l.v26 ^ ((((l.v24 as i64) ^ 7237128888997146477_i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v28 = ((l.v26 as u64).rotate_left(32_i64 as u32) as i64);
            l.v29 = ((l.v27 as u64).rotate_left(17_i64 as u32) as i64);
            l.v30 = ((l.a1.wrapping_add(6_i64)) as u64);
            l.v111 = ((l.a1.wrapping_add(7_i64)) as u64);
            l.v126 = ((__readfsqword(&[0_i64]).wrapping_sub(4568_i64)) as u64);
            l.v31 = ((l.v24 as i64) ^ 8387220255154660723_i64);
            l.v120 = l.v22;
            l.v119 = ((l.v30 as i64) as u64);
            l.v125 = l.v27;
            l.v124 = ((l.v23 as i64) ^ 7816392313619706465_i64);
            l.v123 = l.v28;
            l.v122 = l.v29;
            l.v121 = ((l.v24 as i64) ^ 8387220255154660723_i64);
            return Some(15);
        }
        15 => {
            l.v32 = l.v116;
            l.v33 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v105 = ((l.v33 as i64) != 0_i64);
            l.v34 = (l.v31 ^ l.v32);
            l.v35 = ((l.v31 ^ l.v32).wrapping_add(l.v25));
            l.v36 = (l.v35 ^ ((l.v34 as u64).rotate_left(16_i64 as u32) as i64));
            l.v37 = (l.v27.wrapping_add(l.v35));
            l.v132 = ((l.v37 as u64).rotate_left(32_i64 as u32) as i64);
            l.v38 = (l.v29 ^ l.v37);
            l.v134 = ((l.v28.wrapping_add(l.v36)) ^ ((l.v36 as u64).rotate_left(21_i64 as u32) as i64));
            l.v136 = l.v32;
            l.v39 = (l.v38.wrapping_add((l.v32 ^ (l.v28.wrapping_add(l.v36)))));
            l.v131 = ((l.v39 as u64).rotate_left(32_i64 as u32) as i64);
            l.v133 = (l.v39 ^ ((l.v38 as u64).rotate_left(13_i64 as u32) as i64));
            l.v130 = ((l.v133 as u64).rotate_left(17_i64 as u32) as i64);
            l.v40 = l.v127;
            l.v41 = ((l.v109 as i64) as u32);
            return Some(16);
        }
        16 => {
            l.v42 = l.v40;
            l.v135 = (l.v40.wrapping_add(1_i64));
            l.v106 = ((if (1_i64).overflowing_add(l.v40).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v43 = (l.v134 ^ l.v40);
            l.v44 = (l.v43.wrapping_add(l.v132));
            l.v45 = ((l.v43.wrapping_add(l.v132)) ^ ((l.v43 as u64).rotate_left(16_i64 as u32) as i64));
            l.v46 = (l.v133.wrapping_add(l.v44));
            l.v140 = ((l.v46 as u64).rotate_left(32_i64 as u32) as i64);
            l.v47 = (l.v130 ^ l.v46);
            l.v113 = ((l.v45.wrapping_add(l.v131)) ^ ((l.v45 as u64).rotate_left(21_i64 as u32) as i64));
            l.v137 = l.v42;
            l.v48 = (l.v47.wrapping_add((l.v42 ^ (l.v45.wrapping_add(l.v131)))));
            l.v139 = ((l.v48 as u64).rotate_left(32_i64 as u32) as i64);
            l.v141 = (l.v48 ^ ((l.v47 as u64).rotate_left(13_i64 as u32) as i64));
            l.v138 = ((l.v141 as u64).rotate_left(17_i64 as u32) as i64);
            l.v49 = l.v118;
            return Some(17);
        }
        17 => {
            l.v67 = l.v49;
            l.v108 = (l.v49.wrapping_add(1_i64));
            l.v115 = ((if (1_i64).overflowing_add(l.v49).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v68 = (l.v113 ^ l.v49);
            l.v69 = ((l.v113 ^ l.v49).wrapping_add(l.v140));
            l.v70 = (l.v69 ^ ((l.v68 as u64).rotate_left(16_i64 as u32) as i64));
            l.v71 = (l.v141.wrapping_add(l.v69));
            l.v72 = ((l.v71 as u64).rotate_left(32_i64 as u32) as i64);
            l.v73 = (l.v138 ^ l.v71);
            l.v74 = (((l.v70 as u64).rotate_left(21_i64 as u32) as i64) ^ ((l.v70.wrapping_add(l.v139)) ^ 1729382256910270464_i64));
            l.v75 = (l.v73.wrapping_add((l.v67 ^ (l.v70.wrapping_add(l.v139)))));
            l.v76 = (l.v74.wrapping_add(l.v72));
            l.v77 = (l.v75 ^ ((l.v73 as u64).rotate_left(13_i64 as u32) as i64));
            l.v78 = (l.v76 ^ ((l.v74 as u64).rotate_left(16_i64 as u32) as i64));
            l.v79 = (l.v77.wrapping_add(l.v76));
            l.v80 = (l.v78.wrapping_add(((l.v75 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v81 = (l.v79 ^ ((l.v77 as u64).rotate_left(17_i64 as u32) as i64));
            l.v82 = (l.v80 ^ ((l.v78 as u64).rotate_left(21_i64 as u32) as i64));
            l.v83 = (l.v81.wrapping_add((l.v80 ^ 1729382256910270464_i64)));
            l.v84 = (l.v82.wrapping_add((((l.v79 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v85 = (l.v83 ^ ((l.v81 as u64).rotate_left(13_i64 as u32) as i64));
            l.v86 = (l.v84 ^ ((l.v82 as u64).rotate_left(16_i64 as u32) as i64));
            l.v87 = (l.v85.wrapping_add(l.v84));
            l.v88 = (l.v86.wrapping_add(((l.v83 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v89 = (l.v87 ^ ((l.v85 as u64).rotate_left(17_i64 as u32) as i64));
            l.v90 = (l.v88 ^ ((l.v86 as u64).rotate_left(21_i64 as u32) as i64));
            l.v91 = (l.v89.wrapping_add(l.v88));
            l.v92 = (l.v90.wrapping_add(((l.v87 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v93 = (l.v91 ^ ((l.v89 as u64).rotate_left(13_i64 as u32) as i64));
            l.v94 = (l.v92 ^ ((l.v90 as u64).rotate_left(16_i64 as u32) as i64));
            l.v95 = (l.v93.wrapping_add(l.v92));
            l.v96 = (l.v94.wrapping_add(((l.v91 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v97 = (l.v95 ^ ((l.v93 as u64).rotate_left(17_i64 as u32) as i64));
            l.v98 = (l.v96 ^ ((l.v94 as u64).rotate_left(21_i64 as u32) as i64));
            l.v99 = (l.v98.wrapping_add(((l.v95 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v100 = ((l.v97.wrapping_add(l.v96)) ^ ((l.v97 as u64).rotate_left(13_i64 as u32) as i64));
            l.v101 = (l.v99 ^ ((l.v98 as u64).rotate_left(16_i64 as u32) as i64));
            let _ = (0_i64, (l.v100.wrapping_add(l.v99)));
            l.v56 = ((0_i64 ^ (((l.v101 as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v100 as u64).rotate_left(17_i64 as u32) as i64) ^ ((0_i64 as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v102 = (_mm_cvtsi32_si128(&[((l.v56 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v103 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v102 as i64), (l.v102 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 28 });
        }
        19 => {
            l.v50 = (((l.v111 as i64) & (l.v56 as i64)) as u64);
            l.v51 = (_mm_loadu_si128(&[((l.v30 as i64).wrapping_add((l.v50 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v51 as i64), (l.v103 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 21 } else { 23 });
        }
        20 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(18);
        }
        21 => {
            return Some(28);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v51 as i64), -1_i64])]) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(68);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v56 = ((l.i.wrapping_add(((l.v50 as i64).wrapping_add(16_i64)))) as u64);
            return Some(18);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if true { 30 } else { 39 });
        }
        30 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v53 = (-48_i64.wrapping_mul(((l.v111 as i64) & ((l.v50 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v136 == ((l.v30 as i64).wrapping_add((l.v53.wrapping_sub(48_i64))))) { 31 } else { 35 });
        }
        31 => {
            l.v54 = (((l.v30 as i64).wrapping_add(l.v53)) as u64);
            return Some(if ((l.v137 == ((l.v54 as i64).wrapping_sub(40_i64))) && (l.v67 == ((l.v54 as i64).wrapping_sub(32_i64)))) { 32 } else { 34 });
        }
        32 => {
            return Some(39);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(24);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(29);
        }
        39 => {
            l.v58 = ((l.v54 as i64).wrapping_sub(8_i64));
            return Some(if (l.v58 != 0_i64) { 40 } else { 67 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa75e50 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a75e50_part1(l: &mut LocalsA75E50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3e40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v59 = ((l.v54 as i64).wrapping_sub(16_i64));
            l.v60 = (4_i64.wrapping_mul(l.v58));
            l.v61 = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if true { 43 } else { 63 });
        }
        43 => {
            l.v62 = ((l.v59.wrapping_add(l.v61)) as u64);
            l.v63 = (__readfsbyte(&[4294962768_i64]) as u8);
            return Some(if ((l.v63 as i64) != 0_i64) { 44 } else { 50 });
        }
        44 => {
            return Some(if ((l.v63 as i64) != 1_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_225610(&[0_i64]);
            return Some(46);
        }
        46 => {
            let _ = sub_182f040(&[0_i64, 0_i64]);
            l.v30 = ((l.v119 as i64) as u64);
            l.v22 = l.v120;
            l.v41 = ((l.v109 as i64) as u32);
            let _ = __writefsbyte(&[4294962768_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294962728_i64]) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(49);
        }
        49 => {
            return Some(54);
        }
        50 => {
            return Some(if (__readfsqword(&[4294962728_i64]) != 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(48);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = __writefsqword(&[4294962728_i64, -1_i64]);
            l.v64 = (__readfsqword(&[4294962760_i64]) as u64);
            return Some(if ((l.v64 as i64) <= (l.v62 as i64)) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(56);
        }
        56 => {
            l.v65 = (__readfsqword(&[4294962752_i64]) as u64);
            return Some(if (((l.v65 as i64).wrapping_add((4_i64.wrapping_mul((l.v62 as i64))))) != (l.v41 as i64)) { 57 } else { 59 });
        }
        57 => {
            return Some(63);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = __writefsqword(&[4294962728_i64, 0_i64]);
            l.v61 = (l.v61 as i64).wrapping_add(4_i64);
            return Some(if (l.v60 == l.v61) { 60 } else { 62 });
        }
        60 => {
            return Some(68);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(42);
        }
        63 => {
            let _ = (((l.v65 as i64).wrapping_add((4_i64.wrapping_mul((l.v62 as i64))))), (l.v41 as i64));
            let _ = __incfsqword(&[4294962728_i64]);
            l.v66 = (l.a2.wrapping_add(2_i64));
            return Some(if (l.v66 == l.a2) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_1a3e40(&[0_i64]);
            l.v30 = ((l.v119 as i64) as u64);
            l.v22 = l.v120;
            l.v41 = ((l.v109 as i64) as u32);
            return Some(65);
        }
        65 => {
            let _ = (((l.a2.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v66)))), (l.v62 as i64));
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v66.wrapping_add(1_i64)));
            l.v61 = (l.v61 as i64).wrapping_add(4_i64);
            return Some(if (l.v60 != l.v61) { 41 } else { 66 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v49 = l.v108;
            return Some(if ((l.v108 <= l.v22) && (!((l.v115 as i64) != 0_i64))) { 17 } else { 69 });
        }
        69 => {
            l.v40 = l.v135;
            return Some(if ((l.v135 <= l.v129) && (!((l.v106 as i64) != 0_i64))) { 16 } else { 70 });
        }
        70 => {
            l.v27 = l.v125;
            l.v25 = l.v124;
            l.v28 = l.v123;
            l.v29 = l.v122;
            l.v31 = l.v121;
            return Some(if ((l.v116 <= l.v128) && (!((l.v105 as i64) != 0_i64))) { 15 } else { 71 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v11 = (l.a1.wrapping_add(4_i64));
            l.v12 = ((l.a1.wrapping_add(5_i64)) as u64);
            l.v13 = (l.a2.wrapping_add(2_i64));
            l.result = (l.a2.wrapping_sub(l.v13));
            return Some(if ((l.v12 as i64) > l.result) { 74 } else { 75 });
        }
        74 => {
            l.v104 = (l.a1.wrapping_add(4_i64));
            let _ = sub_1a3c40(&[0_i64, (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(5_i64)), 0_i64, 0_i64]);
            l.v11 = l.v104;
            l.v13 = (l.a2.wrapping_add(2_i64));
            return Some(80);
        }
        75 => {
            return Some(if ((l.v12 as i64) == 0_i64) { 76 } else { 79 });
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = ((l.a2.wrapping_add(2_i64)), ((l.v12 as i64).wrapping_add(l.v13)));
            l._ret = l.result;
            return None;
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

// split-helper 3/3 | addr=0xa75e50 | source=crates/kr-entity/src/tri_grid.rs:81 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a75e50_part2(l: &mut LocalsA75E50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.result = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a2.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v13))))]); 0_i64 }), 0_i64, (0_i64.wrapping_mul((l.v12 as i64)))]);
            return Some(77);
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa75e50 | size=2030B | source=crates/kr-entity/src/tri_grid.rs:81
// attributed_module=kr_entity::tri_grid | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri_grid.rs:81 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a75e50(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64) -> i64 {
    let mut l = LocalsA75E50 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_i64,
        result: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i64,
        v105: false,
        v106: false,
        v108: 0_i64,
        v109: 0_u32,
        v11: 0_i64,
        v111: 0_u64,
        v113: 0_i64,
        v115: false,
        v116: 0_i64,
        v118: 0_i64,
        v119: 0_u64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v15: 0.0_f64,
        v16: 0_i64,
        v17: 0.0_f64,
        v18: 0_i64,
        v19: 0.0_f64,
        v20: 0_i64,
        v21: 0.0_f64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: false,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_u32,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u64,
        v51: 0_i128,
        v53: 0_i64,
        v54: 0_u64,
        v56: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_u8,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0.0_f64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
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
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a75e50_part0(&mut l, _pc),
            1 => sub_a75e50_part1(&mut l, _pc),
            2 => sub_a75e50_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa74cc0 | size=550B | source=crates/kr-entity/src/tri_grid.rs:155
// attributed_module=kr_entity::tri_grid | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri_grid.rs:155 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a74cc0(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: i128, mut a7: i128, mut a8: f64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: u64 = 0_u64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i8 = 0_i8;
    let mut v22: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: i32 = 0_i32;
    let mut v27: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: f64 = 0.0_f64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: i128 = 0_i128;
    let mut v8: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a74ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a75410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v8 = ((a2.wrapping_add(16_i64)) as u64);
                _pc = if ((v8 as i64) != 0_i64) { 1 } else { 19 };
            }
            1 => {
                v27 = 0_i64;
                ptr = 0_i64;
                v29 = 0_i64;
                v32 = ((a3 as i64) as f64);
                v33 = ((a4 as i64) as f64);
                v30 = ((a7 as i64) as i128);
                let _ = sub_a74ef0(&[0_i64, 0_i64]);
                v31 = v27;
                v10 = ptr;
                _pc = if (v29 != 0_i64) { 2 } else { 12 };
            }
            2 => {
                v24 = (({ let _d = (a8 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
                v11 = (4_i64.wrapping_mul(v29));
                v12 = (a2.wrapping_add(8_i64));
                v30 = (_mm_div_pd(&[0_i64, _mm_unpacklo_pd(&[(a6 as i64), (v30 as i64)])]) as i128);
                v34 = (_mm_unpackhi_pd(&[(v30 as i64), (v30 as i64)]) as i128);
                v13 = 0_i64;
                v22 = (((0.0_f64).to_bits() as i64) as f64);
                v19 = (0_i64 as i8);
                v14 = ((a5 as i64) as f64);
                _pc = 3;
            }
            3 => {
                v15 = ((v10.wrapping_add(v13)) as u64);
                _pc = if ((v8 as i64) <= (v15 as i64)) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_172658(&[(0_i64.wrapping_add(v13)), 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                v16 = (sub_a75410(&[(0_i64.wrapping_add((144_i64.wrapping_mul((v15 as i64))))), 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, (0_i64.wrapping_add(0_i64))]) as f64);
                _pc = if (((v16 as i64) == ((0.0_f64).to_bits() as i64)) || ((v16 as i64) > ((1.0_f64).to_bits() as i64))) { 6 } else { 7 };
            }
            6 => {
                v14 = ((a5 as i64) as f64);
                _pc = 10;
            }
            7 => {
                v14 = ((a5 as i64) as f64);
                _pc = if (((v22 as i64) == ((0.0_f64).to_bits() as i64)) || ((v22 as i64) > (v16 as i64))) { 8 } else { 9 };
            }
            8 => {
                v19 = (1_i64 as i8);
                v25 = ((v15 as i64) as i32);
                v22 = ((v16 as i64) as f64);
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v13 = (v13 as i64).wrapping_add(4_i64);
                _pc = if (v11 != v13) { 3 } else { 11 };
            }
            11 => {
                _pc = 13;
            }
            12 => {
                v22 = (((0.0_f64).to_bits() as i64) as f64);
                v19 = (0_i64 as i8);
                _pc = 13;
            }
            13 => {
                _pc = if (v31 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = free(&[0_i64]);
                _pc = 15;
            }
            15 => {
                _pc = if (((v19 as i64) & 1_i64) != 0_i64) { 16 } else { 17 };
            }
            16 => {
                v17 = a1;
                let _ = ((a1.wrapping_add(8_i64)), (v25 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v22 as i64));
                v18 = 1_i64;
                _pc = 18;
            }
            17 => {
                v18 = 0_i64;
                v17 = a1;
                _pc = 18;
            }
            18 => {
                let _ = (v17, v18);
                _pc = 20;
            }
            19 => {
                let _ = (a1, 0_i64);
                _pc = 20;
            }
            20 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa75410 | size=514B | source=crates/kr-entity/src/tri_grid.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a75410(mut a1: i64, mut a2: i128, mut a3: i128, mut a4: i128, mut a5: i128, mut a6: i128, mut a7: f64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: f64 = 0.0_f64;
    let mut v28: i128 = 0_i128;
    let mut v29: f64 = 0.0_f64;
    let mut v30: i128 = 0_i128;
    let mut v31: f64 = 0.0_f64;
    let mut v32: f64 = 0.0_f64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let COERCE_LONG_DOUBLE = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    // long double v21;
    // long double v33;
    v7 = (_mm_div_pd(&[0_i64, _mm_unpacklo_pd(&[(a6 as i64), (a5 as i64)])]) as i128);
    v8 = (0_i64 as i128);
    let _ = (((v8 as i64).wrapping_add(0_i64)), ({ let _d = (a7 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
    v9 = ((a1.wrapping_add(16_i64)) as i128);
    v10 = ((a1.wrapping_add(24_i64)) as i128);
    v11 = (_mm_sub_pd(&[(a1.wrapping_add(40_i64)), (v9 as i64)]) as i128);
    v12 = (_mm_sub_pd(&[(a1.wrapping_add(48_i64)), (v10 as i64)]) as i128);
    v13 = (_mm_sub_pd(&[(a1.wrapping_add(64_i64)), (v9 as i64)]) as i128);
    v14 = (_mm_sub_pd(&[(a1.wrapping_add(72_i64)), _mm_unpackhi_pd(&[(v9 as i64), (v10 as i64)])]) as i128);
    let _ = (((v15 as i64).wrapping_add(1_i64)), ((v14 as i64).wrapping_add(1_i64)));
    let _ = (((v15 as i64).wrapping_add(0_i64)), ((v13 as i64).wrapping_add(0_i64)));
    v16 = (_mm_mul_pd(&[(v15 as i64), (v7 as i64)]) as i128);
    v17 = ((((v16 as i64).wrapping_add(0_i64)).wrapping_sub((_mm_unpackhi_pd(&[(v16 as i64), (v16 as i64)]).wrapping_add(0_i64)))) as f64);
    v18 = (_mm_sub_pd(&[_mm_mul_pd(&[_mm_shuffle_pd(&[(v7 as i64), (v8 as i64), 1_i64]), (v14 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(v8 as i64), (v7 as i64)]), (v13 as i64)])]) as i128);
    v19 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(v12 as i64), (v11 as i64), 1_i64]), (v18 as i64)]) as i128);
    v20 = (((_mm_unpackhi_pd(&[(v19 as i64), (v19 as i64)]).wrapping_add(0_i64)).wrapping_add(((((v12 as i64).wrapping_add(0_i64)).wrapping_mul((v17 as i64))).wrapping_add(((v19 as i64).wrapping_add(0_i64)))))) as f64);
    let _ = (0_i64, 0_i64);
    if (fabs(&[(v20 as i64)]) < ((1.0e-12_f64).to_bits() as i64)) {
        return 0_i64;
    }
    v23 = (({ let _d = (v20 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
    v24 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[(a2 as i64), (a4 as i64)]), (v9 as i64)]) as i128);
    v25 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[(a4 as i64), (a3 as i64)]), (v10 as i64)]) as i128);
    v26 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(v25 as i64), (v24 as i64), 1_i64]), (v18 as i64)]) as i128);
    v27 = (((((_mm_unpackhi_pd(&[(v24 as i64), (v24 as i64)]).wrapping_add(0_i64)).wrapping_mul((v17 as i64))).wrapping_add(((_mm_unpackhi_pd(&[(v26 as i64), (v26 as i64)]).wrapping_add(0_i64)).wrapping_add(((v26 as i64).wrapping_add(0_i64)))))).wrapping_mul(({ let _d = (v20 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))) as f64);
    let _ = (0_i64, 0_i64);
    if ((v27 as i64) < ((0.0_f64).to_bits() as i64)) {
        return 0_i64;
    }
    if ((v27 as i64) > ((1.0_f64).to_bits() as i64)) {
        return 0_i64;
    }
    v28 = (_mm_sub_pd(&[_mm_mul_pd(&[(v24 as i64), (v12 as i64)]), _mm_mul_pd(&[(v25 as i64), (v11 as i64)])]) as i128);
    v29 = ((((_mm_unpackhi_pd(&[(v25 as i64), (v25 as i64)]).wrapping_add(0_i64)).wrapping_mul(((v11 as i64).wrapping_add(0_i64)))).wrapping_sub(((_mm_unpackhi_pd(&[(v12 as i64), (v12 as i64)]).wrapping_add(0_i64)).wrapping_mul(((v24 as i64).wrapping_add(0_i64)))))) as f64);
    v30 = (_mm_mul_pd(&[(v7 as i64), (v28 as i64)]) as i128);
    v31 = ((((_mm_unpackhi_pd(&[(v30 as i64), (v30 as i64)]).wrapping_add(0_i64)).wrapping_add(((((v8 as i64).wrapping_add(0_i64)).wrapping_mul((v29 as i64))).wrapping_add(((v30 as i64).wrapping_add(0_i64)))))).wrapping_mul((v23 as i64))) as f64);
    let _ = (0_i64, 0_i64);
    if (((v31 as i64) < ((0.0_f64).to_bits() as i64)) || (((v27 as i64).wrapping_add((v31 as i64))) > ((1.0_f64).to_bits() as i64))) {
        return 0_i64;
    }
    v32 = (((((v13 as i64).wrapping_add(0_i64)).wrapping_mul((_mm_unpackhi_pd(&[(v28 as i64), (v28 as i64)]).wrapping_add(0_i64)))).wrapping_add(((v29 as i64).wrapping_mul(((v14 as i64).wrapping_add(0_i64)))))) as f64);
    let _ = (0_i64, COERCE_LONG_DOUBLE(&[_mm_unpackhi_pd(&[(v14 as i64), (v14 as i64)])]));
    let _ = (0_i64, fmax(&[(((0_i64.wrapping_mul(((v28 as i64).wrapping_add(0_i64)))).wrapping_add((v32 as i64))).wrapping_mul((v23 as i64))), ((0.0_f64).to_bits() as i64)]));
    return 0_i64;
    0_i64
}

// split-locals | addr=0xa757e0 | source=crates/kr-entity/src/tri_grid.rs:? | blocks=79 | chunks=2
#[allow(dead_code)]
struct LocalsA757E0 {
    a1: i64,
    a10: i64,
    a11: i64,
    a12: i64,
    a13: i64,
    a2: i64,
    a3: f64,
    a4: i128,
    a5: i128,
    a6: i128,
    a7: i128,
    a8: i128,
    a9: i128,
    result: bool,
    v100: i128,
    v101: i64,
    v102: i128,
    v103: i64,
    v105: i128,
    v106: i64,
    v108: i64,
    v110: i128,
    v111: i128,
    v112: f64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v13: i64,
    v14: u64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: f64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: f64,
    v39: i128,
    v40: i64,
    v41: f64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: f64,
    v50: i64,
    v51: f64,
    v52: i64,
    v53: f64,
    v54: i128,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i128,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: i128,
    v65: i128,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i128,
    v70: u8,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: f64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i64,
    v80: i128,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: f64,
    v85: f64,
    v86: i128,
    v87: f64,
    v88: i64,
    v89: u64,
    v90: i64,
    v91: i64,
    v93: f64,
    v95: i128,
    v97: i64,
    v99: i128,
    _ret: bool,
}

// split-helper 1/2 | addr=0xa757e0 | source=crates/kr-entity/src/tri_grid.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a757e0_part0(l: &mut LocalsA757E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnlt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            l.v13 = (((l.a3 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64);
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((if ((((l.a3 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v14 = (((((l.a4 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) as u64);
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | (((l.v13 | (if (((((l.a4 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 1_i64 } else { 0_i64 })) as u8) as i64))) as u64);
            return Some(if (((l.v14 as i64) | (if (((((l.a5 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = (1_i64 != 0_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v22 = (sub_1fa22b0(&[l.a1, l.a2, l.v13, (l.v14 as i64), l.a12, l.a13, ({ let _d = ((l.a9 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_div(_d) } })]) as f64);
            l.v23 = (l.v22 as i64);
            return Some(if ((l.v22 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 4 } else { 5 });
        }
        4 => {
            l.v23 = 9223372036854775807_i64;
            return Some(5);
        }
        5 => {
            l.v30 = (sub_1fa22b0(&[l.v18, l.v19, l.v16, l.v17, l.v20, l.v21, ({ let _d = ((l.a9 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.a4 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]) as f64);
            l.v31 = (l.v30 as i64);
            return Some(if ((l.v30 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 6 } else { 7 });
        }
        6 => {
            l.v31 = 9223372036854775807_i64;
            return Some(7);
        }
        7 => {
            l.v38 = (sub_1fa22b0(&[l.v26, l.v27, l.v24, l.v25, l.v28, l.v29, ({ let _d = ((l.a9 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.a5 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]) as f64);
            l.v40 = (l.v38 as i64);
            return Some(if ((l.v38 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v40 = 9223372036854775807_i64;
            return Some(9);
        }
        9 => {
            l.v41 = (((((l.a8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.a8 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.a7 as i64).wrapping_add(0_i64)).wrapping_mul(((l.a7 as i64).wrapping_add(0_i64)))).wrapping_add((((l.a6 as i64).wrapping_add(0_i64)).wrapping_mul(((l.a6 as i64).wrapping_add(0_i64)))))))) as f64);
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), sqrt(&[(l.v41 as i64)]));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v32 = (((((l.v32 as i64) >> 8) << 8) | (((if ((l.v41 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if ((((((l.v39 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) && ((l.v41 as i64) != ((0.0_f64).to_bits() as i64))) { 10 } else { 73 });
        }
        10 => {
            l.v42 = ((l.a3 as i64) as i128);
            let _ = (((l.v42 as i64).wrapping_add(0_i64)), ((l.a3 as i64).wrapping_add(((l.a6 as i64).wrapping_add(0_i64)))));
            l.v100 = ((l.v39 as i64) as i128);
            l.v105 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(l.a6 as i64), (l.v42 as i64)]), _mm_unpacklo_pd(&[(l.v39 as i64), (l.a9 as i64)])]) as i128);
            l.v49 = (sub_1fa22b0(&[l.v34, l.v35, l.v32, l.v33, l.v36, l.v37, (_mm_unpackhi_pd(&[(l.v105 as i64), (l.v105 as i64)]).wrapping_add(0_i64))]) as f64);
            l.v50 = (l.v49 as i64);
            return Some(if ((l.v49 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 11 } else { 12 });
        }
        11 => {
            l.v50 = 9223372036854775807_i64;
            return Some(12);
        }
        12 => {
            l.v111 = (_mm_unpacklo_pd(&[(l.a9 as i64), (l.a9 as i64)]) as i128);
            l.v102 = (_mm_div_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(l.a7 as i64), (l.a8 as i64)]), _mm_unpacklo_pd(&[(l.a4 as i64), (l.a5 as i64)])]), (l.v111 as i64)]) as i128);
            l.v51 = (sub_1fa22b0(&[l.v45, l.v46, l.v43, l.v44, l.v47, l.v48, ((l.v102 as i64).wrapping_add(0_i64))]) as f64);
            l.v52 = (l.v51 as i64);
            return Some(if ((l.v51 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 13 } else { 14 });
        }
        13 => {
            l.v52 = 9223372036854775807_i64;
            return Some(14);
        }
        14 => {
            l.v53 = ((_mm_unpackhi_pd(&[(l.v102 as i64), (l.v102 as i64)]).wrapping_add(0_i64)) as f64);
            l.result = (0_i64 != 0_i64);
            l.v56 = (l.v53 as i64);
            return Some(if ((l.v53 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 15 } else { 16 });
        }
        15 => {
            l.v56 = 9223372036854775807_i64;
            return Some(16);
        }
        16 => {
            l.v57 = (l.v23.wrapping_sub(l.v50));
            return Some(if ((l.v23.wrapping_sub(l.v50)) < 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v57 = (l.v50.wrapping_sub(l.v23));
            return Some(18);
        }
        18 => {
            l.v58 = (l.v31.wrapping_sub(l.v52));
            return Some(if ((l.v31.wrapping_sub(l.v52)) < 0_i64) { 19 } else { 20 });
        }
        19 => {
            l.v58 = (l.v52.wrapping_sub(l.v31));
            return Some(20);
        }
        20 => {
            l.v59 = (l.v40.wrapping_sub(l.v56));
            return Some(if ((l.v40.wrapping_sub(l.v56)) < 0_i64) { 21 } else { 22 });
        }
        21 => {
            l.v59 = (l.v56.wrapping_sub(l.v40));
            return Some(22);
        }
        22 => {
            let _ = (((l.v60 as i64).wrapping_add(1_i64)), ((l.a9 as i64).wrapping_add(1_i64)));
            let _ = (((l.v61 as i64).wrapping_add(1_i64)), ((l.a5 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v57.wrapping_add((l.v58.wrapping_add(l.v59)))) <= 999_i64) { 23 } else { 72 });
        }
        23 => {
            l.v62 = l.v52;
            l.v63 = l.v50;
            l.v64 = (_mm_unpacklo_pd(&[(l.a8 as i64), (l.a7 as i64)]) as i128);
            l.v65 = (_mm_unpacklo_pd(&[(l.v100 as i64), (l.v100 as i64)]) as i128);
            l.v66 = l.v23;
            return Some(if (l.v50 < l.v23) { 24 } else { 25 });
        }
        24 => {
            l.v66 = l.v50;
            return Some(25);
        }
        25 => {
            l.v97 = l.v66;
            return Some(if (l.v50 <= l.v23) { 26 } else { 27 });
        }
        26 => {
            l.v63 = l.v23;
            return Some(27);
        }
        27 => {
            l.v67 = l.v31;
            return Some(if (l.v52 < l.v31) { 28 } else { 29 });
        }
        28 => {
            l.v67 = l.v52;
            return Some(29);
        }
        29 => {
            l.v103 = l.v67;
            return Some(if (l.v52 <= l.v31) { 30 } else { 31 });
        }
        30 => {
            l.v62 = l.v31;
            return Some(31);
        }
        31 => {
            l.v68 = l.v40;
            return Some(if (l.v56 < l.v40) { 32 } else { 33 });
        }
        32 => {
            l.v68 = l.v56;
            return Some(33);
        }
        33 => {
            l.v101 = l.v68;
            return Some(if (l.v56 <= l.v40) { 34 } else { 35 });
        }
        34 => {
            l.v56 = l.v40;
            return Some(35);
        }
        35 => {
            l.v69 = (_mm_div_pd(&[(l.v64 as i64), (l.v65 as i64)]) as i128);
            l.v70 = (_mm_movemask_pd(&[_mm_cmpnlt_pd(&[(l.v69 as i64), 0_i64])]) as u8);
            l.v71 = 0_i64;
            l.v72 = ((l.v70 as i64) & 1_i64);
            l.v73 = 0_i64;
            return Some(if (((l.v105 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 36 } else { 37 });
        }
        36 => {
            l.v74 = (((l.a3 as i64).wrapping_sub((l.v23.wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(38);
        }
        37 => {
            l.v74 = ((((l.v23.wrapping_add(1_i64)).wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))).wrapping_sub((l.a3 as i64))) as f64);
            return Some(38);
        }
        38 => {
            let _ = (((l.v76 as i64).wrapping_add(1_i64)), ((l.a4 as i64).wrapping_add(1_i64)));
            l.v71 = (((((l.v71 as i64) >> 8) << 8) | (((if (((l.v70 as i64) & 2_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v77 = (_mm_and_pd(&[0_i64, (l.v105 as i64)]) as i128);
            return Some(if (((l.v70 as i64).wrapping_shr((1_i64 as u32))) != 0_i64) { 39 } else { 40 });
        }
        39 => {
            l.v78 = (0_i64 as i128);
            let _ = ((l.v78 as i64), (((l.v31.wrapping_add(1_i64)).wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.a4 as i64).wrapping_add(0_i64)))));
            l.v76 = ((l.v78 as i64) as i128);
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa757e0 | source=crates/kr-entity/src/tri_grid.rs:? | blocks=40..79
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a757e0_part1(l: &mut LocalsA757E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1a3eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v76 as i64), (((l.a4 as i64).wrapping_add(0_i64)).wrapping_sub((l.v31.wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))))));
            return Some(41);
        }
        41 => {
            l.v79 = l.v101;
            l.v80 = (_mm_and_pd(&[_mm_unpackhi_pd(&[(l.v69 as i64), (l.v69 as i64)]), 0_i64]) as i128);
            return Some(if (((l.v70 as i64) & 1_i64) != 0_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = ((l.v54 as i64), (((l.v40.wrapping_add(1_i64)).wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))).wrapping_sub(((l.a5 as i64).wrapping_add(0_i64)))));
            l.v61 = ((l.v54 as i64) as i128);
            return Some(44);
        }
        43 => {
            let _ = ((l.v54 as i64), (l.v40.wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))));
            let _ = ((l.v61 as i64), (((l.a5 as i64).wrapping_add(0_i64)).wrapping_sub((l.v54 as i64))));
            return Some(44);
        }
        44 => {
            l.v81 = l.v103;
            l.v82 = ((l.v72.wrapping_sub(1_i64)) | 1_i64);
            l.v73 = (((((l.v73 as i64) >> 8) << 8) | (((if (((l.v105 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v83 = ((2_i64.wrapping_mul(l.v73)).wrapping_sub(1_i64));
            l.v108 = ((2_i64.wrapping_mul(l.v71)).wrapping_sub(1_i64));
            l.v84 = (({ let _d = ((l.v77 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v74 as i64).wrapping_div(_d) } }) as f64);
            let _ = ((l.v76 as i64), ({ let _d = ((l.v80 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v76 as i64).wrapping_div(_d) } }));
            l.v85 = (fabs(&[((l.v69 as i64).wrapping_add(0_i64))]) as f64);
            let _ = ((l.v61 as i64), ({ let _d = (l.v85 as i64); if _d == 0 { 0_i64 } else { (l.v61 as i64).wrapping_div(_d) } }));
            let _ = ((l.v60 as i64), ({ let _d = fmax(&[(l.v85 as i64), ((2.220446049250313e-16_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { ((l.a9 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v86 = (_mm_div_pd(&[(l.v111 as i64), _mm_max_pd(&[_mm_unpacklo_pd(&[(l.v77 as i64), (l.v80 as i64)]), 0_i64])]) as i128);
            l.v87 = ((_mm_unpackhi_pd(&[(l.v86 as i64), (l.v86 as i64)]).wrapping_add(0_i64)) as f64);
            l.v88 = 0_i64;
            l.v89 = (0_i64 as u64);
            l.v90 = l.v97;
            return Some(45);
        }
        45 => {
            return Some(if true { 46 } else { 71 });
        }
        46 => {
            return Some(if ((l.v23 > l.v63) || ((l.v31 < l.v81) || ((l.v31 > l.v62) || (l.v40 < l.v79)))) { 47 } else { 49 });
        }
        47 => {
            l._ret = (1_i64 != 0_i64);
            return None;
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.result = ((if (l.v40 > l.v56) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v40 > l.v56) { 50 } else { 52 });
        }
        50 => {
            l._ret = ((if ((l.v40 > l.v56) || ((l.v89 as i64) < 1000_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return None;
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v93 = ((l.v84 as i64) as f64);
            l.v99 = ((l.v76 as i64) as i128);
            return Some(if ((l.v89 as i64) == 1000_i64) { 53 } else { 55 });
        }
        53 => {
            l._ret = ((l.result as i64) != 0_i64);
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if ((l.v89 as i64) == l.a1) { 56 } else { 57 });
        }
        56 => {
            l.v114 = l.v82;
            l.v95 = ((l.v60 as i64) as i128);
            l.v110 = ((l.v61 as i64) as i128);
            l.v106 = l.v63;
            l.v116 = l.v62;
            l.v115 = l.v56;
            l.v113 = l.v83;
            l.v112 = (((l.v86 as i64).wrapping_add(0_i64)) as f64);
            let _ = sub_1a3eb0(&[l.a1, ((l.v86 as i64).wrapping_add(0_i64)), ((l.v80 as i64).wrapping_add(0_i64)), (l.v54 as i64), (l.v60 as i64)]);
            let _ = (((l.v86 as i64).wrapping_add(0_i64)), (l.v112 as i64));
            l.v83 = l.v113;
            l.v82 = l.v114;
            l.v79 = l.v101;
            l.v81 = l.v103;
            l.v90 = l.v97;
            l.v56 = l.v115;
            l.v62 = l.v116;
            l.v63 = l.v106;
            l.v61 = ((l.v110 as i64) as i128);
            l.v60 = ((l.v95 as i64) as i128);
            return Some(57);
        }
        57 => {
            l.v91 = (l.a1.wrapping_add(1_i64));
            let _ = ((l.v91.wrapping_add(l.v88)), l.v23);
            let _ = ((l.v91.wrapping_add((l.v88.wrapping_add(8_i64)))), l.v31);
            let _ = ((l.v91.wrapping_add((l.v88.wrapping_add(16_i64)))), l.v40);
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            l.v76 = ((l.v99 as i64) as i128);
            l.v84 = ((l.v93 as i64) as f64);
            return Some(if ((l.v99 as i64) <= (l.v93 as i64)) { 58 } else { 62 });
        }
        58 => {
            return Some(if ((l.v61 as i64) > (l.v99 as i64)) { 59 } else { 61 });
        }
        59 => {
            l.v31 = (l.v31 as i64).wrapping_add(l.v108);
            let _ = ((l.v76 as i64), ((l.v99 as i64).wrapping_add((l.v87 as i64))));
            return Some(67);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(66);
        }
        62 => {
            return Some(if ((l.v61 as i64) > (l.v93 as i64)) { 63 } else { 65 });
        }
        63 => {
            l.v23 = (l.v23 as i64).wrapping_add(l.v83);
            l.v84 = (((l.v93 as i64).wrapping_add(((l.v86 as i64).wrapping_add(0_i64)))) as f64);
            return Some(67);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v40 = (l.v40 as i64).wrapping_add(l.v82);
            let _ = ((l.v61 as i64), ((l.v61 as i64).wrapping_add((l.v60 as i64))));
            return Some(67);
        }
        67 => {
            l.v88 = (l.v88 as i64).wrapping_add(24_i64);
            return Some(if (l.v23 < l.v90) { 68 } else { 70 });
        }
        68 => {
            l._ret = (1_i64 != 0_i64);
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(45);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(77);
        }
        73 => {
            return Some(if (l.a1 == 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_1a3eb0(&[l.a1, (l.v41 as i64), ((0.0_f64).to_bits() as i64), ((l.a8 as i64).wrapping_add(0_i64)), ((l.a6 as i64).wrapping_add(0_i64))]);
            return Some(75);
        }
        75 => {
            l.v75 = (l.a1.wrapping_add(1_i64));
            let _ = (l.v75, l.v23);
            let _ = ((l.v75.wrapping_add(1_i64)), l.v31);
            let _ = ((l.v75.wrapping_add(2_i64)), l.v40);
            let _ = ((l.a1.wrapping_add(2_i64)), 1_i64);
            l._ret = (1_i64 != 0_i64);
            return None;
        }
        76 => {
            return Some(77);
        }
        77 => {
            l._ret = ((l.result as i64) != 0_i64);
            return None;
        }
        78 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa757e0 | size=1636B | source=crates/kr-entity/src/tri_grid.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a757e0(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: i128, mut a5: i128, mut a6: i128, mut a7: i128, mut a8: i128, mut a9: i128, mut a10: i64, mut a11: i64, mut a12: i64, mut a13: i64) -> bool {
    let mut l = LocalsA757E0 {
        a1,
        a10,
        a11,
        a12,
        a13,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        result: false,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i64,
        v105: 0_i128,
        v106: 0_i64,
        v108: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0.0_f64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0.0_f64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_i128,
        v40: 0_i64,
        v41: 0.0_f64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0.0_f64,
        v50: 0_i64,
        v51: 0.0_f64,
        v52: 0_i64,
        v53: 0.0_f64,
        v54: 0_i128,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i128,
        v70: 0_u8,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i64,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0.0_f64,
        v85: 0.0_f64,
        v86: 0_i128,
        v87: 0.0_f64,
        v88: 0_i64,
        v89: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v93: 0.0_f64,
        v95: 0_i128,
        v97: 0_i64,
        v99: 0_i128,
        _ret: false,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a757e0_part0(&mut l, _pc),
            1 => sub_a757e0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
