// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/carry.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[inline(never)]
fn panic_oob_172730(_msg: usize, _len: usize, _loc: usize, _a4: i64, _a5: i64, _a6: i64) -> ! {
    panic!("out of bounds access");
}

#[inline(always)]
fn carry_fmod_1fa2670(x: f64, y: f64) -> f64 {
    x % y
}

#[inline(always)]
fn carry_add_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

#[inline(always)]
fn carry_sub_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

#[inline(always)]
fn carry_mul_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0], a[1] * b[1]]
}

#[inline(always)]
fn carry_unpacklo_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0], b[0]]
}

#[inline(always)]
fn carry_unpackhi_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[1], b[1]]
}

// evidence=ida-playable | addr=0xa744c0 | size=828B | source=crates/kr-entity/src/carry.rs:27
// attributed_module=kr_entity::carry | attr_crate=kr-entity | attr_source=crates/kr-entity/src/carry.rs:27 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_a744c0(mut a1: i64, mut a2: i64, mut a3: i128, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64) {
    use self::carry_add_pd as _mm_add_pd;
    use self::carry_fmod_1fa2670 as sub_1fa2670;
    use self::carry_mul_pd as _mm_mul_pd;
    use self::carry_sub_pd as _mm_sub_pd;
    use self::carry_unpackhi_pd as _mm_unpackhi_pd;
    use self::carry_unpacklo_pd as _mm_unpacklo_pd;
    use self::panic_oob_172730 as sub_172730;
    unsafe {
        let out = a1 as *mut [f64; 2];
        let deq = a2 as *const u64;
        let a3_f64: f64 = f64::from_bits(a3 as u64);
        let a3_hi: u64 = (a3 >> 64) as u64;

        let mut v7: u64 = deq.add(3).read_unaligned();
        if v7 == 0 {
            sub_172730(0, 20, 0, a5, a6, a7);
        }
        let v8: u64 = deq.add(2).read_unaligned();
        let v9: u64 = deq.read_unaligned();
        let mut v10: u64 = 0;
        if v8 >= v9 {
            v10 = v9;
        }
        let v11: u64 = deq.add(1).read_unaligned();
        let v12 = (v11 as *const u8).add((56 * v8.wrapping_sub(v10)) as usize) as *const [f64; 2];
        if v12.add(3).read_unaligned()[0] >= a3_f64 {
            let v29 = v12.read_unaligned();
            let v30 = v12.add(1).read_unaligned();
            out.add(2).write_unaligned(v12.add(2).read_unaligned());
            out.add(1).write_unaligned(v30);
            out.write_unaligned(v29);
            return;
        }
        let v13: u64 = v7.wrapping_add(v8).wrapping_sub(1);
        let mut v14: u64 = 0;
        if v13 >= v9 {
            v14 = v9;
        }
        let v15: usize = (56 * v13.wrapping_sub(v14)) as usize;
        let buf = v11 as *const u8;
        let v16: [f64; 2] = (buf.add(v15) as *const [f64; 2]).read_unaligned();
        let v17: [f64; 2] = (buf.add(v15 + 16) as *const [f64; 2]).read_unaligned();
        let v18: bool = a3_f64 < (buf.add(v15 + 48) as *const f64).read_unaligned();
        out.add(2)
            .write_unaligned((buf.add(v15 + 32) as *const [f64; 2]).read_unaligned());
        out.add(1).write_unaligned(v17);
        out.write_unaligned(v16);
        if v18 {
            let mut v19: i64 = (v11 as i64)
                .wrapping_add(56 * v7.wrapping_add(v8) as i64)
                .wrapping_sub(64);
            while v7 != 1 {
                let mut v20: u64 = v9;
                if v8.wrapping_sub(2).wrapping_add(v7) < v9 {
                    v20 = 0;
                }
                let v21: i64 = -56i64.wrapping_mul(v20 as i64);
                let v22: f64 = ((v19.wrapping_sub(56 * v20 as i64)) as *const f64).read_unaligned();
                v7 -= 1;
                v19 = v19.wrapping_sub(56);
                if a3_f64 >= v22 {
                    let v43: f64 = v22;
                    let base_prev = (v19.wrapping_add(v21)) as *const u8;
                    let v51: [f64; 2] = (base_prev.add(8) as *const [f64; 2]).read_unaligned();
                    let v24: u64 = v8.wrapping_add(v7);
                    let mut v25: u64 = 0;
                    if v24 >= v9 {
                        v25 = v9;
                    }
                    let v45: [f64; 2] = (base_prev.add(40) as *const [f64; 2]).read_unaligned();
                    let v26: usize = (56 * v24.wrapping_sub(v25)) as usize;
                    let v49: [f64; 2] = (buf.add(v26) as *const [f64; 2]).read_unaligned();
                    let v50: [f64; 2] = [(buf.add(v26 + 16) as *const f64).read_unaligned(), 0.0];
                    let v46: f64 = (buf.add(v26 + 32) as *const f64).read_unaligned();
                    let v47: f64 = (buf.add(v26 + 40) as *const f64).read_unaligned();
                    let v38: f64 = (buf.add(v26 + 48) as *const f64).read_unaligned();
                    let v52: [f64; 2] = (base_prev.add(24) as *const [f64; 2]).read_unaligned();

                    let mut v27: [f64; 2] = [0.0, 0.0];
                    v27[0] = sub_1fa2670(
                        (buf.add(v26 + 24) as *const f64).read_unaligned()
                            - _mm_unpackhi_pd(v52, v52)[0],
                        6.283185307179586,
                    );
                    let mut v28_lo: f64 = a3_f64;
                    if v27[0] <= 3.141592653589793 {
                        if v27[0] < -3.141592653589793 {
                            v27[0] = v27[0] + 6.283185307179586;
                        }
                    } else {
                        v27[0] = v27[0] + -6.283185307179586;
                    }
                    let v48 = v27;
                    v28_lo = v28_lo - v43;
                    let v41_lo = v28_lo;
                    let v39: f64 = v38 - v43;

                    let mut v31: [f64; 2] = [0.0, 0.0];
                    v31[0] = sub_1fa2670(v46 - v45[0], 6.283185307179586);
                    if v31[0] <= 3.141592653589793 {
                        if v31[0] < -3.141592653589793 {
                            v31[0] = v31[0] + 6.283185307179586;
                        }
                    } else {
                        v31[0] = v31[0] + -6.283185307179586;
                    }
                    let v44 = v31;
                    let mut v32: [f64; 2] = [0.0, 0.0];
                    v32[1] = f64::from_bits(a3_hi);
                    v32[0] = v41_lo / v39;
                    let v42 = v32;

                    let mut v33: [f64; 2] = [0.0, 0.0];
                    v33[0] =
                        sub_1fa2670(v47 - _mm_unpackhi_pd(v45, v45)[0], 6.283185307179586);
                    let v34: [f64; 2];
                    if v33[0] <= 3.141592653589793 {
                        v34 = v44;
                        if v33[0] < -3.141592653589793 {
                            v33[0] = v33[0] + 6.283185307179586;
                        }
                    } else {
                        v33[0] = v33[0] + -6.283185307179586;
                        v34 = v44;
                    }
                    let v35 = _mm_unpacklo_pd(v34, v33);
                    let mut v36: [f64; 2] = [0.0, 0.0];
                    v36[1] = v50[1];
                    v36[0] = v50[0] - v52[0];
                    let v37 = _mm_unpacklo_pd(v42, v42);
                    out.write_unaligned(_mm_add_pd(_mm_mul_pd(_mm_sub_pd(v49, v51), v37), v51));
                    out.add(2)
                        .write_unaligned(_mm_add_pd(v45, _mm_mul_pd(v35, v37)));
                    out.add(1).write_unaligned(_mm_add_pd(
                        _mm_mul_pd(v37, _mm_unpacklo_pd(v36, v48)),
                        v52,
                    ));
                    return;
                }
            }
            let v29 = v12.read_unaligned();
            let v30 = v12.add(1).read_unaligned();
            out.add(2).write_unaligned(v12.add(2).read_unaligned());
            out.add(1).write_unaligned(v30);
            out.write_unaligned(v29);
        }
    }
}

// evidence=ida-playable | addr=0xa85f90 | size=883B | source=crates/kr-entity/src/carry.rs:79
// attributed_module=kr_entity::carry | attr_crate=kr-entity | attr_source=crates/kr-entity/src/carry.rs:68 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a85f90(mut a1: i64, mut a2: u32, mut a3: i64) {
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v4: i64 = 0_i64;
    let mut v40: f64 = 0.0_f64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: f64 = 0.0_f64;
    let mut v57: f64 = 0.0_f64;
    let mut v58: f64 = 0.0_f64;
    let mut v6: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a4140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a1.wrapping_add(392_i64)) == 0_i64) && (((a1.wrapping_add(394_i64)) != 0_i64) && ((a3 != ((0.0_f64).to_bits() as i64)) || (((a3.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) || ((a3.wrapping_add(2_i64)) != ((0.0_f64).to_bits() as i64)))))) { 1 } else { 39 };
            }
            1 => {
                v3 = (a1.wrapping_add(272_i64));
                _pc = if (v3 != 0_i64) { 2 } else { 38 };
            }
            2 => {
                v4 = (a1.wrapping_add(280_i64));
                _pc = 3;
            }
            3 => {
                v5 = (4_i64.wrapping_mul((v3.wrapping_add(7182_i64))));
                v6 = -1_i64;
                _pc = 4;
            }
            4 => {
                _pc = if (v5 == 0_i64) { 5 } else { 11 };
            }
            5 => {
                v6 = (v3.wrapping_add(7182_i64));
                _pc = 6;
            }
            6 => {
                _pc = if (0_i64 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                return;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v3 = (v3.wrapping_add(((8_i64.wrapping_mul(v6)).wrapping_add(7184_i64))));
                _pc = 3;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v7 = (((if ((a2 as i64) > (v3.wrapping_add(((4_i64.wrapping_mul(v6)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a2 as i64) < (v3.wrapping_add(((4_i64.wrapping_mul(v6)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                v5 = (v5 as i64).wrapping_sub(4_i64);
                _pc = if ((v7 as i64) == 1_i64) { 4 } else { 12 };
            }
            12 => {
                _pc = if ((v7 as i64) != 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 6;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v9 = (648_i64.wrapping_mul(v6));
                v10 = ((v3.wrapping_add(((648_i64.wrapping_mul(v6)).wrapping_add(496_i64)))) as u64);
                v11 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = if ((v10 as i64) >= (v11 as i64)) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 17;
            }
            17 => {
                v12 = (a1.wrapping_add(8_i64));
                v13 = (200_i64.wrapping_mul((v10 as i64)));
                _pc = if ((v12.wrapping_add((v13.wrapping_add(192_i64)))) != 0_i64) { 18 } else { 37 };
            }
            18 => {
                v16 = (v3.wrapping_add((v9.wrapping_add(8_i64))));
                v17 = (v13.wrapping_add(v12));
                v58 = (sub_13a4d40(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v3.wrapping_add((v9.wrapping_add(544_i64))))]); 0_i64 })]) as f64);
                v23 = (sub_13a5080(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
                v24 = (v17.wrapping_add(40_i64));
                _pc = if (v24 != 0_i64) { 19 } else { 30 };
            }
            19 => {
                v57 = ((v23 as i64) as f64);
                v25 = (v17.wrapping_add(32_i64));
                v26 = malloc(&[(0_i64.wrapping_mul(v24))]);
                _pc = if (v26 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                v51 = (sub_16c973(&[0_i64, (0_i64.wrapping_mul(v24))]) as f64);
                let _ = sub_a86310(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                return;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v27 = (fabs(&[(v58 as i64)]) as f64);
                v28 = (fabs(&[(v57 as i64)]) as f64);
                v22 = (v16.wrapping_add(248_i64));
                v29 = (v25.wrapping_add(376_i64));
                v30 = (v26.wrapping_add(6_i64));
                v31 = 0_i64;
                v32 = 0_i64;
                v33 = a1;
                v34 = (a2 as i64);
                v35 = a3;
                _pc = 23;
            }
            23 => {
                _pc = if (v22 == v31) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 25;
            }
            25 => {
                v36 = (v16.wrapping_add(240_i64));
                v37 = ((v36.wrapping_add(v32)) as f64);
                v38 = ((v36.wrapping_add((v32.wrapping_add(16_i64)))) as f64);
                v39 = ((((v58 as i64).wrapping_mul((v38 as i64))).wrapping_add(((v57 as i64).wrapping_mul((v37 as i64))))) as f64);
                v40 = ((((v38 as i64).wrapping_mul((v57 as i64))).wrapping_sub(((v37 as i64).wrapping_mul((v58 as i64))))) as f64);
                v41 = (((v39 as i64).wrapping_add((v16.wrapping_add(512_i64)))) as f64);
                v42 = (((v29.wrapping_sub(1_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
                v43 = (((v16.wrapping_add(520_i64)).wrapping_add(((v36.wrapping_add((v32.wrapping_add(8_i64)))).wrapping_add((v42 as i64))))) as f64);
                v44 = (((v40 as i64).wrapping_add((v16.wrapping_add(528_i64)))) as f64);
                v45 = ((v29.wrapping_sub(2_i64)) as f64);
                v46 = (v29 as f64);
                let _ = ((v30.wrapping_sub(24_i64)), v31);
                let _ = ((v30.wrapping_sub(5_i64)), (v41 as i64));
                let _ = ((v30.wrapping_sub(4_i64)), (v43 as i64));
                let _ = ((v30.wrapping_sub(3_i64)), (v44 as i64));
                let _ = ((v30.wrapping_sub(2_i64)), ((((v27 as i64).wrapping_mul((v46 as i64))).wrapping_add(((v28 as i64).wrapping_mul((v45 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))));
                let _ = ((v30.wrapping_sub(1_i64)), (v42 as i64));
                let _ = (v30, ((((v46 as i64).wrapping_mul((v28 as i64))).wrapping_add(((v45 as i64).wrapping_mul((v27 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))));
                v31 = (v31 as i64).wrapping_add(1_i64) as i64;
                v29 = (v29 as i64).wrapping_add(51_i64);
                v32 = (v32 as i64).wrapping_add(48_i64);
                v30 = (v30 as i64).wrapping_add(7_i64);
                _pc = if (v24 != v31) { 23 } else { 26 };
            }
            26 => {
                v47 = (a1.wrapping_add(264_i64));
                _pc = if (v47 != (a1.wrapping_add(248_i64))) { 27 } else { 29 };
            }
            27 => {
                _pc = 32;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 35;
            }
            30 => {
                v26 = 0_i64;
                v33 = a1;
                v34 = (a2 as i64);
                v35 = a3;
                v47 = (a1.wrapping_add(264_i64));
                _pc = if (v47 != (a1.wrapping_add(248_i64))) { 31 } else { 34 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v48 = (v33.wrapping_add(256_i64));
                v49 = (56_i64.wrapping_mul(v47));
                let _ = ((v48.wrapping_add(v49)), v24);
                let _ = ((v48.wrapping_add((v49.wrapping_add(8_i64)))), v26);
                let _ = ((v48.wrapping_add((v49.wrapping_add(16_i64)))), v24);
                let _ = ((v48.wrapping_add((v49.wrapping_add(24_i64)))), v35);
                let _ = ((v48.wrapping_add((v49.wrapping_add(40_i64)))), (v35.wrapping_add(2_i64)));
                let _ = ((v48.wrapping_add((v49.wrapping_add(48_i64)))), v34);
                let _ = ((v33.wrapping_add(264_i64)), (v47.wrapping_add(1_i64)));
                return;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v50 = v26;
                let _ = sub_1a4140(&[(0_i64.wrapping_add(248_i64)), 0_i64, 0_i64]);
                v26 = v50;
                v35 = a3;
                v34 = (((((v34 as i64) >> 32) << 32) | (((a2 as i64) as u32) as i64)));
                v33 = a1;
                _pc = 32;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

#[cfg(test)]
mod lifted_carry_tests {
    use super::sub_a744c0;

    #[repr(C)]
    struct Sample {
        x: f64,
        y: f64,
        z: f64,
        rx: f64,
        ry: f64,
        rz: f64,
        t: f64,
    }

    #[repr(C)]
    struct RawDeque {
        cap: u64,
        ptr: *const Sample,
        head: u64,
        len: u64,
    }

    #[test]
    fn test_a744c0_interpolates_and_clamps_ring_buffer() {
        let samples = [
            Sample { x: 0.0, y: 0.0, z: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, t: 10.0 },
            Sample { x: 10.0, y: 20.0, z: 30.0, rx: 1.0, ry: 2.0, rz: 0.5, t: 20.0 },
        ];
        let deq = RawDeque {
            cap: 2,
            ptr: samples.as_ptr(),
            head: 0,
            len: 2,
        };
        let mut out = [0.0f64; 6];

        // Midpoint t=15.0
        sub_a744c0(
            out.as_mut_ptr() as i64,
            &deq as *const RawDeque as i64,
            15.0_f64.to_bits() as i128,
            0,
            0,
            0,
            0,
        );
        assert!((out[0] - 5.0).abs() < 1e-12);
        assert!((out[1] - 10.0).abs() < 1e-12);
        assert!((out[2] - 15.0).abs() < 1e-12);
        assert!((out[3] - 0.5).abs() < 1e-12);
        assert!((out[4] - 1.0).abs() < 1e-12);
        assert!((out[5] - 0.25).abs() < 1e-12);

        // Clamp before first sample (t=5.0)
        sub_a744c0(
            out.as_mut_ptr() as i64,
            &deq as *const RawDeque as i64,
            5.0_f64.to_bits() as i128,
            0,
            0,
            0,
            0,
        );
        assert!((out[0] - 0.0).abs() < 1e-12);

        // Clamp after last sample (t=25.0)
        sub_a744c0(
            out.as_mut_ptr() as i64,
            &deq as *const RawDeque as i64,
            25.0_f64.to_bits() as i128,
            0,
            0,
            0,
            0,
        );
        assert!((out[0] - 10.0).abs() < 1e-12);
    }
}
