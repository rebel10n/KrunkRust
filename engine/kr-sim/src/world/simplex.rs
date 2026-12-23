// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/simplex.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xfc3c70 | size=1014B | source=crates/kr-sim/src/world/simplex.rs:94
// attributed_module=kr_sim::world::simplex | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/simplex.rs:94 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc3c70(mut dest: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut s: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: i128 = 0_i128;
    let mut v14: u64 = 0_u64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v26: i32 = 0_i32;
    let mut v27: i32 = 0_i32;
    let mut v29: i128 = 0_i128;
    let mut v30: f64 = 0.0_f64;
    let mut v31: i128 = 0_i128;
    let mut v32: f64 = 0.0_f64;
    let mut v33: i128 = 0_i128;
    let mut v34: f64 = 0.0_f64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc6340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ((v37.wrapping_add(0_i64)), 4750726979997663232_i64);
                let _ = ((v6 as i64), sub_fc6340(&[v37, 0_i64, 1_i64]));
                v29 = ((v6 as i64) as i128);
                let _ = ((v7 as i64), sub_fc6340(&[v37, 0_i64, 1_i64]));
                v31 = ((v7 as i64) as i128);
                let _ = ((v8 as i64), sub_fc6340(&[v37, 0_i64, 1_i64]));
                v33 = ((v8 as i64) as i128);
                v35 = (sub_fc6340(&[v37, a2, a3]) as f64);
                v36 = (sub_fc6340(&[v37, a2, a3]) as f64);
                v9 = (sub_fc6340(&[v37, a2, a3]) as f64);
                let _ = (v37, 0_i64);
                let _ = ((v37.wrapping_add(2_i64)), 0_i64);
                let _ = qmemcpy(&[v38, 0_i64, (0_i64.wrapping_neg()), 80_i64]);
                let _ = ((v38.wrapping_add(10_i64)), 0_i64);
                let _ = ((v38.wrapping_add(12_i64)), 0_i64);
                let _ = ((v38.wrapping_add(14_i64)), 0_i64);
                let _ = ((v38.wrapping_add(16_i64)), 0_i64);
                let _ = ((v38.wrapping_add(18_i64)), 0_i64);
                let _ = ((v38.wrapping_add(20_i64)), 0_i64);
                let _ = ((v38.wrapping_add(22_i64)), 0_i64);
                let _ = ((v38.wrapping_add(24_i64)), 0_i64);
                let _ = (v39, 0_i64);
                let _ = (((v10 as i64).wrapping_add(1_i64)), ((v29 as i64).wrapping_add(1_i64)));
                let _ = (((v10 as i64).wrapping_add(0_i64)), ((v29 as i64).wrapping_sub((v35 as i64))));
                v11 = ((_mm_cmplt_sd(&[(v10 as i64), 0_i64]).wrapping_add(0_i64)) as f64);
                let _ = ((v12 as i64), (((!(v11 as i64)) & ((v29 as i64).wrapping_sub((v35 as i64)))) | ((((v29 as i64).wrapping_sub((v35 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) & (v11 as i64))));
                let _ = (((v13 as i64).wrapping_add(1_i64)), ((v31 as i64).wrapping_add(1_i64)));
                let _ = (((v13 as i64).wrapping_add(0_i64)), ((v31 as i64).wrapping_sub((v36 as i64))));
                let _ = (((v10 as i64).wrapping_add(0_i64)), (_mm_cmplt_sd(&[(v13 as i64), 0_i64]).wrapping_add(0_i64)));
                v14 = ((((!((v10 as i64).wrapping_add(0_i64))) & ((v31 as i64).wrapping_sub((v36 as i64)))) | ((((v31 as i64).wrapping_sub((v36 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) & ((v10 as i64).wrapping_add(0_i64)))) as u64);
                let _ = (((v13 as i64).wrapping_add(1_i64)), ((v33 as i64).wrapping_add(1_i64)));
                let _ = (((v13 as i64).wrapping_add(0_i64)), ((v33 as i64).wrapping_sub((v9 as i64))));
                v15 = ((_mm_cmplt_sd(&[(v13 as i64), 0_i64]).wrapping_add(0_i64)) as f64);
                let _ = ((v16 as i64), (((!(v15 as i64)) & ((v33 as i64).wrapping_sub((v9 as i64)))) | ((((v33 as i64).wrapping_sub((v9 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) & (v15 as i64))));
                v17 = (((1.0_f64).to_bits() as i64) as f64);
                v18 = (256_i64 as i32);
                v19 = 0_i64;
                _pc = 1;
            }
            1 => {
                v30 = ((v16 as i64) as f64);
                v32 = ((v14 as i64) as f64);
                v34 = ((((v17 as i64).wrapping_mul(((2.328306436538696e-10_f64).to_bits() as i64))).wrapping_add(((v12 as i64).wrapping_mul(((2091639.0_f64).to_bits() as i64))))) as f64);
                v17 = (sub_1fa2550(&[(v34 as i64)]) as f64);
                v20 = (((v18 as i64).wrapping_mul(((v34 as i64).wrapping_sub((v17 as i64))))) as f64);
                v21 = 0_i64;
                _pc = if ((v20 as i64) >= ((0.0_f64).to_bits() as i64)) { 2 } else { 3 };
            }
            2 => {
                v21 = (v20 as i64);
                _pc = 3;
            }
            3 => {
                v22 = -1_i64;
                _pc = if ((v20 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 4 } else { 5 };
            }
            4 => {
                v22 = v21;
                _pc = 5;
            }
            5 => {
                v12 = ((v32 as i64) as f64);
                let _ = ((v14 as i64), (v30 as i64));
                _pc = if ((v22.wrapping_add(v19)) >= 256_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_172658(&[(v22.wrapping_add(v19)), 256_i64, 0_i64]);
                _pc = 7;
            }
            7 => {
                v23 = (v37.wrapping_add(v19));
                v24 = ((v37.wrapping_add(v19)) as i8);
                let _ = ((v37.wrapping_add(v19)), (v37.wrapping_add((v19.wrapping_add(v22)))));
                v19 = (v19 as i64).wrapping_add(1_i64) as i64;
                let _ = ((v23.wrapping_add(v22)), (v24 as i64));
                v18 = (v18 as i64).wrapping_sub(1_i64) as i32;
                v16 = (((v34 as i64).wrapping_sub((v17 as i64))) as f64);
                _pc = if (v19 != 255_i64) { 1 } else { 8 };
            }
            8 => {
                let _ = memset(&[s, 0_i64, 0_i64]);
                let _ = memset(&[src, 0_i64, 512_i64]);
                i = 1_i64;
                _pc = 9;
            }
            9 => {
                _pc = if (i != 513_i64) { 10 } else { 12 };
            }
            10 => {
                v26 = ((v37.wrapping_add(((i.wrapping_sub(1_i64)) & 254_i64))) as i32);
                let _ = (((v39.wrapping_add(1_i64)).wrapping_add((i.wrapping_add(7_i64)))), (v26 as i64));
                let _ = ((s.wrapping_add((i.wrapping_add(511_i64)))), ((v26 as i64).wrapping_sub((3_i64.wrapping_mul((((171_i64.wrapping_mul((v26 as i64))).wrapping_shr((9_i64 as u32))) & 124_i64))))));
                v27 = ((v37.wrapping_add(i)) as i32);
                let _ = ((s.wrapping_add(i)), (v27 as i64));
                let _ = ((src.wrapping_add(i)), ((v27 as i64).wrapping_sub((3_i64.wrapping_mul((((171_i64.wrapping_mul((v27 as i64))).wrapping_shr((9_i64 as u32))) & 124_i64))))));
                _pc = 9;
            }
            11 => {
                i = (i as i64).wrapping_add(2_i64);
                _pc = 9;
            }
            12 => {
                let _ = memcpy(&[dest, s, 512_i64]);
                return memcpy(&[(dest.wrapping_add(512_i64)), src, 512_i64]);
            }
            13 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

#[cold]
#[inline(never)]
fn panic_grad_oob_172658(index: usize, len: usize, _loc: usize) -> ! {
    panic!("index out of bounds: the len is {len} but the index is {index}");
}

#[inline(always)]
fn floor_f64_1fa22b0(x: f64) -> f64 {
    x.floor()
}

// Standard 12-entry 3D simplex gradient table (matches dbl_25A0060 layout: 3 * 12 f64s)
const SIMPLEX_GRAD3_25A0060: [f64; 36] = [
    1.0, 1.0, 0.0,  -1.0, 1.0, 0.0,   1.0, -1.0, 0.0,  -1.0, -1.0, 0.0,
    1.0, 0.0, 1.0,  -1.0, 0.0, 1.0,   1.0, 0.0, -1.0,  -1.0, 0.0, -1.0,
    0.0, 1.0, 1.0,   0.0, -1.0, 1.0,  0.0, 1.0, -1.0,   0.0, -1.0, -1.0,
];

// evidence=ida-playable | addr=0xfc51b0 | size=1315B | source=crates/kr-sim/src/world/simplex.rs:153
// attributed_module=kr_sim::world::simplex | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/simplex.rs:153 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_fc51b0(mut a1: i64, mut a2: f64, mut a3: f64, mut a4: f64) -> f64 {
    use self::floor_f64_1fa22b0 as sub_1fa22b0;
    use self::panic_grad_oob_172658 as sub_172658;
    unsafe {
        let perm = a1 as *const u8;
        let v39: f64 = (a2 + a3 + a4) * 0.3333333333333333_f64;
        let v43: f64 = sub_1fa22b0(a2 + v39);
        let v42: f64 = sub_1fa22b0(a3 + v39);
        let v5: f64 = sub_1fa22b0(v39 + a4);
        let v6: f64 = (v43 + v42 + v5) * 0.1666666666666667_f64;
        let v7: f64 = a2 - (v43 - v6);
        let v8: f64 = a3 - (v42 - v6);
        let v9: f64 = a4 - (v5 - v6);
        let (v15, v14, v13, v11, v12, v10): (i32, i32, i32, i32, i32, i32) = if v7 >= v8 {
            if v8 >= v9 {
                (1, 0, 0, 1, 1, 0)
            } else if v7 >= v9 {
                (1, 0, 1, 1, 0, 1)
            } else {
                (0, 0, 1, 1, 0, 1)
            }
        } else if v9 <= v8 {
            (0, 1, 0, if v9 <= v7 { 1 } else { 0 }, 1, if v9 > v7 { 1 } else { 0 })
        } else {
            (0, 0, 1, 0, 1, 1)
        };
        let mut v16: i32 = v43 as i32;
        if v43 > 9.223372036854775e18_f64 {
            v16 = -1;
        }
        let mut v17: i32 = v42 as i32;
        if v42 > 9.223372036854775e18_f64 {
            v17 = -1;
        }
        let mut v18: i32 = v5 as i32;
        if v5 > 9.223372036854775e18_f64 {
            v18 = -1;
        }
        let ii: usize = (v16 as u8) as usize;
        let jj: usize = (v17 as u8) as usize;
        let kk: usize = (v18 as u8) as usize;

        let mut v21: f64 = 0.0;
        let v20: f64 = 0.6 - v7 * v7 - v8 * v8 - v9 * v9;
        if v20 >= 0.0 {
            let p0 = *perm.add(kk) as usize;
            let p1 = *perm.add(p0 + jj) as usize;
            let v22 = *perm.add(p1 + ii + 512) as usize;
            if v22 >= 12 {
                sub_172658(3 * v22, 36, 0);
            }
            let t2 = v20 * v20;
            v21 = (SIMPLEX_GRAD3_25A0060[3 * v22 + 2] * v9
                + SIMPLEX_GRAD3_25A0060[3 * v22 + 1] * v8
                + SIMPLEX_GRAD3_25A0060[3 * v22] * v7)
                * (t2 * t2)
                + 0.0;
        }

        let v23: f64 = v7 - (v15 as f64) + 0.1666666666666667;
        let v24: f64 = v8 - (v14 as f64) + 0.1666666666666667;
        let v25: f64 = v9 - (v13 as f64) + 0.1666666666666667;
        let v26: f64 = 0.6 - v23 * v23 - v24 * v24 - v25 * v25;
        if v26 >= 0.0 {
            let p0 = *perm.add(kk + (v13 as usize)) as usize;
            let p1 = *perm.add(p0 + jj + (v14 as usize)) as usize;
            let v27 = *perm.add(p1 + ii + (v15 as usize) + 512) as usize;
            if v27 >= 12 {
                sub_172658(3 * v27, 36, 0);
            }
            let t2 = v26 * v26;
            v21 = v21
                + (v25 * SIMPLEX_GRAD3_25A0060[3 * v27 + 2]
                    + v24 * SIMPLEX_GRAD3_25A0060[3 * v27 + 1]
                    + v23 * SIMPLEX_GRAD3_25A0060[3 * v27])
                    * (t2 * t2);
        }

        let v28: f64 = v7 - (v11 as f64) + 0.3333333333333333;
        let v29: f64 = v8 - (v12 as f64) + 0.3333333333333333;
        let v30: f64 = v9 - (v10 as f64) + 0.3333333333333333;
        let v31: f64 = 0.6 - v28 * v28 - v29 * v29 - v30 * v30;
        if v31 >= 0.0 {
            let p0 = *perm.add(kk + (v10 as usize)) as usize;
            let p1 = *perm.add(p0 + jj + (v12 as usize)) as usize;
            let v32 = *perm.add(p1 + ii + (v11 as usize) + 512) as usize;
            if v32 >= 12 {
                sub_172658(3 * v32, 36, 0);
            }
            let t2 = v31 * v31;
            v21 = v21
                + (v30 * SIMPLEX_GRAD3_25A0060[3 * v32 + 2]
                    + v29 * SIMPLEX_GRAD3_25A0060[3 * v32 + 1]
                    + v28 * SIMPLEX_GRAD3_25A0060[3 * v32])
                    * (t2 * t2);
        }

        let v33: f64 = v7 + -1.0 + 0.5;
        let v34: f64 = v8 + -1.0 + 0.5;
        let v35: f64 = v9 + -1.0 + 0.5;
        let v36: f64 = 0.6 - v33 * v33 - v34 * v34 - v35 * v35;
        if v36 >= 0.0 {
            let p0 = *perm.add(kk + 1) as usize;
            let p1 = *perm.add(p0 + jj + 1) as usize;
            let v37 = *perm.add(p1 + ii + 513) as usize;
            if v37 >= 12 {
                sub_172658(3 * v37, 36, 0);
            }
            let t2 = v36 * v36;
            v21 = v21
                + (v35 * SIMPLEX_GRAD3_25A0060[3 * v37 + 2]
                    + v34 * SIMPLEX_GRAD3_25A0060[3 * v37 + 1]
                    + v33 * SIMPLEX_GRAD3_25A0060[3 * v37])
                    * (t2 * t2);
        }

        v21 * 32.0
    }
}

#[cfg(test)]
mod lifted_simplex_tests {
    use super::sub_fc51b0;

    fn make_perm_table() -> Vec<u8> {
        let mut t = vec![0u8; 1024];
        for i in 0..512 {
            t[i] = (i & 0xFF) as u8;
            t[512 + i] = ((i * 7 + 3) % 12) as u8;
        }
        t
    }

    #[test]
    fn test_fc51b0_simplex_3d_deterministic_and_bounded() {
        let table = make_perm_table();
        let p = table.as_ptr() as i64;
        let v0 = sub_fc51b0(p, 0.0, 0.0, 0.0);
        assert_eq!(v0, 0.0);
        let v1 = sub_fc51b0(p, 0.37, 1.42, -0.83);
        let v2 = sub_fc51b0(p, 0.37, 1.42, -0.83);
        assert_eq!(v1, v2);
        assert!(v1.is_finite() && (-1.5..=1.5).contains(&v1));
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn test_fc51b0_panics_on_invalid_grad_index() {
        let mut table = vec![0u8; 1024];
        table[512] = 12;
        sub_fc51b0(table.as_ptr() as i64, 0.0, 0.0, 0.0);
    }
}
