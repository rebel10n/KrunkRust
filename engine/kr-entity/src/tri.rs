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
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_a86740(
    mut a1: i64,
    mut a2: i64,
    mut a3: f64,
    mut a4: f64,
    mut a5: f64,
    mut a6: f64,
    mut a7: f64,
    mut a8: f64,
    mut a9: f64,
    mut a10: f64,
    mut a11: f64,
) -> u64 {
    #[inline(never)]
    fn tri_sat_bounds_panic(idx: usize, len: usize) -> ! {
        panic!("index out of bounds: the len is {len} but the index is {idx}");
    }
    #[inline(always)]
    fn tri_sqrt(x: f64) -> f64 { x.sqrt() }
    #[inline(always)]
    fn tri_fabs(x: f64) -> f64 { x.abs() }
    #[inline(always)]
    fn tri_fmax(a: f64, b: f64) -> f64 { a.max(b) }
    #[inline(always)]
    fn tri_fmin(a: f64, b: f64) -> f64 { a.min(b) }

    use tri_fabs as fabs;
    use tri_fmax as fmax;
    use tri_fmin as fmin;
    use tri_sat_bounds_panic as sub_172658;
    use tri_sqrt as sqrt;

    unsafe {
        let out = a1 as *mut u8;
        let tri = a2 as *const u8;

        let v16 = (tri.add(24) as *const f64).read_unaligned();
        let v71 = (tri.add(16) as *const f64).read_unaligned() - a3;
        let v70 = v16 - a4;
        let v81 = (tri.add(32) as *const f64).read_unaligned() - a5;
        let v78 = (tri.add(40) as *const f64).read_unaligned() - a3;
        let v17 = (tri.add(48) as *const f64).read_unaligned();
        let v80 = v17 - a4;
        let v79 = (tri.add(56) as *const f64).read_unaligned() - a5;
        let v18 = (tri.add(64) as *const f64).read_unaligned() - a3;
        let v19 = (tri.add(72) as *const f64).read_unaligned() - a4;
        let v75 = a3 - a8;
        let v20 = (tri.add(80) as *const f64).read_unaligned() - a5;
        let v76 = a4 - a9;
        let v21 = v17 - a4 - (v16 - a4);
        let v77 = a5 - a10;
        let v22 = v19 - (v17 - a4);

        let e0x = v78 - v71;
        let e0z = v79 - v81;
        let e1x = v18 - v78;
        let e1z = v20 - v79;
        let e2x = v71 - v18;
        let e2y = v70 - v19;
        let e2z = v81 - v20;

        let v84 = f64::from_bits(0x3ff0000000000000u64);
        let v87 = f64::from_bits(0x3ff0000000000000u64);
        let v90 = f64::from_bits(0x3ff0000000000000u64);
        let v91 = v21 * (v20 - v79) - (v79 - v81) * v22;
        let v92 = (v79 - v81) * (v18 - v78) - (v78 - v71) * (v20 - v79);
        let v93 = (v78 - v71) * v22 - v21 * (v18 - v78);
        let v95 = -(v79 - v81);
        let v96 = v21;
        let v97 = v79 - v81;
        let v99_0 = -e0x;
        let v99_1 = -v21;
        let v100 = v78 - v71;
        let v102 = -e1z;
        let v103 = v22;
        let v104 = e1z;
        let v106_0 = -e1x;
        let v106_1 = -v22;
        let v107 = e1x;
        let v109 = -e2z;
        let v110 = e2y;
        let v111 = e2z;
        let v113_0 = -e2x;
        let v113_1 = -e2y;
        let v114 = e2x;

        let axes: [f64; 39] = [
            v84, 0.0, 0.0,
            0.0, v87, 0.0,
            0.0, 0.0, v90,
            v91, v92, v93,
            0.0, v95, v96,
            v97, 0.0, v99_0,
            v99_1, v100, 0.0,
            0.0, v102, v103,
            v104, 0.0, v106_0,
            v106_1, v107, 0.0,
            0.0, v109, v110,
            v111, 0.0, v113_0,
            v113_1, v114, 0.0,
        ];

        let mut v29 = false;
        let mut v30 = false;
        let v31 = f64::from_bits(0x3e112e0be826d695u64);
        let mut v69 = f64::INFINITY;
        let mut v67 = f64::INFINITY;
        let mut v72 = [0.0f64; 2];
        let mut v74 = [0.0f64; 2];
        let mut result: usize = 0;

        loop {
            if result >= 0x25 {
                sub_172658(result + 2, 39);
            }
            let v33 = axes[result];
            let v34 = axes[result + 1];
            let v35 = axes[result + 2];
            let v36 = result + 3;
            let v37 = sqrt(v35 * v35 + v34 * v34 + v33 * v33);
            if v31 <= v37 {
                let v39 = v34 / v37;
                let v40_0 = v33 / v37;
                let v40_1 = v35 / v37;
                let v42 = v81 * v40_1 + v70 * v39 + v71 * v40_0;
                let v43 = v79 * v40_1 + v80 * v39 + v78 * v40_0;
                let v44 = v20 * v40_1 + v19 * v39 + v18 * v40_0;
                let v45_max = fmax(fmax(v42, v43), v44);
                let v47 = if v43.is_nan() { v42 } else { fmin(v42, v43) };
                let v48 = if v44.is_nan() { v47 } else { fmin(v47, v44) };
                let v49_r = fabs(v40_1) * a11 + fabs(v39) * a7 + fabs(v40_0) * a6;
                let v50 = v49_r + -0.0001;
                if v48 >= v49_r + -0.0001 {
                    *out.add(24) = 2;
                    return result as u64;
                }
                let v52 = 0.0001 - v49_r;
                if v52 >= v45_max {
                    *out.add(24) = 2;
                    return result as u64;
                }
                let v54 = sqrt(v40_1 * v40_1 + v40_0 * v40_0);
                if v54 >= 0.2 {
                    let v56 = [v40_0 / v54, v40_1 / v54];
                    let v58_0 = (v49_r + v45_max) / v54;
                    let v58_1 = (v49_r - v48) / v54;

                    let mut v59 = v72;
                    if v67 > v58_0 {
                        v30 = result == 9;
                        v59 = v56;
                    }
                    let v60 = fmin(v58_0, v67);
                    let mut v61 = [-v56[0], -v56[1]];
                    if v60 > v58_1 {
                        v30 = result == 9;
                        v72 = v61;
                    } else {
                        v72 = v59;
                    }

                    let v62 = v40_1 * v77 + v39 * v76 + v40_0 * v75;
                    let mut v58_best = v58_0;
                    let mut v73 = v56;
                    if v58_0 < v69 && (v45_max + v62) <= v52 {
                        v29 = result == 9;
                    } else {
                        v58_best = v69;
                        v73 = v74;
                    }
                    let mut v64 = v58_1;
                    if v50 <= (v62 + v48) && v58_1 < v58_best {
                        v29 = result == 9;
                    } else {
                        v64 = v58_best;
                        v61 = v73;
                    }
                    v69 = v64;
                    v67 = fmin(v58_1, v60);
                    v74 = v61;
                    if result == 36 {
                        break;
                    }
                    result += 3;
                    if v36 == 38 {
                        sub_172658(39, 39);
                    }
                    continue;
                }
            }
            result += 3;
            if v36 == 39 {
                break;
            }
            if v36 == 38 {
                sub_172658(39, 39);
            }
        }

        let mut v66 = v69;
        let mut v61 = v74;
        if v69 == f64::INFINITY {
            v66 = v67;
            v29 = v30;
            v61 = v72;
            if v67 == f64::INFINITY {
                *out.add(24) = 2;
                return result as u64;
            }
        }
        (out as *mut [f64; 2]).write_unaligned(v61);
        (out.add(16) as *mut f64).write_unaligned(v66);
        *out.add(24) = v29 as u8;
        result as u64
    }
}

#[cfg(test)]
mod lifted_tri_tests {
    use super::{sub_a86740, sub_a8c310, sub_a8c690};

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

    #[test]
    fn test_a86740_resolves_overlapping_wall_and_culls_disjoint() {
        // Vertical triangle in plane x = 0.2 spanning y in [-2, 2], z in [-2, 2]
        let mut tri = [0u8; 96];
        let verts: [f64; 9] = [0.2, -2.0, -2.0, 0.2, 2.0, -2.0, 0.2, 0.0, 2.0];
        for (i, &v) in verts.iter().enumerate() {
            tri[16 + 8 * i..16 + 8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        // Overlapping box centered at (0, 0, 0) with half-extents (0.5, 1.0, 0.5)
        let mut out = [0u8; 32];
        sub_a86740(
            out.as_mut_ptr() as i64,
            tri.as_ptr() as i64,
            0.0, 0.0, 0.0,
            0.5, 1.0,
            -1.0, 0.0, 0.0,
            0.5,
        );
        let nx = f64::from_le_bytes(out[0..8].try_into().unwrap());
        let nz = f64::from_le_bytes(out[8..16].try_into().unwrap());
        let dist = f64::from_le_bytes(out[16..24].try_into().unwrap());
        let status = out[24];
        assert!(status == 0 || status == 1, "expected hit status, got {status}");
        assert!((nx.abs() - 1.0).abs() < 1e-9 && nz.abs() < 1e-9);
        assert!(dist > 0.0 && dist < 1.0);

        // Disjoint box centered at (10, 0, 0) -> status == 2 (separated)
        let mut out_sep = [0xAAu8; 32];
        sub_a86740(
            out_sep.as_mut_ptr() as i64,
            tri.as_ptr() as i64,
            10.0, 0.0, 0.0,
            0.5, 1.0,
            10.0, 0.0, 0.0,
            0.5,
        );
        assert_eq!(out_sep[24], 2);
    }
}
