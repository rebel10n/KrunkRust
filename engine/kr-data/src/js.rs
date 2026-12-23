// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/js.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa07fc0 | size=189B | source=crates/kr-data/src/js.rs:74
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:74 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a07fc0(a1: *mut usize, a2: *const u8, a3: usize, a4: usize, a5: usize) -> *mut core::ffi::c_void {
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
        fn memcpy(
            dst: *mut core::ffi::c_void,
            src: *const core::ffi::c_void,
            n: usize,
        ) -> *mut core::ffi::c_void;
    }

    let sub_172550 = |start: usize, end: usize, len: usize, _loc: u64| -> ! {
        panic!("slice index {}..{} out of range for len {}", start, end, len);
    };
    let sub_34ea90 = |out: *mut [usize; 3], ptr: *const u8, len: usize| -> usize {
        let bytes = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(bytes) {
            Ok(s) => {
                (*out)[0] = 0;
                (*out)[1] = s.as_ptr() as usize;
                (*out)[2] = s.len();
                s.as_ptr() as usize
            }
            Err(_) => {
                (*out)[0] = 1;
                (*out)[1] = 1;
                (*out)[2] = 0;
                0
            }
        }
    };
    let sub_16c9a0 = || -> ! {
        panic!("capacity overflow");
    };
    let sub_16c973 = |align: usize, size: usize| -> ! {
        panic!("allocation failed (align={}, size={})", align, size);
    };
    let sub_a08080 = |_a: usize, _b: usize, _c: usize, _d: usize, _e: usize, _f: usize| -> ! {
        panic!("out of memory");
    };

    if a5 < a4 || a5 > a3 {
        sub_172550(a4, a5, a3, 0);
    }
    let mut v21: [usize; 3] = [0; 3];
    let mut result = sub_34ea90(&mut v21, a2.add(a4), a5 - a4) as *mut core::ffi::c_void;
    let mut v10: isize = 0;
    let mut v11: usize = v21[2];
    if (v21[0] as u8) == 0 {
        v10 = v21[2] as isize;
    }
    let mut v12: *mut u8 = 1 as *mut u8;
    let mut v13: *const u8 = v21[1] as *const u8;
    if (v21[0] as u8) != 0 {
        v13 = 1 as *const u8;
    }
    if v10 < 0 {
        sub_16c9a0();
    }
    if v10 == 0 {
        v11 = 0;
    } else {
        let v14 = malloc(v10 as usize) as *mut u8;
        if !v14.is_null() {
            v12 = v14;
            result = memcpy(v14 as *mut _, v13 as *const _, v10 as usize);
        } else {
            sub_16c973(1, v11);
            sub_a08080(0, 0, 0, 0, 0, 0);
        }
    }
    *a1 = v11;
    *a1.add(1) = v12 as usize;
    *a1.add(2) = v11;
    result
}

// split-locals | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=266 | chunks=7
#[allow(dead_code)]
struct LocalsA07480 {
    a1: i64,
    a2: i128,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    n: u64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v108: i64,
    v11: i64,
    v110: u64,
    v111: i128,
    v112: f64,
    v12: i128,
    v13: i64,
    v14: f64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u64,
    v30: u64,
    v31: i64,
    v32: i32,
    v33: i64,
    v34: i64,
    v35: u32,
    v36: u64,
    v37: i64,
    v38: i32,
    v39: u32,
    v40: u32,
    v41: bool,
    v42: i32,
    v43: u32,
    v44: u32,
    v45: i32,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i8,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i32,
    v55: i64,
    v56: i64,
    v58: u64,
    v59: i32,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i32,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: u64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i32,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part0(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if (((l.a2 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1 } else { 5 });
        }
        1 => {
            l.v7 = (l.a1.wrapping_add(2_i64));
            return Some(if (l.a1 == l.v7) { 2 } else { 3 });
        }
        2 => {
            l.v99 = l.a1;
            let _ = sub_19a930(&[l.a1, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.a1 = l.v99;
            return Some(3);
        }
        3 => {
            let _ = (((l.a1.wrapping_add(1_i64)).wrapping_add(l.v7)), 48_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v7.wrapping_add(1_i64)));
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (fabs(&[((l.a2 as i64).wrapping_add(0_i64))]) == 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.v8 = 0_i64;
            return Some(if (((l.a2 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 7 } else { 8 });
        }
        7 => {
            l.v8 = 0_i64;
            return Some(8);
        }
        8 => {
            l.v9 = (((if (((l.a2 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) ^ 9_i64) as u64);
            l.v10 = (l.a1.wrapping_add(2_i64));
            return Some(if ((l.v9 as i64) > (l.a1.wrapping_sub(l.v10))) { 9 } else { 10 });
        }
        9 => {
            l.v100 = l.a1;
            l.v101 = l.v8;
            let _ = sub_19a930(&[l.a1, (0_i64.wrapping_add(2_i64)), ({ let _ = (({ let _ = (0_i64, [(if (((l.a2 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })]); 0_i64 }) ^ 9_i64); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) })]);
            l.v8 = l.v101;
            l.a1 = l.v100;
            l.v10 = (l.v100.wrapping_add(2_i64));
            return Some(10);
        }
        10 => {
            l.v11 = l.a1;
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v10.wrapping_add((l.a1.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = ((l.v11.wrapping_add(2_i64)), ((l.v9 as i64).wrapping_add(l.v10)));
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v12 = (_mm_and_pd(&[0_i64, (l.a2 as i64)]) as i128);
            l.v111 = ((l.v12 as i64) as i128);
            return Some(if (((l.a2 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 13 } else { 16 });
        }
        13 => {
            l.v13 = (l.a1.wrapping_add(2_i64));
            return Some(if (l.a1 == l.v13) { 14 } else { 15 });
        }
        14 => {
            l.v103 = l.a1;
            let _ = sub_19a930(&[l.a1, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), ((l.v111 as i64).wrapping_add(0_i64)));
            l.a1 = l.v103;
            return Some(15);
        }
        15 => {
            let _ = (((l.a1.wrapping_add(1_i64)).wrapping_add(l.v13)), 45_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v13.wrapping_add(1_i64)));
            return Some(16);
        }
        16 => {
            l.v104 = l.a1;
            l.v14 = (sub_1fa2550(&[l.a1, (0_i64.wrapping_add(0_i64))]) as f64);
            return Some(if ((((l.v111 as i64).wrapping_add(0_i64)) < ((1.0e21_f64).to_bits() as i64)) && (((l.v111 as i64).wrapping_add(0_i64)) == (l.v14 as i64))) { 17 } else { 23 });
        }
        17 => {
            l.v15 = sub_1fa1f60(&[(0_i64.wrapping_add(0_i64))]);
            return Some(if (((l.v111 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 18 } else { 19 });
        }
        18 => {
            l.v16 = 0_i64;
            l.v15 = 0_i64;
            return Some(19);
        }
        19 => {
            return Some(if (((l.v111 as i64).wrapping_add(0_i64)) > ((3.402823669209384e38_f64).to_bits() as i64)) { 20 } else { 21 });
        }
        20 => {
            l.v15 = -1_i64;
            l.v16 = -1_i64;
            return Some(21);
        }
        21 => {
            let _ = (0_i64, l.v16);
            l.v108 = l.v15;
            l.v105 = l.v108;
            l.ptr = 0_i64;
            let _ = sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v112 = (((l.v111 as i64).wrapping_add(0_i64)) as f64);
            l.v108 = (l.v112 as i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.v111 as i64).wrapping_add(0_i64)), l.v105);
            l.v17 = (l.ptr as u64);
            l.v18 = (0_i64 as u64);
            l.v19 = (-9187201950435737472_i64 as u64);
            l.v20 = 7306357456645743973_i64;
            return Some(24);
        }
        24 => {
            return Some(if true { 25 } else { 73 });
        }
        25 => {
            l.v21 = (((l.n as i64).wrapping_sub((l.v18 as i64))) as u64);
            l.v22 = (l.ptr.wrapping_add((l.v18 as i64)));
            return Some(if (((l.n as i64).wrapping_sub((l.v18 as i64))) > 15_i64) { 26 } else { 56 });
        }
        26 => {
            l.v24 = ((((l.v22.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v22)) as u64);
            return Some(if ((l.v24 as i64) != 0_i64) { 27 } else { 37 });
        }
        27 => {
            l.v23 = 0_i64;
            return Some(28);
        }
        28 => {
            return Some(if ((l.v22.wrapping_add(l.v23)) != 101_i64) { 29 } else { 36 });
        }
        29 => {
            return Some(if ((l.v24 as i64) == 0_i64) { 30 } else { 35 });
        }
        30 => {
            l.v25 = (((l.v21 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v24 as i64) <= ((l.v21 as i64).wrapping_sub(16_i64))) { 31 } else { 33 });
        }
        31 => {
            return Some(39);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(44);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(28);
        }
        36 => {
            return Some(55);
        }
        37 => {
            l.v25 = (((l.v21 as i64).wrapping_sub(16_i64)) as u64);
            l.v24 = (0_i64 as u64);
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if (((((l.ptr.wrapping_add(((l.v18 as i64).wrapping_add(((l.v24 as i64).wrapping_add(8_i64)))))) ^ 7306357456645743973_i64) | (72340172838076672_i64.wrapping_sub(((l.ptr.wrapping_add(((l.v18 as i64).wrapping_add(((l.v24 as i64).wrapping_add(8_i64)))))) ^ 7306357456645743973_i64)))) & (((l.ptr.wrapping_add(((l.v18 as i64).wrapping_add((l.v24 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.ptr.wrapping_add(((l.v18 as i64).wrapping_add((l.v24 as i64))))) ^ 7306357456645743973_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part1(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v24 = ((l.v24 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v24 as i64) <= (l.v25 as i64)) { 38 } else { 43 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v21 as i64) == (l.v24 as i64)) { 45 } else { 48 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v29 = ((l.n as i64) as u64);
            l.v31 = 0_i64;
            return Some(77);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v26 = (l.v22.wrapping_add((l.v24 as i64)));
            l.v27 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if ((l.v26.wrapping_add(l.v27)) != 101_i64) { 50 } else { 54 });
        }
        50 => {
            return Some(if (((l.n as i64).wrapping_sub(((l.v24 as i64).wrapping_sub((l.v18 as i64))))) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(46);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(49);
        }
        54 => {
            l.v23 = ((l.v24 as i64).wrapping_add(l.v27));
            return Some(55);
        }
        55 => {
            return Some(66);
        }
        56 => {
            return Some(if ((l.n as i64) == (l.v18 as i64)) { 57 } else { 59 });
        }
        57 => {
            return Some(46);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v23 = 0_i64;
            return Some(60);
        }
        60 => {
            return Some(if ((l.v22.wrapping_add(l.v23)) != 101_i64) { 61 } else { 65 });
        }
        61 => {
            return Some(if ((l.v21 as i64) == 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(46);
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
            l.v28 = ((l.v23.wrapping_add(((l.v18 as i64).wrapping_add(1_i64)))) as u64);
            l.v29 = (((l.v18 as i64).wrapping_add(l.v23)) as u64);
            return Some(if (((l.v29 as i64) < (l.n as i64)) && ((l.ptr.wrapping_add((l.v29 as i64))) == 101_i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(73);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v18 = ((l.v28 as i64) as u64);
            return Some(if ((l.n as i64) < (l.v28 as i64)) { 70 } else { 72 });
        }
        70 => {
            return Some(46);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(24);
        }
        73 => {
            l.v30 = (((l.n as i64).wrapping_sub((l.v28 as i64))) as u64);
            return Some(if ((l.n as i64) == (l.v28 as i64)) { 74 } else { 75 });
        }
        74 => {
            l.v33 = 1_i64;
            return Some(177);
        }
        75 => {
            l.v31 = (l.ptr.wrapping_add((l.v28 as i64)));
            return Some(if ((l.v30 as i64) == 1_i64) { 76 } else { 81 });
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v32 = (l.v31 as i32);
            l.v33 = 257_i64;
            return Some(if (((l.v32 as i64) == 43_i64) || ((l.v32 as i64) == 45_i64)) { 78 } else { 80 });
        }
        78 => {
            return Some(178);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part2(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v30 = (1_i64 as u64);
            return Some(82);
        }
        81 => {
            l.v32 = ((((((l.v32 as i64) >> 8) << 8) | ((l.v31 as u8) as i64))) as i32);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v32 as i64) == 45_i64) { 83 } else { 119 });
        }
        83 => {
            l.v36 = (((l.v30 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v30 as i64) >= 9_i64) { 84 } else { 103 });
        }
        84 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i64;
            l.v34 = (((((l.v34 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(85);
        }
        85 => {
            return Some(if true { 86 } else { 99 });
        }
        86 => {
            l.v43 = (l.v34 as u32);
            l.v42 = ((10_i64.wrapping_mul(l.v34)) as i32);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v43 as i64)]) != 0_i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(99);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v44 = ((l.v31.wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v44 as i64) > 9_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(117);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v41 = (__OFSUB__(&[(l.v42 as i64), (l.v44 as i64)]) != 0_i64);
            l.v34 = ((l.v42 as i64).wrapping_sub((l.v44 as i64)));
            return Some(if ((l.v41 as i64) != 0_i64) { 93 } else { 95 });
        }
        93 => {
            l.v33 = 769_i64;
            return Some(178);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((((l.v36 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(105);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(85);
        }
        99 => {
            l.v102 = 769_i64;
            return Some(100);
        }
        100 => {
            l.v33 = 257_i64;
            return Some(if ((l.v31.wrapping_sub(48_i64)) < 10_i64) { 101 } else { 102 });
        }
        101 => {
            l.v33 = l.v102;
            return Some(102);
        }
        102 => {
            return Some(118);
        }
        103 => {
            l.v34 = 0_i64;
            return Some(if ((l.v30 as i64) == 1_i64) { 104 } else { 107 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v33 = (l.v34.wrapping_shl((32_i64 as u32)));
            return Some(178);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v37 = 1_i64;
            return Some(108);
        }
        108 => {
            return Some(if true { 109 } else { 116 });
        }
        109 => {
            l.v19 = (((l.v31.wrapping_add(l.v37)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(116);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v34 = ((10_i64.wrapping_mul(l.v34)).wrapping_sub((l.v19 as i64)));
            return Some(if ((l.v30 as i64) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(105);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(108);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v33 = 257_i64;
            return Some(118);
        }
        118 => {
            return Some(176);
        }
        119 => {
            return Some(if ((l.v32 as i64) == 43_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part3(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i64;
            l.v30 = (l.v30 as i64).wrapping_sub(1_i64) as u64;
            return Some(121);
        }
        121 => {
            return Some(if ((l.v30 as i64) < 8_i64) { 122 } else { 160 });
        }
        122 => {
            return Some(if ((l.v30 as i64) != 0_i64) { 123 } else { 157 });
        }
        123 => {
            l.v34 = (l.v31.wrapping_sub(48_i64));
            l.v33 = 257_i64;
            return Some(if (l.v34 > 9_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(178);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if ((l.v30 as i64) != 1_i64) { 127 } else { 156 });
        }
        127 => {
            l.v19 = (((l.v31.wrapping_add(1_i64)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(178);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v34 = ((l.v19 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v30 as i64) != 2_i64) { 131 } else { 155 });
        }
        131 => {
            l.v19 = (((l.v31.wrapping_add(2_i64)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(178);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v34 = ((l.v19 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v30 as i64) != 3_i64) { 135 } else { 154 });
        }
        135 => {
            l.v19 = (((l.v31.wrapping_add(3_i64)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(178);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v34 = ((l.v19 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v30 as i64) != 4_i64) { 139 } else { 153 });
        }
        139 => {
            l.v19 = (((l.v31.wrapping_add(4_i64)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(178);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v34 = ((l.v19 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v30 as i64) != 5_i64) { 143 } else { 152 });
        }
        143 => {
            l.v19 = (((l.v31.wrapping_add(5_i64)).wrapping_sub(48_i64)) as u64);
            return Some(if ((l.v19 as i64) > 9_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(178);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v34 = ((l.v19 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v30 as i64) != 6_i64) { 147 } else { 151 });
        }
        147 => {
            l.v35 = (((l.v31.wrapping_add(6_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v35 as i64) > 9_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(178);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v34 = ((l.v35 as i64).wrapping_add((10_i64.wrapping_mul(l.v34))));
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(158);
        }
        157 => {
            l.v34 = 0_i64;
            return Some(158);
        }
        158 => {
            return Some(105);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part4(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v34 = (((((l.v34 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(161);
        }
        161 => {
            return Some(if true { 162 } else { 175 });
        }
        162 => {
            l.v39 = (l.v34 as u32);
            l.v38 = ((10_i64.wrapping_mul(l.v34)) as i32);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v39 as i64)]) != 0_i64)) { 163 } else { 165 });
        }
        163 => {
            l.v102 = 513_i64;
            return Some(100);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v40 = ((l.v31.wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v40 as i64) > 9_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(117);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v41 = ((if ((l.v40 as i64)).overflowing_add((l.v38 as i64)).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = ((l.v40 as i64).wrapping_add((l.v38 as i64)));
            return Some(if ((l.v41 as i64) != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(175);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((((l.v30 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(105);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(161);
        }
        175 => {
            l.v33 = 513_i64;
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v45 = (1_i64 as i32);
            return Some(if ((l.v33 & 1_i64) == 0_i64) { 179 } else { 180 });
        }
        179 => {
            l.v45 = (((((l.v33 as u64) >> 32) as i64).wrapping_add(1_i64)) as i32);
            return Some(180);
        }
        180 => {
            l.v46 = (l.ptr.wrapping_add((l.v29 as i64)));
            l.v47 = 0_i64;
            return Some(181);
        }
        181 => {
            return Some(if ((l.v29 as i64) == l.v47) { 182 } else { 184 });
        }
        182 => {
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v56 = 0_i64;
            l.v52 = (0_i64 as u64);
            return Some(204);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v48 = l.v47;
            l.v49 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if (((l.v49 as i64).wrapping_sub(48_i64)) > 9_i64) { 181 } else { 185 });
        }
        185 => {
            l.v50 = malloc(&[0_i64]);
            return Some(if (l.v50 == 0_i64) { 186 } else { 188 });
        }
        186 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(245);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v51 = ((l.v17 as i64).wrapping_add((l.v48.wrapping_add(1_i64))));
            let _ = (l.v50, (l.v49 as i64));
            l.v105 = 0_i64;
            l.ptr = l.v50;
            l.n = (1_i64 as u64);
            l.v52 = (1_i64 as u64);
            l.v53 = 0_i64;
            return Some(189);
        }
        189 => {
            return Some(if (l.v51 != l.v46) { 190 } else { 195 });
        }
        190 => {
            l.v54 = (0_i64 as i32);
            l.v47 = ((l.v54 as i64).wrapping_sub(48_i64));
            return Some(if (((l.v54 as i64).wrapping_sub(48_i64)) <= 9_i64) { 191 } else { 194 });
        }
        191 => {
            return Some(if ((l.v52 as i64) == l.v105) { 192 } else { 193 });
        }
        192 => {
            l.v110 = ((l.v52 as i64) as u64);
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v52 = ((l.v110 as i64) as u64);
            l.v50 = l.ptr;
            return Some(193);
        }
        193 => {
            let _ = ((l.v50.wrapping_add(0_i64)), (l.v54 as i64));
            l.n = ((l.v52 as i64) as u64);
            l.v53 = (l.v53 as i64).wrapping_add(1_i64) as i64;
            return Some(194);
        }
        194 => {
            return Some(189);
        }
        195 => {
            l.v56 = l.v105;
            l.v55 = l.ptr;
            return Some(if ((l.v52 as i64) >= 2_i64) { 196 } else { 203 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(if ((l.ptr.wrapping_add(l.v53)) == 48_i64) { 198 } else { 202 });
        }
        198 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) <= 2_i64) { 199 } else { 201 });
        }
        199 => {
            l.v56 = 1_i64;
            l.v52 = (1_i64 as u64);
            return Some(204);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part5(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a08080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(197);
        }
        202 => {
            l.v52 = ((l.v53.wrapping_add(1_i64)) as u64);
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(if (((l.v111 as i64).wrapping_add(0_i64)) != 0_i64) { 205 } else { 206 });
        }
        205 => {
            l.v58 = ((l.v52 as i64) as u64);
            let _ = free(&[0_i64]);
            l.v52 = ((l.v58 as i64) as u64);
            return Some(206);
        }
        206 => {
            l.v110 = (l.v56 as u64);
            return Some(if (((l.v45 as i64) > 21_i64) || ({ let _ = ({ l.v59 = (((l.v45 as i64).wrapping_sub((l.v52 as i64))) as i32); (l.v59 as i64) }); ((l.v45 as i64) < (l.v52 as i64)) })) { 207 } else { 234 });
        }
        207 => {
            l.v66 = (((l.v45 as i64).wrapping_sub(1_i64)) as i32);
            return Some(if (((l.v45 as i64).wrapping_sub(1_i64)) >= 21_i64) { 208 } else { 227 });
        }
        208 => {
            return Some(if (((l.v45 as i64).wrapping_add(5_i64)) >= 6_i64) { 209 } else { 220 });
        }
        209 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 210 } else { 218 });
        }
        210 => {
            l.v85 = ((l.v52 as i64) as u64);
            let _ = sub_a08080(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v90 = l.v104;
            return Some(if ((l.v85 as i64) > 1_i64) { 211 } else { 214 });
        }
        211 => {
            let _ = sub_a08080(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a07fc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v91 = l.ptr;
            let _ = sub_a07f50(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v105 != 0_i64) { 212 } else { 213 });
        }
        212 => {
            let _ = free(&[0_i64]);
            return Some(213);
        }
        213 => {
            l.v90 = l.v104;
            return Some(214);
        }
        214 => {
            let _ = sub_a08080(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a08080(&[0_i64, ({ let _ = ((0_i64.wrapping_mul(((l.v66 as i64).wrapping_shr((31_i64 as u32))))).wrapping_add(43_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) })]);
            l.v96 = ((1_i64.wrapping_sub((l.v45 as i64))) as i32);
            return Some(if ((l.v66 as i64) >= 0_i64) { 215 } else { 216 });
        }
        215 => {
            l.v96 = (((l.v45 as i64).wrapping_sub(1_i64)) as i32);
            return Some(216);
        }
        216 => {
            l.v108 = (((((l.v108 as i64) >> 32) << 32) | (((l.v96 as i64) as u32) as i64)));
            l.v105 = l.v108;
            l.ptr = 0_i64;
            let _ = sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(263);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(220);
        }
        220 => {
            l.v76 = ((l.v52 as i64) as u64);
            let _ = sub_a07f50(&[0_i64, 0_i64, 0_i64]);
            l.v78 = ((l.v76 as i64) as u64);
            l.v79 = l.v104;
            return Some(if ((l.v45 as i64) < 0_i64) { 221 } else { 226 });
        }
        221 => {
            l.v98 = (l.v104.wrapping_add(2_i64));
            return Some(222);
        }
        222 => {
            return Some(if (l.v98 == l.v79) { 223 } else { 224 });
        }
        223 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v78 = ((l.v76 as i64) as u64);
            l.v79 = l.v104;
            return Some(224);
        }
        224 => {
            let _ = (((l.v79.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64);
            let _ = ((l.v79.wrapping_add(2_i64)), l.v98);
            l.v45 = (l.v45 as i64).wrapping_add(1_i64) as i32;
            return Some(if ((l.v45 as i64) != 0_i64) { 222 } else { 225 });
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v80 = l.v79;
            let _ = sub_a07fc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v73 = l.ptr;
            l.v74 = ((l.n as i64) as u64);
            l.v75 = l.v80;
            return Some(230);
        }
        227 => {
            l.v67 = ((l.v52 as i64) as u64);
            let _ = sub_a07fc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v68 = l.ptr;
            let _ = sub_a07f50(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v105 != 0_i64) { 228 } else { 229 });
        }
        228 => {
            let _ = free(&[0_i64]);
            return Some(229);
        }
        229 => {
            let _ = sub_a08080(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a07fc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v73 = l.ptr;
            l.v74 = ((l.n as i64) as u64);
            l.v75 = l.v104;
            return Some(230);
        }
        230 => {
            let _ = sub_a07f50(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v105 != 0_i64) { 231 } else { 232 });
        }
        231 => {
            let _ = free(&[0_i64]);
            return Some(232);
        }
        232 => {
            return Some(263);
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            l.v64 = 0_i64;
            l.v17 = ((l.n as i64) as u64);
            return Some(if (l.v105 == 0_i64) { 235 } else { 236 });
        }
        235 => {
            l.v64 = (l.n as i64);
            return Some(236);
        }
        236 => {
            l.v65 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v105 == 0_i64) { 237 } else { 238 });
        }
        237 => {
            l.v65 = l.ptr;
            return Some(238);
        }
        238 => {
            return Some(if (l.v64 < 0_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xa07480 | source=crates/kr-data/src/js.rs:91 | blocks=240..266
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a07480_part6(l: &mut LocalsA07480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (l.v64 == 0_i64) { 241 } else { 243 });
        }
        241 => {
            l.v83 = l.v104;
            l.v97 = (l.v104.wrapping_add(2_i64));
            l.v84 = (l.v104.wrapping_add(2_i64));
            return Some(255);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v81 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v81 == 0_i64) { 244 } else { 247 });
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(219);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v82 = l.v81;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v83 = l.v104;
            l.v84 = (l.v104.wrapping_add(2_i64));
            return Some(if ((l.v17 as i64) > (l.v104.wrapping_sub(l.v84))) { 248 } else { 250 });
        }
        248 => {
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v83 = l.v104;
            l.v84 = (l.v104.wrapping_add(2_i64));
            return Some(252);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(if ((l.v17 as i64) != 0_i64) { 251 } else { 254 });
        }
        251 => {
            return Some(252);
        }
        252 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v84.wrapping_add((l.v83.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            l.v84 = (l.v84 as i64).wrapping_add((l.v17 as i64));
            let _ = ((l.v104.wrapping_add(2_i64)), l.v84);
            let _ = free(&[0_i64]);
            l.v83 = l.v104;
            return Some(256);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v97 = (l.v104.wrapping_add(2_i64));
            return Some(255);
        }
        255 => {
            let _ = (l.v97, l.v84);
            return Some(256);
        }
        256 => {
            return Some(if ((l.v59 as i64) > 0_i64) { 257 } else { 262 });
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if (l.v84 == l.v83) { 259 } else { 260 });
        }
        259 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v83 = l.v104;
            return Some(260);
        }
        260 => {
            let _ = (((l.v83.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64);
            let _ = ((l.v83.wrapping_add(2_i64)), l.v84);
            l.v59 = (l.v59 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v59 as i64) != 0_i64) { 258 } else { 261 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(if ((l.v110 as i64) != 0_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = free(&[0_i64]);
            return Some(265);
        }
        265 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa07480 | size=2766B | source=crates/kr-data/src/js.rs:91
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:91 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a07480(mut a1: i64, mut a2: i128, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64) {
    let mut l = LocalsA07480 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        n: 0_u64,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_i128,
        v112: 0.0_f64,
        v12: 0_i128,
        v13: 0_i64,
        v14: 0.0_f64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u32,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_u32,
        v40: 0_u32,
        v41: false,
        v42: 0_i32,
        v43: 0_u32,
        v44: 0_u32,
        v45: 0_i32,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i8,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i32,
        v55: 0_i64,
        v56: 0_i64,
        v58: 0_u64,
        v59: 0_i32,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i32,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i32,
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
            0 => sub_a07480_part0(&mut l, _pc),
            1 => sub_a07480_part1(&mut l, _pc),
            2 => sub_a07480_part2(&mut l, _pc),
            3 => sub_a07480_part3(&mut l, _pc),
            4 => sub_a07480_part4(&mut l, _pc),
            5 => sub_a07480_part5(&mut l, _pc),
            6 => sub_a07480_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa53cb0 | source=crates/kr-data/src/js.rs:188 | blocks=104 | chunks=3
#[allow(dead_code)]
struct LocalsA53CB0 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i128,
    n: u64,
    ptr: i64,
    src: i64,
    v10: i128,
    v11: i64,
    v12: i32,
    v13: i64,
    v14: i32,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: i128,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: u64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i32,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: i64,
    v41: u64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v51: i32,
    v53: u64,
    v54: i64,
    v55: i128,
    v56: i64,
    v58: i64,
    v59: f64,
    v60: i128,
    v8: i128,
}

// split-helper 1/3 | addr=0xa53cb0 | source=crates/kr-data/src/js.rs:188 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a53cb0_part0(l: &mut LocalsA53CB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a52df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a54400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v8 = (_mm_and_pd(&[0_i64, (l.a7 as i64)]) as i128);
            return Some(if (((l.v8 as i64).wrapping_add(0_i64)) >= ((1.0e21_f64).to_bits() as i64)) { 1 } else { 4 });
        }
        1 => {
            let _ = ((l.v49.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v49.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.n = (0_i64 as u64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.n as i64));
            l.v20 = (l.v49 as i128);
            return Some(2);
        }
        2 => {
            let _ = (l.a1, (l.v20 as i64));
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v60 = ((l.a7 as i64) as i128);
            l.v59 = (((l.v8 as i64).wrapping_add(0_i64)) as f64);
            l.v55 = ((l.v8 as i64) as i128);
            let _ = ((l.v10 as i64), (sub_1fa2620(&[0_i64, 0_i64]).wrapping_mul(((l.v8 as i64).wrapping_add(0_i64)))));
            let _ = (l.v56, (l.v10 as i64));
            return Some(if (fabs(&[(((l.v10 as i64).wrapping_sub(sub_1fa22b0(&[0_i64]))).wrapping_add(((-0.5_f64).to_bits() as i64)))]) >= ((0.000001_f64).to_bits() as i64)) { 5 } else { 7 });
        }
        5 => {
            let _ = ((l.v49.wrapping_add(0_i64)), (l.v59 as i64));
            let _ = ((l.v49.wrapping_add(1_i64)), 0_i64);
            l.n = (0_i64 as u64);
            l.v51 = ((((((l.v51 as i64) >> 16) << 16) | (((l.a2 as i64) as u16) as i64))) as i32);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(98);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_a52df0(&[(0_i64.wrapping_add(0_i64))]);
            l.v11 = (l.v49.wrapping_add(0_i64));
            l.v12 = ((l.v51 as i64) as i32);
            let _ = ((l.v56.wrapping_add(0_i64)), (l.v49.wrapping_add(1_i64)));
            let _ = sub_a53430(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a2 as i64).wrapping_add((l.v51 as i64)))]); 0_i64 })]);
            l.v14 = ((l.v51 as i64) as i32);
            l.v53 = ((l.n as i64) as u64);
            let _ = (l.ptr, l.v49);
            l.v58 = l.a1;
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), l.v11);
            return Some(if ((((l.a2 as i64).wrapping_add((l.v12 as i64))) < 0_i64) || ({ let _ = ({ l.v15 = ((l.v53 as i64) as u64); (l.v15 as i64) }); ((l.v53 as i64) == 0_i64) })) { 8 } else { 15 });
        }
        8 => {
            l.v15 = (((l.a2 as i64).wrapping_add(1_i64)) as u64);
            l.v21 = malloc(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v21 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = sub_a54400(&[0_i64, 0_i64]);
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v22 = l.v21;
            let _ = memset(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(13);
        }
        13 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), ((l.a2 as i64).wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v22);
            l.v53 = (((l.a2 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v48.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 0_i64);
            l.v16 = (1_i64 as u64);
            l.v17 = (((l.a2 as i64).wrapping_add(1_i64)) as u64);
            return Some(62);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v16 = ((((((l.v16 as i64) >> 32) << 32) | ((((l.v51 as i64).wrapping_add((l.v12 as i64))) as u32) as i64))) as u64);
            let _ = ((l.v48.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v16 as i64) <= 0_i64) { 16 } else { 54 });
        }
        16 => {
            l.v32 = 1_i64;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v34 = (l.v48.wrapping_add(1_i64));
            let _ = ((l.v48.wrapping_add(1_i64)), 48_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 1_i64);
            return Some(if ((l.a2 as i64) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(49);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v35 = (l.v48.wrapping_add(0_i64));
            return Some(if ((l.v48.wrapping_add(0_i64)) == 1_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v34 = (l.v48.wrapping_add(1_i64));
            l.v35 = (l.v48.wrapping_add(0_i64));
            return Some(21);
        }
        21 => {
            let _ = ((l.v34.wrapping_add(1_i64)), 46_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 2_i64);
            return Some(if (((l.v16 as i64) & 2147483648_i64) == 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v37 = 2_i64;
            return Some(28);
        }
        23 => {
            l.v36 = (((l.v14 as i64).wrapping_add((l.v12 as i64))) as i32);
            l.v37 = 2_i64;
            return Some(24);
        }
        24 => {
            return Some(if (l.v37 == l.v35) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v34 = (l.v48.wrapping_add(1_i64));
            l.v35 = (l.v48.wrapping_add(0_i64));
            return Some(26);
        }
        26 => {
            let _ = ((l.v34.wrapping_add(0_i64)), 48_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), l.v37);
            return Some(if (((l.v36 as i64).wrapping_add(l.v37)) != 2_i64) { 24 } else { 27 });
        }
        27 => {
            l.v15 = ((l.v53 as i64) as u64);
            l.v35 = (l.v48.wrapping_add(0_i64));
            return Some(28);
        }
        28 => {
            let _ = sub_34ea90(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v39 = (0_i64 as u64);
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v39 = ((l.n as i64) as u64);
            return Some(30);
        }
        30 => {
            l.v40 = (0_i64.wrapping_add(1_i64));
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v40 = (l.v49.wrapping_add(1_i64));
            return Some(32);
        }
        32 => {
            return Some(if ((l.v39 as i64) > (l.v35.wrapping_sub(l.v37))) { 33 } else { 34 });
        }
        33 => {
            l.v45 = l.v40;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v40 = l.v45;
            l.v37 = (l.v48.wrapping_add(2_i64));
            return Some(52);
        }
        34 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 35 } else { 51 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v41 = (((l.v39 as i64).wrapping_add(l.v37)) as u64);
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v41 as i64));
            l.v42 = (((l.a2 as i64).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v41 as i64) >= (l.v42 as i64)) { 37 } else { 43 });
        }
        37 => {
            return Some(if ((l.v41 as i64) > (l.v42 as i64)) { 38 } else { 42 });
        }
        38 => {
            l.v32 = (l.v42 as i64);
            return Some(if (((l.v48.wrapping_add(1_i64)).wrapping_add((l.v42 as i64))) <= -65_i64) { 39 } else { 40 });
        }
        39 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa53cb0 | source=crates/kr-data/src/js.rs:188 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a53cb0_part1(l: &mut LocalsA53CB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(48);
        }
        43 => {
            l.v43 = (l.v48.wrapping_add(0_i64));
            return Some(44);
        }
        44 => {
            return Some(if ((l.v41 as i64) == l.v43) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = (l.v48.wrapping_add(0_i64));
            return Some(46);
        }
        46 => {
            let _ = (((l.v48.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v41 as i64));
            return Some(if ((l.v42 as i64) != (l.v41 as i64)) { 44 } else { 47 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v32 = (l.v42 as i64);
            return Some(49);
        }
        49 => {
            let _ = ((l.v48.wrapping_add(2_i64)), l.v32);
            return Some(93);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v37.wrapping_add((l.v48.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(36);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v16 = ((l.v16 as i64) as u64);
            l.v17 = (((l.a2 as i64).wrapping_add((l.v16 as i64))) as u64);
            return Some(if ((l.v53 as i64) < (l.v17 as i64)) { 55 } else { 61 });
        }
        55 => {
            l.v18 = (l.ptr.wrapping_add(0_i64));
            return Some(56);
        }
        56 => {
            return Some(if ((l.v15 as i64) == l.v18) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v18 = (l.ptr.wrapping_add(0_i64));
            return Some(58);
        }
        58 => {
            l.v19 = (l.ptr.wrapping_add(1_i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64);
            l.v53 = ((l.v15 as i64) as u64);
            return Some(if ((l.v17 as i64) != (l.v15 as i64)) { 56 } else { 59 });
        }
        59 => {
            l.v15 = (((l.a2 as i64).wrapping_add((l.v16 as i64))) as u64);
            return Some(65);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if ((l.v15 as i64) < (l.v16 as i64)) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            l.v19 = (l.ptr.wrapping_add(1_i64));
            return Some(65);
        }
        65 => {
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            l.v24 = (0_i64 as u64);
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 66 } else { 89 });
        }
        66 => {
            l.v24 = ((l.n as i64) as u64);
            return Some(if ((l.n as i64) != 0_i64) { 67 } else { 88 });
        }
        67 => {
            l.src = (l.v49.wrapping_add(1_i64));
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v25 = (l.v48.wrapping_add(2_i64));
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v48.wrapping_add(2_i64)).wrapping_add((l.v48.wrapping_add(1_i64))))]); 0_i64 }), l.src, 0_i64]);
            l.v26 = (((l.v24 as i64).wrapping_add(l.v25)) as u64);
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v26 as i64));
            return Some(if ((l.a2 as i64) == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(93);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if ((l.v48.wrapping_add(0_i64)) == (l.v26 as i64)) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(73);
        }
        73 => {
            l.v27 = (l.v48.wrapping_add(1_i64));
            let _ = (((l.v48.wrapping_add(1_i64)).wrapping_add((l.v26 as i64))), 46_i64);
            l.v28 = (((l.v26 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v28 as i64));
            return Some(if ((l.v17 as i64) > (l.v15 as i64)) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(75);
        }
        75 => {
            let _ = sub_34ea90(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((l.v16 as i64))), 0_i64]);
            l.v30 = (0_i64 as u64);
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 76 } else { 77 });
        }
        76 => {
            l.v30 = ((l.n as i64) as u64);
            return Some(77);
        }
        77 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v31 = (l.v49.wrapping_add(1_i64));
            return Some(79);
        }
        79 => {
            return Some(if ((l.v30 as i64) > ((l.v48.wrapping_add(0_i64)).wrapping_sub((l.v28 as i64)))) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa53cb0 | source=crates/kr-data/src/js.rs:188 | blocks=80..104
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a53cb0_part2(l: &mut LocalsA53CB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v44 = l.v31;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v44;
            l.v27 = (l.v48.wrapping_add(1_i64));
            l.v28 = ((l.v48.wrapping_add(2_i64)) as u64);
            return Some(86);
        }
        81 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 82 } else { 85 });
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v32 = ((l.v30 as i64).wrapping_add((l.v28 as i64)));
            return Some(49);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v28 as i64).wrapping_add(l.v27))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(83);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v26 = ((l.v24 as i64) as u64);
            let _ = ((l.v48.wrapping_add(2_i64)), (l.v24 as i64));
            return Some(if ((l.a2 as i64) != 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(71);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = qmemcpy(&[l.v54, l.v48, 24_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(95);
        }
        95 => {
            l.a1 = l.v58;
            return Some(if (((l.v55 as i64).wrapping_add(0_i64)) != 0_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if (((l.v60 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 99 } else { 101 });
        }
        99 => {
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v54.wrapping_add(2_i64)));
            l.v20 = (l.v54 as i128);
            return Some(2);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = ((l.v49.wrapping_add(0_i64)), l.v54);
            let _ = ((l.v49.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.a1, 0_i64, 0_i64]);
            return Some(if ((l.v54.wrapping_add(0_i64)) != 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(103);
        }
        103 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa53cb0 | size=1863B | source=crates/kr-data/src/js.rs:188
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:188 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a53cb0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i128) {
    let mut l = LocalsA53CB0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        n: 0_u64,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i128,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i64,
        v14: 0_i32,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i32,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v51: 0_i32,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v58: 0_i64,
        v59: 0.0_f64,
        v60: 0_i128,
        v8: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a53cb0_part0(&mut l, _pc),
            1 => sub_a53cb0_part1(&mut l, _pc),
            2 => sub_a53cb0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=300 | chunks=8
#[allow(dead_code)]
struct LocalsD5AD97 {
    a1: i64,
    a2: i64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i64,
    v103: i128,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: f64,
    v109: i128,
    v11: i64,
    v110: f64,
    v111: i128,
    v112: i128,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: f64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i32,
    v125: i64,
    v126: i64,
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
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i32,
    v143: i64,
    v144: i32,
    v145: i32,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: u32,
    v167: i32,
    v168: i32,
    v169: u8,
    v17: i64,
    v170: bool,
    v171: u64,
    v172: i8,
    v173: i64,
    v174: bool,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i32,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: u64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: f64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i32,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v223: i64,
    v224: i64,
    v226: i64,
    v228: i64,
    v229: i128,
    v23: i32,
    v230: i128,
    v231: i64,
    v234: i8,
    v235: u128,
    v236: f64,
    v237: i64,
    v238: i32,
    v239: i64,
    v24: i64,
    v240: f32,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: f64,
    v245: f32,
    v246: i64,
    v247: i32,
    v248: i32,
    v249: i32,
    v25: i64,
    v250: i32,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v262: i64,
    v263: u64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i32,
    v268: i8,
    v27: i64,
    v270: i64,
    v271: u64,
    v272: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: u64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i32,
    v290: u64,
    v291: i64,
    v292: i64,
    v293: u64,
    v294: i64,
    v295: i32,
    v296: i8,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i16,
    v302: i32,
    v303: i8,
    v304: i64,
    v305: i8,
    v306: i32,
    v307: i128,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: u64,
    v312: i64,
    v313: i64,
    v314: i32,
    v315: i8,
    v316: i128,
    v317: i64,
    v318: i8,
    v319: i64,
    v32: i64,
    v320: i8,
    v321: i64,
    v322: i8,
    v33: i64,
    v34: i64,
    v35: i32,
    v36: i64,
    v37: i64,
    v38: u32,
    v39: i32,
    v4: i32,
    v40: u32,
    v41: u32,
    v42: u64,
    v43: i64,
    v44: u64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v55: f32,
    v56: f32,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: u64,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: i32,
    v66: u32,
    v67: i64,
    v68: u32,
    v69: u32,
    v7: i64,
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
    v81: i64,
    v83: i64,
    v84: bool,
    v85: u64,
    v86: i64,
    v87: i64,
    v88: i8,
    v89: i8,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    y: i128,
    _ret: i64,
}

// split-helper 1/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part0(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1310d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13147d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13148d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1315470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1315700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1328ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_990ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3077 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3438 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3997 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf677f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf7162 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d442a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d6bba7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dd3c6f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_de8343 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // core::panic::Location *v222;
            // core::panic::Location *v225;
            // core::panic::Location *v227;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = sub_13120b0(&[l.a1]);
            let _ = ((l.a1.wrapping_add(60_i64)), 1_i64);
            l.v4 = ((l.a1.wrapping_add(56_i64)) as i32);
            l.v275 = l.a1;
            l.v5 = (l.a1.wrapping_add(32_i64));
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_d442a0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(104_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, (0_i64.wrapping_add(51_i64)), 0_i64]);
            let _ = sub_1310d10(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, (0_i64.wrapping_add(78_i64)), 0_i64]);
            l.v243 = (l.a2.wrapping_add(1_i64));
            l.v254 = (l.a2.wrapping_add(2_i64));
            let _ = sub_13120b0(&[0_i64]);
            l.v318 = (1_i64 as i8);
            l.v7 = (l.v317.wrapping_add(8_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(14_i64))]);
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            l.v8 = (l.v312.wrapping_add(2_i64));
            let _ = ((l.v235 as i64), (l.v312.wrapping_add(1_i64)));
            let _ = ((l.v298.wrapping_add(0_i64)), (l.v312.wrapping_add(1_i64)));
            let _ = ((l.v298.wrapping_add(1_i64)), (l.v312.wrapping_add(2_i64)));
            let _ = ((l.v298.wrapping_add(2_i64)), 0_i64);
            l.v237 = sub_cf3438(&[0_i64]);
            l.v299 = l.v237;
            l.v300 = 0_i64;
            l.v301 = (0_i64 as i16);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v296 = (1_i64 as i8);
            l.v10 = l.v294;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, (0_i64.wrapping_add(12_i64)), 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v268 = (1_i64 as i8);
            l.v11 = l.v266;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v13 = sub_cf677f(&[0_i64, 0_i64]);
            return Some(if (l.v13 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1315700(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3);
        }
        2 => {
            let _ = sub_1314560(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3);
        }
        3 => {
            return Some(if (l.v8 != 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1314cd0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3450(&[0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        5 => {
            let _ = sub_1314560(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, (0_i64.wrapping_add(31_i64)), 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v304.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v24 = (l.v304.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_1314560(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v30 = sub_cf677f(&[0_i64, 0_i64]);
            return Some(if (l.v30 != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_d6bba7(&[0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        8 => {
            let _ = sub_1314560(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_de8343(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v320 = (1_i64 as i8);
            l.v36 = (l.v319.wrapping_add(8_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(14_i64))]);
            let _ = _mm_storel_ps(&[(l.v244 as i64), 1080452710_i64]);
            l.v245 = (((0.0_f64).to_bits() as i64) as f32);
            l.v282 = (l.v243.wrapping_add(16_i64));
            let _ = (((((l.v308 as u64) >> 8) as u8) as i64), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v38 = (0_i64 as u32);
            let _ = (((l.v229 as i64).wrapping_add(1_i64)), -5512715738173996104_i64);
            let _ = ((l.v229 as i64), 7457406229042322858_i64);
            l.v249 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v249 as i64) == 1_i64) { 10 } else { 11 });
        }
        10 => {
            l.v41 = ((l.v40 as i64) as u32);
            l.v42 = (((l.v40 as i64) & 16777215_i64) as u64);
            return Some(15);
        }
        11 => {
            l.v41 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v43 = (l.v36.wrapping_add(9_i64));
            l.v44 = (((l.v41 as i64) & 16777215_i64) as u64);
            l.v45 = ((l.v43.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v45 as i64) <= (l.v44 as i64)) { 12 } else { 14 });
        }
        12 => {
            return Some(94);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v46 = l.v36;
            l.v47 = ((l.v43.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v44 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = ((l.v47.wrapping_add(16_i64)), l.v308);
            let _ = (l.v47, (l.v307 as i64));
            l.v48 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v48, 0_i64);
            let _ = sub_cea3ff(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v47.wrapping_add(240_i64))]); 0_i64 })]);
            let _ = ((l.v47.wrapping_add(240_i64)), l.v48);
            let _ = ((l.v47.wrapping_add(248_i64)), 0_i64);
            l.v42 = (((l.v41 as i64) & 16777215_i64) as u64);
            l.v36 = l.v46;
            return Some(15);
        }
        15 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            l.v49 = (l.v36.wrapping_add(9_i64));
            l.v50 = ((l.v49.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v50 as i64) > (l.v42 as i64)) { 16 } else { 299 });
        }
        16 => {
            l.v51 = (l.v49.wrapping_add(3080_i64));
            l.v52 = (l.v51.wrapping_add(((2184_i64.wrapping_mul((l.v42 as i64))).wrapping_add(2104_i64))));
            let _ = (0_i64, (l.v51.wrapping_add(((2184_i64.wrapping_mul((l.v42 as i64))).wrapping_add(2112_i64)))));
            l.v274 = (2184_i64.wrapping_mul((l.v42 as i64)));
            let _ = ((l.v51.wrapping_add(((2184_i64.wrapping_mul((l.v42 as i64))).wrapping_add(2104_i64)))), 0_i64);
            return Some(if (l.v52 == 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v52 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(18);
        }
        18 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v251 = l.v52;
            let _ = (0_i64, 0_i64);
            let _ = ({ let _ = ((0_i64.wrapping_add(3_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(if ((((l.v304.wrapping_add(1_i64)) ^ -5512715738173996104_i64) | ((l.v304.wrapping_add(0_i64)) ^ 7457406229042322858_i64)) == 0_i64) { 19 } else { 293 });
        }
        19 => {
            l.v271 = ((l.v42 as i64) as u64);
            l.v248 = (sub_1314490(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) as i32);
            l.v55 = (l.v251 as f32);
            l.v56 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if (l.v251 > ((0.0_f64).to_bits() as i64)) { 20 } else { 21 });
        }
        20 => {
            l.v56 = (({ let _d = (l.v244 as i64); if _d == 0 { 0_i64 } else { ((l.v55 as i64).wrapping_sub((((l.v244 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul(((l.v244 as i64).wrapping_add(1_i64)))))).wrapping_div(_d) } }) as f32);
            return Some(21);
        }
        21 => {
            l.v240 = ((l.v56 as i64) as f32);
            l.v272 = l.v36;
            let _ = ((l.v235 as i64), (l.v55 as i64));
            let _ = sub_13144b0(&[0_i64, 0_i64, (0_i64.wrapping_add(184_i64)), 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (l.v291, ((l.v235 as i64).wrapping_mul((l.v245 as i64))));
            let _ = ((l.v246.wrapping_add(0_i64)), l.v291);
            let _ = ((l.v246.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf7162(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v264 = ((l.v244 as i64).wrapping_add(1_i64));
            l.v265 = 0_i64;
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf7162(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v247 = ((l.v321.wrapping_add(14_i64)) as i32);
            let _ = sub_13120b0(&[0_i64]);
            l.v322 = (1_i64 as i8);
            l.v281 = (l.v321.wrapping_add(8_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(14_i64))]);
            l.v57 = (0_i64 as u64);
            l.v58 = l.v243;
            l.v59 = l.v254;
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 292 });
        }
        23 => {
            return Some(if ((l.v57 as i64) == l.v282) { 24 } else { 26 });
        }
        24 => {
            let _ = sub_13130d0(&[(0_i64.wrapping_add(8_i64))]);
            let _ = sub_cf3407(&[0_i64]);
            l.v36 = l.v272;
            l.v214 = (l.v272.wrapping_add(9_i64));
            l.v215 = (l.v214.wrapping_add(6968_i64));
            let _ = ((l.v214.wrapping_add(6968_i64)), (l.v215.wrapping_add(1_i64)));
            let _ = ((l.v235 as i64), ((l.v214.wrapping_add(6952_i64)).wrapping_add(((0.0_f64).to_bits() as i64))));
            l.v216 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v216, 1_i64);
            let _ = ((l.v216.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v216.wrapping_add(16_i64)), (l.v247 as i64));
            let _ = ((l.v216.wrapping_add(20_i64)), (l.v248 as i64));
            let _ = ((l.v304.wrapping_add(4_i64)), l.v215);
            let _ = ((l.v304.wrapping_add(5_i64)), (l.v235 as i64));
            let _ = ((l.v304.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(2_i64)), l.v216);
            let _ = ((l.v304.wrapping_add(3_i64)), 0_i64);
            let _ = sub_cf3997(&[(0_i64.wrapping_add(5808_i64)), 0_i64]);
            l.v42 = ((l.v271 as i64) as u64);
            return Some(292);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v263 = ((l.v57 as i64) as u64);
            return Some(if ((l.v240 as i64) > ((0.0_f64).to_bits() as i64)) { 27 } else { 28 });
        }
        27 => {
            let _ = ((l.v304.wrapping_add(0_i64)), (l.v240 as i64));
            let _ = ((l.v304.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf7162(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v264 = (l.v240 as i64);
            l.v265 = 0_i64;
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            l.v57 = ((l.v263 as i64) as u64);
            let _ = sub_cf7162(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            let _ = sub_13120b0(&[0_i64]);
            l.v315 = (1_i64 as i8);
            l.v60 = l.v313;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v61 = ((l.v58.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v57 as i64) >= (l.v61 as i64)) { 29 } else { 31 });
        }
        29 => {
            let _ = (0_i64, 0_i64);
            return Some(30);
        }
        30 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            l.v62 = (((l.v58.wrapping_add(8_i64)).wrapping_add((8_i64.wrapping_mul((l.v57 as i64))))) as u64);
            return Some(if ((l.v62 as i64) >= (l.v59.wrapping_add(16_i64))) { 32 } else { 34 });
        }
        32 => {
            return Some(291);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v239 = (l.v59.wrapping_add(8_i64));
            l.v237 = (104_i64.wrapping_mul((l.v62 as i64)));
            let _ = ((l.v235 as i64), (l.v239.wrapping_add(((13_i64.wrapping_mul((l.v62 as i64))).wrapping_add(11_i64)))));
            let _ = sub_a53c60(&[0_i64]);
            l.v264 = l.v304;
            l.v265 = 0_i64;
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v63 = (l.v246.wrapping_add(1_i64));
            let _ = sub_990ca0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            let _ = ((l.v246.wrapping_add(0_i64)), l.v304);
            let _ = ((l.v246.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v280 = l.v310;
            let _ = sub_1328ae0(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1315470(&[0_i64]);
            l.v66 = (0_i64 as u32);
            l.v67 = 0_i64;
            return Some(if ((l.v287.wrapping_add(23_i64)) != 254_i64) { 35 } else { 36 });
        }
        35 => {
            l.v67 = l.v287;
            return Some(36);
        }
        36 => {
            let _ = (((l.v230 as i64).wrapping_add(1_i64)), 7545048147324790161_i64);
            let _ = ((l.v230 as i64), 3764794838308598561_i64);
            l.v250 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            l.v262 = l.v60;
            return Some(if ((l.v250 as i64) == 1_i64) { 37 } else { 38 });
        }
        37 => {
            l.v69 = ((l.v68 as i64) as u32);
            l.v57 = (((l.v68 as i64) & 16777215_i64) as u64);
            return Some(42);
        }
        38 => {
            l.v69 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v70 = (l.v60.wrapping_add(9_i64));
            l.v57 = (((l.v69 as i64) & 16777215_i64) as u64);
            l.v61 = ((l.v70.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v61 as i64) <= (l.v57 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(286);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part1(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pow = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13147d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1315340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3077 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf36ee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d42414 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d520d4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v71 = ((l.v70.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v57 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = qmemcpy(&[l.v71, l.v287, 24_i64]);
            l.v72 = sub_d520d4(&[]);
            l.v73 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v73, 1_i64);
            let _ = ((l.v73.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v73.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v73.wrapping_add(3_i64)), l.v72);
            l.v74 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v74, l.v73);
            let _ = sub_cea3ff(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v71.wrapping_add(240_i64))]); 0_i64 })]);
            let _ = ((l.v71.wrapping_add(240_i64)), l.v74);
            let _ = ((l.v71.wrapping_add(248_i64)), 0_i64);
            return Some(42);
        }
        42 => {
            l.v75 = l.v262;
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            l.v76 = (l.v75.wrapping_add(9_i64));
            l.v61 = ((l.v76.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v61 as i64) <= (l.v57 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(286);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v77 = (l.v76.wrapping_add(3080_i64));
            l.v78 = (2184_i64.wrapping_mul((l.v57 as i64)));
            l.v79 = (l.v77.wrapping_add(((2184_i64.wrapping_mul((l.v57 as i64))).wrapping_add(2104_i64))));
            let _ = (0_i64, (l.v77.wrapping_add(((2184_i64.wrapping_mul((l.v57 as i64))).wrapping_add(2112_i64)))));
            let _ = ((l.v77.wrapping_add(((2184_i64.wrapping_mul((l.v57 as i64))).wrapping_add(2104_i64)))), 0_i64);
            return Some(if (l.v79 == 0_i64) { 46 } else { 47 });
        }
        46 => {
            l.v79 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(47);
        }
        47 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v260 = l.v79;
            l.v81 = l.v79;
            let _ = (0_i64, 0_i64);
            let _ = ({ let _ = ((0_i64.wrapping_add(3_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(if ((((l.v304.wrapping_add(1_i64)) ^ 7545048147324790161_i64) | ((l.v304.wrapping_add(0_i64)) ^ 3764794838308598561_i64)) != 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(284);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v83 = l.v260;
            l.v84 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v84 as i64) != 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v286 = l.v83;
            l.v85 = ((l.v83.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v85 as i64) >= 9223372036854775807_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_172700(&[0_i64]);
            return Some(55);
        }
        55 => {
            let _ = ((l.v83.wrapping_add(2_i64)), ((l.v85 as i64).wrapping_add(1_i64)));
            l.v86 = (l.v83.wrapping_add(3_i64));
            l.v84 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v84 as i64) != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = BUG(&[]);
            return Some(58);
        }
        58 => {
            l.v277 = (2184_i64.wrapping_mul((l.v57 as i64)));
            l.v278 = ((l.v57 as i64) as u64);
            l.v87 = (l.v239.wrapping_add(l.v237));
            let _ = (((l.v83.wrapping_add(2_i64)).wrapping_neg()).wrapping_neg());
            l.v88 = (sub_d42414(&[0_i64]) as i8);
            l.v256 = l.v86;
            l.v89 = ((l.v88 as i64) as i8);
            let _ = ((l.v304.wrapping_add(0_i64)), l.v283);
            let _ = ((l.v304.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v303 = (1_i64 as i8);
            l.v90 = l.v299;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf36ee(&[0_i64, ({ let _ = (0_i64, [(l.v87.wrapping_add(3_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.v87.wrapping_add(4_i64))]); 0_i64 })]);
            l.v276 = l.v90;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1315340(&[0_i64, 0_i64, (if (({ let _ = (0_i64, [((l.v89 as i64) & 1_i64)]); 0_i64 }) == 0_i64) { 1_i64 } else { 0_i64 }), (0_i64.wrapping_add(16_i64)), 0_i64]);
            l.v234 = ((l.v89 as i64) as i8);
            l.v91 = ((l.v290 as i64) as u64);
            return Some(if (((l.v89 as i64) & 1_i64) == 0_i64) { 59 } else { 60 });
        }
        59 => {
            l.v91 = (0_i64 as u64);
            return Some(60);
        }
        60 => {
            l.v92 = l.v289;
            return Some(if (((l.v89 as i64) & 1_i64) == 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v92 = (0_i64.wrapping_add(1_i64));
            return Some(62);
        }
        62 => {
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v296 = (1_i64 as i8);
            l.v93 = l.v294;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v252 = l.v93;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v268 = (1_i64 as i8);
            l.v94 = l.v266;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v239 = l.v87;
            l.v235 = ((l.v87.wrapping_add(12_i64)) as u128);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v246.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v95 = (l.v246.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            l.v279 = l.v95;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v101 = ((l.v235 as i64) as i128);
            l.v257 = l.v94;
            return Some(if ((l.v235 as i64) < ((1000.0_f64).to_bits() as i64)) { 63 } else { 67 });
        }
        63 => {
            return Some(if ((l.v235 as i64) == ((0.0_f64).to_bits() as i64)) { 64 } else { 65 });
        }
        64 => {
            l.v101 = (0_i64 as i128);
            return Some(65);
        }
        65 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v270, l.ptr, 24_i64]);
            return Some(269);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v102 = (l.ptr.wrapping_add(1_i64));
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[({ let _d = ((3.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ({ let _ = (0_i64, [(l.ptr.wrapping_add(2_i64))]); 0_i64 }).wrapping_div(_d) } })]));
            l.y = ((l.v103 as i64) as i128);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[0_i64]);
            return Some(69);
        }
        69 => {
            l.v108 = (pow(&[0_i64, (0_i64.wrapping_add(0_i64))]) as f64);
            let _ = (((l.v109 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v110 = ((_mm_cmpneq_sd(&[(l.y as i64), (l.v109 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v111 as i64).wrapping_add(1_i64)), ((l.v235 as i64).wrapping_add(1_i64)));
            let _ = (((l.v111 as i64).wrapping_add(0_i64)), ({ let _d = (((!(l.v110 as i64)) & 4607182418800017408_i64) | ((l.v108 as i64) & (l.v110 as i64))); if _d == 0 { 0_i64 } else { (l.v235 as i64).wrapping_div(_d) } }));
            l.v112 = ((l.v111 as i64) as i128);
            l.v316 = (_mm_and_pd(&[(l.v111 as i64), 0_i64]) as i128);
            l.v113 = (1_i64 as i8);
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v115 = (0_i64.wrapping_add(2_i64));
            l.v235 = ((l.v111 as i64) as u128);
            return Some(70);
        }
        70 => {
            return Some(if true { 71 } else { 254 });
        }
        71 => {
            l.v237 = (((((l.v237 as i64) >> 32) << 32) | ((l.v114 as u32) as i64)));
            return Some(if (((((l.v112 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 72 } else { 74 });
        }
        72 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v117 = (l.ptr.wrapping_add(0_i64));
            l.v118 = (l.ptr.wrapping_add(1_i64));
            l.v119 = (l.ptr.wrapping_add(2_i64));
            return Some(206);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = ((l.v231.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v231.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(if (((l.v112 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (((l.v112 as i64).wrapping_add(0_i64)), (l.v235 as i64));
            l.v120 = (l.v231.wrapping_add(1_i64));
            let _ = ((l.v231.wrapping_add(1_i64)), 45_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            l.v121 = (0_i64.wrapping_add(1_i64));
            return Some(77);
        }
        76 => {
            l.v120 = 1_i64;
            l.v121 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v116 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v112 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 78 } else { 89 });
        }
        78 => {
            return Some(if ((l.v231.wrapping_add(0_i64)) == l.v121) { 79 } else { 80 });
        }
        79 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v120 = (l.v231.wrapping_add(1_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part2(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a52df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.v121.wrapping_add(l.v120)), 48_i64);
            l.v122 = (l.v121.wrapping_add(1_i64));
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v121.wrapping_add(1_i64)));
            return Some(if (((l.v113 as i64) & 1_i64) != 0_i64) { 81 } else { 86 });
        }
        81 => {
            return Some(if ((l.v231.wrapping_add(0_i64)) == l.v122) { 82 } else { 83 });
        }
        82 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(83);
        }
        83 => {
            l.v123 = (l.v231.wrapping_add(1_i64));
            let _ = (((l.v231.wrapping_add(1_i64)).wrapping_add((l.v121.wrapping_add(1_i64)))), 46_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v121.wrapping_add(2_i64)));
            return Some(if ((l.v231.wrapping_add(0_i64)) == (l.v121.wrapping_add(2_i64))) { 84 } else { 85 });
        }
        84 => {
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v123 = (l.v231.wrapping_add(1_i64));
            return Some(85);
        }
        85 => {
            let _ = ((l.v121.wrapping_add((l.v123.wrapping_add(2_i64)))), 48_i64);
            l.v119 = (l.v121.wrapping_add(3_i64));
            return Some(87);
        }
        86 => {
            l.v119 = (l.v121.wrapping_add(1_i64));
            return Some(87);
        }
        87 => {
            l.v117 = (l.v231.wrapping_add(0_i64));
            l.v118 = (l.v231.wrapping_add(1_i64));
            return Some(206);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = sub_a52df0(&[(0_i64.wrapping_add(0_i64))]);
            l.v236 = (l.ptr as f64);
            l.v124 = (0_i64 as i32);
            l.v255 = (l.ptr.wrapping_add(1_i64));
            l.v125 = sub_a53430(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            l.v126 = (l.ptr.wrapping_add(1_i64));
            l.v127 = (l.ptr.wrapping_add(2_i64));
            l.v253 = (l.ptr.wrapping_add(1_i64));
            l.v242 = (((((l.v242 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v259 = (l.ptr.wrapping_add(0_i64));
            return Some(if (0_i64 != 0_i64) { 90 } else { 96 });
        }
        90 => {
            return Some(if (l.v115 > (l.ptr.wrapping_add(2_i64))) { 91 } else { 92 });
        }
        91 => {
            let _ = sub_172550(&[0_i64, 0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(92);
        }
        92 => {
            l.v128 = malloc(&[0_i64]);
            return Some(if (l.v128 == 0_i64) { 93 } else { 95 });
        }
        93 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(94);
        }
        94 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(95);
        }
        95 => {
            l.v129 = l.v126;
            l.v130 = l.v128;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v131 = l.v130;
            l.v238 = (0_i64 as i32);
            l.v127 = l.v115;
            return Some(97);
        }
        96 => {
            l.v124 = (l.v124 as i64).wrapping_sub(1_i64) as i32;
            l.v125 = (((((l.v125 as i64) >> 8) << 8) | (((if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v238 = (l.v125 as i32);
            l.v131 = (l.ptr.wrapping_add(1_i64));
            return Some(97);
        }
        97 => {
            l.v258 = l.v131;
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            l.v132 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v132 = 0_i64;
            return Some(99);
        }
        99 => {
            l.v133 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 100 } else { 101 });
        }
        100 => {
            l.v133 = 1_i64;
            return Some(101);
        }
        101 => {
            return Some(if (((l.v124 as i64) < -6_i64) || ((l.v124 as i64) >= l.v115)) { 102 } else { 135 });
        }
        102 => {
            return Some(if (l.v132 <= 1_i64) { 103 } else { 107 });
        }
        103 => {
            return Some(if (l.v132 != (0_i64.wrapping_add(1_i64))) { 104 } else { 106 });
        }
        104 => {
            let _ = (0_i64, 0_i64);
            l.v226 = (0_i64.wrapping_add(1_i64));
            l.v223 = l.v133;
            l.v224 = 0_i64;
            return Some(150);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(111);
        }
        107 => {
            return Some(if ((l.v133.wrapping_add(1_i64)) <= -65_i64) { 108 } else { 110 });
        }
        108 => {
            let _ = (0_i64, 0_i64);
            l.v226 = (0_i64.wrapping_add(1_i64));
            return Some(149);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if ((l.v231.wrapping_add(0_i64)) == l.v121) { 112 } else { 113 });
        }
        112 => {
            l.v175 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v175;
            l.v120 = (l.v231.wrapping_add(1_i64));
            l.v121 = (l.v231.wrapping_add(2_i64));
            return Some(113);
        }
        113 => {
            let _ = ((l.v121.wrapping_add(l.v120)), l.v133);
            l.v135 = (l.v121.wrapping_add(1_i64));
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v121.wrapping_add(1_i64)));
            l.v136 = (l.v231.wrapping_add(0_i64));
            return Some(if (((l.v113 as i64) & 1_i64) != 0_i64) { 114 } else { 127 });
        }
        114 => {
            return Some(if ((l.v231.wrapping_add(0_i64)) == l.v135) { 115 } else { 116 });
        }
        115 => {
            l.v177 = l.v133;
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v177;
            return Some(116);
        }
        116 => {
            l.v137 = (l.v121.wrapping_add(2_i64));
            l.v138 = (l.v231.wrapping_add(1_i64));
            let _ = (((l.v231.wrapping_add(1_i64)).wrapping_add((l.v121.wrapping_add(1_i64)))), 46_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v121.wrapping_add(2_i64)));
            return Some(if ((l.v132 >= 2_i64) && ((l.v133.wrapping_add(1_i64)) < -64_i64)) { 117 } else { 119 });
        }
        117 => {
            let _ = (0_i64, 0_i64);
            l.v150 = (1_i64 as u64);
            l.v228 = l.v133;
            return Some(118);
        }
        118 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(119);
        }
        119 => {
            l.v139 = (l.v132.wrapping_sub(1_i64));
            l.v136 = (l.v231.wrapping_add(0_i64));
            return Some(if (l.v139 > ((l.v231.wrapping_add(0_i64)).wrapping_sub(l.v137))) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part3(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v178 = l.v133;
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v178;
            l.v137 = (l.v231.wrapping_add(2_i64));
            l.v136 = (l.v231.wrapping_add(0_i64));
            l.v138 = (l.v231.wrapping_add(1_i64));
            return Some(121);
        }
        121 => {
            let _ = memcpy(&[(0_i64.wrapping_add(l.v137)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v133.wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(126);
        }
        122 => {
            return Some(if (l.v139 != 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(121);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v135 = (l.v137.wrapping_add(l.v139));
            let _ = ((l.v231.wrapping_add(2_i64)), l.v135);
            return Some(127);
        }
        127 => {
            return Some(if (l.v136 == l.v135) { 128 } else { 129 });
        }
        128 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(129);
        }
        129 => {
            l.v140 = (l.v231.wrapping_add(1_i64));
            let _ = (((l.v231.wrapping_add(1_i64)).wrapping_add(l.v135)), 101_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v135.wrapping_add(1_i64)));
            return Some(if ((l.v231.wrapping_add(0_i64)) == (l.v135.wrapping_add(1_i64))) { 130 } else { 131 });
        }
        130 => {
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v231.wrapping_add(1_i64));
            return Some(131);
        }
        131 => {
            let _ = ((l.v135.wrapping_add((l.v140.wrapping_add(1_i64)))), ((2_i64.wrapping_mul((if ((l.v124 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(43_i64)));
            l.v141 = (l.v135.wrapping_add(2_i64));
            l.v142 = (((l.v124 as i64).wrapping_neg()) as i32);
            return Some(if ((l.v124 as i64) > 0_i64) { 132 } else { 133 });
        }
        132 => {
            l.v142 = ((l.v124 as i64) as i32);
            return Some(133);
        }
        133 => {
            let _ = ((l.v231.wrapping_add(2_i64)), l.v141);
            let _ = ((((l.v270.wrapping_add(0_i64)) as u32) as i64), (l.v142 as i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v270);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v119 = (l.v231.wrapping_add(2_i64));
            return Some(199);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if ((l.v124 as i64) == (l.v115.wrapping_sub(1_i64))) { 136 } else { 144 });
        }
        136 => {
            return Some(if (l.v132 > ((l.v231.wrapping_add(0_i64)).wrapping_sub(l.v121))) { 137 } else { 140 });
        }
        137 => {
            l.v176 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v176;
            l.v120 = (l.v231.wrapping_add(1_i64));
            l.v121 = (l.v231.wrapping_add(2_i64));
            return Some(138);
        }
        138 => {
            l.v134 = (l.v121.wrapping_add(l.v120));
            return Some(190);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(if (l.v132 != 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(138);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(196);
        }
        144 => {
            return Some(if ((l.v124 as i64) >= 0_i64) { 145 } else { 179 });
        }
        145 => {
            l.v226 = ((l.v124 as i64).wrapping_add(1_i64));
            return Some(if (l.v132 <= l.v226) { 146 } else { 152 });
        }
        146 => {
            return Some(if (l.v132 != l.v226) { 147 } else { 151 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = (0_i64, 0_i64);
            return Some(149);
        }
        149 => {
            l.v223 = l.v133;
            l.v224 = l.v132;
            return Some(150);
        }
        150 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(151);
        }
        151 => {
            return Some(156);
        }
        152 => {
            return Some(if ((l.v226.wrapping_add(l.v133)) <= -65_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(148);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v147 = (l.v231.wrapping_add(0_i64));
            l.v241 = ((l.v124 as i64).wrapping_add(1_i64));
            return Some(if (((l.v231.wrapping_add(0_i64)).wrapping_sub(l.v121)) < l.v226) { 157 } else { 158 });
        }
        157 => {
            l.v179 = ((l.v124 as i64).wrapping_add(1_i64));
            l.v180 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v226 = l.v241;
            l.v133 = l.v180;
            l.v121 = (l.v231.wrapping_add(2_i64));
            l.v147 = (l.v231.wrapping_add(0_i64));
            l.v120 = (l.v231.wrapping_add(1_i64));
            return Some(158);
        }
        158 => {
            l.v148 = l.v133;
            let _ = memcpy(&[(0_i64.wrapping_add(l.v120)), 0_i64, 0_i64]);
            l.v150 = (l.v241 as u64);
            l.v151 = (l.v121.wrapping_add(l.v241));
            let _ = ((l.v231.wrapping_add(2_i64)), l.v151);
            return Some(if (l.v147 == l.v151) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v150 = (l.v241 as u64);
            l.v120 = (l.v231.wrapping_add(1_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part4(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v152 = (l.v151.wrapping_add(1_i64));
            let _ = ((l.v151.wrapping_add(l.v120)), 46_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), (l.v151.wrapping_add(1_i64)));
            l.v153 = l.v148;
            l.v154 = (l.v132.wrapping_add(((l.v150 as i64).wrapping_neg())));
            return Some(if (l.v132 <= (l.v150 as i64)) { 161 } else { 166 });
        }
        161 => {
            return Some(if (l.v132 != (l.v150 as i64)) { 162 } else { 165 });
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = (0_i64, 0_i64);
            l.v228 = l.v148;
            return Some(118);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(170);
        }
        166 => {
            return Some(if ((l.v148.wrapping_add((l.v150 as i64))) <= -65_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(163);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(if (l.v154 > ((l.v231.wrapping_add(0_i64)).wrapping_sub(l.v152))) { 171 } else { 173 });
        }
        171 => {
            let _ = sub_19a930(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(((l.v150 as i64).wrapping_neg()))), 0_i64, 0_i64, 0_i64]);
            l.v150 = (l.v241 as u64);
            l.v153 = l.v148;
            l.v152 = (l.v231.wrapping_add(2_i64));
            return Some(172);
        }
        172 => {
            let _ = memcpy(&[(0_i64.wrapping_add((l.v231.wrapping_add(1_i64)))), (0_i64.wrapping_add((l.v150 as i64))), 0_i64]);
            return Some(177);
        }
        173 => {
            return Some(if (l.v132 != (l.v150 as i64)) { 174 } else { 176 });
        }
        174 => {
            return Some(172);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v119 = (l.v152.wrapping_add(l.v154));
            return Some(198);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if (((l.v231.wrapping_add(0_i64)).wrapping_sub(l.v121)) <= (0_i64.wrapping_add(1_i64))) { 180 } else { 181 });
        }
        180 => {
            l.v181 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v181;
            l.v120 = (l.v231.wrapping_add(1_i64));
            l.v121 = (l.v231.wrapping_add(2_i64));
            return Some(181);
        }
        181 => {
            let _ = ((l.v121.wrapping_add(l.v120)), 11824_i64);
            l.v121 = (l.v121 as i64).wrapping_add(2_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), l.v121);
            l.v143 = (l.v231.wrapping_add(0_i64));
            return Some(if ((l.v124 as i64) != -1_i64) { 182 } else { 187 });
        }
        182 => {
            l.v144 = (1_i64 as i32);
            return Some(183);
        }
        183 => {
            return Some(if (l.v121 == l.v143) { 184 } else { 185 });
        }
        184 => {
            l.v146 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v146;
            l.v143 = (l.v231.wrapping_add(0_i64));
            return Some(185);
        }
        185 => {
            let _ = (((l.v231.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64);
            let _ = ((l.v231.wrapping_add(2_i64)), l.v121);
            l.v145 = ((0_i64 ^ (l.v124 as i64)) as i32);
            return Some(if ((l.v145 as i64) != -1_i64) { 183 } else { 186 });
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if (l.v132 > (l.v143.wrapping_sub(l.v121))) { 188 } else { 192 });
        }
        188 => {
            l.v182 = l.v133;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v133 = l.v182;
            l.v121 = (l.v231.wrapping_add(2_i64));
            return Some(189);
        }
        189 => {
            l.v134 = (l.v121.wrapping_add((l.v231.wrapping_add(1_i64))));
            return Some(190);
        }
        190 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(197);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if (l.v132 != 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(189);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v119 = (l.v121.wrapping_add(l.v132));
            return Some(198);
        }
        198 => {
            let _ = ((l.v231.wrapping_add(2_i64)), l.v119);
            return Some(199);
        }
        199 => {
            l.v117 = (l.v231.wrapping_add(0_i64));
            l.v118 = (l.v231.wrapping_add(1_i64));
            return Some(if ((l.v238 as i64) == 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part5(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = free(&[0_i64]);
            return Some(201);
        }
        201 => {
            return Some(if (((if (l.v259 != 0_i64) { 1_i64 } else { 0_i64 }) & l.v242) != 0_i64) { 202 } else { 203 });
        }
        202 => {
            let _ = free(&[0_i64]);
            return Some(203);
        }
        203 => {
            return Some(if ((l.v236 as i64) != ((0.0_f64).to_bits() as i64)) { 204 } else { 205 });
        }
        204 => {
            let _ = free(&[0_i64]);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = (((l.v160 as i64).wrapping_add(0_i64)), sub_a33850(&[0_i64, 0_i64, 0_i64]));
            l.v236 = (((l.v160 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v117 != 0_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = free(&[0_i64]);
            l.v160 = ((l.v236 as i64) as i128);
            return Some(208);
        }
        208 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v114 = (((((l.v114 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v107 = (l.ptr.wrapping_add(0_i64));
            l.v161 = (l.ptr.wrapping_add(1_i64));
            l.v162 = (l.ptr.wrapping_add(2_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v162 != 0_i64) { 209 } else { 242 });
        }
        209 => {
            l.v163 = (l.v162.wrapping_add(l.v161));
            l.v164 = 1_i64;
            l.v165 = 0_i64;
            l.v114 = l.v161;
            l.v106 = 2_i64;
            l.v112 = ((l.v235 as i64) as i128);
            return Some(210);
        }
        210 => {
            l.v166 = (l.v114 as u32);
            return Some(if (((l.v166 as i64) & 128_i64) != 0_i64) { 211 } else { 218 });
        }
        211 => {
            l.v167 = (((l.v166 as i64) & 31_i64) as i32);
            l.v105 = ((l.v114.wrapping_add(1_i64)) & 63_i64);
            return Some(if ((l.v166 as i64) <= 223_i64) { 212 } else { 213 });
        }
        212 => {
            l.v114 = (l.v114 as i64).wrapping_add(2_i64);
            l.v166 = ((l.v105 | ((l.v167 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(217);
        }
        213 => {
            l.v105 = (l.v105.wrapping_shl((6_i64 as u32)));
            l.v168 = ((l.v105 | ((l.v114.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v166 as i64) < 240_i64) { 214 } else { 215 });
        }
        214 => {
            l.v114 = (l.v114 as i64).wrapping_add(3_i64);
            l.v166 = ((((l.v167 as i64).wrapping_shl((12_i64 as u32))) | (l.v168 as i64)) as u32);
            return Some(216);
        }
        215 => {
            l.v169 = ((l.v114.wrapping_add(3_i64)) as u8);
            l.v114 = (l.v114 as i64).wrapping_add(4_i64);
            l.v166 = (((((l.v167 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v168 as i64).wrapping_shl((6_i64 as u32))) | ((l.v169 as i64) & 63_i64))) as u32);
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(219);
        }
        218 => {
            l.v114 = (l.v114 as i64).wrapping_add(1_i64) as i64;
            return Some(219);
        }
        219 => {
            l.v104 = (if (((l.v166 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 });
            return Some(if ((l.v166 as i64) >= 65_i64) { 220 } else { 221 });
        }
        220 => {
            l.v104 = (if ((l.v166 as i64) < 91_i64) { 1_i64 } else { 0_i64 });
            return Some(221);
        }
        221 => {
            l.v170 = ((if ((l.v166 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v166 as i64) < 97_i64) { 222 } else { 223 });
        }
        222 => {
            l.v170 = (l.v104 != 0_i64);
            return Some(223);
        }
        223 => {
            return Some(if (((l.v166 as i64) == 32_i64) || ((l.v170 as i64) != 0_i64)) { 224 } else { 240 });
        }
        224 => {
            l.v171 = (1_i64 as u64);
            return Some(if ((l.v166 as i64) >= 128_i64) { 225 } else { 228 });
        }
        225 => {
            l.v171 = (2_i64 as u64);
            return Some(if ((l.v166 as i64) >= 2048_i64) { 226 } else { 227 });
        }
        226 => {
            l.v171 = ((4_i64.wrapping_sub((if ((l.v166 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.v171 as i64) > ((l.ptr.wrapping_add(0_i64)).wrapping_sub(l.v165))) { 229 } else { 230 });
        }
        229 => {
            l.v242 = l.v107;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v107 = l.v242;
            l.v112 = ((l.v235 as i64) as i128);
            l.v106 = 2_i64;
            l.v164 = (l.ptr.wrapping_add(1_i64));
            return Some(230);
        }
        230 => {
            return Some(if ((l.v166 as i64) >= 128_i64) { 231 } else { 238 });
        }
        231 => {
            l.v172 = ((((l.v166 as i64) & 63_i64) | 128_i64) as i8);
            l.v104 = ((l.v166 as i64).wrapping_shr((6_i64 as u32)));
            return Some(if ((l.v166 as i64) >= 2048_i64) { 232 } else { 236 });
        }
        232 => {
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | ((((l.v104 & 63_i64) | 128_i64) as u8) as i64)));
            l.v105 = ((l.v166 as i64).wrapping_shr((12_i64 as u32)));
            return Some(if ((l.v166 as i64) > 65535_i64) { 233 } else { 234 });
        }
        233 => {
            l.v105 = (((((l.v105 as i64) >> 8) << 8) | ((((l.v105 & 63_i64) | 128_i64) as u8) as i64)));
            let _ = ((l.v165.wrapping_add(l.v164)), (((l.v166 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(1_i64)))), l.v105);
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(2_i64)))), l.v104);
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(3_i64)))), (l.v172 as i64));
            return Some(235);
        }
        234 => {
            l.v105 = (((((l.v105 as i64) >> 8) << 8) | (((l.v105 | 224_i64) as u8) as i64)));
            let _ = ((l.v165.wrapping_add(l.v164)), l.v105);
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(1_i64)))), l.v104);
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(2_i64)))), (l.v172 as i64));
            return Some(235);
        }
        235 => {
            return Some(237);
        }
        236 => {
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | (((l.v104 | 192_i64) as u8) as i64)));
            let _ = ((l.v165.wrapping_add(l.v164)), l.v104);
            let _ = ((l.v165.wrapping_add((l.v164.wrapping_add(1_i64)))), (l.v172 as i64));
            return Some(237);
        }
        237 => {
            return Some(239);
        }
        238 => {
            let _ = ((l.v165.wrapping_add(l.v164)), (l.v166 as i64));
            return Some(239);
        }
        239 => {
            l.v165 = (l.v165 as i64).wrapping_add((l.v171 as i64));
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v165);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part6(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1314c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53cb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3077 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dd3c6f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (l.v114 != l.v163) { 210 } else { 241 });
        }
        241 => {
            l.v173 = (l.ptr.wrapping_add(1_i64));
            l.v174 = ((if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(243);
        }
        242 => {
            l.v174 = (1_i64 != 0_i64);
            l.v165 = 0_i64;
            l.v173 = (0_i64.wrapping_add(1_i64));
            l.v112 = ((l.v235 as i64) as i128);
            return Some(243);
        }
        243 => {
            return Some(if (l.v107 != 0_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[0_i64]);
            l.v112 = ((l.v235 as i64) as i128);
            return Some(245);
        }
        245 => {
            return Some(if (l.v165 < 3_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(254);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if (!((l.v174 as i64) != 0_i64)) { 249 } else { 250 });
        }
        249 => {
            let _ = free(&[0_i64]);
            l.v112 = ((l.v235 as i64) as i128);
            return Some(250);
        }
        250 => {
            l.v113 = (0_i64 as i8);
            l.v115 = (0_i64.wrapping_add(1_i64));
            l.v114 = (((((l.v114 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if ((l.v237 & 1_i64) != 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(257);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(70);
        }
        254 => {
            return Some(if (!((l.v174 as i64) != 0_i64)) { 255 } else { 256 });
        }
        255 => {
            let _ = free(&[0_i64]);
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if (sub_1fa2670(&[0_i64, 0_i64]) == ((0.0_f64).to_bits() as i64)) { 258 } else { 259 });
        }
        258 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v231, l.ptr, 0_i64]);
            return Some(260);
        }
        259 => {
            let _ = sub_a53cb0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(260);
        }
        260 => {
            l.v188 = (0_i64 as u64);
            return Some(if (((l.y as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 261 } else { 262 });
        }
        261 => {
            l.v188 = (((l.y as i64).wrapping_add(0_i64)) as u64);
            return Some(262);
        }
        262 => {
            return Some(if (((l.y as i64).wrapping_add(0_i64)) > ((1.844674407370955e19_f64).to_bits() as i64)) { 263 } else { 264 });
        }
        263 => {
            l.v188 = (-1_i64 as u64);
            return Some(264);
        }
        264 => {
            l.v189 = 0_i64;
            l.v190 = 9_i64;
            return Some(if ((l.v188 as i64) <= 4_i64) { 265 } else { 266 });
        }
        265 => {
            l.v191 = (16_i64.wrapping_mul((l.v188 as i64)));
            l.v189 = (0_i64.wrapping_add(l.v191));
            l.v190 = (0_i64.wrapping_add((l.v191.wrapping_add(8_i64))));
            return Some(266);
        }
        266 => {
            let _ = ((l.v297.wrapping_add(0_i64)), l.v189);
            let _ = ((l.v297.wrapping_add(1_i64)), l.v190);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v231);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v297);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v231.wrapping_add(0_i64)) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            l.v192 = l.v279;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v193 = ((l.v239.wrapping_add(1_i64)) as f64);
            return Some(if ((l.v193 as i64) == ((0.0_f64).to_bits() as i64)) { 270 } else { 271 });
        }
        270 => {
            l.v193 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(271);
        }
        271 => {
            return Some(if ((l.v239 & 1_i64) == 0_i64) { 272 } else { 273 });
        }
        272 => {
            l.v193 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(273);
        }
        273 => {
            let _ = ((l.v235 as i64), (l.v193 as i64));
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v246.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v194 = (l.v246.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            return Some(if (((l.v234 as i64) & 1_i64) != 0_i64) { 274 } else { 276 });
        }
        274 => {
            l.v200 = l.v252;
            let _ = sub_1314560(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(283);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v201 = l.v256;
            l.v84 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v200 = l.v252;
            return Some(if ((l.v84 as i64) != 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(57);
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1314c60(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1314360(&[0_i64]);
            l.v202 = ((l.v304.wrapping_add(4_i64)).wrapping_add(9_i64));
            l.v44 = (((l.v304.wrapping_add(7_i64)) & 16777215_i64) as u64);
            l.v45 = ((l.v202.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v45 as i64) <= (l.v44 as i64)) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xd5ad97 | source=crates/kr-data/src/js.rs:235 | blocks=280..300
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_d5ad97_part7(l: &mut LocalsD5AD97, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1310d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1319e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf36ee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfb9fe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cff665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d5de0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dd3c6f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(94);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v203 = ((l.v202.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v44 as i64))).wrapping_add(2016_i64))));
            l.v204 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v204, 1_i64);
            let _ = ((l.v204.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v204.wrapping_add(2_i64)), l.v201);
            let _ = ((((l.v246.wrapping_add(0_i64)) as u8) as i64), 42_i64);
            let _ = ((l.v246.wrapping_add(1_i64)), l.v204);
            let _ = ((l.v246.wrapping_add(2_i64)), 0_i64);
            let _ = sub_cfb9fe(&[0_i64]);
            let _ = qmemcpy(&[l.v246, l.v304, 0_i64]);
            let _ = sub_1310d10(&[0_i64]);
            return Some(283);
        }
        283 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v268 = (1_i64 as i8);
            l.v205 = l.v266;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v206 = l.v239;
            let _ = ((l.v235 as i64), (l.v239.wrapping_add(6_i64)));
            l.v237 = (l.v239.wrapping_add(7_i64));
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v246.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v207 = (l.v246.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v231.wrapping_add(0_i64)), l.v291);
            let _ = ((l.v231.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf36ee(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf36ee(&[0_i64, ({ let _ = (0_i64, [(l.v206.wrapping_add(9_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.v206.wrapping_add(10_i64))]); 0_i64 })]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v246.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v208 = (l.v246.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            l.v209 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v209, 1_i64);
            let _ = ((l.v209.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v304.wrapping_add(28_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(29_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v304.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(14_i64)), 0_i64);
            l.v306 = (0_i64 as i32);
            let _ = ((l.v304.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(30_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(31_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(18_i64)), l.v209);
            let _ = ((l.v304.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(20_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(22_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v304.wrapping_add(33_i64)), 0_i64);
            l.v305 = (-2_i64 as i8);
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            l.v210 = l.v292;
            let _ = sub_1319e80(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cff665(&[0_i64]);
            let _ = sub_d5de0a(&[0_i64]);
            l.v75 = l.v262;
            l.v57 = ((l.v278 as i64) as u64);
            l.v78 = l.v277;
            let _ = (0_i64, 0_i64);
            return Some(284);
        }
        284 => {
            let _ = sub_13130d0(&[0_i64]);
            l.v212 = (l.v75.wrapping_add(9_i64));
            l.v61 = ((l.v212.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v61 as i64) <= (l.v57 as i64)) { 285 } else { 288 });
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = (0_i64, 0_i64);
            return Some(30);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v213 = (l.v212.wrapping_add(3080_i64));
            let _ = sub_cea3ff(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v213.wrapping_add((l.v78.wrapping_add(2104_i64))))]); 0_i64 })]);
            let _ = ((l.v213.wrapping_add((l.v78.wrapping_add(2104_i64)))), l.v260);
            let _ = ((l.v213.wrapping_add((l.v78.wrapping_add(2112_i64)))), 0_i64);
            l.v59 = l.v254;
            l.v57 = ((l.v263 as i64) as u64);
            return Some(if (((l.v250 as i64) & 1_i64) != 0_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(290);
        }
        290 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v60 = l.v313;
            l.v58 = l.v243;
            return Some(291);
        }
        291 => {
            l.v57 = (l.v57 as i64).wrapping_add(1_i64) as u64;
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            return Some(22);
        }
        292 => {
            return Some(293);
        }
        293 => {
            let _ = sub_13130d0(&[0_i64]);
            l.v217 = (l.v36.wrapping_add(9_i64));
            l.v50 = ((l.v217.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v50 as i64) > (l.v42 as i64)) { 294 } else { 298 });
        }
        294 => {
            l.v218 = (l.v217.wrapping_add(3080_i64));
            l.v219 = l.v274;
            let _ = sub_cea3ff(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v218.wrapping_add((l.v274.wrapping_add(2104_i64))))]); 0_i64 })]);
            let _ = ((l.v218.wrapping_add((l.v219.wrapping_add(2104_i64)))), l.v251);
            let _ = ((l.v218.wrapping_add((l.v219.wrapping_add(2112_i64)))), 0_i64);
            return Some(if (((l.v249 as i64) & 1_i64) != 0_i64) { 295 } else { 296 });
        }
        295 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(296);
        }
        296 => {
            let _ = sub_13130d0(&[(0_i64.wrapping_add(8_i64))]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[(0_i64.wrapping_add(8_i64))]);
            let _ = sub_cf3407(&[0_i64]);
            l.v220 = l.v275;
            let _ = sub_13130d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v275.wrapping_add(32_i64))]); 0_i64 })]);
            l._ret = sub_cf3407(&[0_i64]);
            return None;
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd5ad97 | size=9219B | source=crates/kr-data/src/js.rs:235
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_d5ad97(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsD5AD97 {
        a1,
        a2,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0.0_f64,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0.0_f64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0.0_f64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i32,
        v125: 0_i64,
        v126: 0_i64,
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
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i32,
        v143: 0_i64,
        v144: 0_i32,
        v145: 0_i32,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u32,
        v167: 0_i32,
        v168: 0_i32,
        v169: 0_u8,
        v17: 0_i64,
        v170: false,
        v171: 0_u64,
        v172: 0_i8,
        v173: 0_i64,
        v174: false,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i32,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_u64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0.0_f64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i32,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v226: 0_i64,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0_i32,
        v230: 0_i128,
        v231: 0_i64,
        v234: 0_i8,
        v235: 0_u128,
        v236: 0.0_f64,
        v237: 0_i64,
        v238: 0_i32,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0.0_f32,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0.0_f64,
        v245: 0.0_f32,
        v246: 0_i64,
        v247: 0_i32,
        v248: 0_i32,
        v249: 0_i32,
        v25: 0_i64,
        v250: 0_i32,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v262: 0_i64,
        v263: 0_u64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i32,
        v268: 0_i8,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_u64,
        v272: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_u64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i32,
        v290: 0_u64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_i64,
        v295: 0_i32,
        v296: 0_i8,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i16,
        v302: 0_i32,
        v303: 0_i8,
        v304: 0_i64,
        v305: 0_i8,
        v306: 0_i32,
        v307: 0_i128,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i32,
        v315: 0_i8,
        v316: 0_i128,
        v317: 0_i64,
        v318: 0_i8,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i8,
        v321: 0_i64,
        v322: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u32,
        v39: 0_i32,
        v4: 0_i32,
        v40: 0_u32,
        v41: 0_u32,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v55: 0.0_f32,
        v56: 0.0_f32,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_u32,
        v67: 0_i64,
        v68: 0_u32,
        v69: 0_u32,
        v7: 0_i64,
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
        v81: 0_i64,
        v83: 0_i64,
        v84: false,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i8,
        v89: 0_i8,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        y: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d5ad97_part0(&mut l, _pc),
            1 => sub_d5ad97_part1(&mut l, _pc),
            2 => sub_d5ad97_part2(&mut l, _pc),
            3 => sub_d5ad97_part3(&mut l, _pc),
            4 => sub_d5ad97_part4(&mut l, _pc),
            5 => sub_d5ad97_part5(&mut l, _pc),
            6 => sub_d5ad97_part6(&mut l, _pc),
            7 => sub_d5ad97_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa33850 | size=1130B | source=crates/kr-data/src/js.rs:274
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:274 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a33850(mut a1: i64, mut a2: i64, mut a3: f64) -> f64 {
    let sub_1726a0 = |start: usize, end: usize| -> ! {
        panic!("byte index not char boundary: {start}..{end}");
    };
    let sub_35b2c0 = |slice: &[u8]| -> (u8, f64) {
        match core::str::from_utf8(slice).ok().and_then(|s| s.parse::<f64>().ok()) {
            Some(v) => (0, v),
            None => (1, f64::NAN),
        }
    };
    let ws_byte_table_low = |lo: u8| -> bool {
        matches!(lo, 0x09..=0x0D | 0x20 | 0x85 | 0xA0)
    };
    let ws_byte_table_20 = |lo: u8| -> bool {
        matches!(lo, 0x00..=0x0A | 0x28 | 0x29 | 0x2F | 0x5F)
    };

    if a1 == 0 || a2 <= 0 {
        return f64::NAN;
    }
    let bytes = unsafe { core::slice::from_raw_parts(a1 as *const u8, a2 as usize) };
    let mut v5: usize = 0;
    while v5 < bytes.len() {
        let b = bytes[v5] as u32;
        let (cp, step) = if (b & 0x80) == 0 {
            (b, 1usize)
        } else if b <= 0xDF && v5 + 1 < bytes.len() {
            (((b & 0x1F) << 6) | ((bytes[v5 + 1] & 0x3F) as u32), 2usize)
        } else if b < 0xF0 && v5 + 2 < bytes.len() {
            (((b & 0x0F) << 12) | (((bytes[v5 + 1] & 0x3F) as u32) << 6) | ((bytes[v5 + 2] & 0x3F) as u32), 3usize)
        } else if v5 + 3 < bytes.len() {
            (((b & 7) << 18) | (((bytes[v5 + 1] & 0x3F) as u32) << 12) | (((bytes[v5 + 2] & 0x3F) as u32) << 6) | ((bytes[v5 + 3] & 0x3F) as u32), 4usize)
        } else {
            break;
        };
        let is_ws = if cp.wrapping_sub(9) < 5 || cp == 32 || cp == 65279 {
            true
        } else if cp < 0x85 {
            false
        } else {
            let hi = cp >> 8;
            if hi <= 0x1F {
                if hi == 0 {
                    ws_byte_table_low(cp as u8)
                } else if hi == 22 {
                    cp == 5760
                } else {
                    false
                }
            } else if hi == 32 {
                ws_byte_table_20(cp as u8)
            } else if hi == 48 {
                cp == 12288
            } else {
                false
            }
        };
        if !is_ws {
            break;
        }
        v5 += step;
    }

    let v3 = &bytes[v5..];
    let v15 = v3.len();
    if v15 == 0 {
        return f64::NAN;
    }
    let mut v4: usize = 0;
    if v3[0] == 43 || v3[0] == 45 {
        v4 = 1;
        if v15 >= 2 && (v3[1] as i8) <= -65 {
            sub_1726a0(1, v15);
        }
    }
    if v15 - v4 >= 8 {
        let mut inf_buf = [0u8; 8];
        inf_buf.copy_from_slice(&v3[v4..v4 + 8]);
        if u64::from_le_bytes(inf_buf) == 0x7974696E69666E49u64 {
            return if v3[0] == 45 { f64::NEG_INFINITY } else { f64::INFINITY };
        }
    }
    if v15 <= v4 {
        return f64::NAN;
    }
    let mut v17 = v4;
    let mut v19 = v15;
    while v17 < v15 {
        let v18 = v3[v17];
        if v18.wrapping_sub(48) > 9 {
            if v18 == 46 {
                let mut v20 = v17 + 1;
                while v20 < v15 && v3[v20].wrapping_sub(48) <= 9 {
                    v20 += 1;
                }
                if v17 <= v4 && v20 <= v17 + 1 {
                    return f64::NAN;
                }
                v17 = v20;
            } else if v17 <= v4 {
                return f64::NAN;
            }
            if v17 < v15 && (v3[v17] | 0x20) == 0x65 {
                let mut v21 = v17 + 1;
                if v21 < v15 && (v3[v21] == 45 || v3[v21] == 43) {
                    v21 = v17 + 2;
                }
                if v21 < v15 {
                    let mut v23 = v21;
                    while v23 < v15 && v3[v23].wrapping_sub(48) <= 9 {
                        v23 += 1;
                    }
                    if v23 > v21 {
                        v17 = v23;
                    }
                }
            }
            if v17 < v15 && (v3[v17] as i8) <= -65 {
                sub_1726a0(0, v17);
            }
            v19 = v17;
            break;
        }
        v17 += 1;
    }

    let mut v26 = v19;
    let mut v27: usize = 0;
    while v26 != 0 {
        let cur_end = v26;
        let b = v3[v26 - 1] as i8;
        if b >= 0 {
            v26 -= 1;
            if b != 46 {
                v27 = cur_end;
                break;
            }
        } else {
            while v26 > 0 && (v3[v26 - 1] as i8) <= -65 {
                v26 -= 1;
            }
            if v26 > 0 {
                v26 -= 1;
            }
        }
    }
    let (err0, val0) = sub_35b2c0(&v3[..v27]);
    if err0 == 0 {
        return val0;
    }
    if v19 < v15 && (v3[v19] as i8) <= -65 {
        sub_1726a0(0, v19);
    }
    let (err1, val1) = sub_35b2c0(&v3[..v19]);
    if (err1 & 1) != 0 { f64::NAN } else { val1 }
}

#[cfg(test)]
mod tests_a33850 {
    use super::sub_a33850;

    #[test]
    fn test_a33850_parses_js_floats() {
        let parse = |s: &str| sub_a33850(s.as_ptr() as i64, s.len() as i64, 0.0);
        assert_eq!(parse("  42.5px"), 42.5);
        assert_eq!(parse("-3.25e2"), -325.0);
        assert_eq!(parse("	+Infinity"), f64::INFINITY);
        assert_eq!(parse("-Infinity"), f64::NEG_INFINITY);
        assert_eq!(parse(".5"), 0.5);
        assert!(parse("abc").is_nan());
        assert!(parse("").is_nan());
    }
}

// evidence=ida-playable | addr=0xa518d0 | size=662B | source=crates/kr-data/src/js.rs:484
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:484 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a518d0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: i64, mut a9: i64, mut a10: i64) -> i64 {
    let memcpy = |dest: *mut u8, src: *const u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::copy_nonoverlapping(src, dest, n); }
        }
    };
    let sub_1726a0 = |start: usize, end: usize| -> ! { panic!("byte index not char boundary: {start}..{end}") };
    let sub_19a930 = |vec_ptr: *mut u64, len: usize, add: usize, elem_size: usize, align: usize| {
        unsafe {
            let cap = vec_ptr.read_unaligned() as usize;
            let ptr = vec_ptr.add(1).read_unaligned() as *mut u8;
            let new_cap = len.saturating_add(add).max(cap.saturating_mul(2)).max(8);
            let layout = std::alloc::Layout::from_size_align(new_cap * elem_size, align).expect("invalid layout");
            let new_ptr = if cap == 0 || ptr.is_null() {
                std::alloc::alloc(layout)
            } else {
                let old_layout = std::alloc::Layout::from_size_align(cap * elem_size, align).expect("invalid layout");
                std::alloc::realloc(ptr, old_layout, new_cap * elem_size)
            };
            if new_ptr.is_null() {
                panic!("allocation failed");
            }
            vec_ptr.write_unaligned(new_cap as u64);
            vec_ptr.add(1).write_unaligned(new_ptr as u64);
        }
    };

    let v27 = a1 as *mut u64;
    let repl_ptr = a2 as *const u8;
    let a3_len = a3 as usize;
    let a4_ptr = a4 as *const u8;
    let a5_len = a5 as usize;
    let v30 = a6 as *const u8;
    let a8_len = a7.to_bits() as usize;
    let a9_ptr = a9 as *const u8;
    let a10_len = a10 as usize;

    let mut v24: usize = 0;
    if a3_len != 0 {
        let mut cursor: usize = 0;
        let repl = unsafe { core::slice::from_raw_parts(repl_ptr, a3_len) };
        let mut v22: usize = 0;
        'outer: loop {
            let mut v12 = cursor + 1;
            let v14: usize;
            let v16: usize;
            let v17: *const u8;
            loop {
                if v12 < a3_len && repl[v12 - 1] == 36 {
                    let v15 = repl[v12] as u32;
                    if v15 > 0x26 {
                        if v15 == 39 {
                            v14 = v12 - 1;
                            v16 = a10_len;
                            v17 = a9_ptr;
                            break;
                        }
                        if v15 == 96 {
                            v14 = v12 - 1;
                            v16 = a8_len;
                            v17 = v30;
                            break;
                        }
                    } else if v15 == 36 {
                        v14 = v12 - 1;
                        v16 = 1;
                        v17 = b"$".as_ptr();
                        break;
                    } else if v15 == 38 {
                        v14 = v12 - 1;
                        v16 = a5_len;
                        v17 = a4_ptr;
                        break;
                    }
                }
                if v12 >= a3_len {
                    v22 = cursor;
                    break 'outer;
                }
                v12 += 1;
            }
            let v18 = v14 - cursor;
            if v14 < cursor || (cursor != 0 && (repl[cursor] as i8) <= -65) {
                sub_1726a0(cursor, v14);
            }
            let mut v19 = unsafe { v27.read_unaligned() as usize };
            let mut v20 = unsafe { v27.add(2).read_unaligned() as usize };
            if v18 > v19 - v20 {
                sub_19a930(v27, v20, v18, 1, 1);
                v19 = unsafe { v27.read_unaligned() as usize };
                v20 = unsafe { v27.add(2).read_unaligned() as usize };
            }
            if v14 != cursor {
                let dst = unsafe { (v27.add(1).read_unaligned() as *mut u8).add(v20) };
                memcpy(dst, unsafe { repl_ptr.add(cursor) }, v18);
            }
            let v21 = v18 + v20;
            unsafe { v27.add(2).write_unaligned(v21 as u64); }
            if v16 > v19 - v21 {
                sub_19a930(v27, v21, v16, 1, 1);
            }
            let cur_len = unsafe { v27.add(2).read_unaligned() as usize };
            if v16 != 0 {
                let dst = unsafe { (v27.add(1).read_unaligned() as *mut u8).add(cur_len) };
                memcpy(dst, v17, v16);
            }
            unsafe { v27.add(2).write_unaligned((v16 + cur_len) as u64); }
            v22 = v14 + 2;
            cursor = v22;
            if cursor >= a3_len {
                break;
            }
        }
        if v22 != 0 {
            if v22 < a3_len {
                if (repl[v22] as i8) < -64 {
                    sub_1726a0(v22, a3_len);
                }
                v24 = v22;
            } else {
                if v22 != a3_len {
                    sub_1726a0(v22, a3_len);
                }
                v24 = a3_len;
            }
        }
    }
    let mut v25 = unsafe { v27.add(2).read_unaligned() as usize };
    let cap = unsafe { v27.read_unaligned() as usize };
    let rem = a3_len - v24;
    if rem > cap - v25 {
        sub_19a930(v27, v25, rem, 1, 1);
        v25 = unsafe { v27.add(2).read_unaligned() as usize };
    }
    if a3_len != v24 {
        let dst = unsafe { (v27.add(1).read_unaligned() as *mut u8).add(v25) };
        memcpy(dst, unsafe { repl_ptr.add(v24) }, rem);
    }
    unsafe { v27.add(2).write_unaligned((rem + v25) as u64); }
    let _res = v27.wrapping_add(2);
    (rem + v25) as i64
}

#[cfg(test)]
mod tests_a518d0 {
    use super::sub_a518d0;

    #[test]
    fn test_a518d0_expands_js_replace_tokens() {
        let mut buf: Vec<u8> = Vec::with_capacity(64);
        let mut triple: [u64; 3] = [buf.capacity() as u64, buf.as_mut_ptr() as u64, 0];
        core::mem::forget(buf);
        let repl = b"$$-[$&]-[$`]-[$']";
        let m = b"MID";
        let pre = b"PRE";
        let suf = b"SUF";
        sub_a518d0(
            triple.as_mut_ptr() as i64,
            repl.as_ptr() as i64,
            repl.len() as u64,
            m.as_ptr() as i64,
            m.len() as i64,
            pre.as_ptr() as i64,
            f64::from_bits(pre.len() as u64),
            0,
            suf.as_ptr() as i64,
            suf.len() as i64,
        );
        let s = unsafe { String::from_raw_parts(triple[1] as *mut u8, triple[2] as usize, triple[0] as usize) };
        assert_eq!(s, "$-[MID]-[PRE]-[SUF]");
    }
}

// evidence=ida-playable | addr=0xa515f0 | size=729B | source=crates/kr-data/src/js.rs:500
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:500 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a515f0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64) -> i64 {
    let malloc = |size: usize| -> *mut u8 {
        if size == 0 {
            return 1usize as *mut u8;
        }
        let layout = std::alloc::Layout::from_size_align(size, 1).expect("invalid layout");
        unsafe { std::alloc::alloc(layout) }
    };
    let memcpy = |dest: *mut u8, src: *const u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::copy_nonoverlapping(src, dest, n); }
        }
    };
    let sub_16c9a0 = || -> ! { panic!("capacity overflow") };
    let sub_16c973 = |align: usize, size: usize| -> ! { panic!("allocation failed (align={align}, size={size})") };
    let sub_1726a0 = |start: usize, end: usize| -> ! { panic!("byte index not char boundary: {start}..{end}") };
    let sub_19a930 = |vec_ptr: *mut u64, len: usize, add: usize, elem_size: usize, align: usize| {
        unsafe {
            let cap = vec_ptr.read_unaligned() as usize;
            let ptr = vec_ptr.add(1).read_unaligned() as *mut u8;
            let new_cap = len.saturating_add(add).max(cap.saturating_mul(2)).max(8);
            let layout = std::alloc::Layout::from_size_align(new_cap * elem_size, align).expect("invalid layout");
            let new_ptr = if cap == 0 || ptr.is_null() {
                std::alloc::alloc(layout)
            } else {
                let old_layout = std::alloc::Layout::from_size_align(cap * elem_size, align).expect("invalid layout");
                std::alloc::realloc(ptr, old_layout, new_cap * elem_size)
            };
            if new_ptr.is_null() {
                sub_16c973(align, new_cap);
            }
            vec_ptr.write_unaligned(new_cap as u64);
            vec_ptr.add(1).write_unaligned(new_ptr as u64);
        }
    };
    let sub_351dc0 = |hay: &[u8], needle: &[u8]| -> Option<usize> {
        if needle.is_empty() {
            Some(0)
        } else {
            hay.windows(needle.len()).position(|w| w == needle)
        }
    };
    let sub_4b67e0 = |found: Option<usize>| -> (i32, usize) {
        match found {
            Some(pos) => (1, pos),
            None => (0, 0),
        }
    };

    let out = a1 as *mut u8;
    let hay_ptr = a2 as *const u8;
    let hay_len = a3 as usize;
    let needle_ptr = a4 as *const u8;
    let needle_len = a5 as usize;
    let repl_ptr = a6 as usize as i64;
    let repl_len = a7 as usize;

    let hay = if hay_len > 0 && !hay_ptr.is_null() {
        unsafe { core::slice::from_raw_parts(hay_ptr, hay_len) }
    } else {
        &[]
    };
    let needle = if needle_len > 0 && !needle_ptr.is_null() {
        unsafe { core::slice::from_raw_parts(needle_ptr, needle_len) }
    } else {
        &[]
    };
    let (v35, v36) = sub_4b67e0(sub_351dc0(hay, needle));
    if v35 != 1 {
        unsafe {
            (out as *mut i64).write_unaligned(-1);
            (out.add(8) as *mut u64).write_unaligned(hay_ptr as u64);
            (out.add(16) as *mut u64).write_unaligned(hay_len as u64);
        }
        return a1;
    }
    let v18 = hay_len.checked_add(repl_len).unwrap_or_else(|| sub_16c9a0());
    if (v18 as isize) < 0 {
        sub_16c9a0();
    }
    let v20 = if v18 != 0 {
        let p = malloc(v18);
        if p.is_null() {
            sub_16c973(1, v18);
        }
        p
    } else {
        1usize as *mut u8
    };
    let mut v33: [u64; 3] = [v18 as u64, v20 as u64, 0];
    let v19 = v36;
    if v19 != 0 {
        if v19 >= hay_len {
            if v19 != hay_len {
                sub_1726a0(0, v19);
            }
        } else if (hay[v19] as i8) < -64 {
            sub_1726a0(0, v19);
        }
        if v19 > v18 {
            sub_19a930(v33.as_mut_ptr(), 0, v19, 1, 1);
            let v24 = v33[2] as usize;
            memcpy(unsafe { (v33[1] as *mut u8).add(v24) }, hay_ptr, v19);
            v33[2] = (v19 + v24) as u64;
        } else {
            memcpy(v20, hay_ptr, v19);
            v33[2] = v19 as u64;
        }
        if v19 < hay_len && (hay[v19] as i8) <= -65 {
            sub_1726a0(0, v19);
        }
    }
    let after = needle_len + v19;
    let v25 = if after == 0 {
        sub_a518d0(v33.as_mut_ptr() as i64, repl_ptr, repl_len as u64, needle_ptr as i64, needle_len as i64, hay_ptr as i64, f64::from_bits(v19 as u64), 0, hay_ptr as i64, hay_len as i64);
        hay_len
    } else if hay_len <= after {
        if hay_len == after {
            sub_a518d0(v33.as_mut_ptr() as i64, repl_ptr, repl_len as u64, needle_ptr as i64, needle_len as i64, hay_ptr as i64, f64::from_bits(v19 as u64), 0, unsafe { hay_ptr.add(hay_len) } as i64, 0);
            0
        } else {
            sub_1726a0(after, hay_len);
        }
    } else {
        if (hay[after] as i8) <= -65 {
            sub_1726a0(after, hay_len);
        }
        sub_a518d0(v33.as_mut_ptr() as i64, repl_ptr, repl_len as u64, needle_ptr as i64, needle_len as i64, hay_ptr as i64, f64::from_bits(v19 as u64), 0, unsafe { hay_ptr.add(after) } as i64, (hay_len - after) as i64);
        hay_len - after
    };
    let mut v28 = v33[2] as usize;
    if v25 > (v33[0] as usize) - v28 {
        sub_19a930(v33.as_mut_ptr(), v28, v25, 1, 1);
        v28 = v33[2] as usize;
    }
    if hay_len != after {
        memcpy(unsafe { (v33[1] as *mut u8).add(v28) }, unsafe { hay_ptr.add(after) }, v25);
    }
    v33[2] = (v28 + v25) as u64;
    unsafe {
        (out as *mut u64).write_unaligned(v33[0]);
        (out.add(8) as *mut u64).write_unaligned(v33[1]);
        (out.add(16) as *mut u64).write_unaligned(v33[2]);
    }
    a1
}

#[cfg(test)]
mod tests_a515f0 {
    use super::sub_a515f0;

    #[test]
    fn test_a515f0_replaces_first_occurrence() {
        let hay = b"foo bar foo";
        let needle = b"bar";
        let repl = b"[$&]";
        let mut out = [0u64; 3];
        let ret = sub_a515f0(
            out.as_mut_ptr() as i64,
            hay.as_ptr() as i64,
            hay.len() as u64,
            needle.as_ptr() as i64,
            needle.len() as i64,
            repl.as_ptr() as i64,
            repl.len() as i64,
        );
        assert_eq!(ret, out.as_mut_ptr() as i64);
        let s = unsafe { String::from_raw_parts(out[1] as *mut u8, out[2] as usize, out[0] as usize) };
        assert_eq!(s, "foo [bar] foo");
    }
}

// split-locals | addr=0xa52770 | source=crates/kr-data/src/js.rs:580 | blocks=135 | chunks=4
#[allow(dead_code)]
struct LocalsA52770 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    result: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: u32,
    v20: i64,
    v21: i32,
    v22: bool,
    v23: bool,
    v24: i32,
    v25: i32,
    v26: i32,
    v27: i64,
    v28: i64,
    v29: u32,
    v30: i32,
    v31: i32,
    v32: i32,
    v33: u64,
    v34: u64,
    v35: i64,
    v36: u64,
    v37: i8,
    v38: u32,
    v39: i8,
    v4: i64,
    v40: u32,
    v41: i64,
    v42: u64,
    v43: i8,
    v44: i8,
    v45: u32,
    v46: u64,
    v47: i8,
    v48: u32,
    v49: i8,
    v5: u64,
    v50: i8,
    v51: i64,
    v52: i64,
    v54: f64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: bool,
    v60: i32,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xa52770 | source=crates/kr-data/src/js.rs:580 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a52770_part0(l: &mut LocalsA52770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a52df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a3;
            l.v5 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { l.a3.wrapping_div(_d) } }) as u64);
            l.v6 = ((if ((l.v4.wrapping_add((l.v5 as i64))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = (l.v4.wrapping_add((l.v5 as i64)));
            return Some(if (l.v7 < 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v8 = l.a2;
            l.v9 = l.a1;
            return Some(if ((l.v6 as i64) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            l.v14 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        4 => {
            l.v12 = l.v4;
            l.v13 = l.v7;
            l.v14 = malloc(&[0_i64]);
            return Some(if (l.v14 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            l.v54 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            l._ret = sub_a52df0(&[0_i64]);
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v7 = l.v13;
            l.v4 = l.v12;
            l.v8 = l.a2;
            l.v9 = l.a1;
            return Some(8);
        }
        8 => {
            l.v55 = l.v7;
            l.v56 = l.v14;
            l.v57 = 0_i64;
            return Some(if (l.v4 != 0_i64) { 9 } else { 132 });
        }
        9 => {
            l.v15 = 0_i64;
            l.v16 = (0_i64 as u64);
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 84 });
        }
        11 => {
            l.v18 = (l.v8.wrapping_add((l.v16 as i64)));
            l.v19 = ((l.v8.wrapping_add((l.v16 as i64))) as u32);
            return Some(if (((l.v19 as i64).wrapping_sub(48_i64)) > 9_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(84);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v20 = (l.v16 as i64);
            return Some(if ((l.v16 as i64) < l.v4) { 15 } else { 22 });
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (((l.v20.wrapping_add(l.v8)).wrapping_sub(48_i64)) <= 9_i64) { 17 } else { 21 });
        }
        17 => {
            return Some(if (l.v4 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            l.v20 = l.v4;
            return Some(21);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(16);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if (((l.v16 as i64) > l.v20) || ((l.v20 > l.v4) || ((((l.v19 as i64) < -64_i64) && ((l.v16 as i64) != 0_i64)) || ((l.v20 != l.v4) && ((l.v20.wrapping_add(l.v8)) <= -65_i64))))) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(24);
        }
        24 => {
            return Some(if ((l.v16 as i64) == 0_i64) { 25 } else { 72 });
        }
        25 => {
            l.v60 = (0_i64 as i32);
            return Some(if (l.v20 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(80);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v64 = (l.v20.wrapping_add(l.v8));
            l.v27 = 0_i64;
            return Some(30);
        }
        30 => {
            return Some(if (2_i64 != 0_i64) { 31 } else { 70 });
        }
        31 => {
            l.v29 = (l.v18 as u32);
            return Some(if (((l.v29 as i64) & 128_i64) != 0_i64) { 32 } else { 39 });
        }
        32 => {
            l.v30 = (((l.v29 as i64) & 31_i64) as i32);
            l.v31 = (((l.v18.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v29 as i64) <= 223_i64) { 33 } else { 34 });
        }
        33 => {
            l.v61 = (l.v18.wrapping_add(2_i64));
            l.v29 = (((l.v31 as i64) | ((l.v30 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(38);
        }
        34 => {
            l.v32 = ((((l.v31 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v29 as i64) < 240_i64) { 35 } else { 36 });
        }
        35 => {
            l.v61 = (l.v18.wrapping_add(3_i64));
            l.v29 = ((((l.v30 as i64).wrapping_shl((12_i64 as u32))) | (l.v32 as i64)) as u32);
            return Some(37);
        }
        36 => {
            l.v61 = (l.v18.wrapping_add(4_i64));
            l.v29 = (((((l.v29 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v32 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(40);
        }
        39 => {
            l.v61 = (l.v18.wrapping_add(1_i64));
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xa52770 | source=crates/kr-data/src/js.rs:580 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a52770_part1(l: &mut LocalsA52770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v33 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v20.wrapping_sub((l.v27.wrapping_add((l.v16 as i64))))).wrapping_rem(_d) } }) as u64);
            return Some(if (((l.v27 != 0_i64) && ((l.v33 as i64) == 0_i64)) || (({ let _ = ({ l.v34 = ((l.v27 | (l.v33 as i64)) as u64); (l.v34 as i64) }); (l.v20 != (l.v27.wrapping_add((l.v16 as i64)))) }) && (((l.v60 as i64) & (if ((l.v34 as i64) == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64))) { 41 } else { 44 });
        }
        41 => {
            return Some(if (l.v55 == l.v15) { 42 } else { 43 });
        }
        42 => {
            l.v58 = ((l.v16 as i64) as u64);
            l.v62 = l.v4;
            l.v41 = l.v8;
            l.v59 = l.v9;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = ((l.v58 as i64) as u64);
            l.v9 = l.v59;
            l.v8 = l.v41;
            l.v4 = l.v62;
            return Some(43);
        }
        43 => {
            let _ = ((l.v56.wrapping_add(0_i64)), 44_i64);
            l.v57 = l.v15;
            return Some(44);
        }
        44 => {
            l.v35 = l.v15;
            l.v36 = (1_i64 as u64);
            return Some(if ((l.v29 as i64) >= 128_i64) { 45 } else { 48 });
        }
        45 => {
            l.v36 = (2_i64 as u64);
            return Some(if ((l.v29 as i64) >= 2048_i64) { 46 } else { 47 });
        }
        46 => {
            l.v36 = ((4_i64.wrapping_sub((if ((l.v29 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.v36 as i64) > (l.v55.wrapping_sub(l.v35))) { 49 } else { 53 });
        }
        49 => {
            l.v58 = ((l.v16 as i64) as u64);
            l.v62 = l.v4;
            l.v63 = l.v8;
            l.v59 = l.v9;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = ((l.v58 as i64) as u64);
            l.v9 = l.v59;
            l.v8 = l.v63;
            l.v4 = l.v62;
            l.v14 = l.v56;
            return Some(if ((l.v29 as i64) >= 128_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(55);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(68);
        }
        53 => {
            l.v14 = l.v56;
            return Some(if ((l.v29 as i64) >= 128_i64) { 54 } else { 67 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v37 = ((((l.v29 as i64) & 63_i64) | 128_i64) as i8);
            l.v38 = (((l.v29 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v29 as i64) >= 2048_i64) { 56 } else { 60 });
        }
        56 => {
            l.v39 = ((((l.v38 as i64) & 63_i64) | 128_i64) as i8);
            l.v40 = (((l.v29 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v29 as i64) > 65535_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = ((l.v14.wrapping_add(l.v35)), (((l.v29 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(1_i64)))), (((l.v40 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(2_i64)))), (l.v39 as i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(3_i64)))), (l.v37 as i64));
            return Some(59);
        }
        58 => {
            let _ = ((l.v14.wrapping_add(l.v35)), ((l.v40 as i64) | 224_i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(1_i64)))), (l.v39 as i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(2_i64)))), (l.v37 as i64));
            return Some(59);
        }
        59 => {
            return Some(61);
        }
        60 => {
            let _ = ((l.v14.wrapping_add(l.v35)), ((l.v38 as i64) | 192_i64));
            let _ = ((l.v14.wrapping_add((l.v35.wrapping_add(1_i64)))), (l.v37 as i64));
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v28 = (l.v27.wrapping_sub(l.v18));
            l.v18 = l.v61;
            l.v27 = (l.v61.wrapping_add(l.v28));
            l.v15 = (l.v35.wrapping_add((l.v36 as i64)));
            l.v57 = l.v15;
            return Some(if (l.v61 == l.v64) { 63 } else { 65 });
        }
        63 => {
            l.v16 = (l.v20 as u64);
            return Some(80);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(30);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(70);
        }
        69 => {
            return Some(30);
        }
        70 => {
            let _ = ((l.v14.wrapping_add(l.v35)), (l.v29 as i64));
            return Some(62);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v21 = ((l.v18.wrapping_sub(1_i64)) as i32);
            l.v22 = ((if (((l.v21 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) >= 65_i64) { 73 } else { 74 });
        }
        73 => {
            l.v22 = ((if ((l.v21 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(74);
        }
        74 => {
            l.v23 = ((if ((l.v21 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) < 97_i64) { 75 } else { 76 });
        }
        75 => {
            l.v23 = ((l.v22 as i64) != 0_i64);
            return Some(76);
        }
        76 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | (((if (((l.v23 as i64) != 0_i64) || ((l.v21 as i64) == 95_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v60 = ((l.v21 as i64) as i32);
            return Some(if ((l.v16 as i64) != l.v20) { 77 } else { 79 });
        }
        77 => {
            return Some(29);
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

// split-helper 3/4 | addr=0xa52770 | source=crates/kr-data/src/js.rs:580 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a52770_part2(l: &mut LocalsA52770, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v16 as i64) >= l.v4) { 81 } else { 83 });
        }
        81 => {
            return Some(133);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(10);
        }
        84 => {
            return Some(if (((l.v19 as i64) < -64_i64) && ((l.v16 as i64) != 0_i64)) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            return Some(if (((l.v19 as i64) & 128_i64) != 0_i64) { 87 } else { 127 });
        }
        87 => {
            l.v24 = (((l.v19 as i64) & 31_i64) as i32);
            l.v25 = (((l.v18.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v19 as i64) <= 223_i64) { 88 } else { 92 });
        }
        88 => {
            l.v19 = (((l.v25 as i64) | ((l.v24 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(if ((l.v19 as i64) >= 128_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(99);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(126);
        }
        92 => {
            l.v26 = ((((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v19 as i64) < 240_i64) { 93 } else { 97 });
        }
        93 => {
            l.v19 = ((((l.v24 as i64).wrapping_shl((12_i64 as u32))) | (l.v26 as i64)) as u32);
            return Some(if ((l.v19 as i64) >= 128_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(99);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(125);
        }
        97 => {
            l.v19 = (((((l.v19 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v26 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(if ((l.v19 as i64) >= 128_i64) { 98 } else { 124 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if ((l.v19 as i64) >= 2048_i64) { 100 } else { 101 });
        }
        100 => {
            l.v42 = ((4_i64.wrapping_sub((if ((l.v19 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(102);
        }
        101 => {
            l.v42 = (2_i64 as u64);
            return Some(102);
        }
        102 => {
            l.v43 = (0_i64 as i8);
            return Some(if ((l.v42 as i64) > (l.v55.wrapping_sub(l.v15))) { 103 } else { 118 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v58 = ((l.v16 as i64) as u64);
            l.v51 = l.v4;
            l.v52 = l.v8;
            l.v59 = l.v9;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v16 = ((l.v58 as i64) as u64);
            l.v9 = l.v59;
            l.v8 = l.v52;
            l.v4 = l.v51;
            l.v14 = l.v56;
            return Some(if ((l.v43 as i64) == 0_i64) { 105 } else { 114 });
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v44 = ((((l.v19 as i64) & 63_i64) | 128_i64) as i8);
            l.v45 = (((l.v19 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v19 as i64) >= 2048_i64) { 107 } else { 111 });
        }
        107 => {
            l.v46 = ((l.v16 as i64) as u64);
            l.v47 = ((((l.v45 as i64) & 63_i64) | 128_i64) as i8);
            l.v48 = (((l.v19 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v19 as i64) > 65535_i64) { 108 } else { 109 });
        }
        108 => {
            l.v50 = ((((l.v48 as i64) & 63_i64) | 128_i64) as i8);
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(3_i64)))), (l.v44 as i64));
            l.v17 = 4_i64;
            l.v49 = ((((l.v19 as i64).wrapping_shr((18_i64 as u32))) | 240_i64) as i8);
            l.v44 = ((l.v47 as i64) as i8);
            return Some(110);
        }
        109 => {
            l.v49 = (((l.v48 as i64) | 224_i64) as i8);
            l.v17 = 3_i64;
            l.v50 = ((l.v47 as i64) as i8);
            return Some(110);
        }
        110 => {
            let _ = ((l.v14.wrapping_add(l.v15)), (l.v49 as i64));
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(1_i64)))), (l.v50 as i64));
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(2_i64)))), (l.v44 as i64));
            l.v16 = ((l.v46 as i64) as u64);
            return Some(112);
        }
        111 => {
            let _ = ((l.v14.wrapping_add(l.v15)), ((l.v45 as i64) | 192_i64));
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(1_i64)))), (l.v44 as i64));
            l.v17 = 2_i64;
            return Some(112);
        }
        112 => {
            return Some(116);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = ((l.v14.wrapping_add(l.v15)), (l.v19 as i64));
            l.v17 = 1_i64;
            return Some(116);
        }
        116 => {
            l.v15 = (l.v15 as i64).wrapping_add((l.v42 as i64));
            l.v57 = l.v15;
            l.v16 = ((l.v16 as i64).wrapping_add(l.v17) as u64);
            return Some(80);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(if ((l.v43 as i64) == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xa52770 | source=crates/kr-data/src/js.rs:580 | blocks=120..135
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a52770_part3(l: &mut LocalsA52770, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(106);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(115);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v42 = (1_i64 as u64);
            l.v43 = (1_i64 as i8);
            return Some(if (l.v55 == l.v15) { 128 } else { 130 });
        }
        128 => {
            return Some(104);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(119);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = ((l.v9.wrapping_add(2_i64)), l.v57);
            let _ = (l.v9, l.v55);
            l.result = l.v56;
            let _ = ((l.v9.wrapping_add(1_i64)), l.v56);
            l._ret = l.result;
            return None;
        }
        134 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa52770 | size=1653B | source=crates/kr-data/src/js.rs:580
// attributed_module=kr_data::js | attr_crate=kr-data | attr_source=crates/kr-data/src/js.rs:580 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a52770(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) -> i64 {
    let mut l = LocalsA52770 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u32,
        v20: 0_i64,
        v21: 0_i32,
        v22: false,
        v23: false,
        v24: 0_i32,
        v25: 0_i32,
        v26: 0_i32,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u32,
        v30: 0_i32,
        v31: 0_i32,
        v32: 0_i32,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i8,
        v38: 0_u32,
        v39: 0_i8,
        v4: 0_i64,
        v40: 0_u32,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i8,
        v44: 0_i8,
        v45: 0_u32,
        v46: 0_u64,
        v47: 0_i8,
        v48: 0_u32,
        v49: 0_i8,
        v5: 0_u64,
        v50: 0_i8,
        v51: 0_i64,
        v52: 0_i64,
        v54: 0.0_f64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: false,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a52770_part0(&mut l, _pc),
            1 => sub_a52770_part1(&mut l, _pc),
            2 => sub_a52770_part2(&mut l, _pc),
            3 => sub_a52770_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa07f50 | size=106B | source=crates/kr-data/src/js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a07f50(a1: *mut usize, mut a2: *const core::ffi::c_void, a3: usize) -> *mut core::ffi::c_void {
    extern "C" {
        fn memcpy(
            dst: *mut core::ffi::c_void,
            src: *const core::ffi::c_void,
            n: usize,
        ) -> *mut core::ffi::c_void;
        fn realloc(ptr: *mut core::ffi::c_void, size: usize) -> *mut core::ffi::c_void;
    }

    let sub_19a930 = |vec_hdr: *mut usize, len: usize, additional: usize, _align: usize, elem_size: usize| {
        let cur_cap = *vec_hdr;
        let needed = len.checked_add(additional).expect("capacity overflow");
        let new_cap = cur_cap.saturating_mul(2).max(needed).max(8);
        let cur_ptr = if cur_cap == 0 {
            core::ptr::null_mut()
        } else {
            *vec_hdr.add(1) as *mut core::ffi::c_void
        };
        let new_ptr = realloc(cur_ptr, new_cap * elem_size);
        if new_ptr.is_null() {
            panic!("allocation failed");
        }
        *vec_hdr = new_cap;
        *vec_hdr.add(1) = new_ptr as usize;
    };

    let mut v5: usize = *a1.add(2);
    let mut result: *mut core::ffi::c_void = (*a1 - v5) as *mut core::ffi::c_void;
    if a3 > result as usize {
        let v7 = a2;
        sub_19a930(a1, *a1.add(2), a3, 1, 1);
        a2 = v7;
        v5 = *a1.add(2);
    } else if a3 == 0 {
        *a1.add(2) = a3 + v5;
        return result;
    }
    result = memcpy((*a1.add(1) + v5) as *mut core::ffi::c_void, a2, a3);
    *a1.add(2) = a3 + v5;
    result
}

// evidence=ida-playable | addr=0xa52df0 | size=1590B | source=crates/kr-data/src/js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a52df0(mut a1: i64, mut a2: f64) {
    let out = a1 as *mut u8;
    let formatted = format!("{a2}");
    let bytes = formatted.as_bytes();
    let (int_slice, frac_slice) = match bytes.iter().position(|&b| b == 46) {
        Some(dot) => (&bytes[..dot], &bytes[dot + 1..]),
        None => (bytes, &[][..]),
    };
    let int_len = int_slice.len();
    let mut digits = Vec::<u8>::with_capacity(int_len + frac_slice.len());
    digits.extend_from_slice(int_slice);
    digits.extend_from_slice(frac_slice);

    let leading_zeros = digits.iter().take_while(|&&b| b == 48).count();
    let (final_bytes, exp): (Vec<u8>, i32) = if leading_zeros == digits.len() {
        (vec![48u8], 1)
    } else {
        let mut trimmed = digits[leading_zeros..].to_vec();
        let exp = (int_len as isize - leading_zeros as isize) as i32;
        while trimmed.len() >= 2 && trimmed[trimmed.len() - 1] == 48 {
            trimmed.pop();
        }
        (trimmed, exp)
    };
    let mut b = final_bytes;
    let ptr = b.as_mut_ptr();
    let len = b.len();
    let cap = b.capacity();
    core::mem::forget(b);
    if !out.is_null() {
        unsafe {
            let w = out as *mut u64;
            w.write_unaligned(cap as u64);
            w.add(1).write_unaligned(ptr as u64);
            w.add(2).write_unaligned(len as u64);
            (out.add(24) as *mut i32).write_unaligned(exp);
        }
    }
}

#[cfg(test)]
mod tests_a52df0 {
    use super::sub_a52df0;

    #[test]
    fn test_a52df0_splits_digits_and_exponent() {
        let split = |v: f64| -> (String, i32) {
            let mut out = [0u8; 32];
            sub_a52df0(out.as_mut_ptr() as i64, v);
            unsafe {
                let w = out.as_ptr() as *const u64;
                let s = String::from_raw_parts(w.add(1).read_unaligned() as *mut u8, w.add(2).read_unaligned() as usize, w.read_unaligned() as usize);
                let exp = (out.as_ptr().add(24) as *const i32).read_unaligned();
                (s, exp)
            }
        };
        assert_eq!(split(0.0), ("0".to_string(), 1));
        assert_eq!(split(123.45), ("12345".to_string(), 3));
        assert_eq!(split(0.0056), ("56".to_string(), -2));
    }
}

// evidence=ida-playable | addr=0xa53430 | size=584B | source=crates/kr-data/src/js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a53430(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u32) {
    let malloc = |size: usize| -> *mut u8 {
        if size == 0 {
            return 1usize as *mut u8;
        }
        let layout = std::alloc::Layout::from_size_align(size, 1).expect("invalid layout");
        unsafe { std::alloc::alloc(layout) }
    };
    let memcpy = |dest: *mut u8, src: *const u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::copy_nonoverlapping(src, dest, n); }
        }
    };
    let memmove = |dest: *mut u8, src: *const u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::copy(src, dest, n); }
        }
    };
    let memset = |dest: *mut u8, val: u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::write_bytes(dest, val, n); }
        }
    };
    let sub_16c973 = |align: usize, size: usize| -> ! { panic!("allocation failed (align={align}, size={size})") };
    let sub_19a930 = |cap: &mut usize, ptr: &mut *mut u8, len: usize, add: usize, elem_size: usize, align: usize| {
        let new_cap = len.saturating_add(add).max((*cap).saturating_mul(2)).max(8);
        let new_ptr = if *cap == 0 {
            malloc(new_cap * elem_size)
        } else {
            let old_layout = std::alloc::Layout::from_size_align(*cap * elem_size, align).expect("invalid layout");
            unsafe { std::alloc::realloc(*ptr, old_layout, new_cap * elem_size) }
        };
        if new_ptr.is_null() {
            sub_16c973(align, new_cap);
        }
        *ptr = new_ptr;
        *cap = new_cap;
    };
    let sub_16cac0 = |cap: &mut usize, ptr: &mut *mut u8, len: usize| {
        sub_19a930(cap, ptr, len, 1, 1, 1);
    };
    let sub_a53680 = |msg: &str| -> ! { panic!("{msg}") };

    let out = a1 as *mut u8;
    let src_ptr = a2 as *const u8;
    let src_len = a3 as usize;

    if (a4 & 0x80000000) != 0 {
        unsafe {
            (out as *mut u64).write_unaligned(0);
            (out.add(8) as *mut u64).write_unaligned(1);
            (out.add(16) as *mut u64).write_unaligned(0);
            out.add(24).write_unaligned(0);
        }
        return;
    }
    let mut v7 = a4 as usize;
    if v7 >= src_len {
        let mut cap: usize;
        let mut ptr: *mut u8;
        let mut len: usize;
        if src_len != 0 {
            let v14 = malloc(src_len);
            if v14.is_null() {
                sub_16c973(1, src_len);
                sub_a53680("alloc failed");
            }
            cap = src_len;
            ptr = v14;
            memcpy(v14, src_ptr, src_len);
            len = src_len;
        } else {
            cap = 0;
            ptr = 1usize as *mut u8;
            len = 0;
        }
        let v15 = v7 - src_len;
        if v7 > src_len {
            sub_19a930(&mut cap, &mut ptr, src_len, v15, 1, 1);
            let mut v17 = len;
            let mut v18 = unsafe { ptr.add(v17) };
            if v15 >= 2 {
                memset(v18, 48, v15 - 1);
                v17 = v15 + v17 - 1;
                v18 = unsafe { ptr.add(v17) };
            }
            unsafe { v18.write_unaligned(48); }
            v7 = v17 + 1;
        }
        unsafe {
            (out as *mut u64).write_unaligned(cap as u64);
            (out.add(8) as *mut u64).write_unaligned(ptr as u64);
            (out.add(16) as *mut u64).write_unaligned(v7 as u64);
            out.add(24).write_unaligned(0);
        }
        return;
    }
    let mut cap: usize;
    let mut ptr: *mut u8;
    let mut len: usize;
    let mut carried: u8 = 0;
    if a4 != 0 {
        let v8 = malloc(v7);
        if v8.is_null() {
            sub_16c973(1, v7);
            sub_a53680("alloc failed");
        }
        cap = v7;
        ptr = v8;
        memcpy(v8, src_ptr, v7);
        len = v7;
        let next_digit = unsafe { src_ptr.add(v7).read_unaligned() };
        if next_digit >= 0x35u8 {
            let mut v10 = v7;
            loop {
                let v11 = unsafe { ptr.add(v10 - 1).read_unaligned() };
                if v11 != 57 {
                    unsafe { ptr.add(v10 - 1).write_unaligned(v11 + 1); }
                    break;
                }
                v10 -= 1;
                unsafe { ptr.add(v10).write_unaligned(48); }
                if v10 == 0 {
                    sub_16cac0(&mut cap, &mut ptr, len);
                    memmove(unsafe { ptr.add(1) }, ptr, v7);
                    unsafe { ptr.write_unaligned(49); }
                    len = v7 + 1;
                    carried = 1;
                    break;
                }
            }
        }
    } else {
        cap = 0;
        ptr = 1usize as *mut u8;
        len = 0;
        let first_digit = unsafe { src_ptr.read_unaligned() };
        if first_digit >= 0x35u8 {
            sub_16cac0(&mut cap, &mut ptr, len);
            unsafe { ptr.write_unaligned(49); }
            len = 1;
            carried = 1;
        }
    }
    unsafe {
        (out as *mut u64).write_unaligned(cap as u64);
        (out.add(8) as *mut u64).write_unaligned(ptr as u64);
        (out.add(16) as *mut u64).write_unaligned(len as u64);
        out.add(24).write_unaligned(carried);
    }
}

#[cfg(test)]
mod tests_a53430 {
    use super::sub_a53430;

    #[test]
    fn test_a53430_round_and_pad() {
        let mut out = [0u8; 32];
        let d = b"12";
        sub_a53430(out.as_mut_ptr() as i64, d.as_ptr() as i64, d.len() as u64, 5);
        unsafe {
            let w = out.as_ptr() as *const u64;
            let s = String::from_raw_parts(w.add(1).read_unaligned() as *mut u8, w.add(2).read_unaligned() as usize, w.read_unaligned() as usize);
            assert_eq!(s, "12000");
            assert_eq!(out[24], 0);
        }
        let d2 = b"995";
        sub_a53430(out.as_mut_ptr() as i64, d2.as_ptr() as i64, d2.len() as u64, 2);
        unsafe {
            let w = out.as_ptr() as *const u64;
            let s = String::from_raw_parts(w.add(1).read_unaligned() as *mut u8, w.add(2).read_unaligned() as usize, w.read_unaligned() as usize);
            assert_eq!(s, "100");
            assert_eq!(out[24], 1);
        }
        let d3 = b"1234";
        sub_a53430(out.as_mut_ptr() as i64, d3.as_ptr() as i64, d3.len() as u64, 2);
        unsafe {
            let w = out.as_ptr() as *const u64;
            let s = String::from_raw_parts(w.add(1).read_unaligned() as *mut u8, w.add(2).read_unaligned() as usize, w.read_unaligned() as usize);
            assert_eq!(s, "12");
            assert_eq!(out[24], 0);
        }
        sub_a53430(out.as_mut_ptr() as i64, d3.as_ptr() as i64, d3.len() as u64, 0x80000001);
        unsafe {
            let w = out.as_ptr() as *const u64;
            assert_eq!(w.add(2).read_unaligned(), 0);
            assert_eq!(out[24], 0);
        }
    }
}

// evidence=ida-playable | addr=0xa53680 | size=1497B | source=crates/kr-data/src/js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a53680(mut a1: i64, mut a2: i32, mut a3: i128) {
    let val = f64::from_bits(a3 as u64);
    let out = a1 as *mut u64;
    let write_triple = |s: String| {
        let mut bytes = s.into_bytes();
        let ptr = bytes.as_mut_ptr();
        let len = bytes.len();
        let cap = bytes.capacity();
        core::mem::forget(bytes);
        if !out.is_null() {
            unsafe {
                out.write_unaligned(cap as u64);
                out.add(1).write_unaligned(ptr as u64);
                out.add(2).write_unaligned(len as u64);
            }
        }
    };

    if a2 == 10 || ((val.to_bits() >> 52) & 0x7FF) == 0x7FF {
        let s = if val.is_nan() {
            "NaN".to_string()
        } else if val.is_infinite() {
            if val.is_sign_negative() { "-Infinity".to_string() } else { "Infinity".to_string() }
        } else {
            format!("{val}")
        };
        write_triple(s);
        return;
    }

    let radix = a2.clamp(2, 36) as u32;
    let radix_f = radix as f64;
    let abs_val = val.abs();
    let mut int_part = abs_val.floor();
    let mut int_digits = Vec::<u8>::new();
    if int_part == 0.0 {
        int_digits.push(48);
    } else {
        while int_part >= 1.0 {
            let rem = (int_part % radix_f).floor().max(0.0).min(4294967295.0) as u32;
            let ch = if rem < radix {
                if rem < 10 { (rem as u8) | 0x30 } else { (rem as u8) + 87 }
            } else {
                48
            };
            int_digits.push(ch);
            int_part = (int_part / radix_f).floor();
        }
    }
    int_digits.reverse();

    let mut out_bytes = Vec::<u8>::with_capacity(int_digits.len() + 16);
    if val < 0.0 {
        out_bytes.push(45);
    }
    if int_digits.is_empty() {
        out_bytes.push(48);
    } else {
        out_bytes.extend_from_slice(&int_digits);
    }

    let mut frac = abs_val - abs_val.floor();
    if frac > 0.0 {
        out_bytes.push(46);
        let mut count = 0u32;
        while frac > 0.0 && count <= 0x33 {
            frac *= radix_f;
            let digit = frac.floor().max(0.0).min(4294967295.0) as u32;
            let ch = if digit < radix {
                if digit >= 10 { (digit as u8) + 87 } else { (digit as u8) + 48 }
            } else {
                48
            };
            out_bytes.push(ch);
            frac -= digit as f64;
            count += 1;
        }
    }
    write_triple(unsafe { String::from_utf8_unchecked(out_bytes) });
}

#[cfg(test)]
mod tests_a53680 {
    use super::sub_a53680;

    #[test]
    fn test_a53680_formats_radix_strings() {
        let fmt = |v: f64, radix: i32| -> String {
            let mut out = [0u64; 3];
            sub_a53680(out.as_mut_ptr() as i64, radix, v.to_bits() as i128);
            unsafe { String::from_raw_parts(out[1] as *mut u8, out[2] as usize, out[0] as usize) }
        };
        assert_eq!(fmt(255.0, 16), "ff");
        assert_eq!(fmt(-10.5, 2), "-1010.1");
        assert_eq!(fmt(0.0, 16), "0");
        assert_eq!(fmt(42.25, 10), "42.25");
        assert_eq!(fmt(f64::NAN, 16), "NaN");
        assert_eq!(fmt(f64::NEG_INFINITY, 16), "-Infinity");
    }
}

// evidence=ida-playable | addr=0xa53c60 | size=68B | source=crates/kr-data/src/js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a53c60(a1: *mut u8, a2: f64) -> usize {
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
    }

    let sub_a07480 = |buf: &mut [usize; 3], val: f64| {
        let formatted = if val.is_nan() {
            "NaN".to_string()
        } else if val == f64::INFINITY {
            "Infinity".to_string()
        } else if val == f64::NEG_INFINITY {
            "-Infinity".to_string()
        } else if val == 0.0 {
            "0".to_string()
        } else {
            format!("{val}")
        };
        let bytes = formatted.as_bytes();
        let len = bytes.len();
        if len > 0 {
            let ptr = malloc(len) as *mut u8;
            if ptr.is_null() {
                panic!("allocation failed");
            }
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, len);
            buf[0] = len;
            buf[1] = ptr as usize;
            buf[2] = len;
        }
    };

    let mut v4: [usize; 3] = [0, 1, 0];
    v4[0] = 0;
    v4[1] = 1;
    v4[2] = 0;
    sub_a07480(&mut v4, a2);
    let result: usize = v4[2];
    *(a1.add(16) as *mut usize) = result;
    *(a1 as *mut [usize; 2]) = [v4[0], v4[1]];
    result
}

#[cfg(test)]
mod tests_js {
    use super::{sub_a07f50, sub_a07fc0, sub_a53c60};

    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }

    #[test]
    fn test_a07fc0_slices_valid_utf8() {
        let input = b"hello krunker";
        let mut out = [0usize; 3]; // [cap, ptr, len]
        unsafe {
            sub_a07fc0(out.as_mut_ptr(), input.as_ptr(), input.len(), 6, 13);
            assert_eq!(out[2], 7);
            assert_eq!(out[0], 7);
            let s = core::slice::from_raw_parts(out[1] as *const u8, out[2]);
            assert_eq!(s, b"krunker");
            free(out[1] as *mut core::ffi::c_void);

            // Empty slice writes len=0, cap=0, non-null dangling ptr=1
            let mut empty = [0usize; 3];
            sub_a07fc0(empty.as_mut_ptr(), input.as_ptr(), input.len(), 3, 3);
            assert_eq!(empty[0], 0);
            assert_eq!(empty[1], 1);
            assert_eq!(empty[2], 0);
        }
    }

    #[test]
    fn test_a07f50_extend_and_grow_vec() {
        let mut hdr = [0usize; 3]; // [cap, ptr, len]
        let part1 = b"hello ";
        let part2 = b"krunker!";
        unsafe {
            sub_a07f50(hdr.as_mut_ptr(), part1.as_ptr() as *const _, part1.len());
            // Zero-length append is a no-op
            sub_a07f50(hdr.as_mut_ptr(), core::ptr::null(), 0);
            sub_a07f50(hdr.as_mut_ptr(), part2.as_ptr() as *const _, part2.len());
            assert_eq!(hdr[2], part1.len() + part2.len());
            assert!(hdr[0] >= hdr[2]);
            let slice = core::slice::from_raw_parts(hdr[1] as *const u8, hdr[2]);
            assert_eq!(slice, b"hello krunker!");
            free(hdr[1] as *mut core::ffi::c_void);
        }
    }

    #[test]
    fn test_a53c60_formats_f64_into_string() {
        let mut out = [0usize; 3];
        unsafe {
            let len = sub_a53c60(out.as_mut_ptr() as *mut u8, 42.5);
            assert_eq!(len, 4);
            assert_eq!(out[2], 4);
            let s = core::slice::from_raw_parts(out[1] as *const u8, out[2]);
            assert_eq!(s, b"42.5");
            free(out[1] as *mut core::ffi::c_void);
        }
    }
}
