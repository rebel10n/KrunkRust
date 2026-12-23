// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/word_filter.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/bad_words.json

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa51f30 | size=255B | source=crates/kr-data/src/word_filter.rs:5
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a51f30(a1: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a2c06 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 6]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = 0xff;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = ptr as u64;
                (*out)[3] = len as u64;
            }
            Err(_) => {
                (*out)[0] = 0xff;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a160f8 = |out: *mut [u64; 6], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = u64::MAX;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("bad_words.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a2c06();
    }
    let mut v7: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v4: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v4, &v7);
    let err_code: u64;
    if (v4[0] as u8) == 0xff {
        err_code = v4[1];
        sub_172770(b"bad_words.json".as_ptr(), 14, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v4;
    sub_a160f8(&mut v7, &v10);
    sub_9e0100(&mut v10);
    if v7[0] as i64 == -1 {
        err_code = v7[1];
        sub_172770(b"bad_words.json".as_ptr(), 14, &err_code, 0, 0);
    }
    core::ptr::write_unaligned(a1.add(16) as *mut u64, v7[2]);
    core::ptr::write_unaligned(a1 as *mut [u64; 2], [v7[0], v7[1]]);
    a1
}

#[cfg(test)]
mod tests_word_filter {
    use super::sub_a51f30;

    #[test]
    fn test_a51f30_loads_bad_words_header() {
        let mut out = [0u8; 24];
        unsafe {
            let ret = sub_a51f30(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            let ptr = u64::from_ne_bytes(out[0..8].try_into().unwrap());
            let len = u64::from_ne_bytes(out[8..16].try_into().unwrap());
            let cap = u64::from_ne_bytes(out[16..24].try_into().unwrap());
            assert_ne!(ptr, 0);
            assert_eq!(len, 2);
            assert_eq!(cap, 2);
        }
    }
}

// split-locals | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=192 | chunks=5
#[allow(dead_code)]
struct LocalsA9D000 {
    a1: i64,
    a2: i8,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: i128,
    n: u64,
    ptr: i64,
    size: u64,
    src: i64,
    v100: f64,
    v101: f64,
    v102: f64,
    v104: i8,
    v106: f64,
    v107: i64,
    v108: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v117: i64,
    v118: i64,
    v12: i64,
    v120: i64,
    v123: i32,
    v124: i64,
    v125: i64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: i32,
    v17: i32,
    v18: u32,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: u32,
    v23: i8,
    v24: f64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i32,
    v29: u32,
    v30: u8,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: f64,
    v37: i8,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i8,
    v43: i32,
    v44: u32,
    v45: bool,
    v46: bool,
    v47: i64,
    v48: i64,
    v49: u64,
    v50: i64,
    v51: i64,
    v52: bool,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: u64,
    v66: u64,
    v67: i8,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: f64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: f64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
}

// split-helper 1/5 | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a9d000_part0(l: &mut LocalsA9D000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a967e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v31;
            // _BOOL8 v32;
            l.v11 = l.a1;
            l.v12 = (l.a4.wrapping_add(1_i64));
            l.size = ((l.a4.wrapping_add(2_i64)) as u64);
            return Some(if ((l.size as i64) != 0_i64) { 1 } else { 11 });
        }
        1 => {
            l.v13 = malloc(&[(l.size as i64)]);
            return Some(if (l.v13 == 0_i64) { 2 } else { 6 });
        }
        2 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3);
        }
        3 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(4);
        }
        4 => {
            l.v36 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(101);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v14 = l.v13;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v11.wrapping_add(1107_i64)) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(15);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(13);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v14 = 1_i64;
            return Some(if ((l.a1.wrapping_add(1107_i64)) != 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v11.wrapping_add(1108_i64))]); 0_i64 })]);
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v15 = ((l.size as i64) as u64);
            let _ = ((l.v11.wrapping_add(1107_i64)), (l.size as i64));
            let _ = ((l.v11.wrapping_add(1108_i64)), l.v14);
            l.v8 = (l.v15 as i64);
            let _ = ((l.v11.wrapping_add(1109_i64)), (l.v15 as i64));
            let _ = ({ let _ = (0_i64, [(l.v11.wrapping_add(1241_i64))]); 0_i64 });
            let _ = ((l.v11.wrapping_add(10146_i64)), 1_i64);
            let _ = ((l.v106 as i64), ((_mm_cmpord_sd(&[(l.a8 as i64), (l.a8 as i64)]).wrapping_add(0_i64)) & ((l.a8 as i64).wrapping_add(0_i64))));
            return Some(if (((l.v106 as i64) == ((0.0_f64).to_bits() as i64)) && (sub_a967e0(&[0_i64, 0_i64, 0_i64]) == 0_i64)) { 16 } else { 25 });
        }
        16 => {
            return Some(if (l.a6 > 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a6.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(18);
        }
        18 => {
            return Some(if (l.a5 > 0_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(20);
        }
        20 => {
            return Some(if (l.a4 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(125);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(123);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v16 = (fmin(&[fmax(&[(l.a7 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if ((l.a7 as i64) == ((0.0_f64).to_bits() as i64)) { 26 } else { 27 });
        }
        26 => {
            l.v16 = (0_i64 as i32);
            return Some(27);
        }
        27 => {
            l.v52 = ((if ((l.a2 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v17 = (-1_i64 as i32);
            return Some(if (!((l.v52 as i64) != 0_i64)) { 28 } else { 29 });
        }
        28 => {
            l.v17 = ((l.v16 as i64) as i32);
            return Some(29);
        }
        29 => {
            l.v18 = (sub_a967e0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v20 = (l.v18 as i64);
            l.v21 = l.a4;
            return Some(if ((l.v18 as i64) == 0_i64) { 30 } else { 34 });
        }
        30 => {
            l.v22 = ((l.v18 as i64) as u32);
            l.v23 = (sub_a967e0(&[0_i64, 0_i64, 0_i64]) as i8);
            l.v20 = (l.v22 as i64);
            return Some(if ((l.v23 as i64) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v95 = l.a3;
            l.v33 = (l.a3.wrapping_add(8_i64));
            l.v34 = ((l.a3.wrapping_add(16_i64)) as u64);
            return Some(138);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v24 = ((l.v106 as i64) as f64);
            return Some(if ((l.v106 as i64) == ((3.0_f64).to_bits() as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(132);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v25 = (l.v8.wrapping_add(l.v12));
            l.v26 = l.v12;
            return Some(38);
        }
        38 => {
            return Some(if (l.v26 == l.v25) { 39 } else { 41 });
        }
        39 => {
            return Some(117);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a9d000_part1(l: &mut LocalsA9D000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v27 = l.v26;
            return Some(if ((l.v27 & 128_i64) != 0_i64) { 42 } else { 49 });
        }
        42 => {
            l.v28 = ((l.v27 & 31_i64) as i32);
            l.v19 = ((l.v26.wrapping_add(1_i64)) & 63_i64);
            return Some(if (l.v27 <= 223_i64) { 43 } else { 44 });
        }
        43 => {
            l.v26 = (l.v26 as i64).wrapping_add(2_i64);
            l.v27 = (l.v19 | ((l.v28 as i64).wrapping_shl((6_i64 as u32))));
            return Some(48);
        }
        44 => {
            l.v19 = (l.v19.wrapping_shl((6_i64 as u32)));
            l.v29 = ((l.v19 | ((l.v26.wrapping_add(2_i64)) & 63_i64)) as u32);
            return Some(if (l.v27 < 240_i64) { 45 } else { 46 });
        }
        45 => {
            l.v26 = (l.v26 as i64).wrapping_add(3_i64);
            l.v27 = (((l.v28 as i64).wrapping_shl((12_i64 as u32))) | (l.v29 as i64));
            return Some(47);
        }
        46 => {
            l.v30 = ((l.v26.wrapping_add(3_i64)) as u8);
            l.v26 = (l.v26 as i64).wrapping_add(4_i64);
            l.v27 = ((((l.v28 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v29 as i64).wrapping_shl((6_i64 as u32))) | ((l.v30 as i64) & 63_i64)));
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(50);
        }
        49 => {
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as i64;
            return Some(50);
        }
        50 => {
            let _ = (0_i64, (if ((l.v27.wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v27 >= 65_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = (0_i64, (if (l.v27 < 91_i64) { 1_i64 } else { 0_i64 }));
            return Some(52);
        }
        52 => {
            let _ = (0_i64, (if (l.v27 < 123_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v27 < 97_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = (0_i64, 0_i64);
            return Some(54);
        }
        54 => {
            return Some(if ((l.v27 != 95_i64) && (!(0_i64 != 0_i64))) { 38 } else { 55 });
        }
        55 => {
            return Some(if (l.v8 < 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(57);
        }
        57 => {
            l.v123 = ((l.v17 as i64) as i32);
            l.v107 = l.v21;
            l.v115 = (((((l.v115 as i64) >> 8) << 8) | ((l.v20 as u8) as i64)));
            return Some(if (l.v8 == 0_i64) { 58 } else { 60 });
        }
        58 => {
            l.v111 = 0_i64;
            l.v112 = 1_i64;
            l.v113 = 0_i64;
            l.v53 = 1_i64;
            l.v38 = (0_i64 as u64);
            l.v96 = 0_i64;
            return Some(106);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v117 = (l.v8.wrapping_add(l.v12));
            l.v114 = l.v11;
            l.v35 = malloc(&[0_i64]);
            return Some(if (l.v35 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(4);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v111 = l.v8;
            l.v98 = l.v35;
            l.v112 = l.v35;
            l.v113 = 0_i64;
            l.v37 = (2_i64 as i8);
            l.v96 = 0_i64;
            l.v38 = (0_i64 as u64);
            l.v39 = l.v12;
            l.v40 = 0_i64;
            l.v25 = (l.v8.wrapping_add(l.v12));
            l.ptr = l.v12;
            return Some(64);
        }
        64 => {
            l.v41 = l.v39;
            l.v42 = ((l.v37 as i64) as i8);
            l.v27 = l.v39;
            return Some(if ((l.v27 & 128_i64) != 0_i64) { 65 } else { 72 });
        }
        65 => {
            l.v43 = ((l.v27 & 31_i64) as i32);
            l.v20 = ((l.v39.wrapping_add(1_i64)) & 63_i64);
            return Some(if (l.v27 <= 223_i64) { 66 } else { 67 });
        }
        66 => {
            l.v39 = (l.v39 as i64).wrapping_add(2_i64);
            l.v27 = (l.v20 | ((l.v43 as i64).wrapping_shl((6_i64 as u32))));
            return Some(71);
        }
        67 => {
            l.v20 = (l.v20.wrapping_shl((6_i64 as u32)));
            l.v44 = ((l.v20 | ((l.v39.wrapping_add(2_i64)) & 63_i64)) as u32);
            return Some(if (l.v27 < 240_i64) { 68 } else { 69 });
        }
        68 => {
            l.v39 = (l.v39 as i64).wrapping_add(3_i64);
            l.v27 = (((l.v43 as i64).wrapping_shl((12_i64 as u32))) | (l.v44 as i64));
            return Some(70);
        }
        69 => {
            l.v39 = (l.v39 as i64).wrapping_add(4_i64);
            l.v27 = (((l.v27 & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v44 as i64).wrapping_shl((6_i64 as u32))) | ((l.v41.wrapping_add(3_i64)) & 63_i64)));
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(73);
        }
        72 => {
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            return Some(73);
        }
        73 => {
            l.v45 = ((if ((l.v27.wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v27 >= 65_i64) { 74 } else { 75 });
        }
        74 => {
            l.v45 = ((if (l.v27 < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(75);
        }
        75 => {
            l.v46 = ((if (l.v27 < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v27 < 97_i64) { 76 } else { 77 });
        }
        76 => {
            l.v46 = ((l.v45 as i64) != 0_i64);
            return Some(77);
        }
        77 => {
            l.v37 = ((if (((l.v46 as i64) != 0_i64) || (l.v27 == 95_i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if (((l.v42 as i64) != 2_i64) && ((l.v42 as i64) != (l.v37 as i64))) { 78 } else { 91 });
        }
        78 => {
            return Some(if ((l.v40 > l.v8) || ((l.v40 < (l.v38 as i64)) || (((l.v38 as i64) != l.v8) && ((((l.v38 as i64) != 0_i64) && ((l.v12.wrapping_add((l.v38 as i64))) <= -65_i64)) || ((l.v40 != l.v8) && ((l.v40.wrapping_add(l.v12)) <= -65_i64)))))) { 79 } else { 80 });
        }
        79 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a9d000_part2(l: &mut LocalsA9D000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a52130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v118 = l.v39;
            let _ = sub_a52130(&[0_i64, (0_i64.wrapping_add((l.v38 as i64))), (0_i64.wrapping_add(((l.v38 as i64).wrapping_neg()))), 0_i64, 0_i64, 0_i64]);
            l.v48 = l.src;
            l.v49 = ((l.n as i64) as u64);
            l.v50 = l.v96;
            return Some(if ((l.n as i64) > (l.v111.wrapping_sub(l.v96))) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v98 = l.v112;
            l.v50 = l.v113;
            return Some(89);
        }
        82 => {
            return Some(if ((l.n as i64) == 0_i64) { 83 } else { 88 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v96 = ((l.v49 as i64).wrapping_add(l.v50));
            l.v113 = ((l.v49 as i64).wrapping_add(l.v50));
            return Some(if (l.v120 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = free(&[0_i64]);
            return Some(86);
        }
        86 => {
            l.v38 = (l.v40 as u64);
            l.v12 = l.ptr;
            l.v8 = (l.size as i64);
            l.v25 = l.v117;
            l.v39 = l.v118;
            return Some(92);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v51 = l.v50;
            let _ = memcpy(&[(0_i64.wrapping_add(l.v50)), 0_i64, 0_i64]);
            l.v50 = l.v51;
            return Some(84);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v40 = (l.v39.wrapping_add((l.v40.wrapping_sub(l.v41))));
            return Some(if (l.v39 != l.v25) { 64 } else { 93 });
        }
        93 => {
            return Some(if ((l.v38 as i64) == 0_i64) { 94 } else { 96 });
        }
        94 => {
            l.v38 = (0_i64 as u64);
            l.v11 = l.v114;
            l.v21 = l.v107;
            l.v53 = l.v98;
            return Some(106);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v52 = ((if ((l.v38 as i64) == l.v8) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v11 = l.v114;
            l.v21 = l.v107;
            l.v53 = l.v98;
            return Some(if ((l.v38 as i64) >= l.v8) { 97 } else { 102 });
        }
        97 => {
            l.v54 = ((l.v38 as i64) as u64);
            l.v38 = (l.v8 as u64);
            return Some(if ((l.v52 as i64) != 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(106);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(102);
        }
        102 => {
            l.v54 = ((l.v38 as i64) as u64);
            return Some(if ((l.v12.wrapping_add((l.v38 as i64))) < -64_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(101);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = sub_a52130(&[0_i64, (0_i64.wrapping_add((l.v38 as i64))), (0_i64.wrapping_sub((l.v38 as i64))), 0_i64, 0_i64, 0_i64]);
            l.v56 = l.src;
            l.v57 = ((l.n as i64) as u64);
            l.v58 = l.v96;
            return Some(if ((l.n as i64) > (l.v111.wrapping_sub(l.v96))) { 107 } else { 109 });
        }
        107 => {
            l.v93 = l.src;
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v56 = l.v93;
            l.v53 = l.v112;
            l.v58 = l.v113;
            return Some(108);
        }
        108 => {
            l.v59 = (l.v53.wrapping_add(l.v58));
            l.v60 = l.v53;
            l.v61 = l.v56;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v56 = l.v61;
            l.v53 = l.v60;
            l.v21 = l.v107;
            return Some(113);
        }
        109 => {
            return Some(if ((l.n as i64) != 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(108);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v97 = l.v53;
            l.v8 = ((l.v57 as i64).wrapping_add(l.v58));
            l.v113 = l.v8;
            return Some(if (l.v120 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[0_i64]);
            return Some(115);
        }
        115 => {
            l.v62 = l.v111;
            l.v24 = ((l.v106 as i64) as f64);
            l.v17 = ((l.v123 as i64) as i32);
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((l.v115 as u8) as i64)));
            return Some(if (l.v111 == -1_i64) { 116 } else { 129 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if (l.v21 != 0_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = free(&[0_i64]);
            return Some(119);
        }
        119 => {
            return Some(if (l.a6 > 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a9d000_part3(l: &mut LocalsA9D000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a65300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a6.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(121);
        }
        121 => {
            return Some(if (l.a5 > 0_i64) { 122 } else { 124 });
        }
        122 => {
            l.v12 = (l.a5.wrapping_add(8_i64));
            return Some(123);
        }
        123 => {
            let _ = free(&[0_i64]);
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if (l.a3 > 0_i64) { 126 } else { 127 });
        }
        126 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(127);
        }
        127 => {
            return None;
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(if (l.v21 != 0_i64) { 130 } else { 131 });
        }
        130 => {
            l.v63 = l.v12;
            l.v64 = (l.v115 as i8);
            let _ = free(&[0_i64]);
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | (((l.v64 as i64) as u8) as i64)));
            l.v24 = ((l.v106 as i64) as f64);
            return Some(131);
        }
        131 => {
            l.v12 = l.v97;
            l.v21 = l.v62;
            return Some(132);
        }
        132 => {
            l.v33 = (l.a3.wrapping_add(8_i64));
            l.v34 = ((l.a3.wrapping_add(16_i64)) as u64);
            l.v95 = l.a3;
            return Some(if ((l.v20 != 0_i64) && (((l.v24 as i64) == ((0.0_f64).to_bits() as i64)) || ((l.v24 as i64) >= ((3.0_f64).to_bits() as i64)))) { 133 } else { 140 });
        }
        133 => {
            return Some(if (l.a3 == -1_i64) { 134 } else { 135 });
        }
        134 => {
            l.v95 = -1_i64;
            return Some(139);
        }
        135 => {
            let _ = sub_a65300(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v95 != 0_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = free(&[0_i64]);
            return Some(137);
        }
        137 => {
            l.v95 = l.v120;
            l.v33 = l.src;
            l.v34 = ((l.n as i64) as u64);
            return Some(138);
        }
        138 => {
            l.v24 = ((l.v106 as i64) as f64);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v65 = (9223372036854775807_i64 as u64);
            return Some(if ((l.v24 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 141 } else { 142 });
        }
        141 => {
            l.v65 = ((l.v24 as i64) as u64);
            return Some(142);
        }
        142 => {
            l.v66 = ((0_i64.wrapping_shr(((8_i64.wrapping_mul((l.v65 as i64))) as u32))) as u64);
            l.v67 = (2_i64 as i8);
            return Some(if ((l.v65 as i64) < 5_i64) { 143 } else { 144 });
        }
        143 => {
            l.v67 = ((0_i64.wrapping_shr(((8_i64.wrapping_mul((l.v65 as i64))) as u32))) as i8);
            return Some(144);
        }
        144 => {
            l.v104 = ((l.v67 as i64) as i8);
            return Some(if ((l.v24 as i64) != ((0.0_f64).to_bits() as i64)) { 145 } else { 147 });
        }
        145 => {
            l.v68 = -1_i64;
            return Some(160);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v68 = l.v95;
            return Some(if (l.v95 == -1_i64) { 148 } else { 154 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v97 = 7_i64;
            l.v69 = malloc(&[0_i64]);
            return Some(if (l.v69 != 0_i64) { 150 } else { 152 });
        }
        150 => {
            let _ = ((l.v69.wrapping_add(3_i64)), 1853321070_i64);
            l.v115 = l.v69;
            let _ = (l.v69, 1852534389_i64);
            l.v68 = 7_i64;
            return Some(160);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(3);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v115 = l.v33;
            l.v97 = (l.v34 as i64);
            return Some(if ((l.v34 as i64) == 0_i64) { 155 } else { 159 });
        }
        155 => {
            return Some(if (l.v95 != 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = free(&[0_i64]);
            return Some(157);
        }
        157 => {
            return Some(149);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xa9d000 | source=crates/kr-data/src/word_filter.rs:32 | blocks=160..192
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a9d000_part4(l: &mut LocalsA9D000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a63f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v117 = l.v68;
            l.v73 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            l.v74 = l.a5;
            l.v52 = ((if (l.a5 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v118 = l.v33;
            return Some(if (!((l.v52 as i64) != 0_i64)) { 161 } else { 167 });
        }
        161 => {
            l.v70 = (l.a5.wrapping_add(8_i64));
            l.v71 = (l.a5.wrapping_add(16_i64));
            return Some(if (l.v71 != 0_i64) { 162 } else { 164 });
        }
        162 => {
            l.v75 = l.v74;
            return Some(168);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(if (l.v74 != 0_i64) { 165 } else { 166 });
        }
        165 => {
            l.v100 = ((l.v73 as i64) as f64);
            let _ = free(&[0_i64]);
            l.v73 = ((l.v100 as i64) as f64);
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v75 = -1_i64;
            return Some(168);
        }
        168 => {
            l.v76 = l.v11;
            l.v77 = l.a6;
            l.v78 = -1_i64;
            l.v52 = ((if (l.a6 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v79 = ((l.v106 as i64) as f64);
            l.v80 = l.v97;
            l.size = (l.v8 as u64);
            l.ptr = l.v12;
            l.v108 = l.v21;
            return Some(if (!((l.v52 as i64) != 0_i64)) { 169 } else { 175 });
        }
        169 => {
            l.v72 = (l.a6.wrapping_add(8_i64));
            l.v11 = (l.a6.wrapping_add(16_i64));
            return Some(if (l.v11 != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v78 = l.v77;
            return Some(174);
        }
        171 => {
            return Some(if (l.v77 != 0_i64) { 172 } else { 173 });
        }
        172 => {
            l.v81 = l.v70;
            l.v82 = l.v75;
            l.v101 = ((l.v73 as i64) as f64);
            l.v11 = l.v71;
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a6.wrapping_add(8_i64))]); 0_i64 })]);
            l.v78 = -1_i64;
            l.v71 = l.v11;
            l.v70 = l.v81;
            l.v73 = ((l.v101 as i64) as f64);
            l.v75 = l.v82;
            l.v80 = l.v97;
            l.v79 = ((l.v106 as i64) as f64);
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v83 = ((l.v17 as i64) as i32);
            l.v84 = (l.v76.wrapping_add(1127_i64));
            l.v85 = (l.v76.wrapping_add(1131_i64));
            let _ = ((l.v76.wrapping_add(1131_i64)), (l.v85.wrapping_add(1_i64)));
            return Some(if (l.v84 == (l.v76.wrapping_add(1125_i64))) { 176 } else { 177 });
        }
        176 => {
            l.v110 = l.v70;
            l.v125 = l.v75;
            l.v102 = ((l.v73 as i64) as f64);
            l.v114 = l.v71;
            l.v92 = l.v78;
            l.v124 = l.v72;
            let _ = sub_1a63f0(&[(0_i64.wrapping_add(1125_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v72 = l.v124;
            l.v78 = l.v92;
            l.v71 = l.v114;
            l.v70 = l.v110;
            l.v73 = ((l.v102 as i64) as f64);
            l.v75 = l.v125;
            l.v80 = l.v97;
            l.v79 = ((l.v106 as i64) as f64);
            return Some(177);
        }
        177 => {
            l.v86 = (l.v76.wrapping_add(1126_i64));
            l.v87 = (15_i64.wrapping_mul(l.v84));
            let _ = ((l.v86.wrapping_add(l.v87)), l.v108);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(1_i64)))), l.ptr);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(2_i64)))), (l.size as i64));
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(3_i64)))), l.v117);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(4_i64)))), l.v115);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(5_i64)))), l.v80);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(6_i64)))), l.v75);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(7_i64)))), l.v70);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(8_i64)))), l.v71);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(9_i64)))), l.v78);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(10_i64)))), l.v72);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(11_i64)))), l.v11);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(12_i64)))), l.v85);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(13_i64)))), (l.v73 as i64));
            let _ = ((((l.v86.wrapping_add((l.v87.wrapping_add(14_i64)))) as u32) as i64), (l.v83 as i64));
            let _ = ((((((l.v86.wrapping_add((l.v87.wrapping_add(14_i64)))) as u64) >> 32) as u8) as i64), (l.v104 as i64));
            let _ = ((l.v76.wrapping_add(1127_i64)), (l.v84.wrapping_add(1_i64)));
            return Some(if (l.v84 >= 50_i64) { 178 } else { 189 });
        }
        178 => {
            l.v88 = l.v76;
            l.v89 = (l.v84.wrapping_sub(49_i64));
            l.v90 = (l.v86.wrapping_add(10_i64));
            l.v91 = l.v89;
            return Some(179);
        }
        179 => {
            return Some(if ((l.v90.wrapping_sub(7_i64)) > 0_i64) { 180 } else { 181 });
        }
        180 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v90.wrapping_sub(6_i64))]); 0_i64 })]);
            return Some(181);
        }
        181 => {
            return Some(if ((l.v90.wrapping_sub(10_i64)) != 0_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v90.wrapping_sub(9_i64))]); 0_i64 })]);
            return Some(183);
        }
        183 => {
            return Some(if ((l.v90.wrapping_sub(4_i64)) > 0_i64) { 184 } else { 185 });
        }
        184 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v90.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(185);
        }
        185 => {
            return Some(if ((l.v90.wrapping_sub(1_i64)) > 0_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = free(&[0_i64]);
            return Some(187);
        }
        187 => {
            l.v90 = (l.v90 as i64).wrapping_add(15_i64);
            l.v91 = (l.v91 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v91 != 0_i64) { 179 } else { 188 });
        }
        188 => {
            let _ = memmove(&[0_i64, (0_i64.wrapping_add((15_i64.wrapping_mul(l.v89)))), 0_i64]);
            let _ = ((l.v88.wrapping_add(1127_i64)), 50_i64);
            l.v79 = ((l.v106 as i64) as f64);
            return Some(189);
        }
        189 => {
            return Some(if (((l.v95.wrapping_sub(1_i64)) < -2_i64) && ((l.v79 as i64) != ((0.0_f64).to_bits() as i64))) { 190 } else { 191 });
        }
        190 => {
            let _ = free(&[0_i64]);
            return Some(191);
        }
        191 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa9d000 | size=2865B | source=crates/kr-data/src/word_filter.rs:32
// attributed_module=kr_data::word_filter | attr_crate=kr-data | attr_source=crates/kr-data/src/word_filter.rs:32 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a9d000(mut a1: i64, mut a2: i8, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: i128) {
    let mut l = LocalsA9D000 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        n: 0_u64,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v100: 0.0_f64,
        v101: 0.0_f64,
        v102: 0.0_f64,
        v104: 0_i8,
        v106: 0.0_f64,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v123: 0_i32,
        v124: 0_i64,
        v125: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_i32,
        v17: 0_i32,
        v18: 0_u32,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u32,
        v23: 0_i8,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i32,
        v29: 0_u32,
        v30: 0_u8,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0.0_f64,
        v37: 0_i8,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i32,
        v44: 0_u32,
        v45: false,
        v46: false,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: false,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_u64,
        v66: 0_u64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0.0_f64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0.0_f64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a9d000_part0(&mut l, _pc),
            1 => sub_a9d000_part1(&mut l, _pc),
            2 => sub_a9d000_part2(&mut l, _pc),
            3 => sub_a9d000_part3(&mut l, _pc),
            4 => sub_a9d000_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
