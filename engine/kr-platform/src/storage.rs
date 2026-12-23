// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/storage.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xb70a60 | source=crates/kr-platform/src/storage.rs:9 | blocks=65 | chunks=2
#[allow(dead_code)]
struct LocalsB70A60 {
    a1: i64,
    a2: i64,
    a3: u64,
    result: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i32,
    v14: i8,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: i8,
    v19: i64,
    v21: i64,
    v22: u64,
    v23: i8,
    v24: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i8,
    v5: i8,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xb70a60 | source=crates/kr-platform/src/storage.rs:9 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b70a60_part0(l: &mut LocalsB70A60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (0_i64 == 2_i64) { 1 } else { 5 });
        }
        1 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(13);
        }
        5 => {
            let _ = sub_1aa6b0(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(15);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v5 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(25);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v28 = 0_i64;
            l.v29 = ((l.v5 as i64) as i8);
            let _ = sub_172770(&[0_i64, 43_i64, l.v28, 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v5 = ((sub_220540(&[l.a1]) ^ 1_i64) as i8);
            return Some(if (0_i64 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(19);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v23 = ((l.v5 as i64) as i8);
            l.v6 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 26 } else { 53 });
        }
        26 => {
            l.v26 = 0_i64;
            return Some(27);
        }
        27 => {
            l.v7 = (l.v6.wrapping_add(8_i64));
            l.v24 = l.v6;
            l.v27 = (l.v6.wrapping_add(538_i64));
            l.v8 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v27))));
            l.v9 = -1_i64;
            return Some(28);
        }
        28 => {
            return Some(if (l.v8 == 0_i64) { 29 } else { 35 });
        }
        29 => {
            l.v9 = l.v27;
            return Some(30);
        }
        30 => {
            return Some(if (l.v26 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(54);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            l.v6 = (l.v24.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(544_i64))));
            return Some(27);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v10 = (l.v7.wrapping_add(24_i64));
            l.v11 = ((l.v7.wrapping_add(16_i64)) as u64);
            l.v12 = ((l.a3 as i64).wrapping_sub((l.v11 as i64)));
            return Some(if ((l.a3 as i64) < (l.v11 as i64)) { 36 } else { 37 });
        }
        36 => {
            l.v11 = ((l.a3 as i64) as u64);
            return Some(37);
        }
        37 => {
            l.v13 = (memcmp(&[l.a2, (l.v7.wrapping_add(8_i64)), (l.v11 as i64)]) as i32);
            return Some(if ((l.v13 as i64) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            l.v12 = (l.v13 as i64);
            return Some(39);
        }
        39 => {
            l.v14 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v8 = (l.v8 as i64).wrapping_sub(24_i64);
            l.v7 = l.v10;
            return Some(if ((l.v14 as i64) == 1_i64) { 28 } else { 40 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xb70a60 | source=crates/kr-platform/src/storage.rs:9 | blocks=40..65
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b70a60_part1(l: &mut LocalsB70A60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(30);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v15 = ((l.v24.wrapping_add(((24_i64.wrapping_mul(l.v9)).wrapping_add(288_i64)))) as u64);
            return Some(if ((l.v15 as i64) != 0_i64) { 44 } else { 48 });
        }
        44 => {
            l.v16 = (l.v24.wrapping_add(((24_i64.wrapping_mul(l.v9)).wrapping_add(280_i64))));
            l.v17 = malloc(&[(l.v24.wrapping_add(((24_i64.wrapping_mul(l.v9)).wrapping_add(288_i64))))]);
            l.v18 = ((l.v23 as i64) as i8);
            return Some(if (l.v17 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            let _ = sub_16c973(&[1_i64, (l.v15 as i64)]);
            l._ret = sub_b70d20(&[l.v21, (l.v22 as i64)]);
            return None;
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v19 = l.v17;
            let _ = memcpy(&[l.v17, l.v16, (l.v15 as i64)]);
            return Some(49);
        }
        48 => {
            l.v19 = 1_i64;
            l.v18 = ((l.v23 as i64) as i8);
            return Some(49);
        }
        49 => {
            let _ = (l.a1, (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v19);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v15 as i64));
            return Some(if ((l.v18 as i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(56);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = (l.a1, -1_i64);
            return Some(if ((l.v23 as i64) == 0_i64) { 55 } else { 59 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.a1]) == 0_i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = (0_i64, 1_i64);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.result = _InterlockedExchange(&[0_i64, 0_i64]);
            return Some(if (l.result == 2_i64) { 61 } else { 63 });
        }
        61 => {
            l._ret = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return None;
        }
        62 => {
            return Some(63);
        }
        63 => {
            l._ret = l.result;
            return None;
        }
        64 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb70a60 | size=690B | source=crates/kr-platform/src/storage.rs:9
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:9 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b70a60(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
    let mut l = LocalsB70A60 {
        a1,
        a2,
        a3,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i32,
        v14: 0_i8,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i8,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i8,
        v5: 0_i8,
        v6: 0_i64,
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
            0 => sub_b70a60_part0(&mut l, _pc),
            1 => sub_b70a60_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=187 | chunks=5
#[allow(dead_code)]
struct Locals106AAF0 {
    a3: i64,
    i: i64,
    j: i64,
    n: i64,
    na: u64,
    ptr: i64,
    src: i64,
    v10: i64,
    v100: u64,
    v101: i64,
    v102: u64,
    v103: i64,
    v104: i8,
    v105: f64,
    v106: u64,
    v107: i8,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: u64,
    v111: i64,
    v112: u64,
    v113: u32,
    v114: u64,
    v115: i16,
    v116: i64,
    v117: u64,
    v118: u32,
    v119: u64,
    v12: i64,
    v120: u64,
    v121: u64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v127: i8,
    v128: u64,
    v129: i64,
    v13: u64,
    v130: u64,
    v132: i64,
    v133: i8,
    v134: i64,
    v135: i128,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i128,
    v148: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i32,
    v21: i8,
    v22: u64,
    v23: u64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i8,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: u64,
    v46: i8,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: u64,
    v53: i32,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i16,
    v6: u64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: u32,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i32,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: u64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: u64,
    v89: u64,
    v9: i64,
    v90: i8,
    v91: u32,
    v92: i32,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
}

// split-helper 1/5 | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_106aaf0_part0(l: &mut Locals106AAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_106bb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = l.n;
            l.v4 = l.a3;
            l.v5 = (l.a3.wrapping_add(1_i64));
            l.v6 = ((l.a3.wrapping_add(2_i64)) as u64);
            return Some(if (0_i64 == 2_i64) { 1 } else { 5 });
        }
        1 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(13);
        }
        5 => {
            l.v98 = ((l.a3.wrapping_add(2_i64)) as u64);
            l.v99 = l.src;
            let _ = sub_1cb7d0(&[]);
            l.src = l.v99;
            l.v6 = ((l.v98 as i64) as u64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(15);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v100 = ((l.v6 as i64) as u64);
            l.v101 = l.src;
            let _ = sub_220730(&[0_i64]);
            l.src = l.v101;
            l.v6 = ((l.v100 as i64) as u64);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v127 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(25);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v138 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v138 as i64)]), (l.v127 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v138 as i64), 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v102 = ((l.v6 as i64) as u64);
            l.v103 = l.src;
            l.v104 = (sub_220540(&[l.src]) as i8);
            l.src = l.v103;
            l.v6 = ((l.v102 as i64) as u64);
            l.v127 = (((l.v104 as i64) ^ 1_i64) as i8);
            return Some(if (0_i64 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(19);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if (l.v3 < 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_16c9a0(&[l.src, l.n, l.a3]);
            return Some(27);
        }
        27 => {
            l.v7 = 1_i64;
            l.v8 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v3 != 0_i64) { 28 } else { 32 });
        }
        28 => {
            l.v9 = l.src;
            l.v10 = malloc(&[l.v3]);
            return Some(if (l.v10 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            return Some(35);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v8 = l.v10;
            let _ = memcpy(&[l.v10, l.v9, l.v3]);
            l.v7 = 1_i64;
            return Some(32);
        }
        32 => {
            return Some(if ((l.v6 as i64) != 0_i64) { 33 } else { 38 });
        }
        33 => {
            l.v11 = malloc(&[(l.v6 as i64)]);
            return Some(if (l.v11 == 0_i64) { 34 } else { 37 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v105 = (sub_16c973(&[1_i64, (l.v6 as i64)]) as f64);
            let _ = sub_106bb00(&[(l.v105 as i64)]);
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v7 = l.v11;
            let _ = memcpy(&[l.v11, l.v5, (l.v6 as i64)]);
            return Some(38);
        }
        38 => {
            l.v119 = (l.v7 as u64);
            l.v12 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 39 } else { 44 });
        }
        39 => {
            l.v26 = malloc(&[544_i64]);
            return Some(if (l.v26 != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_106aaf0_part1(l: &mut Locals106AAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (l.v26, 0_i64);
            let _ = (0_i64, l.v26);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v26.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v26.wrapping_add(1_i64)), l.v3);
            let _ = ((l.v26.wrapping_add(2_i64)), l.v8);
            let _ = ((l.v26.wrapping_add(3_i64)), l.v3);
            let _ = ((l.v26.wrapping_add(34_i64)), (l.v6 as i64));
            let _ = ((l.v26.wrapping_add(35_i64)), (l.v119 as i64));
            let _ = ((l.v26.wrapping_add(36_i64)), (l.v6 as i64));
            // ++qword_32858D0;
            return Some(180);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(164);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v128 = ((l.v6 as i64) as u64);
            l.v132 = l.v4;
            l.na = (l.v3 as u64);
            l.ptr = l.v5;
            l.v114 = (0_i64 as u64);
            l.v13 = (l.v8 as u64);
            return Some(45);
        }
        45 => {
            l.v14 = (l.v12.wrapping_add(8_i64));
            l.v110 = (l.v12 as u64);
            l.v106 = ((l.v12.wrapping_add(538_i64)) as u64);
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v106 as i64)))));
            l.v16 = (-1_i64 as u64);
            l.v122 = l.v14;
            return Some(46);
        }
        46 => {
            return Some(if (l.v15 == 0_i64) { 47 } else { 167 });
        }
        47 => {
            l.v23 = ((l.v106 as i64) as u64);
            l.v16 = ((l.v106 as i64) as u64);
            l.v22 = ((l.v110 as i64) as u64);
            return Some(48);
        }
        48 => {
            return Some(if ((l.v114 as i64) == 0_i64) { 49 } else { 165 });
        }
        49 => {
            l.v3 = (l.na as i64);
            return Some(if ((l.v23 as i64) < 11_i64) { 50 } else { 54 });
        }
        50 => {
            l.v27 = (l.v122.wrapping_add((24_i64.wrapping_mul((l.v16 as i64)))));
            l.v5 = l.ptr;
            return Some(if ((l.v23 as i64) > (l.v16 as i64)) { 51 } else { 52 });
        }
        51 => {
            l.v111 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v106 as i64).wrapping_sub((l.v16 as i64)))))));
            let _ = memmove(&[(l.v122.wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(24_i64)))), l.v27, l.v111]);
            l.v3 = (l.na as i64);
            let _ = memmove(&[((l.v22 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(296_i64)))), ((l.v22 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(272_i64)))), l.v111]);
            l.v27 = (l.v122.wrapping_add((24_i64.wrapping_mul((l.v16 as i64)))));
            l.v23 = ((((((l.v23 as i64) >> 16) << 16) | (((l.v106 as i64) as u16) as i64))) as u64);
            l.v13 = (l.v8 as u64);
            return Some(52);
        }
        52 => {
            let _ = (l.v27, l.v3);
            let _ = ((l.v27.wrapping_add(1_i64)), (l.v13 as i64));
            let _ = ((l.v27.wrapping_add(2_i64)), l.v3);
            let _ = (((l.v22 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(272_i64)))), (l.v6 as i64));
            let _ = (((l.v22 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(280_i64)))), (l.v119 as i64));
            let _ = (((l.v22 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(288_i64)))), (l.v6 as i64));
            let _ = (((l.v22 as i64).wrapping_add(538_i64)), ((l.v23 as i64).wrapping_add(1_i64)));
            return Some(73);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if ((l.v16 as i64) >= 5_i64) { 55 } else { 62 });
        }
        55 => {
            return Some(if ((l.v16 as i64) == 5_i64) { 56 } else { 57 });
        }
        56 => {
            l.v29 = (0_i64 as i8);
            l.v28 = 5_i64;
            return Some(61);
        }
        57 => {
            return Some(if ((l.v16 as i64) == 6_i64) { 58 } else { 59 });
        }
        58 => {
            l.v28 = 5_i64;
            l.v29 = (1_i64 as i8);
            l.v16 = (0_i64 as u64);
            return Some(60);
        }
        59 => {
            l.v16 = ((l.v16 as i64).wrapping_sub(7_i64) as u64);
            l.v28 = 6_i64;
            l.v29 = (1_i64 as i8);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            l.v28 = 4_i64;
            l.v29 = (0_i64 as i8);
            return Some(63);
        }
        63 => {
            l.v30 = malloc(&[544_i64]);
            return Some(if (l.v30 != 0_i64) { 64 } else { 163 });
        }
        64 => {
            l.v31 = l.v30;
            l.v107 = ((l.v29 as i64) as i8);
            let _ = (l.v30, 0_i64);
            l.v32 = ((((l.v110 as i64).wrapping_add(538_i64)).wrapping_add((!l.v28))) as u64);
            let _ = ((l.v30.wrapping_add(269_i64)), (l.v32 as i64));
            return Some(if ((l.v32 as i64) >= 12_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_172550(&[0_i64, (l.v32 as i64), 11_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            l.v115 = (l.v28 as i16);
            l.v33 = (24_i64.wrapping_mul(l.v28));
            l.v129 = (24_i64.wrapping_mul((l.v32 as i64)));
            let _ = memcpy(&[(l.v30.wrapping_add(4_i64)), (l.v122.wrapping_add((l.v33.wrapping_add(24_i64)))), (24_i64.wrapping_mul((l.v32 as i64)))]);
            let _ = memcpy(&[(l.v31.wrapping_add(136_i64)), (l.v33.wrapping_add(((l.v110 as i64).wrapping_add(296_i64)))), l.v129]);
            let _ = (((l.v110 as i64).wrapping_add(538_i64)), (l.v115 as i64));
            l.v34 = (l.v122.wrapping_add(l.v33));
            l.v138 = ((l.v122.wrapping_add((l.v33.wrapping_add(8_i64)))) as i128);
            l.v140 = ((l.v110 as i64).wrapping_add((l.v33.wrapping_add(288_i64))));
            l.v139 = (((l.v110 as i64).wrapping_add((l.v33.wrapping_add(272_i64)))) as i128);
            l.v35 = (l.v31 as u64);
            return Some(if ((l.v107 as i64) == 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v35 = ((l.v110 as i64) as u64);
            return Some(69);
        }
        69 => {
            l.v36 = (((l.v35 as i64).wrapping_add(538_i64)) as u64);
            l.v37 = (3_i64.wrapping_mul((l.v16 as i64)));
            l.v38 = ((l.v35 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(8_i64))));
            return Some(if ((l.v36 as i64) > (l.v16 as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v116 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v36 as i64).wrapping_sub((l.v16 as i64)))))));
            l.v123 = l.v34;
            let _ = memmove(&[((l.v35 as i64).wrapping_add((8_i64.wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(24_i64)))))), l.v38, l.v116]);
            let _ = memmove(&[((l.v35 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(296_i64)))), ((l.v35 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(272_i64)))), l.v116]);
            l.v38 = ((l.v35 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(8_i64))));
            l.v37 = (3_i64.wrapping_mul((l.v16 as i64)));
            l.v34 = l.v123;
            return Some(71);
        }
        71 => {
            l.v3 = (l.na as i64);
            let _ = (l.v38, (l.na as i64));
            let _ = ((l.v38.wrapping_add(1_i64)), l.v8);
            let _ = ((l.v38.wrapping_add(2_i64)), (l.na as i64));
            let _ = (((l.v35 as i64).wrapping_add(((8_i64.wrapping_mul(l.v37)).wrapping_add(272_i64)))), (l.v128 as i64));
            let _ = (((l.v35 as i64).wrapping_add(((8_i64.wrapping_mul(l.v37)).wrapping_add(280_i64)))), (l.v119 as i64));
            let _ = (((l.v35 as i64).wrapping_add(((8_i64.wrapping_mul(l.v37)).wrapping_add(288_i64)))), (l.v128 as i64));
            let _ = (((l.v35 as i64).wrapping_add(538_i64)), ((l.v36 as i64).wrapping_add(1_i64)));
            l.v6 = ((l.v128 as i64) as u64);
            l.v143 = l.v140;
            l.v142 = ((l.v139 as i64) as i128);
            l.v141 = ((l.v138 as i64) as i128);
            l.v5 = l.ptr;
            return Some(if (l.v34 == -1_i64) { 72 } else { 75 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            // ++qword_32858D0;
            l.v4 = l.v132;
            return Some(180);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v137 = l.v143;
            l.v136 = ((l.v142 as i64) as i128);
            l.v135 = ((l.v141 as i64) as i128);
            l.v39 = ((l.v110 as i64) as u64);
            l.v4 = l.v132;
            return Some(if ((l.v110 as i64) == 0_i64) { 76 } else { 88 });
        }
        76 => {
            l.v40 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v125 = l.v34;
            l.v77 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(79);
        }
        79 => {
            l.v78 = 0_i64;
            l.v79 = malloc(&[640_i64]);
            return Some(if (l.v79 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_106aaf0_part2(l: &mut Locals106AAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_16c986(&[8_i64, 640_i64]);
            return Some(82);
        }
        82 => {
            let _ = (l.v79, 0_i64);
            let _ = ((l.v79.wrapping_add(269_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(68_i64)), l.v77);
            return Some(if (l.v78 == -1_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(84);
        }
        84 => {
            let _ = (l.v77, l.v79);
            let _ = ((l.v77.wrapping_add(536_i64)), 0_i64);
            let _ = (0_i64, l.v79);
            let _ = (0_i64, (l.v78.wrapping_add(1_i64)));
            return Some(if (l.v40 != l.v78) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            let _ = ((l.v79.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v79.wrapping_add(1_i64)), l.v125);
            let _ = ((l.v79.wrapping_add(1_i64)), (l.v135 as i64));
            let _ = ((l.v79.wrapping_add(17_i64)), (l.v136 as i64));
            let _ = ((l.v79.wrapping_add(36_i64)), l.v137);
            let _ = ((l.v79.wrapping_add(69_i64)), l.v31);
            let _ = (l.v31, l.v79);
            let _ = ((l.v31.wrapping_add(268_i64)), 1_i64);
            // ++qword_32858D0;
            l.v3 = (l.na as i64);
            l.v6 = ((l.v128 as i64) as u64);
            return Some(180);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v40 = 0_i64;
            l.v41 = (l.v31 as u64);
            l.v42 = l.v34;
            l.v43 = ((l.v110 as i64) as u64);
            return Some(89);
        }
        89 => {
            return Some(if (2_i64 != 0_i64) { 90 } else { 162 });
        }
        90 => {
            l.v44 = ((l.v43 as i64).wrapping_add(536_i64));
            l.v45 = (((l.v39 as i64).wrapping_add(538_i64)) as u64);
            l.v130 = ((l.v41 as i64) as u64);
            l.v134 = l.v42;
            l.v120 = ((l.v45 as i64) as u64);
            return Some(if ((l.v45 as i64) < 11_i64) { 91 } else { 108 });
        }
        91 => {
            l.v13 = (((l.v45 as i64).wrapping_add(1_i64)) as u64);
            l.v80 = (l.v44.wrapping_add(1_i64));
            l.v81 = (3_i64.wrapping_mul(l.v44));
            l.v82 = ((l.v39 as i64) as u64);
            l.v83 = ((l.v39 as i64).wrapping_add(((24_i64.wrapping_mul(l.v44)).wrapping_add(8_i64))));
            return Some(if (l.v44 >= (l.v45 as i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = (((l.v39 as i64).wrapping_add(((24_i64.wrapping_mul(l.v44)).wrapping_add(16_i64)))), (l.v135 as i64));
            let _ = (l.v83, l.v42);
            let _ = (((l.v39 as i64).wrapping_add(((24_i64.wrapping_mul(l.v44)).wrapping_add(288_i64)))), l.v137);
            let _ = (((l.v39 as i64).wrapping_add(((24_i64.wrapping_mul(l.v44)).wrapping_add(272_i64)))), (l.v136 as i64));
            return Some(94);
        }
        93 => {
            l.v113 = (((l.v45 as i64).wrapping_add(1_i64)) as u32);
            l.v84 = (8_i64.wrapping_mul(l.v80));
            l.v85 = (8_i64.wrapping_mul(((l.v45 as i64).wrapping_sub(l.v44))));
            l.v109 = ((l.v43 as i64).wrapping_add(536_i64));
            let _ = memmove(&[((3_i64.wrapping_mul(l.v84)).wrapping_add(((l.v39 as i64).wrapping_add(8_i64)))), l.v83, (24_i64.wrapping_mul(((l.v120 as i64).wrapping_sub(l.v44))))]);
            let _ = (((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(16_i64)))), (l.v135 as i64));
            let _ = memmove(&[((l.v82 as i64).wrapping_add(((3_i64.wrapping_mul(l.v84)).wrapping_add(272_i64)))), ((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(272_i64)))), (3_i64.wrapping_mul(l.v85))]);
            let _ = (((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(8_i64)))), l.v134);
            let _ = (((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(272_i64)))), (l.v136 as i64));
            let _ = (((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v81)).wrapping_add(288_i64)))), l.v137);
            l.v86 = ((l.v82 as i64).wrapping_add((l.v84.wrapping_add(544_i64))));
            l.v3 = (l.na as i64);
            l.v87 = (l.v85 as u64);
            l.v45 = ((l.v120 as i64) as u64);
            l.v5 = l.ptr;
            let _ = memmove(&[((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v109)).wrapping_add(560_i64)))), l.v86, (l.v87 as i64)]);
            l.v13 = ((l.v113 as i64) as u64);
            l.v41 = ((l.v130 as i64) as u64);
            l.v44 = l.v109;
            return Some(94);
        }
        94 => {
            l.v88 = ((l.v82 as i64) as u64);
            l.v89 = (((l.v45 as i64).wrapping_add(2_i64)) as u64);
            let _ = (((l.v82 as i64).wrapping_add(((8_i64.wrapping_mul(l.v44)).wrapping_add(552_i64)))), (l.v41 as i64));
            let _ = (((l.v82 as i64).wrapping_add(538_i64)), (l.v13 as i64));
            l.v6 = ((l.v128 as i64) as u64);
            return Some(if (l.v80 < ((l.v45 as i64).wrapping_add(2_i64))) { 95 } else { 106 });
        }
        95 => {
            l.v90 = ((((l.v45 as i64).wrapping_sub(l.v44)).wrapping_add(1_i64)) as i8);
            l.v91 = (((l.v45 as i64).wrapping_sub(l.v44)) as u32);
            l.v92 = (((l.v90 as i64) & 3_i64) as i32);
            return Some(if ((l.v92 as i64) != 0_i64) { 96 } else { 101 });
        }
        96 => {
            l.i = 0_i64;
            return Some(97);
        }
        97 => {
            return Some(if (l.i != (l.v92 as i64)) { 98 } else { 100 });
        }
        98 => {
            l.v13 = (((l.v88 as i64).wrapping_add(((8_i64.wrapping_mul(l.v44)).wrapping_add((552_i64.wrapping_add((8_i64.wrapping_mul(l.i)))))))) as u64);
            let _ = ((l.v13 as i64), (l.v88 as i64));
            return Some(97);
        }
        99 => {
            let _ = (((l.v13 as i64).wrapping_add(536_i64)), (l.v80.wrapping_add(0_i64)));
            return Some(97);
        }
        100 => {
            l.v80 = (l.v80 as i64).wrapping_add(l.i);
            return Some(101);
        }
        101 => {
            return Some(if ((l.v91 as i64) >= 3_i64) { 102 } else { 105 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v94 = ((l.v88 as i64).wrapping_add(((8_i64.wrapping_mul(l.v80)).wrapping_add(544_i64))));
            let _ = (l.v94, (l.v88 as i64));
            let _ = ((l.v94.wrapping_add(536_i64)), l.v80);
            l.v95 = ((l.v88 as i64).wrapping_add(((8_i64.wrapping_mul(l.v80)).wrapping_add(552_i64))));
            let _ = (l.v95, (l.v88 as i64));
            let _ = ((l.v95.wrapping_add(536_i64)), (l.v80.wrapping_add(1_i64)));
            l.v96 = ((l.v88 as i64).wrapping_add(((8_i64.wrapping_mul(l.v80)).wrapping_add(560_i64))));
            let _ = (l.v96, (l.v88 as i64));
            let _ = ((l.v96.wrapping_add(536_i64)), (l.v80.wrapping_add(2_i64)));
            l.v97 = ((l.v88 as i64).wrapping_add(((8_i64.wrapping_mul(l.v80)).wrapping_add(568_i64))));
            let _ = (l.v97, (l.v88 as i64));
            let _ = ((l.v97.wrapping_add(536_i64)), (l.v80.wrapping_add(3_i64)));
            l.v80 = (l.v80 as i64).wrapping_add(4_i64);
            return Some(if (l.v80 != (l.v89 as i64)) { 103 } else { 104 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(73);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (l.v44 >= 5_i64) { 109 } else { 116 });
        }
        109 => {
            return Some(if (l.v44 == 5_i64) { 110 } else { 111 });
        }
        110 => {
            l.v46 = (0_i64 as i8);
            l.v108 = 5_i64;
            l.v117 = (5_i64 as u64);
            return Some(115);
        }
        111 => {
            return Some(if (l.v44 == 6_i64) { 112 } else { 113 });
        }
        112 => {
            l.v46 = (1_i64 as i8);
            l.v117 = (5_i64 as u64);
            l.v108 = 0_i64;
            return Some(114);
        }
        113 => {
            l.v108 = (l.v44.wrapping_sub(7_i64));
            l.v46 = (1_i64 as i8);
            l.v117 = (6_i64 as u64);
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(117);
        }
        116 => {
            l.v108 = ((l.v43 as i64).wrapping_add(536_i64));
            l.v117 = (4_i64 as u64);
            l.v46 = (0_i64 as i8);
            return Some(117);
        }
        117 => {
            l.v112 = ((l.v39 as i64) as u64);
            l.v47 = malloc(&[640_i64]);
            return Some(if (l.v47 == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(81);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_106aaf0_part3(l: &mut Locals106AAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v48 = l.v47;
            l.v133 = ((l.v46 as i64) as i8);
            l.v145 = l.v40;
            let _ = (l.v47, 0_i64);
            l.v32 = ((((l.v112 as i64).wrapping_add(538_i64)).wrapping_add((!(l.v117 as i64)))) as u64);
            let _ = ((l.v47.wrapping_add(269_i64)), (l.v32 as i64));
            return Some(if ((l.v32 as i64) >= 12_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(66);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v31 = l.v47;
            l.v49 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v117 as i64)))));
            l.v50 = ((24_i64.wrapping_mul((l.v32 as i64))) as u64);
            let _ = memcpy(&[(l.v47.wrapping_add(4_i64)), ((l.v112 as i64).wrapping_add((l.v49.wrapping_add(32_i64)))), (24_i64.wrapping_mul((l.v32 as i64)))]);
            let _ = memcpy(&[(l.v48.wrapping_add(136_i64)), ((l.v112 as i64).wrapping_add((l.v49.wrapping_add(296_i64)))), (l.v50 as i64)]);
            let _ = (((l.v112 as i64).wrapping_add(538_i64)), (l.v117 as i64));
            l.v51 = ((l.v112 as i64).wrapping_add((l.v49.wrapping_add(8_i64))));
            l.v138 = (((l.v112 as i64).wrapping_add((l.v49.wrapping_add(16_i64)))) as i128);
            l.v140 = ((l.v112 as i64).wrapping_add((l.v49.wrapping_add(288_i64))));
            l.v139 = (((l.v112 as i64).wrapping_add((l.v49.wrapping_add(272_i64)))) as i128);
            l.v52 = ((l.v48.wrapping_add(269_i64)) as u64);
            l.v53 = (((l.v52 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v52 as i64) > 11_i64) { 124 } else { 125 });
        }
        124 => {
            let _ = sub_172550(&[0_i64, ((l.v52 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            l.v124 = l.v51;
            return Some(if (((l.v120 as i64).wrapping_sub((l.v117 as i64))) != (l.v53 as i64)) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(127);
        }
        127 => {
            let _ = memcpy(&[(l.v48.wrapping_add(272_i64)), ((l.v112 as i64).wrapping_add(((8_i64.wrapping_mul((l.v117 as i64))).wrapping_add(552_i64)))), (8_i64.wrapping_mul((l.v53 as i64)))]);
            l.v54 = ((l.v53 as i64) & 3_i64);
            return Some(if ((l.v52 as i64) < 3_i64) { 128 } else { 130 });
        }
        128 => {
            l.v55 = 0_i64;
            l.v56 = (l.v108 as u64);
            return Some(136);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v57 = ((l.v53 as i64) & 28_i64);
            l.v55 = 0_i64;
            l.v56 = (l.v108 as u64);
            return Some(131);
        }
        131 => {
            l.v58 = (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(272_i64))));
            let _ = (l.v58, l.v48);
            l.v59 = (l.v55 as i16);
            let _ = ((l.v58.wrapping_add(536_i64)), l.v55);
            l.v60 = (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(276_i64))));
            let _ = (l.v60, l.v48);
            let _ = ((l.v60.wrapping_add(536_i64)), (l.v55.wrapping_add(1_i64)));
            l.v61 = (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(280_i64))));
            let _ = (l.v61, l.v48);
            l.v13 = ((l.v55.wrapping_add(2_i64)) as u64);
            let _ = ((l.v61.wrapping_add(536_i64)), (l.v55.wrapping_add(2_i64)));
            l.v62 = (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(284_i64))));
            l.v55 = (l.v55 as i64).wrapping_add(4_i64);
            let _ = (l.v62, l.v48);
            let _ = ((l.v62.wrapping_add(536_i64)), ((l.v59 as i64).wrapping_add(3_i64)));
            return Some(if (l.v55 != l.v57) { 131 } else { 132 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if (l.v54 != 0_i64) { 134 } else { 137 });
        }
        134 => {
            return Some(136);
        }
        135 => {
            l.v54 = (l.v54 as i64).wrapping_sub(1_i64) as i64;
            return Some(133);
        }
        136 => {
            l.v63 = (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(272_i64))));
            let _ = (l.v63, l.v48);
            let _ = ((l.v63.wrapping_add(536_i64)), 0_i64);
            return Some(133);
        }
        137 => {
            l.v143 = l.v140;
            l.v142 = ((l.v139 as i64) as i128);
            l.v141 = ((l.v138 as i64) as i128);
            return Some(if ((l.v133 as i64) == 0_i64) { 138 } else { 139 });
        }
        138 => {
            l.v48 = (l.v112 as i64);
            return Some(139);
        }
        139 => {
            l.v64 = ((l.v48.wrapping_add(269_i64)) as u64);
            l.v65 = (((l.v56 as i64).wrapping_add(1_i64)) as u64);
            l.v66 = (l.v48.wrapping_add(((12_i64.wrapping_mul((l.v56 as i64))).wrapping_add(4_i64))));
            l.v67 = (((l.v64 as i64).wrapping_sub((l.v56 as i64))) as u32);
            return Some(if ((l.v64 as i64) <= (l.v56 as i64)) { 140 } else { 141 });
        }
        140 => {
            let _ = (l.v66, l.v134);
            let _ = ((l.v66.wrapping_add(4_i64)), (l.v135 as i64));
            let _ = ((l.v48.wrapping_add(((12_i64.wrapping_mul((l.v56 as i64))).wrapping_add(144_i64)))), l.v137);
            let _ = ((l.v48.wrapping_add(((12_i64.wrapping_mul((l.v56 as i64))).wrapping_add(136_i64)))), (l.v136 as i64));
            return Some(142);
        }
        141 => {
            l.v121 = ((8_i64.wrapping_mul(((l.v64 as i64).wrapping_sub((l.v56 as i64))))) as u64);
            l.v144 = (3_i64.wrapping_mul((l.v56 as i64)));
            l.v118 = (((l.v64 as i64).wrapping_sub((l.v56 as i64))) as u32);
            let _ = memmove(&[(l.v48.wrapping_add(((12_i64.wrapping_mul((l.v65 as i64))).wrapping_add(4_i64)))), (l.v48.wrapping_add(((12_i64.wrapping_mul((l.v56 as i64))).wrapping_add(4_i64)))), (3_i64.wrapping_mul((l.v121 as i64)))]);
            let _ = (l.v66, l.v134);
            let _ = ((l.v66.wrapping_add(4_i64)), (l.v135 as i64));
            l.v68 = l.v144;
            l.v3 = (l.na as i64);
            let _ = memmove(&[(l.v48.wrapping_add(((12_i64.wrapping_mul((l.v65 as i64))).wrapping_add(136_i64)))), (l.v48.wrapping_add(((4_i64.wrapping_mul(l.v144)).wrapping_add(136_i64)))), (3_i64.wrapping_mul((l.v121 as i64)))]);
            let _ = ((l.v48.wrapping_add(((4_i64.wrapping_mul(l.v144)).wrapping_add(136_i64)))), (l.v136 as i64));
            let _ = ((l.v48.wrapping_add(((4_i64.wrapping_mul(l.v68)).wrapping_add(144_i64)))), l.v137);
            let _ = memmove(&[(l.v48.wrapping_add(((4_i64.wrapping_mul(l.v108)).wrapping_add(280_i64)))), (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v65 as i64))).wrapping_add(272_i64)))), (l.v121 as i64)]);
            l.v67 = ((l.v118 as i64) as u32);
            l.v56 = (l.v108 as u64);
            return Some(142);
        }
        142 => {
            l.v34 = l.v124;
            l.v69 = ((l.v64 as i64).wrapping_add(2_i64));
            let _ = ((l.v48.wrapping_add(((4_i64.wrapping_mul((l.v56 as i64))).wrapping_add(276_i64)))), (l.v130 as i64));
            let _ = ((l.v48.wrapping_add(269_i64)), ((l.v64 as i64).wrapping_add(1_i64)));
            l.v6 = ((l.v128 as i64) as u64);
            return Some(if ((l.v65 as i64) < ((l.v64 as i64).wrapping_add(2_i64))) { 143 } else { 154 });
        }
        143 => {
            l.v70 = (((((l.v64 as i64).wrapping_sub((l.v56 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v70 as i64) != 0_i64) { 144 } else { 149 });
        }
        144 => {
            l.j = 0_i64;
            return Some(145);
        }
        145 => {
            return Some(if (l.j != (l.v70 as i64)) { 146 } else { 148 });
        }
        146 => {
            l.v72 = (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v56 as i64))).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = (l.v72, l.v48);
            l.v13 = (((l.v65 as i64).wrapping_add(l.j)) as u64);
            return Some(145);
        }
        147 => {
            let _ = ((l.v72.wrapping_add(536_i64)), ((l.v65 as i64).wrapping_add(0_i64)));
            return Some(145);
        }
        148 => {
            l.v65 = ((l.v65 as i64).wrapping_add(l.j) as u64);
            return Some(149);
        }
        149 => {
            return Some(if ((l.v67 as i64) >= 3_i64) { 150 } else { 153 });
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v73 = (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v65 as i64))).wrapping_add(272_i64))));
            let _ = (l.v73, l.v48);
            let _ = ((l.v73.wrapping_add(536_i64)), (l.v65 as i64));
            l.v74 = (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v65 as i64))).wrapping_add(276_i64))));
            let _ = (l.v74, l.v48);
            let _ = ((l.v74.wrapping_add(536_i64)), ((l.v65 as i64).wrapping_add(1_i64)));
            l.v75 = (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v65 as i64))).wrapping_add(280_i64))));
            let _ = (l.v75, l.v48);
            let _ = ((l.v75.wrapping_add(536_i64)), ((l.v65 as i64).wrapping_add(2_i64)));
            l.v76 = (l.v48.wrapping_add(((4_i64.wrapping_mul((l.v65 as i64))).wrapping_add(284_i64))));
            let _ = (l.v76, l.v48);
            let _ = ((l.v76.wrapping_add(536_i64)), ((l.v65 as i64).wrapping_add(3_i64)));
            l.v65 = ((l.v65 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v65 as i64) != l.v69) { 151 } else { 152 });
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v148 = l.v143;
            l.v147 = ((l.v142 as i64) as i128);
            l.v146 = ((l.v141 as i64) as i128);
            l.v5 = l.ptr;
            return Some(if (l.v124 == -1_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(73);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v40 = (l.v145.wrapping_add(1_i64));
            l.v137 = l.v148;
            l.v136 = ((l.v147 as i64) as i128);
            l.v135 = ((l.v146 as i64) as i128);
            l.v43 = ((l.v112 as i64) as u64);
            l.v39 = ((l.v112 as i64) as u64);
            l.v41 = (l.v31 as u64);
            l.v42 = l.v124;
            l.v4 = l.v132;
            return Some(if ((l.v112 as i64) == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(77);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x106aaf0 | source=crates/kr-platform/src/storage.rs:14 | blocks=160..187
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_106aaf0_part4(l: &mut Locals106AAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(89);
        }
        161 => {
            return Some(89);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = sub_16c986(&[8_i64, 544_i64]);
            return Some(165);
        }
        165 => {
            l.v114 = (l.v114 as i64).wrapping_sub(1_i64) as u64;
            l.v12 = ((l.v22 as i64).wrapping_add(((8_i64.wrapping_mul((l.v16 as i64))).wrapping_add(544_i64))));
            return Some(45);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v17 = (l.v14.wrapping_add(24_i64));
            l.v18 = ((l.v14.wrapping_add(16_i64)) as u64);
            l.v19 = ((l.na as i64).wrapping_sub((l.v18 as i64)));
            return Some(if ((l.na as i64) < (l.v18 as i64)) { 168 } else { 169 });
        }
        168 => {
            l.v18 = ((l.na as i64) as u64);
            return Some(169);
        }
        169 => {
            l.v20 = (memcmp(&[l.v8, (l.v14.wrapping_add(8_i64)), (l.v18 as i64)]) as i32);
            l.v13 = (l.v8 as u64);
            return Some(if ((l.v20 as i64) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v19 = (l.v20 as i64);
            return Some(171);
        }
        171 => {
            l.v21 = (((if (l.v19 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v19 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as u64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v14 = l.v17;
            return Some(if ((l.v21 as i64) == 1_i64) { 46 } else { 172 });
        }
        172 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 173 } else { 175 });
        }
        173 => {
            l.v22 = ((l.v110 as i64) as u64);
            l.v23 = ((l.v106 as i64) as u64);
            return Some(48);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v3 = (l.na as i64);
            return Some(if ((l.na as i64) != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[l.v8]);
            return Some(177);
        }
        177 => {
            l.v24 = (3_i64.wrapping_mul((l.v16 as i64)));
            l.v25 = ((l.v110 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(272_i64))));
            l.v13 = (((l.v110 as i64).wrapping_add(((24_i64.wrapping_mul((l.v16 as i64))).wrapping_add(280_i64)))) as u64);
            let _ = (((l.v110 as i64).wrapping_add(((8_i64.wrapping_mul(l.v24)).wrapping_add(272_i64)))), (l.v6 as i64));
            let _ = (((l.v110 as i64).wrapping_add(((8_i64.wrapping_mul(l.v24)).wrapping_add(280_i64)))), (l.v119 as i64));
            let _ = (((l.v110 as i64).wrapping_add(((8_i64.wrapping_mul(l.v24)).wrapping_add(288_i64)))), (l.v6 as i64));
            l.v5 = l.ptr;
            l.v4 = l.v132;
            return Some(if ((l.v25.wrapping_sub(1_i64)) <= -3_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = free(&[(l.v13 as i64)]);
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if (((l.v127 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.v13 as i64)]) == 0_i64))) { 181 } else { 182 });
        }
        181 => {
            let _ = (0_i64, 1_i64);
            return Some(182);
        }
        182 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(184);
        }
        184 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            let _ = sub_b70390(&[l.v3, (l.v6 as i64)]);
            return Some(if (l.v4 != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = free(&[l.v5]);
            return Some(186);
        }
        186 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x106aaf0 | size=4112B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_106aaf0(mut src: i64, mut n: i64, mut a3: i64) {
    let mut l = Locals106AAF0 {
        a3,
        i: 0_i64,
        j: 0_i64,
        n,
        na: 0_u64,
        ptr: 0_i64,
        src,
        v10: 0_i64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0.0_f64,
        v106: 0_u64,
        v107: 0_i8,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_u32,
        v114: 0_u64,
        v115: 0_i16,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_u32,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v127: 0_i8,
        v128: 0_u64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_u64,
        v132: 0_i64,
        v133: 0_i8,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i32,
        v21: 0_i8,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i8,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i8,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i32,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i16,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_u32,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i32,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i8,
        v91: 0_u32,
        v92: 0_i32,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_106aaf0_part0(&mut l, _pc),
            1 => sub_106aaf0_part1(&mut l, _pc),
            2 => sub_106aaf0_part2(&mut l, _pc),
            3 => sub_106aaf0_part3(&mut l, _pc),
            4 => sub_106aaf0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x5a6470 | size=663B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a6470(mut src: i64, mut n: i64, mut a3: i64, mut a4: f64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18b2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a6710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = a3;
                v6 = (a3.wrapping_add(1_i64));
                v7 = ((a3.wrapping_add(2_i64)) as u64);
                _pc = if (0_i64 == 2_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 7;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 13;
            }
            5 => {
                v16 = (a3.wrapping_add(1_i64));
                v17 = src;
                let _ = sub_18b2d0(&[]);
                src = v17;
                v6 = v16;
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 15;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 21;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v18 = v6;
                v19 = src;
                let _ = sub_220730(&[0_i64]);
                src = v19;
                v6 = v18;
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v8 = (0_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 25;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v25 = 0_i64;
                v26 = (((((v26 as i64) >> 8) << 8) | (((v8 as i64) as u8) as i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v25, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v20 = v6;
                v21 = src;
                v22 = (sub_220540(&[src]) as i8);
                src = v21;
                v6 = v20;
                v8 = (((v22 as i64) ^ 1_i64) as i8);
                _pc = if (0_i64 != 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 19;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = if (n < 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_16c9a0(&[src, n, a3]);
                _pc = 27;
            }
            27 => {
                v24 = ((v8 as i64) as i8);
                v9 = 1_i64;
                v10 = 1_i64;
                _pc = if (n != 0_i64) { 28 } else { 32 };
            }
            28 => {
                v28 = v5;
                v11 = v6;
                v12 = src;
                v13 = malloc(&[n]);
                _pc = if (v13 == 0_i64) { 29 } else { 31 };
            }
            29 => {
                let _ = sub_16c973(&[1_i64, n]);
                _pc = 37;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v10 = v13;
                let _ = memcpy(&[v13, v12, n]);
                v6 = v11;
                v5 = v28;
                _pc = 32;
            }
            32 => {
                v29 = n;
                v30 = v10;
                v31 = n;
                _pc = if ((v7 as i64) != 0_i64) { 33 } else { 39 };
            }
            33 => {
                v14 = malloc(&[(v7 as i64)]);
                _pc = if (v14 != 0_i64) { 34 } else { 36 };
            }
            34 => {
                v9 = v14;
                let _ = memcpy(&[v14, v6, (v7 as i64)]);
                _pc = 40;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v23 = (sub_16c973(&[1_i64, (v7 as i64)]) as f64);
                let _ = sub_5a6710(&[(v23 as i64)]);
                return;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v25 = (v7 as i64);
                v26 = v9;
                v27 = ((v7 as i64) as u64);
                let _ = sub_5a6710(&[(a4 as i64)]);
                _pc = if (v32 > 0_i64) { 41 } else { 42 };
            }
            41 => {
                let _ = free(&[ptr]);
                _pc = 42;
            }
            42 => {
                _pc = if (((v24 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[v15]) == 0_i64))) { 43 } else { 44 };
            }
            43 => {
                let _ = (0_i64, 1_i64);
                _pc = 44;
            }
            44 => {
                _pc = if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 45 } else { 46 };
            }
            45 => {
                let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
                _pc = 46;
            }
            46 => {
                let _ = _InterlockedIncrement64(&[0_i64]);
                let _ = sub_b70390(&[n, (v7 as i64)]);
                _pc = if (v5 != 0_i64) { 47 } else { 48 };
            }
            47 => {
                let _ = free(&[v6]);
                _pc = 48;
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x602c00 | size=637B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_602c00(mut src: i64, mut n: u64, mut a3: i64, mut a4: u64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18b2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a6710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_602e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a4 as i64) != 0_i64) { 1 } else { 12 };
            }
            1 => {
                v8 = malloc(&[(a4 as i64)]);
                _pc = if (v8 == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 45;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v9 = v8;
                let _ = memcpy(&[v8, a3, (a4 as i64)]);
                _pc = if (0_i64 == 2_i64) { 5 } else { 11 };
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 24;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 16;
            }
            12 => {
                v9 = (0_i64.wrapping_add(1_i64));
                _pc = if (0_i64 == 2_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 6;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = sub_18b2d0(&[]);
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 17 } else { 23 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 26;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 32;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = sub_220730(&[0_i64]);
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 25 } else { 31 };
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v10 = (0_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 36;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v20 = 0_i64;
                v21 = (((((v21 as i64) >> 8) << 8) | (((v10 as i64) as u8) as i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v20, 0_i64, 0_i64]);
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v10 = ((sub_220540(&[src]) ^ 1_i64) as i8);
                _pc = if (0_i64 != 0_i64) { 33 } else { 35 };
            }
            33 => {
                _pc = 30;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v11 = malloc(&[(n as i64)]);
                _pc = if (v11 == 0_i64) { 37 } else { 40 };
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v19 = (sub_16c973(&[1_i64, (n as i64)]) as f64);
                let _ = sub_602e80(&[(v19 as i64)]);
                return;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v12 = v11;
                let _ = memcpy(&[v11, src, (n as i64)]);
                v23 = ((n as i64) as u64);
                v24 = v12;
                v25 = ((n as i64) as u64);
                _pc = if ((a4 as i64) == 0_i64) { 41 } else { 43 };
            }
            41 => {
                v15 = 1_i64;
                _pc = 48;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v14 = malloc(&[(a4 as i64)]);
                _pc = if (v14 == 0_i64) { 44 } else { 47 };
            }
            44 => {
                _pc = 45;
            }
            45 => {
                let _ = sub_16c973(&[1_i64, (a4 as i64)]);
                _pc = 38;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v15 = v14;
                let _ = memcpy(&[v14, v9, (a4 as i64)]);
                _pc = 48;
            }
            48 => {
                v20 = (a4 as i64);
                v21 = v15;
                v22 = ((a4 as i64) as u64);
                let _ = sub_5a6710(&[(v13 as i64)]);
                _pc = if (v26 > 0_i64) { 49 } else { 50 };
            }
            49 => {
                let _ = free(&[ptr]);
                _pc = 50;
            }
            50 => {
                _pc = if (((v10 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[v16]) == 0_i64))) { 51 } else { 52 };
            }
            51 => {
                let _ = (0_i64, 1_i64);
                _pc = 52;
            }
            52 => {
                _pc = if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64, v17, v18, v20, v21, (v22 as i64), (v23 as i64), v24, (v25 as i64)]);
                _pc = 54;
            }
            54 => {
                let _ = _InterlockedIncrement64(&[0_i64]);
                let _ = sub_b70390(&[(n as i64), (a4 as i64)]);
                _pc = if ((a4 as i64) != 0_i64) { 55 } else { 56 };
            }
            55 => {
                let _ = free(&[v9]);
                _pc = 56;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa4c310 | size=663B | source=crates/kr-platform/src/storage.rs:14
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:14 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a4c310(mut src: i64, mut n: i64, mut a3: i64, mut a4: f64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a2ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4c5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = a3;
                v6 = (a3.wrapping_add(1_i64));
                v7 = ((a3.wrapping_add(2_i64)) as u64);
                _pc = if (0_i64 == 2_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 7;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 13;
            }
            5 => {
                v16 = (a3.wrapping_add(1_i64));
                v17 = src;
                let _ = sub_1a2ab0(&[]);
                src = v17;
                v6 = v16;
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 15;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 21;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v18 = v6;
                v19 = src;
                let _ = sub_220730(&[0_i64]);
                src = v19;
                v6 = v18;
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v8 = (0_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 25;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v25 = 0_i64;
                v26 = (((((v26 as i64) >> 8) << 8) | (((v8 as i64) as u8) as i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v25, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v20 = v6;
                v21 = src;
                v22 = (sub_220540(&[src]) as i8);
                src = v21;
                v6 = v20;
                v8 = (((v22 as i64) ^ 1_i64) as i8);
                _pc = if (0_i64 != 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 19;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = if (n < 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_16c9a0(&[src, n, a3]);
                _pc = 27;
            }
            27 => {
                v24 = ((v8 as i64) as i8);
                v9 = 1_i64;
                v10 = 1_i64;
                _pc = if (n != 0_i64) { 28 } else { 32 };
            }
            28 => {
                v28 = v5;
                v11 = v6;
                v12 = src;
                v13 = malloc(&[n]);
                _pc = if (v13 == 0_i64) { 29 } else { 31 };
            }
            29 => {
                let _ = sub_16c973(&[1_i64, n]);
                _pc = 37;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v10 = v13;
                let _ = memcpy(&[v13, v12, n]);
                v6 = v11;
                v5 = v28;
                _pc = 32;
            }
            32 => {
                v29 = n;
                v30 = v10;
                v31 = n;
                _pc = if ((v7 as i64) != 0_i64) { 33 } else { 39 };
            }
            33 => {
                v14 = malloc(&[(v7 as i64)]);
                _pc = if (v14 != 0_i64) { 34 } else { 36 };
            }
            34 => {
                v9 = v14;
                let _ = memcpy(&[v14, v6, (v7 as i64)]);
                _pc = 40;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v23 = (sub_16c973(&[1_i64, (v7 as i64)]) as f64);
                let _ = sub_a4c5b0(&[(v23 as i64)]);
                return;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v25 = (v7 as i64);
                v26 = v9;
                v27 = ((v7 as i64) as u64);
                let _ = sub_a4c5b0(&[(a4 as i64)]);
                _pc = if (v32 > 0_i64) { 41 } else { 42 };
            }
            41 => {
                let _ = free(&[ptr]);
                _pc = 42;
            }
            42 => {
                _pc = if (((v24 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[v15]) == 0_i64))) { 43 } else { 44 };
            }
            43 => {
                let _ = (0_i64, 1_i64);
                _pc = 44;
            }
            44 => {
                _pc = if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 45 } else { 46 };
            }
            45 => {
                let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
                _pc = 46;
            }
            46 => {
                let _ = _InterlockedIncrement64(&[0_i64]);
                let _ = sub_b70390(&[n, (v7 as i64)]);
                _pc = if (v5 != 0_i64) { 47 } else { 48 };
            }
            47 => {
                let _ = free(&[v6]);
                _pc = 48;
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa6f5a0 | size=637B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a6f5a0(mut src: i64, mut n: u64, mut a3: i64, mut a4: u64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a2ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4c5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a4 as i64) != 0_i64) { 1 } else { 12 };
            }
            1 => {
                v8 = malloc(&[(a4 as i64)]);
                _pc = if (v8 == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 45;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v9 = v8;
                let _ = memcpy(&[v8, a3, (a4 as i64)]);
                _pc = if (0_i64 == 2_i64) { 5 } else { 11 };
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 24;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 16;
            }
            12 => {
                v9 = (0_i64.wrapping_add(1_i64));
                _pc = if (0_i64 == 2_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 6;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = sub_1a2ab0(&[]);
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 17 } else { 23 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 26;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 32;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = sub_220730(&[0_i64]);
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 25 } else { 31 };
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v10 = (0_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 36;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v20 = 0_i64;
                v21 = (((((v21 as i64) >> 8) << 8) | (((v10 as i64) as u8) as i64)));
                let _ = sub_172770(&[0_i64, 43_i64, v20, 0_i64, 0_i64]);
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v10 = ((sub_220540(&[src]) ^ 1_i64) as i8);
                _pc = if (0_i64 != 0_i64) { 33 } else { 35 };
            }
            33 => {
                _pc = 30;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v11 = malloc(&[(n as i64)]);
                _pc = if (v11 == 0_i64) { 37 } else { 40 };
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v19 = (sub_16c973(&[1_i64, (n as i64)]) as f64);
                let _ = sub_a6f820(&[(v19 as i64)]);
                return;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v12 = v11;
                let _ = memcpy(&[v11, src, (n as i64)]);
                v23 = ((n as i64) as u64);
                v24 = v12;
                v25 = ((n as i64) as u64);
                _pc = if ((a4 as i64) == 0_i64) { 41 } else { 43 };
            }
            41 => {
                v15 = 1_i64;
                _pc = 48;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v14 = malloc(&[(a4 as i64)]);
                _pc = if (v14 == 0_i64) { 44 } else { 47 };
            }
            44 => {
                _pc = 45;
            }
            45 => {
                let _ = sub_16c973(&[1_i64, (a4 as i64)]);
                _pc = 38;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v15 = v14;
                let _ = memcpy(&[v14, v9, (a4 as i64)]);
                _pc = 48;
            }
            48 => {
                v20 = (a4 as i64);
                v21 = v15;
                v22 = ((a4 as i64) as u64);
                let _ = sub_a4c5b0(&[(v13 as i64)]);
                _pc = if (v26 > 0_i64) { 49 } else { 50 };
            }
            49 => {
                let _ = free(&[ptr]);
                _pc = 50;
            }
            50 => {
                _pc = if (((v10 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[v16]) == 0_i64))) { 51 } else { 52 };
            }
            51 => {
                let _ = (0_i64, 1_i64);
                _pc = 52;
            }
            52 => {
                _pc = if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64, v17, v18, v20, v21, (v22 as i64), (v23 as i64), v24, (v25 as i64)]);
                _pc = 54;
            }
            54 => {
                let _ = _InterlockedIncrement64(&[0_i64]);
                let _ = sub_b70390(&[(n as i64), (a4 as i64)]);
                _pc = if ((a4 as i64) != 0_i64) { 55 } else { 56 };
            }
            55 => {
                let _ = free(&[v9]);
                _pc = 56;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=187 | chunks=5
#[allow(dead_code)]
struct LocalsAF5FD0 {
    a3: i64,
    i: i64,
    j: i64,
    n: i64,
    na: u64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    s1b: u16,
    src: u64,
    v10: i64,
    v100: i8,
    v101: u32,
    v102: i32,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: u64,
    v11: i64,
    v110: u64,
    v111: u64,
    v112: u64,
    v113: u64,
    v114: i8,
    v115: f64,
    v116: i64,
    v117: i64,
    v12: i64,
    v121: u64,
    v122: i8,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: u64,
    v129: u32,
    v13: u64,
    v130: i8,
    v131: u64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i8,
    v137: u64,
    v138: i16,
    v139: i64,
    v14: i64,
    v141: i64,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: i64,
    v154: i128,
    v155: i128,
    v156: i64,
    v16: u64,
    v17: i64,
    v18: i32,
    v19: i8,
    v20: u64,
    v21: bool,
    v22: i64,
    v23: i64,
    v24: bool,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u64,
    v60: u64,
    v61: i64,
    v62: u64,
    v63: i32,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i8,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i16,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: u64,
    v77: i64,
    v78: u32,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: u16,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: u64,
}

// split-helper 1/5 | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_af5fd0_part0(l: &mut LocalsAF5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af7000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = l.n;
            l.v4 = l.a3;
            l.v5 = (l.a3.wrapping_add(1_i64));
            l.v6 = ((l.a3.wrapping_add(2_i64)) as u64);
            return Some(if (0_i64 == 2_i64) { 1 } else { 5 });
        }
        1 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(13);
        }
        5 => {
            l.v108 = ((l.a3.wrapping_add(2_i64)) as u64);
            l.v109 = ((l.src as i64) as u64);
            let _ = sub_1a6ba0(&[]);
            l.src = ((l.v109 as i64) as u64);
            l.v6 = ((l.v108 as i64) as u64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(15);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v110 = ((l.v6 as i64) as u64);
            l.v111 = ((l.src as i64) as u64);
            let _ = sub_220730(&[0_i64]);
            l.src = ((l.v111 as i64) as u64);
            l.v6 = ((l.v110 as i64) as u64);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v136 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(25);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v145 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v145 as i64)]), (l.v136 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v145 as i64), 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v112 = ((l.v6 as i64) as u64);
            l.v113 = ((l.src as i64) as u64);
            l.v114 = (sub_220540(&[(l.src as i64)]) as i8);
            l.src = ((l.v113 as i64) as u64);
            l.v6 = ((l.v112 as i64) as u64);
            l.v136 = (((l.v114 as i64) ^ 1_i64) as i8);
            return Some(if (0_i64 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(19);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if (l.v3 < 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_16c9a0(&[(l.src as i64), l.n, l.a3]);
            return Some(27);
        }
        27 => {
            l.v127 = 1_i64;
            l.s1 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v3 != 0_i64) { 28 } else { 32 });
        }
        28 => {
            l.v7 = (l.src as i64);
            l.v8 = malloc(&[l.v3]);
            return Some(if (l.v8 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            return Some(35);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.s1 = l.v8;
            let _ = memcpy(&[l.v8, l.v7, l.v3]);
            return Some(32);
        }
        32 => {
            return Some(if ((l.v6 as i64) != 0_i64) { 33 } else { 38 });
        }
        33 => {
            l.v9 = malloc(&[(l.v6 as i64)]);
            return Some(if (l.v9 == 0_i64) { 34 } else { 37 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v115 = (sub_16c973(&[1_i64, (l.v6 as i64)]) as f64);
            let _ = sub_af7000(&[(l.v115 as i64)]);
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v127 = l.v9;
            let _ = memcpy(&[l.v9, l.v5, (l.v6 as i64)]);
            return Some(38);
        }
        38 => {
            l.v10 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 39 } else { 44 });
        }
        39 => {
            l.v25 = malloc(&[544_i64]);
            return Some(if (l.v25 != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_af5fd0_part1(l: &mut LocalsAF5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (l.v25, 0_i64);
            let _ = (0_i64, l.v25);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v25.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v25.wrapping_add(1_i64)), l.v3);
            let _ = ((l.v25.wrapping_add(2_i64)), l.s1);
            let _ = ((l.v25.wrapping_add(3_i64)), l.v3);
            let _ = ((l.v25.wrapping_add(34_i64)), (l.v6 as i64));
            let _ = ((l.v25.wrapping_add(35_i64)), l.v127);
            let _ = ((l.v25.wrapping_add(36_i64)), (l.v6 as i64));
            // ++qword_32858D0;
            return Some(180);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(164);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v137 = ((l.v6 as i64) as u64);
            l.v141 = l.v4;
            l.na = (l.v3 as u64);
            l.ptr = l.v5;
            l.v11 = 0_i64;
            return Some(45);
        }
        45 => {
            l.v116 = l.v10;
            l.v121 = ((l.v10.wrapping_add(538_i64)) as u64);
            l.v12 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v121 as i64)))));
            l.v13 = (-1_i64 as u64);
            l.v133 = (l.v10.wrapping_add(8_i64));
            l.v14 = (l.v10.wrapping_add(8_i64));
            return Some(46);
        }
        46 => {
            return Some(if (l.v12 == 0_i64) { 47 } else { 167 });
        }
        47 => {
            l.v20 = ((l.v121 as i64) as u64);
            l.v13 = ((l.v121 as i64) as u64);
            return Some(48);
        }
        48 => {
            l.v21 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v22 = l.v116;
            return Some(if ((l.v21 as i64) != 0_i64) { 49 } else { 165 });
        }
        49 => {
            l.v3 = (l.na as i64);
            return Some(if ((l.v20 as i64) < 11_i64) { 50 } else { 54 });
        }
        50 => {
            l.v26 = (3_i64.wrapping_mul((l.v13 as i64)));
            l.v27 = (l.v133.wrapping_add((24_i64.wrapping_mul((l.v13 as i64)))));
            l.v5 = l.ptr;
            return Some(if ((l.v20 as i64) > (l.v13 as i64)) { 51 } else { 52 });
        }
        51 => {
            l.v28 = (24_i64.wrapping_mul((l.v13 as i64)));
            l.v29 = (l.v133.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(24_i64))));
            l.v30 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v20 as i64).wrapping_sub((l.v13 as i64))))))) as u64);
            let _ = memmove(&[l.v29, l.v27, (l.v30 as i64)]);
            l.v31 = (l.v116.wrapping_add((l.v28.wrapping_add(272_i64))));
            l.v32 = (l.v116.wrapping_add((l.v28.wrapping_add(296_i64))));
            l.v3 = (l.na as i64);
            let _ = memmove(&[l.v32, l.v31, (l.v30 as i64)]);
            l.v22 = l.v116;
            return Some(52);
        }
        52 => {
            let _ = (l.v27, l.v3);
            let _ = ((l.v27.wrapping_add(1_i64)), l.s1);
            let _ = ((l.v27.wrapping_add(2_i64)), l.v3);
            let _ = ((l.v22.wrapping_add(((8_i64.wrapping_mul(l.v26)).wrapping_add(272_i64)))), (l.v137 as i64));
            let _ = ((l.v22.wrapping_add(((8_i64.wrapping_mul(l.v26)).wrapping_add(280_i64)))), l.v127);
            let _ = ((l.v22.wrapping_add(((8_i64.wrapping_mul(l.v26)).wrapping_add(288_i64)))), (l.v137 as i64));
            l.v6 = ((l.v137 as i64) as u64);
            let _ = ((l.v22.wrapping_add(538_i64)), ((l.v20 as i64).wrapping_add(1_i64)));
            return Some(73);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if ((l.v13 as i64) >= 5_i64) { 55 } else { 62 });
        }
        55 => {
            return Some(if ((l.v13 as i64) == 5_i64) { 56 } else { 57 });
        }
        56 => {
            l.v34 = (0_i64 as i8);
            l.v33 = 5_i64;
            return Some(61);
        }
        57 => {
            return Some(if ((l.v13 as i64) == 6_i64) { 58 } else { 59 });
        }
        58 => {
            l.v33 = 5_i64;
            l.v34 = (1_i64 as i8);
            l.v13 = (0_i64 as u64);
            return Some(60);
        }
        59 => {
            l.v13 = ((l.v13 as i64).wrapping_sub(7_i64) as u64);
            l.v33 = 6_i64;
            l.v34 = (1_i64 as i8);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            l.v33 = 4_i64;
            l.v34 = (0_i64 as i8);
            return Some(63);
        }
        63 => {
            l.v35 = malloc(&[544_i64]);
            return Some(if (l.v35 != 0_i64) { 64 } else { 163 });
        }
        64 => {
            l.v36 = l.v35;
            l.v122 = ((l.v34 as i64) as i8);
            let _ = (l.v35, 0_i64);
            l.v37 = (((l.v116.wrapping_add(538_i64)).wrapping_add((!l.v33))) as u64);
            let _ = ((l.v35.wrapping_add(269_i64)), (l.v37 as i64));
            return Some(if ((l.v37 as i64) >= 12_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_172550(&[0_i64, (l.v37 as i64), 11_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            l.v138 = (l.v33 as i16);
            l.v38 = (24_i64.wrapping_mul(l.v33));
            l.v39 = ((24_i64.wrapping_mul((l.v37 as i64))) as u64);
            let _ = memcpy(&[(l.v35.wrapping_add(4_i64)), (l.v38.wrapping_add((l.v133.wrapping_add(24_i64)))), (24_i64.wrapping_mul((l.v37 as i64)))]);
            let _ = memcpy(&[(l.v36.wrapping_add(136_i64)), (l.v38.wrapping_add((l.v116.wrapping_add(296_i64)))), (l.v39 as i64)]);
            let _ = ((l.v116.wrapping_add(538_i64)), (l.v138 as i64));
            l.v40 = (l.v133.wrapping_add(l.v38));
            l.v145 = ((l.v133.wrapping_add((l.v38.wrapping_add(8_i64)))) as i128);
            l.v147 = (l.v116.wrapping_add((l.v38.wrapping_add(288_i64))));
            l.v146 = ((l.v116.wrapping_add((l.v38.wrapping_add(272_i64)))) as i128);
            l.v41 = l.v36;
            return Some(if ((l.v122 as i64) == 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v41 = l.v116;
            return Some(69);
        }
        69 => {
            l.v42 = ((l.v41.wrapping_add(538_i64)) as u64);
            l.v43 = (3_i64.wrapping_mul((l.v13 as i64)));
            l.v44 = (l.v41.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(8_i64))));
            l.v45 = l.v116;
            return Some(if ((l.v42 as i64) > (l.v13 as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v46 = (24_i64.wrapping_mul((l.v13 as i64)));
            l.v47 = (l.v41.wrapping_add((8_i64.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(24_i64))))));
            l.v48 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v42 as i64).wrapping_sub((l.v13 as i64))))))) as u64);
            l.v123 = l.v43;
            l.v134 = l.v44;
            l.v49 = l.v40;
            let _ = memmove(&[l.v47, l.v44, (l.v48 as i64)]);
            let _ = memmove(&[(l.v41.wrapping_add((l.v46.wrapping_add(296_i64)))), (l.v41.wrapping_add((l.v46.wrapping_add(272_i64)))), (l.v48 as i64)]);
            l.v44 = l.v134;
            l.v43 = l.v123;
            l.v40 = l.v49;
            l.v45 = l.v116;
            return Some(71);
        }
        71 => {
            l.v3 = (l.na as i64);
            let _ = (l.v44, (l.na as i64));
            let _ = ((l.v44.wrapping_add(1_i64)), l.s1);
            let _ = ((l.v44.wrapping_add(2_i64)), (l.na as i64));
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(272_i64)))), (l.v137 as i64));
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(280_i64)))), l.v127);
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(288_i64)))), (l.v137 as i64));
            let _ = ((l.v41.wrapping_add(538_i64)), ((l.v42 as i64).wrapping_add(1_i64)));
            l.v6 = ((l.v137 as i64) as u64);
            l.v150 = l.v147;
            l.v149 = ((l.v146 as i64) as i128);
            l.v148 = ((l.v145 as i64) as i128);
            l.v5 = l.ptr;
            return Some(if (l.v40 == -1_i64) { 72 } else { 75 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            // ++qword_32858D0;
            l.v4 = l.v141;
            return Some(180);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v144 = l.v150;
            l.v143 = ((l.v149 as i64) as i128);
            l.v142 = ((l.v148 as i64) as i128);
            l.v50 = l.v45;
            l.v4 = l.v141;
            return Some(if (l.v45 == 0_i64) { 76 } else { 88 });
        }
        76 => {
            l.v51 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v125 = l.v40;
            l.v88 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(79);
        }
        79 => {
            l.v89 = 0_i64;
            l.v90 = malloc(&[640_i64]);
            return Some(if (l.v90 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_af5fd0_part2(l: &mut LocalsAF5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_16c986(&[8_i64, 640_i64]);
            return Some(82);
        }
        82 => {
            let _ = (l.v90, 0_i64);
            let _ = ((l.v90.wrapping_add(269_i64)), 0_i64);
            let _ = ((l.v90.wrapping_add(68_i64)), l.v88);
            return Some(if (l.v89 == -1_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(84);
        }
        84 => {
            let _ = (l.v88, l.v90);
            let _ = ((l.v88.wrapping_add(536_i64)), 0_i64);
            let _ = (0_i64, l.v90);
            let _ = (0_i64, (l.v89.wrapping_add(1_i64)));
            return Some(if (l.v51 != l.v89) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            let _ = ((l.v90.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v90.wrapping_add(1_i64)), l.v125);
            let _ = ((l.v90.wrapping_add(1_i64)), (l.v142 as i64));
            let _ = ((l.v90.wrapping_add(17_i64)), (l.v143 as i64));
            let _ = ((l.v90.wrapping_add(36_i64)), l.v144);
            let _ = ((l.v90.wrapping_add(69_i64)), l.v36);
            let _ = (l.v36, l.v90);
            let _ = ((l.v36.wrapping_add(268_i64)), 1_i64);
            // ++qword_32858D0;
            l.v3 = (l.na as i64);
            l.v6 = ((l.v137 as i64) as u64);
            return Some(180);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v51 = 0_i64;
            l.v52 = l.v36;
            l.v53 = l.v40;
            return Some(89);
        }
        89 => {
            return Some(if (2_i64 != 0_i64) { 90 } else { 162 });
        }
        90 => {
            l.v54 = (l.v45.wrapping_add(536_i64));
            l.v55 = ((l.v50.wrapping_add(269_i64)) as u64);
            l.v117 = l.v50;
            l.v135 = l.v52;
            l.v139 = l.v53;
            l.v128 = ((l.v55 as i64) as u64);
            return Some(if ((l.v55 as i64) < 11_i64) { 91 } else { 108 });
        }
        91 => {
            l.v91 = l.v50;
            l.v92 = (((l.v55 as i64).wrapping_add(1_i64)) as u16);
            l.v93 = (l.v54.wrapping_add(1_i64));
            l.v94 = (3_i64.wrapping_mul(l.v54));
            l.v95 = (l.v50.wrapping_add(((12_i64.wrapping_mul(l.v54)).wrapping_add(4_i64))));
            return Some(if (l.v54 >= (l.v55 as i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v54)).wrapping_add(8_i64)))), (l.v142 as i64));
            let _ = (l.v95, l.v53);
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v54)).wrapping_add(144_i64)))), l.v144);
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v54)).wrapping_add(136_i64)))), (l.v143 as i64));
            return Some(94);
        }
        93 => {
            l.v126 = (8_i64.wrapping_mul(l.v93));
            l.v96 = (8_i64.wrapping_mul(((l.v55 as i64).wrapping_sub(l.v54))));
            l.s1b = (((l.v55 as i64).wrapping_add(1_i64)) as u16);
            l.v97 = l.v54;
            let _ = memmove(&[(l.v50.wrapping_add(((3_i64.wrapping_mul(l.v126)).wrapping_add(8_i64)))), l.v95, (24_i64.wrapping_mul(((l.v55 as i64).wrapping_sub(l.v54))))]);
            let _ = ((l.v95.wrapping_add(4_i64)), (l.v142 as i64));
            let _ = memmove(&[(l.v117.wrapping_add(((3_i64.wrapping_mul(l.v126)).wrapping_add(272_i64)))), (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(136_i64)))), (3_i64.wrapping_mul(l.v96))]);
            let _ = (l.v95, l.v139);
            let _ = ((l.v117.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(136_i64)))), (l.v143 as i64));
            let _ = ((l.v117.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(144_i64)))), l.v144);
            l.v3 = (l.na as i64);
            l.v98 = (l.v96 as u64);
            l.v5 = l.ptr;
            let _ = memmove(&[(l.v117.wrapping_add(((4_i64.wrapping_mul(l.v97)).wrapping_add(280_i64)))), (l.v117.wrapping_add((l.v126.wrapping_add(544_i64)))), (l.v98 as i64)]);
            l.v92 = ((l.s1b as i64) as u16);
            l.v55 = ((l.v128 as i64) as u64);
            l.v54 = l.v97;
            l.v52 = l.v135;
            l.v91 = l.v117;
            return Some(94);
        }
        94 => {
            l.v99 = (((l.v55 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v91.wrapping_add(((4_i64.wrapping_mul(l.v54)).wrapping_add(276_i64)))), l.v52);
            let _ = ((l.v91.wrapping_add(269_i64)), (l.v92 as i64));
            l.v6 = ((l.v137 as i64) as u64);
            return Some(if (l.v93 < ((l.v55 as i64).wrapping_add(2_i64))) { 95 } else { 106 });
        }
        95 => {
            l.v100 = ((((l.v55 as i64).wrapping_sub(l.v54)).wrapping_add(1_i64)) as i8);
            l.v101 = (((l.v55 as i64).wrapping_sub(l.v54)) as u32);
            l.v102 = (((l.v100 as i64) & 3_i64) as i32);
            return Some(if ((l.v102 as i64) != 0_i64) { 96 } else { 101 });
        }
        96 => {
            l.i = 0_i64;
            return Some(97);
        }
        97 => {
            return Some(if (l.i != (l.v102 as i64)) { 98 } else { 100 });
        }
        98 => {
            l.src = ((l.v117.wrapping_add(((4_i64.wrapping_mul(l.v54)).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.i)))))))) as u64);
            let _ = ((l.src as i64), l.v117);
            return Some(97);
        }
        99 => {
            let _ = (((l.src as i64).wrapping_add(536_i64)), (l.v93.wrapping_add(0_i64)));
            return Some(97);
        }
        100 => {
            l.v93 = (l.v93 as i64).wrapping_add(l.i);
            return Some(101);
        }
        101 => {
            return Some(if ((l.v101 as i64) >= 3_i64) { 102 } else { 105 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v104 = (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(272_i64))));
            let _ = (l.v104, l.v117);
            let _ = ((l.v104.wrapping_add(536_i64)), l.v93);
            l.v105 = (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(276_i64))));
            let _ = (l.v105, l.v117);
            let _ = ((l.v105.wrapping_add(536_i64)), (l.v93.wrapping_add(1_i64)));
            l.v106 = (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(280_i64))));
            let _ = (l.v106, l.v117);
            let _ = ((l.v106.wrapping_add(536_i64)), (l.v93.wrapping_add(2_i64)));
            l.v107 = (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(284_i64))));
            let _ = (l.v107, l.v117);
            let _ = ((l.v107.wrapping_add(536_i64)), (l.v93.wrapping_add(3_i64)));
            l.v93 = (l.v93 as i64).wrapping_add(4_i64);
            return Some(if (l.v93 != (l.v99 as i64)) { 103 } else { 104 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(73);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (l.v54 >= 5_i64) { 109 } else { 116 });
        }
        109 => {
            return Some(if (l.v54 == 5_i64) { 110 } else { 111 });
        }
        110 => {
            l.v130 = (0_i64 as i8);
            l.s1a = 5_i64;
            l.v56 = 5_i64;
            return Some(115);
        }
        111 => {
            return Some(if (l.v54 == 6_i64) { 112 } else { 113 });
        }
        112 => {
            l.v130 = (1_i64 as i8);
            l.v56 = 5_i64;
            l.s1a = 0_i64;
            return Some(114);
        }
        113 => {
            l.s1a = (l.v54.wrapping_sub(7_i64));
            l.v130 = (1_i64 as i8);
            l.v56 = 6_i64;
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(117);
        }
        116 => {
            l.s1a = (l.v45.wrapping_add(536_i64));
            l.v56 = 4_i64;
            l.v130 = (0_i64 as i8);
            return Some(117);
        }
        117 => {
            l.v57 = malloc(&[640_i64]);
            return Some(if (l.v57 == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(81);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_af5fd0_part3(l: &mut LocalsAF5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v58 = l.v57;
            l.v153 = l.v51;
            let _ = (l.v57, 0_i64);
            l.v37 = (((l.v117.wrapping_add(269_i64)).wrapping_add((!l.v56))) as u64);
            let _ = ((l.v57.wrapping_add(269_i64)), (l.v37 as i64));
            return Some(if ((l.v37 as i64) >= 12_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(66);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v36 = l.v57;
            l.v59 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v56))));
            l.v60 = ((24_i64.wrapping_mul((l.v37 as i64))) as u64);
            let _ = memcpy(&[(l.v57.wrapping_add(4_i64)), (l.v117.wrapping_add((l.v59.wrapping_add(32_i64)))), (24_i64.wrapping_mul((l.v37 as i64)))]);
            let _ = memcpy(&[(l.v58.wrapping_add(136_i64)), (l.v117.wrapping_add((l.v59.wrapping_add(296_i64)))), (l.v60 as i64)]);
            let _ = ((l.v117.wrapping_add(269_i64)), l.v56);
            l.v61 = (l.v117.wrapping_add((l.v59.wrapping_add(8_i64))));
            l.v145 = ((l.v117.wrapping_add((l.v59.wrapping_add(16_i64)))) as i128);
            l.v147 = (l.v117.wrapping_add((l.v59.wrapping_add(288_i64))));
            l.v146 = ((l.v117.wrapping_add((l.v59.wrapping_add(272_i64)))) as i128);
            l.v62 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v63 = (((l.v62 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v62 as i64) > 11_i64) { 124 } else { 125 });
        }
        124 => {
            let _ = sub_172550(&[0_i64, ((l.v62 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            l.v124 = l.v61;
            return Some(if (((l.v128 as i64).wrapping_sub(l.v56)) != (l.v63 as i64)) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(127);
        }
        127 => {
            let _ = memcpy(&[(l.v58.wrapping_add(272_i64)), (l.v117.wrapping_add(((4_i64.wrapping_mul(l.v56)).wrapping_add(276_i64)))), (8_i64.wrapping_mul((l.v63 as i64)))]);
            l.v64 = ((l.v63 as i64) & 3_i64);
            return Some(if ((l.v62 as i64) < 3_i64) { 128 } else { 130 });
        }
        128 => {
            l.v65 = 0_i64;
            l.v66 = (l.s1a as u64);
            l.v67 = ((l.v130 as i64) as i8);
            return Some(136);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v68 = ((l.v63 as i64) & 28_i64);
            l.v65 = 0_i64;
            l.v66 = (l.s1a as u64);
            l.v67 = ((l.v130 as i64) as i8);
            return Some(131);
        }
        131 => {
            l.v69 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(272_i64))));
            let _ = (l.v69, l.v58);
            l.v70 = (l.v65 as i16);
            let _ = ((l.v69.wrapping_add(536_i64)), l.v65);
            l.v71 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(276_i64))));
            let _ = (l.v71, l.v58);
            let _ = ((l.v71.wrapping_add(536_i64)), (l.v65.wrapping_add(1_i64)));
            l.v72 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(280_i64))));
            let _ = (l.v72, l.v58);
            l.src = ((l.v65.wrapping_add(2_i64)) as u64);
            let _ = ((l.v72.wrapping_add(536_i64)), (l.v65.wrapping_add(2_i64)));
            l.v73 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(284_i64))));
            l.v65 = (l.v65 as i64).wrapping_add(4_i64);
            let _ = (l.v73, l.v58);
            let _ = ((l.v73.wrapping_add(536_i64)), ((l.v70 as i64).wrapping_add(3_i64)));
            return Some(if (l.v65 != l.v68) { 131 } else { 132 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if (l.v64 != 0_i64) { 134 } else { 137 });
        }
        134 => {
            return Some(136);
        }
        135 => {
            l.v64 = (l.v64 as i64).wrapping_sub(1_i64) as i64;
            return Some(133);
        }
        136 => {
            l.v74 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(272_i64))));
            let _ = (l.v74, l.v58);
            let _ = ((l.v74.wrapping_add(536_i64)), 0_i64);
            return Some(133);
        }
        137 => {
            l.v150 = l.v147;
            l.v149 = ((l.v146 as i64) as i128);
            l.v148 = ((l.v145 as i64) as i128);
            return Some(if ((l.v67 as i64) == 0_i64) { 138 } else { 139 });
        }
        138 => {
            l.v58 = l.v117;
            return Some(139);
        }
        139 => {
            l.v75 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v76 = (((l.v66 as i64).wrapping_add(1_i64)) as u64);
            l.v77 = (l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(4_i64))));
            l.v78 = (((l.v75 as i64).wrapping_sub((l.v66 as i64))) as u32);
            return Some(if ((l.v75 as i64) <= (l.v66 as i64)) { 140 } else { 141 });
        }
        140 => {
            let _ = (l.v77, l.v139);
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v142 as i64));
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(144_i64)))), l.v144);
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(136_i64)))), (l.v143 as i64));
            return Some(142);
        }
        141 => {
            l.v131 = ((8_i64.wrapping_mul(((l.v75 as i64).wrapping_sub((l.v66 as i64))))) as u64);
            l.v152 = ((3_i64.wrapping_mul((l.v131 as i64))) as u64);
            l.v151 = (3_i64.wrapping_mul((l.v66 as i64)));
            l.v129 = (((l.v75 as i64).wrapping_sub((l.v66 as i64))) as u32);
            let _ = memmove(&[(l.v58.wrapping_add(((12_i64.wrapping_mul((l.v76 as i64))).wrapping_add(4_i64)))), (l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(4_i64)))), (3_i64.wrapping_mul((l.v131 as i64)))]);
            let _ = (l.v77, l.v139);
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v142 as i64));
            l.v79 = l.v151;
            l.v3 = (l.na as i64);
            let _ = memmove(&[(l.v58.wrapping_add(((12_i64.wrapping_mul((l.v76 as i64))).wrapping_add(136_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v151)).wrapping_add(136_i64)))), (l.v152 as i64)]);
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v151)).wrapping_add(136_i64)))), (l.v143 as i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v79)).wrapping_add(144_i64)))), l.v144);
            let _ = memmove(&[(l.v58.wrapping_add(((4_i64.wrapping_mul(l.s1a)).wrapping_add(280_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64)))), (l.v131 as i64)]);
            l.v78 = ((l.v129 as i64) as u32);
            l.v66 = (l.s1a as u64);
            return Some(142);
        }
        142 => {
            l.v40 = l.v124;
            l.v80 = ((l.v75 as i64).wrapping_add(2_i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_add(276_i64)))), l.v135);
            let _ = ((l.v58.wrapping_add(269_i64)), ((l.v75 as i64).wrapping_add(1_i64)));
            l.v6 = ((l.v137 as i64) as u64);
            return Some(if ((l.v76 as i64) < ((l.v75 as i64).wrapping_add(2_i64))) { 143 } else { 154 });
        }
        143 => {
            l.v81 = (((((l.v75 as i64).wrapping_sub((l.v66 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v81 as i64) != 0_i64) { 144 } else { 149 });
        }
        144 => {
            l.j = 0_i64;
            return Some(145);
        }
        145 => {
            return Some(if (l.j != (l.v81 as i64)) { 146 } else { 148 });
        }
        146 => {
            l.v83 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = (l.v83, l.v58);
            l.src = (((l.v76 as i64).wrapping_add(l.j)) as u64);
            return Some(145);
        }
        147 => {
            let _ = ((l.v83.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(0_i64)));
            return Some(145);
        }
        148 => {
            l.v76 = ((l.v76 as i64).wrapping_add(l.j) as u64);
            return Some(149);
        }
        149 => {
            return Some(if ((l.v78 as i64) >= 3_i64) { 150 } else { 153 });
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v84 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64))));
            let _ = (l.v84, l.v58);
            let _ = ((l.v84.wrapping_add(536_i64)), (l.v76 as i64));
            l.v85 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(276_i64))));
            let _ = (l.v85, l.v58);
            let _ = ((l.v85.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(1_i64)));
            l.v86 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(280_i64))));
            let _ = (l.v86, l.v58);
            let _ = ((l.v86.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(2_i64)));
            l.v87 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(284_i64))));
            let _ = (l.v87, l.v58);
            let _ = ((l.v87.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(3_i64)));
            l.v76 = ((l.v76 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v76 as i64) != l.v80) { 151 } else { 152 });
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v156 = l.v150;
            l.v155 = ((l.v149 as i64) as i128);
            l.v154 = ((l.v148 as i64) as i128);
            l.v5 = l.ptr;
            return Some(if (l.v124 == -1_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(73);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v51 = (l.v153.wrapping_add(1_i64));
            l.v144 = l.v156;
            l.v143 = ((l.v155 as i64) as i128);
            l.v142 = ((l.v154 as i64) as i128);
            l.v45 = l.v117;
            l.v50 = l.v117;
            l.v52 = l.v36;
            l.v53 = l.v124;
            l.v4 = l.v141;
            return Some(if (l.v117 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(77);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xaf5fd0 | source=crates/kr-platform/src/storage.rs:14 | blocks=160..187
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_af5fd0_part4(l: &mut LocalsAF5FD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(89);
        }
        161 => {
            return Some(89);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = sub_16c986(&[8_i64, 544_i64]);
            return Some(165);
        }
        165 => {
            l.v10 = (l.v116.wrapping_add(((8_i64.wrapping_mul((l.v13 as i64))).wrapping_add(544_i64))));
            return Some(45);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v15 = (l.v14.wrapping_add(24_i64));
            l.v16 = ((l.v14.wrapping_add(16_i64)) as u64);
            l.v17 = ((l.na as i64).wrapping_sub((l.v16 as i64)));
            return Some(if ((l.na as i64) < (l.v16 as i64)) { 168 } else { 169 });
        }
        168 => {
            l.v16 = ((l.na as i64) as u64);
            return Some(169);
        }
        169 => {
            l.v18 = (memcmp(&[l.s1, (l.v14.wrapping_add(8_i64)), (l.v16 as i64)]) as i32);
            return Some(if ((l.v18 as i64) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v17 = (l.v18 as i64);
            return Some(171);
        }
        171 => {
            l.v19 = (((if (l.v17 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v17 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as u64;
            l.v12 = (l.v12 as i64).wrapping_sub(24_i64);
            l.v14 = l.v15;
            return Some(if ((l.v19 as i64) == 1_i64) { 46 } else { 172 });
        }
        172 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 173 } else { 175 });
        }
        173 => {
            l.v20 = ((l.v121 as i64) as u64);
            return Some(48);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v3 = (l.na as i64);
            return Some(if ((l.na as i64) != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[l.s1]);
            return Some(177);
        }
        177 => {
            l.v23 = (3_i64.wrapping_mul((l.v13 as i64)));
            l.v24 = ((if ((l.v116.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(272_i64)))) <= 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.src = ((l.v116.wrapping_add(((24_i64.wrapping_mul((l.v13 as i64))).wrapping_add(280_i64)))) as u64);
            let _ = ((l.v116.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_add(272_i64)))), (l.v6 as i64));
            let _ = ((l.v116.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_add(280_i64)))), l.v127);
            let _ = ((l.v116.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_add(288_i64)))), (l.v6 as i64));
            l.v5 = l.ptr;
            l.v4 = l.v141;
            return Some(if (!((l.v24 as i64) != 0_i64)) { 178 } else { 179 });
        }
        178 => {
            let _ = free(&[(l.src as i64)]);
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if (((l.v136 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.src as i64)]) == 0_i64))) { 181 } else { 182 });
        }
        181 => {
            let _ = (0_i64, 1_i64);
            return Some(182);
        }
        182 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(184);
        }
        184 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            let _ = sub_b70390(&[l.v3, (l.v6 as i64)]);
            return Some(if (l.v4 != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = free(&[l.v5]);
            return Some(186);
        }
        186 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xaf5fd0 | size=4131B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_af5fd0(mut src: u64, mut n: i64, mut a3: i64) {
    let mut l = LocalsAF5FD0 {
        a3,
        i: 0_i64,
        j: 0_i64,
        n,
        na: 0_u64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_u16,
        src,
        v10: 0_i64,
        v100: 0_i8,
        v101: 0_u32,
        v102: 0_i32,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_i8,
        v115: 0.0_f64,
        v116: 0_i64,
        v117: 0_i64,
        v12: 0_i64,
        v121: 0_u64,
        v122: 0_i8,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_u64,
        v129: 0_u32,
        v13: 0_u64,
        v130: 0_i8,
        v131: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i8,
        v137: 0_u64,
        v138: 0_i16,
        v139: 0_i64,
        v14: 0_i64,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i32,
        v19: 0_i8,
        v20: 0_u64,
        v21: false,
        v22: 0_i64,
        v23: 0_i64,
        v24: false,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i16,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_u32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u16,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_af5fd0_part0(&mut l, _pc),
            1 => sub_af5fd0_part1(&mut l, _pc),
            2 => sub_af5fd0_part2(&mut l, _pc),
            3 => sub_af5fd0_part3(&mut l, _pc),
            4 => sub_af5fd0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=200 | chunks=5
#[allow(dead_code)]
struct LocalsB4AD40 {
    a3: i64,
    a4: u64,
    i: i64,
    j: i64,
    n: u64,
    na: u64,
    ptr: i64,
    src: i64,
    v10: i8,
    v100: u32,
    v101: i32,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: f64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: u64,
    v111: i64,
    v112: u64,
    v113: u64,
    v114: u64,
    v115: i64,
    v116: i16,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: u32,
    v121: i64,
    v122: i16,
    v123: u64,
    v124: i64,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: i64,
    v13: u64,
    v131: i8,
    v132: u64,
    v133: u64,
    v134: i8,
    v135: i128,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: u64,
    v146: i64,
    v147: i128,
    v148: i128,
    v149: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i32,
    v24: i8,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i16,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: u64,
    v55: i64,
    v56: i8,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: u64,
    v61: i64,
    v62: u64,
    v63: i32,
    v64: u64,
    v65: i64,
    v66: i64,
    v67: i8,
    v68: i64,
    v69: i64,
    v70: i16,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: u64,
    v77: i64,
    v78: u32,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: u64,
    v97: i64,
    v98: u64,
    v99: i8,
}

// split-helper 1/5 | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b4ad40_part0(l: &mut LocalsB4AD40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a93d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4bd70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = ((l.a4 as i64) as u64);
            return Some(if ((l.a4 as i64) != 0_i64) { 1 } else { 13 });
        }
        1 => {
            l.v8 = malloc(&[(l.a4 as i64)]);
            return Some(if (l.v8 == 0_i64) { 2 } else { 5 });
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(39);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v9 = l.v8;
            let _ = memcpy(&[l.v8, l.a3, (l.v4 as i64)]);
            return Some(if (0_i64 == 2_i64) { 6 } else { 12 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(19);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(25);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(17);
        }
        13 => {
            l.v9 = (0_i64.wrapping_add(1_i64));
            return Some(if (0_i64 == 2_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(7);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_1a93d0(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 18 } else { 24 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(27);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(33);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 26 } else { 32 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v10 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(37);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = ((l.v138 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v138 as i64)]), (l.v10 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v138 as i64), 0_i64, 0_i64]);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v10 = ((sub_220540(&[l.src]) ^ 1_i64) as i8);
            return Some(if (0_i64 != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(31);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v134 = ((l.v10 as i64) as i8);
            l.v11 = malloc(&[(l.n as i64)]);
            return Some(if (l.v11 == 0_i64) { 38 } else { 41 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v107 = (sub_16c973(&[1_i64, (l.n as i64)]) as f64);
            let _ = sub_b4bd70(&[(l.v107 as i64)]);
            return None;
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b4ad40_part1(l: &mut LocalsB4AD40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v12 = l.v11;
            let _ = memcpy(&[l.v11, l.src, (l.n as i64)]);
            return Some(if ((l.v4 as i64) != 0_i64) { 42 } else { 54 });
        }
        42 => {
            l.v14 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v14 != 0_i64) { 43 } else { 52 });
        }
        43 => {
            l.v15 = l.v14;
            let _ = memcpy(&[l.v14, l.v9, (l.v4 as i64)]);
            l.v16 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(58);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v29 = malloc(&[544_i64]);
            return Some(if (l.v29 != 0_i64) { 48 } else { 50 });
        }
        48 => {
            let _ = (l.v29, 0_i64);
            let _ = (0_i64, l.v29);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v29.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v29.wrapping_add(1_i64)), (l.n as i64));
            let _ = ((l.v29.wrapping_add(2_i64)), l.v12);
            let _ = ((l.v29.wrapping_add(3_i64)), (l.n as i64));
            let _ = ((l.v29.wrapping_add(34_i64)), (l.v4 as i64));
            let _ = ((l.v29.wrapping_add(35_i64)), l.v15);
            let _ = ((l.v29.wrapping_add(36_i64)), (l.v4 as i64));
            // ++qword_32858D0;
            return Some(193);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(179);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(3);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v15 = 1_i64;
            l.v16 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(47);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v124 = l.v15;
            l.ptr = l.v9;
            l.na = ((l.n as i64) as u64);
            l.v133 = ((l.v4 as i64) as u64);
            l.v115 = 0_i64;
            return Some(59);
        }
        59 => {
            l.v17 = (l.v16.wrapping_add(8_i64));
            l.v108 = l.v16;
            l.v110 = ((l.v16.wrapping_add(538_i64)) as u64);
            l.v18 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v110 as i64)))));
            l.v19 = (-1_i64 as u64);
            l.v121 = (l.v16.wrapping_add(8_i64));
            return Some(60);
        }
        60 => {
            return Some(if (l.v18 == 0_i64) { 61 } else { 182 });
        }
        61 => {
            l.v26 = ((l.v110 as i64) as u64);
            l.v19 = ((l.v110 as i64) as u64);
            l.v25 = l.v108;
            return Some(62);
        }
        62 => {
            return Some(if (l.v115 == 0_i64) { 63 } else { 180 });
        }
        63 => {
            l.v4 = ((l.v133 as i64) as u64);
            return Some(if ((l.v26 as i64) < 11_i64) { 64 } else { 69 });
        }
        64 => {
            l.v30 = (3_i64.wrapping_mul((l.v19 as i64)));
            l.v31 = (l.v121.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v32 = l.v124;
            return Some(if ((l.v26 as i64) > (l.v19 as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v111 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v26 as i64).wrapping_sub((l.v19 as i64)))))));
            let _ = memmove(&[(l.v121.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(24_i64)))), l.v31, l.v111]);
            let _ = memmove(&[(l.v108.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(296_i64)))), (l.v108.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(272_i64)))), l.v111]);
            l.v31 = (l.v121.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v32 = l.v124;
            l.v25 = l.v108;
            return Some(66);
        }
        66 => {
            l.n = ((l.na as i64) as u64);
            let _ = (l.v31, (l.na as i64));
            let _ = ((l.v31.wrapping_add(1_i64)), l.v12);
            let _ = ((l.v31.wrapping_add(2_i64)), (l.na as i64));
            let _ = ((l.v25.wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(272_i64)))), (l.v133 as i64));
            let _ = ((l.v25.wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(280_i64)))), l.v32);
            let _ = ((l.v25.wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(288_i64)))), (l.v133 as i64));
            let _ = ((l.v25.wrapping_add(538_i64)), ((l.v26 as i64).wrapping_add(1_i64)));
            return Some(67);
        }
        67 => {
            // ++qword_32858D0;
            l.v9 = l.ptr;
            return Some(193);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if ((l.v19 as i64) >= 5_i64) { 70 } else { 77 });
        }
        70 => {
            return Some(if ((l.v19 as i64) == 5_i64) { 71 } else { 72 });
        }
        71 => {
            l.v34 = (0_i64 as i8);
            l.v33 = 5_i64;
            return Some(76);
        }
        72 => {
            return Some(if ((l.v19 as i64) == 6_i64) { 73 } else { 74 });
        }
        73 => {
            l.v33 = 5_i64;
            l.v34 = (1_i64 as i8);
            l.v19 = (0_i64 as u64);
            return Some(75);
        }
        74 => {
            l.v19 = ((l.v19 as i64).wrapping_sub(7_i64) as u64);
            l.v33 = 6_i64;
            l.v34 = (1_i64 as i8);
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(78);
        }
        77 => {
            l.v33 = 4_i64;
            l.v34 = (0_i64 as i8);
            return Some(78);
        }
        78 => {
            l.v35 = malloc(&[544_i64]);
            return Some(if (l.v35 != 0_i64) { 79 } else { 178 });
        }
        79 => {
            l.v36 = l.v35;
            let _ = (l.v35, 0_i64);
            l.v37 = (((l.v108.wrapping_add(538_i64)).wrapping_add((!l.v33))) as u64);
            let _ = ((l.v35.wrapping_add(269_i64)), (l.v37 as i64));
            return Some(if ((l.v37 as i64) >= 12_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b4ad40_part2(l: &mut LocalsB4AD40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_172550(&[0_i64, (l.v37 as i64), 11_i64, 0_i64]);
            return Some(82);
        }
        82 => {
            l.v38 = (l.v33 as i16);
            l.v39 = (24_i64.wrapping_mul(l.v33));
            l.v126 = ((24_i64.wrapping_mul((l.v37 as i64))) as u64);
            l.v116 = ((l.v38 as i64) as i16);
            let _ = memcpy(&[(l.v35.wrapping_add(4_i64)), (l.v39.wrapping_add((l.v121.wrapping_add(24_i64)))), (24_i64.wrapping_mul((l.v37 as i64)))]);
            let _ = memcpy(&[(l.v36.wrapping_add(136_i64)), (l.v108.wrapping_add((l.v39.wrapping_add(296_i64)))), (l.v126 as i64)]);
            let _ = ((l.v108.wrapping_add(538_i64)), (l.v116 as i64));
            l.v40 = (l.v121.wrapping_add(l.v39));
            l.v138 = ((l.v121.wrapping_add((l.v39.wrapping_add(8_i64)))) as i128);
            l.v140 = (l.v108.wrapping_add((l.v39.wrapping_add(288_i64))));
            l.v139 = ((l.v108.wrapping_add((l.v39.wrapping_add(272_i64)))) as i128);
            l.v41 = l.v36;
            return Some(if ((l.v34 as i64) == 0_i64) { 83 } else { 84 });
        }
        83 => {
            l.v41 = l.v108;
            return Some(84);
        }
        84 => {
            l.v42 = ((l.v41.wrapping_add(538_i64)) as u64);
            l.v43 = (3_i64.wrapping_mul((l.v19 as i64)));
            l.v44 = (l.v41.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(8_i64))));
            l.v45 = l.v108;
            return Some(if ((l.v42 as i64) > (l.v19 as i64)) { 85 } else { 86 });
        }
        85 => {
            l.v46 = (24_i64.wrapping_mul((l.v19 as i64)));
            l.v47 = (l.v41.wrapping_add((8_i64.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(24_i64))))));
            l.v48 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v42 as i64).wrapping_sub((l.v19 as i64))))))) as u64);
            l.v112 = (l.v43 as u64);
            l.v122 = ((l.v41.wrapping_add(538_i64)) as i16);
            l.v117 = l.v40;
            l.v127 = l.v44;
            let _ = memmove(&[l.v47, l.v44, (l.v48 as i64)]);
            let _ = memmove(&[(l.v41.wrapping_add((l.v46.wrapping_add(296_i64)))), (l.v41.wrapping_add((l.v46.wrapping_add(272_i64)))), (l.v48 as i64)]);
            l.v44 = l.v127;
            l.v43 = (l.v112 as i64);
            l.v42 = ((((((l.v42 as i64) >> 16) << 16) | (((l.v122 as i64) as u16) as i64))) as u64);
            l.v40 = l.v117;
            l.v45 = l.v108;
            return Some(86);
        }
        86 => {
            l.n = ((l.na as i64) as u64);
            let _ = (l.v44, (l.na as i64));
            let _ = ((l.v44.wrapping_add(1_i64)), l.v12);
            let _ = ((l.v44.wrapping_add(2_i64)), (l.na as i64));
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(272_i64)))), (l.v133 as i64));
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(280_i64)))), l.v124);
            let _ = ((l.v41.wrapping_add(((8_i64.wrapping_mul(l.v43)).wrapping_add(288_i64)))), (l.v133 as i64));
            let _ = ((l.v41.wrapping_add(538_i64)), ((l.v42 as i64).wrapping_add(1_i64)));
            l.v143 = l.v140;
            l.v142 = ((l.v139 as i64) as i128);
            l.v141 = ((l.v138 as i64) as i128);
            return Some(if (l.v40 == -1_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(67);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v137 = l.v143;
            l.v136 = ((l.v142 as i64) as i128);
            l.v135 = ((l.v141 as i64) as i128);
            l.v49 = l.v45;
            l.v9 = l.ptr;
            return Some(if (l.v45 == 0_i64) { 90 } else { 103 });
        }
        90 => {
            l.v50 = 0_i64;
            return Some(91);
        }
        91 => {
            l.v119 = l.v40;
            l.v88 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(93);
        }
        93 => {
            l.v89 = 0_i64;
            l.v90 = malloc(&[640_i64]);
            return Some(if (l.v90 == 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = sub_16c986(&[8_i64, 640_i64]);
            return Some(96);
        }
        96 => {
            let _ = (l.v90, 0_i64);
            let _ = ((l.v90.wrapping_add(269_i64)), 0_i64);
            let _ = ((l.v90.wrapping_add(68_i64)), l.v88);
            return Some(if (l.v89 == -1_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(98);
        }
        98 => {
            let _ = (l.v88, l.v90);
            let _ = ((l.v88.wrapping_add(536_i64)), 0_i64);
            let _ = (0_i64, l.v90);
            let _ = (0_i64, (l.v89.wrapping_add(1_i64)));
            return Some(if (l.v50 != l.v89) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(100);
        }
        100 => {
            let _ = ((l.v90.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v90.wrapping_add(1_i64)), l.v119);
            let _ = ((l.v90.wrapping_add(1_i64)), (l.v135 as i64));
            let _ = ((l.v90.wrapping_add(17_i64)), (l.v136 as i64));
            let _ = ((l.v90.wrapping_add(36_i64)), l.v137);
            let _ = ((l.v90.wrapping_add(69_i64)), l.v36);
            let _ = (l.v36, l.v90);
            let _ = ((l.v36.wrapping_add(268_i64)), 1_i64);
            return Some(101);
        }
        101 => {
            // ++qword_32858D0;
            l.n = ((l.na as i64) as u64);
            return Some(193);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v50 = 0_i64;
            l.v51 = l.v36;
            l.v52 = l.v40;
            return Some(104);
        }
        104 => {
            return Some(if (2_i64 != 0_i64) { 105 } else { 177 });
        }
        105 => {
            l.v53 = ((l.v45.wrapping_add(536_i64)) as u64);
            l.v54 = ((l.v49.wrapping_add(269_i64)) as u64);
            l.v109 = l.v49;
            l.v125 = l.v51;
            l.v128 = l.v52;
            l.v123 = ((l.v54 as i64) as u64);
            return Some(if ((l.v54 as i64) < 11_i64) { 106 } else { 123 });
        }
        106 => {
            l.v91 = l.v49;
            l.v13 = (((l.v54 as i64).wrapping_add(1_i64)) as u64);
            l.v92 = (((l.v53 as i64).wrapping_add(1_i64)) as u64);
            l.v93 = (3_i64.wrapping_mul((l.v53 as i64)));
            l.v94 = (l.v49.wrapping_add(((12_i64.wrapping_mul((l.v53 as i64))).wrapping_add(4_i64))));
            return Some(if ((l.v53 as i64) >= (l.v54 as i64)) { 107 } else { 108 });
        }
        107 => {
            let _ = ((l.v49.wrapping_add(((12_i64.wrapping_mul((l.v53 as i64))).wrapping_add(8_i64)))), (l.v135 as i64));
            let _ = (l.v94, l.v52);
            let _ = ((l.v49.wrapping_add(((12_i64.wrapping_mul((l.v53 as i64))).wrapping_add(144_i64)))), l.v137);
            let _ = ((l.v49.wrapping_add(((12_i64.wrapping_mul((l.v53 as i64))).wrapping_add(136_i64)))), (l.v136 as i64));
            return Some(109);
        }
        108 => {
            l.v120 = (((l.v54 as i64).wrapping_add(1_i64)) as u32);
            l.v114 = ((l.v53 as i64) as u64);
            l.v95 = (8_i64.wrapping_mul((l.v92 as i64)));
            l.v96 = ((8_i64.wrapping_mul(((l.v54 as i64).wrapping_sub((l.v114 as i64))))) as u64);
            let _ = memmove(&[(l.v49.wrapping_add(((3_i64.wrapping_mul(l.v95)).wrapping_add(8_i64)))), l.v94, (24_i64.wrapping_mul(((l.v54 as i64).wrapping_sub((l.v114 as i64)))))]);
            let _ = ((l.v94.wrapping_add(4_i64)), (l.v135 as i64));
            let _ = memmove(&[(l.v109.wrapping_add(((3_i64.wrapping_mul(l.v95)).wrapping_add(272_i64)))), (l.v109.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(136_i64)))), (3_i64.wrapping_mul((l.v96 as i64)))]);
            let _ = (l.v94, l.v128);
            let _ = ((l.v109.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(136_i64)))), (l.v136 as i64));
            let _ = ((l.v109.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(144_i64)))), l.v137);
            l.v97 = (l.v109.wrapping_add((l.v95.wrapping_add(544_i64))));
            l.v53 = ((l.v114 as i64) as u64);
            let _ = memmove(&[(l.v109.wrapping_add(((4_i64.wrapping_mul((l.v114 as i64))).wrapping_add(280_i64)))), l.v97, (l.v96 as i64)]);
            l.v13 = ((l.v120 as i64) as u64);
            l.v54 = ((l.v123 as i64) as u64);
            l.v51 = l.v125;
            l.v91 = l.v109;
            return Some(109);
        }
        109 => {
            l.v98 = (((l.v54 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v91.wrapping_add(((4_i64.wrapping_mul((l.v53 as i64))).wrapping_add(276_i64)))), l.v51);
            let _ = ((l.v91.wrapping_add(269_i64)), (l.v13 as i64));
            l.v4 = ((l.v133 as i64) as u64);
            l.v9 = l.ptr;
            return Some(if ((l.v92 as i64) < ((l.v54 as i64).wrapping_add(2_i64))) { 110 } else { 121 });
        }
        110 => {
            l.v99 = ((((l.v54 as i64).wrapping_sub((l.v53 as i64))).wrapping_add(1_i64)) as i8);
            l.v100 = (((l.v54 as i64).wrapping_sub((l.v53 as i64))) as u32);
            l.v101 = (((l.v99 as i64) & 3_i64) as i32);
            return Some(if ((l.v101 as i64) != 0_i64) { 111 } else { 116 });
        }
        111 => {
            l.i = 0_i64;
            return Some(112);
        }
        112 => {
            return Some(if (l.i != (l.v101 as i64)) { 113 } else { 115 });
        }
        113 => {
            l.v13 = ((l.v109.wrapping_add(((4_i64.wrapping_mul((l.v53 as i64))).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.i)))))))) as u64);
            let _ = ((l.v13 as i64), l.v109);
            return Some(112);
        }
        114 => {
            let _ = (((l.v13 as i64).wrapping_add(536_i64)), ((l.v92 as i64).wrapping_add(0_i64)));
            return Some(112);
        }
        115 => {
            l.v92 = ((l.v92 as i64).wrapping_add(l.i) as u64);
            return Some(116);
        }
        116 => {
            return Some(if ((l.v100 as i64) >= 3_i64) { 117 } else { 120 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v103 = (l.v109.wrapping_add(((4_i64.wrapping_mul((l.v92 as i64))).wrapping_add(272_i64))));
            let _ = (l.v103, l.v109);
            let _ = ((l.v103.wrapping_add(536_i64)), (l.v92 as i64));
            l.v104 = (l.v109.wrapping_add(((4_i64.wrapping_mul((l.v92 as i64))).wrapping_add(276_i64))));
            let _ = (l.v104, l.v109);
            let _ = ((l.v104.wrapping_add(536_i64)), ((l.v92 as i64).wrapping_add(1_i64)));
            l.v105 = (l.v109.wrapping_add(((4_i64.wrapping_mul((l.v92 as i64))).wrapping_add(280_i64))));
            let _ = (l.v105, l.v109);
            let _ = ((l.v105.wrapping_add(536_i64)), ((l.v92 as i64).wrapping_add(2_i64)));
            l.v106 = (l.v109.wrapping_add(((4_i64.wrapping_mul((l.v92 as i64))).wrapping_add(284_i64))));
            let _ = (l.v106, l.v109);
            let _ = ((l.v106.wrapping_add(536_i64)), ((l.v92 as i64).wrapping_add(3_i64)));
            l.v92 = ((l.v92 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v92 as i64) != (l.v98 as i64)) { 118 } else { 119 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b4ad40_part3(l: &mut LocalsB4AD40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(101);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v146 = l.v50;
            return Some(if ((l.v53 as i64) >= 5_i64) { 124 } else { 131 });
        }
        124 => {
            return Some(if ((l.v53 as i64) == 5_i64) { 125 } else { 126 });
        }
        125 => {
            l.v56 = (0_i64 as i8);
            l.v55 = 5_i64;
            return Some(130);
        }
        126 => {
            return Some(if ((l.v53 as i64) == 6_i64) { 127 } else { 128 });
        }
        127 => {
            l.v56 = (1_i64 as i8);
            l.v55 = 5_i64;
            l.v53 = (0_i64 as u64);
            return Some(129);
        }
        128 => {
            l.v53 = ((l.v53 as i64).wrapping_sub(7_i64) as u64);
            l.v56 = (1_i64 as i8);
            l.v55 = 6_i64;
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(132);
        }
        131 => {
            l.v55 = 4_i64;
            l.v56 = (0_i64 as i8);
            return Some(132);
        }
        132 => {
            l.v57 = malloc(&[640_i64]);
            return Some(if (l.v57 == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(95);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v58 = l.v57;
            l.v131 = ((l.v56 as i64) as i8);
            l.v113 = ((l.v53 as i64) as u64);
            let _ = (l.v57, 0_i64);
            l.v37 = (((l.v109.wrapping_add(269_i64)).wrapping_add((!l.v55))) as u64);
            let _ = ((l.v57.wrapping_add(269_i64)), (l.v37 as i64));
            return Some(if ((l.v37 as i64) >= 12_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(81);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v36 = l.v57;
            l.v59 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v55))));
            l.v60 = ((24_i64.wrapping_mul((l.v37 as i64))) as u64);
            let _ = memcpy(&[(l.v57.wrapping_add(4_i64)), (l.v109.wrapping_add((l.v59.wrapping_add(32_i64)))), (24_i64.wrapping_mul((l.v37 as i64)))]);
            let _ = memcpy(&[(l.v58.wrapping_add(136_i64)), (l.v109.wrapping_add((l.v59.wrapping_add(296_i64)))), (l.v60 as i64)]);
            let _ = ((l.v109.wrapping_add(269_i64)), l.v55);
            l.v61 = (l.v109.wrapping_add((l.v59.wrapping_add(8_i64))));
            l.v138 = ((l.v109.wrapping_add((l.v59.wrapping_add(16_i64)))) as i128);
            l.v140 = (l.v109.wrapping_add((l.v59.wrapping_add(288_i64))));
            l.v139 = ((l.v109.wrapping_add((l.v59.wrapping_add(272_i64)))) as i128);
            l.v62 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v63 = (((l.v62 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v62 as i64) > 11_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = sub_172550(&[0_i64, ((l.v62 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(140);
        }
        140 => {
            l.v118 = l.v61;
            l.v64 = ((l.v113 as i64) as u64);
            return Some(if (((l.v123 as i64).wrapping_sub(l.v55)) != (l.v63 as i64)) { 141 } else { 142 });
        }
        141 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(142);
        }
        142 => {
            let _ = memcpy(&[(l.v58.wrapping_add(272_i64)), (l.v109.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(276_i64)))), (8_i64.wrapping_mul((l.v63 as i64)))]);
            l.v65 = ((l.v63 as i64) & 3_i64);
            return Some(if ((l.v62 as i64) < 3_i64) { 143 } else { 145 });
        }
        143 => {
            l.v66 = 0_i64;
            l.v67 = ((l.v131 as i64) as i8);
            return Some(151);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v68 = ((l.v63 as i64) & 28_i64);
            l.v66 = 0_i64;
            l.v67 = ((l.v131 as i64) as i8);
            return Some(146);
        }
        146 => {
            l.v69 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v66)).wrapping_add(272_i64))));
            let _ = (l.v69, l.v58);
            l.v70 = (l.v66 as i16);
            let _ = ((l.v69.wrapping_add(536_i64)), l.v66);
            l.v71 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v66)).wrapping_add(276_i64))));
            let _ = (l.v71, l.v58);
            let _ = ((l.v71.wrapping_add(536_i64)), (l.v66.wrapping_add(1_i64)));
            l.v72 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v66)).wrapping_add(280_i64))));
            let _ = (l.v72, l.v58);
            l.v13 = ((l.v66.wrapping_add(2_i64)) as u64);
            let _ = ((l.v72.wrapping_add(536_i64)), (l.v66.wrapping_add(2_i64)));
            l.v73 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v66)).wrapping_add(284_i64))));
            l.v66 = (l.v66 as i64).wrapping_add(4_i64);
            let _ = (l.v73, l.v58);
            let _ = ((l.v73.wrapping_add(536_i64)), ((l.v70 as i64).wrapping_add(3_i64)));
            return Some(if (l.v66 != l.v68) { 146 } else { 147 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (l.v65 != 0_i64) { 149 } else { 152 });
        }
        149 => {
            return Some(151);
        }
        150 => {
            l.v65 = (l.v65 as i64).wrapping_sub(1_i64) as i64;
            return Some(148);
        }
        151 => {
            l.v74 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v66)).wrapping_add(272_i64))));
            let _ = (l.v74, l.v58);
            let _ = ((l.v74.wrapping_add(536_i64)), 0_i64);
            return Some(148);
        }
        152 => {
            l.v143 = l.v140;
            l.v142 = ((l.v139 as i64) as i128);
            l.v141 = ((l.v138 as i64) as i128);
            return Some(if ((l.v67 as i64) == 0_i64) { 153 } else { 154 });
        }
        153 => {
            l.v58 = l.v109;
            return Some(154);
        }
        154 => {
            l.v75 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v76 = (((l.v113 as i64).wrapping_add(1_i64)) as u64);
            l.v77 = (l.v58.wrapping_add(((12_i64.wrapping_mul((l.v113 as i64))).wrapping_add(4_i64))));
            l.v78 = (((l.v75 as i64).wrapping_sub((l.v113 as i64))) as u32);
            return Some(if ((l.v75 as i64) <= (l.v113 as i64)) { 155 } else { 156 });
        }
        155 => {
            let _ = (l.v77, l.v128);
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v135 as i64));
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v113 as i64))).wrapping_add(144_i64)))), l.v137);
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v113 as i64))).wrapping_add(136_i64)))), (l.v136 as i64));
            return Some(157);
        }
        156 => {
            l.v132 = ((8_i64.wrapping_mul(((l.v75 as i64).wrapping_sub((l.v113 as i64))))) as u64);
            l.v145 = ((3_i64.wrapping_mul((l.v132 as i64))) as u64);
            l.v144 = (3_i64.wrapping_mul((l.v113 as i64)));
            let _ = memmove(&[(l.v58.wrapping_add(((12_i64.wrapping_mul((l.v76 as i64))).wrapping_add(4_i64)))), l.v77, (3_i64.wrapping_mul((l.v132 as i64)))]);
            let _ = (l.v77, l.v128);
            let _ = ((l.v77.wrapping_add(4_i64)), (l.v135 as i64));
            l.v79 = l.v144;
            l.v64 = ((l.v113 as i64) as u64);
            let _ = memmove(&[(l.v58.wrapping_add(((12_i64.wrapping_mul((l.v76 as i64))).wrapping_add(136_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v144)).wrapping_add(136_i64)))), (l.v145 as i64)]);
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v144)).wrapping_add(136_i64)))), (l.v136 as i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v79)).wrapping_add(144_i64)))), l.v137);
            let _ = memmove(&[(l.v58.wrapping_add(((4_i64.wrapping_mul((l.v113 as i64))).wrapping_add(280_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64)))), (l.v132 as i64)]);
            l.v78 = (((l.v75 as i64).wrapping_sub((l.v113 as i64))) as u32);
            return Some(157);
        }
        157 => {
            l.v40 = l.v118;
            l.v80 = ((l.v75 as i64).wrapping_add(2_i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul((l.v64 as i64))).wrapping_add(276_i64)))), l.v125);
            let _ = ((l.v58.wrapping_add(269_i64)), ((l.v75 as i64).wrapping_add(1_i64)));
            l.v9 = l.ptr;
            return Some(if ((l.v76 as i64) < ((l.v75 as i64).wrapping_add(2_i64))) { 158 } else { 169 });
        }
        158 => {
            l.v81 = (((((l.v75 as i64).wrapping_sub((l.v64 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v81 as i64) != 0_i64) { 159 } else { 164 });
        }
        159 => {
            l.j = 0_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xb4ad40 | source=crates/kr-platform/src/storage.rs:14 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b4ad40_part4(l: &mut LocalsB4AD40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (l.j != (l.v81 as i64)) { 161 } else { 163 });
        }
        161 => {
            l.v83 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v64 as i64))).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = (l.v83, l.v58);
            l.v13 = (((l.v76 as i64).wrapping_add(l.j)) as u64);
            return Some(160);
        }
        162 => {
            let _ = ((l.v83.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(0_i64)));
            return Some(160);
        }
        163 => {
            l.v76 = ((l.v76 as i64).wrapping_add(l.j) as u64);
            return Some(164);
        }
        164 => {
            return Some(if ((l.v78 as i64) >= 3_i64) { 165 } else { 168 });
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v84 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64))));
            let _ = (l.v84, l.v58);
            let _ = ((l.v84.wrapping_add(536_i64)), (l.v76 as i64));
            l.v85 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(276_i64))));
            let _ = (l.v85, l.v58);
            let _ = ((l.v85.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(1_i64)));
            l.v86 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(280_i64))));
            let _ = (l.v86, l.v58);
            let _ = ((l.v86.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(2_i64)));
            l.v87 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(284_i64))));
            let _ = (l.v87, l.v58);
            let _ = ((l.v87.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(3_i64)));
            l.v76 = ((l.v76 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v76 as i64) != l.v80) { 166 } else { 167 });
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v149 = l.v143;
            l.v148 = ((l.v142 as i64) as i128);
            l.v147 = ((l.v141 as i64) as i128);
            l.v4 = ((l.v133 as i64) as u64);
            return Some(if (l.v118 == -1_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(101);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v50 = (l.v146.wrapping_add(1_i64));
            l.v137 = l.v149;
            l.v136 = ((l.v148 as i64) as i128);
            l.v135 = ((l.v147 as i64) as i128);
            l.v45 = l.v109;
            l.v49 = l.v109;
            l.v51 = l.v36;
            l.v52 = l.v118;
            return Some(if (l.v109 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(91);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(104);
        }
        176 => {
            return Some(104);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = sub_16c986(&[8_i64, 544_i64]);
            return Some(180);
        }
        180 => {
            l.v115 = (l.v115 as i64).wrapping_sub(1_i64) as i64;
            l.v16 = (l.v25.wrapping_add(((8_i64.wrapping_mul((l.v19 as i64))).wrapping_add(544_i64))));
            return Some(59);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v20 = (l.v17.wrapping_add(24_i64));
            l.v21 = ((l.v17.wrapping_add(16_i64)) as u64);
            l.v22 = ((l.na as i64).wrapping_sub((l.v21 as i64)));
            return Some(if ((l.na as i64) < (l.v21 as i64)) { 183 } else { 184 });
        }
        183 => {
            l.v21 = ((l.na as i64) as u64);
            return Some(184);
        }
        184 => {
            l.v23 = (memcmp(&[l.v12, (l.v17.wrapping_add(8_i64)), (l.v21 as i64)]) as i32);
            return Some(if ((l.v23 as i64) != 0_i64) { 185 } else { 186 });
        }
        185 => {
            l.v22 = (l.v23 as i64);
            return Some(186);
        }
        186 => {
            l.v24 = (((if (l.v22 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v22 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as u64;
            l.v18 = (l.v18 as i64).wrapping_sub(24_i64);
            l.v17 = l.v20;
            return Some(if ((l.v24 as i64) == 1_i64) { 60 } else { 187 });
        }
        187 => {
            return Some(if ((l.v24 as i64) != 0_i64) { 188 } else { 190 });
        }
        188 => {
            l.v25 = l.v108;
            l.v26 = ((l.v110 as i64) as u64);
            return Some(62);
        }
        189 => {
            return Some(190);
        }
        190 => {
            let _ = free(&[l.v12]);
            l.v27 = (3_i64.wrapping_mul((l.v19 as i64)));
            l.v28 = (l.v108.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(272_i64))));
            l.v13 = ((l.v108.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(280_i64)))) as u64);
            l.v4 = ((l.v133 as i64) as u64);
            let _ = ((l.v108.wrapping_add(((8_i64.wrapping_mul(l.v27)).wrapping_add(272_i64)))), (l.v133 as i64));
            let _ = ((l.v108.wrapping_add(((8_i64.wrapping_mul(l.v27)).wrapping_add(280_i64)))), l.v124);
            let _ = ((l.v108.wrapping_add(((8_i64.wrapping_mul(l.v27)).wrapping_add(288_i64)))), (l.v133 as i64));
            l.n = ((l.na as i64) as u64);
            return Some(if ((l.v28.wrapping_sub(1_i64)) <= -3_i64) { 191 } else { 192 });
        }
        191 => {
            let _ = free(&[(l.v13 as i64)]);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(if (((l.v134 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.v13 as i64)]) == 0_i64))) { 194 } else { 195 });
        }
        194 => {
            let _ = (0_i64, 1_i64);
            return Some(195);
        }
        195 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(197);
        }
        197 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            let _ = sub_b70390(&[(l.n as i64), (l.v4 as i64)]);
            return Some(if ((l.v4 as i64) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            let _ = free(&[l.v9]);
            return Some(199);
        }
        199 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb4ad40 | size=4130B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b4ad40(mut src: i64, mut n: u64, mut a3: i64, mut a4: u64) {
    let mut l = LocalsB4AD40 {
        a3,
        a4,
        i: 0_i64,
        j: 0_i64,
        n,
        na: 0_u64,
        ptr: 0_i64,
        src,
        v10: 0_i8,
        v100: 0_u32,
        v101: 0_i32,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0.0_f64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0_i16,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u32,
        v121: 0_i64,
        v122: 0_i16,
        v123: 0_u64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v13: 0_u64,
        v131: 0_i8,
        v132: 0_u64,
        v133: 0_u64,
        v134: 0_i8,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i32,
        v24: 0_i8,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i16,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i8,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_i32,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i16,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_u32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b4ad40_part0(&mut l, _pc),
            1 => sub_b4ad40_part1(&mut l, _pc),
            2 => sub_b4ad40_part2(&mut l, _pc),
            3 => sub_b4ad40_part3(&mut l, _pc),
            4 => sub_b4ad40_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=264 | chunks=7
#[allow(dead_code)]
struct LocalsC38380 {
    a1: i64,
    a2: i64,
    i: i64,
    j: i64,
    k: i64,
    ptr: i64,
    s1a: i64,
    s1b: u64,
    s1c: u16,
    s2: i64,
    si128: i128,
    v10: i128,
    v100: i64,
    v101: i64,
    v102: i8,
    v103: i64,
    v104: i64,
    v105: i16,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: u64,
    v111: u64,
    v112: u64,
    v113: i64,
    v114: u32,
    v115: u64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i32,
    v12: i64,
    v120: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u16,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: u64,
    v14: i64,
    v140: i8,
    v141: u32,
    v142: i32,
    v143: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: f64,
    v15: i32,
    v150: i64,
    v151: i64,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i16,
    v164: u64,
    v165: u64,
    v166: i8,
    v167: i64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i64,
    v173: i64,
    v174: i32,
    v175: i64,
    v176: i128,
    v177: i64,
    v179: i128,
    v18: u64,
    v180: i128,
    v181: i128,
    v182: i128,
    v184: i64,
    v185: i64,
    v186: i128,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i128,
    v191: i64,
    v193: i64,
    v195: i64,
    v197: i64,
    v199: i64,
    v2: i32,
    v20: u64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i32,
    v4: u64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: u64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: u64,
    v52: i64,
    v53: i32,
    v54: i8,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: u64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: i8,
    v68: i64,
    v69: i64,
    v7: i128,
    v70: u64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: u64,
    v78: i64,
    v79: i64,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: u64,
    v84: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: u64,
    v91: i64,
    v92: i8,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: u64,
    v97: i64,
    v98: u64,
    v99: i32,
}

// split-helper 1/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part0(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mullo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packus_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c3c1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v2 = ((l.a2.wrapping_add(8_i64)) as i32);
            let _ = sub_b70a60(&[(l.v186 as i64), l.a1, 13_i64]);
            l.v4 = (0_i64 as u64);
            l.v201 = ((l.v186 as i64).wrapping_add(0_i64));
            return Some(if (((l.v186 as i64).wrapping_add(0_i64)) != -1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v4 = (((l.v187 as i64).wrapping_add(0_i64)) as u64);
            return Some(2);
        }
        2 => {
            l.v5 = 1_i64;
            l.v6 = ((l.v186 as i64).wrapping_add(1_i64));
            return Some(if (((l.v186 as i64).wrapping_add(0_i64)) == -1_i64) { 3 } else { 4 });
        }
        3 => {
            l.v6 = (0_i64.wrapping_add(1_i64));
            return Some(4);
        }
        4 => {
            l.s2 = l.v6;
            return Some(match (l.v2 as i64) {
                0_i64 => 6, /* unrecovered variant at 0xc38380 */
                1_i64 => 8, /* unrecovered variant at 0xc38380 */
                2_i64 => 10, /* unrecovered variant at 0xc38380 */
                3_i64 => 12, /* unrecovered variant at 0xc38380 */
                4_i64 => 14, /* unrecovered variant at 0xc38380 */
                5_i64 => 16, /* unrecovered variant at 0xc38380 */
                6_i64 => 18, /* unrecovered variant at 0xc38380 */
                7_i64 => 20, /* unrecovered variant at 0xc38380 */
                8_i64 => 22, /* unrecovered variant at 0xc38380 */
                _ => 261, /* unrecovered default arm at 0xc38380 */
            });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(23);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v2 = (1_i64 as i32);
            return Some(23);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v2 = (2_i64 as i32);
            return Some(23);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v2 = (((l.a2.wrapping_add(9_i64)).wrapping_add(16_i64)) as i32);
            return Some(23);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v2 = (3_i64 as i32);
            return Some(23);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v2 = (4_i64 as i32);
            return Some(23);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v2 = (5_i64 as i32);
            return Some(23);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v2 = (6_i64 as i32);
            return Some(23);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v2 = (7_i64 as i32);
            return Some(23);
        }
        23 => {
            let _ = ((((l.v202.wrapping_add(0_i64)) as u32) as i64), (l.v2 as i64));
            let _ = ((((l.v175.wrapping_add(0_i64)) as u32) as i64), (l.a2.wrapping_add(15_i64)));
            l.v7 = (_mm_loadl_epi64(&[(l.a2.wrapping_add(17_i64))]) as i128);
            l.v8 = (_mm_packus_epi16(&[_mm_and_si128(&[_mm_mullo_epi16(&[_mm_unpacklo_epi8(&[(l.v7 as i64), (l.v7 as i64)]), 0_i64]), 0_i64]), 0_i64]) as i128);
            l.v9 = (_mm_or_si128(&[_mm_shuffle_epi32(&[(l.v8 as i64), 85_i64]), (l.v8 as i64)]) as i128);
            l.v10 = (_mm_or_si128(&[_mm_srli_epi32(&[(l.v9 as i64), 16_i64]), (l.v9 as i64)]) as i128);
            let _ = (((l.v170 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[_mm_or_si128(&[_mm_srli_epi16(&[(l.v10 as i64), 8_i64]), (l.v10 as i64)])]));
            let _ = (((l.v170 as i64).wrapping_add(1_i64)), (l.a2.wrapping_add(25_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), (l.a2.wrapping_add(14_i64)));
            l.v184 = (((((l.v184 as i64) >> 8) << 8) | (((l.a2.wrapping_add(16_i64)) as u8) as i64)));
            let _ = (((l.v186 as i64).wrapping_add(0_i64)), l.v202);
            let _ = (((l.v186 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v187 as i64).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v188 as i64), l.v184);
            let _ = (((l.v188 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v189 as i64), (l.v170 as i64));
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v190 as i64), (l.a2.wrapping_add(12_i64)));
            let _ = (((l.v190 as i64).wrapping_add(1_i64)), 0_i64);
            l.v191 = l.v175;
            let _ = (0_i64, 0_i64);
            l.v193 = (l.a2.wrapping_add(13_i64));
            let _ = (0_i64, 0_i64);
            l.v195 = l.a2;
            let _ = (0_i64, 0_i64);
            l.v197 = (l.a2.wrapping_add(4_i64));
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v203, 0_i64, (l.v186 as i64)]);
            l.v11 = l.v204;
            l.v12 = l.v205;
            l.v184 = l.v204;
            l.v185 = l.v205;
            return Some(if ((l.v4 as i64) >= 3_i64) { 24 } else { 29 });
        }
        24 => {
            l.v14 = l.s2;
            l.v15 = (bcmp(&[0_i64, l.s2, 3_i64]) as i32);
            l.v16 = ((l.v4 as i64).wrapping_sub(3_i64));
            l.v13 = 0_i64;
            return Some(if ((l.v15 as i64) == 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v13 = l.v16;
            return Some(26);
        }
        26 => {
            l.v5 = 1_i64;
            return Some(if ((l.v15 as i64) == 0_i64) { 27 } else { 28 });
        }
        27 => {
            l.v5 = (l.v14.wrapping_add(3_i64));
            return Some(28);
        }
        28 => {
            return Some(30);
        }
        29 => {
            l.v13 = 0_i64;
            return Some(30);
        }
        30 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), l.v13);
            let _ = (((l.v179 as i64).wrapping_add(1_i64)), l.v5);
            l.v180 = (l.v13 as i128);
            let _ = ((l.v181 as i64), l.v13);
            let _ = (((l.v181 as i64).wrapping_add(1_i64)), 253403070523_i64);
            l.v182 = ((((((l.v182 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i128);
            let _ = (WORD4(&[(l.v182 as i64)]), 1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v184);
            l.v17 = sub_c3c1c0(&[l.ptr]);
            return Some(if (l.v17 == 0_i64) { 31 } else { 34 });
        }
        31 => {
            let _ = ((l.v175.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v175.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), 0_i64);
            l.v30 = 0_i64;
            return Some(32);
        }
        32 => {
            let _ = sub_16f4262(&[l.v175]);
            return Some(51);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v19 = l.v17;
            l.v20 = ((l.v18 as i64) as u64);
            l.v21 = malloc(&[64_i64]);
            return Some(if (l.v21 == 0_i64) { 35 } else { 38 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = sub_16c973(&[8_i64, 64_i64]);
            return Some(97);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v22 = l.v21;
            let _ = (l.v21, l.v19);
            let _ = ((l.v21.wrapping_add(1_i64)), (l.v20 as i64));
            let _ = (((l.v170 as i64).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v170 as i64).wrapping_add(1_i64)), l.v21);
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), 1_i64);
            l.v190 = ((l.v182 as i64) as i128);
            l.v23 = (_mm_loadu_si128(&[(l.v179 as i64)]) as i128);
            l.v189 = ((l.v181 as i64) as i128);
            l.v188 = ((l.v180 as i64) as i128);
            l.v187 = ((l.v23 as i64) as i128);
            l.v186 = (l.ptr as i128);
            l.v24 = 1_i64;
            l.i = 24_i64;
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 47 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part1(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ba970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c3c1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c3c520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v26 = sub_c3c1c0(&[(l.v186 as i64)]);
            return Some(if (l.v26 == 0_i64) { 42 } else { 44 });
        }
        41 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(39);
        }
        42 => {
            return Some(47);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v28 = l.v26;
            l.v29 = l.v27;
            return Some(if (l.v24 == ((l.v170 as i64).wrapping_add(0_i64))) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_1b97a0(&[(l.v170 as i64), l.v24, 1_i64, 8_i64, 16_i64]);
            l.v22 = ((l.v170 as i64).wrapping_add(1_i64));
            return Some(46);
        }
        46 => {
            let _ = ((l.v22.wrapping_add((l.i.wrapping_sub(8_i64)))), l.v28);
            let _ = ((l.v22.wrapping_add(l.i)), l.v29);
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(39);
        }
        47 => {
            let _ = (l.v175, _mm_loadu_si128(&[(l.v170 as i64)]));
            l.v30 = ((l.v171 as i64).wrapping_add(0_i64));
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), ((l.v171 as i64).wrapping_add(0_i64)));
            l.v11 = l.v184;
            l.v12 = l.v185;
            return Some(if (((l.v171 as i64).wrapping_add(0_i64)) == (l.v175.wrapping_add(0_i64))) { 48 } else { 50 });
        }
        48 => {
            return Some(32);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v31 = (l.v175.wrapping_add(1_i64));
            l.v32 = (16_i64.wrapping_mul(l.v30));
            let _ = (((l.v175.wrapping_add(1_i64)).wrapping_add(l.v32)), l.v11);
            let _ = ((l.v31.wrapping_add((l.v32.wrapping_add(8_i64)))), l.v12);
            l.v33 = ((l.v30.wrapping_add(1_i64)) as u64);
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), (l.v33 as i64));
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v33 as i64) >= 384_i64) { 52 } else { 53 });
        }
        52 => {
            l.v34 = (((l.v33 as i64).wrapping_sub(384_i64)) as u64);
            return Some(53);
        }
        53 => {
            l.v35 = (l.v175.wrapping_add(1_i64));
            let _ = sub_c3c520(&[l.ptr, ((l.v175.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v34 as i64))))), ((l.v33 as i64).wrapping_sub((l.v34 as i64))), 0_i64, 1_i64]);
            let _ = (((l.v186 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v186 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v187 as i64).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v202, 0_i64, (l.v186 as i64)]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(55);
        }
        55 => {
            return Some(if ((l.v175.wrapping_add(0_i64)) != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = free(&[l.v35]);
            return Some(57);
        }
        57 => {
            l.v37 = (l.v202.wrapping_add(0_i64));
            l.v38 = (l.v202.wrapping_add(1_i64));
            l.v20 = ((l.v202.wrapping_add(2_i64)) as u64);
            return Some(if (0_i64 == 2_i64) { 58 } else { 62 });
        }
        58 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(64);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(70);
        }
        62 => {
            let _ = sub_1ba970(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 63 } else { 69 });
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(72);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(78);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 71 } else { 77 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v39 = (0_i64 as i32);
            return Some(if (0_i64 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(82);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = (((l.v186 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v186 as i64).wrapping_add(8_i64)), (l.v39 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v186 as i64), 0_i64, 0_i64]);
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v39 = (sub_220540(&[l.v36]) as i32);
            l.v39 = ((((((l.v39 as i64) >> 8) << 8) | ((((l.v39 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(if (0_i64 != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(76);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part2(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_c39950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v174 = ((l.v39 as i64) as i32);
            l.v40 = malloc(&[13_i64]);
            return Some(if (l.v40 == 0_i64) { 83 } else { 85 });
        }
        83 => {
            let _ = sub_16c973(&[1_i64, 13_i64]);
            return Some(36);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v42 = l.v40;
            l.v43 = l.a1;
            let _ = ((l.v42.wrapping_add(5_i64)), (l.a1.wrapping_add(5_i64)));
            let _ = (l.v42, l.v43);
            return Some(if ((l.v20 as i64) != 0_i64) { 86 } else { 99 });
        }
        86 => {
            l.v44 = malloc(&[(l.v20 as i64)]);
            return Some(if (l.v44 != 0_i64) { 87 } else { 96 });
        }
        87 => {
            l.v160 = l.v44;
            let _ = memcpy(&[l.v44, l.v38, (l.v20 as i64)]);
            l.v45 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(103);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v59 = malloc(&[544_i64]);
            return Some(if (l.v59 != 0_i64) { 92 } else { 94 });
        }
        92 => {
            let _ = (l.v59, 0_i64);
            let _ = (0_i64, l.v59);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v59.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v59.wrapping_add(1_i64)), 13_i64);
            let _ = ((l.v59.wrapping_add(2_i64)), l.v42);
            let _ = ((l.v59.wrapping_add(3_i64)), 13_i64);
            let _ = ((l.v59.wrapping_add(34_i64)), (l.v20 as i64));
            let _ = ((l.v59.wrapping_add(35_i64)), l.v160);
            let _ = ((l.v59.wrapping_add(36_i64)), (l.v20 as i64));
            // ++qword_32858D0;
            return Some(240);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(227);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v149 = (sub_16c973(&[1_i64, (l.v20 as i64)]) as f64);
            let _ = sub_c39950(&[(l.v149 as i64)]);
            return None;
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v160 = 1_i64;
            l.v45 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(91);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.s1a = l.v42;
            l.v165 = ((l.v20 as i64) as u64);
            l.v169 = l.v37;
            l.v173 = l.v38;
            l.v162 = 0_i64;
            return Some(104);
        }
        104 => {
            l.v150 = l.v45;
            l.v156 = ((l.v45.wrapping_add(538_i64)) as u64);
            l.v46 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v156 as i64)))));
            l.v47 = (-1_i64 as u64);
            l.v167 = (l.v45.wrapping_add(8_i64));
            l.v48 = (l.v45.wrapping_add(8_i64));
            return Some(105);
        }
        105 => {
            return Some(if (l.v46 == 0_i64) { 106 } else { 230 });
        }
        106 => {
            l.v56 = ((l.v156 as i64) as u64);
            l.v47 = ((l.v156 as i64) as u64);
            l.v55 = l.v150;
            return Some(107);
        }
        107 => {
            return Some(if (l.v162 == 0_i64) { 108 } else { 228 });
        }
        108 => {
            l.v60 = ((l.v20 as i64) as u64);
            return Some(if ((l.v56 as i64) < 11_i64) { 109 } else { 113 });
        }
        109 => {
            l.v61 = (3_i64.wrapping_mul((l.v47 as i64)));
            l.v62 = (l.v167.wrapping_add((24_i64.wrapping_mul((l.v47 as i64)))));
            return Some(if ((l.v56 as i64) > (l.v47 as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v63 = (24_i64.wrapping_mul((l.v47 as i64)));
            l.v64 = (l.v167.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(24_i64))));
            l.v65 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v56 as i64).wrapping_sub((l.v47 as i64))))))) as u64);
            let _ = memmove(&[l.v64, l.v62, (l.v65 as i64)]);
            let _ = memmove(&[(l.v150.wrapping_add((l.v63.wrapping_add(296_i64)))), (l.v150.wrapping_add((l.v63.wrapping_add(272_i64)))), (l.v65 as i64)]);
            l.v56 = ((((((l.v56 as i64) >> 16) << 16) | (((l.v156 as i64) as u16) as i64))) as u64);
            l.v55 = l.v150;
            l.v60 = ((l.v165 as i64) as u64);
            return Some(111);
        }
        111 => {
            let _ = (l.v62, 13_i64);
            let _ = ((l.v62.wrapping_add(1_i64)), l.s1a);
            let _ = ((l.v62.wrapping_add(2_i64)), 13_i64);
            let _ = ((l.v55.wrapping_add(((8_i64.wrapping_mul(l.v61)).wrapping_add(272_i64)))), (l.v60 as i64));
            let _ = ((l.v55.wrapping_add(((8_i64.wrapping_mul(l.v61)).wrapping_add(280_i64)))), l.v160);
            let _ = ((l.v55.wrapping_add(((8_i64.wrapping_mul(l.v61)).wrapping_add(288_i64)))), (l.v60 as i64));
            let _ = ((l.v55.wrapping_add(538_i64)), ((l.v56 as i64).wrapping_add(1_i64)));
            return Some(221);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if ((l.v47 as i64) >= 5_i64) { 114 } else { 121 });
        }
        114 => {
            return Some(if ((l.v47 as i64) == 5_i64) { 115 } else { 116 });
        }
        115 => {
            l.v67 = (0_i64 as i8);
            l.v66 = 5_i64;
            return Some(120);
        }
        116 => {
            return Some(if ((l.v47 as i64) == 6_i64) { 117 } else { 118 });
        }
        117 => {
            l.v66 = 5_i64;
            l.v67 = (1_i64 as i8);
            l.v47 = (0_i64 as u64);
            return Some(119);
        }
        118 => {
            l.v47 = ((l.v47 as i64).wrapping_sub(7_i64) as u64);
            l.v66 = 6_i64;
            l.v67 = (1_i64 as i8);
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part3(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(122);
        }
        121 => {
            l.v66 = 4_i64;
            l.v67 = (0_i64 as i8);
            return Some(122);
        }
        122 => {
            l.v68 = malloc(&[544_i64]);
            return Some(if (l.v68 != 0_i64) { 123 } else { 226 });
        }
        123 => {
            l.v69 = l.v68;
            let _ = (l.v68, 0_i64);
            l.v70 = (((l.v150.wrapping_add(538_i64)).wrapping_add((!l.v66))) as u64);
            let _ = ((l.v68.wrapping_add(269_i64)), (l.v70 as i64));
            return Some(if ((l.v70 as i64) >= 12_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            let _ = sub_172550(&[0_i64, (l.v70 as i64), 11_i64, 0_i64]);
            return Some(126);
        }
        126 => {
            l.v71 = (24_i64.wrapping_mul(l.v66));
            l.v72 = ((24_i64.wrapping_mul((l.v70 as i64))) as u64);
            l.v163 = (l.v66 as i16);
            l.v73 = (l.v167.wrapping_add(((24_i64.wrapping_mul(l.v66)).wrapping_add(24_i64))));
            l.v74 = ((l.v72 as i64) as u64);
            let _ = memcpy(&[(l.v68.wrapping_add(4_i64)), l.v73, (l.v72 as i64)]);
            let _ = memcpy(&[(l.v69.wrapping_add(136_i64)), (l.v150.wrapping_add((l.v71.wrapping_add(296_i64)))), (l.v74 as i64)]);
            let _ = ((l.v150.wrapping_add(538_i64)), (l.v163 as i64));
            l.v75 = (l.v167.wrapping_add(l.v71));
            l.v186 = ((l.v167.wrapping_add((l.v71.wrapping_add(8_i64)))) as i128);
            let _ = ((l.v188 as i64), (l.v150.wrapping_add((l.v71.wrapping_add(288_i64)))));
            l.v187 = ((l.v150.wrapping_add((l.v71.wrapping_add(272_i64)))) as i128);
            l.v76 = l.v69;
            return Some(if ((l.v67 as i64) == 0_i64) { 127 } else { 128 });
        }
        127 => {
            l.v76 = l.v150;
            return Some(128);
        }
        128 => {
            l.v77 = ((l.v76.wrapping_add(538_i64)) as u64);
            l.v78 = (3_i64.wrapping_mul((l.v47 as i64)));
            l.v79 = (l.v76.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(8_i64))));
            l.v80 = l.v150;
            return Some(if ((l.v77 as i64) > (l.v47 as i64)) { 129 } else { 130 });
        }
        129 => {
            l.v81 = (24_i64.wrapping_mul((l.v47 as i64)));
            l.v82 = (l.v76.wrapping_add((8_i64.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(24_i64))))));
            l.v83 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v77 as i64).wrapping_sub((l.v47 as i64))))))) as u64);
            l.v157 = l.v75;
            let _ = memmove(&[l.v82, (l.v76.wrapping_add(((8_i64.wrapping_mul(l.v78)).wrapping_add(8_i64)))), (l.v83 as i64)]);
            let _ = memmove(&[(l.v76.wrapping_add((l.v81.wrapping_add(296_i64)))), (l.v76.wrapping_add((l.v81.wrapping_add(272_i64)))), (l.v83 as i64)]);
            l.v79 = (l.v76.wrapping_add(((8_i64.wrapping_mul(l.v78)).wrapping_add(8_i64))));
            l.v75 = l.v157;
            l.v80 = l.v150;
            return Some(130);
        }
        130 => {
            let _ = (l.v79, 13_i64);
            let _ = ((l.v79.wrapping_add(1_i64)), l.s1a);
            let _ = ((l.v79.wrapping_add(2_i64)), 13_i64);
            let _ = ((l.v76.wrapping_add(((8_i64.wrapping_mul(l.v78)).wrapping_add(272_i64)))), (l.v165 as i64));
            let _ = ((l.v76.wrapping_add(((8_i64.wrapping_mul(l.v78)).wrapping_add(280_i64)))), l.v160);
            let _ = ((l.v76.wrapping_add(((8_i64.wrapping_mul(l.v78)).wrapping_add(288_i64)))), (l.v165 as i64));
            let _ = ((l.v76.wrapping_add(538_i64)), ((l.v77 as i64).wrapping_add(1_i64)));
            let _ = ((l.v180 as i64), (l.v188 as i64));
            l.v84 = (_mm_load_si128(&[(l.v186 as i64)]) as i128);
            l.v179 = (_mm_load_si128(&[(l.v187 as i64)]) as i128);
            let _ = (l.ptr, (l.v84 as i64));
            l.v37 = l.v169;
            return Some(if (l.v75 != -1_i64) { 131 } else { 220 });
        }
        131 => {
            l.v172 = (l.v180 as i64);
            l.si128 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v171 = (_mm_load_si128(&[(l.v179 as i64)]) as i128);
            l.v170 = ((l.si128 as i64) as i128);
            l.v86 = l.v80;
            l.v87 = 0_i64;
            return Some(if (l.v80 != 0_i64) { 132 } else { 209 });
        }
        132 => {
            l.v88 = l.v69;
            l.v41 = (l.v75 as u64);
            return Some(133);
        }
        133 => {
            return Some(if true { 134 } else { 204 });
        }
        134 => {
            l.v89 = (l.v80.wrapping_add(536_i64));
            l.v90 = ((l.v86.wrapping_add(269_i64)) as u64);
            l.v151 = l.v86;
            l.v161 = l.v88;
            l.v168 = ((l.v41 as i64) as u64);
            l.v164 = ((l.v90 as i64) as u64);
            return Some(if ((l.v90 as i64) < 11_i64) { 135 } else { 152 });
        }
        135 => {
            l.v132 = l.v86;
            l.v133 = (((l.v90 as i64).wrapping_add(1_i64)) as u16);
            l.v134 = (l.v89.wrapping_add(1_i64));
            l.v135 = (3_i64.wrapping_mul(l.v89));
            l.v136 = (l.v86.wrapping_add(((12_i64.wrapping_mul(l.v89)).wrapping_add(4_i64))));
            return Some(if (l.v89 >= (l.v90 as i64)) { 136 } else { 137 });
        }
        136 => {
            let _ = ((l.v86.wrapping_add(((12_i64.wrapping_mul(l.v89)).wrapping_add(8_i64)))), (l.v170 as i64));
            let _ = (l.v136, (l.v41 as i64));
            let _ = ((l.v86.wrapping_add(((12_i64.wrapping_mul(l.v89)).wrapping_add(144_i64)))), l.v172);
            let _ = ((l.v86.wrapping_add(((12_i64.wrapping_mul(l.v89)).wrapping_add(136_i64)))), _mm_loadu_si128(&[(l.v171 as i64)]));
            return Some(138);
        }
        137 => {
            l.v159 = (8_i64.wrapping_mul(l.v134));
            l.v137 = ((8_i64.wrapping_mul(((l.v90 as i64).wrapping_sub(l.v89)))) as u64);
            l.v138 = l.v89;
            l.s1c = (((l.v90 as i64).wrapping_add(1_i64)) as u16);
            let _ = memmove(&[(l.v86.wrapping_add(((3_i64.wrapping_mul(l.v159)).wrapping_add(8_i64)))), l.v136, (24_i64.wrapping_mul(((l.v90 as i64).wrapping_sub(l.v89))))]);
            let _ = ((l.v136.wrapping_add(1_i64)), (l.v170 as i64));
            let _ = memmove(&[(l.v151.wrapping_add(((3_i64.wrapping_mul(l.v159)).wrapping_add(272_i64)))), (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v135)).wrapping_add(136_i64)))), (3_i64.wrapping_mul((l.v137 as i64)))]);
            let _ = (l.v136, (l.v168 as i64));
            let _ = ((l.v151.wrapping_add(((4_i64.wrapping_mul(l.v135)).wrapping_add(136_i64)))), _mm_loadu_si128(&[(l.v171 as i64)]));
            let _ = ((l.v151.wrapping_add(((4_i64.wrapping_mul(l.v135)).wrapping_add(144_i64)))), l.v172);
            l.v37 = l.v169;
            let _ = memmove(&[(l.v151.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(280_i64)))), (l.v151.wrapping_add((l.v159.wrapping_add(544_i64)))), (l.v137 as i64)]);
            l.v133 = ((l.s1c as i64) as u16);
            l.v90 = ((l.v164 as i64) as u64);
            l.v89 = l.v138;
            l.v88 = l.v161;
            l.v132 = l.v151;
            return Some(138);
        }
        138 => {
            l.v139 = (((l.v90 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v132.wrapping_add(((4_i64.wrapping_mul(l.v89)).wrapping_add(276_i64)))), l.v88);
            let _ = ((l.v132.wrapping_add(269_i64)), (l.v133 as i64));
            return Some(if (l.v134 < ((l.v90 as i64).wrapping_add(2_i64))) { 139 } else { 150 });
        }
        139 => {
            l.v140 = ((((l.v90 as i64).wrapping_sub(l.v89)).wrapping_add(1_i64)) as i8);
            l.v141 = (((l.v90 as i64).wrapping_sub(l.v89)) as u32);
            l.v142 = (((l.v140 as i64) & 3_i64) as i32);
            return Some(if ((l.v142 as i64) != 0_i64) { 140 } else { 145 });
        }
        140 => {
            l.v143 = (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v89)).wrapping_add(276_i64))));
            l.j = 0_i64;
            return Some(141);
        }
        141 => {
            return Some(if (l.j != (l.v142 as i64)) { 142 } else { 144 });
        }
        142 => {
            l.v41 = ((l.v143.wrapping_add((8_i64.wrapping_mul(l.j)))) as u64);
            let _ = ((l.v41 as i64), l.v151);
            return Some(141);
        }
        143 => {
            let _ = (((l.v41 as i64).wrapping_add(536_i64)), (l.v134.wrapping_add(0_i64)));
            return Some(141);
        }
        144 => {
            l.v134 = (l.v134 as i64).wrapping_add(l.j);
            return Some(145);
        }
        145 => {
            return Some(if ((l.v141 as i64) >= 3_i64) { 146 } else { 149 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v145 = (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v134)).wrapping_add(272_i64))));
            let _ = (l.v145, l.v151);
            let _ = ((l.v145.wrapping_add(536_i64)), l.v134);
            l.v146 = (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v134)).wrapping_add(276_i64))));
            let _ = (l.v146, l.v151);
            let _ = ((l.v146.wrapping_add(536_i64)), (l.v134.wrapping_add(1_i64)));
            l.v147 = (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v134)).wrapping_add(280_i64))));
            let _ = (l.v147, l.v151);
            let _ = ((l.v147.wrapping_add(536_i64)), (l.v134.wrapping_add(2_i64)));
            l.v148 = (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v134)).wrapping_add(284_i64))));
            let _ = (l.v148, l.v151);
            let _ = ((l.v148.wrapping_add(536_i64)), (l.v134.wrapping_add(3_i64)));
            l.v134 = (l.v134 as i64).wrapping_add(4_i64);
            return Some(if (l.v134 != (l.v139 as i64)) { 147 } else { 148 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(221);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v200 = l.v87;
            return Some(if (l.v89 >= 5_i64) { 153 } else { 160 });
        }
        153 => {
            return Some(if (l.v89 == 5_i64) { 154 } else { 155 });
        }
        154 => {
            l.v92 = (0_i64 as i8);
            l.s1b = (5_i64 as u64);
            l.v91 = 5_i64;
            return Some(159);
        }
        155 => {
            return Some(if (l.v89 == 6_i64) { 156 } else { 157 });
        }
        156 => {
            l.v92 = (1_i64 as i8);
            l.v91 = 5_i64;
            l.s1b = (0_i64 as u64);
            return Some(158);
        }
        157 => {
            l.s1b = ((l.v89.wrapping_sub(7_i64)) as u64);
            l.v92 = (1_i64 as i8);
            l.v91 = 6_i64;
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(161);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part4(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.s1b = (l.v89 as u64);
            l.v91 = 4_i64;
            l.v92 = (0_i64 as i8);
            return Some(161);
        }
        161 => {
            l.v93 = malloc(&[640_i64]);
            return Some(if (l.v93 == 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(214);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v94 = l.v93;
            l.v166 = ((l.v92 as i64) as i8);
            let _ = (l.v93, 0_i64);
            l.v70 = (((l.v151.wrapping_add(269_i64)).wrapping_add((!l.v91))) as u64);
            let _ = ((l.v93.wrapping_add(269_i64)), (l.v70 as i64));
            return Some(if ((l.v70 as i64) >= 12_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(125);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v69 = l.v93;
            l.v95 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v91))));
            l.v96 = ((24_i64.wrapping_mul((l.v70 as i64))) as u64);
            let _ = memcpy(&[(l.v93.wrapping_add(4_i64)), (l.v151.wrapping_add((l.v95.wrapping_add(32_i64)))), (24_i64.wrapping_mul((l.v70 as i64)))]);
            let _ = memcpy(&[(l.v94.wrapping_add(136_i64)), (l.v151.wrapping_add((l.v95.wrapping_add(296_i64)))), (l.v96 as i64)]);
            let _ = ((l.v151.wrapping_add(269_i64)), l.v91);
            l.v97 = (l.v151.wrapping_add((l.v95.wrapping_add(8_i64))));
            l.v186 = ((l.v151.wrapping_add((l.v95.wrapping_add(16_i64)))) as i128);
            let _ = ((l.v188 as i64), (l.v151.wrapping_add((l.v95.wrapping_add(288_i64)))));
            l.v187 = (_mm_loadu_si128(&[(l.v151.wrapping_add((l.v95.wrapping_add(272_i64))))]) as i128);
            l.v98 = ((l.v94.wrapping_add(269_i64)) as u64);
            l.v99 = (((l.v98 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v98 as i64) > 11_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = sub_172550(&[0_i64, ((l.v98 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(169);
        }
        169 => {
            l.v158 = l.v97;
            return Some(if (((l.v164 as i64).wrapping_sub(l.v91)) != (l.v99 as i64)) { 170 } else { 171 });
        }
        170 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(171);
        }
        171 => {
            let _ = memcpy(&[(l.v94.wrapping_add(272_i64)), (l.v151.wrapping_add(((4_i64.wrapping_mul(l.v91)).wrapping_add(276_i64)))), (8_i64.wrapping_mul((l.v99 as i64)))]);
            l.v100 = ((l.v99 as i64) & 3_i64);
            return Some(if ((l.v98 as i64) < 3_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(204);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v103 = ((l.v99 as i64) & 28_i64);
            l.v101 = 0_i64;
            l.v102 = ((l.v166 as i64) as i8);
            return Some(175);
        }
        175 => {
            l.v104 = (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(272_i64))));
            let _ = (l.v104, l.v94);
            l.v105 = (l.v101 as i16);
            let _ = ((l.v104.wrapping_add(536_i64)), l.v101);
            l.v106 = (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(276_i64))));
            let _ = (l.v106, l.v94);
            let _ = ((l.v106.wrapping_add(536_i64)), (l.v101.wrapping_add(1_i64)));
            l.v107 = (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(280_i64))));
            let _ = (l.v107, l.v94);
            l.v41 = ((l.v101.wrapping_add(2_i64)) as u64);
            let _ = ((l.v107.wrapping_add(536_i64)), (l.v101.wrapping_add(2_i64)));
            l.v108 = (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(284_i64))));
            l.v101 = (l.v101 as i64).wrapping_add(4_i64);
            let _ = (l.v108, l.v94);
            let _ = ((l.v108.wrapping_add(536_i64)), ((l.v105 as i64).wrapping_add(3_i64)));
            return Some(if (l.v101 != l.v103) { 175 } else { 176 });
        }
        176 => {
            return Some(if (l.v100 != 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(206);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            let _ = ((l.v180 as i64), (l.v188 as i64));
            l.v179 = (_mm_load_si128(&[(l.v187 as i64)]) as i128);
            let _ = (l.ptr, (l.v186 as i64));
            return Some(if ((l.v102 as i64) == 0_i64) { 181 } else { 182 });
        }
        181 => {
            l.v94 = l.v151;
            return Some(182);
        }
        182 => {
            l.v110 = ((l.v94.wrapping_add(269_i64)) as u64);
            l.v111 = ((l.s1b as i64) as u64);
            l.v112 = (((l.s1b as i64).wrapping_add(1_i64)) as u64);
            l.v113 = (l.v94.wrapping_add(((12_i64.wrapping_mul((l.s1b as i64))).wrapping_add(4_i64))));
            l.v114 = (((l.v110 as i64).wrapping_sub((l.s1b as i64))) as u32);
            return Some(if ((l.v110 as i64) <= (l.s1b as i64)) { 183 } else { 184 });
        }
        183 => {
            let _ = (l.v113, (l.v168 as i64));
            let _ = ((l.v113.wrapping_add(4_i64)), (l.v170 as i64));
            let _ = ((l.v94.wrapping_add(((12_i64.wrapping_mul((l.s1b as i64))).wrapping_add(144_i64)))), l.v172);
            let _ = ((l.v94.wrapping_add(((12_i64.wrapping_mul((l.s1b as i64))).wrapping_add(136_i64)))), _mm_loadu_si128(&[(l.v171 as i64)]));
            return Some(185);
        }
        184 => {
            l.v115 = ((8_i64.wrapping_mul(((l.v110 as i64).wrapping_sub((l.s1b as i64))))) as u64);
            l.v199 = (3_i64.wrapping_mul((l.s1b as i64)));
            l.v116 = (l.v94.wrapping_add(((12_i64.wrapping_mul((l.s1b as i64))).wrapping_add(4_i64))));
            let _ = memmove(&[(l.v94.wrapping_add(((12_i64.wrapping_mul((l.v112 as i64))).wrapping_add(4_i64)))), l.v113, (3_i64.wrapping_mul((l.v115 as i64)))]);
            let _ = (l.v116, (l.v168 as i64));
            let _ = ((l.v116.wrapping_add(4_i64)), (l.v170 as i64));
            l.v117 = l.v199;
            let _ = memmove(&[(l.v94.wrapping_add(((12_i64.wrapping_mul((l.v112 as i64))).wrapping_add(136_i64)))), (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v199)).wrapping_add(136_i64)))), (3_i64.wrapping_mul((l.v115 as i64)))]);
            let _ = ((l.v94.wrapping_add(((4_i64.wrapping_mul(l.v117)).wrapping_add(136_i64)))), _mm_loadu_si128(&[(l.v171 as i64)]));
            let _ = ((l.v94.wrapping_add(((4_i64.wrapping_mul(l.v117)).wrapping_add(144_i64)))), l.v172);
            let _ = memmove(&[(l.v94.wrapping_add(((4_i64.wrapping_mul((l.s1b as i64))).wrapping_add(280_i64)))), (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v112 as i64))).wrapping_add(272_i64)))), (l.v115 as i64)]);
            l.v114 = (((l.v110 as i64).wrapping_sub((l.s1b as i64))) as u32);
            l.v111 = ((l.s1b as i64) as u64);
            return Some(185);
        }
        185 => {
            l.v118 = ((l.v110 as i64).wrapping_add(2_i64));
            let _ = ((l.v94.wrapping_add(((4_i64.wrapping_mul((l.v111 as i64))).wrapping_add(276_i64)))), l.v161);
            let _ = ((l.v94.wrapping_add(269_i64)), ((l.v110 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v112 as i64) < ((l.v110 as i64).wrapping_add(2_i64))) { 186 } else { 197 });
        }
        186 => {
            l.v119 = (((((l.v110 as i64).wrapping_sub((l.v111 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v119 as i64) != 0_i64) { 187 } else { 192 });
        }
        187 => {
            l.v120 = (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v111 as i64))).wrapping_add(276_i64))));
            l.k = 0_i64;
            return Some(188);
        }
        188 => {
            return Some(if (l.k != (l.v119 as i64)) { 189 } else { 191 });
        }
        189 => {
            l.v122 = (l.v120.wrapping_add((4_i64.wrapping_mul(l.k))));
            let _ = (l.v122, l.v94);
            l.v41 = (((l.v112 as i64).wrapping_add(l.k)) as u64);
            return Some(188);
        }
        190 => {
            let _ = ((l.v122.wrapping_add(536_i64)), ((l.v112 as i64).wrapping_add(0_i64)));
            return Some(188);
        }
        191 => {
            l.v112 = ((l.v112 as i64).wrapping_add(l.k) as u64);
            return Some(192);
        }
        192 => {
            return Some(if ((l.v114 as i64) >= 3_i64) { 193 } else { 196 });
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v123 = (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v112 as i64))).wrapping_add(272_i64))));
            let _ = (l.v123, l.v94);
            let _ = ((l.v123.wrapping_add(536_i64)), (l.v112 as i64));
            l.v124 = (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v112 as i64))).wrapping_add(276_i64))));
            let _ = (l.v124, l.v94);
            let _ = ((l.v124.wrapping_add(536_i64)), ((l.v112 as i64).wrapping_add(1_i64)));
            l.v125 = (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v112 as i64))).wrapping_add(280_i64))));
            let _ = (l.v125, l.v94);
            let _ = ((l.v125.wrapping_add(536_i64)), ((l.v112 as i64).wrapping_add(2_i64)));
            l.v126 = (l.v94.wrapping_add(((4_i64.wrapping_mul((l.v112 as i64))).wrapping_add(284_i64))));
            let _ = (l.v126, l.v94);
            let _ = ((l.v126.wrapping_add(536_i64)), ((l.v112 as i64).wrapping_add(3_i64)));
            l.v112 = ((l.v112 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v112 as i64) != l.v118) { 194 } else { 195 });
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v177 = (l.v180 as i64);
            l.v176 = ((l.v179 as i64) as i128);
            let _ = (l.v175, l.ptr);
            l.v75 = l.v158;
            l.v37 = l.v169;
            return Some(if (l.v158 == -1_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(221);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part5(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v87 = (l.v200.wrapping_add(1_i64));
            l.v172 = l.v177;
            l.v127 = (_mm_load_si128(&[l.v175]) as i128);
            l.v171 = (_mm_load_si128(&[(l.v176 as i64)]) as i128);
            l.v170 = ((l.v127 as i64) as i128);
            l.v80 = l.v151;
            l.v86 = l.v151;
            l.v88 = l.v69;
            l.v41 = (l.v158 as u64);
            return Some(if (l.v151 == 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(210);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(133);
        }
        204 => {
            l.v101 = 0_i64;
            l.v102 = ((l.v166 as i64) as i8);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v109 = (l.v94.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(272_i64))));
            let _ = (l.v109, l.v94);
            let _ = ((l.v109.wrapping_add(536_i64)), 0_i64);
            l.v100 = (l.v100 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v100 != 0_i64) { 205 } else { 207 });
        }
        207 => {
            return Some(180);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v128 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 211 } else { 212 });
        }
        211 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(212);
        }
        212 => {
            l.v129 = l.v75;
            l.v130 = 0_i64;
            l.v131 = malloc(&[640_i64]);
            return Some(if (l.v131 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_16c986(&[8_i64, 640_i64]);
            return Some(215);
        }
        215 => {
            let _ = ((l.v131.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v131.wrapping_add(33_i64)).wrapping_add(5_i64)), 0_i64);
            let _ = (((l.v131.wrapping_add(34_i64)).wrapping_add(0_i64)), l.v128);
            return Some(if (l.v130 == -1_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(217);
        }
        217 => {
            let _ = (l.v128, l.v131);
            let _ = ((l.v128.wrapping_add(536_i64)), 0_i64);
            let _ = (0_i64, l.v131);
            let _ = (0_i64, (l.v130.wrapping_add(1_i64)));
            return Some(if (l.v87 != l.v130) { 218 } else { 219 });
        }
        218 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(219);
        }
        219 => {
            let _ = (((l.v131.wrapping_add(33_i64)).wrapping_add(5_i64)), 1_i64);
            let _ = ((l.v131.wrapping_add(1_i64)), l.v129);
            let _ = ((l.v131.wrapping_add(1_i64)), (l.v170 as i64));
            let _ = ((l.v131.wrapping_add(17_i64)), _mm_load_si128(&[(l.v171 as i64)]));
            let _ = (((l.v131.wrapping_add(18_i64)).wrapping_add(0_i64)), l.v172);
            let _ = (((l.v131.wrapping_add(34_i64)).wrapping_add(1_i64)), l.v69);
            let _ = (l.v69, l.v131);
            let _ = ((l.v69.wrapping_add(268_i64)), 1_i64);
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            // ++qword_32858D0;
            l.v38 = l.v173;
            l.v20 = ((l.v165 as i64) as u64);
            return Some(if ((l.v174 as i64) == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(247);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(251);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            let _ = sub_16c986(&[8_i64, 544_i64]);
            return Some(228);
        }
        228 => {
            l.v162 = (l.v162 as i64).wrapping_sub(1_i64) as i64;
            l.v45 = (l.v55.wrapping_add(((8_i64.wrapping_mul((l.v47 as i64))).wrapping_add(544_i64))));
            return Some(104);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v49 = (l.v48.wrapping_add(24_i64));
            l.v50 = ((l.v48.wrapping_add(16_i64)) as u64);
            l.v51 = (((l.v50 as i64).wrapping_sub(13_i64)) as u64);
            return Some(if ((l.v50 as i64) >= 13_i64) { 231 } else { 232 });
        }
        231 => {
            l.v50 = (13_i64 as u64);
            return Some(232);
        }
        232 => {
            l.v52 = ((l.v51 as i64).wrapping_neg());
            l.v53 = (memcmp(&[l.s1a, (l.v48.wrapping_add(8_i64)), (l.v50 as i64)]) as i32);
            return Some(if ((l.v53 as i64) != 0_i64) { 233 } else { 234 });
        }
        233 => {
            l.v52 = (l.v53 as i64);
            return Some(234);
        }
        234 => {
            l.v54 = (((if (l.v52 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v52 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as u64;
            l.v46 = (l.v46 as i64).wrapping_sub(24_i64);
            l.v48 = l.v49;
            return Some(if ((l.v54 as i64) == 1_i64) { 105 } else { 235 });
        }
        235 => {
            return Some(if ((l.v54 as i64) != 0_i64) { 236 } else { 238 });
        }
        236 => {
            l.v55 = l.v150;
            l.v56 = ((l.v156 as i64) as u64);
            return Some(107);
        }
        237 => {
            return Some(238);
        }
        238 => {
            let _ = free(&[l.s1a]);
            l.v57 = (3_i64.wrapping_mul((l.v47 as i64)));
            l.v58 = (l.v150.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(272_i64))));
            l.v41 = ((l.v150.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(280_i64)))) as u64);
            let _ = ((l.v150.wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(272_i64)))), (l.v20 as i64));
            let _ = ((l.v150.wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(280_i64)))), l.v160);
            let _ = ((l.v150.wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(288_i64)))), (l.v20 as i64));
            l.v38 = l.v173;
            return Some(if ((l.v58.wrapping_sub(1_i64)) > -3_i64) { 239 } else { 245 });
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xc38380 | source=crates/kr-platform/src/storage.rs:14 | blocks=240..264
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c38380_part6(l: &mut LocalsC38380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v174 as i64) != 0_i64) { 241 } else { 243 });
        }
        241 => {
            return Some(251);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(247);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = free(&[(l.v41 as i64)]);
            return Some(if ((l.v174 as i64) == 0_i64) { 246 } else { 250 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.v41 as i64)]) == 0_i64)) { 248 } else { 249 });
        }
        248 => {
            let _ = (0_i64, 1_i64);
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(253);
        }
        253 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            let _ = sub_b70390(&[13_i64, (l.v20 as i64)]);
            return Some(if (l.v37 != 0_i64) { 254 } else { 255 });
        }
        254 => {
            let _ = free(&[l.v38]);
            return Some(255);
        }
        255 => {
            return Some(if (l.v203 != 0_i64) { 256 } else { 257 });
        }
        256 => {
            let _ = free(&[l.v204]);
            return Some(257);
        }
        257 => {
            return Some(if (l.v201 > 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = free(&[l.s2]);
            return Some(259);
        }
        259 => {
            return None;
        }
        260 => {
            return Some(261);
        }
        261 => {
            return None;
        }
        262 => {
            return Some(263);
        }
        263 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xc38380 | size=5570B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_c38380(mut a1: i64, mut a2: i64) {
    let mut l = LocalsC38380 {
        a1,
        a2,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        ptr: 0_i64,
        s1a: 0_i64,
        s1b: 0_u64,
        s1c: 0_u16,
        s2: 0_i64,
        si128: 0_i128,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i8,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i16,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_u32,
        v115: 0_u64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i32,
        v12: 0_i64,
        v120: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u16,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_i64,
        v140: 0_i8,
        v141: 0_u32,
        v142: 0_i32,
        v143: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0.0_f64,
        v15: 0_i32,
        v150: 0_i64,
        v151: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i16,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i8,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i32,
        v175: 0_i64,
        v176: 0_i128,
        v177: 0_i64,
        v179: 0_i128,
        v18: 0_u64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i64,
        v193: 0_i64,
        v195: 0_i64,
        v197: 0_i64,
        v199: 0_i64,
        v2: 0_i32,
        v20: 0_u64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i32,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i8,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_u64,
        v84: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i8,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c38380_part0(&mut l, _pc),
            1 => sub_c38380_part1(&mut l, _pc),
            2 => sub_c38380_part2(&mut l, _pc),
            3 => sub_c38380_part3(&mut l, _pc),
            4 => sub_c38380_part4(&mut l, _pc),
            5 => sub_c38380_part5(&mut l, _pc),
            6 => sub_c38380_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe104a1 | size=400B | source=crates/kr-platform/src/storage.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_e104a1(mut a1: i64, mut a2: i64, mut a3: u32) -> i8 {
    let mut dest: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: u8 = 0_u8;
    let mut v16: i32 = 0_i32;
    let mut v17: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f78c7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e10631 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1eeac = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f30165 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f301ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a1;
    v5 = ((a1.wrapping_add(8_i64)) as u64);
    v6 = 0_i64;
    if ((a3 as i64) != 0_i64) {
        v6 = 0_i64;
    }
    let _ = sub_ea90c1(&[v21, v6, ((a3 as i64) ^ 5_i64)]);
    let _ = sub_f1eeac(&[]);
    let _ = sub_f30165(&[(v16 as i64)]);
    if ((v16 as i64) == 1_i64) {
        let _ = ((v24.wrapping_add(0_i64)), v17);
        let _ = ((((v24.wrapping_add(1_i64)) as u8) as i64), dest);
        let _ = sub_172770(&[0_i64, 43_i64, v24, 0_i64, 0_i64]);
    }
    v7 = v17;
    v15 = (dest as u8);
    let _ = sub_3f78c7(&[(v16 as i64), (v5 as i64), 0_i64, 1_i64, 1_i64]);
    v8 = v17;
    if ((v16 as i64) == 1_i64) {
        v14 = (sub_16c973(&[v17, dest]) as f64);
        return (sub_e10631(&[(v14 as i64)]) as i8);
    } else {
        v20 = a2;
        v9 = dest;
        if ((v5 as i64) != 0_i64) {
            let _ = memcpy(&[dest, v4, (v5 as i64)]);
        }
        v19 = (v7.wrapping_add(8_i64));
        let _ = ((v24.wrapping_add(0_i64)), v8);
        let _ = ((v24.wrapping_add(1_i64)), v9);
        let _ = ((v24.wrapping_add(2_i64)), (v5 as i64));
        v10 = v22;
        v11 = v23;
        let _ = sub_30da80(&[(v16 as i64), v22, v23]);
        let _ = sub_f301ab(&[v25, v19, v24, (v16 as i64)]);
        let _ = sub_ea9a73(&[v25]);
        let _ = sub_15fc88a(&[v7, (v15 as i64)]);
        let _ = _InterlockedIncrement64(&[0_i64]);
        let _ = sub_b70390(&[(v5 as i64), v11]);
        let _ = sub_3f795d(&[v21, v10]);
        v13 = v20;
        let _ = ((v20.wrapping_add(44_i64)), 1_i64);
        let _ = (((v13.wrapping_add(16_i64)).wrapping_add(7136_i64)), 1_i64);
        return (1_i64 as i8);
    }
    0_i8
}

// evidence=ida-playable | addr=0xf30011 | size=340B | source=crates/kr-platform/src/storage.rs:14
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:14 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f30011(mut a1: i64, mut a2: u64, mut a3: i64) -> i64 {
    let mut dest: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: u8 = 0_u8;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f78c7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1eeac = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f30165 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f301ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v5 = a3;
    v6 = (a3.wrapping_add(1_i64));
    v7 = (a3.wrapping_add(2_i64));
    let _ = sub_f1eeac(&[]);
    let _ = sub_f30165(&[(v15 as i64)]);
    if ((v15 as i64) == 1_i64) {
        let _ = ((v21.wrapping_add(0_i64)), v16);
        let _ = ((((v21.wrapping_add(1_i64)) as u8) as i64), dest);
        let _ = sub_172770(&[0_i64, 43_i64, v21, 0_i64, 0_i64]);
    }
    src = a1;
    v20 = v7;
    v8 = v16;
    v14 = (dest as u8);
    let _ = sub_3f78c7(&[(v15 as i64), (a2 as i64), 0_i64, 1_i64, 1_i64]);
    v9 = v16;
    if ((v15 as i64) == 1_i64) {
        let _ = sub_16c973(&[v16, dest]);
        return sub_f30165(&[v13]);
    } else {
        v19 = v5;
        v10 = dest;
        if ((a2 as i64) != 0_i64) {
            let _ = memcpy(&[dest, src, (a2 as i64)]);
        }
        let _ = ((v21.wrapping_add(0_i64)), v9);
        let _ = ((v21.wrapping_add(1_i64)), v10);
        let _ = ((v21.wrapping_add(2_i64)), (a2 as i64));
        v11 = v20;
        let _ = sub_30da80(&[(v15 as i64), v6, v20]);
        let _ = sub_f301ab(&[v22, (v8.wrapping_add(8_i64)), v21, (v15 as i64)]);
        let _ = sub_ea9a73(&[v22]);
        let _ = sub_15fc88a(&[v8, (v14 as i64)]);
        let _ = _InterlockedIncrement64(&[0_i64]);
        let _ = sub_b70390(&[(a2 as i64), v11]);
        return sub_3f795d(&[v19, v6]);
    }
    0_i64
}

// split-locals | addr=0xb70d20 | source=crates/kr-platform/src/storage.rs:20 | blocks=84 | chunks=3
#[allow(dead_code)]
struct LocalsB70D20 {
    n: u64,
    ptr: i64,
    s1: i64,
    v10: u64,
    v11: i64,
    v12: i32,
    v13: i8,
    v14: i32,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i128,
    v35: i8,
    v36: i32,
    v37: i64,
    v38: i64,
    v39: i32,
    v4: i32,
    v40: i64,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i128,
    v57: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xb70d20 | source=crates/kr-platform/src/storage.rs:20 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b70d20_part0(l: &mut LocalsB70D20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (0_i64 == 2_i64) { 1 } else { 5 });
        }
        1 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(13);
        }
        5 => {
            let _ = sub_1aa6b0(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(15);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v4 = (0_i64 as i32);
            return Some(if (0_i64 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(25);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.v44 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v44 as i64)]), (l.v4 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v44 as i64), 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v4 = (sub_220540(&[l.s1]) as i32);
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((((l.v4 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(if (0_i64 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(19);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v39 = ((l.v4 as i64) as i32);
            l.ptr = 0_i64;
            return Some(if (0_i64 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(78);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v36 = ((0_i64.wrapping_add(7_i64)) as i32);
            l.v42 = 0_i64;
            l.v40 = 0_i64;
            l.v37 = 0_i64;
            l.v5 = l.ptr;
            return Some(29);
        }
        29 => {
            l.v6 = (l.v5.wrapping_add(8_i64));
            l.v38 = l.v5;
            l.v43 = (l.v5.wrapping_add(269_i64));
            l.v7 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v43))));
            l.v8 = -1_i64;
            return Some(30);
        }
        30 => {
            return Some(if (l.v7 == 0_i64) { 31 } else { 37 });
        }
        31 => {
            l.v8 = l.v43;
            return Some(32);
        }
        32 => {
            return Some(if (l.v37 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(78);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v5 = (l.v38.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(544_i64))));
            l.v42 = (l.v42 as i64).wrapping_add(1_i64) as i64;
            l.v14 = ((l.v36 as i64) as i32);
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | ((((l.v36 as i64).wrapping_add(7_i64)) as u8) as i64))) as i32);
            l.v36 = ((l.v14 as i64) as i32);
            return Some(29);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v9 = (l.v6.wrapping_add(24_i64));
            l.v10 = ((l.v6.wrapping_add(2_i64)) as u64);
            l.v11 = ((l.n as i64).wrapping_sub((l.v10 as i64)));
            return Some(if ((l.n as i64) < (l.v10 as i64)) { 38 } else { 39 });
        }
        38 => {
            l.v10 = ((l.n as i64) as u64);
            return Some(39);
        }
        39 => {
            l.v12 = (memcmp(&[l.s1, (l.v6.wrapping_add(1_i64)), (l.v10 as i64)]) as i32);
            return Some(if ((l.v12 as i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xb70d20 | source=crates/kr-platform/src/storage.rs:20 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b70d20_part1(l: &mut LocalsB70D20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1369f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v11 = (l.v12 as i64);
            return Some(41);
        }
        41 => {
            l.v13 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(24_i64);
            l.v6 = l.v9;
            return Some(if ((l.v13 as i64) == 1_i64) { 30 } else { 42 });
        }
        42 => {
            return Some(if ((l.v13 as i64) != 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(32);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v35 = (0_i64 as i8);
            return Some(if (l.v37 != 0_i64) { 46 } else { 65 });
        }
        46 => {
            l.v15 = (l.v38.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(544_i64))));
            l.v16 = (l.v37.wrapping_sub(1_i64));
            l.v17 = l.v40;
            return Some(if (l.v37 != 1_i64) { 47 } else { 56 });
        }
        47 => {
            return Some(if ((l.v16 & 7_i64) != 0_i64) { 48 } else { 51 });
        }
        48 => {
            l.v18 = 1_i64;
            return Some(49);
        }
        49 => {
            l.v15 = (l.v15.wrapping_add(((8_i64.wrapping_mul((l.v15.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v19 = ((l.v18.wrapping_sub(((l.v36 as i64) & 7_i64))).wrapping_add(1_i64));
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v19 != 1_i64) { 49 } else { 50 });
        }
        50 => {
            l.v16 = (l.v37.wrapping_sub(l.v18));
            return Some(51);
        }
        51 => {
            return Some(if ((l.v40.wrapping_sub((l.v42.wrapping_sub(2_i64)))) >= 7_i64) { 52 } else { 55 });
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v20 = (l.v15.wrapping_add(((8_i64.wrapping_mul((l.v15.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v21 = (l.v20.wrapping_add(((8_i64.wrapping_mul((l.v20.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v22 = (l.v21.wrapping_add(((8_i64.wrapping_mul((l.v21.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v23 = (l.v22.wrapping_add(((8_i64.wrapping_mul((l.v22.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v24 = (l.v23.wrapping_add(((8_i64.wrapping_mul((l.v23.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v25 = (l.v24.wrapping_add(((8_i64.wrapping_mul((l.v24.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v26 = (l.v25.wrapping_add(((8_i64.wrapping_mul((l.v25.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v15 = (l.v26.wrapping_add(((8_i64.wrapping_mul((l.v26.wrapping_add(538_i64)))).wrapping_add(544_i64))));
            l.v16 = (l.v16 as i64).wrapping_sub(8_i64);
            return Some(if (l.v16 != 0_i64) { 53 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v27 = ((l.v15.wrapping_add(538_i64)).wrapping_sub(1_i64));
            let _ = ((l.v54.wrapping_add(0_i64)), l.v15);
            let _ = ((l.v54.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2_i64)), l.v27);
            let _ = sub_1369f70(&[(l.v44 as i64), l.v54, (l.v35 as i64)]);
            l.v28 = l.v48;
            l.v29 = ((l.v50 as i64) as u64);
            return Some(if ((l.v50 as i64) >= (l.v48.wrapping_add(269_i64))) { 57 } else { 60 });
        }
        57 => {
            l.v30 = l.v49;
            return Some(58);
        }
        58 => {
            l.v29 = ((l.v28.wrapping_add(268_i64)) as u64);
            l.v28 = l.v28;
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v29 as i64) >= (l.v28.wrapping_add(269_i64))) { 58 } else { 59 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v31 = (3_i64.wrapping_mul((l.v29 as i64)));
            let _ = qmemcpy(&[l.v51, (l.v28.wrapping_add((l.v31.wrapping_add(1_i64)))), 0_i64]);
            let _ = ((l.v28.wrapping_add((l.v31.wrapping_add(3_i64)))), l.v45);
            let _ = ((l.v28.wrapping_add((l.v31.wrapping_add(1_i64)))), (l.v44 as i64));
            l.v53 = (l.v28.wrapping_add((l.v31.wrapping_add(36_i64))));
            l.v52 = ((l.v28.wrapping_add((l.v31.wrapping_add(34_i64)))) as i128);
            let _ = ((l.v28.wrapping_add((l.v31.wrapping_add(36_i64)))), l.v47);
            let _ = ((l.v28.wrapping_add((l.v31.wrapping_add(34_i64)))), (l.v46 as i64));
            l.v57 = l.v53;
            let _ = qmemcpy(&[l.v55, l.v51, 0_i64]);
            l.v56 = ((l.v52 as i64) as i128);
            let _ = ((0_i64.wrapping_neg()).wrapping_neg());
            return Some(if ((l.v35 as i64) != 1_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(71);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(67);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v44 = (l.v38 as i128);
            l.v45 = l.v8;
            let _ = sub_1369f70(&[l.v55, (l.v44 as i64), (l.v35 as i64)]);
            l.v17 = l.v40;
            let _ = ((0_i64.wrapping_neg()).wrapping_neg());
            return Some(if ((l.v35 as i64) == 1_i64) { 66 } else { 70 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if (l.v17 == 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_172620(&[0_i64, 33_i64, 0_i64]);
            return Some(69);
        }
        69 => {
            l.v32 = l.ptr;
            let _ = (0_i64, (l.ptr.wrapping_add(68_i64)));
            let _ = (0_i64, (l.v17.wrapping_sub(1_i64)));
            let _ = (0_i64, 0_i64);
            let _ = free(&[l.v32]);
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if ((l.v55.wrapping_add(0_i64)) != -1_i64) { 72 } else { 77 });
        }
        72 => {
            l.v33 = ((l.v56 as i64) as i128);
            return Some(if ((l.v55.wrapping_add(0_i64)) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = free(&[(l.v55.wrapping_add(1_i64))]);
            return Some(74);
        }
        74 => {
            return Some(if (((l.v33 as i64).wrapping_sub(1_i64)) <= -3_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = free(&[((l.v33 as i64).wrapping_add(1_i64))]);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if (((l.v39 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.s1]) == 0_i64))) { 79 } else { 80 });
        }
        79 => {
            let _ = (0_i64, 1_i64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xb70d20 | source=crates/kr-platform/src/storage.rs:20 | blocks=80..84
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b70d20_part2(l: &mut LocalsB70D20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(82);
        }
        82 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            l._ret = sub_b70390(&[(l.n as i64), (l.n as i64)]);
            return None;
        }
        83 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb70d20 | size=1426B | source=crates/kr-platform/src/storage.rs:20
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:20 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b70d20(mut s1: i64, mut n: u64) -> i64 {
    let mut l = LocalsB70D20 {
        n,
        ptr: 0_i64,
        s1,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i8,
        v14: 0_i32,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i128,
        v35: 0_i8,
        v36: 0_i32,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i32,
        v4: 0_i32,
        v40: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i64,
        v6: 0_i64,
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
            0 => sub_b70d20_part0(&mut l, _pc),
            1 => sub_b70d20_part1(&mut l, _pc),
            2 => sub_b70d20_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=225 | chunks=6
#[allow(dead_code)]
struct Locals2CC500 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    i: i64,
    j: i64,
    k: i64,
    n: i8,
    s1: i64,
    s1a: i64,
    s1b: u32,
    s1c: u16,
    v10: i64,
    v100: i8,
    v101: u32,
    v102: i32,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: f64,
    v110: i64,
    v111: i8,
    v112: i64,
    v113: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v121: i8,
    v122: i64,
    v123: u64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: u64,
    v128: u64,
    v129: u64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i8,
    v141: i128,
    v142: i128,
    v143: i64,
    v144: i128,
    v145: i128,
    v146: i64,
    v147: i128,
    v148: i128,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i128,
    v154: i128,
    v155: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i8,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: i64,
    v27: i32,
    v28: i8,
    v29: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i8,
    v38: i64,
    v39: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: u64,
    v61: i64,
    v62: u64,
    v63: i32,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i8,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i16,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: u64,
    v77: i64,
    v78: i64,
    v79: u32,
    v8: u64,
    v80: i64,
    v81: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: u16,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: u64,
}

// split-helper 1/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part0(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16b990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v6 = l.a2;
            l.v7 = l.a2;
            l.v8 = ((l.a2 ^ -9223372036854775808_i64) as u64);
            l.v9 = (9_i64 as u64);
            return Some(if (l.a2 < 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v9 = ((l.a2 ^ -9223372036854775808_i64) as u64);
            return Some(2);
        }
        2 => {
            return Some(match (l.v9 as i64) {
                0_i64 => 4, /* unrecovered variant at 0x2cc500 */
                _ => 222, /* unrecovered default arm at 0x2cc500 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = (((l.a1 as i64).wrapping_add(86820_i64)), 1_i64);
            return Some(214);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = (((l.a1 as i64).wrapping_add(86820_i64)), 0_i64);
            l.v10 = (l.a1 as i64);
            l.v11 = (sub_b68290(&[(l.a1 as i64), l.a2, l.a3, (l.v8 as i64), l.a5]) as f64);
            l.a1 = (l.v10 as u64);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v11 as i64));
            let _ = ((l.v10.wrapping_add(10866_i64)), 0_i64);
            return Some(214);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = (((l.a1 as i64).wrapping_add(86821_i64)), 1_i64);
            return Some(214);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = (((l.a1 as i64).wrapping_add(86821_i64)), 0_i64);
            return Some(214);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.a2.wrapping_add(3_i64)) == -1_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(214);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v134 = l.a2;
            l.v12 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v127 = (1_i64 as u64);
            l.s1 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v12 as i64) != 0_i64) { 16 } else { 20 });
        }
        16 => {
            l.v13 = (l.a1 as i64);
            l.v14 = (l.a2.wrapping_add(1_i64));
            l.v15 = malloc(&[(l.v12 as i64)]);
            return Some(if (l.v15 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            let _ = sub_16c973(&[1_i64, (l.v12 as i64)]);
            return Some(25);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.s1 = l.v15;
            let _ = memcpy(&[l.v15, l.v14, (l.v12 as i64)]);
            l.a1 = (l.v13 as u64);
            return Some(20);
        }
        20 => {
            l.v5 = ((l.v6.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v5 as i64) != 0_i64) { 21 } else { 27 });
        }
        21 => {
            l.v16 = (l.a1 as i64);
            l.v17 = (l.v6.wrapping_add(4_i64));
            l.v18 = malloc(&[(l.v6.wrapping_add(5_i64))]);
            return Some(if (l.v18 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            l.v127 = (l.v18 as u64);
            let _ = memcpy(&[l.v18, l.v17, (l.v5 as i64)]);
            l.a1 = (l.v16 as u64);
            return Some(28);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            let _ = sub_2cd620(&[l.v112, l.v113]);
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v137 = ((l.v5 as i64) as u64);
            return Some(if (0_i64 == 2_i64) { 29 } else { 33 });
        }
        29 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(35);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(41);
        }
        33 => {
            l.v108 = (l.a1 as i64);
            let _ = sub_16b990(&[]);
            l.a1 = (l.v108 as u64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 34 } else { 40 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(43);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(49);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part1(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v109 = (l.a1 as i64);
            let _ = sub_220730(&[0_i64]);
            l.a1 = (l.v109 as u64);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v19 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(53);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = ((l.v144 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v144 as i64)]), (l.v19 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v144 as i64), 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v110 = (l.a1 as i64);
            l.v111 = (sub_220540(&[(l.a1 as i64)]) as i8);
            l.a1 = (l.v110 as u64);
            l.v19 = (((l.v111 as i64) ^ 1_i64) as i8);
            return Some(if (0_i64 != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(47);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v20 = 0_i64;
            l.v152 = (l.a1 as i64);
            l.v140 = ((l.v19 as i64) as i8);
            return Some(if (0_i64 == 0_i64) { 54 } else { 62 });
        }
        54 => {
            return Some(if ((l.v12 as i64) == -1_i64) { 55 } else { 57 });
        }
        55 => {
            l.v22 = (0_i64 as u64);
            l.v118 = l.s1;
            return Some(78);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v30 = malloc(&[544_i64]);
            return Some(if (l.v30 != 0_i64) { 58 } else { 60 });
        }
        58 => {
            let _ = (l.v30, 0_i64);
            let _ = (0_i64, l.v30);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v30.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v30.wrapping_add(1_i64)), (l.v12 as i64));
            let _ = ((l.v30.wrapping_add(2_i64)), l.s1);
            let _ = ((l.v30.wrapping_add(3_i64)), (l.v12 as i64));
            let _ = ((l.v30.wrapping_add(34_i64)), (l.v5 as i64));
            let _ = ((l.v30.wrapping_add(35_i64)), (l.v127 as i64));
            let _ = ((l.v30.wrapping_add(36_i64)), (l.v5 as i64));
            // ++qword_32858D0;
            l.v7 = l.v134;
            return Some(209);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(108);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v136 = l.v6;
            l.i = 0_i64;
            return Some(63);
        }
        63 => {
            return Some(if true { 64 } else { 88 });
        }
        64 => {
            l.v118 = l.v20;
            l.v123 = ((l.v20.wrapping_add(538_i64)) as u64);
            l.v21 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v123 as i64)))));
            l.v22 = (-1_i64 as u64);
            l.v130 = (l.v20.wrapping_add(8_i64));
            l.v23 = (l.v20.wrapping_add(8_i64));
            return Some(66);
        }
        65 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(63);
        }
        66 => {
            return Some(if (l.v21 != 0_i64) { 67 } else { 83 });
        }
        67 => {
            l.v24 = (l.v23.wrapping_add(24_i64));
            l.v25 = ((l.v23.wrapping_add(16_i64)) as u64);
            l.v26 = ((l.v12 as i64).wrapping_sub((l.v25 as i64)));
            return Some(if ((l.v12 as i64) < (l.v25 as i64)) { 68 } else { 69 });
        }
        68 => {
            l.v25 = ((l.v12 as i64) as u64);
            return Some(69);
        }
        69 => {
            l.v27 = (memcmp(&[l.s1, (l.v23.wrapping_add(8_i64)), (l.v25 as i64)]) as i32);
            return Some(if ((l.v27 as i64) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            l.v26 = (l.v27 as i64);
            return Some(71);
        }
        71 => {
            l.v28 = (((if (l.v26 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v26 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as u64;
            l.v21 = (l.v21 as i64).wrapping_sub(24_i64);
            l.v23 = l.v24;
            return Some(if ((l.v28 as i64) != 1_i64) { 72 } else { 82 });
        }
        72 => {
            return Some(if ((l.v28 as i64) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            l.v29 = ((l.v123 as i64) as u64);
            return Some(84);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[l.s1]);
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v7 = l.v134;
            l.v31 = (3_i64.wrapping_mul((l.v22 as i64)));
            l.v32 = (l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(34_i64))));
            l.a1 = ((l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(35_i64)))) as u64);
            let _ = ((l.v118.wrapping_add((l.v31.wrapping_add(34_i64)))), (l.v137 as i64));
            let _ = ((l.v118.wrapping_add((l.v31.wrapping_add(35_i64)))), (l.v127 as i64));
            let _ = ((l.v118.wrapping_add((l.v31.wrapping_add(36_i64)))), (l.v137 as i64));
            return Some(if ((l.v32.wrapping_sub(1_i64)) <= -3_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = free(&[(l.a1 as i64)]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part2(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(209);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(66);
        }
        83 => {
            l.v29 = ((l.v123 as i64) as u64);
            l.v22 = ((l.v123 as i64) as u64);
            return Some(84);
        }
        84 => {
            return Some(if (l.i == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(88);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v20 = (l.v118.wrapping_add(((l.v22 as i64).wrapping_add(68_i64))));
            return Some(63);
        }
        88 => {
            return Some(if ((l.v12 as i64) == -1_i64) { 89 } else { 91 });
        }
        89 => {
            l.v22 = (0_i64 as u64);
            l.v118 = l.s1;
            return Some(78);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v33 = (l.s1 as u64);
            return Some(if ((l.v29 as i64) < 11_i64) { 92 } else { 97 });
        }
        92 => {
            l.v34 = (l.v130.wrapping_add((24_i64.wrapping_mul((l.v22 as i64)))));
            return Some(if ((l.v29 as i64) > (l.v22 as i64)) { 93 } else { 94 });
        }
        93 => {
            l.v35 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v29 as i64).wrapping_sub((l.v22 as i64))))))) as u64);
            let _ = memmove(&[(l.v130.wrapping_add(((24_i64.wrapping_mul((l.v22 as i64))).wrapping_add(24_i64)))), l.v34, (l.v35 as i64)]);
            let _ = memmove(&[(l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(37_i64)))), (l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(34_i64)))), (l.v35 as i64)]);
            l.v29 = ((((((l.v29 as i64) >> 16) << 16) | (((l.v123 as i64) as u16) as i64))) as u64);
            l.v33 = (l.s1 as u64);
            return Some(94);
        }
        94 => {
            let _ = (l.v34, (l.v12 as i64));
            let _ = ((l.v34.wrapping_add(1_i64)), (l.v33 as i64));
            let _ = ((l.v34.wrapping_add(2_i64)), (l.v12 as i64));
            let _ = ((l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(34_i64)))), (l.v137 as i64));
            let _ = ((l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(35_i64)))), (l.v127 as i64));
            let _ = ((l.v118.wrapping_add(((3_i64.wrapping_mul((l.v22 as i64))).wrapping_add(36_i64)))), (l.v137 as i64));
            let _ = ((l.v118.wrapping_add(269_i64)), ((l.v29 as i64).wrapping_add(1_i64)));
            return Some(95);
        }
        95 => {
            // ++qword_32858D0;
            l.v6 = l.v136;
            l.v7 = l.v134;
            return Some(209);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if ((l.v22 as i64) >= 5_i64) { 98 } else { 105 });
        }
        98 => {
            return Some(if ((l.v22 as i64) == 5_i64) { 99 } else { 100 });
        }
        99 => {
            l.v37 = (0_i64 as i8);
            l.v36 = 5_i64;
            return Some(104);
        }
        100 => {
            return Some(if ((l.v22 as i64) == 6_i64) { 101 } else { 102 });
        }
        101 => {
            l.v36 = 5_i64;
            l.v37 = (1_i64 as i8);
            l.v22 = (0_i64 as u64);
            return Some(103);
        }
        102 => {
            l.v22 = ((l.v22 as i64).wrapping_sub(7_i64) as u64);
            l.v36 = 6_i64;
            l.v37 = (1_i64 as i8);
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(106);
        }
        105 => {
            l.v36 = 4_i64;
            l.v37 = (0_i64 as i8);
            return Some(106);
        }
        106 => {
            l.v38 = malloc(&[544_i64]);
            return Some(if (l.v38 == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            let _ = sub_16c986(&[8_i64, 544_i64]);
            return Some(109);
        }
        109 => {
            l.v121 = ((l.v37 as i64) as i8);
            let _ = (l.v38, 0_i64);
            l.v39 = (((l.v118.wrapping_add(269_i64)).wrapping_add((!l.v36))) as u64);
            let _ = ((l.v38.wrapping_add(269_i64)), (l.v39 as i64));
            return Some(if ((l.v39 as i64) >= 12_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = sub_172550(&[0_i64, (l.v39 as i64), 11_i64, 0_i64]);
            return Some(112);
        }
        112 => {
            l.v40 = ((24_i64.wrapping_mul((l.v39 as i64))) as u64);
            l.v124 = l.v38;
            let _ = memcpy(&[(l.v38.wrapping_add(4_i64)), (l.v130.wrapping_add(((24_i64.wrapping_mul(l.v36)).wrapping_add(24_i64)))), (24_i64.wrapping_mul((l.v39 as i64)))]);
            let _ = memcpy(&[(l.v124.wrapping_add(136_i64)), (l.v118.wrapping_add(((3_i64.wrapping_mul(l.v36)).wrapping_add(37_i64)))), (l.v40 as i64)]);
            l.v41 = l.v124;
            let _ = ((l.v118.wrapping_add(269_i64)), l.v36);
            l.v42 = (l.v130.wrapping_add((24_i64.wrapping_mul(l.v36))));
            l.v144 = ((l.v130.wrapping_add(((24_i64.wrapping_mul(l.v36)).wrapping_add(8_i64)))) as i128);
            l.v146 = (l.v118.wrapping_add(((3_i64.wrapping_mul(l.v36)).wrapping_add(36_i64))));
            l.v145 = ((l.v118.wrapping_add(((3_i64.wrapping_mul(l.v36)).wrapping_add(34_i64)))) as i128);
            l.v43 = l.v124;
            return Some(if ((l.v121 as i64) == 0_i64) { 113 } else { 114 });
        }
        113 => {
            l.v43 = l.v118;
            return Some(114);
        }
        114 => {
            l.v44 = ((l.v43.wrapping_add(269_i64)) as u64);
            l.v45 = (3_i64.wrapping_mul((l.v22 as i64)));
            l.v46 = (l.v43.wrapping_add(((12_i64.wrapping_mul((l.v22 as i64))).wrapping_add(4_i64))));
            return Some(if ((l.v44 as i64) > (l.v22 as i64)) { 115 } else { 116 });
        }
        115 => {
            l.v47 = (12_i64.wrapping_mul((l.v22 as i64)));
            l.v48 = (l.v43.wrapping_add(((12_i64.wrapping_mul((l.v22 as i64))).wrapping_add(16_i64))));
            l.v49 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v44 as i64).wrapping_sub((l.v22 as i64))))))) as u64);
            l.v131 = l.v42;
            let _ = memmove(&[l.v48, (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v45)).wrapping_add(4_i64)))), (l.v49 as i64)]);
            let _ = memmove(&[(l.v43.wrapping_add((l.v47.wrapping_add(148_i64)))), (l.v43.wrapping_add((l.v47.wrapping_add(136_i64)))), (l.v49 as i64)]);
            l.v46 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v45)).wrapping_add(4_i64))));
            l.v42 = l.v131;
            l.v41 = l.v124;
            return Some(116);
        }
        116 => {
            let _ = (l.v46, (l.v12 as i64));
            let _ = ((l.v46.wrapping_add(1_i64)), l.s1);
            let _ = ((l.v46.wrapping_add(2_i64)), (l.v12 as i64));
            let _ = ((l.v43.wrapping_add(((4_i64.wrapping_mul(l.v45)).wrapping_add(136_i64)))), (l.v137 as i64));
            let _ = ((l.v43.wrapping_add(((4_i64.wrapping_mul(l.v45)).wrapping_add(140_i64)))), (l.v127 as i64));
            let _ = ((l.v43.wrapping_add(((4_i64.wrapping_mul(l.v45)).wrapping_add(144_i64)))), (l.v137 as i64));
            let _ = ((l.v43.wrapping_add(269_i64)), ((l.v44 as i64).wrapping_add(1_i64)));
            l.v149 = l.v146;
            l.v148 = ((l.v145 as i64) as i128);
            l.v147 = ((l.v144 as i64) as i128);
            return Some(if (l.v42 == -1_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(95);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v143 = l.v149;
            l.v142 = ((l.v148 as i64) as i128);
            l.v141 = ((l.v147 as i64) as i128);
            l.v50 = l.v118;
            l.v7 = l.v134;
            return Some(if (l.v118 == 0_i64) { 120 } else { 132 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part3(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v51 = 0_i64;
            return Some(121);
        }
        121 => {
            l.v133 = l.v42;
            l.v88 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(123);
        }
        123 => {
            l.v89 = l.v41;
            l.v90 = 0_i64;
            l.v91 = malloc(&[640_i64]);
            return Some(if (l.v91 == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            let _ = sub_16c986(&[8_i64, 640_i64]);
            return Some(126);
        }
        126 => {
            let _ = (l.v91, 0_i64);
            let _ = ((l.v91.wrapping_add(269_i64)), 0_i64);
            let _ = ((l.v91.wrapping_add(68_i64)), l.v88);
            return Some(if (l.v90 == -1_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(128);
        }
        128 => {
            let _ = (l.v88, l.v91);
            let _ = ((l.v88.wrapping_add(536_i64)), 0_i64);
            let _ = (0_i64, l.v91);
            let _ = (0_i64, (l.v90.wrapping_add(1_i64)));
            return Some(if (l.v51 != l.v90) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(130);
        }
        130 => {
            let _ = ((l.v91.wrapping_add(269_i64)), 1_i64);
            let _ = ((l.v91.wrapping_add(1_i64)), l.v133);
            let _ = ((l.v91.wrapping_add(1_i64)), (l.v141 as i64));
            let _ = ((l.v91.wrapping_add(17_i64)), (l.v142 as i64));
            let _ = ((l.v91.wrapping_add(36_i64)), l.v143);
            let _ = ((l.v91.wrapping_add(69_i64)), l.v89);
            let _ = (l.v89, l.v91);
            let _ = ((l.v89.wrapping_add(268_i64)), 1_i64);
            // ++qword_32858D0;
            l.v6 = l.v136;
            return Some(209);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v51 = 0_i64;
            l.v52 = l.v41;
            l.v53 = l.v42;
            l.v54 = l.v118;
            return Some(133);
        }
        133 => {
            return Some(if true { 134 } else { 192 });
        }
        134 => {
            l.v55 = (l.v54.wrapping_add(268_i64));
            l.v119 = l.v50;
            l.v56 = ((l.v50.wrapping_add(269_i64)) as u64);
            l.v138 = l.v52;
            l.v139 = l.v53;
            l.v128 = ((l.v56 as i64) as u64);
            return Some(if ((l.v56 as i64) < 11_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(192);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if (l.v55 >= 5_i64) { 138 } else { 145 });
        }
        138 => {
            return Some(if (l.v55 == 5_i64) { 139 } else { 140 });
        }
        139 => {
            l.n = (0_i64 as i8);
            l.v122 = 5_i64;
            l.s1a = 5_i64;
            return Some(144);
        }
        140 => {
            return Some(if (l.v55 == 6_i64) { 141 } else { 142 });
        }
        141 => {
            l.n = (1_i64 as i8);
            l.s1a = 5_i64;
            l.v122 = 0_i64;
            return Some(143);
        }
        142 => {
            l.v122 = (l.v55.wrapping_sub(7_i64));
            l.n = (1_i64 as i8);
            l.s1a = 6_i64;
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(146);
        }
        145 => {
            l.v122 = (l.v54.wrapping_add(268_i64));
            l.s1a = 4_i64;
            l.n = (0_i64 as i8);
            return Some(146);
        }
        146 => {
            l.v57 = malloc(&[640_i64]);
            return Some(if (l.v57 == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(125);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v58 = l.v57;
            l.v151 = l.v51;
            let _ = (l.v57, 0_i64);
            l.v39 = (((l.v119.wrapping_add(269_i64)).wrapping_add((!l.s1a))) as u64);
            let _ = ((l.v57.wrapping_add(269_i64)), (l.v39 as i64));
            return Some(if ((l.v39 as i64) >= 12_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(111);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v59 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1a))));
            l.v60 = ((24_i64.wrapping_mul((l.v39 as i64))) as u64);
            let _ = memcpy(&[(l.v57.wrapping_add(4_i64)), (l.v119.wrapping_add((l.v59.wrapping_add(32_i64)))), (24_i64.wrapping_mul((l.v39 as i64)))]);
            let _ = memcpy(&[(l.v58.wrapping_add(136_i64)), (l.v119.wrapping_add((l.v59.wrapping_add(296_i64)))), (l.v60 as i64)]);
            let _ = ((l.v119.wrapping_add(269_i64)), l.s1a);
            l.v61 = (l.v119.wrapping_add((l.v59.wrapping_add(8_i64))));
            l.v144 = ((l.v119.wrapping_add((l.v59.wrapping_add(16_i64)))) as i128);
            l.v146 = (l.v119.wrapping_add((l.v59.wrapping_add(288_i64))));
            l.v145 = ((l.v119.wrapping_add((l.v59.wrapping_add(272_i64)))) as i128);
            l.v62 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v63 = (((l.v62 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v62 as i64) > 11_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_172550(&[0_i64, ((l.v62 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(154);
        }
        154 => {
            l.v132 = l.v61;
            l.v125 = l.v58;
            return Some(if (((l.v128 as i64).wrapping_sub(l.s1a)) != (l.v63 as i64)) { 155 } else { 156 });
        }
        155 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(156);
        }
        156 => {
            let _ = memcpy(&[(l.v58.wrapping_add(272_i64)), (l.v119.wrapping_add(((4_i64.wrapping_mul(l.s1a)).wrapping_add(276_i64)))), (8_i64.wrapping_mul((l.v63 as i64)))]);
            l.v64 = ((l.v63 as i64) & 3_i64);
            return Some(if ((l.v62 as i64) < 3_i64) { 157 } else { 162 });
        }
        157 => {
            l.v65 = 0_i64;
            l.v41 = l.v58;
            l.v66 = (l.v122 as u64);
            l.v67 = ((l.n as i64) as i8);
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v74 = (l.v41.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(272_i64))));
            let _ = (l.v74, l.v41);
            let _ = ((l.v74.wrapping_add(536_i64)), 0_i64);
            l.v64 = (l.v64 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v64 != 0_i64) { 158 } else { 160 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part4(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(168);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v68 = ((l.v63 as i64) & 28_i64);
            l.v65 = 0_i64;
            l.v41 = l.v58;
            l.v66 = (l.v122 as u64);
            l.v67 = ((l.n as i64) as i8);
            return Some(163);
        }
        163 => {
            l.v69 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(272_i64))));
            let _ = (l.v69, l.v58);
            l.v70 = (l.v65 as i16);
            let _ = ((l.v69.wrapping_add(536_i64)), l.v65);
            l.v71 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(276_i64))));
            let _ = (l.v71, l.v58);
            let _ = ((l.v71.wrapping_add(536_i64)), (l.v65.wrapping_add(1_i64)));
            l.v72 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(280_i64))));
            let _ = (l.v72, l.v58);
            l.a1 = ((l.v65.wrapping_add(2_i64)) as u64);
            let _ = ((l.v72.wrapping_add(536_i64)), (l.v65.wrapping_add(2_i64)));
            l.v73 = (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v65)).wrapping_add(284_i64))));
            l.v65 = (l.v65 as i64).wrapping_add(4_i64);
            let _ = (l.v73, l.v58);
            let _ = ((l.v73.wrapping_add(536_i64)), ((l.v70 as i64).wrapping_add(3_i64)));
            return Some(if (l.v65 != l.v68) { 163 } else { 164 });
        }
        164 => {
            return Some(if (l.v64 != 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(159);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v149 = l.v146;
            l.v148 = ((l.v145 as i64) as i128);
            l.v147 = ((l.v144 as i64) as i128);
            return Some(if ((l.v67 as i64) == 0_i64) { 169 } else { 170 });
        }
        169 => {
            l.v58 = l.v119;
            return Some(170);
        }
        170 => {
            l.v75 = ((l.v58.wrapping_add(269_i64)) as u64);
            l.v76 = (((l.v66 as i64).wrapping_add(1_i64)) as u64);
            l.v77 = (3_i64.wrapping_mul((l.v66 as i64)));
            l.v78 = (l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(4_i64))));
            l.v79 = (((l.v75 as i64).wrapping_sub((l.v66 as i64))) as u32);
            return Some(if ((l.v75 as i64) <= (l.v66 as i64)) { 171 } else { 172 });
        }
        171 => {
            let _ = (l.v78, l.v139);
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(8_i64)))), (l.v141 as i64));
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(144_i64)))), l.v143);
            let _ = ((l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(136_i64)))), (l.v142 as i64));
            return Some(173);
        }
        172 => {
            l.v150 = (24_i64.wrapping_mul((l.v76 as i64)));
            l.v129 = ((8_i64.wrapping_mul(((l.v75 as i64).wrapping_sub((l.v66 as i64))))) as u64);
            l.s1b = (((l.v75 as i64).wrapping_sub((l.v66 as i64))) as u32);
            let _ = memmove(&[(l.v58.wrapping_add(((12_i64.wrapping_mul((l.v76 as i64))).wrapping_add(4_i64)))), (l.v58.wrapping_add(((12_i64.wrapping_mul((l.v66 as i64))).wrapping_add(4_i64)))), (3_i64.wrapping_mul((l.v129 as i64)))]);
            let _ = (l.v78, l.v139);
            let _ = ((l.v78.wrapping_add(8_i64)), (l.v141 as i64));
            let _ = memmove(&[(l.v58.wrapping_add((({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v150.wrapping_div(_d) } }).wrapping_add(136_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul(l.v77)).wrapping_add(136_i64)))), (3_i64.wrapping_mul((l.v129 as i64)))]);
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v77)).wrapping_add(136_i64)))), (l.v142 as i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul(l.v77)).wrapping_add(144_i64)))), l.v143);
            let _ = memmove(&[(l.v58.wrapping_add(((4_i64.wrapping_mul(l.v122)).wrapping_add(280_i64)))), (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64)))), (l.v129 as i64)]);
            l.v79 = ((l.s1b as i64) as u32);
            l.v66 = (l.v122 as u64);
            l.v41 = l.v125;
            return Some(173);
        }
        173 => {
            l.v42 = l.v132;
            l.v80 = ((l.v75 as i64).wrapping_add(2_i64));
            let _ = ((l.v58.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_add(276_i64)))), l.v138);
            let _ = ((l.v58.wrapping_add(269_i64)), ((l.v75 as i64).wrapping_add(1_i64)));
            l.v6 = l.v136;
            return Some(if ((l.v76 as i64) < ((l.v75 as i64).wrapping_add(2_i64))) { 174 } else { 185 });
        }
        174 => {
            l.v81 = (((((l.v75 as i64).wrapping_sub((l.v66 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v81 as i64) != 0_i64) { 175 } else { 180 });
        }
        175 => {
            l.j = 0_i64;
            return Some(176);
        }
        176 => {
            return Some(if (l.j != (l.v81 as i64)) { 177 } else { 179 });
        }
        177 => {
            l.v83 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v66 as i64))).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = (l.v83, l.v58);
            l.a1 = (((l.v76 as i64).wrapping_add(l.j)) as u64);
            return Some(176);
        }
        178 => {
            let _ = ((l.v83.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(0_i64)));
            return Some(176);
        }
        179 => {
            l.v76 = ((l.v76 as i64).wrapping_add(l.j) as u64);
            return Some(180);
        }
        180 => {
            return Some(if ((l.v79 as i64) >= 3_i64) { 181 } else { 184 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v84 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(272_i64))));
            let _ = (l.v84, l.v58);
            let _ = ((l.v84.wrapping_add(536_i64)), (l.v76 as i64));
            l.v85 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(276_i64))));
            let _ = (l.v85, l.v58);
            let _ = ((l.v85.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(1_i64)));
            l.v86 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(280_i64))));
            let _ = (l.v86, l.v58);
            let _ = ((l.v86.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(2_i64)));
            l.v87 = (l.v58.wrapping_add(((4_i64.wrapping_mul((l.v76 as i64))).wrapping_add(284_i64))));
            let _ = (l.v87, l.v58);
            let _ = ((l.v87.wrapping_add(536_i64)), ((l.v76 as i64).wrapping_add(3_i64)));
            l.v76 = ((l.v76 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v76 as i64) != l.v80) { 182 } else { 183 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v155 = l.v149;
            l.v154 = ((l.v148 as i64) as i128);
            l.v153 = ((l.v147 as i64) as i128);
            return Some(if (l.v132 == -1_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(208);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v51 = (l.v151.wrapping_add(1_i64));
            l.v143 = l.v155;
            l.v142 = ((l.v154 as i64) as i128);
            l.v141 = ((l.v153 as i64) as i128);
            l.v54 = l.v119;
            l.v50 = l.v119;
            l.v52 = l.v41;
            l.v53 = l.v132;
            return Some(if (l.v119 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(121);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(133);
        }
        192 => {
            l.v92 = (((l.v56 as i64).wrapping_add(1_i64)) as u16);
            l.v93 = (l.v55.wrapping_add(1_i64));
            l.v94 = (3_i64.wrapping_mul(l.v55));
            l.v95 = (l.v50.wrapping_add(((12_i64.wrapping_mul(l.v55)).wrapping_add(4_i64))));
            return Some(if (l.v55 >= (l.v56 as i64)) { 193 } else { 194 });
        }
        193 => {
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v55)).wrapping_add(8_i64)))), (l.v141 as i64));
            let _ = (l.v95, l.v53);
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v55)).wrapping_add(144_i64)))), l.v143);
            let _ = ((l.v50.wrapping_add(((12_i64.wrapping_mul(l.v55)).wrapping_add(136_i64)))), (l.v142 as i64));
            return Some(195);
        }
        194 => {
            l.v126 = (8_i64.wrapping_mul(l.v93));
            l.v96 = (8_i64.wrapping_mul(((l.v56 as i64).wrapping_sub(l.v55))));
            l.s1c = ((l.v92 as i64) as u16);
            l.v97 = (l.v54.wrapping_add(268_i64));
            let _ = memmove(&[(l.v50.wrapping_add(((3_i64.wrapping_mul(l.v126)).wrapping_add(8_i64)))), l.v95, (24_i64.wrapping_mul(((l.v128 as i64).wrapping_sub(l.v55))))]);
            let _ = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(8_i64)))), (l.v141 as i64));
            let _ = memmove(&[(l.v119.wrapping_add(((3_i64.wrapping_mul(l.v126)).wrapping_add(272_i64)))), (l.v119.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(136_i64)))), (3_i64.wrapping_mul(l.v96))]);
            let _ = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(4_i64)))), l.v139);
            let _ = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(136_i64)))), (l.v142 as i64));
            let _ = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v94)).wrapping_add(144_i64)))), l.v143);
            l.v98 = (l.v96 as u64);
            l.v56 = ((l.v128 as i64) as u64);
            let _ = memmove(&[(l.v119.wrapping_add(((4_i64.wrapping_mul(l.v97)).wrapping_add(280_i64)))), (l.v119.wrapping_add((l.v126.wrapping_add(544_i64)))), (l.v98 as i64)]);
            l.v92 = ((l.s1c as i64) as u16);
            l.v55 = l.v97;
            return Some(195);
        }
        195 => {
            l.v99 = (((l.v56 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add(276_i64)))), l.v52);
            let _ = ((l.v119.wrapping_add(269_i64)), (l.v92 as i64));
            l.v7 = l.v134;
            return Some(if (l.v93 < ((l.v56 as i64).wrapping_add(2_i64))) { 196 } else { 207 });
        }
        196 => {
            l.v100 = ((((l.v56 as i64).wrapping_sub(l.v55)).wrapping_add(1_i64)) as i8);
            l.v101 = (((l.v56 as i64).wrapping_sub(l.v55)) as u32);
            l.v102 = (((l.v100 as i64) & 3_i64) as i32);
            return Some(if ((l.v102 as i64) != 0_i64) { 197 } else { 202 });
        }
        197 => {
            l.k = 0_i64;
            return Some(198);
        }
        198 => {
            return Some(if (l.k != (l.v102 as i64)) { 199 } else { 201 });
        }
        199 => {
            l.a1 = ((l.v119.wrapping_add(((4_i64.wrapping_mul(l.v55)).wrapping_add((276_i64.wrapping_add((4_i64.wrapping_mul(l.k)))))))) as u64);
            let _ = ((l.a1 as i64), l.v119);
            return Some(198);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x2cc500 | source=crates/kr-platform/src/storage.rs:26 | blocks=200..225
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_2cc500_part5(l: &mut Locals2CC500, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8d8540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (((l.a1 as i64).wrapping_add(536_i64)), (0_i64.wrapping_add(l.v93)));
            return Some(198);
        }
        201 => {
            l.v93 = (l.v93 as i64).wrapping_add(l.k);
            return Some(202);
        }
        202 => {
            l.v7 = l.v134;
            return Some(if ((l.v101 as i64) >= 3_i64) { 203 } else { 206 });
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v104 = (l.v119.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(272_i64))));
            let _ = (l.v104, l.v119);
            let _ = ((l.v104.wrapping_add(536_i64)), l.v93);
            l.v105 = (l.v119.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(276_i64))));
            let _ = (l.v105, l.v119);
            let _ = ((l.v105.wrapping_add(536_i64)), (l.v93.wrapping_add(1_i64)));
            l.v106 = (l.v119.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(280_i64))));
            let _ = (l.v106, l.v119);
            let _ = ((l.v106.wrapping_add(536_i64)), (l.v93.wrapping_add(2_i64)));
            l.v107 = (l.v119.wrapping_add(((4_i64.wrapping_mul(l.v93)).wrapping_add(284_i64))));
            let _ = (l.v107, l.v119);
            let _ = ((l.v107.wrapping_add(536_i64)), (l.v93.wrapping_add(3_i64)));
            l.v93 = (l.v93 as i64).wrapping_add(4_i64);
            return Some(if (l.v93 != (l.v99 as i64)) { 204 } else { 205 });
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v6 = l.v136;
            return Some(208);
        }
        208 => {
            // ++qword_32858D0;
            return Some(209);
        }
        209 => {
            return Some(if (((l.v140 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.a1 as i64)]) == 0_i64))) { 210 } else { 211 });
        }
        210 => {
            let _ = (0_i64, 1_i64);
            return Some(211);
        }
        211 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 212 } else { 213 });
        }
        212 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(213);
        }
        213 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            l.a1 = (l.v152 as u64);
            return Some(214);
        }
        214 => {
            let _ = sub_8d8540(&[(l.a1 as i64), (0_i64.wrapping_add((l.a1 as i64))), ((l.a1 as i64).wrapping_add(85656_i64)), l.v6]);
            return Some(if (l.v7 >= 0_i64) { 215 } else { 220 });
        }
        215 => {
            return Some(if (l.v7 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[(l.v6.wrapping_add(1_i64))]);
            return Some(217);
        }
        217 => {
            return Some(if ((l.v6.wrapping_add(3_i64)) > 0_i64) { 218 } else { 219 });
        }
        218 => {
            let _ = free(&[(l.v6.wrapping_add(4_i64))]);
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return None;
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(214);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2cc500 | size=4369B | source=crates/kr-platform/src/storage.rs:26
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_2cc500(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = Locals2CC500 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        n: 0_i8,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_u32,
        s1c: 0_u16,
        v10: 0_i64,
        v100: 0_i8,
        v101: 0_u32,
        v102: 0_i32,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0.0_f64,
        v110: 0_i64,
        v111: 0_i8,
        v112: 0_i64,
        v113: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_u64,
        v128: 0_u64,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i8,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i8,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i8,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i8,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i16,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u32,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u16,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2cc500_part0(&mut l, _pc),
            1 => sub_2cc500_part1(&mut l, _pc),
            2 => sub_2cc500_part2(&mut l, _pc),
            3 => sub_2cc500_part3(&mut l, _pc),
            4 => sub_2cc500_part4(&mut l, _pc),
            5 => sub_2cc500_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xb712c0 | size=415B | source=crates/kr-platform/src/storage.rs:42
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:42 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b712c0(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i8 = 0_i8;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i8 = 0_i8;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (0_i64 == 2_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 7;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 13;
            }
            5 => {
                v3 = a1;
                let _ = sub_1aa6b0(&[]);
                a1 = v3;
                _pc = if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 6 } else { 12 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 15;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 21;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v4 = a1;
                let _ = sub_220730(&[0_i64]);
                a1 = v4;
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 14 } else { 20 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v1 = (0_i64 as i8);
                _pc = if (0_i64 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 25;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v7 = 0_i64;
                v8 = ((v1 as i64) as i8);
                let _ = sub_172770(&[0_i64, 43_i64, v7, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v5 = a1;
                v6 = (sub_220540(&[a1]) as i8);
                a1 = v5;
                v1 = (((v6 as i64) ^ 1_i64) as i8);
                _pc = if (0_i64 != 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 19;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = if (0_i64 == 0_i64) { 26 } else { 31 };
            }
            26 => {
                let _ = (a1, 0_i64);
                let _ = ((a1.wrapping_add(2_i64)), 0_i64);
                _pc = if ((v1 as i64) != 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 39;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 35;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = if (0_i64 == 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = sub_1726b0(&[0_i64]);
                _pc = 33;
            }
            33 => {
                let _ = sub_b71460(&[a1, 0_i64, 0_i64]);
                _pc = if ((v1 as i64) == 0_i64) { 34 } else { 38 };
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[a1]) == 0_i64)) { 36 } else { 37 };
            }
            36 => {
                let _ = (0_i64, 1_i64);
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                result = _InterlockedExchange(&[0_i64, 0_i64]);
                _pc = if (result == 2_i64) { 40 } else { 42 };
            }
            40 => {
                return syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            }
            41 => {
                _pc = 42;
            }
            42 => {
                return result;
            }
            43 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=217 | chunks=6
#[allow(dead_code)]
struct LocalsB53F00 {
    a1: i64,
    buf: i8,
    bufa: i64,
    fd: i64,
    n: u64,
    ptr: i64,
    result: i64,
    src: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: bool,
    v2: i8,
    v20: u64,
    v21: i64,
    v22: i8,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: i64,
    v3: i8,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: u64,
    v4: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: u64,
    v46: u64,
    v47: i32,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i8,
    v54: u64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v62: i8,
    v63: i64,
    v64: i64,
    v66: i64,
    v68: u64,
    v69: i64,
    v7: bool,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i64,
    v80: i64,
    v82: u64,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: u64,
    v89: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part0(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1815f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18163b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1836750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b53b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 1 } else { 7 });
        }
        1 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(11);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v2 = ((sub_220540(&[l.a1]) ^ 1_i64) as i8);
            return Some(12);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 8 } else { 10 });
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
            l.v2 = (0_i64 as i8);
            return Some(12);
        }
        12 => {
            l.v3 = (0_i64 as i8);
            let _ = (0_i64, 0_i64);
            return Some(if ((l.v3 as i64) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(210);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_b53b70(&[l.v66]);
            l.v4 = l.v66;
            return Some(if (l.v66 == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(210);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v6 = l.ptr;
            l.n = ((l.v68 as i64) as u64);
            l.v7 = ((if (((l.v68 as i64) != 0_i64) && (l.ptr == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v66 = l.ptr;
            l.ptr = (l.n as i64);
            l.v68 = ((((((l.v68 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u64);
            let _ = (((((l.v73 as u64) >> 16) as u8) as i64), (l.v7 as i64));
            l.v73 = (((((l.v73 as i64) >> 16) << 16) | ((513_i64 as u16) as i64)));
            let _ = sub_1815f90(&[l.fd, l.v66]);
            return Some(if (((((l.fd.wrapping_add(0_i64)) as u8) as i64).wrapping_sub(7_i64)) < 248_i64) { 19 } else { 24 });
        }
        19 => {
            l.v9 = sub_18163b0(&[l.v66]);
            return Some(if (l.v9 != 0_i64) { 20 } else { 23 });
        }
        20 => {
            l.v66 = (((((l.v66 as i64) >> 32) << 32) | ((511_i64 as u32) as i64)));
            let _ = (((((l.v66 as u64) >> 32) as u8) as i64), 1_i64);
            l.v11 = sub_1836750(&[l.v66, l.v9, l.v10]);
            return Some(if ((l.v11 != 0_i64) && ((((l.v11 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v11 & 3_i64) != 0_i64))) { 21 } else { 22 });
        }
        21 => {
            let _ = (l.v11.wrapping_sub(1_i64));
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if (0_i64 == 2_i64) { 25 } else { 29 });
        }
        25 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(31);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(41);
        }
        29 => {
            let _ = sub_1aa6b0(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 30 } else { 40 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(45);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v12 = ((sub_220540(&[l.v8]) ^ 1_i64) as i8);
            return Some(if (0_i64 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(49);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v66 = 0_i64;
            l.ptr = (((((l.ptr as i64) >> 8) << 8) | (((l.v12 as i64) as u8) as i64)));
            let _ = sub_172770(&[0_i64, 43_i64, l.v66, 0_i64, 0_i64]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part1(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(35);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v12 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(39);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.buf = ((l.v12 as i64) as i8);
            l.v78 = l.v4;
            l.src = l.v6;
            l.v62 = ((l.v2 as i64) as i8);
            l.v13 = 128_i64;
            l.v14 = malloc(&[128_i64]);
            return Some(if (l.v14 == 0_i64) { 50 } else { 52 });
        }
        50 => {
            let _ = sub_16c973(&[1_i64, 128_i64]);
            return Some(123);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v17 = l.v14;
            l.v66 = 128_i64;
            l.ptr = l.v14;
            l.v18 = (0_i64 as u64);
            l.v19 = ((if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = (0_i64 as u64);
            l.v21 = 0_i64;
            let _ = (l.v17, 123_i64);
            l.v68 = (1_i64 as u64);
            l.v1 = 1_i64;
            return Some(if ((!((l.v19 as i64) != 0_i64)) || (l.v21 == 0_i64)) { 53 } else { 55 });
        }
        53 => {
            return Some(129);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v22 = (1_i64 as i8);
            l.v23 = (0_i64 as u64);
            return Some(56);
        }
        56 => {
            return Some(if ((l.v23 as i64) != 0_i64) { 57 } else { 62 });
        }
        57 => {
            return Some(if ((l.v20 as i64) < ((l.v23 as i64).wrapping_add(538_i64))) { 58 } else { 60 });
        }
        58 => {
            return Some(82);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(86);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if ((l.v20 as i64) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            l.v23 = ((l.v18 as i64) as u64);
            return Some(80);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v23 = ((l.v18 as i64) as u64);
            return Some(if (((l.v20 as i64) & 7_i64) == 0_i64) { 66 } else { 74 });
        }
        66 => {
            l.v27 = ((l.v20 as i64) as u64);
            return Some(if ((l.v20 as i64) < 8_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(80);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v23 = ((((((((((l.v23 as i64).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)) as u64);
            l.v27 = ((l.v27 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v27 as i64) != 0_i64) { 70 } else { 72 });
        }
        72 => {
            return Some(80);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v26 = 0_i64;
            return Some(75);
        }
        75 => {
            l.v23 = (((l.v23 as i64).wrapping_add(544_i64)) as u64);
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v20 as i64) & 7_i64) != l.v26) { 75 } else { 76 });
        }
        76 => {
            l.v27 = (((l.v20 as i64).wrapping_sub(l.v26)) as u64);
            return Some(if ((l.v20 as i64) >= 8_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(71);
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

// split-helper 3/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part2(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b54ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b54e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v20 = (0_i64 as u64);
            l.v18 = (0_i64 as u64);
            return Some(if (((l.v23 as i64).wrapping_add(538_i64)) != 0_i64) { 81 } else { 84 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v24 = ((l.v23 as i64) as u64);
            l.v25 = ((l.v20 as i64) as u64);
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v24 = ((l.v23 as i64) as u64);
            return Some(if ((l.v23 as i64) == 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(88);
        }
        88 => {
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as u64;
            l.v25 = (((l.v23 as i64).wrapping_add(536_i64)) as u64);
            l.v23 = ((l.v23 as i64) as u64);
            return Some(if ((l.v25 as i64) >= ((l.v24 as i64).wrapping_add(538_i64))) { 85 } else { 89 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if ((l.v18 as i64) != 0_i64) { 91 } else { 107 });
        }
        91 => {
            l.v28 = ((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul((l.v25 as i64))).wrapping_add(552_i64))));
            return Some(if (((l.v18 as i64) & 7_i64) != 0_i64) { 92 } else { 98 });
        }
        92 => {
            l.v29 = 0_i64;
            return Some(93);
        }
        93 => {
            l.v23 = (l.v28 as u64);
            l.v28 = (l.v28.wrapping_add(544_i64));
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v18 as i64) & 7_i64) != l.v29) { 93 } else { 94 });
        }
        94 => {
            l.v16 = (((l.v18 as i64).wrapping_sub(l.v29)) as u64);
            return Some(if ((l.v18 as i64) < 8_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(100);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(103);
        }
        98 => {
            l.v16 = ((l.v18 as i64) as u64);
            return Some(if ((l.v18 as i64) < 8_i64) { 99 } else { 102 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v20 = (0_i64 as u64);
            return Some(108);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v23 = ((((((((l.v28.wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)).wrapping_add(544_i64)) as u64);
            l.v28 = ((l.v23 as i64).wrapping_add(544_i64));
            l.v16 = ((l.v16 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v16 as i64) != 0_i64) { 104 } else { 105 });
        }
        105 => {
            return Some(100);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v20 = (((l.v25 as i64).wrapping_add(1_i64)) as u64);
            l.v23 = ((l.v24 as i64) as u64);
            return Some(108);
        }
        108 => {
            l.v30 = (3_i64.wrapping_mul((l.v25 as i64)));
            l.v31 = ((l.v24 as i64).wrapping_add(((24_i64.wrapping_mul((l.v25 as i64))).wrapping_add(16_i64))));
            l.v32 = ((l.v24 as i64).wrapping_add(((24_i64.wrapping_mul((l.v25 as i64))).wrapping_add(24_i64))));
            l.v33 = ((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(280_i64))));
            l.v34 = ((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul(l.v30)).wrapping_add(288_i64))));
            return Some(if (((l.v22 as i64) & 1_i64) == 0_i64) { 109 } else { 112 });
        }
        109 => {
            l.v35 = ((l.v68 as i64) as u64);
            return Some(if (l.v66 == (l.v68 as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v63 = l.v32;
            l.v58 = l.v31;
            let _ = sub_1aa700(&[l.v66, (l.v68 as i64), 1_i64, 1_i64, 1_i64]);
            l.v32 = l.v63;
            l.v31 = l.v58;
            l.v35 = ((l.v68 as i64) as u64);
            return Some(111);
        }
        111 => {
            l.v30 = l.ptr;
            let _ = ((l.ptr.wrapping_add((l.v35 as i64))), 44_i64);
            l.v68 = (((l.v35 as i64).wrapping_add(1_i64)) as u64);
            return Some(112);
        }
        112 => {
            let _ = sub_b54ad0(&[l.v66, l.v31, l.v32, l.v30, (l.v16 as i64)]);
            l.v38 = ((l.v68 as i64) as u64);
            return Some(if (l.v66 == (l.v68 as i64)) { 113 } else { 114 });
        }
        113 => {
            let _ = sub_1aa700(&[l.v66, (l.v68 as i64), 1_i64, 1_i64, 1_i64]);
            l.v38 = ((l.v68 as i64) as u64);
            return Some(114);
        }
        114 => {
            l.v21 = (l.v21 as i64).wrapping_sub(1_i64) as i64;
            let _ = ((l.ptr.wrapping_add((l.v38 as i64))), 58_i64);
            l.v68 = (((l.v38 as i64).wrapping_add(1_i64)) as u64);
            let _ = sub_b54ad0(&[l.v66, l.v33, l.v34, l.v36, l.v37]);
            l.v18 = (0_i64 as u64);
            l.v22 = (0_i64 as i8);
            return Some(if (l.v21 != 0_i64) { 56 } else { 115 });
        }
        115 => {
            l.v13 = l.v66;
            l.v1 = (l.v68 as i64);
            return Some(if (l.v66 == (l.v68 as i64)) { 116 } else { 128 });
        }
        116 => {
            let _ = sub_1aa700(&[l.v66, (l.v68 as i64), 1_i64, 1_i64, 1_i64]);
            l.v1 = (l.v68 as i64);
            l.v57 = l.v66;
            l.v15 = l.ptr;
            let _ = ((l.ptr.wrapping_add((l.v68 as i64))), 125_i64);
            return Some(if (l.v57 == -1_i64) { 117 } else { 122 });
        }
        117 => {
            let _ = sub_b54e60(&[l.v15]);
            return Some(if (((l.buf as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 118 } else { 120 });
        }
        118 => {
            return Some(201);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part3(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b54d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(204);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v13 = l.v57;
            l.v17 = l.v15;
            l.v39 = ((l.n as i64) as u64);
            return Some(if ((l.buf as i64) == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(131);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(135);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v17 = l.ptr;
            return Some(129);
        }
        129 => {
            let _ = ((l.v17.wrapping_add(l.v1)), 125_i64);
            l.v39 = ((l.n as i64) as u64);
            return Some(if ((l.buf as i64) == 0_i64) { 130 } else { 134 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v15]) == 0_i64)) { 132 } else { 133 });
        }
        132 => {
            let _ = (0_i64, 1_i64);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 136 } else { 193 });
        }
        136 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            l.bufa = l.v17;
            l.v80 = l.v13;
            return Some(if ((l.v39 as i64) != 0_i64) { 137 } else { 139 });
        }
        137 => {
            return Some(197);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v40 = (0_i64 as u64);
            l.v41 = 1_i64;
            return Some(141);
        }
        141 => {
            l.v43 = ((l.v1.wrapping_add(1_i64)) as u64);
            l.v82 = ((l.v40 as i64) as u64);
            l.v83 = l.v41;
            l.v84 = ((l.v40 as i64) as u64);
            let _ = sub_1aa700(&[(l.v82 as i64), (l.v40 as i64), 4_i64, 1_i64, 1_i64]);
            l.v44 = l.v83;
            l.v45 = ((l.v84 as i64) as u64);
            let _ = ((l.v83.wrapping_add((l.v84 as i64))), 1886221358_i64);
            l.v46 = (((l.v45 as i64).wrapping_add(4_i64)) as u64);
            l.v84 = ((l.v46 as i64) as u64);
            l.v79 = ((l.v82 as i64) as u64);
            l.ptr = 4311744768_i64;
            l.v66 = 1881195675648_i64;
            l.v64 = l.v44;
            let _ = sub_18406f0(&[l.fd, l.v66, l.v44, (l.v46 as i64)]);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 1_i64) { 142 } else { 143 });
        }
        142 => {
            l.v59 = 0_i64;
            return Some(152);
        }
        143 => {
            l.v47 = ((l.fd.wrapping_add(1_i64)) as i32);
            l.v66 = (((((l.v66 as i64) >> 32) << 32) | (((l.fd.wrapping_add(1_i64)) as u32) as i64)));
            l.v59 = sub_b54d90(&[l.v66, l.bufa, (l.v43 as i64)]);
            return Some(if (l.v59 != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = close(&[(l.v47 as i64)]);
            return Some(151);
        }
        145 => {
            l.v48 = sub_1835b30(&[(l.v47 as i64)]);
            let _ = close(&[(l.v47 as i64)]);
            l.v59 = l.v48;
            return Some(if (l.v48 == 0_i64) { 146 } else { 150 });
        }
        146 => {
            l.v59 = sub_1842a70(&[l.v64, (l.v46 as i64), l.src, (l.v39 as i64)]);
            return Some(if (l.v59 == 0_i64) { 147 } else { 149 });
        }
        147 => {
            l.v53 = (1_i64 as i8);
            l.v59 = 0_i64;
            return Some(168);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v49 = sub_1842010(&[l.v64, (l.v46 as i64)]);
            return Some(if ((l.v49 != 0_i64) && ((((l.v49 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v49 & 3_i64) != 0_i64))) { 153 } else { 154 });
        }
        153 => {
            let _ = (l.v49.wrapping_sub(1_i64));
            return Some(154);
        }
        154 => {
            l.v50 = sub_1848220(&[l.src, (l.v39 as i64), l.bufa, (l.v43 as i64)]);
            return Some(if (l.v50 != 0_i64) { 155 } else { 167 });
        }
        155 => {
            l.v51 = l.src;
            l.v52 = l.v78;
            return Some(if ((((l.v50 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v50 & 3_i64) != 0_i64)) { 156 } else { 157 });
        }
        156 => {
            let _ = (l.v50.wrapping_sub(1_i64));
            return Some(157);
        }
        157 => {
            let _ = (0_i64, 1_i64);
            return Some(if ((((l.v59 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v59 & 3_i64) != 0_i64)) { 158 } else { 160 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = (l.v59.wrapping_sub(1_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part4(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(if ((l.v79 as i64) != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = free(&[l.v64]);
            return Some(163);
        }
        163 => {
            l.v2 = ((l.v62 as i64) as i8);
            return Some(if (l.v80 != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[l.bufa]);
            return Some(165);
        }
        165 => {
            return Some(207);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v53 = (0_i64 as i8);
            return Some(168);
        }
        168 => {
            l.v85 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (0_i64 != 1_i64) { 169 } else { 187 });
        }
        169 => {
            return Some(if (0_i64 != 2_i64) { 170 } else { 180 });
        }
        170 => {
            let _ = sub_18468f0(&[l.v66, 0_i64, 8_i64]);
            return Some(if (l.v66 == -1_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(177);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v54 = ((l.v68 as i64) as u64);
            return Some(if (l.v66 != 0_i64) { 174 } else { 175 });
        }
        174 => {
            let _ = free(&[l.ptr]);
            return Some(175);
        }
        175 => {
            return Some(if ((l.v54 as i64) == 0_i64) { 176 } else { 179 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = (0_i64, 1_i64);
            return Some(188);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = (0_i64, 2_i64);
            return Some(180);
        }
        180 => {
            return Some(if (0_i64 >= 3_i64) { 181 } else { 186 });
        }
        181 => {
            l.v86 = ((l.v43 as i64) as u64);
            let _ = (l.fd, l.v85);
            let _ = (0_i64, 0_i64);
            l.v89 = (l.v86 as i64);
            let _ = (0_i64, 0_i64);
            l.v72 = 3_i64;
            l.v73 = 0_i64;
            l.v74 = 20_i64;
            l.v76 = 0_i64;
            l.v77 = l.fd;
            l.v66 = 0_i64;
            l.ptr = 0_i64;
            l.v68 = (20_i64 as u64);
            l.v69 = 0_i64;
            l.v70 = 0_i64;
            l.v71 = 33_i64;
            l.v75 = 498216206337_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = (0_i64, 0_i64);
            return Some(183);
        }
        183 => {
            l.v56 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 184 } else { 185 });
        }
        184 => {
            l.v56 = 0_i64;
            return Some(185);
        }
        185 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v56, l.v66]); 0_i64 });
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v51 = l.src;
            l.v52 = l.v78;
            return Some(if (((l.v53 as i64) != 0_i64) || ((((l.v59 & 3_i64).wrapping_sub(2_i64)) < 2_i64) || ((l.v59 & 3_i64) == 0_i64))) { 189 } else { 191 });
        }
        189 => {
            return Some(161);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(159);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.bufa = l.v17;
            l.v80 = l.v13;
            return Some(if ((l.v39 as i64) == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(140);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v42 = sub_308640(&[(l.v39 as i64), 1_i64]);
            return Some(if (l.v42 != 0_i64) { 198 } else { 200 });
        }
        198 => {
            l.v41 = l.v42;
            let _ = memcpy(&[l.v42, l.src, (l.v39 as i64)]);
            l.v40 = ((l.v39 as i64) as u64);
            return Some(141);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xb53f00 | source=crates/kr-platform/src/storage.rs:98 | blocks=200..217
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b53f00_part5(l: &mut LocalsB53F00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_16c973(&[1_i64, (l.v39 as i64)]);
            return Some(201);
        }
        201 => {
            return Some(if (sub_220540(&[l.a1]) == 0_i64) { 202 } else { 203 });
        }
        202 => {
            let _ = (0_i64, 1_i64);
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v2 = ((l.v62 as i64) as i8);
            l.v51 = l.src;
            l.v52 = l.v78;
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 205 } else { 206 });
        }
        205 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if (l.v52 != 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[l.v51]);
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(if (((l.v2 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.a1]) == 0_i64))) { 211 } else { 212 });
        }
        211 => {
            let _ = (0_i64, 1_i64);
            return Some(212);
        }
        212 => {
            l.result = _InterlockedExchange(&[0_i64, 0_i64]);
            return Some(if (l.result == 2_i64) { 213 } else { 215 });
        }
        213 => {
            l._ret = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return None;
        }
        214 => {
            return Some(215);
        }
        215 => {
            l._ret = l.result;
            return None;
        }
        216 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb53f00 | size=3011B | source=crates/kr-platform/src/storage.rs:98
// attributed_module=kr_platform::storage | attr_crate=kr-platform | attr_source=crates/kr-platform/src/storage.rs:98 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b53f00(mut a1: i64) -> i64 {
    let mut l = LocalsB53F00 {
        a1,
        buf: 0_i8,
        bufa: 0_i64,
        fd: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        result: 0_i64,
        src: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: false,
        v2: 0_i8,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i8,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i8,
        v54: 0_u64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v62: 0_i8,
        v63: 0_i64,
        v64: 0_i64,
        v66: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: false,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_i64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b53f00_part0(&mut l, _pc),
            1 => sub_b53f00_part1(&mut l, _pc),
            2 => sub_b53f00_part2(&mut l, _pc),
            3 => sub_b53f00_part3(&mut l, _pc),
            4 => sub_b53f00_part4(&mut l, _pc),
            5 => sub_b53f00_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
