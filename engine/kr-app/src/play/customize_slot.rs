// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/customize_slot.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x5e6c70 | size=100B | source=crates/kr-app/src/play/customize_slot.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5e6c70(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v5: bool = false;
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e6d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aa5c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = a1;
    v3 = ((a1.wrapping_add(16_i64)) as u64);
    if ((v3 as i64) >= 9223372036854775807_i64) {
        let _ = sub_172700(&[0_i64]);
    }
    let _ = ((v2.wrapping_add(2_i64)), ((v3 as i64).wrapping_add(1_i64)));
    if ((v2.wrapping_add(6_i64)) != -1_i64) {
        result = sub_aa5c00(&[a2, (v2.wrapping_add(3_i64))]);
        let _ = (((v2.wrapping_add(2_i64)).wrapping_neg()).wrapping_neg());
        v5 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
        if (!((v5 as i64) != 0_i64)) {
            return result;
        }
        return sub_5e6d40(&[v2]);
    }
    result = sub_1314560(&[a2]);
    let _ = (((v2.wrapping_add(2_i64)).wrapping_neg()).wrapping_neg());
    v5 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
    if ((v5 as i64) != 0_i64) {
        return sub_5e6d40(&[v2]);
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0x5e6ce0 | size=83B | source=crates/kr-app/src/play/customize_slot.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5e6ce0(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aa5c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = a1;
    v3 = ((a1.wrapping_add(16_i64)) as u64);
    if ((v3 as i64) >= 9223372036854775807_i64) {
        let _ = sub_172700(&[0_i64]);
    }
    let _ = ((v2.wrapping_add(16_i64)), ((v3 as i64).wrapping_add(1_i64)));
    if ((v2.wrapping_add(24_i64)) == -1_i64) {
        result = sub_1314560(&[a2]);
    } else {
        result = sub_aa5c00(&[a2, (v2.wrapping_add(24_i64))]);
    }
    let _ = (((v2.wrapping_add(16_i64)).wrapping_neg()).wrapping_neg());
    return result;
    0_i64
}

// split-locals | addr=0x846070 | source=crates/kr-app/src/play/customize_slot.rs:43 | blocks=71 | chunks=2
#[allow(dead_code)]
struct Locals846070 {
    a1: i64,
    dest: i64,
    s2: i64,
    src: i128,
    v10: i32,
    v11: i128,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: i64,
    v16: i64,
    v17: f32,
    v18: f32,
    v19: i32,
    v2: i64,
    v20: u64,
    v21: i32,
    v22: f32,
    v23: i64,
    v24: i8,
    v26: i64,
    v27: f64,
    v28: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: f32,
    v34: f32,
    v35: f64,
    v36: i64,
    v37: i64,
    v38: i8,
    v39: f32,
    v4: i64,
    v40: f32,
    v41: f32,
    v42: i8,
    v43: i8,
    v44: i8,
    v46: i128,
    v47: i64,
    v5: i8,
    v6: f32,
    v7: i32,
    v8: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0x846070 | source=crates/kr-app/src/play/customize_slot.rs:43 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846070_part0(l: &mut Locals846070, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8465f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ada800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0652d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = (l.a1.wrapping_add(19272_i64));
            return Some(if ((l.v2 != 0_i64) && (({ let _ = ({ l.v3 = (l.a1.wrapping_add(19264_i64)); (l.v3 as i64) }); ({ let _ = ({ l.v4 = (176_i64.wrapping_mul(l.v2)); (l.v4 as i64) }); ((l.v3.wrapping_add((l.v4.wrapping_sub(8_i64)))) == 18_i64) }) }) && (bcmp(&[(l.v4.wrapping_add((l.v3.wrapping_sub(16_i64)))), 0_i64, 18_i64]) == 0_i64))) { 1 } else { 5 });
        }
        1 => {
            return Some(if ((sub_d0652d(&[(l.a1.wrapping_add(12080_i64)), 0_i64, 27_i64]) & 1_i64) != 0_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_11c2ea0(&[(l.v19 as i64), (l.a1.wrapping_add(12080_i64))]);
            return Some(4);
        }
        3 => {
            l.v19 = (0_i64 as i32);
            return Some(4);
        }
        4 => {
            l.v5 = (1_i64 as i8);
            return Some(6);
        }
        5 => {
            l.v19 = (0_i64 as i32);
            l.v5 = (0_i64 as i8);
            return Some(6);
        }
        6 => {
            return Some(if ((l.a1.wrapping_add(49200_i64)) != 2_i64) { 7 } else { 21 });
        }
        7 => {
            return Some(if (((if ((l.a1.wrapping_add(49740_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) & (l.v5 as i64)) != 0_i64) { 8 } else { 20 });
        }
        8 => {
            l.v6 = ((l.v22 as i64) as f32);
            l.v7 = (0_i64 as i32);
            return Some(if (((if ((l.v22 as i64) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.v19 as i64)) != 0_i64) { 9 } else { 10 });
        }
        9 => {
            l.v7 = ((l.v21 as i64) as i32);
            l.v11 = ((l.v20 as i64) as i128);
            return Some(11);
        }
        10 => {
            l.v6 = (((0.0_f64).to_bits() as i64) as f32);
            l.v11 = (0_i64 as i128);
            return Some(11);
        }
        11 => {
            let _ = _mm_storel_ps(&[(l.a1.wrapping_add(50160_i64)), (l.v11 as i64)]);
            let _ = ((l.a1.wrapping_add(50168_i64)), (l.v7 as i64));
            let _ = ((l.a1.wrapping_add(50172_i64)), (l.v6 as i64));
            let _ = ((l.src as i64), 2_i64);
            l.v26 = 2_i64;
            l.v24 = (2_i64 as i8);
            l.v17 = ((l.v6 as i64) as f32);
            let _ = sub_ada800(&[l.dest, (l.a1.wrapping_add(49200_i64)), (l.src as i64), 0_i64, l.v23, ((0.0_f64).to_bits() as i64)]);
            return Some(if ((l.v17 as i64) > ((0.0_f64).to_bits() as i64)) { 12 } else { 15 });
        }
        12 => {
            l.v18 = (({ let _d = ((360.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v17 as i64).wrapping_div(_d) } }) as f32);
            let _ = ((l.v23.wrapping_add(0_i64)), (l.v18 as i64));
            let _ = ((l.v23.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.src as i64), 0_i64, l.v23]);
            return Some(if ((l.v46 as i64) > 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[((l.v46 as i64).wrapping_add(1_i64))]);
            return Some(14);
        }
        14 => {
            l.v47 = l.v26;
            l.v46 = ((l.src as i64) as i128);
            return Some(15);
        }
        15 => {
            let _ = memcpy(&[(l.src as i64), l.dest, 528_i64]);
            l.v8 = (l.a1.wrapping_add(38432_i64));
            return Some(if ((l.v8.wrapping_add(16_i64)) != 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(18);
        }
        18 => {
            return Some(25);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = ((l.a1.wrapping_add(50160_i64)), 0_i64);
            return Some(21);
        }
        21 => {
            let _ = ((l.src as i64), -1_i64);
            l.v8 = (l.a1.wrapping_add(38432_i64));
            return Some(if ((l.v8.wrapping_add(16_i64)) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(17);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = ((l.v8.wrapping_add(16_i64)), -1_i64);
            l.v9 = (l.v8.wrapping_add(24_i64));
            l.v10 = ((l.src as i64) as i32);
            return Some(if (l.v9 == -1_i64) { 26 } else { 32 });
        }
        26 => {
            return Some(if ((l.src as i64) != -1_i64) { 27 } else { 29 });
        }
        27 => {
            let _ = memcpy(&[l.dest, (l.src as i64), 528_i64]);
            return Some(51);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = ((l.v8.wrapping_add(16_i64)), 0_i64);
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (((l.src as i64) == -1_i64) || (((l.v8.wrapping_add(548_i64)) != (l.v42 as i64)) || (((l.v8.wrapping_add(536_i64)) != (l.v39 as i64)) || (((l.v8.wrapping_add(540_i64)) != (l.v40 as i64)) || (((l.v8.wrapping_add(549_i64)) != (l.v43 as i64)) || (((l.v8.wrapping_add(488_i64)) != (l.v35 as i64)) || (((l.v8.wrapping_add(544_i64)) != (l.v41 as i64)) || (((l.v8.wrapping_add(550_i64)) != (l.v44 as i64)) || ((sub_846590(&[(l.v8.wrapping_add(464_i64)), l.v32]) == 0_i64) || ((sub_8465f0(&[(l.v8.wrapping_add(80_i64)), l.v31]) == 0_i64) || (((l.v8.wrapping_add(480_i64)) != (l.v33 as i64)) || ((l.v8.wrapping_add(484_i64)) != (l.v34 as i64))))))))))))) { 33 } else { 35 });
        }
        33 => {
            return Some(46);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v8.wrapping_add(532_i64)) == 2_i64) { 36 } else { 40 });
        }
        36 => {
            return Some(if ((l.v38 as i64) != 2_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(46);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x846070 | source=crates/kr-app/src/play/customize_slot.rs:43 | blocks=40..71
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846070_part1(l: &mut Locals846070, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8466e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (((l.v38 as i64) == 2_i64) || (sub_8466e0(&[(l.v8.wrapping_add(508_i64)), l.v37]) == 0_i64)) { 41 } else { 43 });
        }
        41 => {
            return Some(46);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if ((l.v9 != (l.v10 as i64)) || (((l.v9 == 0_i64) && ((l.v8.wrapping_add(32_i64)) != ((l.src as i64).wrapping_add(1_i64)))) || ((({ l.v12 = (l.v8.wrapping_add(40_i64)); (l.v12 as i64) }) != l.v26) || ((l.v12 == 0_i64) && ((l.v8.wrapping_add(48_i64)) != (l.v27 as i64)))))) { 45 } else { 53 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = memcpy(&[l.dest, (l.src as i64), 528_i64]);
            return Some(if ((l.v8.wrapping_add(56_i64)) > 0_i64) { 47 } else { 50 });
        }
        47 => {
            let _ = free(&[(l.v8.wrapping_add(64_i64))]);
            l.v16 = ((l.v8.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(48);
        }
        48 => {
            let _ = memcpy(&[(l.v8.wrapping_add(24_i64)), l.dest, 528_i64]);
            let _ = __writefsbyte(&[4294965384_i64, 1_i64]);
            let _ = ((l.v8.wrapping_add(16_i64)), l.v16);
            return None;
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v16 = 0_i64;
            return Some(48);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v13 = l.v28;
            return Some(if ((l.v8.wrapping_add(56_i64)) == -1_i64) { 54 } else { 59 });
        }
        54 => {
            return Some(if ((l.v28 == -1_i64) && (sub_846750(&[(l.v8.wrapping_add(496_i64)), l.v36]) != 0_i64)) { 55 } else { 57 });
        }
        55 => {
            return Some(30);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(46);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if (l.v28 == -1_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(46);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v14 = ((l.v8.wrapping_add(72_i64)) as u64);
            return Some(if ((l.v14 as i64) != l.v30) { 63 } else { 65 });
        }
        63 => {
            return Some(46);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v15 = l.s2;
            return Some(if ((bcmp(&[(l.v8.wrapping_add(64_i64)), l.s2, (l.v14 as i64)]) != 0_i64) || (sub_846750(&[(l.v8.wrapping_add(496_i64)), l.v36]) == 0_i64)) { 66 } else { 68 });
        }
        66 => {
            return Some(46);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.v8.wrapping_add(16_i64)), 0_i64);
            return Some(if (l.v13 > 0_i64) { 69 } else { 70 });
        }
        69 => {
            let _ = free(&[l.v15]);
            return Some(70);
        }
        70 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x846070 | size=1310B | source=crates/kr-app/src/play/customize_slot.rs:43
// attributed_module=kr_app::play::customize_slot | attr_crate=kr-app | attr_source=crates/kr-app/src/play/customize_slot.rs:43 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_846070(mut a1: i64) {
    let mut l = Locals846070 {
        a1,
        dest: 0_i64,
        s2: 0_i64,
        src: 0_i128,
        v10: 0_i32,
        v11: 0_i128,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0.0_f32,
        v18: 0.0_f32,
        v19: 0_i32,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_i32,
        v22: 0.0_f32,
        v23: 0_i64,
        v24: 0_i8,
        v26: 0_i64,
        v27: 0.0_f64,
        v28: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0.0_f32,
        v34: 0.0_f32,
        v35: 0.0_f64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i8,
        v39: 0.0_f32,
        v4: 0_i64,
        v40: 0.0_f32,
        v41: 0.0_f32,
        v42: 0_i8,
        v43: 0_i8,
        v44: 0_i8,
        v46: 0_i128,
        v47: 0_i64,
        v5: 0_i8,
        v6: 0.0_f32,
        v7: 0_i32,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_846070_part0(&mut l, _pc),
            1 => sub_846070_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
