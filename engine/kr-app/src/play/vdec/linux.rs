// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/vdec/linux.rs
// Binary presence: linux-x64-krunker only

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x5b0410 | size=289B | source=crates/kr-app/src/play/vdec/linux.rs:88
// attributed_module=kr_app::play::vdec::linux | attr_crate=kr-app | attr_source=crates/kr-app/src/play/vdec/linux.rs:88 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5b0410(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: f64) -> i64 {
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i32 = 0_i32;
    let mut v23: i32 = 0_i32;
    let mut v24: i16 = 0_i16;
    let mut v8: i32 = 0_i32;
    let mut v9: i32 = 0_i32;
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v8 = ((a2.wrapping_add(128_i64)) as i32);
    v9 = ((a2.wrapping_add(132_i64)) as i32);
    v10 = ((a2.wrapping_add(136_i64)) as i32);
    let _ = ((a2.wrapping_add(128_i64)), 0_i64);
    if (((v8 as i64) & 1_i64) == 0_i64) {
        v11 = a4;
        let _ = sub_5af860(&[(v19 as i64), a2]);
        v8 = (DWORD2(&[(v19 as i64)]) as i32);
        v9 = (((((v19 as i64) as u64) >> 32) as i64) as i32);
        v10 = (v20 as i32);
        if ((v19 as i64) != -1_i64) {
            v12 = ((((v20 as u64) >> 32) as i64) as i32);
            let _ = (a1, (v19 as i64));
            let _ = ((a1.wrapping_add(8_i64)), (v8 as i64));
            let _ = ((a1.wrapping_add(12_i64)), (v9 as i64));
            let _ = ((a1.wrapping_add(16_i64)), (v10 as i64));
            let _ = ((a1.wrapping_add(20_i64)), (v12 as i64));
            return a1;
        }
        a4 = v11;
    }
    if (((v8 as i64) & 1_i64) != 0_i64) {
        v13 = (a2.wrapping_add(24_i64));
        v14 = ((v13.wrapping_add(80_i64)) as u64);
        if ((v14 as i64) == 0_i64) {
            let _ = sub_172890(&[0_i64, (a5 as i64)]);
        }
        v15 = ((a2.wrapping_add(120_i64)) as u64);
        if ((((v14 as i64) | (v15 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) {
            v16 = (({ let _d = (v14 as i64); if _d == 0 { 0_i64 } else { (v15 as i64).wrapping_rem(_d) } }) as u64);
        } else {
            v16 = (({ let _d = (v14 as i64); if _d == 0 { 0_i64 } else { (v15 as i64).wrapping_rem(_d) } }) as u64);
        }
        v17 = ((v13.wrapping_add(72_i64)).wrapping_add((8_i64.wrapping_mul((v16 as i64)))));
        v19 = ((a2.wrapping_add(56_i64)) as i128);
        v20 = v17;
        v21 = (4_i64.wrapping_mul((v9 as i64)));
        v22 = ((v9 as i64) as i32);
        v23 = ((v10 as i64) as i32);
        v24 = (0_i64 as i16);
        let _ = ({ let _ = a3; (v19 as i64) });
        let _ = ((a2.wrapping_add(120_i64)), ((v15 as i64).wrapping_add(1_i64)));
        let _ = ((a1.wrapping_add(8_i64)), 1_i64);
    } else {
        let _ = ((a1.wrapping_add(8_i64)), 0_i64);
    }
    let _ = (a1, -1_i64);
    return a1;
    0_i64
}

// split-locals | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=172 | chunks=5
#[allow(dead_code)]
struct Locals5AF860 {
    a1: i64,
    a2: i64,
    ptr: i64,
    src: i64,
    v10: i128,
    v100: i64,
    v101: i32,
    v102: i64,
    v103: u64,
    v104: i128,
    v105: i64,
    v106: i64,
    v107: i64,
    v11: u8,
    v12: i64,
    v13: u64,
    v14: i64,
    v16: u64,
    v17: u64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: bool,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i8,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: u64,
    v41: u64,
    v42: i64,
    v43: u64,
    v44: u64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i32,
    v6: i64,
    v61: u32,
    v62: u32,
    v63: i32,
    v64: i32,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i32,
    v70: i128,
    v71: i128,
    v72: u32,
    v73: u32,
    v74: u32,
    v75: i64,
    v76: u64,
    v77: u64,
    v78: u64,
    v79: i64,
    v8: i128,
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
    v9: i128,
    v90: i64,
    v91: i64,
    v92: f64,
    v93: i64,
    v94: i64,
    v96: i64,
    v97: i8,
    v99: i64,
}

// split-helper 1/5 | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5af860_part0(l: &mut Locals5AF860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __off64_t v15;
            // __off64_t v21;
            // __off64_t v60;
            l.v2 = l.a2;
            l.v4 = (l.a2.wrapping_add(9_i64));
            l.v5 = (l.a2.wrapping_add(10_i64));
            l.v6 = (l.a2.wrapping_add(12_i64));
            l.v7 = (({ let _ = l.v5; l.v6 }) as i32);
            l.v101 = ((l.v7 as i64) as i32);
            l.v93 = l.a1;
            l.v100 = l.v4;
            return Some(if ((l.v7 as i64) == 0_i64) { 1 } else { 21 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v61 = ((l.v6.wrapping_add(26_i64)) as u32);
            l.v62 = ((l.v6.wrapping_add(27_i64)) as u32);
            l.v63 = ((l.v2.wrapping_add(28_i64)) as i32);
            l.v64 = ((l.v2.wrapping_add(29_i64)) as i32);
            return Some(if ((l.v62 as i64) > (l.v61 as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v64 = ((l.v2.wrapping_add(28_i64)) as i32);
            l.v63 = ((l.v2.wrapping_add(29_i64)) as i32);
            return Some(4);
        }
        4 => {
            let _ = (((l.v8 as i64).wrapping_add(0_i64)), (l.v64 as i64));
            let _ = (((l.v9 as i64).wrapping_add(0_i64)), (l.v63 as i64));
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), ((if ((l.v62 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v62 as i64))));
            l.v65 = (_mm_unpacklo_pd(&[(l.v9 as i64), (l.v8 as i64)]) as i128);
            l.v66 = (0_i64 as i128);
            let _ = (((l.v66 as i64).wrapping_add(0_i64)), ((if ((l.v61 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v61 as i64))));
            l.v67 = (_mm_div_pd(&[(l.v65 as i64), _mm_unpacklo_pd(&[(l.v66 as i64), (l.v10 as i64)])]) as i128);
            l.v68 = (_mm_unpackhi_pd(&[(l.v67 as i64), (l.v67 as i64)]) as i128);
            l.v69 = (_mm_cmpunord_sd(&[(l.v68 as i64), (l.v68 as i64)]) as i128);
            l.v70 = (_mm_and_pd(&[(l.v69 as i64), (l.v67 as i64)]) as i128);
            let _ = (((l.v67 as i64).wrapping_add(0_i64)), fmin(&[((l.v67 as i64).wrapping_add(0_i64)), ((l.v68 as i64).wrapping_add(0_i64))]));
            l.v71 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v69 as i64), (l.v67 as i64)]), (l.v70 as i64)]) as i128);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), fmin(&[((l.v71 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64)]));
            let _ = (l.src, (l.v71 as i64));
            l.v72 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[((l.v61 as i64).wrapping_mul(((l.v71 as i64).wrapping_add(0_i64))))])])]) as u32);
            l.v73 = (1_i64 as u32);
            return Some(if ((l.v72 as i64) < 2_i64) { 5 } else { 6 });
        }
        5 => {
            l.v72 = (1_i64 as u32);
            return Some(6);
        }
        6 => {
            l.v74 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[((l.v62 as i64).wrapping_mul(l.src))])])]) as u32);
            return Some(if ((l.v74 as i64) >= 2_i64) { 7 } else { 8 });
        }
        7 => {
            l.v73 = ((l.v74 as i64) as u32);
            return Some(8);
        }
        8 => {
            l.v75 = ({ let _ = (l.v2.wrapping_add(13_i64)); ({ let _ = (l.v61 as i64); ({ let _ = (l.v62 as i64); ({ let _ = (l.v6.wrapping_add(29_i64)); ({ let _ = (l.v72 as i64); ({ let _ = (l.v73 as i64); ({ let _ = (l.v2.wrapping_add(35_i64)); ({ let _ = 2_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) }) }) }) }) });
            let _ = ((l.v2.wrapping_add(13_i64)), l.v75);
            return Some(if (l.v75 != 0_i64) { 9 } else { 18 });
        }
        9 => {
            l.v76 = ((4_i64.wrapping_mul(((l.v72 as i64).wrapping_mul((l.v73 as i64))))) as u64);
            l.v77 = ((l.v2.wrapping_add(8_i64)) as u64);
            l.v78 = (((l.v76 as i64).wrapping_sub((l.v77 as i64))) as u64);
            return Some(if ((l.v76 as i64) <= (l.v77 as i64)) { 10 } else { 11 });
        }
        10 => {
            l.v79 = (l.v2.wrapping_add(7_i64));
            l.v82 = l.v93;
            return Some(16);
        }
        11 => {
            l.v99 = l.v2;
            return Some(if ((l.v78 as i64) > ((l.v2.wrapping_add(6_i64)).wrapping_sub((l.v77 as i64)))) { 12 } else { 13 });
        }
        12 => {
            l.v91 = l.v99;
            let _ = sub_18ae00(&[(l.v99.wrapping_add(6_i64)), (l.v77 as i64), (l.v78 as i64), 1_i64, 1_i64]);
            l.v77 = ((l.v91.wrapping_add(8_i64)) as u64);
            return Some(13);
        }
        13 => {
            l.v79 = (l.v99.wrapping_add(7_i64));
            l.v80 = (l.v79.wrapping_add((l.v77 as i64)));
            return Some(if ((l.v78 as i64) >= 2_i64) { 14 } else { 15 });
        }
        14 => {
            l.v81 = (l.v99.wrapping_add(7_i64));
            let _ = memset(&[l.v80, 0_i64, ((l.v78 as i64).wrapping_sub(1_i64))]);
            l.v79 = l.v81;
            l.v77 = (((l.v78 as i64).wrapping_add(((l.v77 as i64).wrapping_sub(1_i64)))) as u64);
            l.v80 = (l.v81.wrapping_add((l.v77 as i64)));
            return Some(15);
        }
        15 => {
            l.v82 = l.v93;
            let _ = (l.v80, 0_i64);
            l.v2 = l.v99;
            l.v75 = (l.v99.wrapping_add(13_i64));
            l.v76 = (((l.v77 as i64).wrapping_add(1_i64)) as u64);
            return Some(16);
        }
        16 => {
            let _ = ((l.v2.wrapping_add(8_i64)), (l.v76 as i64));
            l.v94 = l.v79;
            let _ = (l.ptr, 0_i64);
            l.v96 = 0_i64;
            l.v104 = ((((((l.v104 as i64) >> 32) << 32) | (((4_i64.wrapping_mul((l.v72 as i64))) as u32) as i64))) as i128);
            let _ = (((l.v104 as i64).wrapping_add(4_i64)), 0_i64);
            l.v104 = ((((l.v104 as u32) as i64) | (0_i64.wrapping_shl(32))) as i128);
            let _ = ({ let _ = l.v75; ({ let _ = l.v6; ({ let _ = (l.v6.wrapping_add(16_i64)); ({ let _ = 0_i64; ({ let _ = (l.v6.wrapping_add(27_i64)); ({ let _ = l.v94; (l.v104 as i64) }) }) }) }) }) });
            let _ = ((l.v82.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), (l.v72 as i64));
            let _ = ((l.v82.wrapping_add(4_i64)), (l.v73 as i64));
            let _ = (l.v82, -1_i64);
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v94 = (l.v6.wrapping_add(29_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v83 = 0_i64;
            l.v84 = l.v93;
            return Some(19);
        }
        19 => {
            let _ = sub_30d440(&[l.v84, l.v83, l.v94]);
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 129 });
        }
        23 => {
            l.v11 = ((l.v2.wrapping_add(144_i64)) as u8);
            return Some(if (((l.v7 as i64) != -11_i64) || ((l.v11 as i64) != 0_i64)) { 24 } else { 29 });
        }
        24 => {
            return Some(if (((l.v11 as i64) | (if ((l.v7 as i64) == -541478725_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            let _ = (l.a1, -1_i64);
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v94 = (l.v101 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v83 = 0_i64;
            l.v84 = l.a1;
            return Some(19);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v12 = (l.v2.wrapping_add(3_i64));
            l.v13 = ((l.v2.wrapping_add(4_i64)) as u64);
            return Some(if ((l.v13 as i64) >= (l.v12.wrapping_add(56_i64))) { 30 } else { 32 });
        }
        30 => {
            return Some(124);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v14 = (l.v12.wrapping_add(48_i64));
            let _ = (0_i64, (l.v14.wrapping_add((24_i64.wrapping_mul((l.v13 as i64))))));
            l.v16 = ((l.v14.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(8_i64)))) as u64);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), (l.v14.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(16_i64)))));
            let _ = ((l.v2.wrapping_add(4_i64)), ((l.v13 as i64).wrapping_add(1_i64)));
            l.v17 = ((l.v2.wrapping_add(2_i64)) as u64);
            l.v18 = (((l.v16 as i64).wrapping_sub((l.v17 as i64))) as u64);
            return Some(if ((l.v16 as i64) > (l.v17 as i64)) { 33 } else { 45 });
        }
        33 => {
            return Some(if ((l.v18 as i64) > (l.v2.wrapping_sub((l.v17 as i64)))) { 34 } else { 38 });
        }
        34 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_18ae00(&[l.v2, (l.v2.wrapping_add(2_i64)), (l.v18 as i64), 1_i64, 1_i64]);
            let _ = (0_i64, 0_i64);
            l.v17 = ((l.v2.wrapping_add(2_i64)) as u64);
            l.v19 = (l.v2.wrapping_add(1_i64));
            l.v20 = (l.v19.wrapping_add((l.v17 as i64)));
            return Some(if ((l.v18 as i64) < 2_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(40);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(43);
        }
        38 => {
            l.v19 = (l.v2.wrapping_add(1_i64));
            l.v20 = (l.v19.wrapping_add((l.v17 as i64)));
            return Some(if ((l.v18 as i64) < 2_i64) { 39 } else { 42 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5af860_part1(l: &mut Locals5AF860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let lseek64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let read = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35c100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (l.v20, 0_i64);
            l.v16 = (((l.v17 as i64).wrapping_add(1_i64)) as u64);
            return Some(46);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (0_i64, 0_i64);
            let _ = memset(&[l.v20, 0_i64, ((l.v18 as i64).wrapping_sub(1_i64))]);
            let _ = (0_i64, 0_i64);
            l.v17 = (((l.v18 as i64).wrapping_add(((l.v17 as i64).wrapping_sub(1_i64)))) as u64);
            l.v20 = ((l.v17 as i64).wrapping_add(l.v19));
            return Some(40);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ((l.v2.wrapping_add(2_i64)), (l.v16 as i64));
            return Some(if (lseek64(&[(l.v2.wrapping_add(10_i64)), 0_i64, 0_i64]) == -1_i64) { 47 } else { 58 });
        }
        47 => {
            l.v32 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = (0_i64, 0_i64);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v85 = ((l.v32.wrapping_shl((32_i64 as u32))) | 2_i64);
            return Some(51);
        }
        51 => {
            let _ = ((l.v107.wrapping_add(0_i64)), l.v85);
            let _ = ((l.v104 as i64), 0_i64);
            let _ = (((l.v104 as i64).wrapping_add(1_i64)), 1_i64);
            l.v105 = 0_i64;
            let _ = ((l.ptr.wrapping_add(1_i64)), 1610612768_i64);
            l.v94 = (l.v104 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(if (sub_35c100(&[l.v107, l.v94]) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v97 as i64), 0_i64, 0_i64]);
            return Some(53);
        }
        53 => {
            l.v87 = ((l.v104 as i64).wrapping_add(1_i64));
            l.v89 = (l.v104 as i64);
            l.v88 = l.v105;
            return Some(if ((((l.v85 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v85 & 3_i64) != 0_i64)) { 54 } else { 55 });
        }
        54 => {
            let _ = (l.v85.wrapping_sub(1_i64));
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = (l.v93, l.v89);
            let _ = ((l.v93.wrapping_add(1_i64)), l.v87);
            let _ = ((l.v93.wrapping_add(2_i64)), l.v88);
            return None;
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v23 = (l.v2.wrapping_add(1_i64));
            return Some(if ((l.v16 as i64) != 0_i64) { 59 } else { 82 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v30 = l.v23;
            l.v31 = (read(&[(l.v2.wrapping_add(10_i64)), l.v23, (l.v16 as i64)]) as u64);
            return Some(if ((l.v31 as i64) == -1_i64) { 61 } else { 67 });
        }
        61 => {
            l.v32 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = (0_i64, 0_i64);
            return Some(63);
        }
        63 => {
            l.v33 = (l.v32 as i8);
            l.v23 = l.v30;
            return Some(if ((l.v33 as i64) == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(50);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(73);
        }
        67 => {
            return Some(if ((l.v31 as i64) == 0_i64) { 68 } else { 70 });
        }
        68 => {
            l.v85 = 0_i64;
            return Some(51);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((l.v16 as i64) < (l.v31 as i64)) { 71 } else { 72 });
        }
        71 => {
            let _ = sub_172550(&[(l.v31 as i64), (l.v16 as i64), (l.v16 as i64), 0_i64]);
            return Some(72);
        }
        72 => {
            l.v23 = (l.v30.wrapping_add((l.v31 as i64)));
            l.v16 = ((l.v16 as i64).wrapping_sub((l.v31 as i64)) as u64);
            return Some(73);
        }
        73 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 60 } else { 74 });
        }
        74 => {
            l.v23 = (l.v2.wrapping_add(1_i64));
            l.v24 = (l.v2.wrapping_add(2_i64));
            l.v25 = (l.v2.wrapping_add(3_i64));
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 75 } else { 81 });
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v26 = (l.v25.wrapping_add(3_i64));
            l.v27 = ((l.v25.wrapping_add(4_i64)) as u64);
            l.v28 = ((if ((l.v24.wrapping_add(((l.v27 as i64).wrapping_add(16_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v29 = (l.v24.wrapping_add(((l.v27 as i64).wrapping_add(16_i64))));
            return Some(if (l.v29 < 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(88);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(90);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5af860_part2(l: &mut Locals5AF860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(86);
        }
        82 => {
            l.v24 = 0_i64;
            l.v25 = (l.v2.wrapping_add(3_i64));
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(76);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v26 = (0_i64.wrapping_add(1_i64));
            l.v27 = (0_i64 as u64);
            l.v28 = ((if ((l.v24.wrapping_add(16_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v29 = (l.v24.wrapping_add(16_i64));
            return Some(if ((l.v24.wrapping_add(16_i64)) < 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = sub_16c9a0(&[l.v22, l.v23, l.v24]);
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v102 = l.v23;
            l.v34 = ((l.v25.wrapping_add(11_i64)) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v24);
            l.v103 = ((l.v34 as i64) as u64);
            return Some(if ((l.v28 as i64) != 0_i64) { 91 } else { 92 });
        }
        91 => {
            l.v35 = 1_i64;
            return Some(96);
        }
        92 => {
            l.v35 = malloc(&[l.v29]);
            return Some(if (l.v35 == 0_i64) { 93 } else { 95 });
        }
        93 => {
            let _ = sub_16c973(&[1_i64, l.v29]);
            return Some(170);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v24 = (l.src.wrapping_add(0_i64));
            l.v34 = ((l.v103 as i64) as u64);
            return Some(96);
        }
        96 => {
            l.v94 = l.v29;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v35);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            return Some(if ((l.v27 as i64) > l.v29) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_18ae00(&[l.v94, 0_i64, (l.v27 as i64), 1_i64, 1_i64]);
            l.v35 = (l.ptr.wrapping_add(0_i64));
            l.v36 = (l.ptr.wrapping_add(1_i64));
            return Some(102);
        }
        98 => {
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            return Some(if ((l.v27 as i64) == 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(103);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v38 = l.v35;
            let _ = memcpy(&[(l.v36.wrapping_add(l.v35)), l.v26, (l.v27 as i64)]);
            l.v34 = ((l.v103 as i64) as u64);
            l.v24 = (l.src.wrapping_add(0_i64));
            l.v35 = l.v38;
            l.v37 = l.v36;
            return Some(103);
        }
        103 => {
            l.v39 = (l.v37.wrapping_add((l.v27 as i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v39);
            return Some(if ((l.v34 as i64) <= l.v24) { 104 } else { 106 });
        }
        104 => {
            return Some(129);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v55 = l.v94;
            l.a1 = l.v93;
            return Some(if (l.v94 != -1_i64) { 108 } else { 123 });
        }
        108 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v35);
            l.v56 = (l.v2.wrapping_add(11_i64));
            l.v57 = l.v100;
            return Some(if (({ let _ = l.v56; l.v39 }) < 0_i64) { 109 } else { 113 });
        }
        109 => {
            l.v90 = malloc(&[24_i64]);
            return Some(if (l.v90 == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(171);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = qmemcpy(&[l.v90, ("packet allocation failed".as_ptr() as i64), 24_i64]);
            let _ = (l.v93, 24_i64);
            let _ = ((l.v93.wrapping_add(1_i64)), l.v90);
            let _ = ((l.v93.wrapping_add(2_i64)), 24_i64);
            return Some(119);
        }
        113 => {
            let _ = memcpy(&[(l.v56.wrapping_add(24_i64)), (l.src.wrapping_add(0_i64)), l.v39]);
            let _ = ((l.v56.wrapping_add(8_i64)), (l.v2.wrapping_add(4_i64)));
            l.v58 = l.v2;
            l.v59 = (({ let _ = (l.v2.wrapping_add(10_i64)); l.v56 }) as i32);
            l.v104 = ((((((l.v104 as i64) >> 32) << 32) | (((l.v59 as i64) as u32) as i64))) as i128);
            let _ = l.v56;
            return Some(if (((l.v59 as i64) >= 0_i64) || ((l.v59 as i64) == -11_i64)) { 114 } else { 118 });
        }
        114 => {
            l.v28 = ((if (l.v55 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v4 = l.v100;
            l.v2 = l.v58;
            l.a1 = l.v93;
            return Some(if (!((l.v28 as i64) != 0_i64)) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[(l.src.wrapping_add(0_i64))]);
            return Some(116);
        }
        116 => {
            return Some(125);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v94 = (l.v104 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[l.v93, 0_i64, l.v94]);
            return Some(119);
        }
        119 => {
            return Some(if (l.v55 != 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5af860_part3(l: &mut Locals5AF860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = free(&[(l.src.wrapping_add(0_i64))]);
            return Some(121);
        }
        121 => {
            return None;
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v5 = (l.v2.wrapping_add(10_i64));
            l.v4 = l.v100;
            return Some(124);
        }
        124 => {
            let _ = ({ let _ = l.v5; 0_i64 });
            let _ = ((l.v2.wrapping_add(144_i64)), 1_i64);
            return Some(125);
        }
        125 => {
            l.v5 = (l.v2.wrapping_add(10_i64));
            l.v6 = (l.v2.wrapping_add(12_i64));
            l.v7 = (({ let _ = l.v5; l.v6 }) as i32);
            l.v101 = ((l.v7 as i64) as i32);
            return Some(if ((l.v7 as i64) == 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(2);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(22);
        }
        129 => {
            l.v99 = l.v2;
            l.v40 = (((l.v34 as i64) & 3_i64) as u64);
            l.v41 = (((l.v34 as i64) & -4_i64) as u64);
            l.v42 = l.v102;
            l.v106 = (l.v102.wrapping_add(3_i64));
            l.v43 = ((l.v34 as i64) as u64);
            l.v44 = (0_i64 as u64);
            return Some(130);
        }
        130 => {
            return Some(if true { 131 } else { 164 });
        }
        131 => {
            return Some(if ((l.v43 as i64) < (l.v44 as i64)) { 132 } else { 133 });
        }
        132 => {
            let _ = sub_172550(&[(l.v44 as i64), (l.v43 as i64), l.v24, 0_i64]);
            return Some(133);
        }
        133 => {
            return Some(if ((l.v34 as i64) == 0_i64) { 134 } else { 136 });
        }
        134 => {
            l.v50 = (0_i64 as u64);
            return Some(148);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if ((l.v34 as i64) < 4_i64) { 137 } else { 142 });
        }
        137 => {
            l.v49 = 0_i64;
            l.v50 = (0_i64 as u64);
            return Some(138);
        }
        138 => {
            l.v51 = (l.v42.wrapping_add(((l.v44 as i64).wrapping_add(l.v49))));
            l.v52 = 0_i64;
            return Some(139);
        }
        139 => {
            l.v50 = (((l.v51.wrapping_add(0_i64)) | ((l.v50 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(if ((l.v40 as i64) != l.v52) { 139 } else { 140 });
        }
        140 => {
            return Some(148);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v49 = 0_i64;
            l.v50 = (0_i64 as u64);
            return Some(143);
        }
        143 => {
            l.v50 = (((l.v106.wrapping_add(((l.v44 as i64).wrapping_add(l.v49)))) | ((((l.v106.wrapping_add((((l.v44 as i64).wrapping_sub(2_i64)).wrapping_add(l.v49)))) | (((l.v50 as i64).wrapping_shl((16_i64 as u32))) | ((l.v106.wrapping_add((((l.v44 as i64).wrapping_sub(3_i64)).wrapping_add(l.v49)))).wrapping_shl((8_i64 as u32))))).wrapping_shl((16_i64 as u32))) | ((l.v106.wrapping_add((((l.v44 as i64).wrapping_sub(1_i64)).wrapping_add(l.v49)))).wrapping_shl((8_i64 as u32))))) as u64);
            l.v49 = (l.v49 as i64).wrapping_add(4_i64);
            return Some(if ((l.v41 as i64) != l.v49) { 143 } else { 144 });
        }
        144 => {
            return Some(if ((l.v40 as i64) != 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(138);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v44 = (((l.v43 as i64).wrapping_add((l.v50 as i64))) as u64);
            return Some(if (((if ((l.v43 as i64) as u64).overflowing_add((l.v50 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || ((l.v44 as i64) > l.v24)) { 149 } else { 151 });
        }
        149 => {
            return Some(164);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if ((l.v94.wrapping_sub(l.v39)) <= 3_i64) { 152 } else { 153 });
        }
        152 => {
            l.v53 = l.v39;
            l.v54 = ((l.v43 as i64) as u64);
            let _ = sub_18ae00(&[l.v94, l.v53, 4_i64, 1_i64, 1_i64]);
            l.v43 = ((l.v54 as i64) as u64);
            l.v34 = ((l.v103 as i64) as u64);
            l.v24 = (l.src.wrapping_add(0_i64));
            l.v42 = l.v102;
            l.v35 = (l.ptr.wrapping_add(0_i64));
            l.v39 = (l.ptr.wrapping_add(1_i64));
            return Some(153);
        }
        153 => {
            let _ = ((l.v39.wrapping_add(l.v35)), 16777216_i64);
            l.v47 = (l.v39.wrapping_add(4_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v47);
            return Some(if ((l.v50 as i64) > (l.v94.wrapping_sub(l.v47))) { 154 } else { 155 });
        }
        154 => {
            l.v45 = l.v47;
            l.v46 = ((l.v43 as i64) as u64);
            let _ = sub_18ae00(&[l.v94, l.v45, (l.v50 as i64), 1_i64, 1_i64]);
            l.v43 = ((l.v46 as i64) as u64);
            l.v42 = l.v102;
            l.v47 = (l.ptr.wrapping_add(1_i64));
            return Some(159);
        }
        155 => {
            return Some(if ((l.v50 as i64) == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(160);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v48 = (l.ptr.wrapping_add(0_i64));
            let _ = memcpy(&[(l.v47.wrapping_add((l.ptr.wrapping_add(0_i64)))), (l.v42.wrapping_add((l.v43 as i64))), (l.v50 as i64)]);
            l.v34 = ((l.v103 as i64) as u64);
            l.v24 = (l.src.wrapping_add(0_i64));
            l.v35 = l.v48;
            l.v42 = l.v102;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x5af860 | source=crates/kr-app/src/play/vdec/linux.rs:124 | blocks=160..172
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5af860_part4(l: &mut Locals5AF860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5b0370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v39 = (l.v47.wrapping_add((l.v50 as i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v39);
            l.v43 = (((l.v34 as i64).wrapping_add((l.v44 as i64))) as u64);
            return Some(if (((l.v34 as i64).wrapping_add((l.v44 as i64))) > l.v24) { 161 } else { 163 });
        }
        161 => {
            l.v35 = (l.ptr.wrapping_add(0_i64));
            l.v2 = l.v99;
            return Some(107);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(130);
        }
        164 => {
            l.v86 = malloc(&[18_i64]);
            return Some(if (l.v86 != 0_i64) { 165 } else { 169 });
        }
        165 => {
            l.v87 = l.v86;
            let _ = qmemcpy(&[l.v86, ("truncated NAL unit".as_ptr() as i64), 18_i64]);
            return Some(if (l.v94 != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(167);
        }
        167 => {
            l.v88 = 18_i64;
            l.v89 = 18_i64;
            return Some(56);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = sub_16c973(&[1_i64, 18_i64]);
            return Some(171);
        }
        171 => {
            l.v92 = (sub_16c973(&[1_i64, 24_i64]) as f64);
            let _ = sub_5b0370(&[(l.v92 as i64)]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5af860 | size=2832B | source=crates/kr-app/src/play/vdec/linux.rs:124
// attributed_module=kr_app::play::vdec::linux | attr_crate=kr-app | attr_source=crates/kr-app/src/play/vdec/linux.rs:124 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5af860(mut a1: i64, mut a2: i64) {
    let mut l = Locals5AF860 {
        a1,
        a2,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v11: 0_u8,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: false,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i8,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i32,
        v6: 0_i64,
        v61: 0_u32,
        v62: 0_u32,
        v63: 0_i32,
        v64: 0_i32,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i32,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_u32,
        v73: 0_u32,
        v74: 0_u32,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_u64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i128,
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
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0.0_f64,
        v93: 0_i64,
        v94: 0_i64,
        v96: 0_i64,
        v97: 0_i8,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5af860_part0(&mut l, _pc),
            1 => sub_5af860_part1(&mut l, _pc),
            2 => sub_5af860_part2(&mut l, _pc),
            3 => sub_5af860_part3(&mut l, _pc),
            4 => sub_5af860_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x5b25a0 | size=736B | source=crates/kr-app/src/play/vdec/linux.rs:579
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5b25a0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i32 = 0_i32;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v20: u64 = 0_u64;
    let mut v21: i32 = 0_i32;
    let mut v23: i64 = 0_i64;
    let mut v24: u64 = 0_u64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i32 = 0_i32;
    let mut v30: i32 = 0_i32;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: u64 = 0_u64;
    let mut v43: i32 = 0_i32;
    let mut v44: i32 = 0_i32;
    let mut v45: i16 = 0_i16;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
                v32 = a4;
                v7 = a2;
                v8 = (a2.wrapping_add(5_i64));
                _pc = if (v8 != 0_i64) { 1 } else { 40 };
            }
            1 => {
                let _ = ((a2.wrapping_add(5_i64)), 0_i64);
                _pc = 2;
            }
            2 => {
                let _ = (0_i64, (v7.wrapping_add(88_i64)));
                v11 = v8;
                v12 = v10(&[v11, 0_i64]);
                v29 = (0_i64 as i32);
                v30 = (0_i64 as i32);
                _pc = if ((v12 == 0_i64) || ({ let _ = ({ v13 = v12; (v13 as i64) }); (({ let _ = v12; ({ let _ = ("width".as_ptr() as i64); (v29 as i64) }) }) == 0_i64) })) { 3 } else { 6 };
            }
            3 => {
                let _ = v8;
                v38 = (0_i64 as i128);
                v37 = (0_i64 as i128);
                v36 = (0_i64 as i128);
                v35 = (0_i64 as i128);
                v34 = (0_i64 as i128);
                v33 = (0_i64 as i128);
                v39 = 0_i64;
                _pc = 4;
            }
            4 => {
                let _ = v8;
                let _ = ((a1.wrapping_add(8_i64)), 1_i64);
                _pc = 47;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v14 = (({ let _ = v13; ({ let _ = ("height".as_ptr() as i64); (v30 as i64) }) }) as i32);
                v15 = v8;
                v38 = (0_i64 as i128);
                v37 = (0_i64 as i128);
                v36 = (0_i64 as i128);
                v35 = (0_i64 as i128);
                v34 = (0_i64 as i128);
                v33 = (0_i64 as i128);
                v39 = 0_i64;
                _pc = if ((v14 as i64) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 4;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((v29 as i64) <= 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = if (v15 == 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 4;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if ((v30 as i64) <= 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 4;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v16 = v15;
                _pc = if (({ let _ = v15; ({ let _ = (v33 as i64); 1_i64 }) }) == 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 4;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((v30 as i64) == 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = sub_172870(&[0_i64]);
                _pc = 23;
            }
            23 => {
                v18 = v16;
                _pc = if ((((v30 as i64) | ((v34 as i64).wrapping_add(1_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 24 } else { 28 };
            }
            24 => {
                v19 = (({ let _d = (v30 as i64); if _d == 0 { 0_i64 } else { ((v34 as i64).wrapping_add(1_i64)).wrapping_rem(_d) } }) as u64);
                v20 = (({ let _d = (v30 as i64); if _d == 0 { 0_i64 } else { ((v34 as i64).wrapping_add(1_i64)).wrapping_div(_d) } }) as u64);
                v21 = ((v29 as i64) as i32);
                _pc = if ((v20 as i64) < (4_i64.wrapping_mul((v29 as i64)))) { 25 } else { 27 };
            }
            25 => {
                _pc = 30;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 33;
            }
            28 => {
                v19 = (({ let _d = (v30 as i64); if _d == 0 { 0_i64 } else { DWORD2(&[(v34 as i64)]).wrapping_rem(_d) } }) as u64);
                v20 = (({ let _d = (v30 as i64); if _d == 0 { 0_i64 } else { DWORD2(&[(v34 as i64)]).wrapping_div(_d) } }) as u64);
                v21 = ((v29 as i64) as i32);
                _pc = if ((v20 as i64) < (4_i64.wrapping_mul((v29 as i64)))) { 29 } else { 32 };
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = ({ let _ = v18; ({ let _ = (v33 as i64); (v19 as i64) }) });
                _pc = 4;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v23 = (a2.wrapping_add(1_i64));
                v24 = ((v23.wrapping_add(80_i64)) as u64);
                _pc = if ((v24 as i64) == 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_172890(&[0_i64, (v17 as i64)]);
                _pc = 35;
            }
            35 => {
                v25 = (v23.wrapping_add(72_i64));
                v26 = ((a2.wrapping_add(6_i64)) as u64);
                v31 = ((v26 as i64) as u64);
                _pc = if ((((v24 as i64) | (v26 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 36 } else { 37 };
            }
            36 => {
                v27 = (({ let _d = (v24 as i64); if _d == 0 { 0_i64 } else { (v26 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 38;
            }
            37 => {
                v27 = (({ let _d = (v24 as i64); if _d == 0 { 0_i64 } else { (v26 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 38;
            }
            38 => {
                v28 = (v25.wrapping_add((8_i64.wrapping_mul((v27 as i64)))));
                v40 = ((v34 as i64) as i128);
                v41 = v28;
                v42 = ((v20 as i64) as u64);
                v43 = ((v21 as i64) as i32);
                v44 = ((v30 as i64) as i32);
                v45 = (0_i64 as i16);
                let _ = ({ let _ = a3; (v40 as i64) });
                let _ = ((a2.wrapping_add(6_i64)), ((v31 as i64).wrapping_add(1_i64)));
                v18 = v16;
                _pc = 30;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v9 = (a2.wrapping_add(4_i64));
                v8 = ({ let _ = v9; 5000000000_i64 });
                _pc = if (v8 != 0_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 2;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = if (v9 == 0_i64) { 44 } else { 46 };
            }
            44 => {
                let _ = sub_5af750(&[a1, v7, (a2.wrapping_add(3_i64))]);
                return a1;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                let _ = ((a1.wrapping_add(8_i64)), 0_i64);
                _pc = 47;
            }
            47 => {
                let _ = (a1, -1_i64);
                return a1;
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x5b0370 | size=30B | source=crates/kr-app/src/play/vdec/linux.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5b0370(mut a1: u64) -> i64 {
    #[allow(non_snake_case)]
    let malloc = |size: u64| -> i64 {
        let len = size as usize;
        if len == 0 {
            return std::ptr::NonNull::<u8>::dangling().as_ptr() as usize as i64;
        }
        let Ok(layout) = std::alloc::Layout::from_size_align(len, 8) else {
            return 0_i64;
        };
        let ptr = unsafe { std::alloc::alloc(layout) };
        ptr as usize as i64
    };
    #[allow(non_snake_case)]
    let sub_16c986 = |align: i64, size: u64| -> ! {
        panic!("allocation failed: align={} size={}", align, size);
    };
    let result = malloc(a1);
    if result == 0_i64 {
        sub_16c986(8_i64, a1);
    }
    result
}

#[cfg(test)]
mod vdec_linux_lifted_tests {
    use super::*;

    #[test]
    fn test_0x5b0370_alloc_nonzero_and_dealloc() {
        let ptr = sub_5b0370(64);
        assert_ne!(ptr, 0);
        unsafe {
            let p = ptr as usize as *mut u8;
            std::ptr::write_bytes(p, 0xA5, 64);
            assert_eq!(*p.add(63), 0xA5);
            let layout = std::alloc::Layout::from_size_align(64, 8).unwrap();
            std::alloc::dealloc(p, layout);
        }
    }

    #[test]
    fn test_0x5b0370_alloc_zero_returns_non_null() {
        let ptr = sub_5b0370(0);
        assert_ne!(ptr, 0);
    }
}

// evidence=ida-playable | addr=0x5b0390 | size=127B | source=crates/kr-app/src/play/vdec/linux.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5b0390(mut a1: i64) {
    let mut v3: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
    let _ = (0_i64, (a1.wrapping_add(72_i64)));
    v3 = (a1.wrapping_add(104_i64));
    if (v3 != 0_i64) {
        let _ = ({ let _ = ((0_i64.wrapping_add(17_i64)), [v3]); 0_i64 });
    }
    let _ = ({ let _ = ((0_i64.wrapping_add(12_i64)), [(a1.wrapping_add(96_i64))]); 0_i64 });
    let _ = ({ let _ = ((0_i64.wrapping_add(8_i64)), [(a1.wrapping_add(88_i64))]); 0_i64 });
    let _ = ({ let _ = ((0_i64.wrapping_add(3_i64)), [(a1.wrapping_add(80_i64))]); 0_i64 });
    if (_InterlockedDecrement64(&[(a1.wrapping_add(24_i64))]) == 0_i64) {
        let _ = sub_5af210(&[(a1.wrapping_add(24_i64))]);
    }
    let _ = close(&[(a1.wrapping_add(40_i64))]);
    if (a1 != 0_i64) {
        let _ = free(&[(a1.wrapping_add(8_i64))]);
    }
    if ((a1.wrapping_add(48_i64)) != 0_i64) {
        let _ = free(&[(a1.wrapping_add(56_i64))]);
    }
}
