// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/anim.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8f7970 | source=crates/kr-assets/src/anim.rs:43 | blocks=75 | chunks=2
#[allow(dead_code)]
struct Locals8F7970 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: i128,
    result: u64,
    v10: u64,
    v11: i64,
    v13: u64,
    v14: i32,
    v15: i64,
    v16: bool,
    v17: i128,
    v18: f32,
    v19: u64,
    v20: i128,
    v21: f32,
    v22: f32,
    v23: i128,
    v24: i64,
    v25: u64,
    v26: i64,
    v27: i128,
    v28: u64,
    v29: i128,
    v30: f32,
    v31: f32,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: f32,
    v39: i128,
    v40: u64,
    v41: u64,
    v42: f32,
    v43: f32,
    v6: i64,
    v7: u64,
    v8: i128,
    v9: f32,
    _ret: u64,
}

// split-helper 1/2 | addr=0x8f7970 | source=crates/kr-assets/src/anim.rs:43 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7970_part0(l: &mut Locals8F7970, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v6 = (l.a2.wrapping_add(8_i64));
            l.v7 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v8 = (0_i64 as i128);
            return Some(if (((l.v7 as i64) == 0_i64) || ({ let _ = ({ l.v9 = (l.v6 as f32); (l.v9 as i64) }); (l.v6 >= ((l.a5 as i64).wrapping_add(0_i64))) })) { 1 } else { 3 });
        }
        1 => {
            l.result = (0_i64 as u64);
            l.v13 = (0_i64 as u64);
            return Some(33);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (((l.a5 as i64).wrapping_add(0_i64)) >= (l.v6.wrapping_add(((l.v7 as i64).wrapping_sub(1_i64))))) { 4 } else { 6 });
        }
        4 => {
            l.result = (((l.v7 as i64).wrapping_sub(1_i64)) as u64);
            l.v13 = (((l.v7 as i64).wrapping_sub(1_i64)) as u64);
            return Some(33);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((l.v7 as i64) == 1_i64) { 7 } else { 11 });
        }
        7 => {
            l.v10 = (0_i64 as u64);
            l.v11 = 1_i64;
            return Some(if (((l.a5 as i64).wrapping_add(0_i64)) >= (l.v9 as i64)) { 8 } else { 10 });
        }
        8 => {
            return Some(17);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(23);
        }
        11 => {
            l.v40 = (0_i64 as u64);
            l.v41 = ((l.v7 as i64) as u64);
            return Some(12);
        }
        12 => {
            l.v10 = ((((l.v41 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((l.v40 as i64))) as u64);
            return Some(if ((l.v6.wrapping_add((l.v10 as i64))) > ((l.a5 as i64).wrapping_add(0_i64))) { 13 } else { 14 });
        }
        13 => {
            l.v10 = ((l.v40 as i64) as u64);
            return Some(14);
        }
        14 => {
            l.v41 = ((l.v41 as i64).wrapping_sub(((l.v41 as i64).wrapping_shr((1_i64 as u32)))) as u64);
            l.v40 = ((l.v10 as i64) as u64);
            return Some(if ((l.v41 as i64) > 1_i64) { 12 } else { 15 });
        }
        15 => {
            l.v9 = ((l.v6.wrapping_add((l.v10 as i64))) as f32);
            l.v11 = 1_i64;
            return Some(if (((l.a5 as i64).wrapping_add(0_i64)) >= (l.v9 as i64)) { 16 } else { 22 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.v9 as i64) >= ((l.a5 as i64).wrapping_add(0_i64))) { 18 } else { 20 });
        }
        18 => {
            l.result = ((l.v10 as i64) as u64);
            l.v13 = ((l.v10 as i64) as u64);
            return Some(33);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(26);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if ((l.v9 as i64) >= ((l.a5 as i64).wrapping_add(0_i64))) { 24 } else { 25 });
        }
        24 => {
            l.v11 = 0_i64;
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v13 = ((l.v11.wrapping_add(((l.v10 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if ((l.v13 as i64) >= (l.v7 as i64)) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_172658(&[(l.v11.wrapping_add(((l.v10 as i64).wrapping_sub(1_i64)))), (l.v7 as i64), 0_i64]);
            return Some(28);
        }
        28 => {
            l.result = (((l.v10 as i64).wrapping_add(l.v11)) as u64);
            return Some(if ((l.result as i64) >= (l.v7 as i64)) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_172658(&[(l.result as i64), (l.v7 as i64), 0_i64]);
            return Some(30);
        }
        30 => {
            l.v42 = ((l.v6.wrapping_add(((l.result as i64).wrapping_sub(1_i64)))) as f32);
            l.v43 = ((l.v6.wrapping_add((l.result as i64))) as f32);
            l.v8 = (0_i64 as i128);
            return Some(if ((l.v43 as i64) > (l.v42 as i64)) { 31 } else { 32 });
        }
        31 => {
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v43 as i64).wrapping_sub((l.v42 as i64))); if _d == 0 { 0_i64 } else { (((l.a5 as i64).wrapping_add(0_i64)).wrapping_sub((l.v42 as i64))).wrapping_div(_d) } }));
            l.v8 = ((l.a5 as i64) as i128);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v14 = ((l.a2.wrapping_add(60_i64)) as i32);
            return Some(if ((l.v14 as i64) != 0_i64) { 34 } else { 61 });
        }
        34 => {
            return Some(if ((l.v14 as i64) == 1_i64) { 35 } else { 42 });
        }
        35 => {
            return Some(if ((l.v13 as i64) < (l.a4 as i64)) { 36 } else { 39 });
        }
        36 => {
            l.v15 = (3_i64.wrapping_mul((l.v13 as i64)));
            return Some(37);
        }
        37 => {
            let _ = ((l.a1.wrapping_add(2_i64)), (l.a3.wrapping_add(((4_i64.wrapping_mul(l.v15)).wrapping_add(8_i64)))));
            l.result = ((l.a3.wrapping_add((4_i64.wrapping_mul(l.v15)))) as u64);
            let _ = (l.a1, (l.result as i64));
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x8f7970 | source=crates/kr-assets/src/anim.rs:43 | blocks=40..75
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7970_part1(l: &mut Locals8F7970, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            let _ = (l.a1, 0_i64);
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if ((l.v13 as i64) == (l.result as i64)) { 43 } else { 48 });
        }
        43 => {
            l.result = (((3_i64.wrapping_mul((l.result as i64))).wrapping_add(1_i64)) as u64);
            return Some(if ((l.result as i64) < (l.a4 as i64)) { 44 } else { 46 });
        }
        44 => {
            l.v15 = (3_i64.wrapping_mul((l.result as i64)));
            return Some(37);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(40);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.result as i64) >= (l.v7 as i64)) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_172658(&[(l.result as i64), (l.v7 as i64), 0_i64]);
            return Some(50);
        }
        50 => {
            return Some(if ((l.v13 as i64) >= (l.v7 as i64)) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_172658(&[(l.v13 as i64), (l.v7 as i64), 0_i64]);
            return Some(52);
        }
        52 => {
            l.v19 = (((3_i64.wrapping_mul((l.v13 as i64))).wrapping_add(1_i64)) as u64);
            l.v20 = (0_i64 as i128);
            l.v21 = (((0.0_f64).to_bits() as i64) as f32);
            l.v22 = (((0.0_f64).to_bits() as i64) as f32);
            l.v23 = (0_i64 as i128);
            return Some(if ((l.v19 as i64) < (l.a4 as i64)) { 53 } else { 54 });
        }
        53 => {
            l.v24 = (3_i64.wrapping_mul((l.v19 as i64)));
            l.v23 = ((l.a3.wrapping_add((4_i64.wrapping_mul(l.v24)))) as i128);
            l.v22 = ((l.a3.wrapping_add(((4_i64.wrapping_mul(l.v24)).wrapping_add(8_i64)))) as f32);
            return Some(54);
        }
        54 => {
            l.v25 = (((3_i64.wrapping_mul((l.v13 as i64))).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v25 as i64) < (l.a4 as i64)) { 55 } else { 56 });
        }
        55 => {
            l.v26 = (3_i64.wrapping_mul((l.v25 as i64)));
            l.v20 = ((l.a3.wrapping_add((4_i64.wrapping_mul(l.v26)))) as i128);
            l.v21 = ((l.a3.wrapping_add(((4_i64.wrapping_mul(l.v26)).wrapping_add(8_i64)))) as f32);
            return Some(56);
        }
        56 => {
            l.v27 = ((((l.v6.wrapping_add((l.result as i64))) as u32) as i64) as i128);
            l.v28 = ((3_i64.wrapping_mul((l.result as i64))) as u64);
            l.result = (((3_i64.wrapping_mul((l.result as i64))).wrapping_add(1_i64)) as u64);
            l.v29 = (0_i64 as i128);
            l.v30 = (((0.0_f64).to_bits() as i64) as f32);
            l.v31 = (((0.0_f64).to_bits() as i64) as f32);
            l.v32 = (0_i64 as i128);
            return Some(if ((l.result as i64) < (l.a4 as i64)) { 57 } else { 58 });
        }
        57 => {
            l.result = ((l.result as i64).wrapping_mul(3_i64) as u64);
            l.v32 = ((l.a3.wrapping_add((4_i64.wrapping_mul((l.result as i64))))) as i128);
            l.v31 = ((l.a3.wrapping_add(((4_i64.wrapping_mul((l.result as i64))).wrapping_add(8_i64)))) as f32);
            return Some(58);
        }
        58 => {
            let _ = (((l.v27 as i64).wrapping_add(0_i64)), (((l.v27 as i64).wrapping_add(0_i64)).wrapping_sub((l.v6.wrapping_add((l.v13 as i64))))));
            return Some(if ((l.v28 as i64) < (l.a4 as i64)) { 59 } else { 60 });
        }
        59 => {
            l.result = ((3_i64.wrapping_mul((l.v28 as i64))) as u64);
            l.v29 = ((l.a3.wrapping_add((12_i64.wrapping_mul((l.v28 as i64))))) as i128);
            l.v30 = ((l.a3.wrapping_add(((12_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as f32);
            return Some(60);
        }
        60 => {
            l.v33 = ((l.v8 as i64) as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), (((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))));
            l.v34 = ((l.v33 as i64) as i128);
            l.v35 = (1077936128_i64 as i128);
            let _ = (((l.v35 as i64).wrapping_add(0_i64)), (((3.0_f64).to_bits() as i64).wrapping_mul((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))));
            l.v36 = ((l.v33 as i64) as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), (((l.v33 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (((l.v34 as i64).wrapping_add(0_i64)).wrapping_add(((l.v34 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), ((((l.v36 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))))).wrapping_add(((l.v8 as i64).wrapping_add(0_i64)))));
            l.v37 = ((l.v34 as i64) as i128);
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (((l.v34 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v35 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v35 as i64).wrapping_add(0_i64)), (((l.v35 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v34 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (((l.v37 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v38 = (((((l.v30 as i64).wrapping_mul(((l.v33 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v31 as i64).wrapping_mul(((l.v35 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v21 as i64).wrapping_mul(((l.v36 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v22 as i64).wrapping_mul(((l.v37 as i64).wrapping_add(0_i64)))))))))) as f32);
            l.v39 = (_mm_shuffle_ps(&[(l.v27 as i64), (l.v27 as i64), 0_i64]) as i128);
            let _ = _mm_storel_ps(&[l.a1, _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v33 as i64), (l.v33 as i64)]), (l.v29 as i64)]), (l.v39 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v35 as i64), (l.v35 as i64)]), (l.v32 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v36 as i64), (l.v36 as i64), 0_i64]), (l.v20 as i64)]), (l.v39 as i64)]), _mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v37 as i64), (l.v37 as i64)]), (l.v23 as i64)])])])])]);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v38 as i64));
            return Some(73);
        }
        61 => {
            return Some(if ((l.v13 as i64) >= (l.a4 as i64)) { 62 } else { 66 });
        }
        62 => {
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            let _ = (l.a1, 0_i64);
            return Some(if ((l.v13 as i64) == (l.result as i64)) { 63 } else { 65 });
        }
        63 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(70);
        }
        66 => {
            let _ = ((l.a1.wrapping_add(2_i64)), (l.a3.wrapping_add(((12_i64.wrapping_mul((l.v13 as i64))).wrapping_add(8_i64)))));
            let _ = (l.a1, (l.a3.wrapping_add((12_i64.wrapping_mul((l.v13 as i64))))));
            return Some(if ((l.v13 as i64) == (l.result as i64)) { 67 } else { 69 });
        }
        67 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v16 = ((if ((l.result as i64) < (l.a4 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.result = ((l.a3.wrapping_add((12_i64.wrapping_mul((l.result as i64))))) as u64);
            return Some(if (!((l.v16 as i64) != 0_i64)) { 71 } else { 72 });
        }
        71 => {
            l.result = (l.a1 as u64);
            return Some(72);
        }
        72 => {
            l.v17 = (1065353216_i64 as i128);
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v8 as i64).wrapping_add(0_i64)))));
            l.v18 = (((((l.result as i64).wrapping_add(8_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))).wrapping_add(((l.a1.wrapping_add(2_i64)).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v8 as i64).wrapping_add(0_i64)))))))) as f32);
            let _ = _mm_storel_ps(&[l.a1, _mm_add_ps(&[_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v8 as i64), (l.v8 as i64)]), (l.result as i64)]), _mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v17 as i64), (l.v17 as i64)]), l.a1])])]);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v18 as i64));
            return Some(73);
        }
        73 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        74 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8f7970 | size=878B | source=crates/kr-assets/src/anim.rs:43
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8f7970(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i128) -> u64 {
    let mut l = Locals8F7970 {
        a1,
        a2,
        a3,
        a4,
        a5,
        result: 0_u64,
        v10: 0_u64,
        v11: 0_i64,
        v13: 0_u64,
        v14: 0_i32,
        v15: 0_i64,
        v16: false,
        v17: 0_i128,
        v18: 0.0_f32,
        v19: 0_u64,
        v20: 0_i128,
        v21: 0.0_f32,
        v22: 0.0_f32,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_u64,
        v29: 0_i128,
        v30: 0.0_f32,
        v31: 0.0_f32,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0.0_f32,
        v39: 0_i128,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0.0_f32,
        v43: 0.0_f32,
        v6: 0_i64,
        v7: 0_u64,
        v8: 0_i128,
        v9: 0.0_f32,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8f7970_part0(&mut l, _pc),
            1 => sub_8f7970_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x8f75a0 | source=crates/kr-assets/src/anim.rs:143 | blocks=92 | chunks=3
#[allow(dead_code)]
struct Locals8F75A0 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: u64,
    a5: i64,
    a6: u64,
    a7: f32,
    result: u64,
    v10: f32,
    v11: f32,
    v12: u64,
    v13: i64,
    v15: u64,
    v16: u64,
    v17: i32,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i32,
    v23: u64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: f32,
    v30: f32,
    v31: f32,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i32,
    v38: i64,
    v39: i64,
    v40: f32,
    v41: f32,
    v42: f32,
    v43: f32,
    v44: f32,
    v45: f32,
    v46: f32,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: f32,
    v54: f32,
    v55: f32,
    v56: f32,
    v57: u64,
    v58: u64,
    v59: f32,
    v60: f32,
    v8: i64,
    v9: u64,
    _ret: u64,
}

// split-helper 1/3 | addr=0x8f75a0 | source=crates/kr-assets/src/anim.rs:143 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f75a0_part0(l: &mut Locals8F75A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v8 = (l.a1.wrapping_add(8_i64));
            l.v9 = ((l.a1.wrapping_add(16_i64)) as u64);
            l.v10 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if (((l.v9 as i64) == 0_i64) || ({ let _ = ({ l.v11 = (l.v8 as f32); (l.v11 as i64) }); (l.v8 >= (l.a7 as i64)) })) { 1 } else { 3 });
        }
        1 => {
            l.result = (0_i64 as u64);
            l.v15 = (0_i64 as u64);
            return Some(33);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a7 as i64) >= (l.v8.wrapping_add(((l.v9 as i64).wrapping_sub(1_i64))))) { 4 } else { 6 });
        }
        4 => {
            l.result = (((l.v9 as i64).wrapping_sub(1_i64)) as u64);
            l.v15 = (((l.v9 as i64).wrapping_sub(1_i64)) as u64);
            return Some(33);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((l.v9 as i64) == 1_i64) { 7 } else { 11 });
        }
        7 => {
            l.v12 = (0_i64 as u64);
            l.v13 = 1_i64;
            return Some(if ((l.a7 as i64) >= (l.v11 as i64)) { 8 } else { 10 });
        }
        8 => {
            return Some(17);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(23);
        }
        11 => {
            l.v57 = (0_i64 as u64);
            l.v58 = ((l.v9 as i64) as u64);
            return Some(12);
        }
        12 => {
            l.v12 = ((((l.v58 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((l.v57 as i64))) as u64);
            return Some(if ((l.v8.wrapping_add((l.v12 as i64))) > (l.a7 as i64)) { 13 } else { 14 });
        }
        13 => {
            l.v12 = ((l.v57 as i64) as u64);
            return Some(14);
        }
        14 => {
            l.v58 = ((l.v58 as i64).wrapping_sub(((l.v58 as i64).wrapping_shr((1_i64 as u32)))) as u64);
            l.v57 = ((l.v12 as i64) as u64);
            return Some(if ((l.v58 as i64) > 1_i64) { 12 } else { 15 });
        }
        15 => {
            l.v11 = ((l.v8.wrapping_add((l.v12 as i64))) as f32);
            l.v13 = 1_i64;
            return Some(if ((l.a7 as i64) >= (l.v11 as i64)) { 16 } else { 22 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.v11 as i64) >= (l.a7 as i64)) { 18 } else { 20 });
        }
        18 => {
            l.result = ((l.v12 as i64) as u64);
            l.v15 = ((l.v12 as i64) as u64);
            return Some(33);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(26);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if ((l.v11 as i64) >= (l.a7 as i64)) { 24 } else { 25 });
        }
        24 => {
            l.v13 = 0_i64;
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.result = ((l.v13.wrapping_add(((l.v12 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if ((l.result as i64) >= (l.v9 as i64)) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_172658(&[(l.v13.wrapping_add(((l.v12 as i64).wrapping_sub(1_i64)))), (l.v9 as i64), 0_i64]);
            return Some(28);
        }
        28 => {
            l.v15 = (((l.v12 as i64).wrapping_add(l.v13)) as u64);
            return Some(if ((l.v15 as i64) >= (l.v9 as i64)) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_172658(&[(l.v15 as i64), (l.v9 as i64), 0_i64]);
            return Some(30);
        }
        30 => {
            l.v59 = ((l.v8.wrapping_add(((l.v15 as i64).wrapping_sub(1_i64)))) as f32);
            l.v60 = ((l.v8.wrapping_add((l.v15 as i64))) as f32);
            l.v10 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v60 as i64) > (l.v59 as i64)) { 31 } else { 32 });
        }
        31 => {
            l.v10 = (({ let _d = ((l.v60 as i64).wrapping_sub((l.v59 as i64))); if _d == 0 { 0_i64 } else { ((l.a7 as i64).wrapping_sub((l.v59 as i64))).wrapping_div(_d) } }) as f32);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v16 = ((l.a2 as i64) as u64);
            return Some(if ((l.a6 as i64) < (l.a2 as i64)) { 34 } else { 35 });
        }
        34 => {
            l.v16 = ((l.a6 as i64) as u64);
            return Some(35);
        }
        35 => {
            l.v17 = ((l.a1.wrapping_add(60_i64)) as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 36 } else { 78 });
        }
        36 => {
            return Some(if ((l.v17 as i64) == 1_i64) { 37 } else { 47 });
        }
        37 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 38 } else { 46 });
        }
        38 => {
            l.result = ((l.result as i64).wrapping_mul((l.a2 as i64)) as u64);
            l.v18 = (4_i64.wrapping_mul((l.a6 as i64)));
            l.v19 = (l.a3.wrapping_add((4_i64.wrapping_mul((l.result as i64)))));
            l.v20 = (4_i64.wrapping_mul((l.v16 as i64)));
            l.v21 = 0_i64;
            return Some(39);
        }
        39 => {
            return Some(if (l.v18 == l.v21) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x8f75a0 | source=crates/kr-assets/src/anim.rs:143 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f75a0_part1(l: &mut Locals8F75A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(45);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v22 = (0_i64 as i32);
            return Some(if ((l.result as i64) < (l.a4 as i64)) { 43 } else { 44 });
        }
        43 => {
            l.v22 = ((l.v19.wrapping_add(l.v21)) as i32);
            return Some(44);
        }
        44 => {
            let _ = ((l.a5.wrapping_add(l.v21)), (l.v22 as i64));
            l.v21 = (l.v21 as i64).wrapping_add(4_i64);
            l.result = (l.result as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v20 != l.v21) { 39 } else { 45 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(77);
        }
        47 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v15 as i64) > (l.result as i64)) { 48 } else { 51 });
        }
        48 => {
            return Some(if ((l.v15 as i64) >= (l.v9 as i64)) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_172658(&[(l.v15 as i64), (l.v9 as i64), 0_i64]);
            return Some(50);
        }
        50 => {
            l.v31 = (((l.v8.wrapping_add((l.v15 as i64))).wrapping_sub((l.v8.wrapping_add((l.result as i64))))) as f32);
            return Some(51);
        }
        51 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 52 } else { 76 });
        }
        52 => {
            l.v32 = ((3_i64.wrapping_mul((l.result as i64))).wrapping_add(1_i64));
            l.v33 = (((l.a2 as i64).wrapping_mul(l.v32)) as u64);
            return Some(if ((l.result as i64) == (l.v15 as i64)) { 53 } else { 61 });
        }
        53 => {
            l.v34 = (4_i64.wrapping_mul((l.a6 as i64)));
            l.result = ((l.a3.wrapping_add((4_i64.wrapping_mul(((l.a2 as i64).wrapping_mul(l.v32)))))) as u64);
            l.v35 = (4_i64.wrapping_mul((l.v16 as i64)));
            l.v36 = 0_i64;
            return Some(54);
        }
        54 => {
            return Some(if (l.v34 == l.v36) { 55 } else { 57 });
        }
        55 => {
            return Some(60);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v37 = (0_i64 as i32);
            return Some(if ((l.v33 as i64) < (l.a4 as i64)) { 58 } else { 59 });
        }
        58 => {
            l.v37 = (((l.result as i64).wrapping_add(l.v36)) as i32);
            return Some(59);
        }
        59 => {
            let _ = ((l.a5.wrapping_add(l.v36)), (l.v37 as i64));
            l.v36 = (l.v36 as i64).wrapping_add(4_i64);
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v35 != l.v36) { 54 } else { 60 });
        }
        60 => {
            return Some(75);
        }
        61 => {
            l.result = (((l.a2 as i64).wrapping_mul(((3_i64.wrapping_mul((l.result as i64))).wrapping_add(2_i64)))) as u64);
            l.v38 = ((l.a2 as i64).wrapping_mul(((3_i64.wrapping_mul((l.v15 as i64))).wrapping_add(1_i64))));
            l.v39 = ((l.a2 as i64).wrapping_mul((3_i64.wrapping_mul((l.v15 as i64)))));
            l.v40 = (((l.v10 as i64).wrapping_mul(((l.v10 as i64).wrapping_mul((l.v10 as i64))))) as f32);
            l.v41 = (((l.v40 as i64).wrapping_add((l.v40 as i64))) as f32);
            l.v42 = ((((3.0_f64).to_bits() as i64).wrapping_mul(((l.v10 as i64).wrapping_mul((l.v10 as i64))))) as f32);
            l.v43 = (((((l.v40 as i64).wrapping_add((l.v40 as i64))).wrapping_sub((l.v42 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) as f32);
            l.v44 = (((l.v40 as i64).wrapping_sub(((l.v10 as i64).wrapping_mul((l.v10 as i64))))) as f32);
            l.v45 = (((((l.v10 as i64).wrapping_mul(((l.v10 as i64).wrapping_mul((l.v10 as i64))))).wrapping_sub((((l.v10 as i64).wrapping_mul((l.v10 as i64))).wrapping_add(((l.v10 as i64).wrapping_mul((l.v10 as i64))))))).wrapping_add((l.v10 as i64))) as f32);
            l.v46 = (((l.v42 as i64).wrapping_sub((l.v41 as i64))) as f32);
            l.v47 = (4_i64.wrapping_mul((l.a6 as i64)));
            l.v48 = (l.a3.wrapping_add((12_i64.wrapping_mul(((l.a2 as i64).wrapping_mul((l.v15 as i64)))))));
            l.v49 = (l.a3.wrapping_add((4_i64.wrapping_mul(l.v38))));
            l.v50 = (l.a3.wrapping_add((4_i64.wrapping_mul((l.result as i64)))));
            l.v51 = (l.a3.wrapping_add((4_i64.wrapping_mul(((l.a2 as i64).wrapping_mul(l.v32))))));
            l.v52 = 0_i64;
            return Some(62);
        }
        62 => {
            return Some(if (l.v47 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(74);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v53 = (((0.0_f64).to_bits() as i64) as f32);
            l.v54 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if (((l.v33 as i64).wrapping_add(l.v52)) < (l.a4 as i64)) { 66 } else { 67 });
        }
        66 => {
            l.v54 = ((l.v51.wrapping_add((4_i64.wrapping_mul(l.v52)))) as f32);
            return Some(67);
        }
        67 => {
            return Some(if (((l.result as i64).wrapping_add(l.v52)) < (l.a4 as i64)) { 68 } else { 69 });
        }
        68 => {
            l.v53 = ((l.v50.wrapping_add((4_i64.wrapping_mul(l.v52)))) as f32);
            return Some(69);
        }
        69 => {
            l.v55 = (((0.0_f64).to_bits() as i64) as f32);
            l.v56 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v38.wrapping_add(l.v52)) < (l.a4 as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v56 = ((l.v49.wrapping_add((4_i64.wrapping_mul(l.v52)))) as f32);
            return Some(71);
        }
        71 => {
            return Some(if ((l.v39.wrapping_add(l.v52)) < (l.a4 as i64)) { 72 } else { 73 });
        }
        72 => {
            l.v55 = ((l.v48.wrapping_add((4_i64.wrapping_mul(l.v52)))) as f32);
            return Some(73);
        }
        73 => {
            let _ = ((l.a5.wrapping_add((4_i64.wrapping_mul(0_i64)))), ((((l.v55 as i64).wrapping_mul((l.v44 as i64))).wrapping_mul((l.v31 as i64))).wrapping_add((((l.v56 as i64).wrapping_mul((l.v46 as i64))).wrapping_add(((((l.v53 as i64).wrapping_mul((l.v45 as i64))).wrapping_mul((l.v31 as i64))).wrapping_add(((l.v54 as i64).wrapping_mul((l.v43 as i64))))))))));
            l.v47 = (l.v47 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v16 as i64) != l.v52) { 62 } else { 74 });
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(90);
        }
        78 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 79 } else { 89 });
        }
        79 => {
            l.result = ((l.result as i64).wrapping_mul((l.a2 as i64)) as u64);
            l.v23 = (((l.a2 as i64).wrapping_mul((l.v15 as i64))) as u64);
            l.v24 = (4_i64.wrapping_mul((l.v16 as i64)));
            l.v25 = (l.a3.wrapping_add((4_i64.wrapping_mul((l.v23 as i64)))));
            l.v26 = (l.a3.wrapping_add((4_i64.wrapping_mul((l.result as i64)))));
            l.v27 = (4_i64.wrapping_mul((l.a6 as i64)));
            l.v28 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x8f75a0 | source=crates/kr-assets/src/anim.rs:143 | blocks=80..92
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f75a0_part2(l: &mut Locals8F75A0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if (l.v27 == l.v28) { 81 } else { 83 });
        }
        81 => {
            return Some(88);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.result as i64) < (l.a4 as i64)) { 84 } else { 85 });
        }
        84 => {
            l.v29 = ((l.v26.wrapping_add(l.v28)) as f32);
            return Some(85);
        }
        85 => {
            l.v30 = ((l.v29 as i64) as f32);
            return Some(if ((l.v23 as i64) < (l.a4 as i64)) { 86 } else { 87 });
        }
        86 => {
            l.v30 = ((l.v25.wrapping_add(l.v28)) as f32);
            return Some(87);
        }
        87 => {
            let _ = ((l.a5.wrapping_add(l.v28)), ((((l.v30 as i64).wrapping_sub((l.v29 as i64))).wrapping_mul((l.v10 as i64))).wrapping_add((l.v29 as i64))));
            l.v28 = (l.v28 as i64).wrapping_add(4_i64);
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as u64;
            l.result = (l.result as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v24 != l.v28) { 80 } else { 88 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        91 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8f75a0 | size=962B | source=crates/kr-assets/src/anim.rs:143
// attributed_module=kr_assets::anim | attr_crate=kr-assets | attr_source=crates/kr-assets/src/anim.rs:19 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8f75a0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: u64, mut a5: i64, mut a6: u64, mut a7: f32) -> u64 {
    let mut l = Locals8F75A0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        result: 0_u64,
        v10: 0.0_f32,
        v11: 0.0_f32,
        v12: 0_u64,
        v13: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_i32,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i32,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0.0_f32,
        v30: 0.0_f32,
        v31: 0.0_f32,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i32,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0.0_f32,
        v41: 0.0_f32,
        v42: 0.0_f32,
        v43: 0.0_f32,
        v44: 0.0_f32,
        v45: 0.0_f32,
        v46: 0.0_f32,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0.0_f32,
        v54: 0.0_f32,
        v55: 0.0_f32,
        v56: 0.0_f32,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0.0_f32,
        v60: 0.0_f32,
        v8: 0_i64,
        v9: 0_u64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8f75a0_part0(&mut l, _pc),
            1 => sub_8f75a0_part1(&mut l, _pc),
            2 => sub_8f75a0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xc84140 | size=417B | source=crates/kr-assets/src/anim.rs:421
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_c84140(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> u64 {
    let mut i: i64 = 0_i64;
    let mut result: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: u64 = 0_u64;
    let mut v15: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9895b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9e990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(628_i64)) != 0_i64) { 1 } else { 37 };
            }
            1 => {
                v7 = (sub_b9e990(&[(0_i64.wrapping_add(629_i64)), (0_i64.wrapping_add(630_i64)), 0_i64, a4]) as u64);
                v9 = (a1.wrapping_add(625_i64));
                v10 = (a1.wrapping_add(626_i64));
                v11 = (_mm_cvtsi32_si128(&[((v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v11 as i64), (v11 as i64)]), 0_i64]), 68_i64]) as i128);
                v13 = (a2 as u64);
                i = 0_i64;
                _pc = 2;
            }
            2 => {
                _pc = if true { 3 } else { 12 };
            }
            3 => {
                result = ((v10 & (v7 as i64)) as u64);
                v15 = (_mm_loadu_si128(&[(v9.wrapping_add((result as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), (v12 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 5 } else { 7 };
            }
            4 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 2;
            }
            5 => {
                _pc = 12;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), -1_i64])]) != 0_i64) { 9 } else { 11 };
            }
            9 => {
                return ((result as i64) as u64);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v7 = ((i.wrapping_add(((result as i64).wrapping_add(16_i64)))) as u64);
                _pc = 2;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if true { 14 } else { 23 };
            }
            14 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v17 = (-3_i64.wrapping_mul((v10 & ((result as i64).wrapping_add(0_i64)))));
                _pc = if ((v13 as i64) == (v9.wrapping_add(((8_i64.wrapping_mul(v17)).wrapping_sub(24_i64))))) { 15 } else { 19 };
            }
            15 => {
                v18 = (v9.wrapping_add((8_i64.wrapping_mul(v17))));
                _pc = if (((a2.wrapping_add(1_i64)) == (v18.wrapping_sub(20_i64))) && ((a2.wrapping_add(4_i64)) == (v18.wrapping_sub(16_i64)))) { 16 } else { 18 };
            }
            16 => {
                _pc = 23;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 8;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 13;
            }
            23 => {
                result = ((v18.wrapping_sub(8_i64)) as u64);
                _pc = if ((result as i64) < (a1.wrapping_add(579_i64))) { 24 } else { 36 };
            }
            24 => {
                v19 = (a1.wrapping_add(578_i64));
                v20 = ((480_i64.wrapping_mul((result as i64))) as i128);
                result = ((result as i64).wrapping_mul(480_i64) as u64);
                v21 = (v19.wrapping_add(((result as i64).wrapping_add(456_i64))));
                v22 = _InterlockedIncrement64(&[v21]);
                _pc = if ((((if (v22 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (if (((v20 as i64).wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 })) | (if (v22 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = BUG(&[]);
                _pc = 26;
            }
            26 => {
                v23 = ((result as i64).wrapping_add(v19));
                v24 = (v23.wrapping_add(456_i64));
                _pc = if (((v23.wrapping_add(192_i64)) != -1_i64) && ((v23.wrapping_add(448_i64)) == 1_i64)) { 27 } else { 32 };
            }
            27 => {
                v25 = ((v23.wrapping_add(452_i64)) as u64);
                // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
                v13 = ((v23.wrapping_add(208_i64)) as u64);
                _pc = if ((v13 as i64) <= (v25 as i64)) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v23.wrapping_add(452_i64))]); 0_i64 }), 0_i64, 0_i64]);
                _pc = 29;
            }
            29 => {
                v21 = (v23.wrapping_add(200_i64));
                v26 = (v21.wrapping_add((8_i64.wrapping_mul((v25 as i64)))));
                result = ((v26.wrapping_add(1_i64)) as u64);
                v12 = (0_i64 as i128);
                _pc = if ((result as i64) < (v24.wrapping_add(176_i64))) { 30 } else { 31 };
            }
            30 => {
                v21 = (v24.wrapping_add(168_i64));
                result = ((result as i64).wrapping_mul(56_i64) as u64);
                // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
                v12 = (_mm_cvtsi32_si128(&[(v21.wrapping_add(((result as i64).wrapping_add(48_i64))))]) as i128);
                _pc = 31;
            }
            31 => {
                let _ = ((v26.wrapping_add(11_i64)), _mm_cvtsi128_si32(&[(v12 as i64)]));
                _pc = 32;
            }
            32 => {
                _pc = if (_InterlockedDecrement64(&[v24]) == 0_i64) { 33 } else { 35 };
            }
            33 => {
                return (sub_9895b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as u64);
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                return ((result as i64) as u64);
            }
            38 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u64
}

// evidence=ida-playable | addr=0x8fd720 | size=211B | source=crates/kr-assets/src/anim.rs:425
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8fd720(mut a1: i64, mut a2: u64, mut a3: i32) -> i64 {
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a3 as i64) != 0_i64) { 1 } else { 14 };
            }
            1 => {
                _pc = if ((a2 as i64) != 0_i64) { 2 } else { 13 };
            }
            2 => {
                v3 = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 11 };
            }
            4 => {
                v4 = v3;
                v5 = ((v3.wrapping_shl((6_i64 as u32))) as u64);
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(56_i64)))), 1_i64);
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(44_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(16_i64)))), -1_i64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(24_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(60_i64)))), 256_i64);
                let _ = ((a1.wrapping_add((v5 as i64))), 4294967297_i64);
                _pc = if (v3 >= (a2 as i64)) { 5 } else { 7 };
            }
            5 => {
                _pc = 11;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v3 = (v3 as i64).wrapping_add(1_i64) as i64;
                let _ = ((a1.wrapping_add(((v5 as i64).wrapping_add(59_i64)))), 1_i64);
                _pc = if ((a2 as i64) == v3) { 8 } else { 10 };
            }
            8 => {
                return 0_i64;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 3;
            }
            11 => {
                _pc = 25;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 27;
            }
            14 => {
                _pc = if ((a2 as i64) != 0_i64) { 15 } else { 26 };
            }
            15 => {
                v6 = 0_i64;
                _pc = 16;
            }
            16 => {
                _pc = if true { 17 } else { 24 };
            }
            17 => {
                v4 = v6;
                v7 = ((v6.wrapping_shl((6_i64 as u32))) as u64);
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(56_i64)))), 1_i64);
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(44_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(16_i64)))), -1_i64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(24_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(60_i64)))), 0_i64);
                _pc = if (v6 >= (a2 as i64)) { 18 } else { 20 };
            }
            18 => {
                _pc = 24;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                let _ = ((a1.wrapping_add(((v7 as i64).wrapping_add(59_i64)))), 1_i64);
                _pc = if ((a2 as i64) == v6) { 21 } else { 23 };
            }
            21 => {
                return 0_i64;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 16;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = sub_172658(&[v4, (a2 as i64), 0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x8ffc40 | size=717B | source=crates/kr-assets/src/anim.rs:425
// attributed_module=kr_assets::anim | attr_crate=kr-assets | attr_source=crates/kr-assets/src/anim.rs:421 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8ffc40(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: u64, mut a6: i32, mut a7: i128) {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: f32 = 0.0_f32;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i8 = 0_i8;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: u8 = 0_u8;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: f32 = 0.0_f32;
    let mut v33: u64 = 0_u64;
    let mut v34: i64 = 0_i64;
    let mut v35: u64 = 0_u64;
    let mut v38: f32 = 0.0_f32;
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a3 != 0_i64) { 1 } else { 57 };
            }
            1 => {
                v10 = (_mm_cmplt_ss(&[0_i64, (a7 as i64)]) as i128);
                v38 = ((((((v38 as i64) >> 32) << 32) | ((((_mm_andnot_ps(&[(v10 as i64), 1045220557_i64]).wrapping_add(0_i64)) | (((a7 as i64).wrapping_add(0_i64)) & ((v10 as i64).wrapping_add(0_i64)))) as u32) as i64))) as f32);
                v11 = (56_i64.wrapping_mul(a3));
                v12 = (0_i64 as u64);
                v13 = 0_i64;
                _pc = 2;
            }
            2 => {
                _pc = if (((a2.wrapping_add((v13.wrapping_add(16_i64)))) != (a5 as i64)) || (bcmp(&[(a2.wrapping_add((v13.wrapping_add(8_i64)))), a4, (a5 as i64)]) != 0_i64)) { 3 } else { 7 };
            }
            3 => {
                v12 = (v12 as i64).wrapping_add(1_i64) as u64;
                v13 = (v13 as i64).wrapping_add(56_i64);
                _pc = if (v11 == v13) { 4 } else { 6 };
            }
            4 => {
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 2;
            }
            7 => {
                v14 = ((a1.wrapping_add(16_i64)) as u64);
                v15 = (0_i64 as i32);
                _pc = if ((v12 as i64) < (v14 as i64)) { 8 } else { 56 };
            }
            8 => {
                v15 = ((((((v15 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
                v16 = a1;
                // field: Geometry::indices (Vec<u32> @ +256)
                v17 = ((a1.wrapping_add(256_i64)) as i8);
                _pc = if ((a6 as i64) != 0_i64) { 9 } else { 22 };
            }
            9 => {
                _pc = if ((v17 as i64) != 0_i64) { 10 } else { 16 };
            }
            10 => {
                v18 = ((a1.wrapping_add(260_i64)) as u64);
                _pc = if ((v18 as i64) != (v12 as i64)) { 11 } else { 15 };
            }
            11 => {
                _pc = if ((v14 as i64) <= (v18 as i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 42;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v19 = (a1.wrapping_add(8_i64));
                v20 = ((a1.wrapping_add(216_i64)) as f32);
                v21 = (((v18 as i64).wrapping_shl((6_i64 as u32))) as u64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((v19.wrapping_add(((v21 as i64).wrapping_add(24_i64)))), 1_i64);
                let _ = ((v19.wrapping_add(((v21 as i64).wrapping_add(28_i64)))), (v20 as i64));
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = ((v19.wrapping_add(((v21 as i64).wrapping_add(32_i64)))), ((v38 as i64).wrapping_add((v20 as i64))));
                let _ = _mm_storel_ps(&[(v19.wrapping_add(((v21 as i64).wrapping_add(36_i64)))), 1065353216_i64]);
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v18 = ((v12 as i64) as u64);
                _pc = if ((v14 as i64) > (v12 as i64)) { 17 } else { 20 };
            }
            17 => {
                v22 = (a1.wrapping_add(8_i64));
                v23 = (((v12 as i64).wrapping_shl((6_i64 as u32))) as u64);
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(16_i64)))), -1_i64);
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(60_i64)))), 256_i64);
                let _ = ((v22.wrapping_add((v23 as i64))), 1_i64);
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(4_i64)))), (a6 as i64));
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(44_i64)))), 4575657221408423936_i64);
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(52_i64)))), 72339074374959104_i64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((v22.wrapping_add(((v23 as i64).wrapping_add(24_i64)))), 0_i64);
                _pc = 18;
            }
            18 => {
                // field: Geometry::indices (Vec<u32> @ +256)
                let _ = ((v16.wrapping_add(256_i64)), (v15 as i64));
                let _ = ((v16.wrapping_add(260_i64)), (v12 as i64));
                return;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 42;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v24 = (1_i64 as i8);
                _pc = if ((v17 as i64) != 0_i64) { 23 } else { 51 };
            }
            23 => {
                v25 = ((a1.wrapping_add(260_i64)) as u64);
                _pc = if ((v14 as i64) <= (v25 as i64)) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_172658(&[(v25 as i64), (v14 as i64), 0_i64]);
                _pc = 25;
            }
            25 => {
                v26 = (a1.wrapping_add(8_i64));
                v27 = (((v25 as i64).wrapping_shl((6_i64 as u32))) as u64);
                _pc = if ((v26.wrapping_add((v27 as i64))) != 0_i64) { 26 } else { 50 };
            }
            26 => {
                v28 = ((v27 as i64).wrapping_add(v26));
                _pc = if (((v28.wrapping_add(59_i64)) == 1_i64) && (((v28.wrapping_add(56_i64)) == 1_i64) && ((v28.wrapping_add(57_i64)) == 0_i64))) { 27 } else { 49 };
            }
            27 => {
                // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
                let _ = (((v30 as i64).wrapping_add(0_i64)), (v28.wrapping_add(48_i64)));
                v29 = ((_mm_cvtsi128_si32(&[_mm_cmpneq_ss(&[0_i64, (v30 as i64)])]) & 1_i64) as u8);
                v24 = (0_i64 as i8);
                _pc = if ((a1.wrapping_add(248_i64)) == 1_i64) { 28 } else { 43 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if ((((v24 as i64) & (if ((a1.wrapping_add(252_i64)) == (v12 as i64)) { 1_i64 } else { 0_i64 })) | (v29 as i64)) != 0_i64) { 30 } else { 32 };
            }
            30 => {
                return;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v16 = a1;
                _pc = if ((v17 as i64) != 0_i64) { 34 } else { 38 };
            }
            34 => {
                v18 = ((a1.wrapping_add(260_i64)) as u64);
                _pc = if ((v14 as i64) <= (v18 as i64)) { 35 } else { 37 };
            }
            35 => {
                _pc = 42;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v31 = (a1.wrapping_add(8_i64));
                v32 = ((a1.wrapping_add(216_i64)) as f32);
                v33 = (((v18 as i64).wrapping_shl((6_i64 as u32))) as u64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((v31.wrapping_add(((v33 as i64).wrapping_add(24_i64)))), 1_i64);
                let _ = ((v31.wrapping_add(((v33 as i64).wrapping_add(28_i64)))), (v32 as i64));
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = ((v31.wrapping_add(((v33 as i64).wrapping_add(32_i64)))), ((v38 as i64).wrapping_add((v32 as i64))));
                let _ = _mm_storel_ps(&[(v31.wrapping_add(((v33 as i64).wrapping_add(36_i64)))), 1065353216_i64]);
                _pc = 38;
            }
            38 => {
                v18 = ((v12 as i64) as u64);
                _pc = if ((v14 as i64) > (v12 as i64)) { 39 } else { 41 };
            }
            39 => {
                v34 = (a1.wrapping_add(8_i64));
                v35 = (((v12 as i64).wrapping_shl((6_i64 as u32))) as u64);
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(56_i64)))), 1_i64);
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(16_i64)))), -1_i64);
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(44_i64)))), 4575657221408423936_i64);
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(52_i64)))), 1065353216_i64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(24_i64)))), 0_i64);
                let _ = ((v34.wrapping_add(((v35 as i64).wrapping_add(59_i64)))), 1_i64);
                let _ = ((a1.wrapping_add(248_i64)), (v15 as i64));
                let _ = ((a1.wrapping_add(252_i64)), (v12 as i64));
                _pc = 18;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                let _ = sub_172658(&[(v18 as i64), (v14 as i64), 0_i64]);
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = if ((v29 as i64) != 0_i64) { 45 } else { 47 };
            }
            45 => {
                return;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 33;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v24 = (0_i64 as i8);
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                v29 = (0_i64 as u8);
                _pc = if ((a1.wrapping_add(248_i64)) == 1_i64) { 52 } else { 54 };
            }
            52 => {
                _pc = 29;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                _pc = 44;
            }
            55 => {
                _pc = 56;
            }
            56 => {
                _pc = 57;
            }
            57 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xc861e0 | size=401B | source=crates/kr-assets/src/anim.rs:425
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_c861e0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> u64 {
    let mut i: i64 = 0_i64;
    let mut j: i64 = 0_i64;
    let mut result: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_b9e990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(628_i64)) != 0_i64) { 1 } else { 36 };
            }
            1 => {
                v7 = (sub_b9e990(&[(0_i64.wrapping_add(629_i64)), (0_i64.wrapping_add(630_i64)), 0_i64, a4]) as u64);
                v9 = (a1.wrapping_add(625_i64));
                v10 = (a1.wrapping_add(626_i64));
                v11 = (_mm_cvtsi32_si128(&[((v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v11 as i64), (v11 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 2;
            }
            2 => {
                _pc = if true { 3 } else { 12 };
            }
            3 => {
                result = ((v10 & (v7 as i64)) as u64);
                v14 = (_mm_loadu_si128(&[(v9.wrapping_add((result as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v14 as i64), (v12 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 5 } else { 7 };
            }
            4 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 2;
            }
            5 => {
                _pc = 12;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v14 as i64), -1_i64])]) != 0_i64) { 9 } else { 11 };
            }
            9 => {
                return ((result as i64) as u64);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v7 = ((i.wrapping_add(((result as i64).wrapping_add(16_i64)))) as u64);
                _pc = 2;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if true { 14 } else { 23 };
            }
            14 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v16 = (-3_i64.wrapping_mul((v10 & ((result as i64).wrapping_add(0_i64)))));
                _pc = if (a2 == (v9.wrapping_add(((8_i64.wrapping_mul(v16)).wrapping_sub(24_i64))))) { 15 } else { 19 };
            }
            15 => {
                v17 = (v9.wrapping_add((8_i64.wrapping_mul(v16))));
                _pc = if (((a2.wrapping_add(4_i64)) == (v17.wrapping_sub(20_i64))) && ((a2.wrapping_add(8_i64)) == (v17.wrapping_sub(16_i64)))) { 16 } else { 18 };
            }
            16 => {
                _pc = 23;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 8;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 13;
            }
            23 => {
                v18 = ((v17.wrapping_sub(8_i64)) as u64);
                _pc = if ((v18 as i64) < (a1.wrapping_add(579_i64))) { 24 } else { 35 };
            }
            24 => {
                result = ((a1.wrapping_add(578_i64)) as u64);
                v19 = (480_i64.wrapping_mul((v18 as i64)));
                _pc = if (((result as i64).wrapping_add((v19.wrapping_add(192_i64)))) != -1_i64) { 25 } else { 34 };
            }
            25 => {
                result = ((result as i64).wrapping_add(v19) as u64);
                // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
                v20 = (((result as i64).wrapping_add(208_i64)) as u64);
                _pc = if ((v20 as i64) != 0_i64) { 26 } else { 33 };
            }
            26 => {
                result = (((result as i64).wrapping_add(200_i64)) as u64);
                j = 0_i64;
                _pc = 27;
            }
            27 => {
                _pc = if (j != (v20 as i64)) { 28 } else { 32 };
            }
            28 => {
                v22 = ((j.wrapping_shl((6_i64 as u32))) as u64);
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(56_i64)))), 1_i64);
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(44_i64)))), 0_i64);
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(16_i64)))), -1_i64);
                // field: GeometryVertex::uv ([f32; 2] @ +24)
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(24_i64)))), 0_i64);
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(60_i64)))), 256_i64);
                let _ = (((result as i64).wrapping_add((v22 as i64))), 4294967297_i64);
                _pc = if (j >= (v20 as i64)) { 30 } else { 31 };
            }
            29 => {
                j = (j as i64).wrapping_add(1_i64) as i64;
                _pc = 27;
            }
            30 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 31;
            }
            31 => {
                let _ = (((result as i64).wrapping_add(((v22 as i64).wrapping_add(59_i64)))), 1_i64);
                _pc = 27;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                return ((result as i64) as u64);
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u64
}

// split-locals | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=625 | chunks=16
#[allow(dead_code)]
struct Locals8FD800 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f32,
    ptr: i64,
    v10: i128,
    v100: u64,
    v101: u64,
    v102: i64,
    v103: u64,
    v104: i64,
    v105: u64,
    v106: f32,
    v107: u64,
    v108: i64,
    v109: u64,
    v11: i128,
    v110: u64,
    v111: i32,
    v112: u64,
    v113: i128,
    v114: i64,
    v115: i128,
    v116: u64,
    v117: i128,
    v118: u64,
    v119: u64,
    v12: i128,
    v120: i64,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: u64,
    v129: u64,
    v13: i128,
    v130: f32,
    v131: u64,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u64,
    v137: i32,
    v138: u64,
    v139: i64,
    v14: i128,
    v140: i64,
    v141: u64,
    v142: i64,
    v143: i64,
    v144: u64,
    v145: bool,
    v146: u64,
    v147: f32,
    v148: i64,
    v149: u64,
    v15: u64,
    v150: u64,
    v151: u64,
    v152: u64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: u64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i128,
    v163: i128,
    v164: u64,
    v165: i64,
    v166: i64,
    v167: u64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: u64,
    v171: i64,
    v172: u64,
    v173: u64,
    v174: u64,
    v175: i64,
    v176: i64,
    v177: u64,
    v178: u64,
    v179: i64,
    v18: u64,
    v180: u64,
    v181: i64,
    v182: f64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: u64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: u64,
    v191: i64,
    v192: u64,
    v193: i64,
    v194: i64,
    v195: u64,
    v196: i64,
    v197: u64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: u64,
    v203: u64,
    v204: u64,
    v205: u64,
    v206: i64,
    v207: i64,
    v208: f32,
    v209: i128,
    v21: u64,
    v210: i128,
    v211: f32,
    v212: u64,
    v213: i64,
    v214: u64,
    v215: i32,
    v216: i64,
    v217: u64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: f32,
    v223: i128,
    v224: u64,
    v225: i64,
    v226: u64,
    v227: i32,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i128,
    v233: f64,
    v234: u64,
    v235: i64,
    v236: u64,
    v237: bool,
    v238: u64,
    v239: i64,
    v24: u64,
    v240: u64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: u64,
    v246: u64,
    v247: u64,
    v248: u64,
    v249: i64,
    v25: i64,
    v250: u64,
    v251: i64,
    v252: u64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: u64,
    v257: i64,
    v258: u64,
    v259: u64,
    v26: u64,
    v260: i64,
    v261: bool,
    v262: u64,
    v263: i64,
    v264: f32,
    v265: u32,
    v266: u32,
    v267: u64,
    v268: u32,
    v269: u64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: u32,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i128,
    v278: i128,
    v279: u32,
    v28: i64,
    v280: u32,
    v281: u64,
    v282: i64,
    v283: u64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i128,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: u64,
    v292: u64,
    v293: i128,
    v294: i128,
    v295: u64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: f32,
    v30: u64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v31: i64,
    v32: u64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: u64,
    v48: i64,
    v49: i64,
    v5: f32,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: u64,
    v6: i64,
    v60: i64,
    v61: i8,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: f32,
    v66: f32,
    v67: i64,
    v68: i128,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i128,
    v80: u64,
    v81: i64,
    v82: i64,
    v83: u64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: u64,
    v91: u64,
    v92: u64,
    v93: i64,
    v94: u64,
    v95: u64,
    v96: u64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part0(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = ((l.a1.wrapping_add(216_i64)) as f32);
            l.v299 = (((l.a4 as i64).wrapping_mul((l.a1.wrapping_add(220_i64)))) as f32);
            l.v264 = (((l.v5 as i64).wrapping_add((l.v299 as i64))) as f32);
            let _ = ((l.a1.wrapping_add(216_i64)), ((l.v5 as i64).wrapping_add((l.v299 as i64))));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v6 = (l.a2.wrapping_add(32_i64));
            l.v300 = l.a2;
            l.v7 = ((l.a2.wrapping_add(40_i64)) as u64);
            l.v304 = l.a3;
            l.v301 = l.v6;
            let _ = sub_8f2ea0(&[l.a3, l.v6, (l.v7 as i64)]);
            l.v15 = ((l.v7 as i64) as u64);
            let _ = ((l.a1.wrapping_add(40_i64)), 0_i64);
            l.v267 = ((l.v7 as i64) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 1 } else { 47 });
        }
        1 => {
            return Some(if ((l.v7 as i64) > (l.a1.wrapping_add(24_i64))) { 2 } else { 3 });
        }
        2 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_1925a0(&[(l.a1.wrapping_add(24_i64)), 0_i64, (l.v7 as i64), 4_i64, 16_i64]);
            l.v16 = (l.a1.wrapping_add(40_i64));
            return Some(4);
        }
        3 => {
            l.v16 = 0_i64;
            return Some(4);
        }
        4 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v17 = ((l.a1.wrapping_add(32_i64)).wrapping_add((16_i64.wrapping_mul(l.v16))));
            l.v18 = ((l.v7 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            return Some(if ((l.v7 as i64) != 1_i64) { 5 } else { 16 });
        }
        5 => {
            l.v20 = (((l.v7 as i64).wrapping_sub(1_i64)) & 7_i64);
            return Some(if (((l.v7 as i64).wrapping_sub(2_i64)) < 7_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(12);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v21 = ((((l.v7 as i64).wrapping_sub(1_i64)) & -8_i64) as u64);
            return Some(9);
        }
        9 => {
            let _ = (l.v17, 0_i64);
            let _ = ((l.v17.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v17.wrapping_add(7_i64)), 0_i64);
            l.v17 = (l.v17 as i64).wrapping_add(8_i64);
            l.v21 = ((l.v21 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 9 } else { 10 });
        }
        10 => {
            return Some(if ((((l.v7 as i64).wrapping_sub(1_i64)) & 7_i64) != 0_i64) { 11 } else { 15 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = (0_i64, 0_i64);
            l.v20 = (l.v20 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v20 != 0_i64) { 13 } else { 14 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v18 = ((l.v7 as i64) as u64);
            l.v16 = ((l.v7 as i64).wrapping_add((l.v16.wrapping_sub(1_i64))));
            return Some(16);
        }
        16 => {
            let _ = (l.v17, 0_i64);
            let _ = ((l.a1.wrapping_add(40_i64)), (l.v16.wrapping_add(1_i64)));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(64_i64)), 0_i64);
            return Some(if ((l.v18 as i64) > (l.a1.wrapping_add(48_i64))) { 17 } else { 18 });
        }
        17 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_1925a0(&[(l.a1.wrapping_add(48_i64)), 0_i64, (l.v7 as i64), 16_i64, 32_i64]);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v22 = (l.a1.wrapping_add(64_i64));
            return Some(19);
        }
        18 => {
            l.v22 = 0_i64;
            return Some(19);
        }
        19 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v23 = ((l.a1.wrapping_add(56_i64)).wrapping_add((32_i64.wrapping_mul(l.v22))));
            l.v24 = ((l.v7 as i64) as u64);
            return Some(if ((l.v7 as i64) != 1_i64) { 20 } else { 31 });
        }
        20 => {
            l.v25 = (((l.v7 as i64).wrapping_sub(1_i64)) & 7_i64);
            return Some(if (((l.v7 as i64).wrapping_sub(2_i64)) < 7_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(27);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v26 = ((((l.v7 as i64).wrapping_sub(1_i64)) & -8_i64) as u64);
            return Some(24);
        }
        24 => {
            let _ = (l.v23, 0_i64);
            let _ = ((l.v23.wrapping_add(16_i64)), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v23.wrapping_add(32_i64)), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v23.wrapping_add(48_i64)), 0_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v23.wrapping_add(64_i64)), 0_i64);
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v23.wrapping_add(80_i64)), 0_i64);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v23.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(112_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(144_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(160_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(176_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(192_i64)), 0_i64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            let _ = ((l.v23.wrapping_add(208_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(224_i64)), 0_i64);
            let _ = ((l.v23.wrapping_add(240_i64)), 0_i64);
            l.v23 = (l.v23 as i64).wrapping_add(256_i64);
            l.v26 = ((l.v26 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v26 as i64) != 0_i64) { 24 } else { 25 });
        }
        25 => {
            return Some(if ((((l.v7 as i64).wrapping_sub(1_i64)) & 7_i64) != 0_i64) { 26 } else { 30 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = (l.v23, 0_i64);
            let _ = ((l.v23.wrapping_add(16_i64)), 0_i64);
            l.v23 = (l.v23 as i64).wrapping_add(32_i64);
            l.v25 = (l.v25 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v25 != 0_i64) { 28 } else { 29 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v24 = ((l.v7 as i64) as u64);
            l.v22 = ((l.v7 as i64).wrapping_add((l.v22.wrapping_sub(1_i64))));
            return Some(31);
        }
        31 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (l.v23, 0_i64);
            let _ = ((l.v23.wrapping_add(16_i64)), 0_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v22.wrapping_add(1_i64)));
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.a1.wrapping_add(88_i64)), 0_i64);
            return Some(if ((l.v24 as i64) > (l.a1.wrapping_add(72_i64))) { 32 } else { 33 });
        }
        32 => {
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = sub_1925a0(&[(l.a1.wrapping_add(72_i64)), 0_i64, (l.v7 as i64), 4_i64, 16_i64]);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v27 = (l.a1.wrapping_add(88_i64));
            return Some(34);
        }
        33 => {
            l.v27 = 0_i64;
            return Some(34);
        }
        34 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v28 = ((l.a1.wrapping_add(80_i64)).wrapping_add((16_i64.wrapping_mul(l.v27))));
            return Some(if ((l.v7 as i64) != 1_i64) { 35 } else { 46 });
        }
        35 => {
            l.v29 = (((l.v7 as i64).wrapping_sub(1_i64)) & 3_i64);
            return Some(if (((l.v7 as i64).wrapping_sub(2_i64)) < 3_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(42);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v30 = ((((l.v7 as i64).wrapping_sub(1_i64)) & -4_i64) as u64);
            return Some(39);
        }
        39 => {
            let _ = (l.v28, 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(1_i64)), 1065353216_i64);
            let _ = ((l.v28.wrapping_add(2_i64)), 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(3_i64)), 1065353216_i64);
            let _ = ((l.v28.wrapping_add(4_i64)), 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(5_i64)), 1065353216_i64);
            let _ = ((l.v28.wrapping_add(6_i64)), 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(7_i64)), 1065353216_i64);
            l.v28 = (l.v28 as i64).wrapping_add(8_i64);
            l.v30 = ((l.v30 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v30 as i64) != 0_i64) { 39 } else { 40 });
        }
        _ => None,
    }
}

// split-helper 2/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part1(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((((l.v7 as i64).wrapping_sub(1_i64)) & 3_i64) != 0_i64) { 41 } else { 45 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (l.v28, 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(1_i64)), 1065353216_i64);
            l.v28 = (l.v28 as i64).wrapping_add(2_i64);
            l.v29 = (l.v29 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v29 != 0_i64) { 43 } else { 44 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v27 = ((l.v7 as i64).wrapping_add((l.v27.wrapping_sub(1_i64))));
            return Some(46);
        }
        46 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v296 = (l.a1.wrapping_add(64_i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v297 = (l.a1.wrapping_add(88_i64));
            let _ = (l.v28, 4575657222473777152_i64);
            let _ = ((l.v28.wrapping_add(1_i64)), 1065353216_i64);
            l.v31 = (l.v27.wrapping_add(1_i64));
            l.v15 = ((l.v7 as i64) as u64);
            return Some(48);
        }
        47 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v296 = (l.a1.wrapping_add(64_i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(64_i64)), 0_i64);
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v297 = (l.a1.wrapping_add(88_i64));
            l.v31 = 0_i64;
            l.v19 = (((l.v264 as i64) as u32) as i64);
            return Some(48);
        }
        48 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.a1.wrapping_add(88_i64)), l.v31);
            l.v32 = ((l.a1.wrapping_add(160_i64)) as u64);
            l.v33 = (((l.v15 as i64).wrapping_sub((l.v32 as i64))) as u64);
            l.v275 = l.a1;
            return Some(if ((l.v15 as i64) > (l.v32 as i64)) { 49 } else { 65 });
        }
        49 => {
            l.v34 = (l.a1.wrapping_add(160_i64));
            return Some(if ((l.v33 as i64) > ((l.a1.wrapping_add(144_i64)).wrapping_sub((l.v32 as i64)))) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_1925a0(&[(l.a1.wrapping_add(144_i64)), (l.v32 as i64), (l.v33 as i64), 8_i64, 24_i64]);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v34 = (l.a1.wrapping_add(160_i64));
            return Some(51);
        }
        51 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v35 = ((l.a1.wrapping_add(152_i64)).wrapping_add((24_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v33 as i64) >= 2_i64) { 52 } else { 63 });
        }
        52 => {
            l.v36 = (((l.v267 as i64).wrapping_add((!(l.v32 as i64)))) as u64);
            l.v37 = ((l.v36 as i64) & 3_i64);
            return Some(if (((l.v33 as i64).wrapping_sub(2_i64)) < 3_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(59);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v38 = (((l.v36 as i64) & -4_i64) as u64);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(56);
        }
        56 => {
            let _ = (l.v35, 0_i64);
            let _ = ((l.v35.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v35.wrapping_add(16_i64)), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v35.wrapping_add(32_i64)), 4_i64);
            let _ = ((l.v35.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v35.wrapping_add(56_i64)), 4_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v35.wrapping_add(64_i64)), 0_i64);
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v35.wrapping_add(80_i64)), 4_i64);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v35.wrapping_add(88_i64)), 0_i64);
            l.v35 = (l.v35 as i64).wrapping_add(96_i64);
            l.v38 = ((l.v38 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v38 as i64) != 0_i64) { 56 } else { 57 });
        }
        57 => {
            return Some(if (l.v37 != 0_i64) { 58 } else { 62 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = (l.v35, 0_i64);
            let _ = ((l.v35.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v35.wrapping_add(16_i64)), 0_i64);
            l.v35 = (l.v35 as i64).wrapping_add(24_i64);
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v37 != 0_i64) { 60 } else { 61 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v34 = ((l.v33 as i64).wrapping_add((l.v34.wrapping_sub(1_i64))));
            return Some(63);
        }
        63 => {
            l.v298 = (l.a1.wrapping_add(152_i64));
            let _ = (l.v35, 0_i64);
            let _ = ((l.v35.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v35.wrapping_add(16_i64)), 0_i64);
            l.v39 = (l.v34.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(160_i64)), l.v39);
            l.v40 = (l.a1.wrapping_add(152_i64));
            return Some(76);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v40 = (l.a1.wrapping_add(152_i64));
            let _ = ((l.a1.wrapping_add(160_i64)), (l.v15 as i64));
            l.v41 = ((l.v32 as i64).wrapping_sub((l.v15 as i64)));
            return Some(if (l.v41 != 0_i64) { 66 } else { 74 });
        }
        66 => {
            l.v52 = (l.v40.wrapping_add(((3_i64.wrapping_mul((l.v15 as i64))).wrapping_add(1_i64))));
            return Some(67);
        }
        67 => {
            return Some(if ((l.v52.wrapping_sub(1_i64)) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v19 = (((l.v264 as i64) as u32) as i64);
            return Some(69);
        }
        69 => {
            l.v52 = (l.v52 as i64).wrapping_add(3_i64);
            l.v41 = (l.v41 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v41 != 0_i64) { 67 } else { 70 });
        }
        70 => {
            l.v40 = (l.v275.wrapping_add(19_i64));
            l.v39 = (l.v275.wrapping_add(20_i64));
            l.v298 = (l.v275.wrapping_add(19_i64));
            return Some(if (l.v39 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(76);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(103);
        }
        74 => {
            l.v39 = (l.v15 as i64);
            l.v298 = (l.a1.wrapping_add(152_i64));
            return Some(if ((l.v15 as i64) != 0_i64) { 75 } else { 102 });
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v42 = (l.v40.wrapping_add((3_i64.wrapping_mul(l.v39))));
            l.v43 = ((l.v267 as i64) as u64);
            // field: Geometry::skinning_niche (i64 @ +184)
            l.v44 = (l.v301.wrapping_add(184_i64));
            l.v45 = -1_i64;
            l.v276 = l.v42;
            return Some(77);
        }
        77 => {
            return Some(if true { 78 } else { 90 });
        }
        78 => {
            let _ = ((l.v40.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v43 as i64) == 0_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = sub_172658(&[(l.v43 as i64), (l.v43 as i64), 0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part2(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v47 = ((l.v44.wrapping_sub(3_i64)) as u64);
            return Some(if (l.v44 > (l.v47 as i64)) { 81 } else { 82 });
        }
        81 => {
            l.v47 = (l.v44 as u64);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v47 as i64) != 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(90);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v46 = 0_i64;
            return Some(86);
        }
        86 => {
            l.v44 = (l.v44 as i64).wrapping_add(26_i64);
            let _ = ((l.v40.wrapping_add(2_i64)), l.v46);
            l.v40 = (l.v40 as i64).wrapping_add(3_i64);
            return Some(if (l.v40 == l.v42) { 87 } else { 89 });
        }
        87 => {
            return Some(104);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(77);
        }
        90 => {
            return Some(if ((l.v47 as i64) > l.v40) { 91 } else { 95 });
        }
        91 => {
            l.v51 = l.v42;
            let _ = sub_1925a0(&[l.v40, 0_i64, (l.v47 as i64), 4_i64, 8_i64]);
            l.v42 = l.v51;
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v43 = ((l.v267 as i64) as u64);
            l.v48 = (l.v40.wrapping_add(2_i64));
            l.v49 = (l.v40.wrapping_add(1_i64));
            l.v50 = (l.v49.wrapping_add(l.v48));
            return Some(if ((l.v47 as i64) == 1_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(97);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(100);
        }
        95 => {
            l.v48 = 0_i64;
            l.v49 = (l.v40.wrapping_add(1_i64));
            l.v50 = l.v49;
            return Some(if ((l.v47 as i64) == 1_i64) { 96 } else { 99 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = (l.v50, 0_i64);
            l.v46 = (l.v48.wrapping_add(1_i64));
            return Some(86);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = memset(&[l.v50, 0_i64, ((8_i64.wrapping_mul((l.v47 as i64))).wrapping_sub(8_i64))]);
            l.v42 = l.v276;
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v43 = ((l.v267 as i64) as u64);
            l.v50 = (l.v49.wrapping_add((((l.v47 as i64).wrapping_sub(1_i64)).wrapping_add(l.v48))));
            l.v48 = ((l.v47 as i64).wrapping_add((l.v48.wrapping_sub(1_i64))));
            return Some(97);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v43 = ((l.v267 as i64) as u64);
            return Some(104);
        }
        104 => {
            l.v53 = l.v275;
            l.v54 = (l.v275.wrapping_add(2_i64));
            return Some(if (l.v54 != 0_i64) { 105 } else { 459 });
        }
        105 => {
            l.v305 = (l.v300.wrapping_add(152_i64));
            l.v292 = ((l.v300.wrapping_add(160_i64)) as u64);
            l.v303 = (l.v275.wrapping_add(21_i64));
            l.v55 = (0_i64 as u64);
            l.v286 = l.v54;
            return Some(106);
        }
        106 => {
            return Some(if true { 107 } else { 394 });
        }
        107 => {
            l.v56 = ((l.v53.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v55 as i64) >= (l.v56 as i64)) { 108 } else { 109 });
        }
        108 => {
            let _ = sub_172658(&[(l.v55 as i64), (l.v56 as i64), 0_i64]);
            return Some(109);
        }
        109 => {
            l.v57 = (l.v53.wrapping_add(1_i64));
            let _ = ((l.v57.wrapping_add((((l.v55 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(60_i64)))), 0_i64);
            return Some(if ((l.v57.wrapping_add((((l.v55 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(59_i64)))) == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(390);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v58 = (((l.v55 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(l.v57));
            l.v59 = ((l.v58.wrapping_add(8_i64)) as u64);
            return Some(if (((l.v59 as i64) >= (l.v292 as i64)) || ((l.v58.wrapping_add(56_i64)) != 1_i64)) { 113 } else { 115 });
        }
        113 => {
            return Some(390);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v58.wrapping_add(57_i64)) == 0_i64) { 116 } else { 117 });
        }
        116 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(48_i64)));
            return Some(117);
        }
        117 => {
            l.v60 = (l.v305.wrapping_add((56_i64.wrapping_mul((l.v59 as i64)))));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (((l.v10 as i64).wrapping_add(0_i64)).wrapping_mul((l.v299 as i64))));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v9 = ((l.v60.wrapping_add(48_i64)) as i128);
            l.v13 = ((l.v58.wrapping_add(44_i64)) as i128);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), (((l.v13 as i64).wrapping_add(0_i64)).wrapping_add(((l.v10 as i64).wrapping_add(0_i64)))));
            l.v61 = ((l.v58.wrapping_add(61_i64)) as i8);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 118 } else { 120 });
        }
        118 => {
            return Some(394);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part3(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_8f2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f7970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v61 as i64) == 2_i64) { 121 } else { 126 });
        }
        121 => {
            l.v62 = (l.v58.wrapping_add(16_i64));
            l.v53 = l.v275;
            return Some(if ((l.v62 == -1_i64) || ((l.v62 & 1_i64) == 0_i64)) { 122 } else { 124 });
        }
        122 => {
            return Some(421);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(430);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v53 = l.v275;
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(52_i64)));
            return Some(if ((l.v58.wrapping_add(24_i64)) != 1_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(146);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v65 = ((l.v58.wrapping_add(32_i64)) as f32);
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(40_i64)));
            return Some(if (l.v19 >= (l.v65 as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(135);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(28_i64)));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(36_i64)));
            return Some(if (((l.v11 as i64).wrapping_add(0_i64)) < l.v19) { 134 } else { 140 });
        }
        134 => {
            let _ = (((l.v12 as i64).wrapping_add(1_i64)), (((l.v19 as u64) >> 32) as i64));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (({ let _d = ((l.v65 as i64).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))); if _d == 0 { 0_i64 } else { ((l.v19.wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))).wrapping_mul((((l.v9 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))))).wrapping_div(_d) } }).wrapping_add(((l.v10 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), ((l.v12 as i64).wrapping_add(0_i64)));
            return Some(135);
        }
        135 => {
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v9 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v19 > (l.v65 as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(142);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(146);
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(36_i64)));
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v10 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v19 > (l.v65 as i64)) { 141 } else { 145 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v58.wrapping_add(24_i64)), 0_i64);
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 143 } else { 144 });
        }
        143 => {
            let _ = ((l.v58.wrapping_add(56_i64)), 0_i64);
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v288 as i64).wrapping_add(0_i64)), ((l.v14 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v14 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 147 } else { 389 });
        }
        147 => {
            l.v278 = ((l.v13 as i64) as i128);
            let _ = sub_8f2ea0(&[l.v303, l.v301, (l.v43 as i64)]);
            l.v68 = ((l.v278 as i64) as i128);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v43 = ((l.v267 as i64) as u64);
            l.v69 = (l.v60.wrapping_add(40_i64));
            return Some(if (l.v69 != 0_i64) { 148 } else { 388 });
        }
        148 => {
            l.v302 = l.v60;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v70 = (l.v60.wrapping_add(32_i64));
            l.v71 = (l.v70.wrapping_add((l.v69.wrapping_shl((6_i64 as u32)))));
            l.v287 = (l.v53.wrapping_add(22_i64));
            l.v72 = ((l.v53.wrapping_add(23_i64)) as u64);
            l.v281 = ((l.v53.wrapping_add(26_i64)) as u64);
            l.v291 = ((l.v53.wrapping_add(25_i64)) as u64);
            l.v290 = l.v71;
            l.v269 = ((l.v72 as i64) as u64);
            return Some(149);
        }
        149 => {
            l.v75 = ((l.v70.wrapping_add(56_i64)) as u64);
            return Some(if ((l.v72 as i64) > (l.v75 as i64)) { 150 } else { 276 });
        }
        150 => {
            return Some(match (l.v70.wrapping_add(24_i64)) {
                0_i64 => 152, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 154, /* serde enum PrefabGen::Geo */
                2_i64 => 235, /* serde enum PrefabGen::LoadObj */
                3_i64 => 237, /* serde enum PrefabGen::Sprite */
                4_i64 => 254, /* serde enum PrefabGen::Unknown */
                _ => 275, /* unrecovered default arm at 0x8fd800 */
            });
        }
        151 => {
            return Some(152);
        }
        152 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_8f7970(&[l.ptr, l.v70, (l.v70.wrapping_add(40_i64)), (l.v70.wrapping_add(48_i64)), (l.v68 as i64)]);
            l.v72 = ((l.v269 as i64) as u64);
            l.v68 = ((l.v278 as i64) as i128);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v76 = (6_i64.wrapping_mul((l.v75 as i64)));
            l.v77 = l.v287;
            let _ = ((((l.v287.wrapping_add((l.v76.wrapping_add(3_i64)))) as u32) as i64), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.v77.wrapping_add((l.v76.wrapping_add(2_i64)))), (l.ptr.wrapping_add(0_i64)));
            return Some(233);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v102 = (l.v70.wrapping_add(40_i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v103 = ((l.v70.wrapping_add(48_i64)) as u64);
            l.v104 = (l.v70.wrapping_add(8_i64));
            l.v105 = ((l.v70.wrapping_add(16_i64)) as u64);
            l.v8 = (0_i64 as i128);
            return Some(if (((l.v105 as i64) == 0_i64) || ({ let _ = ({ l.v106 = (l.v104 as f32); (l.v106 as i64) }); (l.v104 >= ((l.v68 as i64).wrapping_add(0_i64))) })) { 155 } else { 157 });
        }
        155 => {
            l.v109 = (0_i64 as u64);
            l.v110 = (0_i64 as u64);
            return Some(187);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (((l.v68 as i64).wrapping_add(0_i64)) >= (l.v104.wrapping_add(((l.v105 as i64).wrapping_sub(1_i64))))) { 158 } else { 160 });
        }
        158 => {
            l.v109 = (((l.v105 as i64).wrapping_sub(1_i64)) as u64);
            l.v110 = (((l.v105 as i64).wrapping_sub(1_i64)) as u64);
            return Some(187);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part4(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            return Some(if ((l.v105 as i64) == 1_i64) { 161 } else { 165 });
        }
        161 => {
            l.v107 = (0_i64 as u64);
            l.v108 = 1_i64;
            return Some(if (((l.v68 as i64).wrapping_add(0_i64)) < (l.v106 as i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(171);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(176);
        }
        165 => {
            l.v128 = ((l.v70.wrapping_add(16_i64)) as u64);
            l.v129 = (0_i64 as u64);
            return Some(166);
        }
        166 => {
            l.v107 = ((((l.v128 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((l.v129 as i64))) as u64);
            return Some(if ((l.v104.wrapping_add((l.v107 as i64))) > ((l.v68 as i64).wrapping_add(0_i64))) { 167 } else { 168 });
        }
        167 => {
            l.v107 = ((l.v129 as i64) as u64);
            return Some(168);
        }
        168 => {
            l.v128 = ((l.v128 as i64).wrapping_sub(((l.v128 as i64).wrapping_shr((1_i64 as u32)))) as u64);
            l.v129 = ((l.v107 as i64) as u64);
            return Some(if ((l.v128 as i64) > 1_i64) { 166 } else { 169 });
        }
        169 => {
            l.v106 = ((l.v104.wrapping_add((l.v107 as i64))) as f32);
            l.v108 = 1_i64;
            return Some(if (((l.v68 as i64).wrapping_add(0_i64)) < (l.v106 as i64)) { 170 } else { 175 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((l.v106 as i64) >= ((l.v68 as i64).wrapping_add(0_i64))) { 172 } else { 173 });
        }
        172 => {
            l.v108 = 0_i64;
            return Some(173);
        }
        173 => {
            return Some(180);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(if ((l.v106 as i64) >= ((l.v68 as i64).wrapping_add(0_i64))) { 177 } else { 179 });
        }
        177 => {
            l.v109 = ((l.v107 as i64) as u64);
            l.v110 = ((l.v107 as i64) as u64);
            return Some(187);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v110 = ((l.v108.wrapping_add(((l.v107 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if ((l.v110 as i64) >= (l.v105 as i64)) { 181 } else { 182 });
        }
        181 => {
            let _ = sub_172658(&[(l.v108.wrapping_add(((l.v107 as i64).wrapping_sub(1_i64)))), (l.v105 as i64), 0_i64]);
            return Some(182);
        }
        182 => {
            l.v109 = (((l.v107 as i64).wrapping_add(l.v108)) as u64);
            return Some(if ((l.v109 as i64) >= (l.v105 as i64)) { 183 } else { 184 });
        }
        183 => {
            let _ = sub_172658(&[(l.v109 as i64), (l.v105 as i64), 0_i64]);
            return Some(184);
        }
        184 => {
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (((l.v104.wrapping_add(((l.v109 as i64).wrapping_sub(1_i64)))) as u32) as i64));
            l.v130 = ((l.v104.wrapping_add((l.v109 as i64))) as f32);
            l.v8 = (0_i64 as i128);
            return Some(if ((l.v130 as i64) > ((l.v10 as i64).wrapping_add(0_i64))) { 185 } else { 186 });
        }
        185 => {
            l.v8 = ((l.v68 as i64) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v130 as i64).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))); if _d == 0 { 0_i64 } else { (((l.v68 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))).wrapping_div(_d) } }));
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v111 = ((l.v70.wrapping_add(60_i64)) as i32);
            return Some(if ((l.v111 as i64) == 2_i64) { 188 } else { 220 });
        }
        188 => {
            return Some(if ((l.v110 as i64) == (l.v109 as i64)) { 189 } else { 193 });
        }
        189 => {
            l.v112 = (((3_i64.wrapping_mul((l.v109 as i64))).wrapping_add(1_i64)) as u64);
            l.v113 = (0_i64 as i128);
            return Some(if ((l.v112 as i64) < (l.v103 as i64)) { 190 } else { 191 });
        }
        190 => {
            l.v113 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v112 as i64))))) as i128);
            return Some(191);
        }
        191 => {
            return Some(207);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(if ((l.v109 as i64) >= (l.v105 as i64)) { 194 } else { 195 });
        }
        194 => {
            let _ = sub_172658(&[(l.v109 as i64), (l.v105 as i64), 0_i64]);
            return Some(195);
        }
        195 => {
            return Some(if ((l.v110 as i64) >= (l.v105 as i64)) { 196 } else { 197 });
        }
        196 => {
            let _ = sub_172658(&[(l.v110 as i64), (l.v105 as i64), 0_i64]);
            return Some(197);
        }
        197 => {
            l.v116 = (((3_i64.wrapping_mul((l.v110 as i64))).wrapping_add(1_i64)) as u64);
            l.v117 = (0_i64 as i128);
            return Some(if ((l.v116 as i64) < (l.v103 as i64)) { 198 } else { 199 });
        }
        198 => {
            l.v117 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v116 as i64))))) as i128);
            return Some(199);
        }
        199 => {
            l.v118 = (((3_i64.wrapping_mul((l.v110 as i64))).wrapping_add(2_i64)) as u64);
            l.v11 = (0_i64 as i128);
            return Some(if ((l.v118 as i64) >= (l.v103 as i64)) { 200 } else { 210 });
        }
        _ => None,
    }
}

// split-helper 6/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part5(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_8f73f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f7970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v119 = (((3_i64.wrapping_mul((l.v109 as i64))).wrapping_add(1_i64)) as u64);
            l.v12 = (0_i64 as i128);
            return Some(if ((l.v119 as i64) < (l.v103 as i64)) { 201 } else { 203 });
        }
        201 => {
            return Some(214);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v120 = (3_i64.wrapping_mul((l.v109 as i64)));
            l.v13 = (0_i64 as i128);
            return Some(if ((3_i64.wrapping_mul((l.v109 as i64))) >= (l.v103 as i64)) { 205 } else { 209 });
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v121 = ((((l.v104.wrapping_add((l.v109 as i64))) as u32) as i64) as i128);
            let _ = (((l.v121 as i64).wrapping_add(0_i64)), (((l.v121 as i64).wrapping_add(0_i64)).wrapping_sub((l.v104.wrapping_add((l.v110 as i64))))));
            l.v122 = ((l.v8 as i64) as i128);
            l.v123 = ((l.v8 as i64) as i128);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))));
            l.v124 = ((l.v123 as i64) as i128);
            let _ = (((l.v124 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_add(((l.v123 as i64).wrapping_add(0_i64)))));
            l.v125 = ((l.v123 as i64) as i128);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v122 as i64).wrapping_add(0_i64)), ((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))).wrapping_mul(((3.0_f64).to_bits() as i64))));
            l.v126 = ((l.v124 as i64) as i128);
            let _ = (((l.v126 as i64).wrapping_add(0_i64)), ((((l.v124 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v122 as i64).wrapping_add(0_i64)))).wrapping_add(((1.0_f64).to_bits() as i64))));
            let _ = (((l.v125 as i64).wrapping_add(0_i64)), ((((l.v125 as i64).wrapping_add(0_i64)).wrapping_sub(((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))))))).wrapping_add(((l.v8 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v122 as i64).wrapping_add(0_i64)), (((l.v122 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v124 as i64).wrapping_add(0_i64)))));
            l.v14 = (_mm_shuffle_ps(&[(l.v121 as i64), (l.v121 as i64), 0_i64]) as i128);
            l.v113 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v123 as i64), (l.v123 as i64), 0_i64]), (l.v13 as i64)]), (l.v14 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v122 as i64), (l.v122 as i64), 0_i64]), (l.v12 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v125 as i64), (l.v125 as i64), 0_i64]), (l.v11 as i64)]), (l.v14 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v126 as i64), (l.v126 as i64), 0_i64]), (l.v117 as i64)])])])]) as i128);
            return Some(207);
        }
        207 => {
            l.v127 = (_mm_mul_ps(&[(l.v113 as i64), (l.v113 as i64)]) as i128);
            l.v10 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v127 as i64), (l.v127 as i64), 78_i64]), (l.v127 as i64)]) as i128);
            l.v8 = (_mm_sqrt_ps(&[_mm_add_ps(&[_mm_shuffle_ps(&[(l.v10 as i64), (l.v10 as i64), 177_i64]), (l.v10 as i64)])]) as i128);
            l.v9 = (_mm_div_ps(&[(l.v113 as i64), (l.v8 as i64)]) as i128);
            return Some(232);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(218);
        }
        210 => {
            l.v11 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v118 as i64))))) as i128);
            l.v119 = (((3_i64.wrapping_mul((l.v109 as i64))).wrapping_add(1_i64)) as u64);
            l.v12 = (0_i64 as i128);
            return Some(if ((l.v119 as i64) >= (l.v103 as i64)) { 211 } else { 213 });
        }
        211 => {
            return Some(204);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v12 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v119 as i64))))) as i128);
            l.v120 = (3_i64.wrapping_mul((l.v109 as i64)));
            l.v13 = (0_i64 as i128);
            return Some(if ((3_i64.wrapping_mul((l.v109 as i64))) >= (l.v103 as i64)) { 215 } else { 217 });
        }
        215 => {
            return Some(206);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v13 = ((l.v102.wrapping_add((16_i64.wrapping_mul(l.v120)))) as i128);
            return Some(206);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v9 = (0_i64 as i128);
            return Some(if ((l.v111 as i64) == 1_i64) { 221 } else { 224 });
        }
        221 => {
            return Some(if ((l.v110 as i64) < (l.v103 as i64)) { 222 } else { 223 });
        }
        222 => {
            l.v9 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v110 as i64))))) as i128);
            return Some(223);
        }
        223 => {
            return Some(231);
        }
        224 => {
            return Some(if ((l.v110 as i64) < (l.v103 as i64)) { 225 } else { 226 });
        }
        225 => {
            l.v9 = ((l.v102.wrapping_add((16_i64.wrapping_mul((l.v110 as i64))))) as i128);
            return Some(226);
        }
        226 => {
            l.v294 = ((l.v9 as i64) as i128);
            return Some(if ((l.v110 as i64) != (l.v109 as i64)) { 227 } else { 230 });
        }
        227 => {
            l.v114 = ((16_i64.wrapping_mul((l.v109 as i64))).wrapping_add(l.v102));
            return Some(if ((l.v109 as i64) >= (l.v103 as i64)) { 228 } else { 229 });
        }
        228 => {
            l.v114 = (l.v294 as i64);
            return Some(229);
        }
        229 => {
            l.v115 = (l.v114 as i128);
            l.v293 = ((l.v9 as i64) as i128);
            let _ = (l.ptr, (l.v115 as i64));
            let _ = sub_8f73f0(&[(l.v294 as i64), (l.v293 as i64), l.ptr, (l.v8 as i64)]);
            l.v72 = ((l.v269 as i64) as u64);
            l.v68 = ((l.v278 as i64) as i128);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v9 = ((l.v294 as i64) as i128);
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = ((l.v287.wrapping_add((6_i64.wrapping_mul((l.v75 as i64))))), (l.v9 as i64));
            return Some(233);
        }
        233 => {
            l.v43 = ((l.v267 as i64) as u64);
            return Some(275);
        }
        234 => {
            return Some(235);
        }
        235 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_8f7970(&[l.ptr, l.v70, (l.v70.wrapping_add(40_i64)), (l.v70.wrapping_add(48_i64)), (l.v68 as i64)]);
            l.v72 = ((l.v269 as i64) as u64);
            l.v68 = ((l.v278 as i64) as i128);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v73 = (6_i64.wrapping_mul((l.v75 as i64)));
            l.v74 = l.v287;
            let _ = (((((l.v287.wrapping_add((l.v73.wrapping_add(4_i64)))) as u64) >> 32) as i64), (l.ptr.wrapping_add(1_i64)));
            let _ = (((l.v74.wrapping_add((l.v73.wrapping_add(3_i64)))).wrapping_add(4_i64)), (l.ptr.wrapping_add(0_i64)));
            return Some(233);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(if ((l.v281 as i64) <= (l.v75 as i64)) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_172658(&[(l.v70.wrapping_add(56_i64)), (l.v281 as i64), 0_i64]);
            return Some(239);
        }
        239 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v93 = ((l.v291 as i64).wrapping_add((24_i64.wrapping_mul((l.v75 as i64)))));
            l.v94 = ((l.v93.wrapping_add(2_i64)) as u64);
            l.v95 = ((l.v70.wrapping_add(28_i64)) as u64);
            l.v96 = (((l.v95 as i64).wrapping_sub((l.v94 as i64))) as u64);
            return Some(if ((l.v95 as i64) > (l.v94 as i64)) { 240 } else { 251 });
        }
        _ => None,
    }
}

// split-helper 7/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part6(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f75a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v97 = (l.v93.wrapping_add(2_i64));
            return Some(if ((l.v96 as i64) > (l.v93.wrapping_sub((l.v94 as i64)))) { 241 } else { 245 });
        }
        241 => {
            l.v131 = ((l.v70.wrapping_add(28_i64)) as u64);
            l.v132 = ((l.v93.wrapping_add(2_i64)) as u64);
            let _ = sub_1925a0(&[l.v93, (l.v132 as i64), (l.v96 as i64), 4_i64, 4_i64]);
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v95 = ((l.v131 as i64) as u64);
            l.v94 = ((l.v132 as i64) as u64);
            l.v54 = l.v286;
            l.v97 = (l.v93.wrapping_add(2_i64));
            l.v98 = (l.v93.wrapping_add(1_i64));
            l.v99 = (l.v98.wrapping_add(l.v97));
            return Some(if ((l.v96 as i64) >= 2_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v100 = ((l.v95 as i64) as u64);
            l.v295 = ((l.v94 as i64) as u64);
            l.v289 = l.v98;
            let _ = memset(&[l.v99, 0_i64, (4_i64.wrapping_mul(((l.v95 as i64).wrapping_add((!(l.v94 as i64))))))]);
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v99 = (l.v289.wrapping_add((l.v97.wrapping_add(((l.v100 as i64).wrapping_sub(((l.v295 as i64).wrapping_sub(1_i64))))))));
            l.v54 = l.v286;
            l.v97 = ((l.v96 as i64).wrapping_add((l.v97.wrapping_sub(1_i64))));
            return Some(244);
        }
        244 => {
            return Some(249);
        }
        245 => {
            l.v98 = (l.v93.wrapping_add(1_i64));
            l.v99 = (l.v98.wrapping_add((l.v94 as i64)));
            return Some(if ((l.v96 as i64) >= 2_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(243);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v71 = l.v290;
            let _ = (l.v99, 0_i64);
            l.v101 = ((l.v97.wrapping_add(1_i64)) as u64);
            let _ = ((l.v93.wrapping_add(2_i64)), (l.v101 as i64));
            l.v95 = ((l.v70.wrapping_add(28_i64)) as u64);
            l.v94 = ((l.v101 as i64) as u64);
            return Some(252);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v71 = l.v290;
            return Some(252);
        }
        252 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_8f75a0(&[l.v70, (l.v95 as i64), (l.v70.wrapping_add(40_i64)), (l.v70.wrapping_add(48_i64)), (l.v93.wrapping_add(1_i64)), (l.v94 as i64), ((l.v68 as i64).wrapping_add(0_i64))]);
            l.v68 = ((l.v278 as i64) as i128);
            l.v43 = ((l.v267 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v72 = ((l.v269 as i64) as u64);
            return Some(275);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(if ((l.v281 as i64) <= (l.v75 as i64)) { 255 } else { 256 });
        }
        255 => {
            let _ = sub_172658(&[(l.v70.wrapping_add(56_i64)), (l.v281 as i64), 0_i64]);
            return Some(256);
        }
        256 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v78 = ((l.v291 as i64).wrapping_add((24_i64.wrapping_mul((l.v75 as i64)))));
            l.v79 = ((l.v78.wrapping_add(2_i64)) as u64);
            l.v80 = ((l.v70.wrapping_add(28_i64)) as u64);
            l.v81 = ((l.v80 as i64).wrapping_sub((l.v79 as i64)));
            l.v289 = l.v78;
            return Some(if ((l.v80 as i64) < (l.v79 as i64)) { 257 } else { 259 });
        }
        257 => {
            return Some(271);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v82 = ((l.v80 as i64).wrapping_add(1_i64));
            l.v83 = ((l.v82.wrapping_sub((l.v79 as i64))) as u64);
            l.v84 = (l.v79 as i64);
            return Some(if ((l.v82.wrapping_sub((l.v79 as i64))) <= (l.v78.wrapping_sub((l.v79 as i64)))) { 260 } else { 266 });
        }
        260 => {
            l.v85 = (l.v78.wrapping_add(1_i64));
            l.v86 = (l.v85.wrapping_add((4_i64.wrapping_mul((l.v79 as i64)))));
            return Some(if ((l.v83 as i64) < 2_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(270);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v87 = ((4_i64.wrapping_mul(l.v81)) as u64);
            l.v295 = ((l.v83 as i64) as u64);
            l.v88 = l.v85;
            let _ = memset(&[l.v86, 0_i64, (l.v87 as i64)]);
            l.v78 = l.v289;
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v86 = (l.v88.wrapping_add(((4_i64.wrapping_mul((l.v84.wrapping_add((l.v82.wrapping_sub((l.v79 as i64))))))).wrapping_sub(4_i64))));
            l.v84 = ((l.v295 as i64).wrapping_add((l.v84.wrapping_sub(1_i64))));
            return Some(270);
        }
        265 => {
            return Some(266);
        }
        266 => {
            let _ = sub_1925a0(&[l.v78, (l.v79 as i64), (l.v82.wrapping_sub((l.v79 as i64))), 4_i64, 4_i64]);
            l.v83 = ((l.v82.wrapping_sub((l.v79 as i64))) as u64);
            l.v78 = l.v289;
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v84 = (l.v289.wrapping_add(2_i64));
            l.v85 = (l.v289.wrapping_add(1_i64));
            l.v86 = (l.v85.wrapping_add((4_i64.wrapping_mul(l.v84))));
            return Some(if ((l.v82.wrapping_sub((l.v79 as i64))) >= 2_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(264);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            let _ = (l.v86, 0_i64);
            let _ = ((l.v78.wrapping_add(2_i64)), (l.v84.wrapping_add(1_i64)));
            l.v71 = l.v290;
            return Some(271);
        }
        271 => {
            l.v89 = (l.v70.wrapping_add(40_i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v90 = ((l.v70.wrapping_add(48_i64)) as u64);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = sub_8f75a0(&[l.v70, 1_i64, l.v89, (l.v90 as i64), l.ptr, 1_i64, ((l.v68 as i64).wrapping_add(0_i64))]);
            l.v91 = ((l.v70.wrapping_add(28_i64)) as u64);
            l.v92 = ((l.v289.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v92 as i64) <= (l.v91 as i64)) { 272 } else { 273 });
        }
        272 => {
            let _ = sub_172658(&[(l.v91 as i64), (l.v92 as i64), 0_i64]);
            return Some(273);
        }
        273 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (((l.ptr.wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v289.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul((l.v91 as i64))))), (l.ptr.wrapping_add(0_i64)));
            l.v43 = ((l.v267 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v54 = l.v286;
            l.v68 = ((l.v278 as i64) as i128);
            l.v72 = ((l.v269 as i64) as u64);
            return Some(275);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v70 = (l.v70 as i64).wrapping_add(64_i64);
            return Some(if (l.v70 != l.v71) { 149 } else { 277 });
        }
        277 => {
            l.v133 = (l.v302.wrapping_add(40_i64));
            l.v53 = l.v275;
            return Some(if (l.v133 != 0_i64) { 278 } else { 387 });
        }
        278 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v134 = (l.v302.wrapping_add(32_i64));
            l.v135 = (l.v134.wrapping_add((l.v133.wrapping_shl((6_i64 as u32)))));
            l.v287 = l.v135;
            return Some(279);
        }
        279 => {
            return Some(if true { 280 } else { 288 });
        }
        _ => None,
    }
}

// split-helper 8/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part7(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_8f73f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v136 = ((l.v134.wrapping_add(56_i64)) as u64);
            return Some(if ((l.v43 as i64) > (l.v136 as i64)) { 281 } else { 283 });
        }
        281 => {
            return Some(288);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v134 = (l.v134 as i64).wrapping_add(64_i64);
            l.v53 = l.v275;
            return Some(if (l.v134 == l.v135) { 285 } else { 287 });
        }
        285 => {
            return Some(390);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(279);
        }
        288 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v137 = ((l.v134.wrapping_add(24_i64)) as i32);
            return Some(match (l.v137 as i64) {
                0_i64 => 290, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 296, /* serde enum PrefabGen::Geo */
                2_i64 => 305, /* serde enum PrefabGen::LoadObj */
                3_i64 => 317, /* serde enum PrefabGen::Sprite */
                4_i64 => 318, /* serde enum PrefabGen::Unknown */
                _ => 386, /* unrecovered default arm at 0x8fd800 */
            });
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v158 = ((l.v275.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v158 as i64) <= (l.v136 as i64)) { 291 } else { 292 });
        }
        291 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), (l.v158 as i64), 0_i64]);
            return Some(292);
        }
        292 => {
            l.v159 = ((l.v275.wrapping_add(23_i64)) as u64);
            return Some(if ((l.v159 as i64) <= (l.v136 as i64)) { 293 } else { 294 });
        }
        293 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), (l.v159 as i64), 0_i64]);
            return Some(294);
        }
        294 => {
            l.v153 = (l.v275.wrapping_add(4_i64));
            l.v160 = (l.v275.wrapping_add(22_i64));
            l.v161 = (3_i64.wrapping_mul((l.v136 as i64)));
            l.v156 = (16_i64.wrapping_mul((l.v136 as i64)));
            l.v157 = (l.v153.wrapping_add(l.v156));
            l.v161 = (l.v161 as i64).wrapping_mul(16_i64);
            l.v9 = ((l.v160.wrapping_add((l.v161.wrapping_add(16_i64)))) as i128);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v160.wrapping_add((l.v161.wrapping_add(24_i64)))));
            return Some(311);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if (l.v296 <= (l.v136 as i64)) { 297 } else { 298 });
        }
        297 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), l.v296, 0_i64]);
            return Some(298);
        }
        298 => {
            l.v164 = ((l.v275.wrapping_add(23_i64)) as u64);
            return Some(if ((l.v164 as i64) <= (l.v136 as i64)) { 299 } else { 300 });
        }
        299 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), (l.v164 as i64), 0_i64]);
            return Some(300);
        }
        300 => {
            l.v165 = (3_i64.wrapping_mul((l.v136 as i64)));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v166 = ((l.v275.wrapping_add(7_i64)).wrapping_add((32_i64.wrapping_mul((l.v136 as i64)))));
            l.v9 = (((l.v275.wrapping_add(22_i64)).wrapping_add((16_i64.wrapping_mul(l.v165)))) as i128);
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v166.wrapping_add(16_i64)));
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 301 } else { 302 });
        }
        301 => {
            let _ = (l.v166, (l.v9 as i64));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            return Some(303);
        }
        302 => {
            let _ = ((l.v182 as i64), ((l.v288 as i64).wrapping_add(0_i64)));
            let _ = ((l.v272 as i64), (((l.v10 as i64).wrapping_add(0_i64)).wrapping_add(((l.v288 as i64).wrapping_add(0_i64)))));
            let _ = ((l.v182 as i64), ({ let _d = (((l.v10 as i64).wrapping_add(0_i64)).wrapping_add(((l.v288 as i64).wrapping_add(0_i64)))); if _d == 0 { 0_i64 } else { ((l.v288 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v293 = (l.v166 as i128);
            let _ = (l.ptr, (l.v9 as i64));
            let _ = sub_8f73f0(&[(l.v294 as i64), (l.v293 as i64), l.ptr, (l.v182 as i64)]);
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v19 = (((l.v264 as i64) as u32) as i64);
            let _ = (l.v166, (l.v294 as i64));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v272 as i64));
            return Some(303);
        }
        303 => {
            let _ = ((l.v166.wrapping_add(16_i64)), ((l.v8 as i64).wrapping_add(0_i64)));
            return Some(315);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v151 = (l.v297 as u64);
            return Some(if (l.v297 <= (l.v136 as i64)) { 306 } else { 308 });
        }
        306 => {
            return Some(323);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v152 = ((l.v275.wrapping_add(23_i64)) as u64);
            return Some(if ((l.v152 as i64) <= (l.v136 as i64)) { 309 } else { 310 });
        }
        309 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), (l.v152 as i64), 0_i64]);
            return Some(310);
        }
        310 => {
            l.v153 = (l.v275.wrapping_add(10_i64));
            l.v154 = (l.v275.wrapping_add(22_i64));
            l.v155 = (3_i64.wrapping_mul((l.v136 as i64)));
            l.v156 = (16_i64.wrapping_mul((l.v136 as i64)));
            l.v157 = (l.v153.wrapping_add(l.v156));
            l.v155 = (l.v155 as i64).wrapping_mul(16_i64);
            l.v9 = ((l.v154.wrapping_add((l.v155.wrapping_add(28_i64)))) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v154.wrapping_add((l.v155.wrapping_add(36_i64)))));
            return Some(311);
        }
        311 => {
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v153.wrapping_add((l.v156.wrapping_add(12_i64)))));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 312 } else { 313 });
        }
        312 => {
            let _ = _mm_storel_ps(&[l.v157, (l.v9 as i64)]);
            let _ = ((l.v157.wrapping_add(2_i64)), ((l.v8 as i64).wrapping_add(0_i64)));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            let _ = ((l.v157.wrapping_add(3_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            return Some(314);
        }
        313 => {
            l.v162 = (((l.v288 as i64).wrapping_add(0_i64)) as i128);
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (((l.v10 as i64).wrapping_add(0_i64)).wrapping_add(((l.v288 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v162 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v10 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v288 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v163 = (1065353216_i64 as i128);
            let _ = (((l.v163 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(({ let _d = ((l.v10 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v288 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }))));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(({ let _d = ((l.v10 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v288 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }))).wrapping_add(((l.v157.wrapping_add(2_i64)).wrapping_mul(((l.v163 as i64).wrapping_add(0_i64)))))));
            l.v13 = (l.v157 as i128);
            l.v12 = (_mm_mul_ps(&[_mm_unpacklo_ps(&[(l.v163 as i64), (l.v163 as i64)]), (l.v13 as i64)]) as i128);
            l.v11 = (_mm_unpacklo_ps(&[(l.v162 as i64), (l.v162 as i64)]) as i128);
            l.v9 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v9 as i64), (l.v11 as i64)]), (l.v12 as i64)]) as i128);
            let _ = _mm_storel_ps(&[l.v157, (l.v9 as i64)]);
            let _ = ((l.v157.wrapping_add(2_i64)), ((l.v8 as i64).wrapping_add(0_i64)));
            let _ = ((l.v157.wrapping_add(3_i64)), ((l.v10 as i64).wrapping_add(0_i64)));
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v43 = ((l.v267 as i64) as u64);
            return Some(284);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v138 = ((l.v275.wrapping_add(26_i64)) as u64);
            return Some(if ((l.v138 as i64) <= (l.v136 as i64)) { 319 } else { 320 });
        }
        319 => {
            let _ = sub_172658(&[(l.v134.wrapping_add(56_i64)), (l.v138 as i64), 0_i64]);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part8(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f75a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v139 = (l.v275.wrapping_add(25_i64));
            l.v140 = (3_i64.wrapping_mul((l.v136 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v141 = ((l.v139.wrapping_add(((24_i64.wrapping_mul((l.v136 as i64))).wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v141 as i64) != 0_i64) { 321 } else { 334 });
        }
        321 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v142 = (l.v139.wrapping_add(((24_i64.wrapping_mul((l.v136 as i64))).wrapping_add(8_i64))));
            l.v143 = malloc(&[(4_i64.wrapping_mul((l.v141 as i64)))]);
            return Some(if (l.v143 == 0_i64) { 322 } else { 324 });
        }
        322 => {
            let _ = sub_16c973(&[4_i64, (4_i64.wrapping_mul((l.v141 as i64)))]);
            return Some(323);
        }
        323 => {
            let _ = sub_172658(&[(l.v136 as i64), (l.v151 as i64), 0_i64]);
            return Some(324);
        }
        324 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v141 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v143);
            l.v270 = l.v143;
            let _ = memcpy(&[l.v143, l.v142, (4_i64.wrapping_mul((l.v141 as i64)))]);
            l.v285 = ((l.v141 as i64) as u64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v137 = ((l.v134.wrapping_add(24_i64)) as i32);
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            l.v140 = (3_i64.wrapping_mul((l.v136 as i64)));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v137 as i64) == 3_i64) { 325 } else { 333 });
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v167 = ((l.v134.wrapping_add(28_i64)) as u64);
            l.v168 = (((l.v167 as i64).wrapping_sub((l.v141 as i64))) as u64);
            return Some(if ((l.v167 as i64) > (l.v141 as i64)) { 327 } else { 330 });
        }
        327 => {
            l.v282 = (l.v134.wrapping_add(28_i64));
            let _ = sub_1925a0(&[l.ptr, (l.v141 as i64), (l.v168 as i64), 4_i64, 4_i64]);
            l.v169 = (l.ptr.wrapping_add(1_i64));
            l.v188 = (l.v285 as i64);
            l.v189 = ((l.ptr.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul((l.v285 as i64)))));
            return Some(if ((l.v168 as i64) >= 2_i64) { 328 } else { 329 });
        }
        328 => {
            l.v273 = (l.ptr.wrapping_add(1_i64));
            let _ = memset(&[l.v189, 0_i64, (4_i64.wrapping_mul((l.v282.wrapping_add((!(l.v141 as i64))))))]);
            l.v169 = l.v273;
            l.v189 = (l.v273.wrapping_add(((4_i64.wrapping_mul((l.v188.wrapping_add((l.v282.wrapping_sub((l.v141 as i64))))))).wrapping_sub(4_i64))));
            l.v188 = ((l.v168 as i64).wrapping_add((l.v188.wrapping_sub(1_i64))));
            return Some(329);
        }
        329 => {
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            let _ = (l.v189, 0_i64);
            l.v285 = ((l.v188.wrapping_add(1_i64)) as u64);
            l.v167 = ((l.v134.wrapping_add(28_i64)) as u64);
            l.v141 = ((l.v188.wrapping_add(1_i64)) as u64);
            l.v140 = (3_i64.wrapping_mul((l.v136 as i64)));
            return Some(331);
        }
        330 => {
            l.v169 = l.v270;
            return Some(331);
        }
        331 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = sub_8f75a0(&[l.v134, (l.v167 as i64), (l.v134.wrapping_add(40_i64)), (l.v134.wrapping_add(48_i64)), l.v169, (l.v141 as i64), ((l.v68 as i64).wrapping_add(0_i64))]);
            return Some(349);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(338);
        }
        334 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v285 = (0_i64 as u64);
            l.v270 = 0_i64;
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v137 as i64) == 3_i64) { 335 } else { 337 });
        }
        335 => {
            return Some(326);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v137 as i64) != 4_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(350);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v144 = ((l.v134.wrapping_add(28_i64)) as u64);
            l.v145 = ((if ((l.v144 as i64) < (l.v141 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v146 = (((l.v144 as i64).wrapping_sub((l.v141 as i64))) as u64);
            return Some(if ((l.v145 as i64) != 0_i64) { 342 } else { 343 });
        }
        342 => {
            l.v147 = (((l.v278 as i64).wrapping_add(0_i64)) as f32);
            l.v140 = (3_i64.wrapping_mul((l.v136 as i64)));
            return Some(346);
        }
        343 => {
            l.v183 = ((l.v134.wrapping_add(28_i64)).wrapping_add(1_i64));
            let _ = sub_1925a0(&[l.ptr, (l.v141 as i64), (l.v183.wrapping_sub((l.v141 as i64))), 4_i64, 4_i64]);
            l.v184 = (l.v285 as i64);
            l.v185 = ((l.ptr.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul((l.v285 as i64)))));
            l.v270 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.v183.wrapping_sub((l.v141 as i64))) >= 2_i64) { 344 } else { 345 });
        }
        344 => {
            l.v186 = ((4_i64.wrapping_mul((l.v146 as i64))) as u64);
            l.v187 = (l.ptr.wrapping_add(1_i64));
            l.v291 = ((l.v285 as i64) as u64);
            let _ = memset(&[l.v185, 0_i64, (l.v186 as i64)]);
            l.v185 = (l.v187.wrapping_add(((4_i64.wrapping_mul(((l.v291 as i64).wrapping_add((l.v183.wrapping_sub((l.v141 as i64))))))).wrapping_sub(4_i64))));
            l.v184 = ((l.v183.wrapping_sub((l.v141 as i64))).wrapping_add(((l.v291 as i64).wrapping_sub(1_i64))));
            return Some(345);
        }
        345 => {
            l.v147 = (((l.v278 as i64).wrapping_add(0_i64)) as f32);
            l.v140 = (3_i64.wrapping_mul((l.v136 as i64)));
            let _ = (l.v185, 0_i64);
            l.v285 = ((l.v184.wrapping_add(1_i64)) as u64);
            l.v141 = ((l.v184.wrapping_add(1_i64)) as u64);
            return Some(346);
        }
        346 => {
            l.v148 = (l.v134.wrapping_add(40_i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v149 = ((l.v134.wrapping_add(48_i64)) as u64);
            let _ = (((l.v293 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_8f75a0(&[l.v134, 1_i64, l.v148, (l.v149 as i64), (l.v293 as i64), 1_i64, (l.v147 as i64)]);
            l.v150 = ((l.v134.wrapping_add(28_i64)) as u64);
            return Some(if ((l.v141 as i64) <= (l.v150 as i64)) { 347 } else { 348 });
        }
        347 => {
            let _ = sub_172658(&[(l.v150 as i64), (l.v141 as i64), 0_i64]);
            return Some(348);
        }
        348 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v293 as i64).wrapping_add(0_i64)));
            let _ = ((l.v270.wrapping_add((l.v150 as i64))), ((l.v293 as i64).wrapping_add(0_i64)));
            return Some(349);
        }
        349 => {
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            return Some(350);
        }
        350 => {
            l.v170 = ((l.v275.wrapping_add(20_i64)) as u64);
            return Some(if ((l.v170 as i64) <= (l.v136 as i64)) { 351 } else { 352 });
        }
        351 => {
            let _ = sub_172658(&[(l.v136 as i64), (l.v170 as i64), 0_i64]);
            return Some(352);
        }
        352 => {
            l.v171 = (l.v298.wrapping_add((8_i64.wrapping_mul(l.v140))));
            l.v172 = ((l.v171.wrapping_add(2_i64)) as u64);
            l.v173 = ((l.v285 as i64) as u64);
            l.v174 = (((l.v285 as i64).wrapping_sub((l.v172 as i64))) as u64);
            return Some(if ((l.v285 as i64) <= (l.v172 as i64)) { 353 } else { 355 });
        }
        353 => {
            return Some(363);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(if ((l.v174 as i64) > (l.v171.wrapping_sub((l.v172 as i64)))) { 356 } else { 360 });
        }
        356 => {
            let _ = sub_1925a0(&[l.v171, (l.v172 as i64), ((l.v285 as i64).wrapping_sub((l.v172 as i64))), 4_i64, 8_i64]);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 0_i64);
            l.v172 = ((l.v171.wrapping_add(2_i64)) as u64);
            l.v175 = (l.v171.wrapping_add(1_i64));
            l.v176 = (l.v175.wrapping_add((8_i64.wrapping_mul((l.v172 as i64)))));
            return Some(if ((l.v174 as i64) < 2_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(362);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(384);
        }
        _ => None,
    }
}

// split-helper 10/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part9(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        360 => {
            l.v175 = (l.v171.wrapping_add(1_i64));
            l.v176 = (l.v175.wrapping_add((8_i64.wrapping_mul((l.v172 as i64)))));
            return Some(if ((l.v174 as i64) < 2_i64) { 361 } else { 383 });
        }
        361 => {
            return Some(362);
        }
        362 => {
            let _ = (l.v176, 0_i64);
            let _ = ((l.v171.wrapping_add(2_i64)), ((l.v172 as i64).wrapping_add(1_i64)));
            return Some(363);
        }
        363 => {
            return Some(if ((l.v134.wrapping_add(24_i64)) == 4_i64) { 364 } else { 365 });
        }
        364 => {
            l.v177 = ((l.v134.wrapping_add(28_i64)) as u64);
            l.v178 = (((l.v177 as i64).wrapping_add(1_i64)) as u64);
            l.v54 = l.v286;
            l.v135 = l.v287;
            return Some(372);
        }
        365 => {
            l.v54 = l.v286;
            l.v135 = l.v287;
            return Some(if ((l.v173 as i64) == 0_i64) { 366 } else { 371 });
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(369);
        }
        369 => {
            l.v43 = ((l.v267 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), ((l.v278 as i64).wrapping_add(0_i64)));
            return Some(284);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v177 = (0_i64 as u64);
            l.v178 = ((l.v173 as i64) as u64);
            return Some(372);
        }
        372 => {
            l.v179 = (l.ptr.wrapping_add(1_i64));
            return Some(373);
        }
        373 => {
            return Some(if ((l.v177 as i64) < (l.v173 as i64)) { 374 } else { 380 });
        }
        374 => {
            l.v180 = ((l.v171.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v177 as i64) >= (l.v180 as i64)) { 375 } else { 376 });
        }
        375 => {
            let _ = sub_172658(&[(l.v177 as i64), (l.v180 as i64), 0_i64]);
            return Some(376);
        }
        376 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v179.wrapping_add((l.v177 as i64))));
            l.v181 = (l.v171.wrapping_add(1_i64));
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v181.wrapping_add(((8_i64.wrapping_mul((l.v177 as i64))).wrapping_add(4_i64)))));
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 377 } else { 378 });
        }
        377 => {
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), ((l.v13 as i64).wrapping_add(0_i64)));
            return Some(379);
        }
        378 => {
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (((l.v9 as i64).wrapping_add(0_i64)).wrapping_add(((l.v13 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v181.wrapping_add((8_i64.wrapping_mul((l.v177 as i64))))));
            let _ = (((l.v11 as i64).wrapping_add(1_i64)), ((l.v13 as i64).wrapping_add(1_i64)));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), ((({ let _d = ((l.v9 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v13 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }).wrapping_mul((((l.v8 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))))).wrapping_add(((l.v10 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v11 as i64).wrapping_add(0_i64)));
            return Some(379);
        }
        379 => {
            let _ = ((l.v181.wrapping_add((8_i64.wrapping_mul((l.v177 as i64))))), ((l.v8 as i64).wrapping_add(0_i64)));
            let _ = ((l.v181.wrapping_add(((8_i64.wrapping_mul((l.v177 as i64))).wrapping_add(4_i64)))), ((l.v9 as i64).wrapping_add(0_i64)));
            return Some(380);
        }
        380 => {
            l.v177 = (l.v177 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v178 as i64) != (l.v177 as i64)) { 373 } else { 381 });
        }
        381 => {
            return Some(367);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v271 = l.v175;
            let _ = memset(&[l.v176, 0_i64, ((8_i64.wrapping_mul((l.v174 as i64))).wrapping_sub(8_i64))]);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), ((l.v288 as i64).wrapping_add(0_i64)));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 0_i64);
            l.v176 = (l.v271.wrapping_add(((8_i64.wrapping_mul(((l.v172 as i64).wrapping_add((l.v174 as i64))))).wrapping_sub(8_i64))));
            l.v172 = (((l.v174 as i64).wrapping_add(((l.v172 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(362);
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
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(if (0_i64 == l.v54) { 391 } else { 393 });
        }
        391 => {
            return Some(460);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(106);
        }
        394 => {
            l.v63 = (l.v58.wrapping_add(16_i64));
            return Some(if ((l.v61 as i64) != 0_i64) { 395 } else { 435 });
        }
        395 => {
            return Some(if (l.v63 == -1_i64) { 396 } else { 400 });
        }
        396 => {
            let _ = ((l.v58.wrapping_add(16_i64)), 0_i64);
            l.v63 = 0_i64;
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 397 } else { 399 });
        }
        397 => {
            return Some(415);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(404);
        }
        _ => None,
    }
}

// split-helper 11/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part10(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 401 } else { 403 });
        }
        401 => {
            return Some(415);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if ((((l.v13 as i64).wrapping_add(0_i64)) >= ((l.v9 as i64).wrapping_add(0_i64))) || (((l.v13 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64))) { 405 } else { 414 });
        }
        405 => {
            l.v268 = (((l.v10 as i64).wrapping_add(0_i64)) as u32);
            l.v277 = ((l.v13 as i64) as i128);
            l.v288 = ((l.v9 as i64) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), sub_1fa2410(&[({ let _d = ((l.v9 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v13 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }), (l.v9 as i64), (l.v10 as i64), (l.v11 as i64)]));
            l.v66 = (fabs(&[((l.v8 as i64).wrapping_add(0_i64))]) as f32);
            l.v67 = (l.v66 as i64);
            return Some(if ((l.v66 as i64) > ((9.2233715e18_f64).to_bits() as i64)) { 406 } else { 407 });
        }
        406 => {
            l.v67 = 9223372036854775807_i64;
            return Some(407);
        }
        407 => {
            l.v63 = (l.v63 as i64).wrapping_add(l.v67);
            return Some(if ((l.v58 == 1_i64) && (((l.v58.wrapping_add(4_i64)).wrapping_sub(l.v63)) <= 0_i64)) { 408 } else { 412 });
        }
        408 => {
            l.v64 = ((l.v58.wrapping_add(58_i64)) as i8);
            return Some(if ((l.v64 as i64) != 0_i64) { 409 } else { 410 });
        }
        409 => {
            let _ = ((l.v58.wrapping_add(57_i64)), 1_i64);
            return Some(411);
        }
        410 => {
            let _ = ((l.v58.wrapping_add(56_i64)), 0_i64);
            return Some(411);
        }
        411 => {
            l.v43 = ((l.v267 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            l.v9 = ((l.v288 as i64) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v268 as i64));
            l.v13 = (_mm_and_ps(&[_mm_cmplt_ss(&[0_i64, (l.v268 as i64)]), (l.v288 as i64)]) as i128);
            let _ = ((l.v58.wrapping_add(44_i64)), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v58.wrapping_add(60_i64)), 1_i64);
            return Some(413);
        }
        412 => {
            l.v9 = ((l.v288 as i64) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v288 as i64).wrapping_add(0_i64)))));
            l.v13 = ((l.v277 as i64) as i128);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), (((l.v277 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v8 as i64).wrapping_add(0_i64)))));
            let _ = ((l.v58.wrapping_add(16_i64)), l.v63);
            let _ = ((l.v58.wrapping_add(44_i64)), (((l.v277 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v8 as i64).wrapping_add(0_i64)))));
            l.v64 = (1_i64 as i8);
            l.v43 = ((l.v267 as i64) as u64);
            l.v19 = (((l.v264 as i64) as u32) as i64);
            return Some(413);
        }
        413 => {
            return Some(416);
        }
        414 => {
            return Some(415);
        }
        415 => {
            let _ = ((l.v58.wrapping_add(44_i64)), ((l.v13 as i64).wrapping_add(0_i64)));
            l.v64 = (1_i64 as i8);
            return Some(416);
        }
        416 => {
            return Some(if (((l.v61 as i64) != 2_i64) || ((l.v63 & 1_i64) == 0_i64)) { 417 } else { 426 });
        }
        417 => {
            l.v53 = l.v275;
            return Some(if ((l.v64 as i64) == 0_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(390);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(421);
        }
        421 => {
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(52_i64)));
            return Some(if ((l.v58.wrapping_add(24_i64)) != 1_i64) { 422 } else { 424 });
        }
        422 => {
            return Some(146);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(130);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v53 = l.v275;
            return Some(if ((l.v64 as i64) == 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(390);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (((l.v9 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v13 as i64).wrapping_add(0_i64)))));
            l.v13 = ((l.v9 as i64) as i128);
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(52_i64)));
            return Some(if ((l.v58.wrapping_add(24_i64)) != 1_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(146);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(130);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(if (l.v63 == -1_i64) { 436 } else { 440 });
        }
        436 => {
            let _ = ((l.v58.wrapping_add(16_i64)), 0_i64);
            l.v53 = l.v275;
            return Some(if (((l.v13 as i64).wrapping_add(0_i64)) >= ((l.v9 as i64).wrapping_add(0_i64))) { 437 } else { 439 });
        }
        437 => {
            return Some(442);
        }
        438 => {
            return Some(439);
        }
        439 => {
            return Some(451);
        }
        _ => None,
    }
}

// split-helper 12/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part11(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v53 = l.v275;
            return Some(if (((l.v13 as i64).wrapping_add(0_i64)) >= ((l.v9 as i64).wrapping_add(0_i64))) { 441 } else { 450 });
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(if ((l.v58.wrapping_add(58_i64)) != 1_i64) { 443 } else { 445 });
        }
        443 => {
            let _ = ((l.v58.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(44_i64)), ((l.v9 as i64).wrapping_add(0_i64)));
            let _ = ((l.v58.wrapping_add(60_i64)), 1_i64);
            return Some(390);
        }
        444 => {
            return Some(445);
        }
        445 => {
            let _ = ((l.v58.wrapping_add(57_i64)), 1_i64);
            let _ = ((l.v58.wrapping_add(44_i64)), ((l.v9 as i64).wrapping_add(0_i64)));
            let _ = ((l.v58.wrapping_add(60_i64)), 1_i64);
            l.v13 = ((l.v9 as i64) as i128);
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(52_i64)));
            return Some(if ((l.v58.wrapping_add(24_i64)) != 1_i64) { 446 } else { 448 });
        }
        446 => {
            return Some(146);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(130);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v9 = (0_i64 as i128);
            return Some(if (((l.v13 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 452 } else { 457 });
        }
        452 => {
            let _ = ((l.v58.wrapping_add(44_i64)), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(52_i64)));
            return Some(if ((l.v58.wrapping_add(24_i64)) != 1_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(146);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(130);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(442);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(460);
        }
        460 => {
            l.v190 = ((l.v53.wrapping_add(14_i64)) as u64);
            l.v191 = l.v53;
            l.v192 = (((l.v43 as i64).wrapping_sub((l.v190 as i64))) as u64);
            return Some(if ((l.v43 as i64) > (l.v190 as i64)) { 461 } else { 480 });
        }
        461 => {
            l.v193 = (l.v190 as i64);
            return Some(if ((l.v192 as i64) > ((l.v191.wrapping_add(12_i64)).wrapping_sub((l.v190 as i64)))) { 462 } else { 463 });
        }
        462 => {
            let _ = sub_1925a0(&[(l.v191.wrapping_add(12_i64)), (l.v190 as i64), ((l.v43 as i64).wrapping_sub((l.v190 as i64))), 16_i64, 64_i64]);
            l.v193 = (l.v191.wrapping_add(14_i64));
            return Some(463);
        }
        463 => {
            l.v194 = ((l.v191.wrapping_add(13_i64)).wrapping_add((l.v193.wrapping_shl((6_i64 as u32)))));
            return Some(if ((l.v192 as i64) >= 2_i64) { 464 } else { 475 });
        }
        464 => {
            l.v195 = (((l.v267 as i64).wrapping_add((!(l.v190 as i64)))) as u64);
            l.v196 = ((l.v195 as i64) & 3_i64);
            return Some(if (((l.v192 as i64).wrapping_sub(2_i64)) < 3_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(471);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v197 = (((l.v195 as i64) & -4_i64) as u64);
            return Some(468);
        }
        468 => {
            let _ = (l.v194, 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v194.wrapping_add(32_i64)), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v194.wrapping_add(48_i64)), 0_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v194.wrapping_add(64_i64)), 0_i64);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v194.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(112_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(160_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(176_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(192_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(224_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(240_i64)), 0_i64);
            l.v194 = (l.v194 as i64).wrapping_add(256_i64);
            l.v197 = ((l.v197 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v197 as i64) != 0_i64) { 468 } else { 469 });
        }
        469 => {
            return Some(if (l.v196 != 0_i64) { 470 } else { 474 });
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            let _ = (l.v194, 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v194.wrapping_add(32_i64)), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v194.wrapping_add(48_i64)), 0_i64);
            l.v194 = (l.v194 as i64).wrapping_add(64_i64);
            l.v196 = (l.v196 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v196 != 0_i64) { 472 } else { 473 });
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v193 = ((l.v192 as i64).wrapping_add((l.v193.wrapping_sub(1_i64))));
            return Some(475);
        }
        475 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (l.v194, 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v194.wrapping_add(32_i64)), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v194.wrapping_add(48_i64)), 0_i64);
            l.v198 = l.v275;
            let _ = ((l.v275.wrapping_add(14_i64)), (l.v193.wrapping_add(1_i64)));
            l.v286 = (l.v275.wrapping_add(17_i64));
            let _ = ((l.v275.wrapping_add(17_i64)), 0_i64);
            l.v43 = ((l.v267 as i64) as u64);
            return Some(if ((l.v267 as i64) <= (l.v275.wrapping_add(15_i64))) { 476 } else { 478 });
        }
        476 => {
            return Some(483);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(594);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part12(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        480 => {
            let _ = ((l.v191.wrapping_add(14_i64)), (l.v43 as i64));
            let _ = ((l.v191.wrapping_add(17_i64)), 0_i64);
            l.v198 = l.v191;
            return Some(if ((l.v43 as i64) != 0_i64) { 481 } else { 596 });
        }
        481 => {
            l.v286 = (l.v191.wrapping_add(17_i64));
            return Some(if ((l.v43 as i64) <= (l.v191.wrapping_add(15_i64))) { 482 } else { 593 });
        }
        482 => {
            return Some(483);
        }
        483 => {
            l.v199 = 0_i64;
            return Some(484);
        }
        484 => {
            l.v200 = (l.v198.wrapping_add(16_i64));
            l.v201 = (l.v200.wrapping_add((3_i64.wrapping_mul(l.v199))));
            return Some(if ((l.v43 as i64) != 1_i64) { 485 } else { 486 });
        }
        485 => {
            let _ = memset(&[l.v201, 0_i64, ((3_i64.wrapping_mul((l.v43 as i64))).wrapping_sub(3_i64))]);
            l.v201 = (l.v200.wrapping_add(((3_i64.wrapping_mul((l.v199.wrapping_add((l.v267 as i64))))).wrapping_sub(3_i64))));
            l.v199 = ((l.v267 as i64).wrapping_add((l.v199.wrapping_sub(1_i64))));
            return Some(486);
        }
        486 => {
            let _ = ((l.v201.wrapping_add(2_i64)), 0_i64);
            let _ = (l.v201, 0_i64);
            l.v198 = l.v275;
            let _ = ((l.v275.wrapping_add(17_i64)), (l.v199.wrapping_add(1_i64)));
            l.v202 = ((l.v304.wrapping_add(1_i64)) as u64);
            l.v203 = ((l.v304.wrapping_add(2_i64)) as u64);
            l.v289 = (l.v304.wrapping_add(5_i64));
            l.v290 = (l.v304.wrapping_add(4_i64));
            l.v204 = (0_i64 as u64);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 0_i64);
            l.v14 = (1065353216_i64 as i128);
            l.v283 = ((l.v203 as i64) as u64);
            l.v291 = ((l.v202 as i64) as u64);
            return Some(487);
        }
        487 => {
            return Some(if true { 488 } else { 592 });
        }
        488 => {
            l.v205 = ((l.v198.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v205 as i64)) { 489 } else { 490 });
        }
        489 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v205 as i64), 0_i64]);
            return Some(490);
        }
        490 => {
            l.v206 = (l.v198.wrapping_add(4_i64));
            l.v207 = (16_i64.wrapping_mul((l.v204 as i64)));
            l.v208 = ((l.v206.wrapping_add(((16_i64.wrapping_mul((l.v204 as i64))).wrapping_add(12_i64)))) as f32);
            return Some(if ((l.v208 as i64) > ((0.0_f64).to_bits() as i64)) { 491 } else { 510 });
        }
        491 => {
            l.v209 = ((l.v206.wrapping_add((16_i64.wrapping_mul((l.v204 as i64))))) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v206.wrapping_add((l.v207.wrapping_add(8_i64)))));
            return Some(if (((l.v14 as i64).wrapping_add(0_i64)) > (l.v208 as i64)) { 492 } else { 495 });
        }
        492 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 493 } else { 494 });
        }
        493 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(494);
        }
        494 => {
            l.v11 = ((l.v14 as i64) as i128);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub((l.v208 as i64))));
            l.v210 = ((l.v14 as i64) as i128);
            let _ = (((l.v210 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))));
            l.v211 = ((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v12 = (((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(16_i64)))) as i128);
            l.v209 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v209 as i64), _mm_shuffle_ps(&[(l.v210 as i64), (l.v210 as i64), 0_i64])]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v11 as i64), (l.v11 as i64), 0_i64]), (l.v12 as i64)])]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(24_i64)))))));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v211 as i64).wrapping_add(((l.v11 as i64).wrapping_add(0_i64)))));
            return Some(495);
        }
        495 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 496 } else { 497 });
        }
        496 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(497);
        }
        497 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = _mm_storel_ps(&[((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(16_i64)))), (l.v209 as i64)]);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(24_i64)))), ((l.v8 as i64).wrapping_add(0_i64)));
            l.v212 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v212 as i64)) { 498 } else { 499 });
        }
        498 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v212 as i64), 0_i64]);
            return Some(499);
        }
        499 => {
            l.v213 = (l.v198.wrapping_add(13_i64));
            l.v214 = (((l.v204 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v215 = ((((((l.v215 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(if ((l.v213.wrapping_add((((l.v204 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(32_i64)))) != 0_i64) { 500 } else { 505 });
        }
        500 => {
            l.v216 = ((l.v214 as i64).wrapping_add(l.v213));
            return Some(if ((l.v216.wrapping_add(36_i64)) == ((l.v209 as i64).wrapping_add(0_i64))) { 501 } else { 504 });
        }
        501 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (_mm_shuffle_ps(&[(l.v209 as i64), (l.v209 as i64), 85_i64]).wrapping_add(0_i64)));
            return Some(if ((l.v216.wrapping_add(40_i64)) == ((l.v11 as i64).wrapping_add(0_i64))) { 502 } else { 503 });
        }
        502 => {
            l.v215 = ((_mm_cvtsi128_si32(&[_mm_cmpneq_ss(&[(l.v216.wrapping_add(44_i64)), (l.v8 as i64)])]) & 1_i64) as i32);
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(if ((l.v204 as i64) >= l.v286) { 506 } else { 507 });
        }
        506 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v286, 0_i64]);
            return Some(507);
        }
        507 => {
            let _ = (((l.v198.wrapping_add(16_i64)).wrapping_add((3_i64.wrapping_mul((l.v204 as i64))))), (l.v215 as i64));
            l.v217 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v217 as i64)) { 508 } else { 509 });
        }
        508 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v217 as i64), 0_i64]);
            return Some(509);
        }
        509 => {
            l.v218 = (l.v198.wrapping_add(13_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v218.wrapping_add(((l.v214 as i64).wrapping_add(32_i64)))), 1_i64);
            let _ = _mm_storel_ps(&[(l.v218.wrapping_add(((l.v214 as i64).wrapping_add(36_i64)))), (l.v209 as i64)]);
            let _ = ((l.v218.wrapping_add(((l.v214 as i64).wrapping_add(44_i64)))), ((l.v8 as i64).wrapping_add(0_i64)));
            return Some(510);
        }
        510 => {
            return Some(if ((l.v204 as i64) >= l.v297) { 511 } else { 512 });
        }
        511 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v297, 0_i64]);
            return Some(512);
        }
        512 => {
            l.v219 = (l.v198.wrapping_add(10_i64));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v219.wrapping_add((l.v207.wrapping_add(12_i64)))));
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 513 } else { 532 });
        }
        513 => {
            l.v220 = ((l.v219.wrapping_add((16_i64.wrapping_mul((l.v204 as i64))))) as i128);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v219.wrapping_add((l.v207.wrapping_add(8_i64)))));
            return Some(if (((l.v14 as i64).wrapping_add(0_i64)) > ((l.v10 as i64).wrapping_add(0_i64))) { 514 } else { 517 });
        }
        514 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 515 } else { 516 });
        }
        515 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(516);
        }
        516 => {
            l.v11 = ((l.v14 as i64) as i128);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))));
            l.v221 = ((l.v14 as i64) as i128);
            let _ = (((l.v221 as i64).wrapping_add(0_i64)), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))));
            l.v222 = ((((l.v8 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v12 = (((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(28_i64)))) as i128);
            l.v223 = (_mm_mul_ps(&[(l.v220 as i64), _mm_shuffle_ps(&[(l.v221 as i64), (l.v221 as i64), 0_i64])]) as i128);
            l.v10 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v11 as i64), (l.v11 as i64), 0_i64]), (l.v12 as i64)]) as i128);
            l.v220 = (_mm_add_ps(&[(l.v223 as i64), (l.v10 as i64)]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(36_i64)))))));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), ((l.v222 as i64).wrapping_add(((l.v11 as i64).wrapping_add(0_i64)))));
            return Some(517);
        }
        517 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 518 } else { 519 });
        }
        518 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(519);
        }
        519 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = _mm_storel_ps(&[((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(28_i64)))), (l.v220 as i64)]);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v202 as i64).wrapping_add(((48_i64.wrapping_mul((l.v204 as i64))).wrapping_add(36_i64)))), ((l.v8 as i64).wrapping_add(0_i64)));
            l.v224 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v224 as i64)) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part13(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_8f73f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v224 as i64), 0_i64]);
            return Some(521);
        }
        521 => {
            l.v225 = (l.v198.wrapping_add(13_i64));
            l.v226 = (((l.v204 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v227 = ((((((l.v227 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(if ((l.v225.wrapping_add((((l.v204 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(48_i64)))) != 0_i64) { 522 } else { 527 });
        }
        522 => {
            l.v228 = ((l.v226 as i64).wrapping_add(l.v225));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v228.wrapping_add(13_i64)));
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) == ((l.v220 as i64).wrapping_add(0_i64))) { 523 } else { 526 });
        }
        523 => {
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v228.wrapping_add(14_i64)));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (_mm_shuffle_ps(&[(l.v220 as i64), (l.v220 as i64), 85_i64]).wrapping_add(0_i64)));
            return Some(if (((l.v10 as i64).wrapping_add(0_i64)) == ((l.v11 as i64).wrapping_add(0_i64))) { 524 } else { 525 });
        }
        524 => {
            l.v10 = (_mm_cmpneq_ss(&[(l.v228.wrapping_add(15_i64)), (l.v8 as i64)]) as i128);
            l.v227 = ((_mm_cvtsi128_si32(&[(l.v10 as i64)]) & 1_i64) as i32);
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(if ((l.v204 as i64) >= l.v286) { 528 } else { 529 });
        }
        528 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v286, 0_i64]);
            return Some(529);
        }
        529 => {
            let _ = (((l.v198.wrapping_add(16_i64)).wrapping_add(((3_i64.wrapping_mul((l.v204 as i64))).wrapping_add(2_i64)))), (l.v227 as i64));
            l.v229 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v229 as i64)) { 530 } else { 531 });
        }
        530 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v229 as i64), 0_i64]);
            return Some(531);
        }
        531 => {
            l.v230 = (l.v198.wrapping_add(13_i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v230.wrapping_add(((l.v226 as i64).wrapping_add(48_i64)))), 1_i64);
            let _ = _mm_storel_ps(&[(l.v230.wrapping_add(((l.v226 as i64).wrapping_add(52_i64)))), (l.v220 as i64)]);
            let _ = ((l.v230.wrapping_add(((l.v226 as i64).wrapping_add(60_i64)))), ((l.v8 as i64).wrapping_add(0_i64)));
            return Some(532);
        }
        532 => {
            return Some(if ((l.v204 as i64) >= l.v296) { 533 } else { 534 });
        }
        533 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v296, 0_i64]);
            return Some(534);
        }
        534 => {
            l.v231 = (l.v198.wrapping_add(7_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v231.wrapping_add(((32_i64.wrapping_mul((l.v204 as i64))).wrapping_add(16_i64)))));
            l.v292 = ((l.v204 as i64) as u64);
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 535 } else { 551 });
        }
        535 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v10 = ((l.v231.wrapping_add((32_i64.wrapping_mul((l.v204 as i64))))) as i128);
            return Some(if (((l.v14 as i64).wrapping_add(0_i64)) <= ((l.v9 as i64).wrapping_add(0_i64))) { 536 } else { 537 });
        }
        536 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v294 = ((l.v231.wrapping_add((32_i64.wrapping_mul((l.v204 as i64))))) as i128);
            return Some(540);
        }
        537 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 538 } else { 539 });
        }
        538 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(539);
        }
        539 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v232 = (((l.v202 as i64).wrapping_add((48_i64.wrapping_mul((l.v204 as i64))))) as i128);
            l.v233 = ((((l.v233 as u32) as i64) | (((l.v14 as i64).wrapping_add(1_i64)).wrapping_shl(32))) as f64);
            let _ = ((l.v233 as i64), (((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v9 as i64).wrapping_add(0_i64)))));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v293 = ((l.v231.wrapping_add((32_i64.wrapping_mul((l.v204 as i64))))) as i128);
            let _ = (l.ptr, (l.v232 as i64));
            let _ = sub_8f73f0(&[(l.v294 as i64), (l.v293 as i64), l.ptr, (l.v233 as i64)]);
            l.v14 = (1065353216_i64 as i128);
            l.v204 = ((l.v292 as i64) as u64);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(540);
        }
        540 => {
            return Some(if ((l.v204 as i64) >= (l.v203 as i64)) { 541 } else { 542 });
        }
        541 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v203 as i64), 0_i64]);
            return Some(542);
        }
        542 => {
            l.v8 = ((l.v294 as i64) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v202 as i64).wrapping_add((48_i64.wrapping_mul((l.v204 as i64))))), (l.v294 as i64));
            l.v234 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v234 as i64)) { 543 } else { 544 });
        }
        543 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v234 as i64), 0_i64]);
            return Some(544);
        }
        544 => {
            l.v235 = (l.v198.wrapping_add(13_i64));
            l.v236 = (((l.v204 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v237 = (1_i64 != 0_i64);
            return Some(if (((l.v235.wrapping_add(((l.v204 as i64).wrapping_shl((6_i64 as u32))))) & 1_i64) != 0_i64) { 545 } else { 546 });
        }
        545 => {
            l.v9 = (_mm_cmpeq_ps(&[((l.v236 as i64).wrapping_add((l.v235.wrapping_add(16_i64)))), (l.v8 as i64)]) as i128);
            l.v237 = ((if (_mm_movemask_ps(&[(l.v9 as i64)]) != 15_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(546);
        }
        546 => {
            return Some(if ((l.v204 as i64) >= l.v286) { 547 } else { 548 });
        }
        547 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v286, 0_i64]);
            return Some(548);
        }
        548 => {
            let _ = (((l.v198.wrapping_add(16_i64)).wrapping_add(((3_i64.wrapping_mul((l.v204 as i64))).wrapping_add(1_i64)))), (l.v237 as i64));
            l.v238 = ((l.v198.wrapping_add(14_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v238 as i64)) { 549 } else { 550 });
        }
        549 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v238 as i64), 0_i64]);
            return Some(550);
        }
        550 => {
            l.v239 = (l.v198.wrapping_add(13_i64));
            let _ = ((l.v239.wrapping_add(((l.v236 as i64).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v239.wrapping_add(((l.v204 as i64).wrapping_shl((6_i64 as u32))))), 1_i64);
            let _ = ((l.v239.wrapping_add(((l.v236 as i64).wrapping_add(16_i64)))), (l.v8 as i64));
            return Some(551);
        }
        551 => {
            l.v240 = ((l.v198.wrapping_add(20_i64)) as u64);
            return Some(if ((l.v204 as i64) >= (l.v240 as i64)) { 552 } else { 553 });
        }
        552 => {
            let _ = sub_172658(&[(l.v204 as i64), (l.v240 as i64), 0_i64]);
            return Some(553);
        }
        553 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v241 = (l.v298.wrapping_add(((24_i64.wrapping_mul((l.v204 as i64))).wrapping_add(16_i64))));
            return Some(if (l.v241 != 0_i64) { 554 } else { 587 });
        }
        554 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v242 = (l.v298.wrapping_add(((24_i64.wrapping_mul((l.v204 as i64))).wrapping_add(8_i64))));
            return Some(if ((l.v204 as i64) < l.v289) { 555 } else { 582 });
        }
        555 => {
            l.v243 = (l.v242.wrapping_add((2_i64.wrapping_mul(l.v241))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v244 = (l.v290.wrapping_add((24_i64.wrapping_mul((l.v204 as i64)))));
            l.v245 = (0_i64 as u64);
            l.v274 = l.v243;
            l.v287 = l.v244;
            return Some(556);
        }
        556 => {
            return Some(if true { 557 } else { 565 });
        }
        557 => {
            l.v246 = (((l.v245 as i64).wrapping_add(1_i64)) as u64);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v242.wrapping_add(1_i64)));
            return Some(if (((l.v11 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 558 } else { 560 });
        }
        558 => {
            return Some(565);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part14(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v242 = (l.v242 as i64).wrapping_add(2_i64);
            l.v245 = ((l.v246 as i64) as u64);
            return Some(if (l.v242 == l.v243) { 562 } else { 564 });
        }
        562 => {
            return Some(588);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(556);
        }
        565 => {
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), l.v242);
            l.v247 = ((l.v244.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v245 as i64) >= (l.v247 as i64)) { 566 } else { 576 });
        }
        566 => {
            l.v248 = (((l.v246 as i64).wrapping_sub((l.v247 as i64))) as u64);
            l.v249 = (l.v244.wrapping_add(2_i64));
            return Some(if (((l.v246 as i64).wrapping_sub((l.v247 as i64))) > (l.v244.wrapping_sub((l.v247 as i64)))) { 567 } else { 571 });
        }
        567 => {
            l.v266 = (l.v242 as u32);
            l.v280 = ((l.v242.wrapping_add(1_i64)) as u32);
            let _ = sub_1925a0(&[l.v244, (l.v244.wrapping_add(2_i64)), (l.v248 as i64), 4_i64, 4_i64]);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v280 as i64));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v266 as i64));
            l.v246 = (((l.v245 as i64).wrapping_add(1_i64)) as u64);
            l.v244 = l.v287;
            l.v243 = l.v274;
            l.v14 = (1065353216_i64 as i128);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 0_i64);
            l.v204 = ((l.v292 as i64) as u64);
            l.v249 = (l.v287.wrapping_add(2_i64));
            l.v250 = ((l.v287.wrapping_add(1_i64)) as u64);
            l.v251 = ((l.v250 as i64).wrapping_add((4_i64.wrapping_mul(l.v249))));
            return Some(if ((l.v248 as i64) >= 2_i64) { 568 } else { 570 });
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.v252 = ((l.v246 as i64) as u64);
            l.v265 = (((l.v10 as i64).wrapping_add(0_i64)) as u32);
            l.v279 = (((l.v11 as i64).wrapping_add(0_i64)) as u32);
            let _ = (((l.v288 as i64).wrapping_add(0_i64)), (l.v250 as i64));
            let _ = memset(&[l.v251, 0_i64, (4_i64.wrapping_mul(((l.v245 as i64).wrapping_sub((l.v247 as i64)))))]);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v279 as i64));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (l.v265 as i64));
            l.v246 = ((l.v252 as i64) as u64);
            l.v244 = l.v287;
            l.v243 = l.v274;
            l.v14 = (1065353216_i64 as i128);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 0_i64);
            l.v204 = ((l.v292 as i64) as u64);
            l.v251 = (((l.v288 as i64).wrapping_add(0_i64)).wrapping_add(((4_i64.wrapping_mul((l.v249.wrapping_add(((l.v252 as i64).wrapping_sub((l.v247 as i64))))))).wrapping_sub(4_i64))));
            l.v249 = ((l.v248 as i64).wrapping_add((l.v249.wrapping_sub(1_i64))));
            return Some(570);
        }
        570 => {
            return Some(575);
        }
        571 => {
            l.v250 = ((l.v244.wrapping_add(1_i64)) as u64);
            l.v251 = ((l.v250 as i64).wrapping_add((4_i64.wrapping_mul((l.v247 as i64)))));
            return Some(if ((l.v248 as i64) >= 2_i64) { 572 } else { 574 });
        }
        572 => {
            return Some(569);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(575);
        }
        575 => {
            let _ = (l.v251, 0_i64);
            l.v253 = (l.v249.wrapping_add(1_i64));
            let _ = ((l.v244.wrapping_add(2_i64)), l.v253);
            l.v247 = (l.v253 as u64);
            return Some(576);
        }
        576 => {
            return Some(if ((l.v245 as i64) >= (l.v247 as i64)) { 577 } else { 578 });
        }
        577 => {
            let _ = sub_172658(&[(l.v245 as i64), (l.v247 as i64), 0_i64]);
            return Some(578);
        }
        578 => {
            l.v254 = (l.v244.wrapping_add(1_i64));
            return Some(if (((l.v14 as i64).wrapping_add(0_i64)) > ((l.v11 as i64).wrapping_add(0_i64))) { 579 } else { 580 });
        }
        579 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v254.wrapping_add((4_i64.wrapping_mul((l.v245 as i64))))));
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (((l.v8 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v10 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v9 as i64).wrapping_add(1_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), ((((l.v14 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v11 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), (((l.v10 as i64).wrapping_add(0_i64)).wrapping_add(((l.v9 as i64).wrapping_add(0_i64)))));
            return Some(580);
        }
        580 => {
            let _ = ((l.v254.wrapping_add((4_i64.wrapping_mul((l.v245 as i64))))), ((l.v10 as i64).wrapping_add(0_i64)));
            return Some(561);
        }
        581 => {
            return Some(582);
        }
        582 => {
            l.v255 = (8_i64.wrapping_mul(l.v241));
            l.v256 = (0_i64 as u64);
            return Some(583);
        }
        583 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v242.wrapping_add((({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v256 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))));
            return Some(if (((l.v8 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 584 } else { 585 });
        }
        584 => {
            let _ = sub_172658(&[(l.v204 as i64), l.v289, 0_i64]);
            return Some(585);
        }
        585 => {
            l.v256 = ((l.v256 as i64).wrapping_add(8_i64) as u64);
            return Some(if (l.v255 != (l.v256 as i64)) { 583 } else { 586 });
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v204 = (l.v204 as i64).wrapping_add(1_i64) as u64;
            l.v198 = l.v275;
            l.v203 = ((l.v283 as i64) as u64);
            l.v202 = ((l.v291 as i64) as u64);
            return Some(if ((l.v204 as i64) == (l.v267 as i64)) { 589 } else { 591 });
        }
        589 => {
            return Some(597);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(487);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(594);
        }
        594 => {
            let _ = sub_1925a0(&[(l.v198.wrapping_add(15_i64)), 0_i64, (l.v267 as i64), 1_i64, 3_i64]);
            l.v43 = ((l.v267 as i64) as u64);
            l.v199 = (l.v198.wrapping_add(17_i64));
            return Some(484);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(if ((l.v198.wrapping_add(30_i64)) != 0_i64) { 598 } else { 624 });
        }
        598 => {
            l.v257 = (l.v198.wrapping_add(1_i64));
            l.v258 = ((l.v198.wrapping_add(2_i64)) as u64);
            l.v259 = (((l.v258 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v260 = l.v257;
            return Some(599);
        }
        599 => {
            return Some(if ((l.v259 as i64) != 0_i64) { 600 } else { 623 });
        }
        _ => None,
    }
}

// split-helper 16/16 | addr=0x8fd800 | source=crates/kr-assets/src/anim.rs:644 | blocks=600..625
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8fd800_part15(l: &mut Locals8FD800, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_8fd330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v259 = ((l.v259 as i64).wrapping_sub(64_i64) as u64);
            l.v261 = ((if ((l.v260.wrapping_add(60_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v260 = (l.v260 as i64).wrapping_add(64_i64);
            return Some(if (!((l.v261 as i64) != 0_i64)) { 601 } else { 622 });
        }
        601 => {
            return Some(if ((l.v258 as i64) != 0_i64) { 602 } else { 618 });
        }
        602 => {
            l.v259 = (0_i64 as u64);
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(603);
        }
        603 => {
            return Some(if true { 604 } else { 617 });
        }
        604 => {
            return Some(if ((l.v259 as i64) >= (l.v258 as i64)) { 605 } else { 606 });
        }
        605 => {
            let _ = sub_172658(&[(l.v259 as i64), (l.v258 as i64), 0_i64]);
            return Some(606);
        }
        606 => {
            l.v262 = (((l.v259 as i64).wrapping_shl((6_i64 as u32))) as u64);
            return Some(if ((l.v257.wrapping_add(((l.v262 as i64).wrapping_add(59_i64)))) != 0_i64) { 607 } else { 613 });
        }
        607 => {
            l.v263 = (l.v257.wrapping_add((l.v262 as i64)));
            return Some(if (((l.v263.wrapping_add(56_i64)) == 1_i64) && ((l.v263.wrapping_add(57_i64)) == 0_i64)) { 608 } else { 612 });
        }
        608 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v263.wrapping_add(48_i64)));
            return Some(if (((l.v9 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 609 } else { 611 });
        }
        609 => {
            return Some(617);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(if ((l.v258 as i64) == 0_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(619);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(603);
        }
        617 => {
            return Some(620);
        }
        618 => {
            return Some(619);
        }
        619 => {
            let _ = sub_8fd330(&[l.v198, (l.v300.wrapping_add(152_i64)), (l.v300.wrapping_add(160_i64)), (l.v259 as i64), (l.v8 as i64), (l.v9 as i64), (l.v10 as i64), (l.v11 as i64), (l.v12 as i64), (l.v13 as i64), (l.v14 as i64)]);
            return Some(620);
        }
        620 => {
            return None;
        }
        621 => {
            return Some(622);
        }
        622 => {
            return Some(599);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8fd800 | size=9270B | source=crates/kr-assets/src/anim.rs:644
// attributed_module=kr_assets::anim | attr_crate=kr-assets | attr_source=crates/kr-assets/src/anim.rs:534 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8fd800(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) {
    let mut l = Locals8FD800 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_i128,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0.0_f32,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i128,
        v110: 0_u64,
        v111: 0_i32,
        v112: 0_u64,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_u64,
        v117: 0_i128,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_u64,
        v129: 0_u64,
        v13: 0_i128,
        v130: 0.0_f32,
        v131: 0_u64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_i32,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_i64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u64,
        v145: false,
        v146: 0_u64,
        v147: 0.0_f32,
        v148: 0_i64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_u64,
        v151: 0_u64,
        v152: 0_u64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_u64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_u64,
        v173: 0_u64,
        v174: 0_u64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_u64,
        v180: 0_u64,
        v181: 0_i64,
        v182: 0.0_f64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_u64,
        v203: 0_u64,
        v204: 0_u64,
        v205: 0_u64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0.0_f32,
        v209: 0_i128,
        v21: 0_u64,
        v210: 0_i128,
        v211: 0.0_f32,
        v212: 0_u64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i32,
        v216: 0_i64,
        v217: 0_u64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0.0_f32,
        v223: 0_i128,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i32,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0.0_f64,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_u64,
        v237: false,
        v238: 0_u64,
        v239: 0_i64,
        v24: 0_u64,
        v240: 0_u64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_u64,
        v246: 0_u64,
        v247: 0_u64,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_u64,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_u64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_u64,
        v26: 0_u64,
        v260: 0_i64,
        v261: false,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0.0_f32,
        v265: 0_u32,
        v266: 0_u32,
        v267: 0_u64,
        v268: 0_u32,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_u32,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_u32,
        v28: 0_i64,
        v280: 0_u32,
        v281: 0_u64,
        v282: 0_i64,
        v283: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i128,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_u64,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_u64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0.0_f32,
        v30: 0_u64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0.0_f32,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0.0_f32,
        v66: 0.0_f32,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i128,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_u64,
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
            0 => sub_8fd800_part0(&mut l, _pc),
            1 => sub_8fd800_part1(&mut l, _pc),
            2 => sub_8fd800_part2(&mut l, _pc),
            3 => sub_8fd800_part3(&mut l, _pc),
            4 => sub_8fd800_part4(&mut l, _pc),
            5 => sub_8fd800_part5(&mut l, _pc),
            6 => sub_8fd800_part6(&mut l, _pc),
            7 => sub_8fd800_part7(&mut l, _pc),
            8 => sub_8fd800_part8(&mut l, _pc),
            9 => sub_8fd800_part9(&mut l, _pc),
            10 => sub_8fd800_part10(&mut l, _pc),
            11 => sub_8fd800_part11(&mut l, _pc),
            12 => sub_8fd800_part12(&mut l, _pc),
            13 => sub_8fd800_part13(&mut l, _pc),
            14 => sub_8fd800_part14(&mut l, _pc),
            15 => sub_8fd800_part15(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
