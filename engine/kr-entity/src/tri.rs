// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/tri.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[inline(never)]
fn panic_bounds_172658(index: usize, len: usize, _loc: usize) -> ! {
    panic!(
        "index out of bounds: the len is {} but the index is {}",
        len, index
    );
}

// evidence=ida-playable | addr=0xa8c690 | size=606B | source=crates/kr-entity/src/tri.rs:125
// attributed_module=kr_entity::tri | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri.rs:113 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_a8c690(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i64, mut a5: f64, mut a6: f64) -> i64 {
    use self::panic_bounds_172658 as sub_172658;
    unsafe {
        let in_ptr = a1 as *const u8;
        let out_ptr = a3 as *mut u8;
        let mut v6: i64 = 3;
        let mut v7: u64 = 1;
        let mut result: i64 = 0;

        loop {
            if v6 == 51 {
                sub_172658((a4 + 48) as usize, 48, 0);
            }
            let mut v10: u64 = 0;
            if v7 < a2 {
                v10 = v6 as u64;
            }
            if v10.wrapping_add(a4 as u64) >= 0x30 {
                sub_172658((v10.wrapping_add(a4 as u64)) as usize, 48, 0);
            }
            let v11: f64 = ((in_ptr.offset((8 * a4 + 8 * v6 - 24) as isize) as *const f64)
                .read_unaligned()
                - a5)
                * a6;
            let v12: f64 = ((in_ptr.offset((8 * (v10 as i64 + a4)) as isize) as *const f64)
                .read_unaligned()
                - a5)
                * a6;

            let mut emit_intersect = false;
            let mut v13: f64 = 0.0;
            if v11 < 0.0 {
                if v12 >= 0.0 {
                    v13 = (in_ptr.offset((8 * v6 - 24) as isize) as *const f64).read_unaligned();
                    emit_intersect = true;
                }
            } else {
                let v14: u64 = (3 * result) as u64;
                if (3 * result) as u64 >= 0x30 {
                    sub_172658((3 * result) as usize, 48, 0);
                }
                v13 = (in_ptr.offset((8 * v6 - 24) as isize) as *const f64).read_unaligned();
                (out_ptr.offset((24 * result) as isize) as *mut f64).write_unaligned(v13);
                if v14 == 47 {
                    sub_172658(48, 48, 0);
                }
                (out_ptr.offset((24 * result + 8) as isize) as *mut u64).write_unaligned(
                    (in_ptr.offset((8 * v6 - 16) as isize) as *const u64).read_unaligned(),
                );
                if v14 >= 0x2E {
                    sub_172658((v14 + 2) as usize, 48, 0);
                }
                let prev_res = result;
                result += 1;
                (out_ptr.offset((24 * prev_res + 16) as isize) as *mut u64).write_unaligned(
                    (in_ptr.offset((8 * v6 - 8) as isize) as *const u64).read_unaligned(),
                );
                if v12 < 0.0 {
                    emit_intersect = true;
                }
            }

            if emit_intersect {
                let v15: u64 = (3 * result) as u64;
                if (3 * result) as u64 >= 0x30 {
                    sub_172658((3 * result) as usize, 48, 0);
                }
                let v16: f64 = v11 / (v11 - v12);
                (out_ptr.offset((24 * result) as isize) as *mut f64).write_unaligned(
                    ((in_ptr.offset((8 * v10) as isize) as *const f64).read_unaligned() - v13)
                        * v16
                        + v13,
                );
                if v15 == 47 {
                    sub_172658(48, 48, 0);
                }
                (out_ptr.offset((24 * result + 8) as isize) as *mut f64).write_unaligned(
                    ((in_ptr.offset((8 * v10 + 8) as isize) as *const f64).read_unaligned()
                        - (in_ptr.offset((8 * v6 - 16) as isize) as *const f64).read_unaligned())
                        * v16
                        + (in_ptr.offset((8 * v6 - 16) as isize) as *const f64).read_unaligned(),
                );
                if v10 >= 0x2E {
                    sub_172658((v10 + 2) as usize, 48, 0);
                }
                if v15 > 0x2D {
                    sub_172658((v15 + 2) as usize, 48, 0);
                }
                let prev_res = result;
                result += 1;
                (out_ptr.offset((24 * prev_res + 16) as isize) as *mut f64).write_unaligned(
                    v16 * ((in_ptr.offset((8 * v10 + 16) as isize) as *const f64).read_unaligned()
                        - (in_ptr.offset((8 * v6 - 8) as isize) as *const f64).read_unaligned())
                        + (in_ptr.offset((8 * v6 - 8) as isize) as *const f64).read_unaligned(),
                );
            }

            v6 += 3;
            let v9: i64 = (v7 as i64).wrapping_sub(a2 as i64).wrapping_add(1);
            v7 += 1;
            if v9 == 1 {
                break;
            }
        }
        result
    }
}

#[inline(always)]
fn fmin_f64(a: f64, b: f64) -> f64 {
    a.min(b)
}

#[inline(always)]
fn fmax_f64(a: f64, b: f64) -> f64 {
    a.max(b)
}

#[inline(always)]
unsafe fn zero_bytes(dst: *mut u8, val: u8, n: usize) {
    core::ptr::write_bytes(dst, val, n);
}

// evidence=ida-playable | addr=0xa8c310 | size=895B | source=crates/kr-entity/src/tri.rs:157
// attributed_module=kr_entity::tri | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri.rs:157 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_a8c310(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64) -> i64 {
    use self::fmax_f64 as fmax;
    use self::fmin_f64 as fmin;
    use self::panic_bounds_172658 as sub_172658;
    use self::zero_bytes as memset;
    unsafe {
        let mut buf_a = [0.0f64; 48];
        let mut s = [0.0f64; 48];
        let a2_ptr = a2 as *const u8;
        let a1_ptr = a1 as *mut u8;
        let mut v7: i64 = 0;

        memset(s.as_mut_ptr() as *mut u8, 0, 0x180);
        (buf_a.as_mut_ptr() as *mut u128)
            .write_unaligned((a2_ptr.add(16) as *const u128).read_unaligned());
        ((buf_a.as_mut_ptr() as *mut u8).add(16) as *mut u64)
            .write_unaligned((a2_ptr.add(32) as *const u64).read_unaligned());
        ((buf_a.as_mut_ptr() as *mut u8).add(24) as *mut u128)
            .write_unaligned((a2_ptr.add(40) as *const u128).read_unaligned());
        ((buf_a.as_mut_ptr() as *mut u8).add(40) as *mut u64)
            .write_unaligned((a2_ptr.add(56) as *const u64).read_unaligned());
        memset((buf_a.as_mut_ptr() as *mut u8).add(72), 0, 0x138);
        ((buf_a.as_mut_ptr() as *mut u8).add(48) as *mut u128)
            .write_unaligned((a2_ptr.add(64) as *const u128).read_unaligned());
        ((buf_a.as_mut_ptr() as *mut u8).add(64) as *mut u64)
            .write_unaligned((a2_ptr.add(80) as *const u64).read_unaligned());

        let mut result: i64 = sub_a8c690(
            buf_a.as_ptr() as i64,
            3,
            s.as_mut_ptr() as i64,
            0,
            a3 - a5,
            1.0,
        );
        if result != 0 {
            v7 = 0;
            result = sub_a8c690(
                s.as_ptr() as i64,
                result as u64,
                buf_a.as_mut_ptr() as i64,
                0,
                a3 + a5,
                -1.0,
            );
            if result != 0 {
                result = sub_a8c690(
                    buf_a.as_ptr() as i64,
                    result as u64,
                    s.as_mut_ptr() as i64,
                    2,
                    a4 - a5,
                    1.0,
                );
                if result != 0 {
                    result = sub_a8c690(
                        s.as_ptr() as i64,
                        result as u64,
                        buf_a.as_mut_ptr() as i64,
                        2,
                        a4 + a5,
                        -1.0,
                    );
                    if result != 0 {
                        let mut v9: f64 = fmin(buf_a[1], f64::INFINITY);
                        let mut v10: f64 = fmax(buf_a[1], -f64::INFINITY);
                        let mut use_11_12 = false;
                        let mut v11: f64 = v9;
                        let mut v12: f64 = v10;
                        if result != 1 {
                            v11 = fmin(buf_a[3 + 1], v9);
                            v12 = fmax(buf_a[3 + 1], v10);
                            if result == 2 {
                                use_11_12 = true;
                            } else {
                                v9 = fmin(buf_a[6 + 1], v11);
                                v10 = fmax(buf_a[6 + 1], v12);
                                if result != 3 {
                                    v11 = fmin(buf_a[10], v9);
                                    v12 = fmax(buf_a[10], v10);
                                    if result == 4 {
                                        use_11_12 = true;
                                    } else {
                                        v9 = fmin(buf_a[13], v11);
                                        v10 = fmax(buf_a[13], v12);
                                        if result != 5 {
                                            v11 = fmin(buf_a[16], v9);
                                            v12 = fmax(buf_a[16], v10);
                                            if result == 6 {
                                                use_11_12 = true;
                                            } else {
                                                v9 = fmin(buf_a[19], v11);
                                                v10 = fmax(buf_a[19], v12);
                                                if result != 7 {
                                                    v11 = fmin(buf_a[22], v9);
                                                    v12 = fmax(buf_a[22], v10);
                                                    if result == 8 {
                                                        use_11_12 = true;
                                                    } else {
                                                        v9 = fmin(buf_a[25], v11);
                                                        v10 = fmax(buf_a[25], v12);
                                                        if result != 9 {
                                                            v11 = fmin(buf_a[28], v9);
                                                            v12 = fmax(buf_a[28], v10);
                                                            if result == 10 {
                                                                use_11_12 = true;
                                                            } else {
                                                                v9 = fmin(buf_a[31], v11);
                                                                v10 = fmax(buf_a[31], v12);
                                                                if result != 11 {
                                                                    v11 = fmin(buf_a[34], v9);
                                                                    v12 = fmax(buf_a[34], v10);
                                                                    if result == 12 {
                                                                        use_11_12 = true;
                                                                    } else {
                                                                        v9 = fmin(buf_a[37], v11);
                                                                        v10 = fmax(buf_a[37], v12);
                                                                        if result != 13 {
                                                                            v11 = fmin(buf_a[40], v9);
                                                                            v12 = fmax(buf_a[40], v10);
                                                                            if result == 14 {
                                                                                use_11_12 = true;
                                                                            } else {
                                                                                v9 = fmin(buf_a[43], v11);
                                                                                v10 = fmax(buf_a[43], v12);
                                                                                if result != 15 {
                                                                                    if result != 16 {
                                                                                        sub_172658(49, 48, 0);
                                                                                    }
                                                                                    v11 = fmin(buf_a[46], v9);
                                                                                    v12 = fmax(buf_a[46], v10);
                                                                                    use_11_12 = true;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if use_11_12 {
                                v9 = v11;
                                v10 = v12;
                            }
                        }
                        (a1_ptr.add(8) as *mut f64).write_unaligned(v9);
                        (a1_ptr.add(16) as *mut f64).write_unaligned(v10);
                        v7 = 1;
                    } else {
                        v7 = 0;
                    }
                } else {
                    v7 = 0;
                }
            }
        }
        (a1_ptr as *mut i64).write_unaligned(v7);
        result
    }
}

// evidence=ida-playable | addr=0xa86740 | size=1869B | source=crates/kr-entity/src/tri.rs:205
// attributed_module=kr_entity::tri | attr_crate=kr-entity | attr_source=crates/kr-entity/src/tri.rs:205 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a86740(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64) -> u64 {
    let mut result: u64 = 0_u64;
    let mut v100: f64 = 0.0_f64;
    let mut v101: i128 = 0_i128;
    let mut v102: f64 = 0.0_f64;
    let mut v103: f64 = 0.0_f64;
    let mut v104: f64 = 0.0_f64;
    let mut v105: i64 = 0_i64;
    let mut v106: i128 = 0_i128;
    let mut v107: f64 = 0.0_f64;
    let mut v108: i128 = 0_i128;
    let mut v109: f64 = 0.0_f64;
    let mut v110: f64 = 0.0_f64;
    let mut v111: f64 = 0.0_f64;
    let mut v112: i64 = 0_i64;
    let mut v113: i128 = 0_i128;
    let mut v114: f64 = 0.0_f64;
    let mut v115: i64 = 0_i64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: i128 = 0_i128;
    let mut v21: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: f64 = 0.0_f64;
    let mut v28: i128 = 0_i128;
    let mut v29: bool = false;
    let mut v30: bool = false;
    let mut v31: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: f64 = 0.0_f64;
    let mut v35: i128 = 0_i128;
    let mut v36: u64 = 0_u64;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: f64 = 0.0_f64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: f64 = 0.0_f64;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i8 = 0_i8;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v60: f64 = 0.0_f64;
    let mut v61: i128 = 0_i128;
    let mut v62: f64 = 0.0_f64;
    let mut v63: i128 = 0_i128;
    let mut v64: f64 = 0.0_f64;
    let mut v65: i8 = 0_i8;
    let mut v66: f64 = 0.0_f64;
    let mut v67: f64 = 0.0_f64;
    let mut v68: i128 = 0_i128;
    let mut v69: f64 = 0.0_f64;
    let mut v70: f64 = 0.0_f64;
    let mut v71: f64 = 0.0_f64;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: f64 = 0.0_f64;
    let mut v76: f64 = 0.0_f64;
    let mut v77: f64 = 0.0_f64;
    let mut v78: f64 = 0.0_f64;
    let mut v79: f64 = 0.0_f64;
    let mut v80: f64 = 0.0_f64;
    let mut v81: f64 = 0.0_f64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i128 = 0_i128;
    let mut v89: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: f64 = 0.0_f64;
    let mut v92: f64 = 0.0_f64;
    let mut v93: f64 = 0.0_f64;
    let mut v94: i64 = 0_i64;
    let mut v95: f64 = 0.0_f64;
    let mut v96: f64 = 0.0_f64;
    let mut v97: f64 = 0.0_f64;
    let mut v98: i64 = 0_i64;
    let mut v99: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v16 = ((a2.wrapping_add(24_i64)) as f64);
                v71 = (((a2.wrapping_add(16_i64)).wrapping_sub((a3 as i64))) as f64);
                v70 = (((v16 as i64).wrapping_sub((a4 as i64))) as f64);
                v81 = (((a2.wrapping_add(32_i64)).wrapping_sub((a5 as i64))) as f64);
                v78 = (((a2.wrapping_add(40_i64)).wrapping_sub((a3 as i64))) as f64);
                v17 = ((a2.wrapping_add(48_i64)) as f64);
                v80 = (((v17 as i64).wrapping_sub((a4 as i64))) as f64);
                v79 = (((a2.wrapping_add(56_i64)).wrapping_sub((a5 as i64))) as f64);
                v18 = (((a2.wrapping_add(64_i64)).wrapping_sub((a3 as i64))) as f64);
                v19 = (((a2.wrapping_add(72_i64)).wrapping_sub((a4 as i64))) as f64);
                v75 = (((a3 as i64).wrapping_sub((a8 as i64))) as f64);
                v20 = ((a2.wrapping_add(80_i64)) as i128);
                let _ = ((v20 as i64), ((v20 as i64).wrapping_sub((a5 as i64))));
                v76 = (((a4 as i64).wrapping_sub((a9 as i64))) as f64);
                let _ = ((v21 as i64), ((v17 as i64).wrapping_sub(((a4 as i64).wrapping_sub(((v16 as i64).wrapping_sub((a4 as i64))))))));
                v77 = (((a5 as i64).wrapping_sub((a10 as i64))) as f64);
                let _ = ((v22 as i64), ((v19 as i64).wrapping_sub(((v17 as i64).wrapping_sub((a4 as i64))))));
                v84 = 4607182418800017408_i64;
                let _ = (v85, 0_i64);
                v86 = 0_i64;
                v87 = 4607182418800017408_i64;
                v88 = (0_i64 as i128);
                v89 = 0_i64;
                v90 = 4607182418800017408_i64;
                v91 = ((((v21 as i64).wrapping_mul(((v20 as i64).wrapping_sub((v79 as i64))))).wrapping_sub((((v79 as i64).wrapping_sub((v81 as i64))).wrapping_mul((v22 as i64))))) as f64);
                v92 = (((((v79 as i64).wrapping_sub((v81 as i64))).wrapping_mul(((v18 as i64).wrapping_sub((v78 as i64))))).wrapping_sub((((v78 as i64).wrapping_sub((v71 as i64))).wrapping_mul(((v20 as i64).wrapping_sub((v79 as i64))))))) as f64);
                v93 = (((((v78 as i64).wrapping_sub((v71 as i64))).wrapping_mul((v22 as i64))).wrapping_sub(((v21 as i64).wrapping_mul(((v18 as i64).wrapping_sub((v78 as i64))))))) as f64);
                v94 = 0_i64;
                v95 = ((((v79 as i64).wrapping_sub((v81 as i64))).wrapping_neg()) as f64);
                v96 = ((v21 as i64) as f64);
                v97 = (((v79 as i64).wrapping_sub((v81 as i64))) as f64);
                v23 = (_mm_unpacklo_pd(&[((v78 as i64).wrapping_sub((v71 as i64))), (v21 as i64)]) as i128);
                v98 = 0_i64;
                let _ = (((v23 as i64).wrapping_add(0_i64)), (((v23 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v23 as i64).wrapping_add(1_i64)), (((v23 as i64).wrapping_add(1_i64)).wrapping_neg()));
                v99 = ((v23 as i64) as i128);
                v100 = (((v78 as i64).wrapping_sub((v71 as i64))) as f64);
                v101 = (0_i64 as i128);
                v102 = ((((v20 as i64).wrapping_sub((v79 as i64))).wrapping_neg()) as f64);
                v103 = ((v22 as i64) as f64);
                v104 = (((v20 as i64).wrapping_sub((v79 as i64))) as f64);
                v24 = (_mm_unpacklo_pd(&[((v18 as i64).wrapping_sub((v78 as i64))), (v22 as i64)]) as i128);
                v105 = 0_i64;
                let _ = (((v24 as i64).wrapping_add(0_i64)), (((v24 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v24 as i64).wrapping_add(1_i64)), (((v24 as i64).wrapping_add(1_i64)).wrapping_neg()));
                v106 = ((v24 as i64) as i128);
                v107 = (((v18 as i64).wrapping_sub((v78 as i64))) as f64);
                v74 = (0_i64 as i128);
                v108 = (0_i64 as i128);
                v109 = ((((v81 as i64).wrapping_sub((v20 as i64))).wrapping_neg()) as f64);
                v25 = ((v70 as i64) as i128);
                let _ = (((v25 as i64).wrapping_add(0_i64)), ((v70 as i64).wrapping_sub((v19 as i64))));
                v110 = (((v70 as i64).wrapping_sub((v19 as i64))) as f64);
                v111 = (((v81 as i64).wrapping_sub((v20 as i64))) as f64);
                v26 = ((v71 as i64) as i128);
                v27 = ((v18 as i64) as f64);
                let _ = (((v26 as i64).wrapping_add(0_i64)), ((v71 as i64).wrapping_sub((v18 as i64))));
                v28 = (_mm_unpacklo_pd(&[(v26 as i64), (v25 as i64)]) as i128);
                let _ = (((v28 as i64).wrapping_add(0_i64)), (((v28 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v28 as i64).wrapping_add(1_i64)), (((v28 as i64).wrapping_add(1_i64)).wrapping_neg()));
                v112 = 0_i64;
                v113 = ((v28 as i64) as i128);
                v114 = (((v71 as i64).wrapping_sub((v18 as i64))) as f64);
                v115 = 0_i64;
                v29 = (0_i64 != 0_i64);
                v30 = (0_i64 != 0_i64);
                v31 = (0_i64 as i128);
                v69 = (0_i64 as f64);
                v67 = (0_i64 as f64);
                v72 = (0_i64 as i128);
                result = (0_i64 as u64);
                _pc = 1;
            }
            1 => {
                _pc = if true { 2 } else { 48 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 41 };
            }
            4 => {
                _pc = if ((result as i64) >= 37_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_172658(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v33 = ((v85.wrapping_add(((result as i64).wrapping_sub(1_i64)))) as i128);
                v34 = ((v85.wrapping_add((result as i64))) as f64);
                v35 = ((v85.wrapping_add(((result as i64).wrapping_add(1_i64)))) as i128);
                v36 = (((result as i64).wrapping_add(3_i64)) as u64);
                let _ = (((v37 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
                let _ = (((v37 as i64).wrapping_add(0_i64)), sqrt(&[((((v35 as i64).wrapping_add(0_i64)).wrapping_mul(((v35 as i64).wrapping_add(0_i64)))).wrapping_add((((v34 as i64).wrapping_mul((v34 as i64))).wrapping_add((((v33 as i64).wrapping_add(0_i64)).wrapping_mul(((v33 as i64).wrapping_add(0_i64))))))))]));
                _pc = if ((v31 as i64) > ((v37 as i64).wrapping_add(0_i64))) { 7 } else { 9 };
            }
            7 => {
                _pc = 41;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v38 = ((v31 as i64) as i128);
                v39 = (({ let _d = ((v37 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (v34 as i64).wrapping_div(_d) } }) as f64);
                v40 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(v33 as i64), (v35 as i64)]), _mm_unpacklo_pd(&[(v37 as i64), (v37 as i64)])]) as i128);
                v41 = (_mm_unpackhi_pd(&[(v40 as i64), (v40 as i64)]) as i128);
                v42 = ((((v81 as i64).wrapping_mul(((v41 as i64).wrapping_add(0_i64)))).wrapping_add((((v70 as i64).wrapping_mul((v39 as i64))).wrapping_add(((v71 as i64).wrapping_mul(((v40 as i64).wrapping_add(0_i64)))))))) as f64);
                v43 = ((v79 as i64) as i128);
                let _ = (((v43 as i64).wrapping_add(0_i64)), (((v79 as i64).wrapping_mul(((v41 as i64).wrapping_add(0_i64)))).wrapping_add((((v80 as i64).wrapping_mul((v39 as i64))).wrapping_add(((v78 as i64).wrapping_mul(((v40 as i64).wrapping_add(0_i64)))))))));
                let _ = (((v45 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
                let _ = (((v44 as i64).wrapping_add(1_i64)), ((v20 as i64).wrapping_add(1_i64)));
                let _ = (((v44 as i64).wrapping_add(0_i64)), (((v20 as i64).wrapping_mul(((v41 as i64).wrapping_add(0_i64)))).wrapping_add((((v19 as i64).wrapping_mul((v39 as i64))).wrapping_add(((v27 as i64).wrapping_mul(((v40 as i64).wrapping_add(0_i64)))))))));
                let _ = (((v45 as i64).wrapping_add(0_i64)), fmax(&[fmax(&[(v42 as i64), ((v43 as i64).wrapping_add(0_i64))]), ((v44 as i64).wrapping_add(0_i64))]));
                v46 = ((_mm_cmpunord_sd(&[(v43 as i64), (v43 as i64)]).wrapping_add(0_i64)) as f64);
                let _ = ((v47 as i64), (((!(v46 as i64)) & fmin(&[(v42 as i64), ((v43 as i64).wrapping_add(0_i64))])) | ((v46 as i64) & (v42 as i64))));
                let _ = (((v43 as i64).wrapping_add(0_i64)), (_mm_cmpunord_sd(&[(v44 as i64), (v44 as i64)]).wrapping_add(0_i64)));
                let _ = ((v48 as i64), (((!((v43 as i64).wrapping_add(0_i64))) & fmin(&[(v47 as i64), ((v44 as i64).wrapping_add(0_i64))])) | (((v43 as i64).wrapping_add(0_i64)) & (v47 as i64))));
                v49 = (_mm_and_pd(&[(v41 as i64), 0_i64]) as i128);
                let _ = (((v49 as i64).wrapping_add(0_i64)), ((((v49 as i64).wrapping_add(0_i64)).wrapping_mul((a11 as i64))).wrapping_add(((fabs(&[(v39 as i64)]).wrapping_mul((a7 as i64))).wrapping_add((fabs(&[((v40 as i64).wrapping_add(0_i64))]).wrapping_mul((a6 as i64))))))));
                let _ = (((v50 as i64).wrapping_add(1_i64)), ((v49 as i64).wrapping_add(1_i64)));
                let _ = (((v50 as i64).wrapping_add(0_i64)), (((v49 as i64).wrapping_add(0_i64)).wrapping_add(((-0.0001_f64).to_bits() as i64))));
                v51 = (2_i64 as i8);
                _pc = if ((v48 as i64) >= (((v49 as i64).wrapping_add(0_i64)).wrapping_add(((-0.0001_f64).to_bits() as i64)))) { 10 } else { 12 };
            }
            10 => {
                _pc = 51;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = (((v52 as i64).wrapping_add(0_i64)), (((0.0001_f64).to_bits() as i64).wrapping_sub(((v49 as i64).wrapping_add(0_i64)))));
                _pc = if ((((0.0001_f64).to_bits() as i64).wrapping_sub(((v49 as i64).wrapping_add(0_i64)))) >= ((v45 as i64).wrapping_add(0_i64))) { 13 } else { 15 };
            }
            13 => {
                _pc = 51;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v53 = (_mm_mul_pd(&[(v40 as i64), (v40 as i64)]) as i128);
                v54 = (_mm_unpackhi_pd(&[(v53 as i64), (v53 as i64)]) as i128);
                let _ = (((v54 as i64).wrapping_add(0_i64)), sqrt(&[(((v54 as i64).wrapping_add(0_i64)).wrapping_add(((v53 as i64).wrapping_add(0_i64))))]));
                v31 = ((v38 as i64) as i128);
                _pc = if (((v54 as i64).wrapping_add(0_i64)) < ((0.2_f64).to_bits() as i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 41;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v55 = (_mm_unpacklo_pd(&[(v54 as i64), (v54 as i64)]) as i128);
                v56 = (_mm_div_pd(&[(v40 as i64), (v55 as i64)]) as i128);
                let _ = (((v57 as i64).wrapping_add(1_i64)), ((v49 as i64).wrapping_add(1_i64)));
                let _ = (((v57 as i64).wrapping_add(0_i64)), (((v49 as i64).wrapping_add(0_i64)).wrapping_add(((v45 as i64).wrapping_add(0_i64)))));
                let _ = (((v49 as i64).wrapping_add(0_i64)), (((v49 as i64).wrapping_add(0_i64)).wrapping_sub((v48 as i64))));
                v58 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(v57 as i64), (v49 as i64)]), (v55 as i64)]) as i128);
                _pc = if ((v67 as i64) > ((v58 as i64).wrapping_add(0_i64))) { 19 } else { 20 };
            }
            19 => {
                v30 = ((if ((result as i64) == 9_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 20;
            }
            20 => {
                v73 = ((v56 as i64) as i128);
                v59 = ((v56 as i64) as i128);
                _pc = if ((v67 as i64) <= ((v58 as i64).wrapping_add(0_i64))) { 21 } else { 22 };
            }
            21 => {
                v59 = ((v72 as i64) as i128);
                _pc = 22;
            }
            22 => {
                v60 = (fmin(&[((v58 as i64).wrapping_add(0_i64)), (v67 as i64)]) as f64);
                v68 = (_mm_unpackhi_pd(&[(v58 as i64), (v58 as i64)]) as i128);
                let _ = (((v61 as i64).wrapping_add(0_i64)), (((v73 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v61 as i64).wrapping_add(1_i64)), (((v73 as i64).wrapping_add(1_i64)).wrapping_neg()));
                _pc = if ((v60 as i64) > ((v68 as i64).wrapping_add(0_i64))) { 23 } else { 24 };
            }
            23 => {
                v30 = ((if ((result as i64) == 9_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 24;
            }
            24 => {
                v72 = ((v61 as i64) as i128);
                _pc = if ((v60 as i64) <= ((v68 as i64).wrapping_add(0_i64))) { 25 } else { 26 };
            }
            25 => {
                v72 = ((v59 as i64) as i128);
                _pc = 26;
            }
            26 => {
                v62 = (((((v41 as i64).wrapping_add(0_i64)).wrapping_mul((v77 as i64))).wrapping_add((((v39 as i64).wrapping_mul((v76 as i64))).wrapping_add((((v40 as i64).wrapping_add(0_i64)).wrapping_mul((v75 as i64))))))) as f64);
                let _ = (((v45 as i64).wrapping_add(0_i64)), (((v45 as i64).wrapping_add(0_i64)).wrapping_add((v62 as i64))));
                _pc = if ((_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmplt_sd(&[(v58 as i64), (v69 as i64)]), _mm_cmple_sd(&[(v45 as i64), (v52 as i64)])])]) & 1_i64) != 0_i64) { 27 } else { 28 };
            }
            27 => {
                v29 = ((if ((result as i64) == 9_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 29;
            }
            28 => {
                let _ = (((v58 as i64).wrapping_add(0_i64)), (v69 as i64));
                v73 = ((v74 as i64) as i128);
                _pc = 29;
            }
            29 => {
                let _ = (((v63 as i64).wrapping_add(0_i64)), ((v62 as i64).wrapping_add((v48 as i64))));
                v64 = (((v68 as i64).wrapping_add(0_i64)) as f64);
                v65 = (_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmple_sd(&[(v50 as i64), (v63 as i64)]), _mm_cmplt_sd(&[(v68 as i64), (v58 as i64)])])]) as i8);
                _pc = if (((v65 as i64) & 1_i64) == 0_i64) { 30 } else { 31 };
            }
            30 => {
                v64 = (((v58 as i64).wrapping_add(0_i64)) as f64);
                _pc = 31;
            }
            31 => {
                v69 = ((v64 as i64) as f64);
                _pc = if (((v65 as i64) & 1_i64) != 0_i64) { 32 } else { 33 };
            }
            32 => {
                v29 = ((if ((result as i64) == 9_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 34;
            }
            33 => {
                v61 = ((v73 as i64) as i128);
                _pc = 34;
            }
            34 => {
                v67 = (fmin(&[((v68 as i64).wrapping_add(0_i64)), (v60 as i64)]) as f64);
                v74 = ((v61 as i64) as i128);
                v31 = ((v38 as i64) as i128);
                _pc = if ((result as i64) == 36_i64) { 35 } else { 37 };
            }
            35 => {
                _pc = 49;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                result = ((result as i64).wrapping_add(3_i64) as u64);
                _pc = if ((v36 as i64) == 38_i64) { 38 } else { 40 };
            }
            38 => {
                _pc = 39;
            }
            39 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 40;
            }
            40 => {
                _pc = 3;
            }
            41 => {
                result = ((result as i64).wrapping_add(3_i64) as u64);
                _pc = if ((v36 as i64) == 39_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 48;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = if ((v36 as i64) == 38_i64) { 45 } else { 47 };
            }
            45 => {
                _pc = 39;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 1;
            }
            48 => {
                v61 = ((v74 as i64) as i128);
                _pc = 49;
            }
            49 => {
                v66 = ((v69 as i64) as f64);
                _pc = if (((v69 as i64) != 0_i64) || ({ let _ = ({ v66 = ((v67 as i64) as f64); (v66 as i64) }); ({ let _ = ({ v29 = ((v30 as i64) != 0_i64); (v29 as i64) }); ({ let _ = ({ v61 = ((v72 as i64) as i128); (v61 as i64) }); ((v67 as i64) != 0_i64) }) }) })) { 50 } else { 53 };
            }
            50 => {
                let _ = (a1, (v61 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v66 as i64));
                v51 = ((v29 as i64) as i8);
                _pc = 51;
            }
            51 => {
                let _ = ((a1.wrapping_add(24_i64)), (v51 as i64));
                return ((result as i64) as u64);
            }
            52 => {
                _pc = 53;
            }
            53 => {
                let _ = ((a1.wrapping_add(24_i64)), 2_i64);
                return ((result as i64) as u64);
            }
            54 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u64
}

#[cfg(test)]
mod lifted_tri_tests {
    use super::{sub_a8c310, sub_a8c690};

    #[test]
    fn test_a8c310_computes_y_bounds_in_xz_cell() {
        // Sloped triangle spanning x in [0, 2], z in [0, 2], y = x (so y in [0, 2])
        // Triangle struct: 16 bytes header + v0(3xf64) + v1(3xf64) + v2(3xf64)
        let mut tri = [0u8; 96];
        let verts: [f64; 9] = [0.0, 0.0, 0.0, 2.0, 2.0, 0.0, 2.0, 2.0, 2.0];
        for (i, &v) in verts.iter().enumerate() {
            tri[16 + 8 * i..16 + 8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        // Cell centered at (1.0, 0.5) with half-extent 0.5 -> x in [0.5, 1.5], z in [0.0, 1.0]
        let mut out = [0u8; 24];
        let count = sub_a8c310(out.as_mut_ptr() as i64, tri.as_ptr() as i64, 1.0, 0.5, 0.5);
        assert!(count >= 3);
        let ok = i64::from_le_bytes(out[0..8].try_into().unwrap());
        let min_y = f64::from_le_bytes(out[8..16].try_into().unwrap());
        let max_y = f64::from_le_bytes(out[16..24].try_into().unwrap());
        assert_eq!(ok, 1);
        assert!((min_y - 0.5).abs() < 1e-12);
        assert!((max_y - 1.5).abs() < 1e-12);

        // Disjoint cell centered at (10.0, 10.0) with half-extent 0.5 -> culled
        let mut out_miss = [0xFFu8; 24];
        let count_miss = sub_a8c310(
            out_miss.as_mut_ptr() as i64,
            tri.as_ptr() as i64,
            10.0,
            10.0,
            0.5,
        );
        assert_eq!(count_miss, 0);
        assert_eq!(i64::from_le_bytes(out_miss[0..8].try_into().unwrap()), 0);
    }

    #[test]
    fn test_a8c690_clips_triangle_against_x_plane() {
        // Triangle: (-1, 0, 0), (1, 0, 0), (1, 2, 0) clipped by x >= 0 (axis=0, offset=0.0, sign=1.0)
        let mut inp = [0.0f64; 48];
        inp[0..9].copy_from_slice(&[-1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 0.0]);
        let mut out = [0.0f64; 48];

        let n = sub_a8c690(
            inp.as_ptr() as i64,
            3,
            out.as_mut_ptr() as i64,
            0,
            0.0,
            1.0,
        );
        // Should produce a quad: (0,0,0), (1,0,0), (1,2,0), (0,1,0)
        assert_eq!(n, 4);
        assert!((out[0] - 0.0).abs() < 1e-12 && (out[1] - 0.0).abs() < 1e-12);
        assert!((out[3] - 1.0).abs() < 1e-12 && (out[4] - 0.0).abs() < 1e-12);
        assert!((out[6] - 1.0).abs() < 1e-12 && (out[7] - 2.0).abs() < 1e-12);
        assert!((out[9] - 0.0).abs() < 1e-12 && (out[10] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_a8c690_culls_completely_outside_triangle() {
        let mut inp = [0.0f64; 48];
        inp[0..9].copy_from_slice(&[-3.0, 0.0, 0.0, -2.0, 1.0, 0.0, -1.0, 2.0, 0.0]);
        let mut out = [0.0f64; 48];
        let n = sub_a8c690(
            inp.as_ptr() as i64,
            3,
            out.as_mut_ptr() as i64,
            0,
            0.0,
            1.0,
        );
        assert_eq!(n, 0);
    }
}
