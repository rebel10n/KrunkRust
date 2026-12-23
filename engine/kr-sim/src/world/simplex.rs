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

// evidence=ida-playable | addr=0xfc51b0 | size=1315B | source=crates/kr-sim/src/world/simplex.rs:153
// attributed_module=kr_sim::world::simplex | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/simplex.rs:153 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc51b0(mut a1: i64, mut a2: f64, mut a3: f64, mut a4: f64) -> f64 {
    let mut v10: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v16: i32 = 0_i32;
    let mut v17: i32 = 0_i32;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: u64 = 0_u64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: u64 = 0_u64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: u64 = 0_u64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: u64 = 0_u64;
    let mut v39: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: f64 = 0.0_f64;
    let mut v5: f64 = 0.0_f64;
    let mut v6: f64 = 0.0_f64;
    let mut v7: f64 = 0.0_f64;
    let mut v8: f64 = 0.0_f64;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // _BOOL8 v11;
    // _BOOL8 v15;
    v39 = ((((a2 as i64).wrapping_add(((a3 as i64).wrapping_add((a4 as i64))))).wrapping_mul(((0.3333333333333333_f64).to_bits() as i64))) as f64);
    v43 = (sub_1fa22b0(&[((a2 as i64).wrapping_add((v39 as i64)))]) as f64);
    v42 = (sub_1fa22b0(&[((a3 as i64).wrapping_add((v39 as i64)))]) as f64);
    v5 = (sub_1fa22b0(&[((v39 as i64).wrapping_add((a4 as i64)))]) as f64);
    v6 = ((((v43 as i64).wrapping_add(((v42 as i64).wrapping_add((v5 as i64))))).wrapping_mul(((0.1666666666666667_f64).to_bits() as i64))) as f64);
    v7 = (((a2 as i64).wrapping_sub(((v43 as i64).wrapping_sub((v6 as i64))))) as f64);
    v8 = (((a3 as i64).wrapping_sub(((v42 as i64).wrapping_sub((v6 as i64))))) as f64);
    v9 = (((a4 as i64).wrapping_sub(((v5 as i64).wrapping_sub((v6 as i64))))) as f64);
    if ((v7 as i64) >= (v8 as i64)) {
        if ((v8 as i64) >= (v9 as i64)) {
            v12 = 1_i64;
            v10 = 0_i64;
            let _ = (0_i64, 1_i64);
            v13 = 0_i64;
            v14 = 0_i64;
            let _ = (0_i64, 1_i64);
        } else {
            let _ = (0_i64, (if ((v7 as i64) >= (v9 as i64)) { 1_i64 } else { 0_i64 }));
            v13 = (if ((v7 as i64) < (v9 as i64)) { 1_i64 } else { 0_i64 });
            v10 = 1_i64;
            v12 = 0_i64;
            let _ = (0_i64, 1_i64);
            v14 = 0_i64;
        }
    } else {
        if ((v9 as i64) <= (v8 as i64)) {
            let _ = (0_i64, (if ((v9 as i64) <= (v7 as i64)) { 1_i64 } else { 0_i64 }));
            v10 = (if ((v9 as i64) > (v7 as i64)) { 1_i64 } else { 0_i64 });
            v12 = 1_i64;
            v13 = 0_i64;
            v14 = 1_i64;
        } else {
            v10 = 1_i64;
            let _ = (0_i64, 0_i64);
            v12 = 1_i64;
            v13 = 1_i64;
            v14 = 0_i64;
        }
        let _ = (0_i64, 0_i64);
    }
    v16 = ((v43 as i64) as i32);
    if ((v43 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) {
        v16 = ((((((v16 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
    }
    v17 = ((v42 as i64) as i32);
    if ((v42 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) {
        v17 = ((((((v17 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
    }
    v18 = ((v5 as i64) as i32);
    if ((v5 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) {
        v18 = ((((((v18 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
    }
    v19 = (v18 as i64);
    v20 = ((((0.6_f64).to_bits() as i64).wrapping_sub((((v7 as i64).wrapping_mul((v7 as i64))).wrapping_sub((((v8 as i64).wrapping_mul((v8 as i64))).wrapping_sub(((v9 as i64).wrapping_mul((v9 as i64))))))))) as f64);
    v21 = (((0.0_f64).to_bits() as i64) as f64);
    if ((v20 as i64) >= ((0.0_f64).to_bits() as i64)) {
        v22 = ((((a1.wrapping_add((v18 as i64))).wrapping_add((a1.wrapping_add((v17 as i64))))).wrapping_add((a1.wrapping_add(((v16 as i64).wrapping_add(512_i64)))))) as u64);
        if ((v22 as i64) >= 12_i64) {
            let _ = sub_172658(&[(3_i64.wrapping_mul((v22 as i64))), 36_i64, 0_i64]);
        }
        v21 = ((((((0_i64.wrapping_add(((3_i64.wrapping_mul((v22 as i64))).wrapping_add(2_i64)))).wrapping_mul((v9 as i64))).wrapping_add((((0_i64.wrapping_add(((3_i64.wrapping_mul((v22 as i64))).wrapping_add(1_i64)))).wrapping_mul((v8 as i64))).wrapping_add(((0_i64.wrapping_add((3_i64.wrapping_mul((v22 as i64))))).wrapping_mul((v7 as i64))))))).wrapping_mul(((v20 as i64).wrapping_mul(((v20 as i64).wrapping_mul(((v20 as i64).wrapping_mul((v20 as i64))))))))).wrapping_add(((0.0_f64).to_bits() as i64))) as f64);
    }
    v23 = ((((v7 as i64).wrapping_sub(0_i64)).wrapping_add(((0.1666666666666667_f64).to_bits() as i64))) as f64);
    v24 = ((((v8 as i64).wrapping_sub(v14)).wrapping_add(((0.1666666666666667_f64).to_bits() as i64))) as f64);
    v25 = ((((v9 as i64).wrapping_sub(v13)).wrapping_add(((0.1666666666666667_f64).to_bits() as i64))) as f64);
    v26 = ((((0.6_f64).to_bits() as i64).wrapping_sub((((v23 as i64).wrapping_mul((v23 as i64))).wrapping_sub((((v24 as i64).wrapping_mul((v24 as i64))).wrapping_sub(((v25 as i64).wrapping_mul((v25 as i64))))))))) as f64);
    if ((v26 as i64) >= ((0.0_f64).to_bits() as i64)) {
        v27 = ((((v13.wrapping_add((a1.wrapping_add(v19)))).wrapping_add(((v17 as i64).wrapping_add((a1.wrapping_add(v14)))))).wrapping_add(((v16 as i64).wrapping_add((a1.wrapping_add((0_i64.wrapping_add(512_i64)))))))) as u64);
        if ((v27 as i64) >= 12_i64) {
            let _ = sub_172658(&[(3_i64.wrapping_mul((v27 as i64))), 36_i64, 0_i64]);
        }
        v21 = (((v21 as i64).wrapping_add(((((v25 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v27 as i64))).wrapping_add(2_i64)))))).wrapping_add((((v24 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v27 as i64))).wrapping_add(1_i64)))))).wrapping_add(((v23 as i64).wrapping_mul((0_i64.wrapping_add((3_i64.wrapping_mul((v27 as i64))))))))))).wrapping_mul(((v26 as i64).wrapping_mul(((v26 as i64).wrapping_mul(((v26 as i64).wrapping_mul((v26 as i64))))))))))) as f64);
    }
    v28 = ((((v7 as i64).wrapping_sub(0_i64)).wrapping_add(((0.3333333333333333_f64).to_bits() as i64))) as f64);
    v29 = ((((v8 as i64).wrapping_sub(v12)).wrapping_add(((0.3333333333333333_f64).to_bits() as i64))) as f64);
    v30 = ((((v9 as i64).wrapping_sub(v10)).wrapping_add(((0.3333333333333333_f64).to_bits() as i64))) as f64);
    v31 = ((((0.6_f64).to_bits() as i64).wrapping_sub((((v28 as i64).wrapping_mul((v28 as i64))).wrapping_sub((((v29 as i64).wrapping_mul((v29 as i64))).wrapping_sub(((v30 as i64).wrapping_mul((v30 as i64))))))))) as f64);
    if ((v31 as i64) >= ((0.0_f64).to_bits() as i64)) {
        v32 = ((((v10.wrapping_add((a1.wrapping_add(v19)))).wrapping_add(((v17 as i64).wrapping_add((a1.wrapping_add(v12)))))).wrapping_add(((v16 as i64).wrapping_add((a1.wrapping_add((0_i64.wrapping_add(512_i64)))))))) as u64);
        if ((v32 as i64) >= 12_i64) {
            let _ = sub_172658(&[(3_i64.wrapping_mul((v32 as i64))), 36_i64, 0_i64]);
        }
        v21 = (((v21 as i64).wrapping_add(((((v30 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v32 as i64))).wrapping_add(2_i64)))))).wrapping_add((((v29 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v32 as i64))).wrapping_add(1_i64)))))).wrapping_add(((v28 as i64).wrapping_mul((0_i64.wrapping_add((3_i64.wrapping_mul((v32 as i64))))))))))).wrapping_mul(((v31 as i64).wrapping_mul(((v31 as i64).wrapping_mul(((v31 as i64).wrapping_mul((v31 as i64))))))))))) as f64);
    }
    v33 = (((v7 as i64).wrapping_add((((-1.0_f64).to_bits() as i64).wrapping_add(((0.5_f64).to_bits() as i64))))) as f64);
    v34 = (((v8 as i64).wrapping_add((((-1.0_f64).to_bits() as i64).wrapping_add(((0.5_f64).to_bits() as i64))))) as f64);
    v35 = (((v9 as i64).wrapping_add((((-1.0_f64).to_bits() as i64).wrapping_add(((0.5_f64).to_bits() as i64))))) as f64);
    v36 = ((((0.6_f64).to_bits() as i64).wrapping_sub((((v33 as i64).wrapping_mul((v33 as i64))).wrapping_sub((((v34 as i64).wrapping_mul((v34 as i64))).wrapping_sub(((v35 as i64).wrapping_mul((v35 as i64))))))))) as f64);
    if ((v36 as i64) >= ((0.0_f64).to_bits() as i64)) {
        v37 = ((((a1.wrapping_add((v19.wrapping_add(1_i64)))).wrapping_add((a1.wrapping_add(((v17 as i64).wrapping_add(1_i64)))))).wrapping_add((a1.wrapping_add(((v16 as i64).wrapping_add(513_i64)))))) as u64);
        if ((v37 as i64) >= 12_i64) {
            let _ = sub_172658(&[(3_i64.wrapping_mul((v37 as i64))), 36_i64, 0_i64]);
        }
        v21 = (((v21 as i64).wrapping_add(((((v35 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v37 as i64))).wrapping_add(2_i64)))))).wrapping_add((((v34 as i64).wrapping_mul((0_i64.wrapping_add(((3_i64.wrapping_mul((v37 as i64))).wrapping_add(1_i64)))))).wrapping_add(((v33 as i64).wrapping_mul((0_i64.wrapping_add((3_i64.wrapping_mul((v37 as i64))))))))))).wrapping_mul(((v36 as i64).wrapping_mul(((v36 as i64).wrapping_mul(((v36 as i64).wrapping_mul((v36 as i64))))))))))) as f64);
    }
    return (((v21 as i64).wrapping_mul(((32.0_f64).to_bits() as i64))) as f64);
    0.0_f64
}
