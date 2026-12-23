// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/i18n.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/i18n/en.txt

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xa39240 | source=crates/kr-data/src/i18n.rs:65 | blocks=64 | chunks=2
#[allow(dead_code)]
struct LocalsA39240 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: u64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: f64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: u8,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: u64,
    v5: u64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xa39240 | source=crates/kr-data/src/i18n.rs:65 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a39240_part0(l: &mut LocalsA39240, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (((l.a3 as i64) & -9223372036854775808_i64) != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.a3 as i64)]);
            return Some(2);
        }
        2 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 3 } else { 5 });
        }
        3 => {
            l.v34 = (0_i64 as u64);
            l.v35 = 1_i64;
            l.v16 = (0_i64 as u64);
            l.v14 = 0_i64;
            return Some(62);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v37 = l.a1;
            l.v10 = malloc(&[0_i64]);
            return Some(if (l.v10 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            l.v12 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(47);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v34 = ((l.a3 as i64) as u64);
            l.v35 = l.v10;
            l.v36 = 0_i64;
            return Some(if ((l.a3 as i64) < 3_i64) { 9 } else { 11 });
        }
        9 => {
            l.v17 = (0_i64 as u64);
            l.v14 = 0_i64;
            return Some(54);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v38 = l.a4;
            l.v40 = ((l.a5 as i64) as u64);
            l.v13 = 2_i64;
            l.v14 = 0_i64;
            l.v15 = (0_i64 as u64);
            l.v5 = (0_i64 as u64);
            return Some(12);
        }
        12 => {
            return Some(if ((l.v15 as i64) >= (l.a3 as i64)) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(14);
        }
        14 => {
            l.v22 = (((l.v15 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.a2.wrapping_add((l.v15 as i64))) == 123_i64) { 15 } else { 40 });
        }
        15 => {
            return Some(if ((l.v22 as i64) >= (l.a3 as i64)) { 16 } else { 17 });
        }
        16 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(17);
        }
        17 => {
            l.v23 = (((l.a2.wrapping_add((l.v22 as i64))).wrapping_sub(48_i64)) as u8);
            return Some(if (((l.v23 as i64) < 10_i64) && ((l.a2.wrapping_add(l.v13)) == 125_i64)) { 18 } else { 39 });
        }
        18 => {
            l.v24 = (((l.v15 as i64).wrapping_sub((l.v5 as i64))) as u64);
            return Some(if (((l.v15 as i64) < (l.v5 as i64)) || (((l.v5 as i64) != 0_i64) && ((l.a2.wrapping_add((l.v5 as i64))) <= -65_i64))) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            return Some(if ((l.v24 as i64) > ((l.v34 as i64).wrapping_sub(l.v14))) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_19a930(&[0_i64, 0_i64, (0_i64.wrapping_sub((l.v5 as i64))), 0_i64, 0_i64, 0_i64]);
            l.v10 = l.v35;
            l.v14 = l.v36;
            return Some(26);
        }
        22 => {
            return Some(if ((l.v15 as i64) == (l.v5 as i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(27);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v39 = l.v14;
            l.v25 = (l.v10.wrapping_add(l.v14));
            l.v26 = (l.a2.wrapping_add((l.v5 as i64)));
            l.v27 = (((l.v15 as i64).wrapping_sub((l.v5 as i64))) as u64);
            l.v28 = l.v10;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v10 = l.v28;
            l.v14 = l.v39;
            return Some(27);
        }
        27 => {
            l.v14 = (l.v14 as i64).wrapping_add((l.v24 as i64));
            l.v36 = l.v14;
            return Some(if ((l.v40 as i64) <= (l.v23 as i64)) { 28 } else { 30 });
        }
        28 => {
            return Some(38);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v29 = (16_i64.wrapping_mul((l.v23 as i64)));
            l.v19 = (l.v38.wrapping_add(l.v29));
            l.v30 = ((l.v38.wrapping_add((l.v29.wrapping_add(8_i64)))) as u64);
            return Some(if ((l.v30 as i64) > ((l.v34 as i64).wrapping_sub(l.v14))) { 31 } else { 32 });
        }
        31 => {
            l.v18 = (l.v38.wrapping_add(l.v29));
            let _ = sub_19a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v19 = l.v18;
            l.v10 = l.v35;
            l.v14 = l.v36;
            return Some(36);
        }
        32 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(37);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v20 = l.v14;
            l.v21 = l.v10;
            let _ = memcpy(&[(0_i64.wrapping_add(l.v14)), 0_i64, 0_i64]);
            l.v10 = l.v21;
            l.v14 = l.v20;
            return Some(37);
        }
        37 => {
            l.v14 = (l.v14 as i64).wrapping_add((l.v30 as i64));
            l.v36 = l.v14;
            return Some(38);
        }
        38 => {
            l.v5 = (((l.v15 as i64).wrapping_add(3_i64)) as u64);
            l.v22 = (((l.v15 as i64).wrapping_add(3_i64)) as u64);
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa39240 | source=crates/kr-data/src/i18n.rs:65 | blocks=40..64
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a39240_part1(l: &mut LocalsA39240, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v13 = ((l.v22 as i64).wrapping_add(2_i64));
            l.v15 = ((l.v22 as i64) as u64);
            return Some(if (((l.v22 as i64).wrapping_add(2_i64)) < (l.a3 as i64)) { 12 } else { 41 });
        }
        41 => {
            return Some(if ((l.v5 as i64) != 0_i64) { 42 } else { 52 });
        }
        42 => {
            return Some(if ((l.v5 as i64) < (l.a3 as i64)) { 43 } else { 48 });
        }
        43 => {
            return Some(if ((l.a2.wrapping_add((l.v5 as i64))) > -65_i64) { 44 } else { 46 });
        }
        44 => {
            l.v17 = ((l.v5 as i64) as u64);
            return Some(54);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            l.v17 = ((l.a3 as i64) as u64);
            return Some(if ((l.v5 as i64) != (l.a3 as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(47);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(53);
        }
        52 => {
            l.v17 = (0_i64 as u64);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v16 = (((l.a3 as i64).wrapping_sub((l.v17 as i64))) as u64);
            return Some(if (((l.a3 as i64).wrapping_sub((l.v17 as i64))) > ((l.v34 as i64).wrapping_sub(l.v14))) { 55 } else { 57 });
        }
        55 => {
            let _ = sub_19a930(&[0_i64, 0_i64, (0_i64.wrapping_sub((l.v17 as i64))), 0_i64, 0_i64, 0_i64]);
            l.v10 = l.v35;
            l.v14 = l.v36;
            return Some(56);
        }
        56 => {
            l.v31 = ((l.v17 as i64).wrapping_add(l.a2));
            l.v32 = l.v14;
            let _ = memcpy(&[(0_i64.wrapping_add(l.v14)), 0_i64, (0_i64.wrapping_sub((l.v17 as i64)))]);
            l.v14 = l.v32;
            return Some(61);
        }
        57 => {
            return Some(if ((l.a3 as i64) != (l.v17 as i64)) { 58 } else { 60 });
        }
        58 => {
            return Some(56);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.a1 = l.v37;
            return Some(62);
        }
        62 => {
            l.v36 = (l.v14.wrapping_add((l.v16 as i64)));
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v14.wrapping_add((l.v16 as i64))));
            let _ = (l.a1, (l.v34 as i64));
            l.result = l.v35;
            let _ = ((l.a1.wrapping_add(1_i64)), l.v35);
            l._ret = l.result;
            return None;
        }
        63 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa39240 | size=766B | source=crates/kr-data/src/i18n.rs:65
// attributed_module=kr_data::i18n | attr_crate=kr-data | attr_source=crates/kr-data/src/i18n.rs:64 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a39240(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64) -> i64 {
    let mut l = LocalsA39240 {
        a1,
        a2,
        a3,
        a4,
        a5,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0.0_f64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u8,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_u64,
        v5: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a39240_part0(&mut l, _pc),
            1 => sub_a39240_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
