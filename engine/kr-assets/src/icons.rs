// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/icons.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x991df0 | source=crates/kr-assets/src/icons.rs:19 | blocks=79 | chunks=2
#[allow(dead_code)]
struct Locals991DF0 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    ptr: i64,
    v10: u64,
    v11: i64,
    v12: i64,
    v13: u64,
    v14: u64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: i8,
    v25: i64,
    v27: i64,
    v28: i64,
    v29: i32,
    v30: i64,
    v31: i64,
    v6: i64,
    v7: i64,
    v8: f64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/2 | addr=0x991df0 | source=crates/kr-assets/src/icons.rs:19 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_991df0_part0(l: &mut Locals991DF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ((l.v28.wrapping_add(0_i64)), l.a3);
            let _ = ((l.v28.wrapping_add(1_i64)), l.a4);
            let _ = ((l.v31.wrapping_add(0_i64)), l.v28);
            let _ = ((l.v31.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v6 = l.ptr;
            l.v7 = l.v27;
            let _ = sub_351dc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if ((l.v29 as i64) == 1_i64) { 1 } else { 73 });
        }
        1 => {
            l.v9 = ((l.v30.wrapping_add(l.v7)) as u64);
            return Some(if ((l.v9 as i64) != 0_i64) { 2 } else { 12 });
        }
        2 => {
            return Some(if ((l.a2 as i64) <= (l.v9 as i64)) { 3 } else { 7 });
        }
        3 => {
            return Some(if ((l.a2 as i64) != (l.v9 as i64)) { 4 } else { 6 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_1726a0(&[l.a1, (l.a2 as i64), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            return Some(11);
        }
        7 => {
            return Some(if ((l.a1.wrapping_add((l.v9 as i64))) <= -65_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(5);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v10 = (((l.a2 as i64).wrapping_sub((l.v9 as i64))) as u64);
            l.v11 = (l.a1.wrapping_add((l.v9 as i64)));
            l.v12 = (l.a1.wrapping_add(((l.v9 as i64).wrapping_add(8_i64))));
            l.v13 = (0_i64 as u64);
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 62 });
        }
        15 => {
            l.v14 = (((l.v10 as i64).wrapping_sub((l.v13 as i64))) as u64);
            l.v15 = (l.v11.wrapping_add((l.v13 as i64)));
            return Some(if (((l.v10 as i64).wrapping_sub((l.v13 as i64))) > 15_i64) { 16 } else { 45 });
        }
        16 => {
            l.v17 = ((((l.v15.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v15)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 17 } else { 27 });
        }
        17 => {
            l.v16 = 0_i64;
            return Some(18);
        }
        18 => {
            return Some(if ((l.v15.wrapping_add(l.v16)) != 34_i64) { 19 } else { 26 });
        }
        19 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 20 } else { 25 });
        }
        20 => {
            l.v18 = (((l.v14 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v17 as i64) <= ((l.v14 as i64).wrapping_sub(16_i64))) { 21 } else { 23 });
        }
        21 => {
            return Some(28);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(34);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(18);
        }
        26 => {
            return Some(44);
        }
        27 => {
            l.v18 = (((l.v14 as i64).wrapping_sub(16_i64)) as u64);
            l.v17 = (0_i64 as u64);
            return Some(28);
        }
        28 => {
            l.v19 = (l.v12.wrapping_add(((l.v17 as i64).wrapping_add((l.v13 as i64)))));
            return Some(29);
        }
        29 => {
            return Some(if ((((l.v19 ^ 2459565876494606882_i64) | (72340172838076672_i64.wrapping_sub((l.v19 ^ 2459565876494606882_i64)))) & (((l.v19.wrapping_sub(1_i64)) | (72340172838076672_i64.wrapping_sub(((l.v19.wrapping_sub(1_i64)) ^ 2459565876494606882_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v17 = ((l.v17 as i64).wrapping_add(16_i64) as u64);
            l.v19 = (l.v19 as i64).wrapping_add(2_i64);
            return Some(if ((l.v17 as i64) <= (l.v18 as i64)) { 29 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((l.v14 as i64) == (l.v17 as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(74);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v20 = 0_i64;
            return Some(38);
        }
        38 => {
            return Some(if ((l.v11.wrapping_add(((l.v17 as i64).wrapping_add(((l.v13 as i64).wrapping_add(l.v20)))))) != 34_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (((l.v10 as i64).wrapping_sub(((l.v17 as i64).wrapping_sub((l.v13 as i64))))) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x991df0 | source=crates/kr-assets/src/icons.rs:19 | blocks=40..79
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_991df0_part1(l: &mut Locals991DF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(74);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(38);
        }
        43 => {
            l.v16 = ((l.v17 as i64).wrapping_add(l.v20));
            return Some(44);
        }
        44 => {
            return Some(55);
        }
        45 => {
            return Some(if ((l.v10 as i64) == (l.v13 as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(74);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v16 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if ((l.v15.wrapping_add(l.v16)) != 34_i64) { 50 } else { 54 });
        }
        50 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(74);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(49);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v21 = ((l.v16.wrapping_add(((l.v13 as i64).wrapping_add(1_i64)))) as u64);
            l.v22 = (((l.v13 as i64).wrapping_add(l.v16)) as u64);
            return Some(if ((l.v22 as i64) < (l.v10 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(62);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v13 = ((l.v21 as i64) as u64);
            return Some(if ((l.v21 as i64) > (l.v10 as i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(74);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(14);
        }
        62 => {
            l.v23 = ((l.v11.wrapping_add((l.v22 as i64))) as i8);
            return Some(if ((l.v21 as i64) > (l.v10 as i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(66);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v13 = ((l.v21 as i64) as u64);
            return Some(if ((l.v23 as i64) != 34_i64) { 13 } else { 66 });
        }
        66 => {
            return Some(if ((l.v23 as i64) == 34_i64) { 67 } else { 72 });
        }
        67 => {
            return Some(if (l.v25 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            l._ret = l.v11;
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(76);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v11 = 0_i64;
            return Some(if (l.v25 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = free(&[0_i64]);
            return Some(77);
        }
        77 => {
            l._ret = l.v11;
            return None;
        }
        78 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x991df0 | size=600B | source=crates/kr-assets/src/icons.rs:19
// attributed_module=kr_assets::icons | attr_crate=kr-assets | attr_source=crates/kr-assets/src/icons.rs:19 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_991df0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i64) -> i64 {
    let mut l = Locals991DF0 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i8,
        v25: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i32,
        v30: 0_i64,
        v31: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0.0_f64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_991df0_part0(&mut l, _pc),
            1 => sub_991df0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=363 | chunks=10
#[allow(dead_code)]
struct Locals990E10 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: f64,
    a6: f64,
    i: i64,
    j: u64,
    n: u64,
    na: u64,
    nb: u64,
    nc: u64,
    nd: i64,
    ptr: i64,
    result: i64,
    si128: i128,
    size: i64,
    src: i64,
    srca: i64,
    srcb: i64,
    srcc: i64,
    srcd: i64,
    srce: i64,
    srcf: i64,
    srcg: i64,
    v10: u64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i64,
    v105: i8,
    v106: i64,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: u64,
    v112: i128,
    v113: i128,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v12: i8,
    v13: u64,
    v132: i8,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i128,
    v146: i128,
    v147: i64,
    v148: i128,
    v149: i64,
    v15: i64,
    v150: i128,
    v152: i128,
    v153: i64,
    v154: u64,
    v155: i64,
    v156: i128,
    v157: i64,
    v158: u64,
    v16: i64,
    v161: i128,
    v162: i64,
    v17: f64,
    v18: i64,
    v19: u64,
    v20: u64,
    v21: f64,
    v22: u64,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: u64,
    v35: i8,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: f64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: f64,
    v47: i64,
    v48: u64,
    v49: u64,
    v50: i64,
    v52: u64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i8,
    v58: i64,
    v59: f64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: u64,
    v78: i64,
    v79: u64,
    v8: f64,
    v80: i128,
    v81: i128,
    v83: i64,
    v84: u64,
    v85: i128,
    v87: u64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i32,
    v91: i32,
    v92: bool,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part0(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v145;
            // __m256i v160;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = ((l.v7 as i64), __readfsqword(&[4294967272_i64]));
            let _ = (((l.v7 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(3);
        }
        2 => {
            let _ = ((l.v7 as i64), sub_1846ab0(&[l.a1, l.a2, l.a3, l.a4, (l.a5 as i64), (l.a6 as i64)]));
            let _ = __writefsqword(&[4294967280_i64, ((l.v7 as i64).wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(3);
        }
        3 => {
            let _ = __writefsqword(&[4294967272_i64, ((l.v7 as i64).wrapping_add(1_i64))]);
            l.v150 = (0_i64 as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v152 = ((l.v7 as i64) as i128);
            let _ = sub_351dc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            l.v9 = (0_i64 as u64);
            return Some(if (((l.v144 as i64).wrapping_add(0_i64)) != 0_i64) { 4 } else { 5 });
        }
        4 => {
            l.v9 = ((((l.v144 as i64).wrapping_add(1_i64)).wrapping_add(3_i64)) as u64);
            return Some(5);
        }
        5 => {
            return Some(if ((l.v9 as i64) != 0_i64) { 6 } else { 16 });
        }
        6 => {
            return Some(if ((l.v9 as i64) >= 4611_i64) { 7 } else { 11 });
        }
        7 => {
            return Some(if ((l.v9 as i64) != 4611_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(if ((0_i64.wrapping_add((l.v9 as i64))) <= -65_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(9);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v155 = l.a1;
            l.v10 = ((4611_i64.wrapping_sub((l.v9 as i64))) as u64);
            l.v11 = (0_i64.wrapping_add((l.v9 as i64)));
            l.v143 = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if (2_i64 != 0_i64) { 19 } else { 361 });
        }
        19 => {
            l.v16 = l.v11;
            let _ = sub_351dc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if (((l.v144 as i64).wrapping_add(0_i64)) == 1_i64) { 20 } else { 359 });
        }
        20 => {
            l.v18 = ((l.v144 as i64).wrapping_add(1_i64));
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) != 0_i64) { 21 } else { 31 });
        }
        21 => {
            return Some(if ((l.v10 as i64) <= ((l.v144 as i64).wrapping_add(1_i64))) { 22 } else { 26 });
        }
        22 => {
            return Some(if ((l.v10 as i64) != ((l.v144 as i64).wrapping_add(1_i64))) { 23 } else { 25 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            return Some(30);
        }
        26 => {
            return Some(if ((l.v16.wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))) < -64_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(24);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v19 = (((l.v10 as i64).wrapping_sub(((l.v144 as i64).wrapping_add(1_i64)))) as u64);
            l.v20 = ((l.v16.wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))) as u64);
            let _ = sub_351dc0(&[0_i64, (0_i64.wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))), 0_i64, 0_i64, 0_i64]);
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if (((l.v144 as i64).wrapping_add(0_i64)) != 0_i64) { 32 } else { 358 });
        }
        32 => {
            l.v22 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) != 0_i64) { 33 } else { 46 });
        }
        33 => {
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) >= (l.v19 as i64)) { 34 } else { 38 });
        }
        34 => {
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) != (l.v19 as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(40);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(42);
        }
        38 => {
            return Some(if (((l.v20 as i64).wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))) < -64_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part1(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_1726a0(&[(0_i64.wrapping_add(l.v18)), 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v23 = ((((l.v144 as i64).wrapping_add(1_i64)).wrapping_add(9_i64)) as u64);
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) == -9_i64) { 43 } else { 45 });
        }
        43 => {
            l.v24 = (0_i64 as u64);
            return Some(57);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(47);
        }
        46 => {
            l.v23 = (9_i64 as u64);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v23 as i64) >= (l.v19 as i64)) { 48 } else { 53 });
        }
        48 => {
            l.v24 = ((l.v19 as i64) as u64);
            return Some(if ((l.v23 as i64) == (l.v19 as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(57);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_1726a0(&[(0_i64.wrapping_add(l.v18)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(53);
        }
        53 => {
            return Some(if (((l.v20 as i64).wrapping_add((l.v23 as i64))) < -64_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(52);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v24 = ((l.v23 as i64) as u64);
            return Some(57);
        }
        57 => {
            l.v10 = (((l.v19 as i64).wrapping_sub((l.v24 as i64))) as u64);
            l.v135 = ((l.v20 as i64).wrapping_add((l.v24 as i64)));
            l.n = ((l.v16.wrapping_add((l.v18.wrapping_add(8_i64)))) as u64);
            l.v25 = (0_i64 as u64);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if true { 60 } else { 101 });
        }
        60 => {
            l.v26 = ((((l.v144 as i64).wrapping_add(1_i64)).wrapping_sub((l.v25 as i64))) as u64);
            l.v27 = (((l.v25 as i64).wrapping_add((l.v20 as i64))) as u64);
            return Some(if ((((l.v144 as i64).wrapping_add(1_i64)).wrapping_sub((l.v25 as i64))) <= 15_i64) { 61 } else { 72 });
        }
        61 => {
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) == (l.v25 as i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(98);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v28 = 0_i64;
            return Some(65);
        }
        65 => {
            return Some(if (((l.v27 as i64).wrapping_add(l.v28)) != 62_i64) { 66 } else { 70 });
        }
        66 => {
            return Some(if ((l.v26 as i64) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(98);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(65);
        }
        70 => {
            return Some(92);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v29 = (((((l.v27 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v27 as i64))) as u64);
            return Some(if ((l.v29 as i64) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(101);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v30 = (((l.v26 as i64).wrapping_sub(16_i64)) as u64);
            l.v29 = (0_i64 as u64);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if ((((((l.n as i64).wrapping_add(((l.v25 as i64).wrapping_add((l.v29 as i64))))) ^ 4485090715960753726_i64) | (72340172838076672_i64.wrapping_sub((((l.n as i64).wrapping_add(((l.v25 as i64).wrapping_add((l.v29 as i64))))) ^ 4485090715960753726_i64)))) & ((((l.n as i64).wrapping_add(((l.v25 as i64).wrapping_add(((l.v29 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub((((l.n as i64).wrapping_add(((l.v25 as i64).wrapping_add(((l.v29 as i64).wrapping_sub(8_i64)))))) ^ 4485090715960753726_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(81);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part2(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v29 = ((l.v29 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v29 as i64) <= (l.v30 as i64)) { 76 } else { 81 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if ((l.v26 as i64) == (l.v29 as i64)) { 83 } else { 85 });
        }
        83 => {
            l.v13 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            return Some(120);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v32 = (((l.v29 as i64).wrapping_add((l.v27 as i64))) as u64);
            l.v33 = 0_i64;
            return Some(86);
        }
        86 => {
            return Some(if (((l.v32 as i64).wrapping_add(l.v33)) != 62_i64) { 87 } else { 91 });
        }
        87 => {
            return Some(if ((((l.v144 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v29 as i64).wrapping_sub((l.v25 as i64))))) == 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(98);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(86);
        }
        91 => {
            l.v28 = ((l.v29 as i64).wrapping_add(l.v33));
            return Some(92);
        }
        92 => {
            l.v34 = ((l.v28.wrapping_add(((l.v25 as i64).wrapping_add(1_i64)))) as u64);
            l.v13 = (((l.v25 as i64).wrapping_add(l.v28)) as u64);
            return Some(if ((l.v13 as i64) < ((l.v144 as i64).wrapping_add(1_i64))) { 93 } else { 95 });
        }
        93 => {
            return Some(114);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v25 = ((l.v34 as i64) as u64);
            return Some(if ((l.v34 as i64) > ((l.v144 as i64).wrapping_add(1_i64))) { 97 } else { 100 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v13 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            return Some(120);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(59);
        }
        101 => {
            l.v31 = 0_i64;
            return Some(102);
        }
        102 => {
            return Some(if (((l.v27 as i64).wrapping_add(l.v31)) != 62_i64) { 103 } else { 110 });
        }
        103 => {
            return Some(if ((l.v29 as i64) == 0_i64) { 104 } else { 109 });
        }
        104 => {
            l.v30 = (((l.v26 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v29 as i64) > ((l.v26 as i64).wrapping_sub(16_i64))) { 105 } else { 107 });
        }
        105 => {
            return Some(82);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(77);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(102);
        }
        110 => {
            l.v34 = ((l.v31.wrapping_add(((l.v25 as i64).wrapping_add(1_i64)))) as u64);
            l.v13 = (((l.v25 as i64).wrapping_add(l.v31)) as u64);
            return Some(if ((l.v13 as i64) >= ((l.v144 as i64).wrapping_add(1_i64))) { 111 } else { 113 });
        }
        111 => {
            return Some(96);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v35 = (((l.v20 as i64).wrapping_add((l.v13 as i64))) as i8);
            return Some(if ((l.v34 as i64) > ((l.v144 as i64).wrapping_add(1_i64))) { 115 } else { 117 });
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v25 = ((l.v34 as i64) as u64);
            return Some(if ((l.v35 as i64) != 62_i64) { 58 } else { 118 });
        }
        118 => {
            return Some(if ((l.v35 as i64) == 62_i64) { 119 } else { 133 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part3(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_991df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v13 as i64) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            l.v12 = (1_i64 as i8);
            l.v13 = (0_i64 as u64);
            return Some(135);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if ((l.v13 as i64) >= ((l.v144 as i64).wrapping_add(1_i64))) { 124 } else { 128 });
        }
        124 => {
            return Some(if ((l.v13 as i64) == ((l.v144 as i64).wrapping_add(1_i64))) { 125 } else { 127 });
        }
        125 => {
            return Some(134);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(132);
        }
        128 => {
            return Some(if (((l.v20 as i64).wrapping_add((l.v13 as i64))) > -65_i64) { 129 } else { 131 });
        }
        129 => {
            l.v12 = (0_i64 as i8);
            return Some(135);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = sub_1726a0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v12 = (0_i64 as i8);
            l.v13 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            return Some(135);
        }
        135 => {
            l.v14 = sub_991df0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v11 = l.v135;
            return Some(if (l.v14 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(18);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v142 = l.v14;
            l.size = l.v15;
            l.v37 = sub_991df0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v37 == 0_i64) { 139 } else { 140 });
        }
        139 => {
            l.v37 = 0_i64;
            l.v36 = 9_i64;
            return Some(140);
        }
        140 => {
            return Some(if (l.v36 < 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(302);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if (l.v36 != 0_i64) { 144 } else { 150 });
        }
        144 => {
            l.src = l.v37;
            l.na = (l.v36 as u64);
            l.v41 = malloc(&[0_i64]);
            return Some(if (l.v41 != 0_i64) { 145 } else { 147 });
        }
        145 => {
            l.v42 = l.src;
            l.srce = l.v41;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v43 = l.srce;
            l.v36 = (l.na as i64);
            return Some(151);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(148);
        }
        148 => {
            l.v40 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(149);
        }
        149 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(150);
        }
        150 => {
            l.v43 = 1_i64;
            return Some(151);
        }
        151 => {
            let _ = (((l.v156 as i64).wrapping_add(0_i64)), l.v36);
            let _ = (((l.v156 as i64).wrapping_add(1_i64)), l.v43);
            l.v157 = l.v36;
            let _ = ((l.v148 as i64), 0_i64);
            let _ = (((l.v148 as i64).wrapping_add(1_i64)), 8_i64);
            l.v149 = 0_i64;
            return Some(if ((l.v12 as i64) == 0_i64) { 152 } else { 162 });
        }
        152 => {
            return Some(if ((l.v22 as i64) <= (l.v13 as i64)) { 153 } else { 157 });
        }
        153 => {
            return Some(if ((l.v22 as i64) != (l.v13 as i64)) { 154 } else { 156 });
        }
        154 => {
            return Some(149);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(161);
        }
        157 => {
            return Some(if (((l.v20 as i64).wrapping_add((l.v13 as i64))) < -64_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(149);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part4(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v44 = (((l.v22 as i64).wrapping_sub((l.v13 as i64))) as u64);
            l.v45 = ((l.v13 as i64).wrapping_add((l.v20 as i64)));
            l.nb = (8_i64 as u64);
            let _ = ((l.v141.wrapping_add(0_i64)), 0_i64);
            return Some(163);
        }
        163 => {
            let _ = sub_351dc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_4b67e0(&[0_i64, 0_i64]);
            return Some(if (((l.v144 as i64).wrapping_add(0_i64)) == 1_i64) { 164 } else { 278 });
        }
        164 => {
            return Some(if (((l.v144 as i64).wrapping_add(1_i64)) != 0_i64) { 165 } else { 175 });
        }
        165 => {
            return Some(if ((l.v44 as i64) <= ((l.v144 as i64).wrapping_add(1_i64))) { 166 } else { 170 });
        }
        166 => {
            return Some(if ((l.v44 as i64) != ((l.v144 as i64).wrapping_add(1_i64))) { 167 } else { 169 });
        }
        167 => {
            return Some(168);
        }
        168 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(169);
        }
        169 => {
            return Some(174);
        }
        170 => {
            return Some(if ((l.v45.wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))) <= -65_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(168);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v22 = (((l.v44 as i64).wrapping_sub(((l.v144 as i64).wrapping_add(1_i64)))) as u64);
            l.v47 = (l.v45.wrapping_add(((l.v144 as i64).wrapping_add(1_i64))));
            l.srca = (l.v45.wrapping_add((((l.v144 as i64).wrapping_add(1_i64)).wrapping_add(8_i64))));
            l.v48 = (0_i64 as u64);
            return Some(176);
        }
        176 => {
            return Some(if true { 177 } else { 249 });
        }
        177 => {
            l.v49 = (((l.v22 as i64).wrapping_sub((l.v48 as i64))) as u64);
            l.v50 = (l.v47.wrapping_add((l.v48 as i64)));
            return Some(if (((l.v22 as i64).wrapping_sub((l.v48 as i64))) > 15_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(249);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if ((l.v22 as i64) == (l.v48 as i64)) { 181 } else { 183 });
        }
        181 => {
            return Some(193);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.i = 0_i64;
            return Some(184);
        }
        184 => {
            return Some(if ((l.v50.wrapping_add(l.i)) != 62_i64) { 185 } else { 189 });
        }
        185 => {
            return Some(if ((l.v49 as i64) == 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(193);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(184);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v56 = (((l.v48 as i64).wrapping_add((l.i.wrapping_add(1_i64)))) as u64);
            l.v20 = (((l.v48 as i64).wrapping_add(l.i)) as u64);
            return Some(if ((l.v20 as i64) >= (l.v22 as i64)) { 191 } else { 196 });
        }
        191 => {
            l.v48 = ((l.v56 as i64) as u64);
            return Some(if ((l.v56 as i64) > (l.v22 as i64)) { 192 } else { 195 });
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v20 = ((l.v22 as i64) as u64);
            return Some(202);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(248);
        }
        196 => {
            l.v57 = ((l.v47.wrapping_add((l.v20 as i64))) as i8);
            return Some(if (((l.v56 as i64) > (l.v22 as i64)) || ({ let _ = ({ l.v48 = ((l.v56 as i64) as u64); (l.v48 as i64) }); ((l.v57 as i64) == 62_i64) })) { 197 } else { 247 });
        }
        197 => {
            return Some(if ((l.v57 as i64) != 62_i64) { 198 } else { 201 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v132 = (0_i64 as i8);
            l.v20 = ((l.v22 as i64) as u64);
            return Some(214);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part5(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_991df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if ((l.v20 as i64) != 0_i64) { 203 } else { 213 });
        }
        203 => {
            return Some(if ((l.v20 as i64) >= (l.v22 as i64)) { 204 } else { 208 });
        }
        204 => {
            return Some(if ((l.v20 as i64) == (l.v22 as i64)) { 205 } else { 207 });
        }
        205 => {
            return Some(199);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(212);
        }
        208 => {
            return Some(if ((l.v47.wrapping_add((l.v20 as i64))) > -65_i64) { 209 } else { 211 });
        }
        209 => {
            l.v132 = (0_i64 as i8);
            return Some(214);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(213);
        }
        213 => {
            l.v132 = (1_i64 as i8);
            l.v20 = (0_i64 as u64);
            return Some(214);
        }
        214 => {
            l.srcb = l.v47;
            l.v58 = sub_991df0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v58 == 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(234);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v13 = (l.v36 as u64);
            return Some(if (l.v36 < 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(302);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if (l.v36 == 0_i64) { 221 } else { 226 });
        }
        221 => {
            l.v136 = 1_i64;
            l.v61 = (l.v141.wrapping_add(0_i64));
            return Some(if ((l.v141.wrapping_add(0_i64)) == (l.v148 as i64)) { 222 } else { 224 });
        }
        222 => {
            return Some(231);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(233);
        }
        225 => {
            return Some(226);
        }
        226 => {
            let _ = ((l.v153.wrapping_add(0_i64)), l.v58);
            l.v60 = malloc(&[0_i64]);
            return Some(if (l.v60 == 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(148);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v136 = l.v60;
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v61 = (l.v141.wrapping_add(0_i64));
            return Some(if ((l.v141.wrapping_add(0_i64)) == (l.v148 as i64)) { 230 } else { 232 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = sub_224400(&[0_i64]);
            l.nb = (((l.v148 as i64).wrapping_add(1_i64)) as u64);
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v62 = (3_i64.wrapping_mul(l.v61));
            let _ = (((l.nb as i64).wrapping_add((8_i64.wrapping_mul(l.v62)))), (l.v13 as i64));
            let _ = (((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v62)).wrapping_add(8_i64)))), l.v136);
            let _ = (((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v62)).wrapping_add(16_i64)))), (l.v13 as i64));
            let _ = ((l.v141.wrapping_add(0_i64)), (l.v61.wrapping_add(1_i64)));
            l.v149 = (l.v61.wrapping_add(1_i64));
            return Some(234);
        }
        234 => {
            return Some(if ((l.v132 as i64) == 0_i64) { 235 } else { 245 });
        }
        235 => {
            return Some(if ((l.v22 as i64) > (l.v20 as i64)) { 236 } else { 240 });
        }
        236 => {
            return Some(if ((l.srcb.wrapping_add((l.v20 as i64))) < -64_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(242);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(244);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part6(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v22 as i64) != (l.v20 as i64)) { 241 } else { 243 });
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v44 = (((l.v22 as i64).wrapping_sub((l.v20 as i64))) as u64);
            l.v45 = (l.srcb.wrapping_add((l.v20 as i64)));
            return Some(163);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(176);
        }
        249 => {
            l.v52 = ((((l.v50.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v50)) as u64);
            return Some(if ((l.v52 as i64) == 0_i64) { 250 } else { 252 });
        }
        250 => {
            l.j = (((l.v49 as i64).wrapping_sub(16_i64)) as u64);
            l.v52 = (0_i64 as u64);
            return Some(263);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.i = 0_i64;
            return Some(253);
        }
        253 => {
            return Some(if (l.i != (l.v52 as i64)) { 254 } else { 259 });
        }
        254 => {
            return Some(if ((l.v50.wrapping_add(l.i)) == 62_i64) { 256 } else { 258 });
        }
        255 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(253);
        }
        256 => {
            return Some(190);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(253);
        }
        259 => {
            l.j = (((l.v49 as i64).wrapping_sub(16_i64)) as u64);
            return Some(260);
        }
        260 => {
            return Some(if ((l.v52 as i64) <= (l.j as i64)) { 261 } else { 267 });
        }
        261 => {
            return Some(263);
        }
        262 => {
            l.v52 = ((l.v52 as i64).wrapping_add(16_i64) as u64);
            return Some(260);
        }
        263 => {
            return Some(if (((((l.srca.wrapping_add(((l.v48 as i64).wrapping_add((l.v52 as i64))))) ^ 4485090715960753726_i64) | (72340172838076672_i64.wrapping_sub(((l.srca.wrapping_add(((l.v48 as i64).wrapping_add((l.v52 as i64))))) ^ 4485090715960753726_i64)))) & (((l.srca.wrapping_add((((l.v48 as i64).wrapping_sub(8_i64)).wrapping_add((l.v52 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.srca.wrapping_add((((l.v48 as i64).wrapping_sub(8_i64)).wrapping_add((l.v52 as i64))))) ^ 4485090715960753726_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(267);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(260);
        }
        267 => {
            return Some(if ((l.v49 as i64) == (l.v52 as i64)) { 268 } else { 270 });
        }
        268 => {
            l.v20 = ((l.v22 as i64) as u64);
            return Some(202);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v54 = (l.v50.wrapping_add((l.v52 as i64)));
            l.v55 = 0_i64;
            return Some(271);
        }
        271 => {
            return Some(if ((l.v54.wrapping_add(l.v55)) != 62_i64) { 272 } else { 276 });
        }
        272 => {
            return Some(if (((l.v22 as i64).wrapping_sub(((l.v52 as i64).wrapping_sub((l.v48 as i64))))) == 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(193);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(271);
        }
        276 => {
            l.i = ((l.v52 as i64).wrapping_add(l.v55));
            return Some(190);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v156 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v63 = l.v140;
            return Some(if ((l.v141.wrapping_add(0_i64)) != 0_i64) { 279 } else { 297 });
        }
        279 => {
            l.v64 = (24_i64.wrapping_mul((l.v141.wrapping_add(0_i64))));
            l.v65 = ((l.nb as i64) as u64);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part7(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_18f1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if true { 281 } else { 294 });
        }
        281 => {
            l.nc = ((l.v65 as i64) as u64);
            l.v158 = ((l.v65 as i64) as u64);
            let _ = (((l.v144 as i64).wrapping_add(0_i64)), (l.v158 as i64));
            let _ = (((l.v144 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v66 = (l.ptr.wrapping_add(0_i64));
            l.v67 = (l.ptr.wrapping_add(1_i64));
            l.v68 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) > (((l.v139 as i64).wrapping_add(0_i64)).wrapping_sub(l.v63))) { 282 } else { 284 });
        }
        282 => {
            return Some(294);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(295);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v63 = (l.v63 as i64).wrapping_add((l.v68 as i64));
            l.v140 = l.v63;
            return Some(if (l.v66 != 0_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = free(&[0_i64]);
            return Some(290);
        }
        290 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v65 = (((l.nc as i64).wrapping_add(24_i64)) as u64);
            l.v64 = (l.v64 as i64).wrapping_sub(24_i64);
            return Some(if (l.v64 == 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(298);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(280);
        }
        294 => {
            l.srcg = (l.ptr.wrapping_add(0_i64));
            let _ = sub_1925a0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v66 = l.srcg;
            l.v63 = l.v140;
            return Some(295);
        }
        295 => {
            l.srcf = l.v63;
            l.v69 = (l.v63.wrapping_add(((l.v139 as i64).wrapping_add(1_i64))));
            l.v70 = l.v67;
            l.v71 = l.v67;
            l.v72 = l.v66;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v66 = l.v72;
            l.v67 = l.v71;
            l.v63 = l.srcf;
            return Some(288);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(if ((((l.v139 as i64).wrapping_add(0_i64)).wrapping_sub(l.v63)) <= 0_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = sub_1925a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v63 = l.v140;
            return Some(300);
        }
        300 => {
            l.v73 = ((l.v139 as i64).wrapping_add(1_i64));
            let _ = ((l.v63.wrapping_add((((l.v139 as i64).wrapping_add(1_i64)).wrapping_add(4_i64)))), 15975_i64);
            let _ = ((l.v63.wrapping_add(l.v73)), 1987260220_i64);
            l.v140 = (l.v63.wrapping_add(6_i64));
            return Some(if (l.size < 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(303);
        }
        303 => {
            return Some(if (l.size == 0_i64) { 304 } else { 353 });
        }
        304 => {
            l.v76 = 1_i64;
            l.v75 = l.v143;
            return Some(305);
        }
        305 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v149);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v148 as i64));
            l.v147 = l.v140;
            l.v146 = ((l.v139 as i64) as i128);
            l.v144 = ((l.v156 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v157);
            l.v77 = (sub_a15f70(&[0_i64, ({ let _ = (0_i64, [((l.v152 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]) as u64);
            return Some(if (((l.si128 as i64).wrapping_add(0_i64)) == 0_i64) { 306 } else { 307 });
        }
        306 => {
            l.v110 = ((l.v77 as i64) as u64);
            let _ = sub_18f1d0(&[0_i64, 0_i64]);
            l.v77 = ((l.v110 as i64) as u64);
            l.v75 = (l.v150 as i64);
            return Some(307);
        }
        307 => {
            l.v78 = ((l.v150 as i64).wrapping_add(1_i64));
            l.v79 = (((l.v77 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v80 = (_mm_cvtsi32_si128(&[((l.v77 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v81 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v80 as i64), (l.v80 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.v83 = 0_i64;
            l.v143 = l.v75;
            return Some(308);
        }
        308 => {
            return Some(if true { 309 } else { 352 });
        }
        309 => {
            l.v84 = ((l.v78 & (l.v77 as i64)) as u64);
            l.v85 = (_mm_loadu_si128(&[(l.v75.wrapping_add((l.v84 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v85 as i64), (l.v81 as i64)])]));
            l.v87 = (l.size as u64);
            return Some(if (0_i64 != 0_i64) { 310 } else { 339 });
        }
        310 => {
            l.srcc = (l.v84 as i64);
            l.nd = l.v76;
            l.v133 = l.v78;
            let _ = (l.v141, (l.v81 as i64));
            l.v142 = l.v83;
            l.v137 = 0_i64;
            let _ = (l.v153, (l.v85 as i64));
            return Some(311);
        }
        311 => {
            return Some(if true { 312 } else { 321 });
        }
        312 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v88 = l.v75;
            return Some(if ((l.v87 as i64) == ((l.v75.wrapping_add(((-6_i64.wrapping_mul((l.v78 & ((l.v84 as i64).wrapping_add(0_i64))))).wrapping_sub(5_i64)))).wrapping_add(0_i64))) { 313 } else { 317 });
        }
        313 => {
            l.v89 = (l.v75.wrapping_add((-6_i64.wrapping_mul((l.v78 & ((l.v84 as i64).wrapping_add(0_i64)))))));
            l.v90 = (bcmp(&[0_i64, ((0_i64.wrapping_add(-6_i64)).wrapping_add(1_i64)), 0_i64]) as i32);
            l.v87 = (l.size as u64);
            return Some(if ((l.v90 as i64) == 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(321);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v91 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v91 = ((((((l.v91 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v92 = ((if ((l.v91 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v91 as i64));
            l.v84 = (l.srcc as u64);
            l.v75 = l.v88;
            l.v76 = l.nd;
            l.v78 = l.v133;
            l.v81 = (_mm_load_si128(&[l.v141]) as i128);
            l.v83 = l.v142;
            let _ = (0_i64, l.v137);
            l.v85 = (_mm_load_si128(&[l.v153]) as i128);
            return Some(if ((l.v92 as i64) != 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(340);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part8(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_991df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(311);
        }
        321 => {
            l.v96 = ((l.v89.wrapping_add(-4_i64)).wrapping_add(0_i64));
            l.v134 = ((l.v89.wrapping_add(-3_i64)).wrapping_add(0_i64));
            l.v97 = ((l.v89.wrapping_add(-3_i64)).wrapping_add(1_i64));
            l.v98 = ((l.v89.wrapping_add(-2_i64)).wrapping_add(0_i64));
            l.srcd = ((l.v89.wrapping_add(-2_i64)).wrapping_add(1_i64));
            let _ = ((l.v141.wrapping_add(0_i64)), ((l.v89.wrapping_add(-1_i64)).wrapping_add(0_i64)));
            let _ = (((l.v89.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v147);
            l.v99 = ((l.v89.wrapping_add(-5_i64)).wrapping_add(1_i64));
            l.v100 = (_mm_load_si128(&[0_i64]) as i128);
            l.v101 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v102 = ((l.v146 as i64) as i128);
            let _ = (((l.v89.wrapping_add(-5_i64)).wrapping_add(8_i64)), _mm_load_si128(&[(l.v144 as i64)]));
            let _ = ((l.v89.wrapping_sub(56_i64)), (l.v100 as i64));
            let _ = ((l.v89.wrapping_sub(40_i64)), (l.v101 as i64));
            let _ = ((l.v89.wrapping_sub(24_i64)), (l.v102 as i64));
            return Some(if (l.size != 0_i64) { 322 } else { 323 });
        }
        322 => {
            l.v103 = l.v96;
            let _ = free(&[0_i64]);
            l.v96 = l.v103;
            return Some(323);
        }
        323 => {
            l.v11 = l.v135;
            return Some(if (l.v99 != -1_i64) { 324 } else { 337 });
        }
        324 => {
            return Some(if (l.v99 != 0_i64) { 325 } else { 326 });
        }
        325 => {
            let _ = free(&[0_i64]);
            l.v11 = l.v135;
            return Some(326);
        }
        326 => {
            return Some(if (l.v98 != 0_i64) { 327 } else { 332 });
        }
        327 => {
            l.v104 = (l.v97.wrapping_add(1_i64));
            return Some(328);
        }
        328 => {
            return Some(if ((l.v104.wrapping_sub(1_i64)) != 0_i64) { 329 } else { 330 });
        }
        329 => {
            let _ = free(&[0_i64]);
            l.v11 = l.v135;
            return Some(330);
        }
        330 => {
            l.v104 = (l.v104 as i64).wrapping_add(3_i64);
            l.v98 = (l.v98 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v98 != 0_i64) { 328 } else { 331 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (l.v134 != 0_i64) { 333 } else { 334 });
        }
        333 => {
            let _ = free(&[0_i64]);
            l.v11 = l.v135;
            return Some(334);
        }
        334 => {
            return Some(if (l.srcd != 0_i64) { 335 } else { 336 });
        }
        335 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            l.v11 = l.v135;
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(17);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(340);
        }
        340 => {
            let _ = (0_i64, (l.v154 as i64));
            return Some(if (0_i64 != 1_i64) { 341 } else { 345 });
        }
        341 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v85 as i64)]));
            return Some(if (0_i64 == 0_i64) { 342 } else { 344 });
        }
        342 => {
            l.v95 = 0_i64;
            return Some(351);
        }
        343 => {
            return Some(344);
        }
        344 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v78 & ((l.v84 as i64).wrapping_add(0_i64))));
            return Some(345);
        }
        345 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v85 as i64), -1_i64])]) != 0_i64) { 346 } else { 350 });
        }
        346 => {
            l.v105 = ((l.v75.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v105 as i64) >= 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v75])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v105 = ((l.v75.wrapping_add(0_i64)) as i8);
            return Some(348);
        }
        348 => {
            l.v162 = l.v147;
            l.v161 = ((l.v146 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (l.ptr, (l.v144 as i64));
            let _ = ((l.v75.wrapping_add(0_i64)), (l.v79 as i64));
            let _ = (((l.v75.wrapping_add(1_i64)).wrapping_add((l.v78 & (0_i64.wrapping_sub(16_i64))))), (l.v79 as i64));
            l.si128 = (_mm_sub_epi64(&[_mm_load_si128(&[(l.si128 as i64)]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v105 as i64) & 1_i64)]), 0_i64, 2_i64])]) as i128);
            l.v106 = (1152921504606846970_i64.wrapping_mul(0_i64));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(6_i64)))).wrapping_add(0_i64)), (l.v87 as i64));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(5_i64)))).wrapping_sub(1_i64)), l.v76);
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(5_i64)))).wrapping_add(0_i64)), (l.v87 as i64));
            l.v107 = (_mm_load_si128(&[0_i64]) as i128);
            l.v108 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v109 = ((l.v161 as i64) as i128);
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(4_i64)))).wrapping_sub(8_i64)), _mm_load_si128(&[l.ptr]));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(3_i64)))).wrapping_sub(8_i64)), (l.v107 as i64));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(2_i64)))).wrapping_sub(8_i64)), (l.v108 as i64));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(1_i64)))).wrapping_sub(8_i64)), (l.v109 as i64));
            let _ = (((l.v75.wrapping_add((l.v106.wrapping_sub(1_i64)))).wrapping_add(1_i64)), l.v162);
            l.v11 = l.v135;
            return Some(17);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v154 = (0_i64 as u64);
            l.v95 = 1_i64;
            return Some(351);
        }
        351 => {
            l.v77 = ((l.v83.wrapping_add(((l.v84 as i64).wrapping_add(16_i64)))) as u64);
            l.v83 = (l.v83 as i64).wrapping_add(16_i64);
            let _ = (0_i64, l.v95);
            return Some(308);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v74 = sub_308640(&[l.size, 0_i64]);
            l.v75 = l.v143;
            return Some(if (l.v74 != 0_i64) { 354 } else { 356 });
        }
        354 => {
            l.v76 = l.v74;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(305);
        }
        355 => {
            return Some(356);
        }
        356 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_991df0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x990e10 | source=crates/kr-assets/src/icons.rs:26 | blocks=360..363
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_990e10_part9(l: &mut Locals990E10, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(18);
        }
        361 => {
            l.v112 = ((l.v150 as i64) as i128);
            l.v113 = ((l.si128 as i64) as i128);
            l.result = l.v155;
            let _ = ((l.v155.wrapping_add(2_i64)), (l.v152 as i64));
            let _ = ((l.result.wrapping_add(1_i64)), (l.v113 as i64));
            let _ = (l.result, (l.v112 as i64));
            l._ret = l.result;
            return None;
        }
        362 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x990e10 | size=4050B | source=crates/kr-assets/src/icons.rs:26
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_990e10(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: f64, mut a6: f64) -> i64 {
    let mut l = Locals990E10 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_i64,
        j: 0_u64,
        n: 0_u64,
        na: 0_u64,
        nb: 0_u64,
        nc: 0_u64,
        nd: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        si128: 0_i128,
        size: 0_i64,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_i64,
        srcd: 0_i64,
        srce: 0_i64,
        srcf: 0_i64,
        srcg: 0_i64,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i8,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_u64,
        v112: 0_i128,
        v113: 0_i128,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v12: 0_i8,
        v13: 0_u64,
        v132: 0_i8,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_i128,
        v157: 0_i64,
        v158: 0_u64,
        v16: 0_i64,
        v161: 0_i128,
        v162: 0_i64,
        v17: 0.0_f64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0.0_f64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0.0_f64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_u64,
        v50: 0_i64,
        v52: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0.0_f64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0.0_f64,
        v80: 0_i128,
        v81: 0_i128,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i128,
        v87: 0_u64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i32,
        v91: 0_i32,
        v92: false,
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
            0 => sub_990e10_part0(&mut l, _pc),
            1 => sub_990e10_part1(&mut l, _pc),
            2 => sub_990e10_part2(&mut l, _pc),
            3 => sub_990e10_part3(&mut l, _pc),
            4 => sub_990e10_part4(&mut l, _pc),
            5 => sub_990e10_part5(&mut l, _pc),
            6 => sub_990e10_part6(&mut l, _pc),
            7 => sub_990e10_part7(&mut l, _pc),
            8 => sub_990e10_part8(&mut l, _pc),
            9 => sub_990e10_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
