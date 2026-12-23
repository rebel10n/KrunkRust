// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/time.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=wasm-export | confidence=crate-only | wasm_index=16575 | export="%Tna" | symbol=kr_platform::time::unknown
// detail: ported from kr_app_bg.dcmp:1765388 (Tna): records frame timestamp (Sna()) and emits log record via Zqa when log_level > 2
pub fn wasm_export_tna_16575(a0: i32, a1: i32) {
    let mut c = a0.wrapping_add(-64);
    let _slot_b = a1;
    let _slot_a = c;
    // Mirror of WASM global log-level check `12047020[0]:int > 2` and `Zqa(11798892, c + 28, 3, c + 44)`
    let log_level: i32 = 0;
    if log_level > 2 {
        let _now_ms: f64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0);
        let _fmt_ptr: i32 = 11798892;
        let _arg_count: i32 = 3;
        let _ = (_slot_b, _slot_a, _now_ms, _fmt_ptr, _arg_count);
    }
    c = c.wrapping_sub(-64);
    let _ = c;
}

// split-locals | addr=0xb68380 | source=crates/kr-platform/src/time.rs:72 | blocks=61 | chunks=2
#[allow(dead_code)]
struct LocalsB68380 {
    a1: f64,
    a2: f64,
    a3: f64,
    result: f64,
    v11: i128,
    v12: i8,
    v13: i32,
    v14: i64,
    v15: i32,
    v16: i128,
    v17: i8,
    v18: f64,
    v19: f64,
    v20: f64,
    v21: f64,
    v22: f64,
    v23: i64,
    v24: u64,
    v25: i32,
    v26: i64,
    v27: i32,
    v28: i64,
    v29: i32,
    v3: i64,
    v4: i32,
    v5: i64,
    v6: i32,
    v7: i64,
    v8: f64,
    v9: i8,
    _ret: f64,
}

// split-helper 1/2 | addr=0xb68380 | source=crates/kr-platform/src/time.rs:72 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b68380_part0(l: &mut LocalsB68380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aaed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aaf20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aaf70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (0_i64 == 2_i64) { 1 } else { 5 });
        }
        1 => {
            l.v3 = 0_i64;
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(7);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(54);
        }
        5 => {
            let _ = sub_1aaf20(&[]);
            l.v3 = 0_i64;
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 6 } else { 53 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if (l.v3 != 2_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = sub_1aaed0(&[(l.a1 as i64), (l.a2 as i64), (l.a3 as i64)]);
            return Some(9);
        }
        9 => {
            l.v4 = (0_i64 as i32);
            l.v5 = 0_i64;
            l.v26 = sub_18308d0(&[1_i64]);
            l.v27 = ((l.v6 as i64) as i32);
            l.v28 = l.v5;
            l.v29 = ((l.v4 as i64) as i32);
            let _ = sub_18307c0(&[l.v23, l.v26, l.v28]);
            l.v8 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v23 != 0_i64) { 10 } else { 14 });
        }
        10 => {
            return Some(if (0_i64 == 2_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(16);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(22);
        }
        14 => {
            l.v11 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v24 as i64), 0_i64]), 0_i64]) as i128);
            l.v8 = (((({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v25 as i64).wrapping_div(_d) } }).wrapping_add(((_mm_unpackhi_pd(&[(l.v11 as i64), (l.v11 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v11 as i64).wrapping_add(0_i64)))))).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(if (0_i64 == 2_i64) { 15 } else { 21 });
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(24);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(30);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v18 = ((l.v8 as i64) as f64);
            let _ = sub_1aaf70(&[]);
            l.v8 = ((l.v18 as i64) as f64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 23 } else { 29 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(32);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(48);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v19 = ((l.v8 as i64) as f64);
            let _ = sub_220730(&[0_i64]);
            l.v8 = ((l.v19 as i64) as f64);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 31 } else { 47 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v9 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 33 } else { 45 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.result = (0_i64 as f64);
            return Some(if (0_i64 == 0_i64) { 35 } else { 36 });
        }
        35 => {
            l.result = ((0_i64.wrapping_add(((l.v8 as i64).wrapping_sub(0_i64)))) as f64);
            let _ = (0_i64, (l.result as i64));
            return Some(36);
        }
        36 => {
            let _ = (0_i64, (l.v8 as i64));
            return Some(if (((l.v9 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 37 } else { 40 });
        }
        37 => {
            l.v22 = ((l.result as i64) as f64);
            l.v17 = (sub_220540(&[l.v7]) as i8);
            l.result = ((l.v22 as i64) as f64);
            return Some(if ((l.v17 as i64) == 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = (0_i64, 1_i64);
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xb68380 | source=crates/kr-platform/src/time.rs:72 | blocks=40..61
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b68380_part1(l: &mut LocalsB68380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aaed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 41 } else { 43 });
        }
        41 => {
            l.v21 = ((l.result as i64) as f64);
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            l._ret = ((l.v21 as i64) as f64);
            return None;
        }
        42 => {
            return Some(43);
        }
        43 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v23 = 0_i64;
            l.v24 = ((((((l.v24 as i64) >> 8) << 8) | (((l.v9 as i64) as u8) as i64))) as u64);
            let _ = sub_172770(&[0_i64, 43_i64, l.v23, 0_i64, 0_i64]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v20 = ((l.v8 as i64) as f64);
            l.v12 = (sub_220540(&[l.v7]) as i8);
            l.v8 = ((l.v20 as i64) as f64);
            l.v9 = (((l.v12 as i64) ^ 1_i64) as i8);
            return Some(if (0_i64 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(34);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(46);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if (l.v3 != 2_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_1aaed0(&[(l.a1 as i64), (l.a2 as i64), (l.a3 as i64)]);
            return Some(56);
        }
        56 => {
            l.v13 = (0_i64 as i32);
            l.v14 = 0_i64;
            l.v26 = sub_18308d0(&[1_i64]);
            l.v27 = ((l.v15 as i64) as i32);
            l.v28 = l.v14;
            l.v29 = ((l.v13 as i64) as i32);
            let _ = sub_18307c0(&[l.v23, l.v26, l.v28]);
            l.result = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v23 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            l.v16 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v24 as i64), 0_i64]), 0_i64]) as i128);
            l._ret = (((({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v25 as i64).wrapping_div(_d) } }).wrapping_add(((_mm_unpackhi_pd(&[(l.v16 as i64), (l.v16 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v16 as i64).wrapping_add(0_i64)))))).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            l._ret = ((l.result as i64) as f64);
            return None;
        }
        60 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb68380 | size=846B | source=crates/kr-platform/src/time.rs:72
// attributed_module=kr_platform::time | attr_crate=kr-platform | attr_source=crates/kr-platform/src/time.rs:72 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b68380(mut a1: f64, mut a2: f64, mut a3: f64) -> f64 {
    let mut l = LocalsB68380 {
        a1,
        a2,
        a3,
        result: 0.0_f64,
        v11: 0_i128,
        v12: 0_i8,
        v13: 0_i32,
        v14: 0_i64,
        v15: 0_i32,
        v16: 0_i128,
        v17: 0_i8,
        v18: 0.0_f64,
        v19: 0.0_f64,
        v20: 0.0_f64,
        v21: 0.0_f64,
        v22: 0.0_f64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_i32,
        v3: 0_i64,
        v4: 0_i32,
        v5: 0_i64,
        v6: 0_i32,
        v7: 0_i64,
        v8: 0.0_f64,
        v9: 0_i8,
        _ret: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b68380_part0(&mut l, _pc),
            1 => sub_b68380_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
