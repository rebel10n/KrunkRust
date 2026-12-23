// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/canvas.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1307c10 | size=40B | source=crates/kr-ui/src/canvas.rs:898
// attributed_module=kr_ui::canvas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/canvas.rs:898 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1307c10(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a1.wrapping_add(16_i64)) != 0_i64) {
        let _ = sub_1726d0(&[0_i64]);
    }
    let _ = ((a1.wrapping_add(16_i64)), -1_i64);
    return (a1.wrapping_add(32_i64));
    0_i64
}

// split-locals | addr=0x135fc60 | source=crates/kr-ui/src/canvas.rs:898 | blocks=147 | chunks=4
#[allow(dead_code)]
struct Locals135FC60 {
    a1: i64,
    a10: f64,
    a11: f64,
    a12: f64,
    a13: f64,
    a14: f64,
    a15: i64,
    a16: i64,
    a17: f64,
    a18: i64,
    a19: f64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: f64,
    a9: f64,
    ptr: i64,
    ptra: i64,
    src: i64,
    v100: f64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v19: i32,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i8,
    v26: i8,
    v27: i8,
    v28: i64,
    v29: bool,
    v30: i64,
    v31: i64,
    v33: i8,
    v35: i8,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: f64,
    v41: f64,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: i8,
    v46: f64,
    v47: i64,
    v48: f64,
    v49: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: f64,
    v58: f64,
    v59: f64,
    v60: i64,
    v61: i64,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: f64,
    v66: f64,
    v67: f64,
    v68: f64,
    v69: f64,
    v70: f64,
    v71: f64,
    v72: f64,
    v73: f64,
    v74: f64,
    v75: i32,
    v76: i32,
    v77: i32,
    v78: i32,
    v79: i32,
    v80: i32,
    v95: u64,
    v96: i64,
    v97: i128,
    v98: i64,
    v99: i64,
}

// split-helper 1/4 | addr=0x135fc60 | source=crates/kr-ui/src/canvas.rs:898 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135fc60_part0(l: &mut Locals135FC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        0 => {
            l.v19 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.a8 as i64)])]) as i32);
            return Some(if ((l.v19 as i64) != -1_i64) { 1 } else { 146 });
        }
        1 => {
            l.v20 = (((l.v19 as i64) & 16777215_i64) as u64);
            return Some(if ((l.a1.wrapping_add(3088_i64)) > (l.v20 as i64)) { 2 } else { 145 });
        }
        2 => {
            l.v21 = (l.a1.wrapping_add(3080_i64));
            l.v22 = (2184_i64.wrapping_mul((l.v20 as i64)));
            return Some(if ((l.v21.wrapping_add((l.v22.wrapping_add(2170_i64)))) == 1_i64) { 3 } else { 144 });
        }
        3 => {
            l.v23 = (l.v22.wrapping_add(l.v21));
            return Some(if ((l.v23.wrapping_add(2175_i64)) == (((((l.v19 as i64) as u64) >> 8) as u8) as i64)) { 4 } else { 143 });
        }
        4 => {
            l.v24 = (l.v23.wrapping_add(2120_i64));
            return Some(if (l.v24 != 0_i64) { 5 } else { 142 });
        }
        5 => {
            l.v25 = (l.a18 as i8);
            l.v26 = (l.a16 as i8);
            l.v27 = (l.a15 as i8);
            l.v28 = (l.v24.wrapping_add(56_i64));
            return Some(if (l.v28 != 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = BUG(&[]);
            return Some(8);
        }
        8 => {
            l.v30 = (l.v24.wrapping_add(56_i64));
            l.v31 = (l.v23.wrapping_add(2120_i64));
            return Some(if (l.v31 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(79);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(16);
        }
        12 => {
            l.v30 = 0_i64;
            l.v31 = (l.v23.wrapping_add(2120_i64));
            return Some(if (l.v31 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(79);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (l.v31 != 0_i64) { 17 } else { 78 });
        }
        17 => {
            l.ptr = l.v30;
            l.v33 = (l.a2 as i8);
            l.v35 = (l.a3 as i8);
            l.v95 = ((l.v31.wrapping_add(4_i64)) as u64);
            l.v37 = l.a1;
            l.v38 = 0_i64;
            return Some(if (l.v38 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            l.v30 = l.ptr;
            return Some(73);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v38.wrapping_add(16_i64)) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(141);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v42 = (l.a4 as i8);
            let _ = ((l.v38.wrapping_add(16_i64)), -1_i64);
            l.v43 = (l.v38.wrapping_add(32_i64));
            l.v44 = l.a5;
            l.v45 = ((l.v35 as i64) as i8);
            l.v46 = ((((l.v46 as u32) as i64) | (((((l.a9 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if (l.a6 != 0_i64) { 24 } else { 48 });
        }
        24 => {
            l.v47 = l.v38;
            l.v48 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v33 as i64) & 1_i64) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = ((l.v46 as i64), (l.a9 as i64));
            return Some(27);
        }
        26 => {
            l.v46 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(27);
        }
        27 => {
            l.v30 = l.ptr;
            return Some(if (((l.v45 as i64) & 1_i64) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            l.v69 = ((((l.v69 as u32) as i64) | (((((l.a10 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v69 as i64), (l.a10 as i64));
            return Some(30);
        }
        29 => {
            l.v69 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(30);
        }
        30 => {
            return Some(if (((l.v42 as i64) & 1_i64) != 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v70 = ((((l.v70 as u32) as i64) | (((((l.a11 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v70 as i64), (l.a11 as i64));
            return Some(33);
        }
        32 => {
            l.v70 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(33);
        }
        33 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v71 = ((((l.v71 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v71 as i64), (l.a12 as i64));
            return Some(36);
        }
        35 => {
            l.v71 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(36);
        }
        36 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = ((l.v40 as i64), (l.a14 as i64));
            return Some(39);
        }
        38 => {
            l.v40 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(39);
        }
        39 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x135fc60 | source=crates/kr-ui/src/canvas.rs:898 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135fc60_part1(l: &mut Locals135FC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_11252e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1305720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1306c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v41 as i64), (l.a17 as i64));
            return Some(42);
        }
        41 => {
            l.v41 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(42);
        }
        42 => {
            l.v72 = ((((l.v72 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if ((l.a18 & 1_i64) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            l.v48 = ((((l.v48 as u32) as i64) | (((((l.a19 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v48 as i64), (l.a19 as i64));
            return Some(44);
        }
        44 => {
            let _ = ((l.v72 as i64), (l.a13 as i64));
            let _ = sub_1306c80(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (0_i64.wrapping_add(2_i64));
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_11252e0(&[0_i64]);
            return Some(47);
        }
        47 => {
            return Some(72);
        }
        48 => {
            return Some(if (l.a4 != 0_i64) { 49 } else { 58 });
        }
        49 => {
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            l.v68 = ((((l.v68 as u32) as i64) | (((((l.a10 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if (((l.v33 as i64) & 1_i64) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = ((l.v46 as i64), (l.a9 as i64));
            return Some(52);
        }
        51 => {
            l.v46 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(52);
        }
        52 => {
            l.v30 = l.ptr;
            l.v74 = ((l.a12 as i64) as f64);
            l.v73 = ((((l.v73 as u32) as i64) | (((((l.a11 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if (((l.v45 as i64) & 1_i64) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = ((l.v68 as i64), (l.a10 as i64));
            return Some(55);
        }
        54 => {
            l.v68 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(55);
        }
        55 => {
            let _ = ((l.v73 as i64), (l.a11 as i64));
            l.v47 = l.v38;
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 56 } else { 57 });
        }
        56 => {
            l.v67 = ((((l.v67 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v67 as i64), (l.a12 as i64));
            return Some(57);
        }
        57 => {
            return Some(68);
        }
        58 => {
            l.v68 = (((0.0_f64).to_bits() as i64) as f64);
            l.v73 = (((0.0_f64).to_bits() as i64) as f64);
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            l.v74 = ((l.a10 as i64) as f64);
            return Some(if ((l.v37.wrapping_add(64_i64)) > (l.v95 as i64)) { 59 } else { 62 });
        }
        59 => {
            l.v44 = (l.v37.wrapping_add(56_i64));
            return Some(if ((l.v44.wrapping_add(((168_i64.wrapping_mul((l.v95 as i64))).wrapping_add(160_i64)))) == 2_i64) { 60 } else { 61 });
        }
        60 => {
            l.v44 = (l.v44 as i64).wrapping_add((168_i64.wrapping_mul((l.v95 as i64))));
            let _ = ((l.v73 as i64), (l.v44.wrapping_add(144_i64)));
            let _ = ((l.v67 as i64), (l.v44.wrapping_add(148_i64)));
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (((l.v33 as i64) & 1_i64) != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = ((l.v46 as i64), (l.a9 as i64));
            return Some(65);
        }
        64 => {
            l.v46 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(65);
        }
        65 => {
            l.v30 = l.ptr;
            l.v47 = l.v38;
            return Some(if (((l.v45 as i64) & 1_i64) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            l.v68 = ((((l.v68 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v68 as i64), (l.a10 as i64));
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = sub_1305720(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (0_i64.wrapping_add(2_i64));
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(46);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (l.v30 == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return None;
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(136);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if (l.v30 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x135fc60 | source=crates/kr-ui/src/canvas.rs:898 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135fc60_part2(l: &mut Locals135FC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13051f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1360330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return None;
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v49 = ((l.v30.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v49 as i64) >= 9223372036854775807_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_172700(&[0_i64]);
            return Some(84);
        }
        84 => {
            l.v104 = l.a6;
            l.v105 = l.a2;
            let _ = ((l.v30.wrapping_add(2_i64)), ((l.v49 as i64).wrapping_add(1_i64)));
            l.v50 = (l.v30.wrapping_add(42_i64));
            l.v103 = l.a4;
            l.v102 = l.a5;
            l.v106 = l.a3;
            return Some(if (l.v50 != 0_i64) { 85 } else { 94 });
        }
        85 => {
            l.v100 = ((l.a7 as i64) as f64);
            l.v101 = l.a1;
            l.ptra = l.v30;
            l.v96 = (l.v30.wrapping_add(41_i64));
            l.v51 = (208_i64.wrapping_mul(l.v50));
            l.v52 = l.v50;
            l.v53 = malloc(&[(0_i64.wrapping_mul(l.v50))]);
            return Some(if (l.v53 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = sub_1360330(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v54 = l.v53;
            l.v55 = 0_i64;
            l.v99 = l.v52;
            return Some(89);
        }
        89 => {
            return Some(if (l.v51 == l.v55) { 90 } else { 92 });
        }
        90 => {
            return Some(93);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = sub_13051f0(&[0_i64, (0_i64.wrapping_add(l.v55))]);
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v54.wrapping_add(l.v55))]); 0_i64 }), l.src, 0_i64]);
            l.v55 = (l.v55 as i64).wrapping_add(208_i64);
            l.v52 = (l.v52 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v52 != 0_i64) { 89 } else { 93 });
        }
        93 => {
            l.v30 = l.ptra;
            l.v49 = (((l.ptra.wrapping_add(2_i64)).wrapping_sub(1_i64)) as u64);
            l.a1 = l.v101;
            l.v25 = (l.a18 as i8);
            l.v26 = (l.a16 as i8);
            l.v27 = (l.a15 as i8);
            l.a7 = ((l.v100 as i64) as f64);
            l.v50 = l.v99;
            return Some(95);
        }
        94 => {
            l.v54 = 16_i64;
            return Some(95);
        }
        95 => {
            let _ = ((l.v98.wrapping_add(0_i64)), l.v50);
            let _ = ((l.v98.wrapping_add(1_i64)), l.v54);
            let _ = ((l.v98.wrapping_add(2_i64)), l.v50);
            l.v97 = ((l.v30.wrapping_add(484_i64)) as i128);
            let _ = ((l.v98.wrapping_add(3_i64)), (l.v30.wrapping_add(484_i64)));
            let _ = ((l.v30.wrapping_add(2_i64)), (l.v49 as i64));
            l.v56 = sub_1362290(&[l.a1, 0_i64]);
            return Some(if (l.v56 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(135);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v60 = l.v56;
            l.v61 = l.v106;
            return Some(if ((l.v56.wrapping_add(16_i64)) == 0_i64) { 99 } else { 140 });
        }
        99 => {
            let _ = ((l.v56.wrapping_add(16_i64)), -1_i64);
            l.v62 = ((((l.v62 as u32) as i64) | (((((l.a9 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if (l.v104 != 0_i64) { 100 } else { 121 });
        }
        100 => {
            l.v63 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v105 & 1_i64) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = ((l.v62 as i64), (l.a9 as i64));
            return Some(103);
        }
        102 => {
            l.v62 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(103);
        }
        103 => {
            return Some(if ((l.v61 & 1_i64) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v64 = ((((l.v64 as u32) as i64) | (((((l.a10 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v64 as i64), (l.a10 as i64));
            return Some(106);
        }
        105 => {
            l.v64 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(106);
        }
        106 => {
            return Some(if ((l.v103 & 1_i64) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            l.v65 = ((((l.v65 as u32) as i64) | (((((l.a11 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v65 as i64), (l.a11 as i64));
            return Some(109);
        }
        108 => {
            l.v65 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(109);
        }
        109 => {
            return Some(if ((l.v102 & 1_i64) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v66 = ((((l.v66 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v66 as i64), (l.a12 as i64));
            return Some(112);
        }
        111 => {
            l.v66 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(112);
        }
        112 => {
            return Some(if (((l.v27 as i64) & 1_i64) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = ((l.v58 as i64), (l.a14 as i64));
            return Some(115);
        }
        114 => {
            l.v58 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(115);
        }
        115 => {
            return Some(if (((l.v26 as i64) & 1_i64) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            let _ = ((l.v59 as i64), (l.a17 as i64));
            return Some(118);
        }
        117 => {
            l.v59 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(118);
        }
        118 => {
            l.v57 = ((((l.v57 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v57 as i64), (l.a13 as i64));
            return Some(if (((l.v25 as i64) & 1_i64) != 0_i64) { 119 } else { 120 });
        }
        119 => {
            l.v63 = ((((l.v63 as u32) as i64) | (((((l.a19 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v63 as i64), (l.a19 as i64));
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x135fc60 | source=crates/kr-ui/src/canvas.rs:898 | blocks=120..147
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_135fc60_part3(l: &mut Locals135FC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11252e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1363420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(132);
        }
        121 => {
            l.v58 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v105 & 1_i64) != 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = ((l.v57 as i64), (l.a9 as i64));
            return Some(124);
        }
        123 => {
            l.v57 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(124);
        }
        124 => {
            return Some(if ((l.v61 & 1_i64) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            l.v58 = ((((l.v58 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v58 as i64), (l.a10 as i64));
            return Some(126);
        }
        126 => {
            return Some(if (l.v103 != 0_i64) { 127 } else { 130 });
        }
        127 => {
            let _ = ((l.v59 as i64), (l.a11 as i64));
            l.v63 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v102 & 1_i64) != 0_i64) { 128 } else { 129 });
        }
        128 => {
            l.v63 = ((((l.v63 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v63 as i64), (l.a12 as i64));
            return Some(129);
        }
        129 => {
            return Some(131);
        }
        130 => {
            l.v59 = ((l.v97 as i64) as f64);
            let _ = ((l.v63 as i64), (_mm_shuffle_ps(&[(l.v97 as i64), (l.v97 as i64), 85_i64]).wrapping_add(0_i64)));
            return Some(131);
        }
        131 => {
            let _ = ((l.v65 as i64), 3212836864_i64);
            l.v62 = (((0.0_f64).to_bits() as i64) as f64);
            l.v64 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = ((l.v66 as i64), 3212836864_i64);
            return Some(132);
        }
        132 => {
            let _ = ({ let _ = (0_i64.wrapping_add(32_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) }) }) }) }) }) });
            let _ = (0_i64.wrapping_add(2_i64));
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_11252e0(&[0_i64]);
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = sub_1363420(&[0_i64]);
            return Some(136);
        }
        136 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_11252e0(&[0_i64]);
            return Some(138);
        }
        138 => {
            return None;
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x135fc60 | size=1740B | source=crates/kr-ui/src/canvas.rs:898
// attributed_module=kr_ui::canvas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/canvas.rs:898 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_135fc60(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64, mut a12: f64, mut a13: f64, mut a14: f64, mut a15: i64, mut a16: i64, mut a17: f64, mut a18: i64, mut a19: f64) {
    let mut l = Locals135FC60 {
        a1,
        a10,
        a11,
        a12,
        a13,
        a14,
        a15,
        a16,
        a17,
        a18,
        a19,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        ptr: 0_i64,
        ptra: 0_i64,
        src: 0_i64,
        v100: 0.0_f64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v19: 0_i32,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i8,
        v26: 0_i8,
        v27: 0_i8,
        v28: 0_i64,
        v29: false,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i8,
        v35: 0_i8,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i8,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0.0_f64,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0.0_f64,
        v73: 0.0_f64,
        v74: 0.0_f64,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_i32,
        v78: 0_i32,
        v79: 0_i32,
        v80: 0_i32,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i128,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_135fc60_part0(&mut l, _pc),
            1 => sub_135fc60_part1(&mut l, _pc),
            2 => sub_135fc60_part2(&mut l, _pc),
            3 => sub_135fc60_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x1360330 | size=1911B | source=crates/kr-ui/src/canvas.rs:898
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1360330(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i8, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: i64, mut a12: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i32 = 0_i32;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i32 = 0_i32;
    let mut v31: i32 = 0_i32;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i32 = 0_i32;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: f32 = 0.0_f32;
    let mut v39: f32 = 0.0_f32;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f32 = 0.0_f32;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_11252e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11edaf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1305840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1306580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13070f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362ee0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1363040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13630b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    result = sub_1362290(&[a1, 0_i64]);
    if (result != 0_i64) {
        if ((result.wrapping_add(2_i64)) != 0_i64) {
            let _ = sub_1726d0(&[0_i64]);
        }
        let _ = ((result.wrapping_add(2_i64)), -1_i64);
        v19 = (result.wrapping_add(4_i64));
        match a3 {
            4_i64 => { /* unrecovered variant at 0x1360330 */
                if ((a2 == 102_i64) && (((a2.wrapping_add(1_i64)) == 111_i64) && (((a2.wrapping_add(2_i64)) == 110_i64) && ((a2.wrapping_add(3_i64)) == 116_i64)))) {
                    v20 = result;
                    let _ = sub_1307900(&[0_i64, 0_i64, 0_i64]);
                    result = v20;
                }
            }
            6_i64 => { /* unrecovered variant at 0x1360330 */
                v25 = (a2 as i32);
                if ((v25 as i64) == 115_i64) {
                    if (((a2.wrapping_add(1_i64)) == 104_i64) && (((a2.wrapping_add(2_i64)) == 97_i64) && (((a2.wrapping_add(3_i64)) == 100_i64) && (((a2.wrapping_add(4_i64)) == 111_i64) && ((a2.wrapping_add(5_i64)) == 119_i64))))) {
                        v37 = result;
                        let _ = sub_13630b0(&[0_i64, 0_i64, 0_i64]);
                        v38 = (((0.0_f64).to_bits() as i64) as f32);
                        if (((a6 as i64) & 1_i64) != 0_i64) {
                            v39 = ((a8 as i64) as f32);
                        } else {
                            v39 = (((0.0_f64).to_bits() as i64) as f32);
                        }
                        result = v37;
                        if ((a11 & 1_i64) != 0_i64) {
                            v47 = ((a9 as i64) as f32);
                        } else {
                            v47 = (((0.0_f64).to_bits() as i64) as f32);
                        }
                        if ((a12 & 1_i64) != 0_i64) {
                            v38 = ((a10 as i64) as f32);
                        }
                        let _ = ((v37.wrapping_add(12_i64)), (v57 as i64));
                        let _ = ((v37.wrapping_add(71_i64)), (v39 as i64));
                        let _ = ((v37.wrapping_add(72_i64)), (v47 as i64));
                        let _ = ((v37.wrapping_add(73_i64)), (v38 as i64));
                    }
                } else {
                    if (((v25 as i64) == 102_i64) && (((a2.wrapping_add(1_i64)) == 105_i64) && (((a2.wrapping_add(2_i64)) == 108_i64) && (((a2.wrapping_add(3_i64)) == 116_i64) && (((a2.wrapping_add(4_i64)) == 101_i64) && ((a2.wrapping_add(5_i64)) == 114_i64)))))) {
                        v26 = result;
                        let _ = sub_1305840(&[0_i64, 0_i64, 0_i64]);
                        result = v26;
                    }
                }
            }
            7_i64 => { /* unrecovered variant at 0x1360330 */
                if ((a2 == 108_i64) && (((a2.wrapping_add(1_i64)) == 105_i64) && (((a2.wrapping_add(2_i64)) == 110_i64) && (((a2.wrapping_add(3_i64)) == 101_i64) && (((a2.wrapping_add(4_i64)) == 67_i64) && (((a2.wrapping_add(5_i64)) == 97_i64) && ((a2.wrapping_add(6_i64)) == 112_i64))))))) {
                    v29 = result;
                    let _ = sub_1363040(&[0_i64, 0_i64, 0_i64]);
                    result = v29;
                }
            }
            8_i64 => { /* unrecovered variant at 0x1360330 */
                v30 = (a2 as i32);
                if ((v30 as i64) == 108_i64) {
                    if (((a2.wrapping_add(1_i64)) == 105_i64) && (((a2.wrapping_add(2_i64)) == 110_i64) && (((a2.wrapping_add(3_i64)) == 101_i64) && (((a2.wrapping_add(4_i64)) == 74_i64) && (((a2.wrapping_add(5_i64)) == 111_i64) && (((a2.wrapping_add(6_i64)) == 105_i64) && ((a2.wrapping_add(7_i64)) == 110_i64))))))) {
                        v40 = result;
                        let _ = sub_1362f00(&[0_i64, 0_i64, 0_i64]);
                        result = v40;
                    }
                } else {
                    if (((v30 as i64) == 102_i64) && (((a2.wrapping_add(1_i64)) == 105_i64) && (((a2.wrapping_add(2_i64)) == 108_i64) && ((a2.wrapping_add(3_i64)) == 108_i64)))) {
                        v31 = ((a2.wrapping_add(4_i64)) as i32);
                        if ((v31 as i64) == 84_i64) {
                            if (((a2.wrapping_add(5_i64)) == 101_i64) && (((a2.wrapping_add(6_i64)) == 120_i64) && ((a2.wrapping_add(7_i64)) == 116_i64))) {
                                v42 = result;
                                v43 = (((0.0_f64).to_bits() as i64) as f64);
                                if (((a6 as i64) & 1_i64) != 0_i64) {
                                    v44 = ((((v44 as u32) as i64) | (((((a8 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
                                    let _ = ((v44 as i64), (a8 as i64));
                                } else {
                                    v44 = (((0.0_f64).to_bits() as i64) as f64);
                                }
                                if ((a11 & 1_i64) != 0_i64) {
                                    v43 = ((((v43 as u32) as i64) | (((((a9 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
                                    let _ = ((v43 as i64), (a9 as i64));
                                }
                                if (a12 == 1_i64) {
                                    v17 = ((a10 as i64) as f64);
                                    let _ = ((v18 as i64), (a10 as i64));
                                    v49 = a4;
                                    v50 = a5;
                                    v51 = 1_i64;
                                } else {
                                    v49 = a4;
                                    v50 = a5;
                                    v51 = 0_i64;
                                }
                                let _ = sub_11edaf0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                                result = v42;
                            }
                        } else {
                            if (((v31 as i64) == 71_i64) && (((a2.wrapping_add(5_i64)) == 114_i64) && (((a2.wrapping_add(6_i64)) == 97_i64) && ((a2.wrapping_add(7_i64)) == 100_i64)))) {
                                v32 = result;
                                let _ = sub_1362520(&[0_i64, 0_i64, 0_i64]);
                                let _ = sub_1362ee0(&[(0_i64.wrapping_add(4_i64))]);
                                result = v32;
                                v33 = ((v57 as i64) as i128);
                                v34 = ((v58 as i64) as i128);
                                let _ = ((v32.wrapping_add(6_i64)), (v59 as i64));
                                let _ = ((v32.wrapping_add(5_i64)), (v34 as i64));
                                let _ = ((v32.wrapping_add(4_i64)), (v33 as i64));
                            }
                        }
                    }
                }
            }
            9_i64 => { /* unrecovered variant at 0x1360330 */
                v35 = (a2 as i32);
                if ((v35 as i64) == 102_i64) {
                    if (((a2.wrapping_add(1_i64)) == 105_i64) && (((a2.wrapping_add(2_i64)) == 108_i64) && (((a2.wrapping_add(3_i64)) == 108_i64) && (((a2.wrapping_add(4_i64)) == 83_i64) && (((a2.wrapping_add(5_i64)) == 116_i64) && (((a2.wrapping_add(6_i64)) == 121_i64) && (((a2.wrapping_add(7_i64)) == 108_i64) && ((a2.wrapping_add(8_i64)) == 101_i64)))))))) {
                        v41 = result;
                        let _ = sub_1306580(&[0_i64, 0_i64, 0_i64]);
                        result = v41;
                    }
                } else {
                    if (((v35 as i64) == 116_i64) && (((a2.wrapping_add(1_i64)) == 101_i64) && (((a2.wrapping_add(2_i64)) == 120_i64) && (((a2.wrapping_add(3_i64)) == 116_i64) && (((a2.wrapping_add(4_i64)) == 65_i64) && (((a2.wrapping_add(5_i64)) == 108_i64) && (((a2.wrapping_add(6_i64)) == 105_i64) && (((a2.wrapping_add(7_i64)) == 103_i64) && ((a2.wrapping_add(8_i64)) == 110_i64))))))))) {
                        v36 = result;
                        let _ = sub_1362470(&[0_i64, 0_i64, 0_i64]);
                        result = v36;
                    }
                }
            }
            10_i64 => { /* unrecovered variant at 0x1360330 */
                if ((a2 == 115_i64) && (((a2.wrapping_add(1_i64)) == 116_i64) && (((a2.wrapping_add(2_i64)) == 114_i64) && (((a2.wrapping_add(3_i64)) == 111_i64) && (((a2.wrapping_add(4_i64)) == 107_i64) && ((a2.wrapping_add(5_i64)) == 101_i64)))))) {
                    v21 = ((a2.wrapping_add(6_i64)) as i32);
                    if ((v21 as i64) == 84_i64) {
                        if (((a2.wrapping_add(7_i64)) == 101_i64) && (((a2.wrapping_add(8_i64)) == 120_i64) && ((a2.wrapping_add(9_i64)) == 116_i64))) {
                            v45 = (((0.0_f64).to_bits() as i64) as f64);
                            if (((a6 as i64) & 1_i64) != 0_i64) {
                                v46 = ((((v46 as u32) as i64) | (((((a8 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
                                let _ = ((v46 as i64), (a8 as i64));
                            } else {
                                v46 = (((0.0_f64).to_bits() as i64) as f64);
                            }
                            if ((a11 & 1_i64) != 0_i64) {
                                v45 = ((((v45 as u32) as i64) | (((((a9 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
                                let _ = ((v45 as i64), (a9 as i64));
                            }
                            v52 = result;
                            let _ = sub_11edaf0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [(result.wrapping_add(69_i64))]); 0_i64 }), 0_i64]);
                            result = v52;
                        }
                    } else {
                        if (((v21 as i64) == 71_i64) && (((a2.wrapping_add(7_i64)) == 114_i64) && (((a2.wrapping_add(8_i64)) == 97_i64) && ((a2.wrapping_add(9_i64)) == 100_i64)))) {
                            v22 = result;
                            let _ = sub_1362520(&[0_i64, 0_i64, 0_i64]);
                            let _ = sub_1362ee0(&[(0_i64.wrapping_add(7_i64))]);
                            result = v22;
                            v23 = ((v57 as i64) as i128);
                            v24 = ((v58 as i64) as i128);
                            let _ = ((v22.wrapping_add(9_i64)), (v59 as i64));
                            let _ = ((v22.wrapping_add(8_i64)), (v24 as i64));
                            let _ = ((v22.wrapping_add(7_i64)), (v23 as i64));
                        }
                    }
                }
            }
            11_i64 => { /* unrecovered variant at 0x1360330 */
                if ((a2 == 115_i64) && (((a2.wrapping_add(1_i64)) == 116_i64) && (((a2.wrapping_add(2_i64)) == 114_i64) && (((a2.wrapping_add(3_i64)) == 111_i64) && (((a2.wrapping_add(4_i64)) == 107_i64) && (((a2.wrapping_add(5_i64)) == 101_i64) && (((a2.wrapping_add(6_i64)) == 83_i64) && (((a2.wrapping_add(7_i64)) == 116_i64) && (((a2.wrapping_add(8_i64)) == 121_i64) && (((a2.wrapping_add(9_i64)) == 108_i64) && ((a2.wrapping_add(10_i64)) == 101_i64))))))))))) {
                    v27 = result;
                    let _ = sub_13070f0(&[0_i64, 0_i64, 0_i64]);
                    result = v27;
                }
            }
            12_i64 => { /* unrecovered variant at 0x1360330 */
                if ((a2 == 116_i64) && (((a2.wrapping_add(1_i64)) == 101_i64) && (((a2.wrapping_add(2_i64)) == 120_i64) && (((a2.wrapping_add(3_i64)) == 116_i64) && (((a2.wrapping_add(4_i64)) == 66_i64) && (((a2.wrapping_add(5_i64)) == 97_i64) && (((a2.wrapping_add(6_i64)) == 115_i64) && (((a2.wrapping_add(7_i64)) == 101_i64) && (((a2.wrapping_add(8_i64)) == 108_i64) && (((a2.wrapping_add(9_i64)) == 105_i64) && (((a2.wrapping_add(10_i64)) == 110_i64) && ((a2.wrapping_add(11_i64)) == 101_i64)))))))))))) {
                    v28 = result;
                    let _ = sub_1362f60(&[0_i64, 0_i64, 0_i64]);
                    result = v28;
                }
            }
            _ => { /* unrecovered default arm at 0x1360330 */
            }
            _ => { /* unrecovered default arm at 0x1360330 */ }
        }
        let _ = (0_i64.wrapping_add(2_i64));
        if (0_i64 == 1_i64) {
            return sub_11252e0(&[0_i64]);
        }
    }
    return result;
    0_i64
}

// split-locals | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=402 | chunks=11
#[allow(dead_code)]
struct Locals1360AB0 {
    a1: i64,
    a10: i128,
    a11: i128,
    a12: f64,
    a13: f64,
    a14: f64,
    a15: i64,
    a16: i64,
    a17: i64,
    a18: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    a5: i64,
    a6: u32,
    a7: f64,
    a8: i128,
    a9: i128,
    v100: i64,
    v101: f64,
    v102: f64,
    v103: i64,
    v104: f64,
    v105: f64,
    v106: i64,
    v107: i64,
    v108: f64,
    v109: f64,
    v110: i64,
    v111: i64,
    v112: f64,
    v113: f64,
    v114: f64,
    v115: f64,
    v116: f64,
    v117: i64,
    v118: f64,
    v119: f64,
    v120: i64,
    v121: f32,
    v122: f64,
    v123: f64,
    v124: i128,
    v125: f64,
    v126: f64,
    v127: f64,
    v128: f64,
    v129: f64,
    v130: f64,
    v131: f64,
    v132: f64,
    v133: i128,
    v134: f64,
    v135: f64,
    v136: f64,
    v137: f64,
    v138: f64,
    v139: f64,
    v149: i64,
    v21: i32,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: f64,
    v34: f64,
    v35: i32,
    v36: i64,
    v37: f64,
    v38: f64,
    v39: i32,
    v40: i64,
    v41: i64,
    v42: f64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: i32,
    v47: i32,
    v48: f64,
    v49: f64,
    v50: f64,
    v51: f64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i128,
    v57: i128,
    v58: f32,
    v59: f32,
    v60: i32,
    v61: i64,
    v62: i64,
    v63: f64,
    v64: f64,
    v65: i128,
    v66: i64,
    v67: f64,
    v68: f64,
    v69: i64,
    v70: f64,
    v71: f32,
    v72: i64,
    v73: i64,
    v74: f64,
    v75: f64,
    v76: f64,
    v77: f64,
    v78: f64,
    v79: i64,
    v80: i64,
    v81: i32,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: bool,
    v86: i64,
    v87: f64,
    v88: f64,
    v89: i32,
    v90: i64,
    v91: f64,
    v92: f64,
    v93: i64,
    v94: f64,
    v95: f64,
    v96: i64,
    v97: f64,
    v98: i64,
    v99: f64,
}

// split-helper 1/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part0(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1128bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13072f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1362290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a3 != 4_i64) || ((l.a2 != 1702521203_i64) || ((({ l.v21 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.a7 as i64)])]) as i32); (l.v21 as i64) }) != -1_i64) && (({ let _ = ({ l.v22 = (((l.v21 as i64) & 16777215_i64) as u64); (l.v22 as i64) }); ((l.a1.wrapping_add(3088_i64)) > (l.v22 as i64)) }) && (({ let _ = ({ l.v23 = (l.a1.wrapping_add(3080_i64)); (l.v23 as i64) }); ({ let _ = ({ l.v24 = (2184_i64.wrapping_mul((l.v22 as i64))); (l.v24 as i64) }); ((l.v23.wrapping_add((l.v24.wrapping_add(2170_i64)))) == 1_i64) }) }) && (((({ l.v25 = (l.v24.wrapping_add(l.v23)); (l.v25 as i64) }).wrapping_add(2175_i64)) == (((((l.v21 as i64) as u64) >> 8) as u8) as i64)) && ((({ l.v26 = (l.v25.wrapping_add(2120_i64)); (l.v26 as i64) }) != 0_i64) && ((l.v26.wrapping_add(56_i64)) != 0_i64)))))))) { 1 } else { 401 });
        }
        1 => {
            l.v27 = sub_1362290(&[l.a1, 0_i64]);
            return Some(if (l.v27 != 0_i64) { 2 } else { 400 });
        }
        2 => {
            return Some(if ((l.v27.wrapping_add(16_i64)) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(4);
        }
        4 => {
            l.v31 = l.v27;
            let _ = ((l.v27.wrapping_add(16_i64)), -1_i64);
            l.v32 = (l.v27.wrapping_add(32_i64));
            return Some(match l.a3 {
                3_i64 => 6, /* unrecovered variant at 0x1360ab0 */
                4_i64 => 25, /* unrecovered variant at 0x1360ab0 */
                5_i64 => 63, /* unrecovered variant at 0x1360ab0 */
                6_i64 => 72, /* unrecovered variant at 0x1360ab0 */
                7_i64 => 107, /* unrecovered variant at 0x1360ab0 */
                8_i64 => 136, /* unrecovered variant at 0x1360ab0 */
                9_i64 => 151, /* unrecovered variant at 0x1360ab0 */
                10_i64 => 255, /* unrecovered variant at 0x1360ab0 */
                11_i64 => 296, /* unrecovered variant at 0x1360ab0 */
                12_i64 => 313, /* unrecovered variant at 0x1360ab0 */
                13_i64 => 330, /* unrecovered variant at 0x1360ab0 */
                14_i64 => 358, /* unrecovered variant at 0x1360ab0 */
                16_i64 => 379, /* unrecovered variant at 0x1360ab0 */
                _ => 394, /* unrecovered default arm at 0x1360ab0 */
            });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((l.a2 == 97_i64) && (((l.a2.wrapping_add(1_i64)) == 114_i64) && ((l.a2.wrapping_add(2_i64)) == 99_i64))) { 7 } else { 23 });
        }
        7 => {
            l.v33 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 8 } else { 9 });
        }
        8 => {
            l.v34 = ((((l.v34 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v34 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(10);
        }
        9 => {
            l.v34 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(10);
        }
        10 => {
            l.v53 = l.a15;
            l.v28 = l.a5;
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v94 = ((((l.v94 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v94 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(13);
        }
        12 => {
            l.v94 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(13);
        }
        13 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            l.v95 = ((((l.v95 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v95 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            let _ = ((l.v95 as i64), fmaxf(&[(l.v95 as i64), ((0.0_f64).to_bits() as i64)]));
            return Some(16);
        }
        15 => {
            l.v95 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(16);
        }
        16 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = ((l.v30 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(19);
        }
        18 => {
            l.v30 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(19);
        }
        19 => {
            l.v54 = l.v31;
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            l.v33 = ((((l.v33 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v33 as i64), (l.a12 as i64));
            return Some(21);
        }
        21 => {
            l.v53 = (((((l.v53 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v28 = (((((l.v28 as i64) >> 8) << 8) | (((l.a17 & (if ((l.a13 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v96 = l.v28;
            l.v97 = (((0.0_f64).to_bits() as i64) as f64);
            l.v98 = l.v32;
            l.v99 = ((l.v95 as i64) as f64);
            return Some(292);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(396);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(match l.a2 {
                0_i64 => 27, /* unrecovered variant at 0x1360ab0 */
                _ => 59, /* unrecovered default arm at 0x1360ab0 */
            });
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 108_i64) && (((l.a2.wrapping_add(2_i64)) == 105_i64) && ((l.a2.wrapping_add(3_i64)) == 112_i64))) { 28 } else { 29 });
        }
        28 => {
            l.v52 = l.v31;
            let _ = sub_13072f0(&[0_i64]);
            l.v31 = l.v52;
            return Some(29);
        }
        29 => {
            return Some(61);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 108_i64) && ((l.a2.wrapping_add(3_i64)) == 108_i64))) { 32 } else { 33 });
        }
        32 => {
            l.v80 = l.v31;
            let _ = sub_1128bc0(&[0_i64]);
            l.v31 = l.v80;
            return Some(33);
        }
        33 => {
            return Some(61);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 101_i64) && (((l.a2.wrapping_add(2_i64)) == 99_i64) && ((l.a2.wrapping_add(3_i64)) == 116_i64))) { 36 } else { 48 });
        }
        36 => {
            l.v75 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 37 } else { 38 });
        }
        37 => {
            l.v76 = ((((l.v76 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v76 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(39);
        }
        38 => {
            l.v76 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(39);
        }
        39 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part1(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1125fb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_112c640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v104 = ((((l.v104 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v104 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(42);
        }
        41 => {
            l.v104 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(42);
        }
        42 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            l.v105 = ((((l.v105 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v105 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(45);
        }
        44 => {
            l.v105 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(45);
        }
        45 => {
            l.v106 = l.v31;
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 46 } else { 47 });
        }
        46 => {
            l.v75 = ((((l.v75 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v75 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(47);
        }
        47 => {
            let _ = sub_112c640(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v106;
            return Some(48);
        }
        48 => {
            return Some(61);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v81 = ((l.a2.wrapping_add(1_i64)) as i32);
            return Some(if ((l.v81 as i64) == 97_i64) { 51 } else { 54 });
        }
        51 => {
            return Some(if (((l.a2.wrapping_add(2_i64)) == 118_i64) && ((l.a2.wrapping_add(3_i64)) == 101_i64)) { 52 } else { 53 });
        }
        52 => {
            l.v93 = l.v31;
            let _ = sub_1125fb0(&[0_i64]);
            l.v31 = l.v93;
            return Some(53);
        }
        53 => {
            return Some(57);
        }
        54 => {
            return Some(if (((l.v81 as i64) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 122_i64) && ((l.a2.wrapping_add(3_i64)) == 101_i64))) { 55 } else { 56 });
        }
        55 => {
            let _ = _mm_storel_ps(&[(l.v31.wrapping_add(484_i64)), _mm_and_ps(&[_mm_max_ps(&[_mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.a8 as i64), (l.a9 as i64)])]), 0_i64]), _mm_srai_epi32(&[_mm_slli_epi32(&[_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.a4 as i64)]), _mm_cvtsi32_si128(&[l.a5])]), 31_i64]), 31_i64])])]);
            l.v82 = l.v31;
            let _ = sub_1307460(&[0_i64]);
            l.v31 = l.v82;
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(61);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(397);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(396);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.a2 == 115_i64) && (((l.a2.wrapping_add(1_i64)) == 99_i64) && (((l.a2.wrapping_add(2_i64)) == 97_i64) && (((l.a2.wrapping_add(3_i64)) == 108_i64) && ((l.a2.wrapping_add(4_i64)) == 101_i64))))) { 64 } else { 70 });
        }
        64 => {
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v51 = ((((l.v51 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v51 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(67);
        }
        66 => {
            l.v51 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(67);
        }
        67 => {
            l.v103 = l.v31;
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v50 = ((((l.v50 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v50 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(69);
        }
        69 => {
            let _ = sub_1307820(&[0_i64, 0_i64, 0_i64]);
            l.v31 = l.v103;
            return Some(70);
        }
        70 => {
            return Some(396);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(match l.a2 {
                0_i64 => 74, /* unrecovered variant at 0x1360ab0 */
                _ => 103, /* unrecovered default arm at 0x1360ab0 */
            });
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 110_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 84_i64) && ((l.a2.wrapping_add(5_i64)) == 111_i64))))) { 75 } else { 81 });
        }
        75 => {
            l.v48 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 76 } else { 77 });
        }
        76 => {
            l.v49 = ((((l.v49 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v49 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(78);
        }
        77 => {
            l.v49 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(78);
        }
        78 => {
            l.v110 = l.v31;
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 79 } else { 80 });
        }
        79 => {
            l.v48 = ((((l.v48 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v48 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part2(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1128e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_112a870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_112a8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_112a8f0(&[0_i64, 0_i64, 0_i64]);
            l.v31 = l.v110;
            return Some(81);
        }
        81 => {
            return Some(105);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 111_i64) && (((l.a2.wrapping_add(2_i64)) == 118_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 84_i64) && ((l.a2.wrapping_add(5_i64)) == 111_i64))))) { 84 } else { 90 });
        }
        84 => {
            l.v77 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            l.v78 = ((((l.v78 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v78 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(87);
        }
        86 => {
            l.v78 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(87);
        }
        87 => {
            l.v111 = l.v31;
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 88 } else { 89 });
        }
        88 => {
            l.v77 = ((((l.v77 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v77 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(89);
        }
        89 => {
            let _ = sub_112a870(&[0_i64, 0_i64, 0_i64]);
            l.v31 = l.v111;
            return Some(90);
        }
        90 => {
            return Some(105);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 111_i64) && (((l.a2.wrapping_add(2_i64)) == 116_i64) && (((l.a2.wrapping_add(3_i64)) == 97_i64) && (((l.a2.wrapping_add(4_i64)) == 116_i64) && ((l.a2.wrapping_add(5_i64)) == 101_i64))))) { 93 } else { 97 });
        }
        93 => {
            l.v73 = l.v31;
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            l.v74 = ((((l.v74 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v74 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(96);
        }
        95 => {
            l.v74 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(96);
        }
        96 => {
            let _ = sub_1307870(&[0_i64, 0_i64]);
            l.v31 = l.v73;
            return Some(97);
        }
        97 => {
            return Some(105);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 116_i64) && (((l.a2.wrapping_add(2_i64)) == 114_i64) && (((l.a2.wrapping_add(3_i64)) == 111_i64) && (((l.a2.wrapping_add(4_i64)) == 107_i64) && ((l.a2.wrapping_add(5_i64)) == 101_i64))))) { 100 } else { 101 });
        }
        100 => {
            l.v79 = l.v31;
            let _ = sub_1128e00(&[0_i64]);
            l.v31 = l.v79;
            return Some(101);
        }
        101 => {
            return Some(105);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(397);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(396);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v39 = (l.a2 as i32);
            return Some(if ((l.v39 as i64) == 101_i64) { 108 } else { 131 });
        }
        108 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 108_i64) && (((l.a2.wrapping_add(2_i64)) == 108_i64) && (((l.a2.wrapping_add(3_i64)) == 105_i64) && (((l.a2.wrapping_add(4_i64)) == 112_i64) && (((l.a2.wrapping_add(5_i64)) == 115_i64) && ((l.a2.wrapping_add(6_i64)) == 101_i64)))))) { 109 } else { 130 });
        }
        109 => {
            l.v63 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v64 = ((((l.v64 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v64 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(112);
        }
        111 => {
            l.v64 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(112);
        }
        112 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            l.v112 = ((((l.v112 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v112 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(115);
        }
        114 => {
            l.v112 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(115);
        }
        115 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v113 = ((((l.v113 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v113 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            let _ = ((l.v113 as i64), fmaxf(&[(l.v113 as i64), ((0.0_f64).to_bits() as i64)]));
            return Some(118);
        }
        117 => {
            l.v113 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(118);
        }
        118 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 119 } else { 120 });
        }
        119 => {
            l.v114 = ((((l.v114 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v114 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            let _ = ((l.v114 as i64), fmaxf(&[(l.v114 as i64), ((0.0_f64).to_bits() as i64)]));
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part3(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1127620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_112ce80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v114 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(121);
        }
        121 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 122 } else { 123 });
        }
        122 => {
            l.v115 = ((((l.v115 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v115 as i64), (l.a12 as i64));
            return Some(124);
        }
        123 => {
            l.v115 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(124);
        }
        124 => {
            return Some(if ((l.a17 & 1_i64) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            l.v116 = ((((l.v116 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v116 as i64), (l.a13 as i64));
            return Some(127);
        }
        126 => {
            l.v116 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(127);
        }
        127 => {
            l.v117 = l.v31;
            return Some(if ((l.a18 & 1_i64) != 0_i64) { 128 } else { 129 });
        }
        128 => {
            l.v63 = ((((l.v63 as u32) as i64) | (((((l.a14 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v63 as i64), (l.a14 as i64));
            return Some(129);
        }
        129 => {
            let _ = sub_112ce80(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v117;
            return Some(130);
        }
        130 => {
            return Some(134);
        }
        131 => {
            return Some(if (((l.v39 as i64) == 114_i64) && (((l.a2.wrapping_add(1_i64)) == 101_i64) && (((l.a2.wrapping_add(2_i64)) == 115_i64) && (((l.a2.wrapping_add(3_i64)) == 116_i64) && (((l.a2.wrapping_add(4_i64)) == 111_i64) && (((l.a2.wrapping_add(5_i64)) == 114_i64) && ((l.a2.wrapping_add(6_i64)) == 101_i64))))))) { 132 } else { 133 });
        }
        132 => {
            l.v40 = l.v31;
            let _ = sub_1127620(&[0_i64]);
            l.v31 = l.v40;
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(396);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if ((l.a2 == 102_i64) && (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 108_i64) && (((l.a2.wrapping_add(3_i64)) == 108_i64) && (((l.a2.wrapping_add(4_i64)) == 82_i64) && (((l.a2.wrapping_add(5_i64)) == 101_i64) && (((l.a2.wrapping_add(6_i64)) == 99_i64) && ((l.a2.wrapping_add(7_i64)) == 116_i64)))))))) { 137 } else { 149 });
        }
        137 => {
            l.v44 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 138 } else { 139 });
        }
        138 => {
            l.v45 = ((((l.v45 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v45 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(140);
        }
        139 => {
            l.v45 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(140);
        }
        140 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            l.v118 = ((((l.v118 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v118 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(143);
        }
        142 => {
            l.v118 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(143);
        }
        143 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            l.v119 = ((((l.v119 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v119 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(146);
        }
        145 => {
            l.v119 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(146);
        }
        146 => {
            l.v120 = l.v31;
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            l.v44 = ((((l.v44 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v44 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(148);
        }
        148 => {
            let _ = sub_1307980(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v120;
            return Some(149);
        }
        149 => {
            return Some(396);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(match l.a2 {
                0_i64 => 153, /* unrecovered variant at 0x1360ab0 */
                _ => 251, /* unrecovered default arm at 0x1360ab0 */
            });
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 101_i64) && (((l.a2.wrapping_add(2_i64)) == 103_i64) && (((l.a2.wrapping_add(3_i64)) == 105_i64) && (((l.a2.wrapping_add(4_i64)) == 110_i64) && (((l.a2.wrapping_add(5_i64)) == 80_i64) && (((l.a2.wrapping_add(6_i64)) == 97_i64) && (((l.a2.wrapping_add(7_i64)) == 116_i64) && ((l.a2.wrapping_add(8_i64)) == 104_i64)))))))) { 154 } else { 155 });
        }
        154 => {
            let _ = ((l.v31.wrapping_add(51_i64)), 0_i64);
            return Some(155);
        }
        155 => {
            return Some(253);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if ((l.a2.wrapping_add(1_i64)) == 108_i64) { 158 } else { 177 });
        }
        158 => {
            l.v83 = ((l.a2.wrapping_add(2_i64)) as i32);
            return Some(if ((l.v83 as i64) == 101_i64) { 159 } else { 173 });
        }
        159 => {
            return Some(if (((l.a2.wrapping_add(3_i64)) == 97_i64) && (((l.a2.wrapping_add(4_i64)) == 114_i64) && (((l.a2.wrapping_add(5_i64)) == 82_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 99_i64) && ((l.a2.wrapping_add(8_i64)) == 116_i64)))))) { 160 } else { 172 });
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part4(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_112c5e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1304930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v100 = l.v31;
            l.v101 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 161 } else { 162 });
        }
        161 => {
            l.v102 = ((((l.v102 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v102 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(163);
        }
        162 => {
            l.v102 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(163);
        }
        163 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 164 } else { 165 });
        }
        164 => {
            l.v125 = ((((l.v125 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v125 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(166);
        }
        165 => {
            l.v125 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(166);
        }
        166 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 167 } else { 168 });
        }
        167 => {
            l.v126 = ((((l.v126 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v126 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(169);
        }
        168 => {
            l.v126 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(169);
        }
        169 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v101 = ((((l.v101 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v101 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(171);
        }
        171 => {
            let _ = sub_1304930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v100;
            return Some(172);
        }
        172 => {
            return Some(176);
        }
        173 => {
            return Some(if (((l.v83 as i64) == 111_i64) && (((l.a2.wrapping_add(3_i64)) == 115_i64) && (((l.a2.wrapping_add(4_i64)) == 101_i64) && (((l.a2.wrapping_add(5_i64)) == 80_i64) && (((l.a2.wrapping_add(6_i64)) == 97_i64) && (((l.a2.wrapping_add(7_i64)) == 116_i64) && ((l.a2.wrapping_add(8_i64)) == 104_i64))))))) { 174 } else { 175 });
        }
        174 => {
            l.v84 = l.v31;
            let _ = sub_112c5e0(&[0_i64]);
            l.v31 = l.v84;
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(253);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 110_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 87_i64) && (((l.a2.wrapping_add(5_i64)) == 105_i64) && (((l.a2.wrapping_add(6_i64)) == 100_i64) && (((l.a2.wrapping_add(7_i64)) == 116_i64) && ((l.a2.wrapping_add(8_i64)) == 104_i64)))))))) { 180 } else { 184 });
        }
        180 => {
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 181 } else { 182 });
        }
        181 => {
            l.v121 = (((l.a8 as i64).wrapping_add(0_i64)) as f32);
            let _ = ((l.v31.wrapping_add(69_i64)), (l.v121 as i64));
            return Some(183);
        }
        182 => {
            let _ = ((l.v31.wrapping_add(69_i64)), 0_i64);
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(253);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 111_i64) && (((l.a2.wrapping_add(2_i64)) == 117_i64) && (((l.a2.wrapping_add(3_i64)) == 110_i64) && (((l.a2.wrapping_add(4_i64)) == 100_i64) && (((l.a2.wrapping_add(5_i64)) == 82_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 99_i64) && ((l.a2.wrapping_add(8_i64)) == 116_i64)))))))) { 187 } else { 216 });
        }
        187 => {
            l.v85 = ((if (((l.v31.wrapping_add(464_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v86 = l.v31;
            let _ = ((l.v31.wrapping_add(116_i64)), 0_i64);
            return Some(if ((l.v85 as i64) != 0_i64) { 188 } else { 203 });
        }
        188 => {
            l.v124 = (0_i64 as i128);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            l.v88 = ((((l.v88 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v88 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(191);
        }
        190 => {
            l.v88 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(191);
        }
        191 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 192 } else { 193 });
        }
        192 => {
            l.v131 = ((((l.v131 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v131 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(194);
        }
        193 => {
            l.v131 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(194);
        }
        194 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 195 } else { 196 });
        }
        195 => {
            l.v132 = ((((l.v132 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v132 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(197);
        }
        196 => {
            l.v132 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(197);
        }
        197 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            l.v87 = ((((l.v87 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v87 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(200);
        }
        199 => {
            l.v87 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part5(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_112c8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307b60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 201 } else { 202 });
        }
        201 => {
            l.v124 = ((l.a12 as i64) as i128);
            let _ = (((l.v124 as i64).wrapping_add(0_i64)), (l.a12 as i64));
            return Some(202);
        }
        202 => {
            let _ = ((l.v149.wrapping_add(0_i64)), _mm_shuffle_ps(&[(l.v124 as i64), (l.v124 as i64), 0_i64]));
            return Some(215);
        }
        203 => {
            let _ = ((l.v149.wrapping_add(0_i64)), (l.v31.wrapping_add(468_i64)));
            l.v87 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v88 = ((((l.v88 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v88 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(206);
        }
        205 => {
            l.v88 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(206);
        }
        206 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 207 } else { 208 });
        }
        207 => {
            l.v131 = ((((l.v131 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v131 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(209);
        }
        208 => {
            l.v131 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(209);
        }
        209 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 210 } else { 211 });
        }
        210 => {
            l.v132 = ((((l.v132 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v132 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(212);
        }
        211 => {
            l.v132 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(212);
        }
        212 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 213 } else { 214 });
        }
        213 => {
            l.v87 = ((((l.v87 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v87 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = sub_112c8b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v86;
            return Some(216);
        }
        216 => {
            return Some(253);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 114_i64) && (((l.a2.wrapping_add(2_i64)) == 97_i64) && (((l.a2.wrapping_add(3_i64)) == 110_i64) && ((l.a2.wrapping_add(4_i64)) == 115_i64)))) { 219 } else { 249 });
        }
        219 => {
            l.v89 = ((l.a2.wrapping_add(5_i64)) as i32);
            return Some(if ((l.v89 as i64) == 102_i64) { 220 } else { 240 });
        }
        220 => {
            return Some(if (((l.a2.wrapping_add(6_i64)) == 111_i64) && (((l.a2.wrapping_add(7_i64)) == 114_i64) && ((l.a2.wrapping_add(8_i64)) == 109_i64))) { 221 } else { 239 });
        }
        221 => {
            l.v107 = l.v31;
            l.v108 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 222 } else { 223 });
        }
        222 => {
            l.v109 = ((((l.v109 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v109 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(224);
        }
        223 => {
            l.v109 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(224);
        }
        224 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 225 } else { 226 });
        }
        225 => {
            l.v127 = ((((l.v127 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v127 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(227);
        }
        226 => {
            l.v127 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(227);
        }
        227 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 228 } else { 229 });
        }
        228 => {
            l.v128 = ((((l.v128 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v128 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(230);
        }
        229 => {
            l.v128 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(230);
        }
        230 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 231 } else { 232 });
        }
        231 => {
            l.v129 = ((((l.v129 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v129 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(233);
        }
        232 => {
            l.v129 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(233);
        }
        233 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 234 } else { 235 });
        }
        234 => {
            l.v130 = ((((l.v130 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v130 as i64), (l.a12 as i64));
            return Some(236);
        }
        235 => {
            l.v130 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(236);
        }
        236 => {
            return Some(if ((l.a17 & 1_i64) != 0_i64) { 237 } else { 238 });
        }
        237 => {
            l.v108 = ((((l.v108 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v108 as i64), (l.a13 as i64));
            return Some(238);
        }
        238 => {
            let _ = sub_1307b60(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v107;
            return Some(239);
        }
        239 => {
            return Some(248);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part6(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_13063c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (((l.v89 as i64) == 108_i64) && (((l.a2.wrapping_add(6_i64)) == 97_i64) && (((l.a2.wrapping_add(7_i64)) == 116_i64) && ((l.a2.wrapping_add(8_i64)) == 101_i64)))) { 241 } else { 247 });
        }
        241 => {
            l.v90 = l.v31;
            l.v91 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 242 } else { 243 });
        }
        242 => {
            l.v92 = ((((l.v92 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v92 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(244);
        }
        243 => {
            l.v92 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(244);
        }
        244 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 245 } else { 246 });
        }
        245 => {
            l.v91 = ((((l.v91 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v91 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(246);
        }
        246 => {
            let _ = sub_1307bb0(&[0_i64, 0_i64, 0_i64]);
            l.v31 = l.v90;
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(253);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(397);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(396);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v53 = l.a2;
            return Some(if (l.v53 == 115_i64) { 256 } else { 270 });
        }
        256 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 116_i64) && (((l.a2.wrapping_add(2_i64)) == 114_i64) && (((l.a2.wrapping_add(3_i64)) == 111_i64) && (((l.a2.wrapping_add(4_i64)) == 107_i64) && (((l.a2.wrapping_add(5_i64)) == 101_i64) && (((l.a2.wrapping_add(6_i64)) == 82_i64) && (((l.a2.wrapping_add(7_i64)) == 101_i64) && (((l.a2.wrapping_add(8_i64)) == 99_i64) && ((l.a2.wrapping_add(9_i64)) == 116_i64))))))))) { 257 } else { 269 });
        }
        257 => {
            l.v66 = l.v31;
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 258 } else { 259 });
        }
        258 => {
            l.v68 = ((((l.v68 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v68 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(260);
        }
        259 => {
            l.v68 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(260);
        }
        260 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 261 } else { 262 });
        }
        261 => {
            l.v122 = ((((l.v122 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v122 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(263);
        }
        262 => {
            l.v122 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(263);
        }
        263 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 264 } else { 265 });
        }
        264 => {
            l.v123 = ((((l.v123 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v123 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(266);
        }
        265 => {
            l.v123 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(266);
        }
        266 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            l.v67 = ((((l.v67 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v67 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(268);
        }
        268 => {
            let _ = sub_13063c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v66;
            return Some(269);
        }
        269 => {
            return Some(294);
        }
        270 => {
            return Some(if ((l.v53 == 101_i64) && (((l.a2.wrapping_add(1_i64)) == 108_i64) && (((l.a2.wrapping_add(2_i64)) == 108_i64) && (((l.a2.wrapping_add(3_i64)) == 105_i64) && (((l.a2.wrapping_add(4_i64)) == 112_i64) && (((l.a2.wrapping_add(5_i64)) == 115_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 67_i64) && (((l.a2.wrapping_add(8_i64)) == 99_i64) && ((l.a2.wrapping_add(9_i64)) == 119_i64)))))))))) { 271 } else { 293 });
        }
        271 => {
            l.v54 = l.v31;
            l.v33 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 272 } else { 273 });
        }
        272 => {
            l.v34 = ((((l.v34 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v34 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(274);
        }
        273 => {
            l.v34 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(274);
        }
        274 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 275 } else { 276 });
        }
        275 => {
            l.v94 = ((((l.v94 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v94 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(277);
        }
        276 => {
            l.v94 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(277);
        }
        277 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 278 } else { 279 });
        }
        278 => {
            l.v95 = ((((l.v95 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v95 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            let _ = ((l.v95 as i64), fmaxf(&[(l.v95 as i64), ((0.0_f64).to_bits() as i64)]));
            return Some(280);
        }
        279 => {
            l.v95 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part7(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_112ce80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1306700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1306870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1306de0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 281 } else { 282 });
        }
        281 => {
            l.v99 = ((((l.v99 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v99 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            let _ = ((l.v99 as i64), fmaxf(&[(l.v99 as i64), ((0.0_f64).to_bits() as i64)]));
            return Some(283);
        }
        282 => {
            l.v99 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(283);
        }
        283 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 284 } else { 285 });
        }
        284 => {
            l.v97 = ((((l.v97 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v97 as i64), (l.a12 as i64));
            return Some(286);
        }
        285 => {
            l.v97 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(286);
        }
        286 => {
            return Some(if ((l.a17 & 1_i64) != 0_i64) { 287 } else { 288 });
        }
        287 => {
            l.v30 = ((((l.v30 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v30 as i64), (l.a13 as i64));
            return Some(289);
        }
        288 => {
            l.v30 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(289);
        }
        289 => {
            return Some(if ((l.a18 & 1_i64) != 0_i64) { 290 } else { 291 });
        }
        290 => {
            l.v33 = ((((l.v33 as u32) as i64) | (((((l.a14 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v33 as i64), (l.a14 as i64));
            return Some(291);
        }
        291 => {
            l.v98 = l.v32;
            l.v96 = 1_i64;
            return Some(292);
        }
        292 => {
            let _ = sub_112ce80(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v54;
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(396);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v60 = (l.a2 as i32);
            return Some(if ((l.v60 as i64) == 99_i64) { 297 } else { 300 });
        }
        297 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 108_i64) && (((l.a2.wrapping_add(2_i64)) == 105_i64) && (((l.a2.wrapping_add(3_i64)) == 112_i64) && (((l.a2.wrapping_add(4_i64)) == 69_i64) && (((l.a2.wrapping_add(5_i64)) == 118_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 110_i64) && (((l.a2.wrapping_add(8_i64)) == 79_i64) && (((l.a2.wrapping_add(9_i64)) == 100_i64) && ((l.a2.wrapping_add(10_i64)) == 100_i64)))))))))) { 298 } else { 299 });
        }
        298 => {
            l.v72 = l.v31;
            let _ = sub_1306700(&[0_i64]);
            l.v31 = l.v72;
            return Some(299);
        }
        299 => {
            return Some(311);
        }
        300 => {
            return Some(if ((l.v60 as i64) == 103_i64) { 301 } else { 307 });
        }
        301 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 108_i64) && (((l.a2.wrapping_add(2_i64)) == 111_i64) && (((l.a2.wrapping_add(3_i64)) == 98_i64) && (((l.a2.wrapping_add(4_i64)) == 97_i64) && (((l.a2.wrapping_add(5_i64)) == 108_i64) && (((l.a2.wrapping_add(6_i64)) == 65_i64) && (((l.a2.wrapping_add(7_i64)) == 108_i64) && (((l.a2.wrapping_add(8_i64)) == 112_i64) && (((l.a2.wrapping_add(9_i64)) == 104_i64) && ((l.a2.wrapping_add(10_i64)) == 97_i64)))))))))) { 302 } else { 306 });
        }
        302 => {
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 303 } else { 304 });
        }
        303 => {
            l.v71 = (((l.a8 as i64).wrapping_add(0_i64)) as f32);
            return Some(305);
        }
        304 => {
            l.v71 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(305);
        }
        305 => {
            let _ = ((l.v31.wrapping_add(68_i64)), fminf(&[((1.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (l.v71 as i64)])]));
            return Some(306);
        }
        306 => {
            return Some(310);
        }
        307 => {
            return Some(if (((l.v60 as i64) == 102_i64) && (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 108_i64) && (((l.a2.wrapping_add(3_i64)) == 108_i64) && (((l.a2.wrapping_add(4_i64)) == 69_i64) && (((l.a2.wrapping_add(5_i64)) == 118_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 110_i64) && (((l.a2.wrapping_add(8_i64)) == 79_i64) && (((l.a2.wrapping_add(9_i64)) == 100_i64) && ((l.a2.wrapping_add(10_i64)) == 100_i64))))))))))) { 308 } else { 309 });
        }
        308 => {
            l.v61 = l.v31;
            let _ = sub_1306870(&[0_i64]);
            l.v31 = l.v61;
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(396);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v55 = (l.a2 as i32);
            return Some(if ((l.v55 as i64) == 108_i64) { 314 } else { 320 });
        }
        314 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 110_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 68_i64) && (((l.a2.wrapping_add(5_i64)) == 97_i64) && (((l.a2.wrapping_add(6_i64)) == 115_i64) && (((l.a2.wrapping_add(7_i64)) == 104_i64) && (((l.a2.wrapping_add(8_i64)) == 80_i64) && (((l.a2.wrapping_add(9_i64)) == 117_i64) && (((l.a2.wrapping_add(10_i64)) == 115_i64) && ((l.a2.wrapping_add(11_i64)) == 104_i64))))))))))) { 315 } else { 319 });
        }
        315 => {
            l.v69 = l.v31;
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 316 } else { 317 });
        }
        316 => {
            l.v70 = ((((l.v70 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v70 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(318);
        }
        317 => {
            l.v70 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(318);
        }
        318 => {
            let _ = sub_1306de0(&[0_i64, 0_i64]);
            l.v31 = l.v69;
            return Some(319);
        }
        319 => {
            return Some(328);
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part8(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(if (((l.v55 as i64) == 115_i64) && (((l.a2.wrapping_add(1_i64)) == 101_i64) && (((l.a2.wrapping_add(2_i64)) == 116_i64) && (((l.a2.wrapping_add(3_i64)) == 84_i64) && (((l.a2.wrapping_add(4_i64)) == 114_i64) && (((l.a2.wrapping_add(5_i64)) == 97_i64) && (((l.a2.wrapping_add(6_i64)) == 110_i64) && (((l.a2.wrapping_add(7_i64)) == 115_i64) && (((l.a2.wrapping_add(8_i64)) == 102_i64) && (((l.a2.wrapping_add(9_i64)) == 111_i64) && (((l.a2.wrapping_add(10_i64)) == 114_i64) && ((l.a2.wrapping_add(11_i64)) == 109_i64)))))))))))) { 321 } else { 327 });
        }
        321 => {
            l.v56 = (_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.a4 as i64)]), _mm_cvtsi32_si128(&[l.a5])]), _mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.a6 as i64)]), _mm_cvtsi32_si128(&[l.a15])])]), 31_i64]), 31_i64]) as i128);
            l.v57 = (_mm_unpacklo_pd(&[_mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.a8 as i64), (l.a9 as i64)])]), _mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.a10 as i64), (l.a11 as i64)])])]) as i128);
            l.v58 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 322 } else { 323 });
        }
        322 => {
            l.v59 = ((l.a12 as i64) as f32);
            return Some(324);
        }
        323 => {
            l.v59 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(324);
        }
        324 => {
            l.v133 = (_mm_and_si128(&[(l.v56 as i64), (l.v57 as i64)]) as i128);
            return Some(if ((l.a17 & 1_i64) != 0_i64) { 325 } else { 326 });
        }
        325 => {
            l.v58 = ((l.a13 as i64) as f32);
            return Some(326);
        }
        326 => {
            let _ = ((l.v31.wrapping_add(10_i64)), (l.v133 as i64));
            let _ = ((l.v31.wrapping_add(44_i64)), (l.v59 as i64));
            let _ = ((l.v31.wrapping_add(45_i64)), (l.v58 as i64));
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(396);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v35 = (l.a2 as i32);
            return Some(if ((l.v35 as i64) == 108_i64) { 331 } else { 336 });
        }
        331 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 110_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 68_i64) && (((l.a2.wrapping_add(5_i64)) == 97_i64) && (((l.a2.wrapping_add(6_i64)) == 115_i64) && (((l.a2.wrapping_add(7_i64)) == 104_i64) && (((l.a2.wrapping_add(8_i64)) == 67_i64) && (((l.a2.wrapping_add(9_i64)) == 108_i64) && (((l.a2.wrapping_add(10_i64)) == 101_i64) && (((l.a2.wrapping_add(11_i64)) == 97_i64) && ((l.a2.wrapping_add(12_i64)) == 114_i64)))))))))))) { 332 } else { 335 });
        }
        332 => {
            let _ = ((l.v31.wrapping_add(54_i64)), 0_i64);
            l.v62 = l.v31;
            return Some(if ((l.v31.wrapping_add(26_i64)) != 0_i64) { 333 } else { 334 });
        }
        333 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v31.wrapping_add(27_i64))]); 0_i64 })]);
            return Some(334);
        }
        334 => {
            l.v31 = l.v62;
            let _ = ((l.v62.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(27_i64)), 4_i64);
            let _ = ((l.v62.wrapping_add(28_i64)), 0_i64);
            return Some(335);
        }
        335 => {
            return Some(356);
        }
        336 => {
            return Some(if (((l.v35 as i64) == 98_i64) && (((l.a2.wrapping_add(1_i64)) == 101_i64) && (((l.a2.wrapping_add(2_i64)) == 122_i64) && (((l.a2.wrapping_add(3_i64)) == 105_i64) && (((l.a2.wrapping_add(4_i64)) == 101_i64) && (((l.a2.wrapping_add(5_i64)) == 114_i64) && (((l.a2.wrapping_add(6_i64)) == 67_i64) && (((l.a2.wrapping_add(7_i64)) == 117_i64) && (((l.a2.wrapping_add(8_i64)) == 114_i64) && (((l.a2.wrapping_add(9_i64)) == 118_i64) && (((l.a2.wrapping_add(10_i64)) == 101_i64) && (((l.a2.wrapping_add(11_i64)) == 84_i64) && ((l.a2.wrapping_add(12_i64)) == 111_i64))))))))))))) { 337 } else { 355 });
        }
        337 => {
            l.v36 = l.v31;
            l.v37 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 338 } else { 339 });
        }
        338 => {
            l.v38 = ((((l.v38 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v38 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(340);
        }
        339 => {
            l.v38 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(340);
        }
        340 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 341 } else { 342 });
        }
        341 => {
            l.v134 = ((((l.v134 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v134 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(343);
        }
        342 => {
            l.v134 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(343);
        }
        343 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 344 } else { 345 });
        }
        344 => {
            l.v135 = ((((l.v135 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v135 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(346);
        }
        345 => {
            l.v135 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(346);
        }
        346 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            l.v136 = ((((l.v136 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v136 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(349);
        }
        348 => {
            l.v136 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(349);
        }
        349 => {
            return Some(if ((l.a16 & 1_i64) != 0_i64) { 350 } else { 351 });
        }
        350 => {
            l.v137 = ((((l.v137 as u32) as i64) | (((((l.a12 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v137 as i64), (l.a12 as i64));
            return Some(352);
        }
        351 => {
            l.v137 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(352);
        }
        352 => {
            return Some(if ((l.a17 & 1_i64) != 0_i64) { 353 } else { 354 });
        }
        353 => {
            l.v37 = ((((l.v37 as u32) as i64) | (((((l.a13 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v37 as i64), (l.a13 as i64));
            return Some(354);
        }
        354 => {
            let _ = sub_1307150(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v36;
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(396);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v46 = (l.a2 as i32);
            return Some(if ((l.v46 as i64) == 108_i64) { 359 } else { 367 });
        }
        359 => {
            return Some(if (((l.a2.wrapping_add(1_i64)) == 105_i64) && (((l.a2.wrapping_add(2_i64)) == 110_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 68_i64) && (((l.a2.wrapping_add(5_i64)) == 97_i64) && (((l.a2.wrapping_add(6_i64)) == 115_i64) && (((l.a2.wrapping_add(7_i64)) == 104_i64) && (((l.a2.wrapping_add(8_i64)) == 79_i64) && (((l.a2.wrapping_add(9_i64)) == 102_i64) && (((l.a2.wrapping_add(10_i64)) == 102_i64) && (((l.a2.wrapping_add(11_i64)) == 115_i64) && (((l.a2.wrapping_add(12_i64)) == 101_i64) && ((l.a2.wrapping_add(13_i64)) == 116_i64))))))))))))) { 360 } else { 366 });
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part9(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11252e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 361 } else { 362 });
        }
        361 => {
            l.v65 = ((l.a8 as i64) as i128);
            let _ = ((l.v65 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(363);
        }
        362 => {
            l.v65 = (0_i64 as i128);
            return Some(363);
        }
        363 => {
            return Some(if ((2_i64.wrapping_mul(_mm_cvtsi128_si32(&[(l.v65 as i64)]))) <= 4278190079_i64) { 364 } else { 365 });
        }
        364 => {
            let _ = ((l.v31.wrapping_add(70_i64)), ((l.v65 as i64).wrapping_add(0_i64)));
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(377);
        }
        367 => {
            return Some(if ((l.v46 as i64) == 114_i64) { 368 } else { 376 });
        }
        368 => {
            l.v47 = ((l.a2.wrapping_add(1_i64)) as i32);
            return Some(if ((l.v47 as i64) == 101_i64) { 369 } else { 372 });
        }
        369 => {
            return Some(if (((l.a2.wrapping_add(2_i64)) == 115_i64) && (((l.a2.wrapping_add(3_i64)) == 101_i64) && (((l.a2.wrapping_add(4_i64)) == 116_i64) && (((l.a2.wrapping_add(5_i64)) == 84_i64) && (((l.a2.wrapping_add(6_i64)) == 114_i64) && (((l.a2.wrapping_add(7_i64)) == 97_i64) && (((l.a2.wrapping_add(8_i64)) == 110_i64) && (((l.a2.wrapping_add(9_i64)) == 115_i64) && (((l.a2.wrapping_add(10_i64)) == 102_i64) && (((l.a2.wrapping_add(11_i64)) == 111_i64) && (((l.a2.wrapping_add(12_i64)) == 114_i64) && ((l.a2.wrapping_add(13_i64)) == 109_i64)))))))))))) { 370 } else { 371 });
        }
        370 => {
            let _ = ((l.v31.wrapping_add(11_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(10_i64)), 0_i64);
            return Some(371);
        }
        371 => {
            return Some(375);
        }
        372 => {
            return Some(if (((l.v47 as i64) == 111_i64) && (((l.a2.wrapping_add(2_i64)) == 117_i64) && (((l.a2.wrapping_add(3_i64)) == 110_i64) && (((l.a2.wrapping_add(4_i64)) == 100_i64) && (((l.a2.wrapping_add(5_i64)) == 82_i64) && (((l.a2.wrapping_add(6_i64)) == 101_i64) && (((l.a2.wrapping_add(7_i64)) == 99_i64) && (((l.a2.wrapping_add(8_i64)) == 116_i64) && (((l.a2.wrapping_add(9_i64)) == 82_i64) && (((l.a2.wrapping_add(10_i64)) == 97_i64) && (((l.a2.wrapping_add(11_i64)) == 100_i64) && (((l.a2.wrapping_add(12_i64)) == 105_i64) && ((l.a2.wrapping_add(13_i64)) == 105_i64))))))))))))) { 373 } else { 374 });
        }
        373 => {
            let _ = ((l.v31.wrapping_add(116_i64)), 1_i64);
            let _ = ((l.v31.wrapping_add(468_i64)), _mm_and_pd(&[_mm_unpacklo_pd(&[_mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.a8 as i64), (l.a9 as i64)])]), _mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.a10 as i64), (l.a11 as i64)])])]), _mm_srai_epi32(&[_mm_slli_epi32(&[_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.a4 as i64)]), _mm_cvtsi32_si128(&[l.a5])]), _mm_unpacklo_epi32(&[_mm_cvtsi32_si128(&[(l.a6 as i64)]), _mm_cvtsi32_si128(&[l.a15])])]), 31_i64]), 31_i64])]));
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(396);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if ((l.a2 == 113_i64) && (((l.a2.wrapping_add(1_i64)) == 117_i64) && (((l.a2.wrapping_add(2_i64)) == 97_i64) && (((l.a2.wrapping_add(3_i64)) == 100_i64) && (((l.a2.wrapping_add(4_i64)) == 114_i64) && (((l.a2.wrapping_add(5_i64)) == 97_i64) && (((l.a2.wrapping_add(6_i64)) == 116_i64) && (((l.a2.wrapping_add(7_i64)) == 105_i64) && (((l.a2.wrapping_add(8_i64)) == 99_i64) && (((l.a2.wrapping_add(9_i64)) == 67_i64) && (((l.a2.wrapping_add(10_i64)) == 117_i64) && (((l.a2.wrapping_add(11_i64)) == 114_i64) && (((l.a2.wrapping_add(12_i64)) == 118_i64) && (((l.a2.wrapping_add(13_i64)) == 101_i64) && (((l.a2.wrapping_add(14_i64)) == 84_i64) && ((l.a2.wrapping_add(15_i64)) == 111_i64)))))))))))))))) { 380 } else { 392 });
        }
        380 => {
            l.v41 = l.v31;
            l.v42 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a4 as i64) & 1_i64) != 0_i64) { 381 } else { 382 });
        }
        381 => {
            l.v43 = ((((l.v43 as u32) as i64) | ((((((l.a8 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v43 as i64), ((l.a8 as i64).wrapping_add(0_i64)));
            return Some(383);
        }
        382 => {
            l.v43 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(383);
        }
        383 => {
            return Some(if ((l.a5 & 1_i64) != 0_i64) { 384 } else { 385 });
        }
        384 => {
            l.v138 = ((((l.v138 as u32) as i64) | ((((((l.a9 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v138 as i64), ((l.a9 as i64).wrapping_add(0_i64)));
            return Some(386);
        }
        385 => {
            l.v138 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(386);
        }
        386 => {
            return Some(if (((l.a6 as i64) & 1_i64) != 0_i64) { 387 } else { 388 });
        }
        387 => {
            l.v139 = ((((l.v139 as u32) as i64) | ((((((l.a10 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v139 as i64), ((l.a10 as i64).wrapping_add(0_i64)));
            return Some(389);
        }
        388 => {
            l.v139 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(389);
        }
        389 => {
            return Some(if ((l.a15 & 1_i64) != 0_i64) { 390 } else { 391 });
        }
        390 => {
            l.v42 = ((((l.v42 as u32) as i64) | ((((((l.a11 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v42 as i64), ((l.a11 as i64).wrapping_add(0_i64)));
            return Some(391);
        }
        391 => {
            let _ = sub_1307220(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v31 = l.v41;
            return Some(392);
        }
        392 => {
            return Some(396);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(396);
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = ({ let _ = (0_i64, [(l.v31.wrapping_add(2_i64))]); 0_i64 });
            l.v85 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v85 as i64) != 0_i64) { 398 } else { 399 });
        }
        398 => {
            let _ = sub_11252e0(&[0_i64]);
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x1360ab0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=400..402
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1360ab0_part10(l: &mut Locals1360AB0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1360ab0 | size=6101B | source=crates/kr-ui/src/canvas.rs:898
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1360ab0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32, mut a5: i64, mut a6: u32, mut a7: f64, mut a8: i128, mut a9: i128, mut a10: i128, mut a11: i128, mut a12: f64, mut a13: f64, mut a14: f64, mut a15: i64, mut a16: i64, mut a17: i64, mut a18: i64) {
    let mut l = Locals1360AB0 {
        a1,
        a10,
        a11,
        a12,
        a13,
        a14,
        a15,
        a16,
        a17,
        a18,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        v100: 0_i64,
        v101: 0.0_f64,
        v102: 0.0_f64,
        v103: 0_i64,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0.0_f64,
        v109: 0.0_f64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0.0_f64,
        v113: 0.0_f64,
        v114: 0.0_f64,
        v115: 0.0_f64,
        v116: 0.0_f64,
        v117: 0_i64,
        v118: 0.0_f64,
        v119: 0.0_f64,
        v120: 0_i64,
        v121: 0.0_f32,
        v122: 0.0_f64,
        v123: 0.0_f64,
        v124: 0_i128,
        v125: 0.0_f64,
        v126: 0.0_f64,
        v127: 0.0_f64,
        v128: 0.0_f64,
        v129: 0.0_f64,
        v130: 0.0_f64,
        v131: 0.0_f64,
        v132: 0.0_f64,
        v133: 0_i128,
        v134: 0.0_f64,
        v135: 0.0_f64,
        v136: 0.0_f64,
        v137: 0.0_f64,
        v138: 0.0_f64,
        v139: 0.0_f64,
        v149: 0_i64,
        v21: 0_i32,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0.0_f64,
        v34: 0.0_f64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0_i32,
        v47: 0_i32,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0.0_f32,
        v59: 0.0_f32,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0_i64,
        v70: 0.0_f64,
        v71: 0.0_f32,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0.0_f64,
        v75: 0.0_f64,
        v76: 0.0_f64,
        v77: 0.0_f64,
        v78: 0.0_f64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: false,
        v86: 0_i64,
        v87: 0.0_f64,
        v88: 0.0_f64,
        v89: 0_i32,
        v90: 0_i64,
        v91: 0.0_f64,
        v92: 0.0_f64,
        v93: 0_i64,
        v94: 0.0_f64,
        v95: 0.0_f64,
        v96: 0_i64,
        v97: 0.0_f64,
        v98: 0_i64,
        v99: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1360ab0_part0(&mut l, _pc),
            1 => sub_1360ab0_part1(&mut l, _pc),
            2 => sub_1360ab0_part2(&mut l, _pc),
            3 => sub_1360ab0_part3(&mut l, _pc),
            4 => sub_1360ab0_part4(&mut l, _pc),
            5 => sub_1360ab0_part5(&mut l, _pc),
            6 => sub_1360ab0_part6(&mut l, _pc),
            7 => sub_1360ab0_part7(&mut l, _pc),
            8 => sub_1360ab0_part8(&mut l, _pc),
            9 => sub_1360ab0_part9(&mut l, _pc),
            10 => sub_1360ab0_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=325 | chunks=9
#[allow(dead_code)]
struct Locals627ED0 {
    a1: i64,
    a2: i64,
    a3: i64,
    cosx: u32,
    dest: i64,
    i: i64,
    j: i64,
    ptr: i64,
    si128: i128,
    sinx: u32,
    v10: u64,
    v100: i128,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i32,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i32,
    v121: i64,
    v122: i64,
    v123: u64,
    v124: i128,
    v125: i128,
    v126: i32,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u32,
    v131: i64,
    v132: f64,
    v135: i64,
    v136: f64,
    v137: i32,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: i128,
    v149: u64,
    v15: i64,
    v151: i64,
    v152: u16,
    v155: i8,
    v156: i32,
    v157: i128,
    v158: i128,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: u32,
    v162: i64,
    v163: i64,
    v164: i32,
    v165: i64,
    v166: i8,
    v167: u64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i128,
    v171: i128,
    v173: u64,
    v174: i128,
    v176: i64,
    v177: i32,
    v178: i128,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: f32,
    v188: f64,
    v189: f64,
    v19: bool,
    v190: f64,
    v191: f64,
    v192: f64,
    v193: f64,
    v194: i64,
    v195: i64,
    v196: f32,
    v197: f32,
    v198: i128,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: i32,
    v205: i16,
    v206: i8,
    v207: f32,
    v208: i128,
    v209: i128,
    v21: i64,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i128,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: i128,
    v227: i128,
    v228: i128,
    v229: i128,
    v23: i32,
    v230: i128,
    v231: i128,
    v232: i128,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: i128,
    v238: i128,
    v239: i128,
    v24: u64,
    v240: u64,
    v241: u32,
    v242: i64,
    v243: i64,
    v244: i128,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: i128,
    v249: i128,
    v25: i64,
    v250: i128,
    v251: i128,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i64,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i128,
    v265: i128,
    v266: i128,
    v267: i128,
    v268: i128,
    v269: i128,
    v27: i64,
    v270: i128,
    v271: i128,
    v272: i128,
    v273: i128,
    v274: i128,
    v275: i128,
    v276: i128,
    v277: i128,
    v278: i128,
    v279: i128,
    v28: i64,
    v280: i128,
    v281: i128,
    v282: i128,
    v283: i128,
    v284: i128,
    v285: i128,
    v286: i128,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: i128,
    v290: i128,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: i128,
    v296: i128,
    v297: i128,
    v298: i128,
    v299: i128,
    v30: i128,
    v300: i128,
    v301: i128,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i128,
    v306: i128,
    v307: i128,
    v308: i128,
    v309: i128,
    v31: i128,
    v310: i128,
    v311: i128,
    v312: i128,
    v313: i128,
    v314: i128,
    v315: i128,
    v316: i128,
    v317: i128,
    v318: i128,
    v319: i128,
    v32: i128,
    v320: i128,
    v321: i128,
    v322: i128,
    v323: i128,
    v324: i128,
    v325: i128,
    v326: i128,
    v327: i128,
    v328: i128,
    v329: i128,
    v33: i128,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: f64,
    v338: i128,
    v339: i128,
    v34: i128,
    v340: i128,
    v341: i128,
    v342: i128,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: f64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i128,
    v350: f64,
    v351: i64,
    v352: u64,
    v353: i64,
    v354: i64,
    v355: f64,
    v356: i128,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i128,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i128,
    v368: f64,
    v369: i64,
    v37: i128,
    v370: f32,
    v371: u64,
    v372: i64,
    v373: f64,
    v374: f64,
    v375: f64,
    v376: f64,
    v377: f64,
    v378: f64,
    v379: f64,
    v38: i128,
    v380: f64,
    v381: i128,
    v382: i128,
    v383: i128,
    v384: f64,
    v385: i128,
    v386: u64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i128,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v395: i64,
    v396: i64,
    v397: i128,
    v398: i128,
    v399: i128,
    v40: i128,
    v400: i128,
    v401: i128,
    v402: i128,
    v403: i128,
    v404: i128,
    v405: i32,
    v406: i128,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i128,
    v412: f64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: f64,
    v419: bool,
    v42: i32,
    v420: i64,
    v421: i64,
    v422: i32,
    v423: f32,
    v424: bool,
    v425: f32,
    v426: i128,
    v427: i128,
    v428: f64,
    v429: i128,
    v43: i64,
    v430: i64,
    v431: i128,
    v432: u32,
    v433: i64,
    v435: i128,
    v436: i128,
    v437: f64,
    v438: i128,
    v439: f32,
    v44: i64,
    v440: i128,
    v441: i128,
    v442: i32,
    v444: i64,
    v445: f64,
    v446: u32,
    v447: i64,
    v449: i64,
    v45: i128,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i128,
    v454: i64,
    v455: i128,
    v456: i128,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: f64,
    v460: f64,
    v461: f64,
    v462: i32,
    v463: i32,
    v464: i32,
    v467: u32,
    v468: i128,
    v469: i128,
    v47: i128,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: f64,
    v474: f64,
    v475: i128,
    v476: i128,
    v477: i64,
    v479: i128,
    v48: i128,
    v480: i128,
    v481: u128,
    v482: i128,
    v483: i64,
    v484: u64,
    v485: i64,
    v486: u64,
    v487: i64,
    v488: f64,
    v489: f64,
    v49: i128,
    v490: f64,
    v491: f64,
    v492: f64,
    v493: i128,
    v494: i128,
    v495: i128,
    v496: i128,
    v497: i128,
    v498: i128,
    v499: i128,
    v50: i128,
    v500: i128,
    v501: i128,
    v502: i128,
    v51: u64,
    v52: i64,
    v53: f32,
    v55: f32,
    v56: i128,
    v57: i32,
    v58: i32,
    v59: i128,
    v6: u64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i64,
    v7: i64,
    v70: f64,
    v71: f32,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i32,
    v79: i64,
    v8: u32,
    v80: u64,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i32,
}

// split-helper 1/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part0(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // void (__fastcall **v394)(void *, void **);
            // _BOOL8 v443;
            // __int64 (__fastcall *v478)();
            l.v492 = (0_i64 as f64);
            return Some(if (0_i64 == 1_i64) { 1 } else { 324 });
        }
        1 => {
            l.v8 = (0_i64 as u32);
            l.v9 = (l.a2.wrapping_add(3072_i64));
            return Some(if (((l.v8 as i64) != -1_i64) && (0_i64 != 0_i64)) { 2 } else { 320 });
        }
        2 => {
            l.v10 = (0_i64 as u64);
            l.v11 = (((l.v8 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v10 as i64) > (l.v11 as i64)) { 3 } else { 319 });
        }
        3 => {
            l.v12 = 0_i64;
            return Some(if ((0_i64 == 1_i64) && (0_i64 == (((((l.v8 as i64) as u64) >> 8) & 0xFF) as i64))) { 4 } else { 318 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v421 = l.a3;
            l.v420 = l.a1;
            return Some(if ((l.v10 as i64) <= (l.v11 as i64)) { 6 } else { 7 });
        }
        6 => {
            panic!("index out of bounds");
            return Some(7);
        }
        7 => {
            l.v14 = 0_i64;
            l.v15 = (2184_i64.wrapping_mul((l.v11 as i64)));
            l.v16 = 0_i64;
            return Some(if (l.v16 == 0_i64) { 8 } else { 11 });
        }
        8 => {
            l.v17 = 0_i64;
            return Some(if (l.v17 == 0_i64) { 9 } else { 10 });
        }
        9 => {
            panic!("allocation failed");
            return Some(10);
        }
        10 => {
            l.v16 = l.v17;
            // *((_OWORD *)v17 + 4) = 0;
            // *((_OWORD *)v17 + 3) = 0;
            // *((_QWORD *)v17 + 10) = 0;
            // *(_DWORD *)v17 = 0;
            // *((_DWORD *)v17 + 2) = 0;
            // *((_OWORD *)v17 + 1) = 0;
            // *(_QWORD *)(v17 + 31) = 0;
            // v17[39] = -64;
            // *((_QWORD *)v17 + 5) = 0;
            // *((_DWORD *)v17 + 24) = 0;
            // *((_DWORD *)v17 + 27) = 0;
            // *(_OWORD *)(v17 + 120) = 0;
            // *(_OWORD *)(v17 + 136) = 0;
            // *(_DWORD *)(v17 + 151) = 0;
            // *((_DWORD *)v17 + 39) = 0;
            // *((_DWORD *)v17 + 44) = 0;
            // *((_DWORD *)v17 + 47) = 0;
            // v17[216] = -1;
            // *(_QWORD *)(v17 + 225) = 0;
            // *(_QWORD *)(v17 + 220) = 0;
            // *(_QWORD *)(v15 + v14 + 2120) = v17;
            return Some(11);
        }
        11 => {
            l.v18 = 0_i64;
            l.v457 = l.a2;
            return Some(if (l.v18 != 0_i64) { 12 } else { 16 });
        }
        12 => {
            l.v19 = (0_i64 != 0_i64);
            return Some(if (!((l.v19 as i64) != 0_i64)) { 13 } else { 15 });
        }
        13 => {
            l.v20 = 0_i64;
            return Some(22);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(317);
        }
        16 => {
            l.v21 = 0_i64;
            l.v19 = (0_i64 != 0_i64);
            return Some(if (!((l.v19 as i64) != 0_i64)) { 17 } else { 316 });
        }
        17 => {
            l.v20 = l.v21;
            l.v22 = 0_i64;
            return Some(if (l.v22 != 0_i64) { 18 } else { 21 });
        }
        18 => {
            l.v19 = (0_i64 != 0_i64);
            return Some(if ((l.v19 as i64) != 0_i64) { 19 } else { 20 });
        }
        19 => {
            // sub_11252E0(*((void **)v16 + 7));
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            // *((_QWORD *)v16 + 7) = v20;
            // sub_114D430(v9, v8, 32);
            return Some(22);
        }
        22 => {
            l.v23 = (0_i64 as i32);
            l.v24 = (0_i64 as u64);
            l.v25 = l.v420;
            return Some(if (((l.v23 as i64) != -1_i64) && (0_i64 != 0_i64)) { 23 } else { 27 });
        }
        23 => {
            l.v6 = (((l.v23 as i64) & 16777215_i64) as u64);
            return Some(if ((0_i64 > (l.v6 as i64)) && ((0_i64 == 1_i64) && ((0_i64 == (((((l.v23 as i64) as u64) >> 8) & 0xFF) as i64)) && (0_i64 != 0_i64)))) { 24 } else { 25 });
        }
        24 => {
            l.v24 = (0_i64 as u64);
            l.v462 = (0_i64 as i32);
            return Some(26);
        }
        25 => {
            l.v24 = (0_i64 as u64);
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            // v29.m128d_f64[0] = *(double *)(v421 + 8);
            l.v474 = (0_i64 as f64);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (0_i64 as i128);
            l.v36 = (0_i64 as i128);
            l.v37 = (0_i64 as i128);
            l.v38 = (0_i64 as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v41 = 0_i64;
            l.v42 = (0_i64 as i32);
            l.v464 = ((l.v24 as i64) as i32);
            return Some(if (((l.v42 as i64) >= 0_i64) && (l.v41 == 0_i64)) { 28 } else { 35 });
        }
        28 => {
            l.v43 = (0_i64.wrapping_sub(48_i64));
            l.v44 = (48_i64.wrapping_mul(0_i64));
            // v443 = false;
            return Some(29);
        }
        29 => {
            return Some(if (l.v44 != 0_i64) { 30 } else { 34 });
        }
        30 => {
            l.v6 = ((l.v43.wrapping_add(48_i64)) as u64);
            l.v44 = (l.v44 as i64).wrapping_sub(48_i64);
            l.v19 = (0_i64 != 0_i64);
            l.v43 = (l.v43 as i64).wrapping_add(48_i64);
            return Some(if ((l.v19 as i64) != 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v463 = ((l.v42 as i64) as i32);
            l.v39 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            // v453.m128i_i64[0] = *(_QWORD *)(v6 + 24);
            // v443 = *(_BYTE *)(v6 + 41) != 2;
            return Some(34);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(29);
        }
        34 => {
            return Some(36);
        }
        35 => {
            // v443 = false;
            return Some(36);
        }
        36 => {
            l.v45 = (0_i64 as i128);
            l.v46 = ((((l.v46 as i64) & !0xFF_i64) | ((0_i64 & 0_i64) & 0xFF_i64)) as f64);
            return Some(if (((l.v46 as i64) & 0xFF_i64) == 1_i64) { 37 } else { 42 });
        }
        37 => {
            return Some(if (!(0_i64 != 0_i64)) { 38 } else { 39 });
        }
        38 => {
            l.v30 = (0_i64 as i128);
            return Some(39);
        }
        39 => {
            l.v47 = (0_i64 as i128);
            // v48.m128d_f64[1] = v30.m128d_f64[1];
            // v48.m128d_f64[0] = v30.m128d_f64[0] + v47.m128d_f64[0];
            return Some(if (!(0_i64 != 0_i64)) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part1(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v39 = (0_i64 as i128);
            return Some(41);
        }
        41 => {
            l.v49 = (0_i64 as i128);
            // v30.m128d_f64[0] = v30.m128d_f64[0] - v47.m128d_f64[0];
            // v38.m128d_f64[1] = _mm_add_pd(v49, v47).m128d_f64[1];
            // v38.m128d_f64[0] = v30.m128d_f64[0];
            // v39.m128d_f64[0] = v39.m128d_f64[0] - _mm_unpackhi_pd(v47, v47).m128d_f64[0];
            l.v34 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v36 = (0_i64 as i128);
            return Some(42);
        }
        42 => {
            l.v432 = (l.v41 as u32);
            l.v496 = ((l.v34 as i64) as i128);
            l.v497 = ((l.v38 as i64) as i128);
            l.v498 = ((l.v36 as i64) as i128);
            l.v50 = (0_i64 as i128);
            l.v499 = ((l.v50 as i64) as i128);
            l.v51 = (0_i64 as u64);
            l.v450 = 0_i64;
            l.v451 = 0_i64;
            l.v452 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(305);
        }
        44 => {
            return Some(45);
        }
        45 => {
            // v20[2] = -1;
            l.v52 = (l.v20.wrapping_add(4_i64));
            l.v53 = (0_i64 as f32);
            l.v425 = ((l.v53 as i64) as f32);
            // sub_1304930( v20 + 4, 0.0, 0.0, v53, COERCE_DOUBLE((unsigned __int64)LODWORD(v53)), v36.m128d_f64[0], v39.m128d_f64[0]);
            // sub_1125FB0(v20 + 4);
            return Some(if ((0_i64 != 0_i64) && (0_i64 != 0_i64)) { 46 } else { 47 });
        }
        46 => {
            // free((void *)v20[12]);
            return Some(47);
        }
        47 => {
            // *((_DWORD *)v20 + 16) = 0;
            // *(_QWORD *)((char *)v20 + 76) = 0x3F8000003E64E4E5LL;
            // *(_QWORD *)((char *)v20 + 68) = 0x3E68E8E93E6CECEDLL;
            // sub_112A6A0(v447, v20 + 8);
            l.v57 = (0_i64 as i32);
            return Some(if (0_i64 > 0_i64) { 48 } else { 51 });
        }
        48 => {
            l.v56 = (0_i64 as i128);
            l.v55 = (0_i64 as f32);
            return Some(if ((0_i64 > 0_i64) || ((0_i64 != 0_i64) || ((l.v55 as i64) != 0_i64))) { 49 } else { 50 });
        }
        49 => {
            // *(_OWORD *)ptr = *((_OWORD *)v20 + 12);
            l.v57 = (1_i64 as i32);
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v58 = (0_i64 as i32);
            l.v59 = (0_i64 as i128);
            l.v470 = (l.v20.wrapping_add(20_i64));
            l.v476 = (0_i64 as i128);
            l.v475 = ((l.v59 as i64) as i128);
            l.v60 = 0_i64;
            return Some(if (l.v60 == 0_i64) { 52 } else { 53 });
        }
        52 => {
            l.v439 = ((l.v55 as i64) as f32);
            l.v456 = ((l.v56 as i64) as i128);
            // LODWORD(v469.m128d_f64[0]) = v58;
            // sub_1DD8A0(v20 + 40);
            l.v58 = ((0_i64 & 0xFFFF_FFFF_i64) as i32);
            l.v56 = ((l.v456 as i64) as i128);
            l.v55 = ((l.v439 as i64) as f32);
            return Some(53);
        }
        53 => {
            l.v61 = 0_i64;
            l.v62 = (208_i64.wrapping_mul(l.v60));
            // *(_QWORD *)(v61 + v62) = 0x8000000000000000LL;
            // *(_DWORD *)(v61 + v62 + 16) = v57;
            // *(_OWORD *)(v61 + v62 + 20) = *(_OWORD *)ptr;
            // _mm_storel_ps((double *)(v61 + 208 * v60 + 36), v56);
            // *(float *)(v61 + v62 + 44) = v55;
            // memcpy: qmemcpy((void *)(v61 + v62 + 48), v447, 48);
            // *(_OWORD *)(v61 + v62 + 96) = 0;
            l.v63 = ((l.v476 as i64) as i128);
            // *(_OWORD *)(v61 + v62 + 112) = v475;
            // *(_OWORD *)(v61 + v62 + 128) = v63;
            // *(_DWORD *)(v61 + v62 + 144) = 0;
            // *(_QWORD *)(v61 + v62 + 152) = 0;
            // *(float *)(v61 + v62 + 160) = v425;
            // *(float *)(v61 + v62 + 164) = v425;
            // *(_DWORD *)(v61 + v62 + 168) = v58;
            // ++v20[57];
            // v20[42] = v60 + 1;
            l.v481 = (0_i64 as u128);
            l.v488 = ((0_i64.wrapping_mul((l.v474 as i64))) as f64);
            l.v38 = (0_i64 as i128);
            // *(float *)v38.m128d_f64 = 0.5 * v474;
            l.v64 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v36 = (0_i64 as i128);
            l.v480 = ((l.v38 as i64) as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            // *((__m128d *)v20 + 10) = v36;
            // _mm_storel_ps((double *)v20 + 22, v68);
            l.v69 = (l.v20.wrapping_add(20_i64));
            return Some(if (((l.v432 as i64) == 1_i64) && (0_i64 != 0_i64)) { 54 } else { 57 });
        }
        54 => {
            l.v435 = ((l.v68 as i64) as i128);
            l.v426 = ((l.v36 as i64) as i128);
            l.v70 = (0_i64 as f64);
            return Some(if (!(0_i64 != 0_i64)) { 55 } else { 56 });
        }
        55 => {
            l.v70 = (0_i64 as f64);
            return Some(56);
        }
        56 => {
            l.v71 = ((l.v70 as i64) as f32);
            // sincosf(v71, (float *)&sinx, (float *)&cosx);
            // *(_QWORD *)&v38.m128d_f64[0] = v426.m128_u64[0];
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            // *((__m128 *)v20 + 10) = _mm_add_ps(_mm_movehl_ps(v73, v72), _mm_movelh_ps(v72, v73));
            // _mm_storel_ps( (double *)v20 + 22, _mm_add_ps(v435, _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v74, (__m128d)v74), v74)));
            return Some(57);
        }
        57 => {
            l.v433 = l.v20;
            l.dest = (l.v20.wrapping_add(4_i64));
            return Some(if (0_i64 != 0_i64) { 58 } else { 311 });
        }
        58 => {
            l.v34 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v75 = (0_i64.wrapping_add(1_i64));
            // v20[2] = v75;
            l.v24 = (-4503599627370496_i64 as u64);
            l.v6 = ((0_i64.wrapping_sub(1_i64)) as u64);
            l.v41 = 4503599627370495_i64;
            l.v6 = ((((l.v6 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as u64);
            l.v39 = (0_i64 as i128);
            l.v7 = (((l.v7 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            l.v51 = ((((0_i64 & 9223372036854775807_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) as u64);
            l.v51 = ((((l.v51 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as u64);
            l.v41 = (((l.v41 as i64) & !0xFF_i64) | (((l.v51 as i64) | 0_i64) & 0xFF_i64));
            return Some(if ((l.v41 & (l.v6 as i64)) != 0_i64) { 59 } else { 307 });
        }
        59 => {
            // *(_QWORD *)&v46 = LOBYTE(v46);
            l.v445 = ((l.v46 as i64) as f64);
            l.v76 = ((l.v50 as i64) as i128);
            // v38.m128d_f64[0] = fmax(0.0, *(double *)v50.m128i_i64 * 1000.0);
            // v36.m128d_f64[0] = fmin(4294967295.0, v38.m128d_f64[0]);
            l.v6 = (0_i64 as u64);
            // v29.m128d_f64[0] = 1000.0 * v39.m128d_f64[0];
            // v34.m128d_f64[0] = fmax(0.0, 1000.0 * v39.m128d_f64[0]);
            // *(double *)v50.m128i_i64 = fmin(4294967295.0, v34.m128d_f64[0]);
            l.v41 = 0_i64;
            l.v77 = 0_i64;
            return Some(if (0_i64 == 1_i64) { 60 } else { 64 });
        }
        60 => {
            l.v51 = ((l.v420.wrapping_add((72_i64.wrapping_mul(((l.v46 as i64) & 0xFF_i64))))) as u64);
            return Some(if ((0_i64 == l.v77) && ((0_i64 == ((l.v46 as i64) & 0xFF_i64)) && (0_i64 == 0_i64))) { 61 } else { 63 });
        }
        61 => {
            l.v78 = (0_i64 as i32);
            l.v29 = (0_i64 as i128);
            l.v468 = ((l.v29 as i64) as i128);
            l.v39 = (0_i64 as i128);
            return Some(130);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v51 = (0_i64 as u64);
            return Some(if ((l.v51 as i64) != 0_i64) { 65 } else { 306 });
        }
        65 => {
            l.v79 = 0_i64;
            l.v472 = (48_i64.wrapping_mul((l.v51 as i64)));
            l.v80 = (((48_i64.wrapping_mul((l.v51 as i64))).wrapping_sub(48_i64)) as u64);
            l.v487 = 0_i64;
            l.v455 = ((l.v39 as i64) as i128);
            return Some(if ((l.v80 as i64) >= 192_i64) { 66 } else { 71 });
        }
        66 => {
            l.v240 = ((({ let _d = 48_i64; if _d == 0 { 0_i64 } else { (l.v80 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)) as u64);
            l.v241 = (((({ let _d = 48_i64; if _d == 0 { 0_i64 } else { (l.v80 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)) & 3_i64) as u32);
            l.v242 = 4_i64;
            return Some(if ((l.v241 as i64) != 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v242 = (l.v241 as i64);
            return Some(68);
        }
        68 => {
            l.v6 = (((l.v240 as i64).wrapping_sub(l.v242)) as u64);
            l.v83 = (l.v79.wrapping_add((48_i64.wrapping_mul((l.v6 as i64)))));
            l.v243 = (l.v79.wrapping_add(176_i64));
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v246 = (0_i64 as i128);
            l.v247 = (0_i64 as i128);
            l.v248 = (0_i64 as i128);
            l.v249 = (0_i64 as i128);
            l.v250 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            return Some(69);
        }
        69 => {
            // v252.m128d_f64[0] = *(v243 - 22);
            // v252.m128d_f64[1] = *(v243 - 16);
            // v253.m128d_f64[0] = *(v243 - 10);
            // v253.m128d_f64[1] = *(v243 - 4);
            // v254.m128d_f64[0] = *(v243 - 19);
            // v254.m128d_f64[1] = *(v243 - 13);
            // v255.m128d_f64[0] = *(v243 - 7);
            // v255.m128d_f64[1] = *(v243 - 1);
            l.v256 = ((l.v245 as i64) as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v260 = ((l.v246 as i64) as i128);
            l.v261 = (0_i64 as i128);
            l.v262 = (0_i64 as i128);
            l.v263 = (0_i64 as i128);
            l.v264 = ((l.v244 as i64) as i128);
            l.v246 = (0_i64 as i128);
            l.v265 = ((l.v249 as i64) as i128);
            l.v266 = (0_i64 as i128);
            // v260.m128d_f64[0] = *(v243 - 20);
            l.v267 = (0_i64 as i128);
            // v252.m128d_f64[0] = *(v243 - 18);
            l.v268 = (0_i64 as i128);
            l.v269 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v270 = (0_i64 as i128);
            l.v271 = (0_i64 as i128);
            // v260.m128d_f64[1] = *(v243 - 14);
            // v269.m128d_f64[0] = *(v243 - 8);
            // v269.m128d_f64[1] = *(v243 - 2);
            // v252.m128d_f64[1] = *(v243 - 12);
            l.v249 = (0_i64 as i128);
            // v271.m128d_f64[0] = *(v243 - 6);
            // v271.m128d_f64[1] = *v243;
            l.v272 = ((l.v247 as i64) as i128);
            l.v273 = (0_i64 as i128);
            l.v274 = (0_i64 as i128);
            l.v275 = (0_i64 as i128);
            l.v247 = (0_i64 as i128);
            l.v276 = ((l.v248 as i64) as i128);
            l.v277 = (0_i64 as i128);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v248 = (0_i64 as i128);
            l.v280 = (0_i64 as i128);
            l.v281 = (0_i64 as i128);
            l.v282 = ((l.v250 as i64) as i128);
            l.v283 = (0_i64 as i128);
            l.v284 = (0_i64 as i128);
            l.v250 = (0_i64 as i128);
            l.v285 = ((l.v251 as i64) as i128);
            l.v286 = (0_i64 as i128);
            l.v287 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            l.v243 = (l.v243 as i64).wrapping_add(24_i64);
            l.v6 = ((l.v6 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v6 as i64) != 0_i64) { 69 } else { 70 });
        }
        70 => {
            l.v288 = (0_i64 as i128);
            l.v289 = (0_i64 as i128);
            l.v290 = (0_i64 as i128);
            l.v291 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            l.v293 = (0_i64 as i128);
            // v291.m128d_f64[0] = fmin(v291.m128d_f64[0], v290.m128d_f64[0]);
            l.v294 = (0_i64 as i128);
            l.v295 = (0_i64 as i128);
            l.v296 = (0_i64 as i128);
            l.v297 = (0_i64 as i128);
            l.v298 = (0_i64 as i128);
            l.v299 = (0_i64 as i128);
            l.v300 = (0_i64 as i128);
            // v298.m128d_f64[0] = fmin(v298.m128d_f64[0], v297.m128d_f64[0]);
            l.v301 = (0_i64 as i128);
            l.v302 = (0_i64 as i128);
            l.v303 = (0_i64 as i128);
            l.v304 = (0_i64 as i128);
            l.v305 = (0_i64 as i128);
            l.v306 = (0_i64 as i128);
            l.v307 = (0_i64 as i128);
            // v305.m128d_f64[0] = fmax(v305.m128d_f64[0], v304.m128d_f64[0]);
            l.v308 = (0_i64 as i128);
            l.v309 = (0_i64 as i128);
            l.v310 = (0_i64 as i128);
            l.v311 = (0_i64 as i128);
            l.v312 = (0_i64 as i128);
            l.v313 = (0_i64 as i128);
            l.v314 = (0_i64 as i128);
            // v312.m128d_f64[0] = fmax(v312.m128d_f64[0], v311.m128d_f64[0]);
            l.v82 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            return Some(72);
        }
        71 => {
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = l.v79;
            return Some(72);
        }
        72 => {
            l.v485 = l.v77;
            l.v486 = (l.v41 as u64);
            l.v430 = l.v79;
            return Some(73);
        }
        73 => {
            l.v315 = ((l.v81 as i64) as i128);
            // v316.m128d_f64[0] = *(double *)v83;
            // v316.m128d_f64[1] = *(double *)(v83 + 16);
            l.v317 = (0_i64 as i128);
            l.v318 = ((l.v82 as i64) as i128);
            l.v319 = (0_i64 as i128);
            l.v320 = (0_i64 as i128);
            l.v321 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v322 = (0_i64 as i128);
            l.v323 = (0_i64 as i128);
            l.v324 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v83 = (l.v83 as i64).wrapping_add(48_i64);
            return Some(if (l.v83 != (l.v79.wrapping_add(l.v472))) { 73 } else { 74 });
        }
        74 => {
            l.v325 = (0_i64 as i128);
            l.v326 = (0_i64 as i128);
            // v325.m128d_f64[1] = *(double *)(v420 + 512);
            // v327.m128d_f64[1] = v76.m128d_f64[1];
            l.v328 = (0_i64 as i128);
            l.v329 = (0_i64 as i128);
            l.v330 = (0_i64 as i128);
            l.v331 = (0_i64 as i128);
            l.v332 = (0_i64 as i128);
            // v326.m128d_f64[1] = *(double *)(v420 + 536);
            l.v333 = (0_i64 as i128);
            l.v334 = (0_i64 as i128);
            l.v335 = (0_i64 as i128);
            l.v493 = (0_i64 as i128);
            l.v468 = ((l.v332 as i64) as i128);
            l.v336 = (0_i64 as i128);
            l.v337 = (0_i64 as f64);
            l.v438 = ((l.v336 as i64) as i128);
            l.v338 = (0_i64 as i128);
            l.v339 = (0_i64 as i128);
            l.v340 = (0_i64 as i128);
            l.v341 = (0_i64 as i128);
            // v338.m128d_f64[0] = fmin(v338.m128d_f64[0], v339.m128d_f64[0]);
            l.v342 = (0_i64 as i128);
            // v342.m128d_f64[0] = fmin(v342.m128d_f64[0], 1.0);
            // v327.m128d_f64[0] = v76.m128d_f64[0] * v342.m128d_f64[0];
            l.v479 = ((l.v342 as i64) as i128);
            // v339.m128d_f64[1] = v455.m128d_f64[1];
            // v339.m128d_f64[0] = v455.m128d_f64[0] * v342.m128d_f64[0];
            l.v455 = ((l.v339 as i64) as i128);
            l.v481 = ((l.v327 as i64) as u128);
            l.v346 = (0_i64 as f64);
            l.v347 = (l.v346 as i64);
            return Some(if ((l.v346 as i64) < 0_i64) { 75 } else { 76 });
        }
        75 => {
            l.v347 = 0_i64;
            return Some(76);
        }
        76 => {
            return Some(if ((l.v346 as i64) > 0_i64) { 77 } else { 78 });
        }
        77 => {
            l.v347 = -1_i64;
            return Some(78);
        }
        78 => {
            l.v454 = l.v347;
            l.v350 = (0_i64 as f64);
            l.v351 = (l.v350 as i64);
            return Some(if ((l.v350 as i64) < 0_i64) { 79 } else { 80 });
        }
        79 => {
            l.v351 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part2(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if ((l.v350 as i64) > 0_i64) { 81 } else { 82 });
        }
        81 => {
            l.v351 = -1_i64;
            return Some(82);
        }
        82 => {
            l.v461 = (0_i64 as f64);
            l.v352 = ((4_i64.wrapping_mul((l.v351.wrapping_mul(l.v347)))) as u64);
            l.v201 = ((16_i64.wrapping_mul((l.v351.wrapping_mul(l.v347)))) as u64);
            return Some(if (((l.v201 as i64) > 9223372036854775804_i64) || ((l.v352 as i64) > 4611686018427387903_i64)) { 83 } else { 84 });
        }
        83 => {
            panic!("capacity overflow");
            return Some(84);
        }
        84 => {
            l.v458 = l.v351;
            l.v471 = (4_i64.wrapping_mul((l.v351.wrapping_mul(l.v347))));
            l.v483 = ((l.v46 as i64) & 0xFF_i64);
            l.v484 = ((16_i64.wrapping_mul((l.v351.wrapping_mul(l.v347)))) as u64);
            return Some(if ((l.v201 as i64) != 0_i64) { 85 } else { 90 });
        }
        85 => {
            l.v353 = 0_i64;
            l.v354 = l.v430;
            return Some(if (l.v353 == 0_i64) { 86 } else { 89 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            panic!("allocation failed");
            return Some(105);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v444 = l.v353;
            l.v419 = (0_i64 != 0_i64);
            l.v355 = (0_i64 as f64);
            return Some(91);
        }
        90 => {
            l.v444 = 0_i64;
            l.v419 = (1_i64 != 0_i64);
            l.v355 = (0_i64 as f64);
            l.v354 = l.v430;
            return Some(91);
        }
        91 => {
            // v356.m128d_f64[1] = v479.m128d_f64[1];
            l.v490 = (0_i64 as f64);
            // v356.m128d_f64[0] = v479.m128d_f64[0] * 3.0 * 0.5;
            l.v479 = ((l.v356 as i64) as i128);
            l.v502 = (0_i64 as i128);
            l.v440 = (4497100316401790189_i64 as i128);
            l.v446 = (1046799589_i64 as u32);
            l.v357 = 0_i64;
            l.v358 = l.v447;
            l.v459 = l.v347;
            return Some(92);
        }
        92 => {
            l.v368 = (((({ let _d = (l.v490 as i64); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(0_i64)).wrapping_div(_d) } }).wrapping_mul((0_i64.wrapping_neg()))).wrapping_add(0_i64)) as f64);
            l.v369 = (0_i64.wrapping_shr((52_i64 as u32)));
            return Some(if (((0_i64.wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 93 } else { 94 });
        }
        93 => {
            l.v370 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v368 as i64).wrapping_div(_d) } }) as f32);
            // sub_10C24C0((char *)v447 + 4, 220.0, 0.25, v370, COERCE_DOUBLE(1065353216));
            l.v355 = (0_i64 as f64);
            return Some(94);
        }
        94 => {
            l.v371 = ((l.v369 & 2047_i64) as u64);
            l.v424 = (0_i64 != 0_i64);
            l.v453 = (0_i64 as i128);
            return Some(if ((l.v371 as i64) < 2047_i64) { 95 } else { 96 });
        }
        95 => {
            l.v446 = ((((0_i64 as u64) >> 32) as i64) as u32);
            return Some(96);
        }
        96 => {
            l.v372 = l.v358;
            l.v373 = (0_i64 as f64);
            l.v374 = (((0_i64.wrapping_sub(((l.v373 as i64).wrapping_sub(0_i64)))).wrapping_mul(0_i64)) as f64);
            l.v375 = (((0_i64.wrapping_add(((l.v373 as i64).wrapping_sub(0_i64)))).wrapping_mul(0_i64)) as f64);
            l.v376 = (0_i64 as f64);
            l.v377 = (((0_i64.wrapping_sub(((l.v376 as i64).wrapping_sub(0_i64)))).wrapping_mul((l.v355 as i64))) as f64);
            l.v378 = (((0_i64.wrapping_add(((l.v376 as i64).wrapping_sub(0_i64)))).wrapping_mul((l.v355 as i64))) as f64);
            // *(_OWORD *)v447 = xmmword_1FA5CC0;
            l.v379 = (((l.v374 as i64).wrapping_sub(0_i64)) as f64);
            l.v380 = (((l.v377 as i64).wrapping_sub(0_i64)) as f64);
            // *((_QWORD *)&v381 + 1) = *(_QWORD *)&v479.m128d_f64[1];
            // *(double *)&v381 = v479.m128d_f64[0] + v375;
            // *((_QWORD *)&v382 + 1) = *(_QWORD *)&v479.m128d_f64[1];
            // *((_QWORD *)&v383 + 1) = *(_QWORD *)&v479.m128d_f64[1];
            // v482.m128d_f64[0] = v374;
            // v456.m128d_f64[0] = v375;
            l.v384 = (((l.v375 as i64).wrapping_sub(0_i64)) as f64);
            // v469.m128d_f64[0] = v378;
            l.v491 = ((l.v377 as i64) as f64);
            return Some(if (((0_i64.wrapping_add((l.v374 as i64))) >= (l.v384 as i64)) || ((0_i64.wrapping_add((l.v377 as i64))) >= ((l.v378 as i64).wrapping_sub(0_i64)))) { 97 } else { 98 });
        }
        97 => {
            l.v359 = l.v444;
            l.v360 = l.v444;
            l.v361 = l.v471;
            l.v362 = l.v471;
            l.v363 = l.v459;
            l.v364 = l.v459;
            l.v365 = l.v458;
            l.v366 = l.v458;
            return Some(99);
        }
        98 => {
            l.v359 = l.v444;
            l.v361 = l.v471;
            l.v363 = l.v459;
            l.v365 = l.v458;
            l.v495 = ((l.v381 as i64) as i128);
            l.v473 = (((l.v374 as i64).wrapping_sub(0_i64)) as f64);
            l.v489 = ((l.v384 as i64) as f64);
            // *(double *)&v385 = v479.m128d_f64[0] + v377;
            l.v494 = ((l.v385 as i64) as i128);
            l.v460 = (((l.v378 as i64).wrapping_sub(0_i64)) as f64);
            // *(double *)&v382 = v479.m128d_f64[0] + v378;
            l.v500 = ((l.v382 as i64) as i128);
            // *(double *)&v383 = v479.m128d_f64[0] + v374;
            l.v501 = ((l.v383 as i64) as i128);
            // sub_62ACD0(v444, v471, v459, v458, v372, v379, v380);
            // sub_62ACD0(v444, v361, v363, v365, v372, v473, v460);
            // sub_62ACD0(v444, v361, v363, v365, v372, v473, *(double *)&v494);
            l.v360 = l.v444;
            l.v362 = l.v361;
            l.v364 = l.v363;
            l.v366 = l.v365;
            l.v379 = ((l.v489 as i64) as f64);
            l.v380 = (0_i64 as f64);
            return Some(99);
        }
        99 => {
            // sub_62ACD0(v360, v362, v364, v366, v372, v379, v380);
            l.v367 = (0_i64 as i128);
            l.v440 = (0_i64 as i128);
            // v447[0] = (void *)v440.m128i_i64[0];
            // v447[1] = (void *)(v446 | 0x3F80000000000000LL);
            // sub_62ACD0(v359, v361, v363, v365, v372, v482.m128d_f64[0], v491);
            l.v357 = (l.v357 as i64).wrapping_add(48_i64);
            l.v355 = (0_i64 as f64);
            l.v358 = l.v372;
            l.v354 = l.v430;
            return Some(if (l.v472 != l.v357) { 92 } else { 100 });
        }
        100 => {
            l.v386 = ((l.v484 as i64) as u64);
            l.v201 = (((l.v484 as i64).wrapping_shr((2_i64 as u32))) as u64);
            return Some(if ((l.v484 as i64) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            l.v390 = 0_i64;
            l.v387 = (0_i64.wrapping_add(1_i64));
            l.v388 = l.v457;
            return Some(119);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v387 = 0_i64;
            l.v388 = l.v457;
            return Some(if (l.v387 == 0_i64) { 104 } else { 107 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            panic!("allocation failed");
            // sub_62ACD0(v415, v416, v413, v414, v417, v412, v418);
            return None;
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if (((l.v386 as i64) >= 16_i64) && ((l.v387 >= (l.v444.wrapping_add(((l.v386 as i64) & -4_i64)))) || (0_i64 <= l.v444))) { 108 } else { 114 });
        }
        108 => {
            l.v389 = ((l.v201 as i64) & 4611686018427387900_i64);
            l.v410 = 0_i64;
            return Some(109);
        }
        109 => {
            l.v411 = (0_i64 as i128);
            // *(_DWORD *)&v387[v410] = (unsigned __int8)(int)fminf(255.0, fmaxf(0.0, v411.m128_f32[0])) | ((unsigned __int8)(int)fminf( 255.0, fmaxf( 0...
            l.v410 = (l.v410 as i64).wrapping_add(4_i64);
            return Some(if (l.v389 != l.v410) { 109 } else { 110 });
        }
        110 => {
            return Some(if ((l.v201 as i64) == l.v389) { 111 } else { 113 });
        }
        111 => {
            return Some(118);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(115);
        }
        114 => {
            l.v389 = 0_i64;
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            // v387[v389] = (int)fminf( 255.0, fmaxf(0.0, (float)(fminf(1.0, fmaxf(0.0, v444[v389])) * 255.0) + 0.5));
            l.v389 = (l.v389 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v201 as i64) != l.v389) { 116 } else { 117 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v390 = (l.v201 as i64);
            return Some(119);
        }
        119 => {
            // ptr[0] = (void *)v201;
            // ptr[1] = v387;
            l.v449 = l.v390;
            // *(_QWORD *)&v475 = &v445;
            // *((_QWORD *)&v475 + 1) = sub_35E860;
            // sub_30D440(v447, &unk_201E1D5, &v475);
            l.v391 = 0_i64;
            l.v392 = (l.v388.wrapping_add(48_i64));
            l.v393 = 0_i64;
            l.v78 = (0_i64 as i32);
            return Some(if (l.v393 != 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part3(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            // free(v391);
            return Some(121);
        }
        121 => {
            l.v20 = l.v433;
            return Some(if (0_i64 >= 3_i64) { 122 } else { 127 });
        }
        122 => {
            // *(_QWORD *)&v475 = &v445;
            // *((_QWORD *)&v475 + 1) = sub_35E860;
            // *(_QWORD *)&v476 = &v454;
            // *((_QWORD *)&v476 + 1) = sub_35E860;
            l.v477 = 0_i64;
            // v478 = sub_35E860;
            // v447[6] = &dword_0 + 3;
            // v447[7] = aKrAppPlayIomin;
            // v447[8] = &dword_14 + 3;
            // v447[10] = &unk_201E1E3;
            // v447[11] = &v475;
            // v447[0] = nullptr;
            // v447[1] = aKrAppPlayIomin;
            // *(_OWORD *)&v447[2] = 0x17u;
            // v447[4] = aCratesKrAppSrc_11;
            // v447[5] = &qword_20 + 3;
            // v447[9] = (void *)0x10D00000001LL;
            // v394 = (void (__fastcall **)(void *, void **))&unk_31FB288;
            return Some(if (0_i64 == 2_i64) { 123 } else { 124 });
        }
        123 => {
            // v394 = (void (__fastcall **)(void *, void **))off_32859D8;
            return Some(124);
        }
        124 => {
            l.v395 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 125 } else { 126 });
        }
        125 => {
            l.v395 = 0_i64;
            return Some(126);
        }
        126 => {
            // v394[4](v395, v447);
            return Some(127);
        }
        127 => {
            l.v396 = (9_i64.wrapping_mul(0_i64));
            l.v25 = l.v420;
            // *(_QWORD *)(v420 + 8 * v396) = 1;
            // *(_QWORD *)&v29.m128d_f64[0] = v468.m128_u64[0];
            // *(__m128 *)(v420 + 8 * v396 + 8) = v468;
            l.v39 = ((l.v493 as i64) as i128);
            // *(__m128d *)(v420 + 8 * v396 + 24) = v493;
            // *(_QWORD *)(v420 + 8 * v396 + 40) = v485;
            // *(_DWORD *)(v420 + 8 * v396 + 48) = v483;
            // *(_DWORD *)(v420 + 8 * v396 + 52) = v487;
            l.v51 = ((l.v486 as i64) as u64);
            // *(_DWORD *)(v420 + 8 * v396 + 56) = v486;
            // *(_DWORD *)(v420 + 8 * v396 + 64) = v78;
            return Some(if (!((l.v419 as i64) != 0_i64)) { 128 } else { 129 });
        }
        128 => {
            // free(v444);
            l.v39 = ((l.v493 as i64) as i128);
            return Some(129);
        }
        129 => {
            l.v75 = 0_i64;
            l.v52 = l.dest;
            l.v69 = l.v470;
            return Some(130);
        }
        130 => {
            return Some(if (l.v75 == 0_i64) { 131 } else { 304 });
        }
        131 => {
            // v20[2] = -1;
            l.v397 = (0_i64 as i128);
            // v397.m128d_f64[0] = v397.m128d_f64[0] * 0.5;
            // v398.m128d_f64[0] = v450->m128d_f64[0];
            // v398.m128d_f64[1] = v450[1].m128d_f64[0];
            l.v399 = (0_i64 as i128);
            // v400.m128d_f64[0] = *v451;
            // v400.m128d_f64[1] = v451[2];
            l.v401 = (0_i64 as i128);
            l.v402 = (0_i64 as i128);
            l.v403 = (0_i64 as i128);
            l.v404 = (0_i64 as i128);
            l.v405 = (0_i64 as i32);
            l.v406 = (0_i64 as i128);
            // *(_OWORD *)&v447[3] = v69[1];
            // *(_OWORD *)&v447[1] = v406;
            l.v407 = 0_i64;
            return Some(if (l.v407 == 0_i64) { 132 } else { 133 });
        }
        132 => {
            l.v431 = ((l.v404 as i64) as i128);
            l.v442 = ((l.v405 as i64) as i32);
            // sub_1DD8A0(v20 + 40);
            l.v405 = ((l.v442 as i64) as i32);
            l.v404 = ((l.v431 as i64) as i128);
            return Some(133);
        }
        133 => {
            l.v408 = 0_i64;
            l.v409 = (208_i64.wrapping_mul(l.v407));
            // *(_QWORD *)(v408 + v409) = 0x8000000000000003LL;
            // memcpy: qmemcpy((void *)(v408 + v409 + 8), v447, 40);
            // *(_DWORD *)(v408 + v409 + 48) = v78;
            // *(_OWORD *)(v408 + v409 + 52) = xmmword_1FA5CD0;
            // *(__m128d *)(v408 + v409 + 68) = v404;
            // *(_DWORD *)(v408 + v409 + 84) = v405;
            // v20[42] = v407 + 1;
            // ++v20[57];
            l.v69 = l.v470;
            return Some(if ((l.v464 as i64) == 0_i64) { 134 } else { 299 });
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if (0_i64 != 0_i64) { 136 } else { 141 });
        }
        136 => {
            l.v104 = (0_i64 as u64);
            return Some(if ((l.v104 as i64) != 0_i64) { 137 } else { 140 });
        }
        137 => {
            l.v105 = 0_i64;
            return Some(if ((l.v105 >= 0_i64) && (l.v105 < (l.v104 as i64))) { 138 } else { 139 });
        }
        138 => {
            l.v106 = (0_i64.wrapping_add((48_i64.wrapping_mul(l.v105))));
            // v447[0] = v52;
            // v447[1] = v106;
            // v447[3] = (void *)0x3F80000000000000LL;
            // v447[2] = (void *)0x3F8000003F800000LL;
            // LOBYTE(v447[4]) = 0;
            // sub_62B180(&v450, v52, v106, &v447[2]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if ((0_i64 != 0_i64) || (0_i64 != 0_i64)) { 142 } else { 153 });
        }
        142 => {
            l.v107 = 0_i64;
            return Some(if (l.v107 != 0_i64) { 143 } else { 152 });
        }
        143 => {
            l.v108 = 0_i64;
            l.v109 = (56_i64.wrapping_mul(l.v107));
            l.v110 = (0_i64 as i32);
            return Some(144);
        }
        144 => {
            return Some(if (0_i64 == 0_i64) { 145 } else { 150 });
        }
        145 => {
            l.v111 = 4504871235107024366_i64;
            return Some(if (0_i64 == (l.v110 as i64)) { 146 } else { 147 });
        }
        146 => {
            l.v111 = 4545986450201805957_i64;
            return Some(147);
        }
        147 => {
            l.v112 = 4575657222457296005_i64;
            return Some(if (0_i64 == (l.v110 as i64)) { 148 } else { 149 });
        }
        148 => {
            l.v112 = 4575657222472987636_i64;
            return Some(149);
        }
        149 => {
            // v447[0] = dest;
            // v447[1] = (void *)v108;
            // v447[3] = (void *)v112;
            // v447[2] = (void *)v111;
            // LOBYTE(v447[4]) = 0;
            // sub_62B180(&v450, dest, v108, &v447[2]);
            return Some(150);
        }
        150 => {
            l.v108 = (l.v108 as i64).wrapping_add(56_i64);
            l.v109 = (l.v109 as i64).wrapping_sub(56_i64);
            return Some(if (l.v109 != 0_i64) { 144 } else { 151 });
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if (0_i64 != 0_i64) { 154 } else { 159 });
        }
        154 => {
            l.v113 = 0_i64;
            return Some(if (l.v113 != 0_i64) { 155 } else { 158 });
        }
        155 => {
            l.v114 = 0_i64;
            l.v115 = (48_i64.wrapping_mul(l.v113));
            return Some(156);
        }
        156 => {
            l.v116 = (l.v114.wrapping_add(48_i64));
            // v447[0] = dest;
            // v447[1] = v114;
            // v447[2] = (void *)0x3F8000003F800000LL;
            // v447[3] = (void *)0x3F80000000000000LL;
            // LOBYTE(v447[4]) = 0;
            // sub_62B180(&v450, dest, v114, &v447[2]);
            l.v114 = l.v116;
            l.v115 = (l.v115 as i64).wrapping_sub(48_i64);
            return Some(if (l.v115 != 0_i64) { 156 } else { 157 });
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if (0_i64 != 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part4(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v117 = 0_i64;
            return Some(if (l.v117 != 0_i64) { 161 } else { 166 });
        }
        161 => {
            l.v118 = 0_i64;
            l.v119 = (56_i64.wrapping_mul(l.v117));
            l.v120 = (0_i64 as i32);
            return Some(162);
        }
        162 => {
            l.v122 = 4565484386272402396_i64;
            l.v123 = (4575657222471408604_i64 as u64);
            return Some(if (0_i64 == 1_i64) { 163 } else { 164 });
        }
        163 => {
            l.v124 = (0_i64 as i128);
            l.v125 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v123 = (0_i64 as u64);
            return Some(164);
        }
        164 => {
            l.v121 = (l.v118.wrapping_add(14_i64));
            // v447[0] = dest;
            // v447[1] = v118;
            // v447[2] = (void *)v122;
            // v447[3] = (void *)v123;
            // LOBYTE(v447[4]) = 0;
            // sub_62B180(&v450, dest, v118, &v447[2]);
            l.v118 = l.v121;
            l.v119 = (l.v119 as i64).wrapping_sub(56_i64);
            return Some(if (l.v119 != 0_i64) { 162 } else { 165 });
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v428 = (0_i64 as f64);
            l.v445 = ((0_i64.wrapping_mul((l.v428 as i64))) as f64);
            l.v126 = (0_i64 as i32);
            return Some(if (0_i64 != 0_i64) { 168 } else { 169 });
        }
        168 => {
            l.v454 = (((l.v454 as i64) & 0xFFFF_FFFF_i64) | ((l.v463 as i64).wrapping_shl(32)));
            l.v126 = (1_i64 as i32);
            return Some(169);
        }
        169 => {
            l.v454 = (((l.v454 as i64) & !0xFFFF_FFFF_i64) | ((l.v126 as i64) & 0xFFFF_FFFF_i64));
            l.v467 = ((l.v432 as i64) as u32);
            l.v461 = ((l.v428 as i64) as f64);
            // v447[0] = &v450;
            // v447[1] = &v467;
            // v447[2] = &v461;
            // v447[3] = &v454;
            // v447[4] = &v445;
            // ptr[0] = nullptr;
            // ptr[1] = &byte_4;
            l.v449 = 0_i64;
            l.v127 = l.v420;
            l.v128 = 0_i64;
            return Some(if (l.v128 != 0_i64) { 170 } else { 209 });
        }
        170 => {
            l.v129 = 0_i64;
            // LODWORD(_R14) = ~_mm_movemask_epi8(_mm_load_si128(v129));
            l.v131 = (l.v129.wrapping_add(1_i64));
            l.v132 = (0_i64 as f64);
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(if true { 173 } else { 174 });
        }
        173 => {
            l.si128 = (0_i64 as i128);
            l.v129 = (l.v129 as i64).wrapping_sub(32_i64);
            l.v131 = (l.v131 as i64).wrapping_add(1_i64) as i64;
            // LODWORD(_R14) = _mm_movemask_epi8(si128);
            return Some(172);
        }
        174 => {
            // __asm { tzcnt   ecx, r14d }
            l.v135 = (0_i64.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            l.v136 = ((0_i64.wrapping_sub((l.v132 as i64))) as f64);
            // *(v135 - 3) = v136;
            return Some(if ((l.v136 as i64) <= 0_i64) { 175 } else { 178 });
        }
        175 => {
            l.v137 = (0_i64 as i32);
            l.v138 = l.v449;
            return Some(if (l.v449 == 0_i64) { 176 } else { 177 });
        }
        176 => {
            l.v437 = ((l.v132 as i64) as f64);
            // sub_24FC00(ptr);
            l.v132 = ((l.v437 as i64) as f64);
            return Some(177);
        }
        177 => {
            // *((_DWORD *)ptr[1] + (_QWORD)v138) = v137;
            l.v449 = (l.v138.wrapping_add(1_i64));
            l.v127 = l.v420;
            return Some(178);
        }
        178 => {
            // _R14 = (unsigned int)_R14 & ((_DWORD)_R14 - 1);
            l.v128 = (l.v128 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v128 != 0_i64) { 171 } else { 179 });
        }
        179 => {
            l.v139 = 0_i64;
            l.v140 = 0_i64;
            return Some(if (l.v449 != 0_i64) { 180 } else { 206 });
        }
        180 => {
            l.v141 = (0_i64.wrapping_add((4_i64.wrapping_mul(l.v449))));
            l.v142 = 0_i64;
            l.v143 = 0_i64;
            l.v144 = 0_i64;
            l.v145 = 0_i64;
            // _R10 = (char *)ptr[1];
            return Some(181);
        }
        181 => {
            l.v156 = (0_i64 as i32);
            l.v149 = ((((-1065810590584100411_i64.wrapping_mul(0_i64)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            // _R10 += 4;
            l.v157 = (0_i64 as i128);
            l.v158 = (0_i64 as i128);
            return Some(182);
        }
        182 => {
            return Some(if true { 183 } else { 191 });
        }
        183 => {
            l.v146 = ((l.v144 & (l.v149 as i64)) as u64);
            l.v147 = (0_i64 as i128);
            // _R12D = _mm_movemask_epi8(_mm_cmpeq_epi8(v147, v158));
            return Some(if (0_i64 != 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(191);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            // _R14 = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v147, (__m128i)-1LL));
            return Some(if (0_i64 != 0_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(204);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v149 = ((l.i.wrapping_add(((l.v146 as i64).wrapping_add(16_i64)))) as u64);
            return Some(182);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if true { 193 } else { 200 });
        }
        193 => {
            // __asm { tzcnt   r14d, r12d }
            // _R14 = v144 & (v146 + _R14);
            return Some(if ((l.v156 as i64) == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(200);
        }
        195 => {
            return Some(196);
        }
        196 => {
            // _R14 = (unsigned int)(_R12D - 1);
            // LOWORD(_R14) = _R12D & (_R12D - 1);
            // _R12D = _R14;
            l.v127 = l.v420;
            return Some(if (0_i64 == 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(187);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(192);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part5(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v151 = (l.v144 & (0_i64.wrapping_sub(16_i64)));
            // _BitScanReverse( &v152, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)(v143 + v151)), (__m128i)-1LL)));
            // _EBP = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)(v143 + _R14)), (__m128i)-1LL)) | 0x10000;
            // __asm { tzcnt   ebp, ebp }
            l.v155 = (128_i64 as i8);
            return Some(if ((((l.v152 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 201 } else { 202 });
        }
        201 => {
            l.v145 = (l.v145 as i64).wrapping_add(1_i64) as i64;
            l.v127 = l.v420;
            // *(_QWORD *)(v420 + 472) = v145;
            l.v155 = (-1_i64 as i8);
            return Some(203);
        }
        202 => {
            l.v127 = l.v420;
            return Some(203);
        }
        203 => {
            // *(_BYTE *)(v143 + _R14) = v155;
            // *(_BYTE *)(v143 + v151 + 16) = v155;
            // *(_QWORD *)(v127 + 480) = --v142;
            return Some(204);
        }
        204 => {
            // ;
            return Some(if (0_i64 != l.v141) { 181 } else { 205 });
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(if (l.v139 != 0_i64) { 207 } else { 208 });
        }
        207 => {
            // free(v140);
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v159 = 0_i64;
            l.v160 = l.dest;
            l.v161 = ((l.v432 as i64) as u32);
            return Some(if (l.v159 != 0_i64) { 210 } else { 267 });
        }
        210 => {
            l.v162 = 0_i64;
            l.v163 = (l.v162.wrapping_add((48_i64.wrapping_mul(l.v159))));
            l.v164 = (0_i64 as i32);
            return Some(211);
        }
        211 => {
            l.v165 = 0_i64;
            return Some(if (((l.v164 as i64) == l.v165) && (l.v165 != 0_i64)) { 212 } else { 216 });
        }
        212 => {
            return Some(if ((0_i64 == 0_i64) || (0_i64 != 0_i64)) { 213 } else { 215 });
        }
        213 => {
            return Some(265);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(264);
        }
        216 => {
            l.v166 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 217 } else { 224 });
        }
        217 => {
            return Some(if (((l.v166 as i64) == 0_i64) || (0_i64 != 0_i64)) { 218 } else { 220 });
        }
        218 => {
            return Some(265);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if (((l.v432 as i64) != 0_i64) && ((l.v164 as i64) == 2_i64)) { 221 } else { 223 });
        }
        221 => {
            return Some(229);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(263);
        }
        224 => {
            return Some(if (((l.v166 as i64) == 0_i64) || (0_i64 != 0_i64)) { 225 } else { 227 });
        }
        225 => {
            return Some(265);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v161 as i64) != 0_i64) { 228 } else { 262 });
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if (0_i64 != 0_i64) { 230 } else { 260 });
        }
        230 => {
            l.v167 = ((((-1065810590584100411_i64.wrapping_mul(0_i64)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            l.v170 = (0_i64 as i128);
            l.v171 = (0_i64 as i128);
            return Some(231);
        }
        231 => {
            return Some(if true { 232 } else { 240 });
        }
        232 => {
            l.v173 = ((l.v169 & (l.v167 as i64)) as u64);
            l.v174 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v174, v171));
            return Some(if (0_i64 != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(240);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if (0_i64 != 0_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(265);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v167 = ((l.j.wrapping_add(((l.v173 as i64).wrapping_add(16_i64)))) as u64);
            return Some(231);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part6(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(if true { 242 } else { 249 });
        }
        242 => {
            // __asm { tzcnt   r10d, r8d }
            // _R10 = (char *)(32 * (v169 & (unsigned __int64)&_R10[v173]));
            l.v176 = (l.v168.wrapping_sub(0_i64));
            return Some(if (0_i64 == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(249);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v177 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v177 = ((((l.v177 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as i32);
            // _R8D = v177;
            l.v161 = ((l.v432 as i64) as u32);
            return Some(if ((l.v177 as i64) == 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(236);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(241);
        }
        249 => {
            // v453.m128i_i64[0] = *(_QWORD *)(v176 - 24);
            l.v178 = (0_i64 as i128);
            // v178.m128d_f64[0] = v178.m128d_f64[0] * 0.5;
            // v179.m128d_f64[0] = v450->m128d_f64[0];
            // v179.m128d_f64[1] = v450[1].m128d_f64[0];
            // v180.m128d_f64[0] = *v451;
            // v180.m128d_f64[1] = v451[2];
            l.v456 = (0_i64 as i128);
            // sub_1125FB0(v160);
            l.v181 = (0_i64 as i128);
            l.v182 = l.v433;
            l.v183 = (0_i64 as i128);
            l.v184 = (0_i64 as i128);
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i128);
            // *((__m128 *)v433 + 10) = _mm_add_ps( _mm_movehl_ps(v186, v184), _mm_movelh_ps(v184, v186));
            // _mm_storel_ps( (double *)v182 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v185, (__m128d)v185), v185), (__m128)*((unsig...
            // v185.m128_f32[0] = *(double *)v453.m128i_i64 / 2000.0;
            // *((float *)v433 + 68) = fminf(1.0, fmaxf(0.0, v185.m128_f32[0]));
            // *((_DWORD *)v433 + 69) = 1065353216;
            return Some(if (0_i64 != 0_i64) { 250 } else { 253 });
        }
        250 => {
            l.v182 = l.v433;
            return Some(if (0_i64 != 0_i64) { 251 } else { 252 });
        }
        251 => {
            // free(*((void **)v433 + 12));
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            // *((_DWORD *)v182 + 16) = 0;
            // *(_QWORD *)(v182 + 76) = 0x3F8000003E848485LL;
            // *(_QWORD *)(v182 + 68) = 0x3E8484853F6DEDEELL;
            return Some(if (0_i64 != 0_i64) { 254 } else { 257 });
        }
        254 => {
            l.v182 = l.v433;
            return Some(if (0_i64 != 0_i64) { 255 } else { 256 });
        }
        255 => {
            // free(*((void **)v433 + 18));
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            // *((_DWORD *)v182 + 28) = 0;
            // *(_OWORD *)(v433 + 116) = xmmword_1FA43F0;
            // *((_QWORD *)v182 + 51) = 0;
            l.v187 = ((l.v445 as i64) as f32);
            // sub_112CE80( dest, 0, 0.0, 0.0, v187, COERCE_DOUBLE((unsigned __int64)LODWORD(v187)), 0.0, 0.0, 6.2831855);
            // sub_1128BC0(dest);
            // sub_1128E00(dest);
            l.v194 = 0_i64;
            return Some(if (l.v194 == 0_i64) { 258 } else { 259 });
        }
        258 => {
            // sub_1DDCD0(v182 + 392, v188, v189, v190, v191, v192, v193);
            return Some(259);
        }
        259 => {
            // *(_DWORD *)(*((_QWORD *)v182 + 50) + 28 * v194) = 4;
            // *((_QWORD *)v182 + 51) = v194 + 1;
            l.v160 = l.dest;
            // sub_1127620(dest);
            l.v161 = ((l.v432 as i64) as u32);
            return Some(260);
        }
        260 => {
            return Some(265);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            // sub_62B650( v447, v160, v165, *(unsigned int *)(v162 + 32), 0, *(double *)v162, *(double *)(v162 + 16), *(double *)(v162 + 24));
            return Some(265);
        }
        265 => {
            l.v162 = (l.v162 as i64).wrapping_add(48_i64);
            return Some(if (l.v162 != l.v163) { 211 } else { 266 });
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if (0_i64 != 0_i64) { 268 } else { 288 });
        }
        268 => {
            l.v195 = l.v433;
            return Some(if ((l.v161 as i64) == 1_i64) { 269 } else { 287 });
        }
        269 => {
            // sub_62B650( v447, v160, 0, 0xFFFFFFFFLL, 1, *(double *)(v127 + 288), *(double *)(v127 + 304), *(double *)(v127 + 312));
            return Some(270);
        }
        270 => {
            // sub_1125FB0(v160);
            // *((_QWORD *)v195 + 51) = 0;
            l.v196 = (((l.v488 as i64).wrapping_add(((0_i64.wrapping_neg()).wrapping_mul((l.v428 as i64))))) as f32);
            // sub_112CE80( v160, 0, 0.0, 0.0, v196, COERCE_DOUBLE((unsigned __int64)LODWORD(v196)), 0.0, 0.0, 6.2831855);
            return Some(if ((0_i64 != 0_i64) && (0_i64 != 0_i64)) { 271 } else { 272 });
        }
        271 => {
            // free(*((void **)v195 + 18));
            return Some(272);
        }
        272 => {
            // *((_DWORD *)v195 + 28) = 0;
            // *(_QWORD *)(v195 + 124) = 0x3F59999A3DC8C8C9LL;
            l.v197 = ((l.v428 as i64) as f32);
            // *(_QWORD *)(v195 + 116) = 0x3DC8C8C93DC8C8C9LL;
            // *((float *)v195 + 69) = v197 * 16.0;
            // sub_1128E00(v160);
            // sub_1127620(v160);
            return Some(if (0_i64 == -1_i64) { 273 } else { 274 });
        }
        273 => {
            // sub_12FD590(&v475, a8pxGamefont, 12);
            l.v198 = ((l.v475 as i64) as i128);
            // *(_OWORD *)(v127 + 352) = v476;
            // *(_OWORD *)(v127 + 336) = v198;
            return Some(274);
        }
        274 => {
            l.v199 = 0_i64;
            return Some(if (l.v199 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            l.v203 = 4_i64;
            return Some(279);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v200 = 0_i64;
            l.v201 = ((4_i64.wrapping_mul(l.v199)) as u64);
            l.v202 = 0_i64;
            return Some(if (l.v202 != 0_i64) { 278 } else { 285 });
        }
        278 => {
            l.v203 = l.v202;
            // memcpy: memcpy(v202, v200, 4 * v199);
            l.v127 = l.v420;
            return Some(279);
        }
        279 => {
            l.v204 = (0_i64 as i32);
            l.v205 = (0_i64 as i16);
            l.v206 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part7(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v422 = (0_i64 as i32);
            // free(*((void **)v195 + 5));
            l.v204 = ((l.v422 as i64) as i32);
            return Some(281);
        }
        281 => {
            // *((_QWORD *)v195 + 4) = v199;
            // *((_QWORD *)v195 + 5) = v203;
            // *((_QWORD *)v195 + 6) = v199;
            // *((_DWORD *)v195 + 14) = v204;
            // *((_WORD *)v195 + 30) = v205;
            // v195[62] = v206;
            // *((_WORD *)v195 + 151) = 514;
            // *((_DWORD *)v195 + 69) = 1065353216;
            l.v160 = l.dest;
            return Some(if ((0_i64 != 0_i64) && (0_i64 != 0_i64)) { 282 } else { 283 });
        }
        282 => {
            // free(*((void **)v195 + 12));
            return Some(283);
        }
        283 => {
            // *((_DWORD *)v195 + 16) = 0;
            // *(_OWORD *)(v195 + 68) = xmmword_1FA4AB0;
            l.v480 = (0_i64 as i128);
            l.v207 = (((l.v428 as i64).wrapping_mul(0_i64)) as f32);
            l.v423 = ((l.v207 as i64) as f32);
            // sub_1125FB0(dest);
            l.v208 = (0_i64 as i128);
            l.v209 = (0_i64 as i128);
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = (0_i64 as i128);
            l.v429 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // *((__m128 *)v195 + 10) = _mm_add_ps(_mm_movehl_ps(v214, v213), _mm_movelh_ps(v213, v214));
            // _mm_storel_ps( (double *)v195 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v215, (__m128d)v215), v215), _mm_add_ps( _mm_...
            // sub_11EDAF0(dest, aN_1, 1, 0, 0, 0.0, v423);
            // sub_1127620(dest);
            // sub_1125FB0(dest);
            l.v216 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            l.v218 = (0_i64 as i128);
            l.v219 = (0_i64 as i128);
            l.v220 = (0_i64 as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v223 = (0_i64 as i128);
            // *((__m128 *)v195 + 10) = _mm_add_ps(_mm_movehl_ps(v223, v221), _mm_movelh_ps(v221, v223));
            // _mm_storel_ps( (double *)v195 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v222, (__m128d)v222), v222), _mm_add_ps( _mm_...
            // sub_11EDAF0(dest, aE_1, 1, 0, 0, 0.0, v423);
            // sub_1127620(dest);
            // sub_1125FB0(dest);
            l.v224 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            l.v227 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v230 = (0_i64 as i128);
            l.v231 = (0_i64 as i128);
            // *((__m128 *)v195 + 10) = _mm_add_ps(_mm_movehl_ps(v231, v229), _mm_movelh_ps(v229, v231));
            // _mm_storel_ps( (double *)v195 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v230, (__m128d)v230), v230), _mm_add_ps( _mm_...
            // sub_11EDAF0(dest, aS_11, 1, 0, 0, 0.0, v423);
            // sub_1127620(dest);
            // sub_1125FB0(dest);
            l.v232 = (0_i64 as i128);
            l.v233 = (0_i64 as i128);
            l.v234 = (0_i64 as i128);
            l.v235 = (0_i64 as i128);
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            l.v238 = (0_i64 as i128);
            l.v239 = (0_i64 as i128);
            // *((__m128 *)v195 + 10) = _mm_add_ps(_mm_movehl_ps(v238, v237), _mm_movelh_ps(v237, v238));
            // _mm_storel_ps( (double *)v195 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v239, (__m128d)v239), v239), _mm_add_ps( _mm_...
            // sub_11EDAF0(dest, aW_1, 1, 0, 0, 0.0, v423);
            // sub_1127620(dest);
            l.v127 = l.v420;
            return Some(295);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(87);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(294);
        }
        288 => {
            l.v195 = l.v433;
            return Some(if ((l.v161 as i64) <= 1_i64) { 289 } else { 293 });
        }
        289 => {
            // sub_62B650( v447, v160, 0, 0xFFFFFFFFLL, v161 == 1, *(double *)(v127 + 288), *(double *)(v127 + 304), *(double *)(v127 + 312));
            return Some(if ((l.v161 as i64) == 1_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(270);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            // sub_1127620(v160);
            // *(double *)(v127 + 576) = (sub_B68380() - v492) * 1000.0;
            // ++*((_QWORD *)v195 + 2);
            l.v19 = (0_i64 != 0_i64);
            return Some(if ((l.v19 as i64) != 0_i64) { 296 } else { 297 });
        }
        296 => {
            // sub_11252E0(v195);
            return Some(297);
        }
        297 => {
            return None;
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v84 = (0_i64 as i128);
            // v84.m128d_f64[0] = v84.m128d_f64[0] - *(double *)(v25 + 496);
            l.v85 = (0_i64 as i128);
            l.v86 = (4602678819172646912_i64 as i128);
            // v85.m128d_f64[0] = v85.m128d_f64[0] * 0.5;
            // v86.m128d_f64[0] = 0.5 * *v452;
            l.v87 = ((l.v86 as i64) as i128);
            l.v88 = ((0_i64.wrapping_add(0_i64)) as i128);
            // v86.m128d_f64[0] = *v451;
            // v86.m128d_f64[1] = v451[2];
            // v89.m128d_f64[0] = v450->m128d_f64[0];
            // v89.m128d_f64[1] = v450[1].m128d_f64[0];
            // v90.m128d_f64[0] = *(double *)(v25 + 544);
            // v90.m128d_f64[1] = *(double *)(v25 + 560);
            l.v91 = (0_i64 as i128);
            l.v436 = ((l.v90 as i64) as i128);
            l.v469 = ((l.v89 as i64) as i128);
            l.v482 = (0_i64 as i128);
            l.v456 = (0_i64 as i128);
            l.v453 = (0_i64 as i128);
            l.v427 = (0_i64 as i128);
            // sub_1125FB0(v52);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i128);
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            // *((__m128 *)v20 + 10) = _mm_add_ps(_mm_movehl_ps(v96, v94), _mm_movelh_ps(v94, v96));
            // _mm_storel_ps( (double *)v20 + 22, _mm_add_ps( _mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v95, (__m128d)v95), v95), (__m128)(unsigned __...
            l.v97 = ((l.v427 as i64) as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i32);
            l.v100 = (0_i64 as i128);
            // *(_OWORD *)&v447[3] = v69[1];
            // *(_OWORD *)&v447[1] = v100;
            l.v101 = 0_i64;
            return Some(if (l.v101 == 0_i64) { 301 } else { 302 });
        }
        301 => {
            l.v441 = ((l.v98 as i64) as i128);
            // v453.m128i_i32[0] = v99;
            // sub_1DD8A0(v20 + 40);
            l.v99 = (0_i64 as i32);
            l.v98 = ((l.v441 as i64) as i128);
            l.v97 = ((l.v427 as i64) as i128);
            return Some(302);
        }
        302 => {
            l.v102 = 0_i64;
            l.v103 = (208_i64.wrapping_mul(l.v101));
            // *(_QWORD *)(v102 + v103) = 0x8000000000000003LL;
            // memcpy: qmemcpy((void *)(v102 + v103 + 8), v447, 40);
            // *(_DWORD *)(v102 + v103 + 48) = v462;
            // *(_OWORD *)(v102 + v103 + 52) = xmmword_1FA5CD0;
            // *(__m128 *)(v102 + v103 + 68) = _mm_movelh_ps(v98, v97);
            // *(_DWORD *)(v102 + v103 + 84) = v99;
            // v20[42] = v101 + 1;
            // ++v20[57];
            // sub_1127620(v52);
            return Some(135);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            // sub_1726D0( &stru_31F4E80, v41, v6, v51, v24, v7, v29.m128d_f64[0], *(double *)v50.m128i_i64, v34.m128d_f64[0], v38.m128d_f64[0], v36.m12...
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if (l.v75 != 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(305);
        }
        309 => {
            return Some(310);
        }
        310 => {
            // v20[2] = -1;
            return Some(311);
        }
        311 => {
            return Some(if ((l.v464 as i64) == 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(135);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(300);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            panic!("BUG()");
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x627ed0 | source=crates/kr-ui/src/canvas.rs:? | blocks=320..325
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_627ed0_part8(l: &mut Locals627ED0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(if ((0_i64 == 1_i64) && (0_i64 == 1_i64)) { 321 } else { 323 });
        }
        321 => {
            l.v8 = ((l.v6 as i64) as u32);
            // *(_DWORD *)(a1 + 368) = 1;
            // *(_DWORD *)(a1 + 372) = v6;
            l.v10 = (0_i64 as u64);
            l.v11 = (((l.v6 as i64) & 16777215_i64) as u64);
            return Some(5);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x627ed0 | size=11776B | source=crates/kr-ui/src/canvas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_627ed0(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = Locals627ED0 {
        a1,
        a2,
        a3,
        cosx: 0_u32,
        dest: 0_i64,
        i: 0_i64,
        j: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        sinx: 0_u32,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i32,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i32,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i32,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u32,
        v131: 0_i64,
        v132: 0.0_f64,
        v135: 0_i64,
        v136: 0.0_f64,
        v137: 0_i32,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_i128,
        v149: 0_u64,
        v15: 0_i64,
        v151: 0_i64,
        v152: 0_u16,
        v155: 0_i8,
        v156: 0_i32,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u32,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i32,
        v165: 0_i64,
        v166: 0_i8,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v173: 0_u64,
        v174: 0_i128,
        v176: 0_i64,
        v177: 0_i32,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0.0_f32,
        v188: 0.0_f64,
        v189: 0.0_f64,
        v19: false,
        v190: 0.0_f64,
        v191: 0.0_f64,
        v192: 0.0_f64,
        v193: 0.0_f64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0.0_f32,
        v197: 0.0_f32,
        v198: 0_i128,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i32,
        v205: 0_i16,
        v206: 0_i8,
        v207: 0.0_f32,
        v208: 0_i128,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i32,
        v230: 0_i128,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i128,
        v239: 0_i128,
        v24: 0_u64,
        v240: 0_u64,
        v241: 0_u32,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_i128,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_i128,
        v286: 0_i128,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i128,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i128,
        v30: 0_i128,
        v300: 0_i128,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i128,
        v307: 0_i128,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0_i128,
        v310: 0_i128,
        v311: 0_i128,
        v312: 0_i128,
        v313: 0_i128,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i128,
        v317: 0_i128,
        v318: 0_i128,
        v319: 0_i128,
        v32: 0_i128,
        v320: 0_i128,
        v321: 0_i128,
        v322: 0_i128,
        v323: 0_i128,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i128,
        v327: 0_i128,
        v328: 0_i128,
        v329: 0_i128,
        v33: 0_i128,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0.0_f64,
        v338: 0_i128,
        v339: 0_i128,
        v34: 0_i128,
        v340: 0_i128,
        v341: 0_i128,
        v342: 0_i128,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0.0_f64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0.0_f64,
        v351: 0_i64,
        v352: 0_u64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0.0_f64,
        v356: 0_i128,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i128,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i128,
        v368: 0.0_f64,
        v369: 0_i64,
        v37: 0_i128,
        v370: 0.0_f32,
        v371: 0_u64,
        v372: 0_i64,
        v373: 0.0_f64,
        v374: 0.0_f64,
        v375: 0.0_f64,
        v376: 0.0_f64,
        v377: 0.0_f64,
        v378: 0.0_f64,
        v379: 0.0_f64,
        v38: 0_i128,
        v380: 0.0_f64,
        v381: 0_i128,
        v382: 0_i128,
        v383: 0_i128,
        v384: 0.0_f64,
        v385: 0_i128,
        v386: 0_u64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i128,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i128,
        v398: 0_i128,
        v399: 0_i128,
        v40: 0_i128,
        v400: 0_i128,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0_i128,
        v404: 0_i128,
        v405: 0_i32,
        v406: 0_i128,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i128,
        v412: 0.0_f64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0.0_f64,
        v419: false,
        v42: 0_i32,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i32,
        v423: 0.0_f32,
        v424: false,
        v425: 0.0_f32,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0.0_f64,
        v429: 0_i128,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i128,
        v432: 0_u32,
        v433: 0_i64,
        v435: 0_i128,
        v436: 0_i128,
        v437: 0.0_f64,
        v438: 0_i128,
        v439: 0.0_f32,
        v44: 0_i64,
        v440: 0_i128,
        v441: 0_i128,
        v442: 0_i32,
        v444: 0_i64,
        v445: 0.0_f64,
        v446: 0_u32,
        v447: 0_i64,
        v449: 0_i64,
        v45: 0_i128,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i128,
        v454: 0_i64,
        v455: 0_i128,
        v456: 0_i128,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0.0_f64,
        v460: 0.0_f64,
        v461: 0.0_f64,
        v462: 0_i32,
        v463: 0_i32,
        v464: 0_i32,
        v467: 0_u32,
        v468: 0_i128,
        v469: 0_i128,
        v47: 0_i128,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0.0_f64,
        v474: 0.0_f64,
        v475: 0_i128,
        v476: 0_i128,
        v477: 0_i64,
        v479: 0_i128,
        v48: 0_i128,
        v480: 0_i128,
        v481: 0_u128,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_u64,
        v485: 0_i64,
        v486: 0_u64,
        v487: 0_i64,
        v488: 0.0_f64,
        v489: 0.0_f64,
        v49: 0_i128,
        v490: 0.0_f64,
        v491: 0.0_f64,
        v492: 0.0_f64,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i128,
        v497: 0_i128,
        v498: 0_i128,
        v499: 0_i128,
        v50: 0_i128,
        v500: 0_i128,
        v501: 0_i128,
        v502: 0_i128,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0.0_f32,
        v55: 0.0_f32,
        v56: 0_i128,
        v57: 0_i32,
        v58: 0_i32,
        v59: 0_i128,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0.0_f64,
        v71: 0.0_f32,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_u32,
        v80: 0_u64,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_627ed0_part0(&mut l, _pc),
            1 => sub_627ed0_part1(&mut l, _pc),
            2 => sub_627ed0_part2(&mut l, _pc),
            3 => sub_627ed0_part3(&mut l, _pc),
            4 => sub_627ed0_part4(&mut l, _pc),
            5 => sub_627ed0_part5(&mut l, _pc),
            6 => sub_627ed0_part6(&mut l, _pc),
            7 => sub_627ed0_part7(&mut l, _pc),
            8 => sub_627ed0_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=1120 | chunks=28
#[allow(dead_code)]
struct LocalsABDDE0 {
    a1: i64,
    a3: i64,
    data: i64,
    data10: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    data6: i64,
    data7: i64,
    data8: i64,
    data9: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    mem5: Vec<u8>,
    mem6: Vec<u8>,
    mem7: Vec<u8>,
    mem8: Vec<u8>,
    mem9: Vec<u8>,
    n: i32,
    n2: i32,
    n3: i32,
    n4: i32,
    n5: i32,
    result: i64,
    result2: i64,
    result3: i64,
    result4: i64,
    result5: i64,
    size: i32,
    size2: i32,
    size3: i32,
    size4: i32,
    size5: i64,
    size6: i32,
    size7: i32,
    size8: i32,
    v1: i128,
    v10: i64,
    v100: i128,
    v1000: u64,
    v1001: i128,
    v1002: i128,
    v1003: i64,
    v1004: i64,
    v1005: i128,
    v1006: i64,
    v1007: i128,
    v1008: i128,
    v1009: i128,
    v101: i128,
    v1010: i64,
    v1011: i128,
    v1012: i64,
    v1013: i64,
    v1014: i64,
    v1015: i64,
    v1016: i32,
    v1017: i64,
    v1018: i8,
    v1019: i64,
    v102: i128,
    v1020: u32,
    v1021: i8,
    v1022: i64,
    v1023: i32,
    v1024: i64,
    v1025: i64,
    v1026: i64,
    v1027: i64,
    v1028: i128,
    v1029: u64,
    v103: i64,
    v1030: u64,
    v1031: i64,
    v1032: i64,
    v1033: i8,
    v1034: i128,
    v1035: i64,
    v1036: i128,
    v1037: i64,
    v1038: i128,
    v1039: i128,
    v104: i64,
    v1040: i128,
    v1041: i64,
    v1042: i64,
    v1043: i64,
    v1044: i64,
    v1045: i128,
    v1046: i128,
    v1047: i128,
    v1048: i128,
    v1049: i64,
    v105: i64,
    v1050: i64,
    v1051: i64,
    v1052: i64,
    v1053: i32,
    v1054: i128,
    v1055: i128,
    v1056: i64,
    v1057: i64,
    v1058: i64,
    v106: i64,
    v1060: i128,
    v1061: i8,
    v1062: i8,
    v1063: i8,
    v1064: i32,
    v1065: i64,
    v1066: i32,
    v1067: i8,
    v1068: i64,
    v1069: i64,
    v107: i64,
    v1070: i64,
    v1071: i64,
    v1072: i64,
    v1073: i64,
    v1074: i8,
    v1075: i8,
    v1076: i16,
    v1077: i32,
    v1078: i64,
    v1079: i64,
    v108: i128,
    v1080: i8,
    v1081: i64,
    v1082: i64,
    v1083: i64,
    v1084: i64,
    v1085: i64,
    v1086: i64,
    v1087: i64,
    v1088: i64,
    v1089: i64,
    v109: i128,
    v1090: i128,
    v1091: i128,
    v1092: i64,
    v1093: i64,
    v1094: i128,
    v1095: i16,
    v1096: i8,
    v1097: i64,
    v1098: i64,
    v1099: i128,
    v11: i64,
    v110: i64,
    v1100: i128,
    v1101: i64,
    v1102: i64,
    v1103: i128,
    v1104: i128,
    v1105: i64,
    v1106: i128,
    v1107: i128,
    v1108: i64,
    v1109: i64,
    v111: i64,
    v1110: i64,
    v1111: u64,
    v1112: i128,
    v1113: i128,
    v1114: u32,
    v1115: i64,
    v1116: i64,
    v1117: i64,
    v1118: i64,
    v1119: i64,
    v112: i64,
    v1120: u64,
    v1121: i64,
    v1122: i64,
    v1123: i128,
    v1124: i128,
    v1125: u64,
    v1126: i32,
    v1127: i32,
    v1128: i64,
    v1129: i64,
    v113: i32,
    v1130: i64,
    v1131: i64,
    v1132: i8,
    v1133: i8,
    v1134: i64,
    v1135: i64,
    v1136: i64,
    v1137: i64,
    v1138: i64,
    v1139: i64,
    v114: i128,
    v1140: i64,
    v1141: i32,
    v1142: i64,
    v1143: i64,
    v1144: i64,
    v1145: bool,
    v1146: i64,
    v1147: i64,
    v1148: i64,
    v1149: i64,
    v115: i64,
    v1150: i64,
    v1151: i64,
    v1152: i64,
    v1153: i64,
    v1154: i64,
    v1155: i64,
    v1156: i64,
    v1157: i64,
    v1158: i8,
    v1159: i64,
    v116: i64,
    v1160: i32,
    v1161: i8,
    v1162: i64,
    v1163: i64,
    v1164: i64,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1168: i32,
    v1169: i32,
    v117: i64,
    v1170: i32,
    v1171: i8,
    v1172: i64,
    v1173: i64,
    v1174: i64,
    v1175: i8,
    v1176: i64,
    v1177: i64,
    v1178: i8,
    v1179: i64,
    v118: i128,
    v1180: i64,
    v1181: i32,
    v1182: i8,
    v1184: i64,
    v1185: i64,
    v1186: i8,
    v1187: i64,
    v1188: i64,
    v1189: i8,
    v119: i128,
    v1190: i64,
    v1191: i64,
    v1192: i64,
    v1193: i8,
    v1194: i64,
    v1195: u64,
    v1196: i64,
    v1197: i64,
    v1198: i8,
    v1199: i128,
    v12: i64,
    v120: i128,
    v1200: i128,
    v1201: i64,
    v1202: i128,
    v1203: i128,
    v1204: i64,
    v1205: i8,
    v1206: i64,
    v1207: i32,
    v1208: i64,
    v1209: i64,
    v121: i128,
    v1210: i64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: i64,
    v1215: i64,
    v1216: i128,
    v1217: i64,
    v1218: i64,
    v1219: i64,
    v122: i128,
    v1220: i64,
    v1221: i8,
    v1222: i8,
    v1224: i32,
    v1225: i128,
    v1226: i32,
    v1227: i128,
    v1228: i32,
    v1229: i8,
    v123: i64,
    v1230: i8,
    v1232: i128,
    v1233: i64,
    v1234: i128,
    v1235: i32,
    v1236: i64,
    v1237: i64,
    v1238: i64,
    v1239: i64,
    v124: i64,
    v1240: i32,
    v1241: i128,
    v1242: i32,
    v1243: i128,
    v1244: i128,
    v1245: i128,
    v1246: i128,
    v1247: i128,
    v1248: i64,
    v1249: i128,
    v125: i128,
    v1250: i128,
    v1251: i128,
    v1252: i64,
    v1253: i128,
    v1254: i128,
    v1255: i128,
    v1256: i128,
    v1257: i128,
    v1258: i128,
    v1259: i128,
    v126: i128,
    v1260: i64,
    v1261: i64,
    v1262: i64,
    v1263: i64,
    v1264: i64,
    v1265: i64,
    v1266: i128,
    v1267: i128,
    v1268: i64,
    v1269: i128,
    v127: i64,
    v1270: i128,
    v1271: i64,
    v1272: i64,
    v1273: i128,
    v1274: i64,
    v1275: i8,
    v1276: i8,
    v1277: i8,
    v1278: i64,
    v1279: i8,
    v128: i64,
    v1280: bool,
    v1281: i128,
    v1282: i128,
    v1283: i64,
    v1284: i64,
    v1285: i64,
    v1286: i64,
    v1287: i64,
    v1288: i64,
    v1289: i64,
    v129: i64,
    v1290: i8,
    v1291: i128,
    v1292: i128,
    v1293: i128,
    v1294: i8,
    v1295: i32,
    v1296: i128,
    v1297: i128,
    v1298: i64,
    v1299: i64,
    v13: i8,
    v130: i64,
    v1300: i128,
    v1301: i128,
    v1302: i128,
    v1303: i64,
    v1304: i128,
    v1305: i128,
    v1306: i64,
    v1307: u64,
    v1308: i64,
    v1309: i64,
    v131: i64,
    v1310: i64,
    v1311: i128,
    v1312: i8,
    v1313: i8,
    v1314: i8,
    v1315: i32,
    v1316: i64,
    v1317: i32,
    v1318: i64,
    v1319: i64,
    v132: i128,
    v1320: i64,
    v1321: i64,
    v1322: i64,
    v1323: i8,
    v1324: i8,
    v1325: i16,
    v1326: i32,
    v1327: i64,
    v1328: i8,
    v1329: i64,
    v133: i64,
    v1330: i64,
    v1331: i64,
    v1332: i64,
    v1333: i64,
    v1334: i64,
    v1335: i64,
    v1336: i64,
    v1337: i64,
    v1338: i128,
    v1339: i128,
    v134: i8,
    v1341: i64,
    v1342: i128,
    v1343: i128,
    v1344: i128,
    v1345: i128,
    v1346: i64,
    v1347: i128,
    v1349: i128,
    v135: i8,
    v1350: i128,
    v1351: i64,
    v1352: i64,
    v1353: i64,
    v1354: i64,
    v1355: i64,
    v1356: i64,
    v1357: i8,
    v1358: i128,
    v1359: i128,
    v136: i64,
    v1360: i64,
    v1361: i64,
    v1362: i64,
    v1363: i128,
    v1364: i64,
    v1365: i128,
    v1366: i128,
    v1367: i128,
    v1368: i64,
    v1369: u32,
    v137: i64,
    v1370: i64,
    v1371: i128,
    v1372: i128,
    v1373: i128,
    v1374: i64,
    v1375: i64,
    v1376: i64,
    v1377: i128,
    v1378: i64,
    v1379: i128,
    v138: i64,
    v1380: i64,
    v1381: i128,
    v1382: i128,
    v1383: i128,
    v1384: i64,
    v1385: i64,
    v1386: i64,
    v1387: i64,
    v1388: i64,
    v1389: i8,
    v139: i64,
    v1390: i64,
    v1391: i64,
    v1392: i64,
    v1393: i64,
    v1394: i64,
    v1395: i64,
    v1396: i8,
    v1397: i64,
    v1398: i64,
    v1399: i64,
    v14: i64,
    v140: i64,
    v1400: i64,
    v1401: i8,
    v1402: i64,
    v1403: i64,
    v1404: i64,
    v1405: i64,
    v1406: i64,
    v1407: i64,
    v1408: i64,
    v1409: i64,
    v141: i64,
    v1410: i8,
    v1411: i64,
    v1412: i32,
    v1413: i64,
    v1414: i64,
    v1415: i64,
    v1416: i64,
    v1417: i64,
    v1418: i64,
    v1419: i64,
    v142: i64,
    v1420: i64,
    v1421: i64,
    v1422: i64,
    v1423: i64,
    v1424: i64,
    v1425: i64,
    v1426: i64,
    v1427: i64,
    v1428: i64,
    v1429: i64,
    v143: i64,
    v1430: i64,
    v1431: i64,
    v1432: i64,
    v1433: i64,
    v1434: i64,
    v1435: i64,
    v1436: i64,
    v1437: i64,
    v1438: i64,
    v1439: i64,
    v144: i64,
    v1440: i128,
    v1441: i64,
    v1442: i64,
    v1444: i128,
    v1445: i64,
    v1446: i64,
    v1447: i64,
    v1448: i64,
    v1449: i128,
    v145: i64,
    v1450: i64,
    v1451: i64,
    v1452: i64,
    v1453: i64,
    v1454: i64,
    v1455: i64,
    v1456: i64,
    v1457: i64,
    v1458: i64,
    v1459: i32,
    v146: i64,
    v1460: i64,
    v1461: i8,
    v1462: i64,
    v147: i64,
    v148: i32,
    v149: i32,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i128,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i32,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i8,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i32,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i128,
    v199: i128,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i8,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i32,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i8,
    v227: bool,
    v228: i128,
    v229: i64,
    v23: i8,
    v230: i64,
    v231: i64,
    v232: i8,
    v233: i64,
    v234: i32,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i128,
    v245: i128,
    v246: i64,
    v247: i128,
    v248: i128,
    v249: i128,
    v25: i64,
    v250: i8,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i8,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i8,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i128,
    v272: i128,
    v274: i64,
    v275: i128,
    v276: i64,
    v278: i32,
    v279: i8,
    v28: i64,
    v280: i8,
    v281: i8,
    v283: i8,
    v284: i64,
    v286: i128,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i128,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i8,
    v31: i64,
    v310: i8,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i32,
    v316: i32,
    v317: i16,
    v318: i16,
    v319: i8,
    v32: i64,
    v320: i8,
    v321: i8,
    v322: i8,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i8,
    v336: i8,
    v337: i32,
    v338: i32,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i32,
    v342: i32,
    v343: i8,
    v344: i8,
    v345: i8,
    v346: i8,
    v347: i8,
    v348: i8,
    v349: i64,
    v35: i64,
    v350: i128,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i32,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i8,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i128,
    v377: i128,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i32,
    v398: i64,
    v399: i64,
    v4: i128,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i128,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i8,
    v410: i64,
    v411: i32,
    v412: i64,
    v413: i8,
    v414: i64,
    v415: bool,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i128,
    v424: i128,
    v425: i128,
    v426: i128,
    v427: i128,
    v428: i128,
    v43: i8,
    v430: i32,
    v431: i64,
    v432: u32,
    v433: i128,
    v434: i64,
    v435: i64,
    v436: i128,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i32,
    v446: i64,
    v447: i8,
    v448: i8,
    v449: i128,
    v45: i64,
    v450: i128,
    v451: i128,
    v452: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i8,
    v467: i128,
    v468: i128,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i128,
    v473: i64,
    v474: i64,
    v475: u32,
    v476: i64,
    v477: i128,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i32,
    v484: i64,
    v485: i64,
    v486: u64,
    v487: i64,
    v488: i64,
    v489: i8,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i32,
    v495: i32,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i128,
    v50: i8,
    v500: i32,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i128,
    v519: i64,
    v52: i64,
    v520: i128,
    v521: i128,
    v522: i128,
    v523: i32,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: u32,
    v528: u64,
    v529: u64,
    v53: i64,
    v530: i8,
    v531: i128,
    v532: i128,
    v533: i64,
    v534: i128,
    v535: i128,
    v536: i128,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: u64,
    v540: i64,
    v541: i128,
    v542: i128,
    v543: i128,
    v544: i128,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i8,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i32,
    v559: i64,
    v56: i128,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i128,
    v569: i128,
    v57: i128,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i64,
    v574: i8,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i128,
    v580: i64,
    v581: i32,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: i128,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i128,
    v596: i128,
    v597: i64,
    v598: i64,
    v599: i8,
    v6: i64,
    v60: i128,
    v600: i64,
    v601: i32,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i64,
    v61: i128,
    v610: i128,
    v611: i128,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i8,
    v619: i64,
    v62: i128,
    v620: i32,
    v621: i64,
    v622: i64,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i128,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: i128,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i128,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i128,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i128,
    v656: i128,
    v657: i64,
    v658: i64,
    v659: i64,
    v66: i128,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i128,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i32,
    v675: i64,
    v676: i64,
    v677: i8,
    v678: i8,
    v679: i128,
    v68: i128,
    v680: i64,
    v681: i128,
    v682: i8,
    v683: i8,
    v684: i8,
    v685: i8,
    v686: i64,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i64,
    v690: i64,
    v691: i32,
    v692: i64,
    v693: i8,
    v694: i64,
    v695: i128,
    v697: i128,
    v698: i128,
    v699: i8,
    v7: i64,
    v70: i64,
    v700: i16,
    v701: i8,
    v702: i8,
    v703: i8,
    v704: i8,
    v705: i8,
    v706: i8,
    v707: i8,
    v708: i8,
    v709: i8,
    v71: i128,
    v710: i8,
    v711: i64,
    v712: i32,
    v713: i64,
    v714: i8,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: i64,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: i32,
    v722: i64,
    v723: i32,
    v725: i128,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i128,
    v73: i128,
    v730: i128,
    v731: i64,
    v732: i64,
    v733: i8,
    v734: i8,
    v735: i8,
    v736: i8,
    v737: i64,
    v738: i64,
    v739: i64,
    v74: i128,
    v740: i64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: i64,
    v745: i64,
    v746: i64,
    v747: i64,
    v748: i64,
    v749: i64,
    v75: i128,
    v750: i64,
    v751: i64,
    v752: i64,
    v753: i8,
    v754: i8,
    v755: i64,
    v756: i64,
    v757: i64,
    v758: i64,
    v759: i32,
    v76: i128,
    v760: i32,
    v761: i16,
    v762: i16,
    v763: i8,
    v764: i8,
    v765: i8,
    v766: i8,
    v767: i64,
    v768: i64,
    v769: i64,
    v77: i128,
    v770: i64,
    v771: i64,
    v772: i64,
    v773: i64,
    v774: i64,
    v775: i64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: i8,
    v78: i64,
    v780: i8,
    v781: i32,
    v782: i32,
    v783: i64,
    v784: i64,
    v785: i32,
    v786: i32,
    v787: i8,
    v788: i8,
    v789: i8,
    v79: i128,
    v790: i8,
    v791: i8,
    v792: i8,
    v793: i64,
    v794: i64,
    v795: i64,
    v796: i64,
    v797: i64,
    v798: i64,
    v799: i128,
    v8: i64,
    v80: i128,
    v800: i128,
    v801: i64,
    v802: i64,
    v803: i64,
    v804: i64,
    v805: i64,
    v806: i64,
    v807: i64,
    v808: i64,
    v809: i64,
    v81: i64,
    v810: i64,
    v811: i64,
    v812: i32,
    v813: i64,
    v814: i64,
    v815: i64,
    v816: i64,
    v817: i8,
    v818: i128,
    v819: i32,
    v82: i64,
    v820: i128,
    v821: i64,
    v822: i64,
    v823: i64,
    v824: i64,
    v825: i64,
    v826: i64,
    v827: i64,
    v828: i8,
    v829: i16,
    v83: i64,
    v830: i128,
    v831: i64,
    v832: i64,
    v833: i64,
    v834: i64,
    v835: bool,
    v836: i64,
    v837: i64,
    v838: u64,
    v839: i64,
    v84: i64,
    v840: u64,
    v841: i64,
    v842: i8,
    v843: i8,
    v844: i64,
    v845: i64,
    v846: i64,
    v847: i64,
    v848: i64,
    v849: i128,
    v85: i64,
    v850: i64,
    v851: i128,
    v852: i128,
    v853: i128,
    v854: i64,
    v855: i64,
    v856: i128,
    v857: i32,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: u64,
    v862: i128,
    v863: i64,
    v864: i128,
    v865: i64,
    v866: i64,
    v867: i64,
    v868: i64,
    v869: i64,
    v87: i128,
    v870: i64,
    v871: i64,
    v872: i64,
    v873: i64,
    v874: i32,
    v875: i64,
    v876: i8,
    v877: i128,
    v878: i64,
    v879: i128,
    v88: i128,
    v880: i64,
    v881: i64,
    v882: i64,
    v883: i64,
    v884: i64,
    v885: i64,
    v886: i64,
    v887: i64,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: i64,
    v891: i64,
    v892: i64,
    v893: i64,
    v894: i64,
    v895: i8,
    v896: i64,
    v897: i32,
    v898: i64,
    v899: i64,
    v9: i64,
    v90: i64,
    v900: i64,
    v901: i64,
    v902: i128,
    v903: i64,
    v904: i128,
    v905: i128,
    v906: i64,
    v907: i64,
    v908: i64,
    v909: i64,
    v91: i64,
    v910: i64,
    v911: i64,
    v912: i64,
    v913: i64,
    v914: i32,
    v915: i32,
    v916: i64,
    v917: i64,
    v918: i8,
    v919: i8,
    v92: i64,
    v920: u32,
    v921: i8,
    v922: i64,
    v923: i32,
    v924: i64,
    v925: i64,
    v926: i64,
    v927: i64,
    v928: i128,
    v929: u64,
    v93: i128,
    v930: u64,
    v931: i64,
    v932: i64,
    v933: i8,
    v934: i128,
    v935: i64,
    v936: i128,
    v937: i128,
    v938: i128,
    v939: i64,
    v94: i128,
    v940: i64,
    v941: i64,
    v942: i64,
    v943: i128,
    v944: i128,
    v945: i128,
    v946: i128,
    v947: i64,
    v948: i64,
    v949: i64,
    v95: i64,
    v950: i64,
    v951: i32,
    v952: i64,
    v953: i128,
    v954: i128,
    v955: i64,
    v956: i64,
    v957: i64,
    v958: i64,
    v959: i8,
    v96: i64,
    v960: i64,
    v961: i64,
    v962: i64,
    v963: i64,
    v964: i64,
    v965: i64,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: i64,
    v97: i128,
    v970: i64,
    v971: i64,
    v972: i64,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i32,
    v977: i64,
    v978: i64,
    v979: i64,
    v98: i128,
    v980: i64,
    v981: i64,
    v982: i128,
    v983: i128,
    v984: i128,
    v985: i64,
    v986: i64,
    v987: i128,
    v988: i128,
    v989: i64,
    v99: i128,
    v990: i128,
    v991: i32,
    v992: i128,
    v993: i128,
    v994: i128,
    v995: i64,
    v996: i64,
    v997: i64,
    v998: i64,
    v999: i64,
    _ret: Result<i64, i64>,
}

// split-helper 1/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part0(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = (0_i64 as i128);
            l.v4 = (0_i64 as i128);
            l.v5 = (0_i64 as i128);
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            l.v9 = 0_i64;
            l.v10 = 0_i64;
            l.v11 = l.v10;
            l.v12 = 0_i64;
            // *v11 = v12;
            l.v13 = ((l.v1 as i64) as i8);
            l.v14 = (l.v1 as i64);
            l.v15 = (l.v1 as i64);
            l.v16 = ((l.v4 as i64) as i128);
            l.v17 = l.v9;
            l.v18 = l.a3;
            l.v19 = l.v10;
            l.v20 = l.a1;
            l.v21 = l.a3;
            return Some(if (l.v12 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(132);
        }
        2 => {
            return Some(57);
        }
        3 => {
            l.v69 = (l.v10.wrapping_add(16_i64));
            return Some(if (0_i64 != 0_i64) { 4 } else { 14 });
        }
        4 => {
            // function_1726d0(&g299);
            l.v70 = 0_i64;
            l.v71 = (l.v70 as i128);
            l.v72 = (l.a3.wrapping_sub(l.data9));
            // function_ade7b0();
            return Some(if ((l.v72.wrapping_add(1_i64)) >= l.data9) { 5 } else { 6 });
        }
        5 => {
            l.v73 = (0_i64 as i128);
            return Some(10);
        }
        6 => {
            l.v74 = (0_i64 as i128);
            // __asm_movsd_92((int64_t)v50);
            // __asm_movapd_96(v74);
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 9 });
        }
        8 => {
            return Some(7);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v43 = ((l.v1 as i64) as i8);
            l.v42 = (l.v1 as i64);
            l.v39 = (l.v1 as i64);
            l.v48 = l.v70;
            l.v59 = ((l.v5 as i64) as i128);
            l.v62 = ((l.v3 as i64) as i128);
            l.v68 = ((l.v73 as i64) as i128);
            l.v35 = l.a3;
            l.v27 = 0_i64;
            return Some(if (l.v72 != 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v75 = (0_i64 as i128);
            l.v43 = ((l.v1 as i64) as i8);
            l.v42 = (l.v1 as i64);
            l.v39 = (l.v1 as i64);
            l.v48 = l.v70;
            l.v59 = ((l.v5 as i64) as i128);
            l.v62 = ((l.v3 as i64) as i128);
            l.v68 = (0_i64 as i128);
            l.v35 = l.a3;
            l.v27 = 1_i64;
            return Some(12);
        }
        12 => {
            return Some(156);
        }
        13 => {
            return Some(56);
        }
        14 => {
            l.v76 = (l.v6 as i128);
            // *v69 = -1;
            l.v55 = (l.v10.wrapping_add(32_i64));
            // function_1307460(v55);
            // __asm_movlps(*(int64_t *)(v10 + 484), __asm_movaps(v76));
            // *(char *)(v10 + 492) = 1;
            l.v77 = (0_i64 as i128);
            l.v78 = 0_i64;
            l.mem = vec![0u8; (192_i64 as usize).min(65536)];
            l.v41 = ((l.v1 as i64) as i8);
            l.v40 = (l.v1 as i64);
            l.v38 = (l.v1 as i64);
            l.v56 = ((l.v77 as i64) as i128);
            l.v60 = ((l.v5 as i64) as i128);
            l.v36 = l.a3;
            l.v28 = l.v10;
            return Some(if l.mem.is_empty() { 15 } else { 17 });
        }
        15 => {
            return Some(158);
        }
        16 => {
            return Some(55);
        }
        17 => {
            l.v47 = 16_i64;
            l.v46 = (l.mem.len() as i64);
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = (l.v10.wrapping_add(336_i64));
            l.v82 = 0_i64;
            l.v83 = (l.v10.wrapping_add(320_i64));
            l.v84 = l.v83;
            l.v85 = 0_i64;
            l.v86 = 0_i64;
            l.v87 = ((l.v79 as i64) as i128);
            l.v88 = ((l.v80 as i64) as i128);
            return Some(if (l.v82 == 0_i64) { 18 } else { 19 });
        }
        18 => {
            // function_1dd8a0(v83);
            l.v88 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            return Some(19);
        }
        19 => {
            l.v89 = (l.v10.wrapping_add(328_i64));
            l.v90 = 0_i64;
            // *(int64_t *)v90 = -0x7ffffffffffffff8;
            // *(char *)(v90 + 8) = 1;
            // *v81 = v82 + 1;
            l.v91 = (l.v10.wrapping_add(456_i64));
            // *v91 = *v91 + 1;
            l.v92 = 0_i64;
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i128);
            l.v49 = 0_i64;
            // function_ac4430();
            l.v95 = 0_i64;
            l.v96 = 1092616192_i64;
            l.v97 = ((l.v87 as i64) as i128);
            l.v98 = ((l.v88 as i64) as i128);
            l.v99 = ((l.v93 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 20 } else { 23 });
        }
        20 => {
            return Some(if (l.v47 == 0_i64) { 21 } else { 22 });
        }
        21 => {
            // function_1a67c0(&v47);
            return Some(22);
        }
        22 => {
            // *(int64_t *)v46 = 0x41200000;
            // *(char *)(v46 + 8) = 0;
            // function_1125fb0(v55);
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            // function_1127620(v55);
            l.v96 = 0_i64;
            l.v95 = 0_i64;
            return Some(23);
        }
        23 => {
            l.v100 = ((l.v99 as i64) as i128);
            l.v101 = ((l.v98 as i64) as i128);
            l.v102 = ((l.v97 as i64) as i128);
            l.v45 = l.v96;
            l.v44 = l.v95;
            l.v103 = 0_i64;
            return Some(if (l.v103 == 0_i64) { 24 } else { 25 });
        }
        24 => {
            // function_1dd8a0(v83);
            return Some(25);
        }
        25 => {
            l.v104 = 0_i64;
            // *(int64_t *)v104 = -0x7ffffffffffffff8;
            // *(char *)(v104 + 8) = 0;
            // *v81 = v103 + 1;
            // *v91 = *v91 + 1;
            return Some(if (l.v47 != 0_i64) { 26 } else { 27 });
        }
        26 => {
            // free((int64_t *)v46);
            return Some(27);
        }
        27 => {
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            return Some(if (l.v105 == 0_i64) { 28 } else { 31 });
        }
        28 => {
            return Some(if (0_i64 == 0_i64) { 29 } else { 30 });
        }
        29 => {
            // *v91 = *v91 - 1;
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v51 = 0_i64;
            // *v106 = (char)(v105 != 0);
            // function_ada2d0(v51);
            // *v69 = *v69 + 1;
            l.v107 = 0_i64;
            // *v11 = v107;
            return Some(if (l.v107 == 0_i64) { 32 } else { 33 });
        }
        32 => {
            // function_11252e0(v10);
            return Some(33);
        }
        33 => {
            // function_ada420(a1);
            l.v52 = 0_i64;
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v53 = 0_i64;
            return Some(if (0_i64 == 1_i64) { 34 } else { 53 });
        }
        34 => {
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            l.v112 = 0_i64;
            return Some(35);
        }
        35 => {
            return Some(if (l.v112 != 0_i64) { 36 } else { 52 });
        }
        36 => {
            l.v29 = l.v111;
            l.v113 = (0_i64 as i32);
            l.v111 = 0_i64;
            // v112 -= 0x1208;
            return Some(if ((l.v113 as i64) == 0_i64) { 37 } else { 51 });
        }
        37 => {
            l.v54 = (0_i64 as u64);
            return Some(if ((l.v54 as i64) >= 0_i64) { 38 } else { 44 });
        }
        38 => {
            l.v114 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v63 = ((l.v114 as i64) as i128);
            l.v30 = -1_i64;
            return Some(if ((l.v54 as i64) >= 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(1084);
        }
        _ => None,
    }
}

// split-helper 2/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part1(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            l.v22 = 0_i64;
            l.v65 = ((l.v114 as i64) as i128);
            l.v32 = -1_i64;
            return Some(1090);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(50);
        }
        44 => {
            l.v115 = 0_i64;
            l.v116 = 0_i64;
            l.v117 = 0_i64;
            l.v118 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v63 = ((l.v118 as i64) as i128);
            l.v30 = l.v117;
            l.v22 = l.v116;
            l.v65 = ((l.v118 as i64) as i128);
            l.v32 = l.v117;
            return Some(if ((l.v54 as i64) < 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(1090);
        }
        46 => {
            return Some(49);
        }
        47 => {
            return Some(1084);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(35);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v119 = (0_i64 as i128);
            l.v120 = (0_i64 as i128);
            l.v58 = ((l.v109 as i64) as i128);
            l.v61 = ((l.v108 as i64) as i128);
            l.v64 = ((l.v119 as i64) as i128);
            l.v66 = (0_i64 as i128);
            l.v67 = ((l.v120 as i64) as i128);
            l.v26 = 0_i64;
            l.v31 = 0_i64;
            l.v34 = 0_i64;
            l.v37 = 0_i64;
            l.v33 = 0_i64;
            l.v24 = 0_i64;
            l.v25 = 0_i64;
            l.v23 = (0_i64 as i8);
            return Some(215);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v122 = ((l.v121 as i64) as i128);
            // function_a9e890(v123, "chatOpoldScoreboardleaderTypescoreBoardTriggeruiScalingscaleUIhideNamesshowMessageschatFilterrgba(255,255,255,0.7)...
            // __asm_movq_98(v124, v125);
            l.v126 = ((l.v122 as i64) as i128);
            l.v127 = l.v123;
            return Some(if (0_i64 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(592);
        }
        60 => {
            return Some(63);
        }
        61 => {
            l.v132 = ((l.v122 as i64) as i128);
            l.v131 = 0_i64;
            l.v130 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            return Some(598);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            panic!("allocation failed");
            l.v135 = ((l.v134 as i64) as i8);
            l.v137 = l.v136;
            l.v139 = l.v138;
            l.v141 = l.v140;
            l.v143 = l.v142;
            l.v145 = l.v144;
            l.v147 = l.v146;
            l.v149 = ((l.v148 as i64) as i32);
            l.v151 = l.v150;
            l.v153 = l.v152;
            l.v155 = ((l.v154 as i64) as i128);
            l.v157 = ((l.v156 as i64) as i128);
            l.v159 = l.v158;
            l.v161 = l.v160;
            l.v163 = l.v162;
            l.v165 = l.v164;
            return Some(802);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v1187 = l.v1153;
            l.v1188 = l.v1184;
            l.v1189 = (-1_i64 as i8);
            l.v1190 = l.v1180;
            l.v1191 = l.v1153;
            l.v1192 = l.v1184;
            l.v1193 = (-1_i64 as i8);
            l.v1194 = l.v1180;
            return Some(if ((l.v1158 as i64) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(72);
        }
        68 => {
            return Some(71);
        }
        69 => {
            return Some(78);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v1385 = 0_i64;
            l.v1386 = 0_i64;
            l.v1387 = l.v1187;
            l.v1388 = l.v1188;
            l.v1389 = ((l.v1189 as i64) as i8);
            l.v1390 = l.v1190;
            l.v1391 = l.v1386;
            l.v1392 = l.v1385;
            l.v1393 = l.v1187;
            l.v1394 = l.v1188;
            l.v1395 = 1_i64;
            l.v1396 = ((l.v1189 as i64) as i8);
            l.v1397 = l.v1190;
            l.v1398 = l.v1386;
            l.v1399 = l.v1385;
            return Some(if (l.v1173 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(92);
        }
        74 => {
            return Some(77);
        }
        75 => {
            return Some(114);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v1400 = l.v1194;
            l.v1401 = ((l.v1193 as i64) as i8);
            l.v1402 = l.v1192;
            l.v1403 = l.v1191;
            return Some(if (0_i64 == 0_i64) { 79 } else { 85 });
        }
        79 => {
            l.v1404 = 0_i64;
            l.v1405 = 0_i64;
            l.v1387 = l.v1403;
            l.v1388 = l.v1402;
            l.v1389 = ((l.v1401 as i64) as i8);
            l.v1390 = l.v1400;
            l.v1391 = l.v1405;
            l.v1392 = l.v1404;
            l.v1393 = l.v1403;
            l.v1394 = l.v1402;
            l.v1395 = 1_i64;
            l.v1396 = ((l.v1401 as i64) as i8);
            l.v1397 = l.v1400;
            l.v1398 = l.v1405;
            l.v1399 = l.v1404;
            return Some(if (l.v1173 != 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part2(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(114);
        }
        81 => {
            return Some(84);
        }
        82 => {
            return Some(92);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(91);
        }
        85 => {
            l.v1406 = 0_i64;
            l.v1407 = 0_i64;
            l.v1387 = l.v1403;
            l.v1388 = l.v1402;
            l.v1389 = ((l.v1401 as i64) as i8);
            l.v1390 = l.v1400;
            l.v1391 = l.v1407;
            l.v1392 = l.v1406;
            l.v1393 = l.v1403;
            l.v1394 = l.v1402;
            l.v1395 = 1_i64;
            l.v1396 = ((l.v1401 as i64) as i8);
            l.v1397 = l.v1400;
            l.v1398 = l.v1407;
            l.v1399 = l.v1406;
            return Some(if (l.v1173 != 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(114);
        }
        87 => {
            return Some(90);
        }
        88 => {
            return Some(92);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v1408 = l.v1399;
            l.v1409 = l.v1397;
            l.v1410 = ((l.v1396 as i64) as i8);
            l.v1411 = l.v1395;
            l.v1413 = (l.v1412 as i64);
            // unsigned char v1183;
            return Some(if (0_i64 == 0_i64) { 93 } else { 107 });
        }
        93 => {
            return Some(if (0_i64 == 0_i64) { 94 } else { 100 });
        }
        94 => {
            l.v1424 = 0_i64;
            l.v1425 = 0_i64;
            l.v1426 = 0_i64;
            l.v1421 = -1_i64;
            l.v1423 = l.v1424;
            l.v1420 = l.v1413;
            l.v1414 = l.v1426;
            l.v1417 = l.v1425;
            l.v1418 = l.v1408;
            l.v1419 = l.v1155;
            l.v1422 = l.v1424;
            l.v1415 = l.v1426;
            l.v1416 = l.v1425;
            return Some(if (0_i64 == -1_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(127);
        }
        96 => {
            return Some(99);
        }
        97 => {
            return Some(119);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(106);
        }
        100 => {
            l.v1427 = 0_i64;
            l.v1428 = 0_i64;
            l.v1429 = 0_i64;
            l.v1421 = -1_i64;
            l.v1423 = l.v1427;
            l.v1420 = l.v1413;
            l.v1414 = l.v1429;
            l.v1417 = l.v1428;
            l.v1418 = l.v1408;
            l.v1419 = l.v1155;
            l.v1422 = l.v1427;
            l.v1415 = l.v1429;
            l.v1416 = l.v1428;
            return Some(if (0_i64 != -1_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(119);
        }
        102 => {
            return Some(105);
        }
        103 => {
            return Some(127);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(113);
        }
        107 => {
            l.v1430 = 0_i64;
            l.v1431 = 0_i64;
            l.v1432 = 0_i64;
            l.v1421 = -1_i64;
            l.v1423 = l.v1430;
            l.v1420 = l.v1413;
            l.v1414 = l.v1432;
            l.v1417 = l.v1431;
            l.v1418 = l.v1408;
            l.v1419 = l.v1155;
            l.v1422 = l.v1430;
            l.v1415 = l.v1432;
            l.v1416 = l.v1431;
            return Some(if (0_i64 != -1_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(119);
        }
        109 => {
            return Some(112);
        }
        110 => {
            return Some(127);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v1433 = l.v1391;
            l.size7 = (l.v1173 as i32);
            l.mem8 = vec![0u8; ((l.size7 as i64) as usize).min(65536)];
            return Some(if l.mem8.is_empty() { 115 } else { 117 });
        }
        115 => {
            l.v135 = (l.v1105 as i8);
            l.v137 = l.v1105;
            l.v139 = l.v825;
            l.v141 = l.v826;
            l.v143 = l.v823;
            l.v145 = l.v827;
            l.v147 = l.v824;
            l.v149 = (0_i64 as i32);
            l.v151 = 1_i64;
            l.v153 = 0_i64;
            l.v155 = ((l.v1124 as i64) as i128);
            l.v157 = ((l.v1107 as i64) as i128);
            l.v159 = l.v1390;
            l.v161 = 0_i64;
            l.v163 = l.v1433;
            l.v165 = l.v1173;
            return Some(802);
        }
        116 => {
            return Some(117);
        }
        117 => {
            // memcpy: memcpy(mem8, (int64_t *)v1172, size7);
            l.v1393 = l.v1387;
            l.v1394 = l.v1388;
            l.v1395 = (l.mem8.len() as i64);
            l.v1396 = ((l.v1389 as i64) as i8);
            l.v1397 = l.v1173;
            l.v1398 = l.v1433;
            l.v1399 = l.v1392;
            return Some(92);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v1434 = l.v1416;
            l.v1435 = l.v1415;
            l.v1436 = l.v1422;
            l.v1437 = 0_i64;
            return Some(if (l.v1437 == 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part3(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v1421 = 0_i64;
            l.v1423 = l.v1436;
            l.v1420 = 0_i64;
            l.v1414 = l.v1435;
            l.v1417 = l.v1434;
            l.v1418 = 0_i64;
            l.v1419 = 1_i64;
            return Some(125);
        }
        121 => {
            l.size8 = (l.v1437 as i32);
            l.mem9 = vec![0u8; ((l.size8 as i64) as usize).min(65536)];
            l.v134 = (l.v1105 as i8);
            l.v136 = l.v1105;
            l.v138 = l.v825;
            l.v140 = l.v826;
            l.v142 = l.v823;
            l.v144 = l.v827;
            l.v146 = l.v824;
            l.v148 = (0_i64 as i32);
            l.v150 = 1_i64;
            l.v152 = 0_i64;
            l.v154 = ((l.v1124 as i64) as i128);
            l.v156 = ((l.v1107 as i64) as i128);
            l.v158 = l.v1409;
            l.v160 = l.v1436;
            l.v162 = l.v1434;
            l.v133 = l.v1437;
            l.v164 = l.v1173;
            return Some(if l.mem9.is_empty() { 122 } else { 124 });
        }
        122 => {
            return Some(64);
        }
        123 => {
            return Some(124);
        }
        124 => {
            // memcpy: memcpy(mem9, (int64_t *)*(int64_t *)(v1180 + 56), size8);
            l.v1421 = l.v1437;
            l.v1423 = l.v1436;
            l.v1420 = l.v1437;
            l.v1414 = l.v1435;
            l.v1417 = l.v1434;
            l.v1418 = 0_i64;
            l.v1419 = (l.mem9.len() as i64);
            return Some(125);
        }
        125 => {
            return Some(127);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v1438 = 0_i64;
            // *(int64_t *)v1438 = v1173;
            // *(int64_t *)(v1438 + 8) = v1411;
            // *(int64_t *)(v1438 + 16) = v1173;
            // *(int64_t *)(v1438 + 24) = (int64_t)v1410;
            // *(int64_t *)(v1438 + 32) = v1393;
            // *(int64_t *)(v1438 + 40) = v1394;
            // *(int64_t *)(v1438 + 48) = v1421;
            // *(int64_t *)(v1438 + 56) = v1419;
            // *(int64_t *)(v1438 + 64) = v1420;
            // *(int64_t *)(v1438 + 72) = v1418;
            // *(int64_t *)(v1438 + 80) = v1398;
            // *(int64_t *)(v1438 + 88) = v1423;
            // *(int64_t *)(v1438 + 96) = v1417;
            // *(int64_t *)(v1438 + 104) = *(int64_t *)(v1180 + 88);
            // *(char *)(v1438 + 112) = (char)v1414;
            // *(int16_t *)(v1438 + 113) = *(int16_t *)(v1180 + 105);
            l.v1439 = (l.v1148.wrapping_add(1_i64));
            l.v1156 = l.v1419;
            l.v1154 = l.v1393;
            l.v1412 = (l.v1420 as i32);
            l.v1147 = l.v1423;
            l.v1148 = l.v1439;
            l.v1149 = l.v1418;
            return Some(if (l.v1439 == l.v1146) { 128 } else { 130 });
        }
        128 => {
            l.v1130 = l.v1143;
            l.v1131 = l.v1411;
            l.v1132 = (l.v1157 as i8);
            l.v1133 = ((l.v1410 as i64) as i8);
            l.v1134 = l.v1144;
            l.v1135 = l.v1146;
            return Some(1010);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(860);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v1058 = l.v21;
            l.v1057 = l.v514;
            l.v956 = l.v20;
            l.v970 = l.v19;
            l.v1440 = ((l.v16 as i64) as i128);
            l.v969 = l.v512;
            l.v968 = l.v511;
            l.v967 = l.v509;
            l.v966 = l.v508;
            l.v965 = l.v507;
            l.v963 = l.v505;
            l.v962 = l.v503;
            l.v958 = l.v15;
            l.v961 = l.v501;
            l.n2 = ((l.v500 as i64) as i32);
            l.v960 = l.v14;
            l.v959 = ((l.v13 as i64) as i8);
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v1440 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v956;
            l.v616 = l.v1057;
            l.v617 = l.v1058;
            return Some(if (l.v17 == 2_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(150);
        }
        134 => {
            return Some(149);
        }
        135 => {
            l.v1442 = 0_i64;
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v1440 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v956;
            l.v616 = l.v1057;
            l.v617 = l.v1058;
            return Some(if (0_i64 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(150);
        }
        137 => {
            return Some(148);
        }
        138 => {
            l.v973 = l.v18;
            l.v1055 = ((l.v1440 as i64) as i128);
            return Some(if (l.v970 != 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(193);
        }
        140 => {
            return Some(147);
        }
        141 => {
            // unsigned char v1443 = llvm_ctpop_i8((char)v970);
            l.v1444 = (0_i64 as i128);
            // __asm_ucomisd(v1444, *(int64_t *)(v956 + (int64_t)&g111));
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v1444 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v956;
            l.v616 = l.v1057;
            l.v617 = l.v1058;
            l.v1055 = ((l.v1444 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(150);
        }
        143 => {
            return Some(146);
        }
        144 => {
            return Some(193);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v1445 = l.v617;
            l.v1446 = l.v616;
            l.v1447 = l.v614;
            l.v1448 = l.v612;
            l.v1449 = ((l.v610 as i64) as i128);
            l.v1450 = l.v609;
            l.v1451 = l.v608;
            l.v1452 = l.v607;
            l.v1453 = l.v606;
            l.v1454 = l.v964;
            l.v1455 = l.v605;
            l.v1456 = l.v604;
            l.v1457 = l.v603;
            l.v1458 = l.v602;
            l.v1459 = ((l.v601 as i64) as i32);
            l.v1460 = l.v600;
            l.v1461 = ((l.v599 as i64) as i8);
            // memcpy: memcpy(&v47, &v381, 528);
            l.v1205 = ((l.v1461 as i64) as i8);
            l.v1206 = l.v1460;
            l.v1207 = ((l.v1459 as i64) as i32);
            l.v1208 = l.v1458;
            l.v1209 = l.v1457;
            l.v1210 = l.v1456;
            l.v1211 = l.v1455;
            l.v1462 = l.v1454;
            l.v1212 = l.v1453;
            l.v1213 = l.v1452;
            l.v1214 = l.v1451;
            l.v1215 = l.v1450;
            l.v1216 = ((l.v1449 as i64) as i128);
            l.v1217 = l.v1448;
            l.v1218 = l.v1447;
            l.v1219 = l.v1446;
            l.v1220 = l.v1445;
            return Some(if (0_i64 >= 1_i64) { 151 } else { 152 });
        }
        151 => {
            // free((int64_t *)*(int64_t *)(v1447 + (int64_t)&g115));
            l.v1205 = ((l.v1461 as i64) as i8);
            l.v1206 = l.v1460;
            l.v1207 = ((l.v1459 as i64) as i32);
            l.v1208 = l.v1458;
            l.v1209 = l.v1457;
            l.v1210 = l.v1456;
            l.v1211 = l.v1455;
            l.v1462 = l.v1454;
            l.v1212 = l.v1453;
            l.v1213 = l.v1452;
            l.v1214 = l.v1451;
            l.v1215 = l.v1450;
            l.v1216 = ((l.v1449 as i64) as i128);
            l.v1217 = l.v1448;
            l.v1218 = l.v1447;
            l.v1219 = l.v1446;
            l.v1220 = l.v1445;
            return Some(152);
        }
        152 => {
            return Some(154);
        }
        153 => {
            return Some(154);
        }
        154 => {
            // memcpy: memcpy((int64_t *)(v1218 + (int64_t)&g110), &v47, 528);
            // *(char *)(v1218 + (int64_t)&g266) = 1;
            l.v618 = ((l.v1205 as i64) as i8);
            l.v619 = l.v1206;
            l.v620 = ((l.v1207 as i64) as i32);
            l.v502 = l.v1208;
            l.v621 = l.v1209;
            l.v504 = l.v1210;
            l.v506 = l.v1211;
            l.v972 = l.v1462;
            l.v622 = l.v1212;
            l.v623 = l.v1213;
            l.v624 = l.v1214;
            l.v625 = l.v1215;
            l.v626 = ((l.v1216 as i64) as i128);
            l.v627 = 528_i64;
            l.v19 = l.v1217;
            l.v629 = l.v1218;
            l.v630 = l.v1219;
            l.v21 = l.v1220;
            return Some(160);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v47 = 0_i64;
            l.v1061 = ((l.v1312 as i64) as i8);
            l.v1062 = ((l.v1313 as i64) as i8);
            l.v1063 = ((l.v1314 as i64) as i8);
            l.v1064 = ((l.v1315 as i64) as i32);
            l.v1065 = l.v1316;
            l.v1066 = ((l.v1317 as i64) as i32);
            l.v1067 = ((l.v43 as i64) as i8);
            l.v1068 = l.v42;
            l.v1069 = l.v1318;
            l.v1070 = l.v1319;
            l.v1071 = l.v1320;
            l.v1072 = l.v1321;
            l.v1073 = l.v1322;
            l.v1074 = ((l.v1323 as i64) as i8);
            l.v1075 = ((l.v1324 as i64) as i8);
            l.v1076 = ((l.v1325 as i64) as i16);
            l.v1077 = ((l.v1326 as i64) as i32);
            l.v1078 = l.v1327;
            l.v1079 = l.v39;
            l.v1080 = ((l.v1328 as i64) as i8);
            l.v1081 = l.v1329;
            l.v1082 = l.v1330;
            l.v1083 = l.v1331;
            l.v1084 = l.v1332;
            l.v1085 = l.v27;
            l.v1086 = l.v1333;
            l.v1087 = l.v1334;
            l.v1088 = 0_i64;
            l.v1089 = l.v48;
            l.v1090 = ((l.v59 as i64) as i128);
            l.v1091 = ((l.v62 as i64) as i128);
            l.v1092 = l.v35;
            l.v1093 = l.v27;
            return Some(207);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v181 = ((l.v41 as i64) as i8);
            l.v182 = l.v40;
            l.v183 = l.v166;
            l.v184 = l.v167;
            l.v185 = l.v168;
            l.v186 = l.v169;
            l.v187 = l.v170;
            l.v188 = ((l.v171 as i64) as i32);
            l.v189 = l.v172;
            l.v190 = l.v38;
            l.v191 = l.v173;
            l.v192 = l.v174;
            l.v193 = l.v175;
            l.v194 = l.v176;
            l.v195 = l.v177;
            l.v196 = l.v178;
            l.v197 = l.v179;
            l.v198 = ((l.v56 as i64) as i128);
            l.v199 = ((l.v60 as i64) as i128);
            panic!("allocation failed");
            l.v201 = l.v36;
            l.v202 = l.v28;
            l.v203 = l.v180;
            return Some(209);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part4(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v515 = l.v630;
            l.v20 = l.v629;
            l.v903 = l.v627;
            l.v1011 = ((l.v626 as i64) as i128);
            l.v513 = l.v625;
            l.v1012 = l.v624;
            l.v510 = l.v623;
            l.v1013 = l.v622;
            l.v1014 = l.v972;
            l.v1015 = l.v621;
            l.v1016 = ((l.v620 as i64) as i32);
            l.v1017 = l.v619;
            l.v1018 = ((l.v618 as i64) as i8);
            l.v1019 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 161 } else { 167 });
        }
        161 => {
            l.v895 = ((l.v1018 as i64) as i8);
            l.v896 = l.v1017;
            l.v897 = ((l.v1016 as i64) as i32);
            l.v898 = l.v1015;
            l.v899 = l.v1014;
            l.v900 = l.v1013;
            l.v901 = l.v1012;
            l.v902 = ((l.v1011 as i64) as i128);
            l.v919 = ((l.v1018 as i64) as i8);
            l.v917 = l.v1017;
            l.v915 = ((l.v1016 as i64) as i32);
            l.v913 = l.v1015;
            l.v911 = l.v1014;
            l.v909 = l.v1013;
            l.v907 = l.v1012;
            l.v905 = ((l.v1011 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(367);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(373);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(192);
        }
        167 => {
            l.v1020 = (0_i64 as u32);
            l.v1021 = ((l.v1018 as i64) as i8);
            l.v1022 = l.v1017;
            l.v1023 = ((l.v1016 as i64) as i32);
            l.v1024 = l.v1015;
            l.v1025 = l.v1014;
            l.v1026 = l.v1013;
            l.v1027 = l.v1012;
            l.v1028 = ((l.v1011 as i64) as i128);
            return Some(if ((l.v1020 as i64) != -1_i64) { 168 } else { 186 });
        }
        168 => {
            l.v1029 = ((l.v1020 as i64) as u64);
            l.v1030 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v1029 as i64).wrapping_rem(_d) } }) as u64);
            l.v1021 = ((l.v1018 as i64) as i8);
            l.v1022 = l.v1017;
            l.v1023 = ((l.v1016 as i64) as i32);
            l.v1024 = l.v1015;
            l.v1025 = l.v1014;
            l.v1026 = l.v1013;
            l.v1027 = l.v1012;
            l.v1028 = ((l.v1011 as i64) as i128);
            return Some(if (0_i64 > (l.v1030 as i64)) { 169 } else { 185 });
        }
        169 => {
            l.v1031 = 0_i64;
            l.v1032 = 0_i64;
            l.v1021 = ((l.v1018 as i64) as i8);
            l.v1022 = l.v1017;
            l.v1023 = ((l.v1016 as i64) as i32);
            l.v1024 = l.v1015;
            l.v1025 = l.v1014;
            l.v1026 = l.v1013;
            l.v1027 = l.v1012;
            l.v1028 = ((l.v1011 as i64) as i128);
            return Some(if (0_i64 == 1_i64) { 170 } else { 184 });
        }
        170 => {
            l.v1033 = (0_i64 as i8);
            l.v1021 = ((l.v1018 as i64) as i8);
            l.v1022 = l.v1017;
            l.v1023 = ((l.v1016 as i64) as i32);
            l.v1024 = l.v1015;
            l.v1025 = l.v1014;
            l.v1026 = l.v1013;
            l.v1027 = l.v1012;
            l.v1028 = ((l.v1011 as i64) as i128);
            return Some(if ((l.v1033 as i64) == 0_i64) { 171 } else { 183 });
        }
        171 => {
            l.v1034 = (0_i64 as i128);
            l.v1035 = 0_i64;
            l.v47 = 0_i64;
            l.v46 = 8_i64;
            l.v1036 = (0_i64 as i128);
            // __asm_movups_93(0, v1036);
            // __asm_movups_93((int128_t)v513, v1036);
            // function_130e130(&v47, v1029);
            l.v1037 = 0_i64;
            l.v1038 = (0_i64 as i128);
            l.v1039 = (0_i64 as i128);
            l.v1040 = (0_i64 as i128);
            l.v1041 = 0_i64;
            l.v1042 = 0_i64;
            l.v1043 = 0_i64;
            l.v381 = 0_i64;
            l.v1044 = 0_i64;
            // function_aa4ef0(__asm_movsd_92(v1035));
            l.v1045 = (0_i64 as i128);
            l.v1046 = (0_i64 as i128);
            l.v1047 = (0_i64 as i128);
            l.v1048 = (0_i64 as i128);
            l.v1049 = 0_i64;
            // __asm_movaps_94(__asm_movaps((int128_t)v1037));
            l.v1050 = 0_i64;
            l.v1051 = 0_i64;
            l.v1052 = 0_i64;
            l.v47 = l.v1052;
            return Some(if (l.v1049 != 0_i64) { 172 } else { 176 });
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if true { 174 } else { 175 });
        }
        174 => {
            // function_13130d0(&v47, v1044, v903);
            return Some(173);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(if (l.v1052 != 0_i64) { 177 } else { 178 });
        }
        177 => {
            // free((int64_t *)v46);
            return Some(178);
        }
        178 => {
            return Some(if (l.v510 != 0_i64) { 179 } else { 180 });
        }
        179 => {
            // free((int64_t *)v1051);
            return Some(180);
        }
        180 => {
            l.v1053 = (l.v1041 as i32);
            l.v1021 = (l.v1043 as i8);
            l.v1022 = l.v1043;
            l.v1023 = ((l.v1053 as i64) as i32);
            l.v1024 = l.v1042;
            l.v1025 = l.v1037;
            l.v1026 = 1_i64;
            l.v1027 = 0_i64;
            l.v1028 = ((l.v1045 as i64) as i128);
            return Some(if (l.v1050 != 0_i64) { 181 } else { 182 });
        }
        181 => {
            // free((int64_t *)1);
            l.v1021 = (l.v1043 as i8);
            l.v1022 = l.v1043;
            l.v1023 = ((l.v1053 as i64) as i32);
            l.v1024 = l.v1042;
            l.v1025 = l.v1037;
            l.v1026 = 1_i64;
            l.v1027 = l.v1050;
            l.v1028 = ((l.v1045 as i64) as i128);
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            // *v1019 = 0;
            l.v895 = ((l.v1021 as i64) as i8);
            l.v896 = l.v1022;
            l.v897 = ((l.v1023 as i64) as i32);
            l.v898 = l.v1024;
            l.v899 = l.v1025;
            l.v900 = l.v1026;
            l.v901 = l.v1027;
            l.v902 = ((l.v1028 as i64) as i128);
            l.v919 = ((l.v1021 as i64) as i8);
            l.v917 = l.v1022;
            l.v915 = ((l.v1023 as i64) as i32);
            l.v913 = l.v1024;
            l.v911 = l.v1025;
            l.v909 = l.v1026;
            l.v907 = l.v1027;
            l.v905 = ((l.v1028 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(373);
        }
        188 => {
            return Some(191);
        }
        189 => {
            return Some(367);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v1054 = ((l.v1055 as i64) as i128);
            l.v1056 = 0_i64;
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v1054 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v956;
            l.v616 = l.v1057;
            l.v617 = l.v1058;
            return Some(if (l.v1056 != l.v960) { 194 } else { 196 });
        }
        194 => {
            return Some(150);
        }
        195 => {
            return Some(206);
        }
        196 => {
            l.v954 = ((l.v1054 as i64) as i128);
            return Some(if (l.v960 != 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(398);
        }
        198 => {
            return Some(205);
        }
        199 => {
            // unsigned char v1059 = llvm_ctpop_i8(v959);
            l.v1060 = (0_i64 as i128);
            // __asm_ucomisd(v1060, *(int64_t *)(v956 + (int64_t)&g113));
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v1060 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v956;
            l.v616 = l.v1057;
            l.v617 = l.v1058;
            l.v954 = ((l.v1060 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part5(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(150);
        }
        201 => {
            return Some(204);
        }
        202 => {
            return Some(398);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v348 = ((l.v1061 as i64) as i8);
            l.v346 = ((l.v1062 as i64) as i8);
            l.v344 = ((l.v1063 as i64) as i8);
            l.v342 = ((l.v1064 as i64) as i32);
            l.v340 = l.v1065;
            l.v338 = ((l.v1066 as i64) as i32);
            l.v336 = ((l.v1067 as i64) as i8);
            l.v334 = l.v1068;
            l.v332 = l.v1069;
            l.v330 = l.v1070;
            l.v328 = l.v1071;
            l.v326 = l.v1072;
            l.v324 = l.v1073;
            l.v322 = ((l.v1074 as i64) as i8);
            l.v320 = ((l.v1075 as i64) as i8);
            l.v318 = ((l.v1076 as i64) as i16);
            l.v316 = ((l.v1077 as i64) as i32);
            l.v314 = l.v1078;
            l.v312 = l.v1079;
            l.v310 = ((l.v1080 as i64) as i8);
            l.v308 = l.v1081;
            l.v306 = l.v1082;
            l.v305 = l.v1083;
            l.v303 = l.v1084;
            l.v301 = l.v1085;
            l.v299 = l.v1086;
            l.v297 = l.v1087;
            l.v351 = l.v1088;
            l.v295 = l.v1089;
            l.v294 = ((l.v1090 as i64) as i128);
            l.v292 = ((l.v1091 as i64) as i128);
            l.v290 = l.v1092;
            l.v352 = l.v1093;
            l.v288 = l.v47;
            return Some(281);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v204 = (l.v200.wrapping_add(1_i64));
            l.v205 = ((l.v181 as i64) as i8);
            l.v206 = l.v182;
            l.v207 = l.v183;
            l.v208 = l.v184;
            l.v209 = l.v185;
            l.v210 = l.v186;
            l.v211 = l.v187;
            l.v212 = ((l.v188 as i64) as i32);
            l.v213 = l.v189;
            l.v214 = l.v190;
            l.v215 = l.v191;
            l.v217 = l.v216;
            l.v219 = l.v218;
            l.v220 = l.v192;
            l.v221 = l.v193;
            l.v222 = l.v194;
            l.v223 = l.v195;
            l.v224 = l.v196;
            l.v225 = l.v197;
            l.v226 = (0_i64 as i8);
            l.v227 = (0_i64 != 0_i64);
            l.v228 = ((l.v199 as i64) as i128);
            l.v229 = l.v201;
            l.v230 = l.v202;
            l.v231 = l.v203;
            l.v232 = ((l.v181 as i64) as i8);
            l.v233 = l.v182;
            l.v234 = ((l.v188 as i64) as i32);
            l.v235 = l.v189;
            l.v236 = l.v190;
            l.v237 = l.v191;
            l.v238 = l.v192;
            l.v239 = l.v193;
            l.v240 = l.v194;
            l.v241 = l.v195;
            l.v242 = l.v196;
            l.v243 = l.v197;
            l.v244 = ((l.v198 as i64) as i128);
            l.v245 = ((l.v199 as i64) as i128);
            l.v246 = l.v192;
            return Some(if (l.v204 != 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(291);
        }
        211 => {
            return Some(214);
        }
        212 => {
            return Some(349);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v247 = ((l.v66 as i64) as i128);
            l.v248 = ((l.v64 as i64) as i128);
            l.v249 = ((l.v61 as i64) as i128);
            l.v250 = (0_i64 as i8);
            l.v251 = (l.v250 as i64);
            l.v252 = 0_i64;
            l.v253 = 0_i64;
            l.v254 = 0_i64;
            l.v255 = (0_i64 as i8);
            return Some(if ((l.v255 as i64) != 0_i64) { 216 } else { 218 });
        }
        216 => {
            l.v256 = 0_i64;
            return Some(498);
        }
        217 => {
            return Some(280);
        }
        218 => {
            // unsigned char v273 = llvm_ctpop_i8(v255);
            l.v274 = 0_i64;
            // __asm_ucomisd(v247, *(int64_t *)v274);
            l.v256 = l.v274;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(498);
        }
        220 => {
            return Some(279);
        }
        221 => {
            l.v275 = (0_i64 as i128);
            // __asm_ucomisd(v275, *(int64_t *)(a1 + (int64_t)&g149));
            l.v256 = l.v274;
            return Some(if (l.v34 != 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(498);
        }
        223 => {
            return Some(278);
        }
        224 => {
            l.v276 = 0_i64;
            l.v256 = l.v274;
            return Some(if (l.v276 != 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(498);
        }
        226 => {
            return Some(277);
        }
        227 => {
            // unsigned char v277 = llvm_ctpop_i8((char)v276);
            // __asm_ucomisd(v58, *(int64_t *)(a1 + (int64_t)&g153));
            l.v256 = l.v274;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(498);
        }
        229 => {
            return Some(276);
        }
        230 => {
            // __asm_ucomisd(v248, *(int64_t *)(a1 + (int64_t)&g154));
            l.v278 = (0_i64 as i32);
            l.v256 = l.v274;
            return Some(if ((l.v278 as i64) != l.v24) { 231 } else { 233 });
        }
        231 => {
            return Some(498);
        }
        232 => {
            return Some(275);
        }
        233 => {
            l.v256 = l.v274;
            return Some(if (0_i64 != (l.v250 as i64)) { 234 } else { 236 });
        }
        234 => {
            return Some(498);
        }
        235 => {
            return Some(274);
        }
        236 => {
            l.v279 = (0_i64 as i8);
            l.v256 = l.v274;
            return Some(if ((l.v279 as i64) != l.v37) { 237 } else { 239 });
        }
        237 => {
            return Some(498);
        }
        238 => {
            return Some(273);
        }
        239 => {
            l.v280 = (0_i64 as i8);
            l.v281 = ((l.v33.wrapping_sub((l.v280 as i64))) as i8);
            l.v256 = l.v274;
            return Some(if ((l.v281 as i64) != 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part6(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(498);
        }
        241 => {
            return Some(272);
        }
        242 => {
            // unsigned char v282 = llvm_ctpop_i8(v281);
            // __asm_ucomisd(v67, *(int64_t *)(a1 + (int64_t)&g155));
            l.v256 = l.v274;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(498);
        }
        244 => {
            return Some(271);
        }
        245 => {
            l.v283 = (0_i64 as i8);
            l.v256 = l.v274;
            return Some(if ((l.v283 as i64) != l.v25) { 246 } else { 248 });
        }
        246 => {
            return Some(498);
        }
        247 => {
            return Some(270);
        }
        248 => {
            l.v284 = 0_i64;
            l.v256 = l.v274;
            return Some(if (l.v284 != 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(498);
        }
        250 => {
            return Some(269);
        }
        251 => {
            // unsigned char v285 = llvm_ctpop_i8((char)v284);
            // __asm_ucomisd(v249, *(int64_t *)(a1 + (int64_t)&g146));
            l.v256 = l.v274;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(498);
        }
        253 => {
            return Some(268);
        }
        254 => {
            l.v286 = (0_i64 as i128);
            // __asm_ucomisd(v286, *(int64_t *)(a1 + (int64_t)&g147));
            l.v256 = l.v274;
            return Some(if (l.v252 != 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(498);
        }
        256 => {
            return Some(267);
        }
        257 => {
            l.v256 = l.v274;
            return Some(if (l.v253 != 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(498);
        }
        259 => {
            return Some(266);
        }
        260 => {
            l.v256 = l.v274;
            l.v263 = ((l.v1 as i64) as i8);
            l.v262 = (l.v1 as i64);
            l.v261 = (l.v1 as i64);
            l.v268 = l.v52;
            l.v270 = l.a1;
            l.v269 = l.a3;
            l.v264 = l.v44;
            l.v267 = l.v45;
            l.v265 = l.v51;
            l.v266 = l.result2;
            l.v271 = ((l.v58 as i64) as i128);
            l.v272 = ((l.v249 as i64) as i128);
            l.v260 = l.v34;
            l.v259 = l.v253;
            l.v258 = l.a1;
            l.v257 = l.v251;
            return Some(if (0_i64 == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(461);
        }
        262 => {
            return Some(265);
        }
        263 => {
            return Some(498);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part7(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v287 = l.v288;
            l.v289 = l.v290;
            l.v291 = ((l.v292 as i64) as i128);
            l.v293 = ((l.v294 as i64) as i128);
            l.v124 = l.v295;
            l.v296 = l.v297;
            l.v298 = l.v299;
            l.v300 = l.v301;
            l.v302 = l.v303;
            l.v304 = l.v305;
            l.v123 = l.v306;
            l.v307 = l.v308;
            l.v309 = ((l.v310 as i64) as i8);
            l.v311 = l.v312;
            l.v313 = l.v314;
            l.v315 = ((l.v316 as i64) as i32);
            l.v317 = ((l.v318 as i64) as i16);
            l.v319 = ((l.v320 as i64) as i8);
            l.v321 = ((l.v322 as i64) as i8);
            l.v323 = l.v324;
            l.v325 = l.v326;
            l.v327 = l.v328;
            l.v329 = l.v330;
            l.v331 = l.v332;
            l.v333 = l.v334;
            l.v335 = ((l.v336 as i64) as i8);
            l.v337 = ((l.v338 as i64) as i32);
            l.v339 = l.v340;
            l.v341 = ((l.v342 as i64) as i32);
            l.v343 = ((l.v344 as i64) as i8);
            l.v345 = ((l.v346 as i64) as i8);
            l.v347 = ((l.v348 as i64) as i8);
            l.v349 = l.v46;
            l.v350 = (0_i64 as i128);
            // *(int64_t *)(a1 + (int64_t)&g26) = v352;
            // *(int64_t *)(a1 + (int64_t)&g27) = __asm_movsd(v350);
            l.v353 = 0_i64;
            l.v354 = 1_i64;
            return Some(if (l.v353 == 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(430);
        }
        283 => {
            return Some(290);
        }
        284 => {
            l.v378 = 0_i64;
            l.size = (l.v353 as i32);
            l.mem2 = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v368 = ((l.v335 as i64) as i8);
            l.v367 = l.v333;
            l.v363 = l.v331;
            l.v362 = l.v329;
            l.v361 = l.v327;
            l.v360 = l.v325;
            l.v359 = l.v323;
            l.v364 = ((l.v315 as i64) as i32);
            l.v365 = l.v313;
            l.v366 = l.v311;
            l.v373 = l.v307;
            l.v375 = l.v123;
            l.v374 = l.v304;
            l.v369 = l.v302;
            l.v372 = l.v300;
            l.v370 = l.v298;
            l.v371 = l.v296;
            l.v376 = ((l.v350 as i64) as i128);
            l.v377 = ((l.v293 as i64) as i128);
            l.v358 = l.v289;
            l.v357 = l.v378;
            l.v355 = l.v287;
            l.v356 = l.v353;
            return Some(if l.mem2.is_empty() { 285 } else { 287 });
        }
        285 => {
            return Some(588);
        }
        286 => {
            return Some(289);
        }
        287 => {
            // memcpy: memcpy(mem2, (int64_t *)v378, size);
            l.v354 = (l.mem2.len() as i64);
            return Some(430);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v379 = l.v246;
            l.v380 = l.v238;
            // memcpy: memcpy(&v47, &v381, 376);
            return Some(if (0_i64 != 0_i64) { 292 } else { 293 });
        }
        292 => {
            // free((int64_t *)*(int64_t *)(v379 + (int64_t)&g33));
            return Some(293);
        }
        293 => {
            return Some(if (0_i64 != 0_i64) { 294 } else { 295 });
        }
        294 => {
            // free((int64_t *)*(int64_t *)(v379 + (int64_t)&g36));
            return Some(295);
        }
        295 => {
            l.v382 = 0_i64;
            l.v383 = 0_i64;
            return Some(if (l.v383 != 0_i64) { 296 } else { 312 });
        }
        296 => {
            l.v384 = l.v383;
            l.v385 = (l.v382.wrapping_add(56_i64));
            return Some(if (0_i64 >= 1_i64) { 297 } else { 298 });
        }
        297 => {
            // free((int64_t *)*(int64_t *)(v385 - 24));
            return Some(298);
        }
        298 => {
            return Some(if (0_i64 != 0_i64) { 299 } else { 300 });
        }
        299 => {
            // free((int64_t *)*(int64_t *)(v385 - 48));
            return Some(300);
        }
        300 => {
            return Some(if (0_i64 >= 1_i64) { 301 } else { 302 });
        }
        301 => {
            // free((int64_t *)*(int64_t *)v385);
            return Some(302);
        }
        302 => {
            // v384--;
            l.v386 = (l.v385.wrapping_add(120_i64));
            return Some(303);
        }
        303 => {
            return Some(if (l.v384 != 0_i64) { 304 } else { 311 });
        }
        304 => {
            l.v385 = l.v386;
            return Some(if (0_i64 >= 1_i64) { 305 } else { 306 });
        }
        305 => {
            // free((int64_t *)*(int64_t *)(v385 - 24));
            return Some(306);
        }
        306 => {
            return Some(if (0_i64 != 0_i64) { 307 } else { 308 });
        }
        307 => {
            // free((int64_t *)*(int64_t *)(v385 - 48));
            return Some(308);
        }
        308 => {
            return Some(if (0_i64 >= 1_i64) { 309 } else { 310 });
        }
        309 => {
            // free((int64_t *)*(int64_t *)v385);
            return Some(310);
        }
        310 => {
            // v384--;
            l.v386 = (l.v385.wrapping_add(120_i64));
            return Some(303);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if (0_i64 != 0_i64) { 313 } else { 314 });
        }
        313 => {
            // free((int64_t *)v382);
            return Some(314);
        }
        314 => {
            // function_addad0((int64_t *)(v379 + (int64_t)&g47));
            return Some(if (0_i64 >= 1_i64) { 315 } else { 316 });
        }
        315 => {
            // free((int64_t *)*(int64_t *)(v379 + (int64_t)&g44));
            return Some(316);
        }
        316 => {
            return Some(if (0_i64 >= 1_i64) { 317 } else { 318 });
        }
        317 => {
            // free((int64_t *)*(int64_t *)(v379 + (int64_t)&g46));
            return Some(318);
        }
        318 => {
            return Some(if (0_i64 != 0_i64) { 319 } else { 320 });
        }
        319 => {
            // free((int64_t *)*(int64_t *)(v379 + (int64_t)&g42));
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part8(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.v387 = 0_i64;
            l.v388 = l.v379;
            l.v389 = 0_i64;
            return Some(if (l.v387 != -1_i64) { 321 } else { 347 });
        }
        321 => {
            l.v390 = 0_i64;
            l.v391 = 0_i64;
            return Some(if (l.v391 != 0_i64) { 322 } else { 342 });
        }
        322 => {
            l.v392 = l.v391;
            l.v393 = (l.v390.wrapping_add(80_i64));
            return Some(if (0_i64 >= 1_i64) { 323 } else { 324 });
        }
        323 => {
            // free((int64_t *)*(int64_t *)(v393 - 48));
            return Some(324);
        }
        324 => {
            return Some(if (0_i64 != 0_i64) { 325 } else { 326 });
        }
        325 => {
            // free((int64_t *)*(int64_t *)(v393 - 72));
            return Some(326);
        }
        326 => {
            return Some(if (0_i64 >= 1_i64) { 327 } else { 328 });
        }
        327 => {
            // free((int64_t *)*(int64_t *)(v393 - 24));
            return Some(328);
        }
        328 => {
            return Some(if (0_i64 >= 1_i64) { 329 } else { 330 });
        }
        329 => {
            // free((int64_t *)*(int64_t *)v393);
            return Some(330);
        }
        330 => {
            // v392--;
            l.v394 = (l.v393.wrapping_add(120_i64));
            return Some(331);
        }
        331 => {
            return Some(if (l.v392 != 0_i64) { 332 } else { 341 });
        }
        332 => {
            l.v393 = l.v394;
            return Some(if (0_i64 >= 1_i64) { 333 } else { 334 });
        }
        333 => {
            // free((int64_t *)*(int64_t *)(v393 - 48));
            return Some(334);
        }
        334 => {
            return Some(if (0_i64 != 0_i64) { 335 } else { 336 });
        }
        335 => {
            // free((int64_t *)*(int64_t *)(v393 - 72));
            return Some(336);
        }
        336 => {
            return Some(if (0_i64 >= 1_i64) { 337 } else { 338 });
        }
        337 => {
            // free((int64_t *)*(int64_t *)(v393 - 24));
            return Some(338);
        }
        338 => {
            return Some(if (0_i64 >= 1_i64) { 339 } else { 340 });
        }
        339 => {
            // free((int64_t *)*(int64_t *)v393);
            return Some(340);
        }
        340 => {
            // v392--;
            l.v394 = (l.v393.wrapping_add(120_i64));
            return Some(331);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if (l.v387 != 0_i64) { 343 } else { 344 });
        }
        343 => {
            // free((int64_t *)v390);
            return Some(344);
        }
        344 => {
            l.v388 = l.v380;
            l.v389 = l.v390;
            return Some(if (0_i64 != 0_i64) { 345 } else { 346 });
        }
        345 => {
            l.v395 = 0_i64;
            // free((int64_t *)v395);
            l.v388 = l.v380;
            l.v389 = l.v390;
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v396 = 0_i64;
            // memcpy: memcpy((int64_t *)v396, &v47, 376);
            // *(char *)(v388 + (int64_t)&g265) = 1;
            l.v263 = ((l.v232 as i64) as i8);
            l.v262 = l.v233;
            l.v397 = ((l.v234 as i64) as i32);
            l.v398 = l.v235;
            l.v261 = l.v236;
            l.v268 = l.v237;
            l.v270 = l.v380;
            l.v269 = l.v239;
            l.v264 = l.v240;
            l.v267 = l.v241;
            l.v265 = l.v242;
            l.v266 = l.v243;
            l.v271 = ((l.v244 as i64) as i128);
            l.v272 = ((l.v245 as i64) as i128);
            l.v260 = 376_i64;
            l.v259 = l.v396;
            l.v258 = l.v388;
            l.v257 = l.v389;
            return Some(461);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v864 = ((l.v228 as i64) as i128);
            l.v865 = l.v225;
            l.v866 = l.v224;
            l.v867 = l.v223;
            l.v868 = l.v222;
            l.v869 = l.v221;
            l.v870 = l.v220;
            l.v871 = l.v215;
            l.v872 = l.v214;
            l.v873 = l.v213;
            l.v874 = ((l.v212 as i64) as i32);
            l.v875 = l.v206;
            l.v876 = ((l.v205 as i64) as i8);
            l.v877 = (0_i64 as i128);
            l.v878 = 0_i64;
            // __asm_ucomisd(v877, v878);
            l.v232 = ((l.v876 as i64) as i8);
            l.v233 = l.v875;
            l.v234 = ((l.v874 as i64) as i32);
            l.v235 = l.v873;
            l.v236 = l.v872;
            l.v237 = l.v871;
            l.v238 = l.v870;
            l.v239 = l.v869;
            l.v240 = l.v868;
            l.v241 = l.v867;
            l.v242 = l.v866;
            l.v243 = l.v865;
            l.v244 = ((l.v877 as i64) as i128);
            l.v245 = ((l.v864 as i64) as i128);
            l.v246 = l.v870;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(291);
        }
        351 => {
            return Some(366);
        }
        352 => {
            l.v879 = (0_i64 as i128);
            l.v880 = 0_i64;
            // __asm_ucomisd(v879, v880);
            l.v881 = 0_i64;
            l.v232 = ((l.v876 as i64) as i8);
            l.v233 = l.v875;
            l.v234 = ((l.v874 as i64) as i32);
            l.v235 = l.v873;
            l.v236 = l.v872;
            l.v237 = l.v871;
            l.v238 = l.v870;
            l.v239 = l.v869;
            l.v240 = l.v868;
            l.v241 = l.v867;
            l.v242 = l.v866;
            l.v243 = l.v865;
            l.v244 = ((l.v879 as i64) as i128);
            l.v245 = ((l.v864 as i64) as i128);
            l.v246 = l.v870;
            return Some(if (l.v881 == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(291);
        }
        354 => {
            return Some(365);
        }
        355 => {
            l.v882 = l.v230;
            l.v883 = l.v229;
            l.v884 = l.v219;
            l.v885 = l.v217;
            l.v886 = l.v211;
            l.v887 = l.v210;
            l.v888 = l.v209;
            l.v889 = l.v208;
            l.v890 = l.v207;
            l.v891 = 0_i64;
            l.v892 = 0_i64;
            l.v551 = ((l.v876 as i64) as i8);
            l.v552 = l.v875;
            l.v553 = l.v890;
            l.v554 = l.v889;
            l.v555 = l.v888;
            l.v556 = l.v887;
            l.v557 = l.v886;
            l.v558 = ((l.v874 as i64) as i32);
            l.v559 = l.v873;
            l.v560 = l.v872;
            l.v561 = l.v871;
            l.v586 = l.v885;
            l.v588 = l.v884;
            l.v562 = l.v870;
            l.v563 = l.v869;
            l.v564 = l.v868;
            l.v565 = l.v867;
            l.v566 = l.v866;
            l.v567 = l.v865;
            l.v568 = ((l.v879 as i64) as i128);
            l.v569 = ((l.v864 as i64) as i128);
            l.v570 = l.v892;
            l.v571 = l.v883;
            l.v572 = l.v882;
            l.v573 = l.v231;
            return Some(if (l.v231 == (0_i64.wrapping_neg())) { 356 } else { 358 });
        }
        356 => {
            return Some(633);
        }
        357 => {
            return Some(364);
        }
        358 => {
            l.v893 = 0_i64;
            l.v574 = ((l.v876 as i64) as i8);
            l.v575 = l.v875;
            l.v576 = l.v890;
            l.v577 = l.v889;
            l.v578 = l.v888;
            l.v579 = l.v887;
            l.v580 = l.v886;
            l.v581 = ((l.v874 as i64) as i32);
            l.v582 = l.v873;
            l.v583 = l.v872;
            l.v584 = l.v871;
            l.v585 = l.v885;
            l.v587 = l.v884;
            l.v589 = l.v870;
            l.v590 = l.v869;
            l.v591 = l.v868;
            l.v592 = l.v867;
            l.v593 = l.v866;
            l.v594 = l.v865;
            l.v595 = ((l.v879 as i64) as i128);
            l.v596 = ((l.v864 as i64) as i128);
            l.v597 = l.v883;
            l.v598 = l.v882;
            l.v232 = ((l.v876 as i64) as i8);
            l.v233 = l.v875;
            l.v234 = ((l.v874 as i64) as i32);
            l.v235 = l.v873;
            l.v236 = l.v872;
            l.v237 = l.v871;
            l.v238 = l.v870;
            l.v239 = l.v869;
            l.v240 = l.v868;
            l.v241 = l.v867;
            l.v242 = l.v866;
            l.v243 = l.v865;
            l.v244 = ((l.v879 as i64) as i128);
            l.v245 = ((l.v864 as i64) as i128);
            l.v246 = l.v870;
            return Some(if (l.v893 == 0_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(291);
        }
        _ => None,
    }
}

// split-helper 10/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part9(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(363);
        }
        361 => {
            return Some(750);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v894 = 0_i64;
            l.v13 = ((l.v895 as i64) as i8);
            l.v14 = l.v896;
            l.v495 = ((l.v897 as i64) as i32);
            l.v15 = l.v898;
            l.v493 = l.v899;
            l.v491 = l.v900;
            l.v474 = l.v901;
            l.v472 = ((l.v902 as i64) as i128);
            l.v478 = l.v894;
            l.v476 = l.v901;
            l.v477 = ((l.v902 as i64) as i128);
            l.result = l.v894;
            l.v479 = l.v903;
            return Some(if (l.v894 != 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(532);
        }
        369 => {
            return Some(372);
        }
        370 => {
            return Some(560);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v904 = ((l.v905 as i64) as i128);
            l.v906 = l.v907;
            l.v908 = l.v909;
            l.v910 = l.v911;
            l.v912 = l.v913;
            l.v914 = ((l.v915 as i64) as i32);
            l.v916 = l.v917;
            l.v918 = ((l.v919 as i64) as i8);
            l.v920 = (0_i64 as u32);
            l.v921 = ((l.v918 as i64) as i8);
            l.v922 = l.v916;
            l.v923 = ((l.v914 as i64) as i32);
            l.v924 = l.v912;
            l.v925 = l.v910;
            l.v926 = l.v908;
            l.v927 = l.v906;
            l.v928 = ((l.v904 as i64) as i128);
            return Some(if ((l.v920 as i64) != -1_i64) { 374 } else { 392 });
        }
        374 => {
            l.v929 = ((l.v920 as i64) as u64);
            l.v930 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v929 as i64).wrapping_rem(_d) } }) as u64);
            l.v921 = ((l.v918 as i64) as i8);
            l.v922 = l.v916;
            l.v923 = ((l.v914 as i64) as i32);
            l.v924 = l.v912;
            l.v925 = l.v910;
            l.v926 = l.v908;
            l.v927 = l.v906;
            l.v928 = ((l.v904 as i64) as i128);
            return Some(if (0_i64 > (l.v930 as i64)) { 375 } else { 391 });
        }
        375 => {
            l.v931 = 0_i64;
            l.v932 = 0_i64;
            l.v921 = ((l.v918 as i64) as i8);
            l.v922 = l.v916;
            l.v923 = ((l.v914 as i64) as i32);
            l.v924 = l.v912;
            l.v925 = l.v910;
            l.v926 = l.v908;
            l.v927 = l.v906;
            l.v928 = ((l.v904 as i64) as i128);
            return Some(if (0_i64 == 1_i64) { 376 } else { 390 });
        }
        376 => {
            l.v933 = (0_i64 as i8);
            l.v921 = ((l.v918 as i64) as i8);
            l.v922 = l.v916;
            l.v923 = ((l.v914 as i64) as i32);
            l.v924 = l.v912;
            l.v925 = l.v910;
            l.v926 = l.v908;
            l.v927 = l.v906;
            l.v928 = ((l.v904 as i64) as i128);
            return Some(if ((l.v933 as i64) == 0_i64) { 377 } else { 389 });
        }
        377 => {
            l.v47 = 0_i64;
            l.v46 = 8_i64;
            l.v934 = (0_i64 as i128);
            // __asm_movups_93(0, v934);
            // __asm_movups_93((int128_t)v513, v934);
            // function_130e130(&v47, v929);
            l.v935 = 0_i64;
            l.v936 = (0_i64 as i128);
            l.v937 = (0_i64 as i128);
            l.v938 = (0_i64 as i128);
            l.v939 = 0_i64;
            l.v940 = 0_i64;
            l.v941 = 0_i64;
            l.v381 = 0_i64;
            l.v942 = 0_i64;
            // function_aa5760(v20, &v381);
            l.v943 = (0_i64 as i128);
            l.v944 = (0_i64 as i128);
            l.v945 = (0_i64 as i128);
            l.v946 = (0_i64 as i128);
            l.v947 = 0_i64;
            // __asm_movaps_94(__asm_movaps((int128_t)v935));
            l.v948 = 0_i64;
            l.v949 = 0_i64;
            l.v950 = 0_i64;
            l.v47 = l.v950;
            return Some(if (l.v947 != 0_i64) { 378 } else { 382 });
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if true { 380 } else { 381 });
        }
        380 => {
            // function_13130d0(&v47, v942, v903);
            return Some(379);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(if (l.v950 != 0_i64) { 383 } else { 384 });
        }
        383 => {
            // free((int64_t *)v46);
            return Some(384);
        }
        384 => {
            return Some(if (l.v510 != 0_i64) { 385 } else { 386 });
        }
        385 => {
            // free((int64_t *)v949);
            return Some(386);
        }
        386 => {
            l.v951 = (l.v939 as i32);
            l.v921 = (l.v941 as i8);
            l.v922 = l.v941;
            l.v923 = ((l.v951 as i64) as i32);
            l.v924 = l.v940;
            l.v925 = l.v935;
            l.v926 = 1_i64;
            l.v927 = 0_i64;
            l.v928 = ((l.v943 as i64) as i128);
            return Some(if (l.v948 != 0_i64) { 387 } else { 388 });
        }
        387 => {
            // free((int64_t *)1);
            l.v921 = (l.v941 as i8);
            l.v922 = l.v941;
            l.v923 = ((l.v951 as i64) as i32);
            l.v924 = l.v940;
            l.v925 = l.v935;
            l.v926 = 1_i64;
            l.v927 = l.v948;
            l.v928 = ((l.v943 as i64) as i128);
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            // *(char *)(v20 + (int64_t)&g265) = 0;
            l.v952 = 0_i64;
            l.v13 = ((l.v921 as i64) as i8);
            l.v14 = l.v922;
            l.v495 = ((l.v923 as i64) as i32);
            l.v15 = l.v924;
            l.v493 = l.v925;
            l.v491 = l.v926;
            l.v474 = l.v927;
            l.v472 = ((l.v928 as i64) as i128);
            l.v478 = l.v952;
            l.v476 = l.v927;
            l.v477 = ((l.v928 as i64) as i128);
            l.result = l.v952;
            l.v479 = l.v903;
            return Some(if (l.v952 == 0_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(560);
        }
        394 => {
            return Some(397);
        }
        395 => {
            return Some(532);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v953 = ((l.v954 as i64) as i128);
            l.v955 = 0_i64;
            return Some(if (l.v958 == -1_i64) { 399 } else { 409 });
        }
        399 => {
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = -1_i64;
            return Some(if (l.v955 != -1_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part10(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(150);
        }
        401 => {
            return Some(408);
        }
        402 => {
            l.v971 = 0_i64;
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = -1_i64;
            l.v618 = ((l.v959 as i64) as i8);
            l.v619 = l.v960;
            l.v620 = ((l.n2 as i64) as i32);
            l.v502 = l.v961;
            l.v621 = l.v958;
            l.v504 = l.v962;
            l.v506 = l.v963;
            l.v972 = l.v965;
            l.v622 = l.v966;
            l.v623 = l.v967;
            l.v624 = l.v968;
            l.v625 = l.v969;
            l.v626 = ((l.v953 as i64) as i128);
            l.v627 = l.v973;
            l.v19 = l.v970;
            l.v629 = l.v962;
            l.v630 = l.v963;
            l.v21 = -1_i64;
            return Some(if (l.v971 == 0_i64) { 403 } else { 405 });
        }
        403 => {
            return Some(150);
        }
        404 => {
            return Some(407);
        }
        405 => {
            return Some(160);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(429);
        }
        409 => {
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = l.v958;
            return Some(if (l.v955 == -1_i64) { 410 } else { 412 });
        }
        410 => {
            return Some(150);
        }
        411 => {
            return Some(428);
        }
        412 => {
            l.v974 = (l.n2 as i64);
            l.v975 = 0_i64;
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v970;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = l.v958;
            return Some(if (l.v975 != l.v974) { 413 } else { 415 });
        }
        413 => {
            return Some(150);
        }
        414 => {
            return Some(427);
        }
        415 => {
            l.data4 = 0_i64;
            l.data3 = l.v961;
            l.v976 = (0_i64 as i32);
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v961;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = l.v958;
            return Some(if ((l.v976 as i64) != 0_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(150);
        }
        417 => {
            return Some(426);
        }
        418 => {
            l.v977 = 0_i64;
            l.v599 = ((l.v959 as i64) as i8);
            l.v600 = l.v960;
            l.v601 = ((l.n2 as i64) as i32);
            l.v602 = l.v961;
            l.v603 = l.v958;
            l.v604 = l.v962;
            l.v605 = l.v963;
            l.v964 = l.v965;
            l.v606 = l.v966;
            l.v607 = l.v967;
            l.v608 = l.v968;
            l.v609 = l.v969;
            l.v610 = ((l.v953 as i64) as i128);
            l.v612 = l.v961;
            l.v614 = l.v962;
            l.v616 = l.v963;
            l.v617 = l.v958;
            return Some(if (l.v977 == 0_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(150);
        }
        420 => {
            return Some(425);
        }
        421 => {
            l.v618 = ((l.v959 as i64) as i8);
            l.v619 = l.v960;
            l.v620 = ((l.n2 as i64) as i32);
            l.v502 = l.v961;
            l.v621 = l.v958;
            l.v504 = l.v962;
            l.v506 = l.v963;
            l.v972 = l.v965;
            l.v622 = l.v966;
            l.v623 = l.v967;
            l.v624 = l.v968;
            l.v625 = l.v969;
            l.v626 = ((l.v953 as i64) as i128);
            l.v627 = l.v974;
            l.v19 = l.v961;
            l.v629 = l.v962;
            l.v630 = l.v963;
            l.v21 = 0_i64;
            return Some(if (l.v958 != 0_i64) { 422 } else { 423 });
        }
        422 => {
            // free(data3);
            l.v618 = ((l.v959 as i64) as i8);
            l.v619 = l.v960;
            l.v620 = ((l.n2 as i64) as i32);
            l.v502 = l.v961;
            l.v621 = l.v958;
            l.v504 = l.v962;
            l.v506 = l.v963;
            l.v972 = l.v965;
            l.v622 = l.v966;
            l.v623 = l.v967;
            l.v624 = l.v968;
            l.v625 = l.v969;
            l.v626 = ((l.v953 as i64) as i128);
            l.v627 = l.v974;
            l.v19 = l.v961;
            l.v629 = l.v962;
            l.v630 = l.v963;
            l.v21 = l.v958;
            return Some(423);
        }
        423 => {
            return Some(160);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v846 = l.v354;
            // function_a967e0(a1, "chatTextOutlinechatOpoldScoreboardleaderTypescoreBoardTriggeruiScalingscaleUIhideNamesshowMessageschatFilterrgba(255...
            l.v844 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 431 } else { 433 });
        }
        431 => {
            // __asm_movq_98(v124, __asm_movq(0x3ff0000000000000));
            l.v126 = ((l.v293 as i64) as i128);
            l.v127 = l.a1;
            return Some(592);
        }
        432 => {
            return Some(460);
        }
        433 => {
            l.v978 = 0_i64;
            l.v979 = 0_i64;
            l.v980 = 0_i64;
            l.v981 = 0_i64;
            l.v982 = (0_i64 as i128);
            l.v983 = (0_i64 as i128);
            l.v984 = (0_i64 as i128);
            // __asm_movq_98(v124, __asm_movq(0x3ff0000000000000));
            l.v985 = 0_i64;
            l.v986 = 0_i64;
            l.v987 = ((l.v984 as i64) as i128);
            l.v988 = ((l.v983 as i64) as i128);
            l.v989 = 0_i64;
            l.v990 = (0_i64 as i128);
            l.v125 = (0_i64 as i128);
            l.v991 = (0_i64 as i32);
            l.v992 = ((l.v988 as i64) as i128);
            l.v993 = ((l.v987 as i64) as i128);
            l.v994 = ((l.v990 as i64) as i128);
            l.v995 = l.v985;
            return Some(if ((l.v991 as i64) != 0_i64) { 434 } else { 444 });
        }
        434 => {
            l.v996 = 0_i64;
            // __asm_movdqa_99(v990);
            l.v997 = 0_i64;
            l.v121 = ((l.v988 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(58);
        }
        436 => {
            return Some(437);
        }
        437 => {
            l.v998 = 0_i64;
            l.v1003 = (l.v991 as i64);
            l.v1005 = ((l.v987 as i64) as i128);
            l.v999 = (l.v1003.wrapping_add(4294967295_i64));
            l.v1000 = (0_i64 as u64);
            l.v1001 = (0_i64 as i128);
            l.v1002 = (0_i64 as i128);
            l.v992 = ((l.v1001 as i64) as i128);
            l.v993 = ((l.v1002 as i64) as i128);
            l.v994 = (0_i64 as i128);
            l.v995 = l.v998;
            return Some(438);
        }
        438 => {
            return Some(if ((l.v1000 as i64) != 0_i64) { 439 } else { 443 });
        }
        439 => {
            l.v1003 = 0_i64;
            l.v1004 = 0_i64;
            l.v121 = ((l.v1001 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part11(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(58);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v1005 = ((l.v1002 as i64) as i128);
            l.v999 = (l.v1003.wrapping_add(4294967295_i64));
            l.v1000 = (0_i64 as u64);
            l.v1001 = (0_i64 as i128);
            l.v1002 = (0_i64 as i128);
            l.v992 = ((l.v1001 as i64) as i128);
            l.v993 = ((l.v1002 as i64) as i128);
            l.v994 = (0_i64 as i128);
            l.v995 = l.v998;
            return Some(438);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v1006 = l.v995;
            l.v1007 = ((l.v993 as i64) as i128);
            l.v1008 = ((l.v992 as i64) as i128);
            l.v1009 = (0_i64 as i128);
            l.v132 = ((l.v1008 as i64) as i128);
            l.v131 = l.v978;
            l.v130 = l.v1006;
            l.v128 = l.v981;
            l.v129 = l.v979;
            return Some(445);
        }
        445 => {
            return Some(if (0_i64 == 0_i64) { 446 } else { 458 });
        }
        446 => {
            l.v1010 = (l.v986.wrapping_add(16_i64));
            l.v985 = l.v1006;
            l.v986 = l.v1010;
            l.v987 = ((l.v1007 as i64) as i128);
            l.v988 = ((l.v1008 as i64) as i128);
            l.v989 = 0_i64;
            l.v990 = (0_i64 as i128);
            l.v125 = (0_i64 as i128);
            l.v991 = (0_i64 as i32);
            l.v992 = ((l.v988 as i64) as i128);
            l.v993 = ((l.v987 as i64) as i128);
            l.v994 = ((l.v990 as i64) as i128);
            l.v995 = l.v985;
            return Some(if ((l.v991 as i64) != 0_i64) { 447 } else { 457 });
        }
        447 => {
            l.v996 = 0_i64;
            // __asm_movdqa_99(v990);
            l.v997 = 0_i64;
            l.v121 = ((l.v988 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(58);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v998 = 0_i64;
            l.v1003 = (l.v991 as i64);
            l.v1005 = ((l.v987 as i64) as i128);
            l.v999 = (l.v1003.wrapping_add(4294967295_i64));
            l.v1000 = (0_i64 as u64);
            l.v1001 = (0_i64 as i128);
            l.v1002 = (0_i64 as i128);
            l.v992 = ((l.v1001 as i64) as i128);
            l.v993 = ((l.v1002 as i64) as i128);
            l.v994 = (0_i64 as i128);
            l.v995 = l.v998;
            return Some(451);
        }
        451 => {
            return Some(if ((l.v1000 as i64) != 0_i64) { 452 } else { 456 });
        }
        452 => {
            l.v1003 = 0_i64;
            l.v1004 = 0_i64;
            l.v121 = ((l.v1001 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(58);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v1005 = ((l.v1002 as i64) as i128);
            l.v999 = (l.v1003.wrapping_add(4294967295_i64));
            l.v1000 = (0_i64 as u64);
            l.v1001 = (0_i64 as i128);
            l.v1002 = (0_i64 as i128);
            l.v992 = ((l.v1001 as i64) as i128);
            l.v993 = ((l.v1002 as i64) as i128);
            l.v994 = (0_i64 as i128);
            l.v995 = l.v998;
            return Some(451);
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v1006 = l.v995;
            l.v1007 = ((l.v993 as i64) as i128);
            l.v1008 = ((l.v992 as i64) as i128);
            l.v1009 = (0_i64 as i128);
            l.v132 = ((l.v1008 as i64) as i128);
            l.v131 = l.v978;
            l.v130 = l.v1006;
            l.v128 = l.v981;
            l.v129 = l.v979;
            return Some(445);
        }
        458 => {
            return Some(598);
        }
        459 => {
            return Some(460);
        }
        460 => {
            return Some(461);
        }
        461 => {
            l.v399 = l.v257;
            l.v400 = l.v258;
            l.v401 = l.v260;
            l.v402 = ((l.v271 as i64) as i128);
            l.v403 = l.v266;
            l.v404 = l.v265;
            l.v405 = l.v267;
            l.v406 = l.v264;
            l.v407 = l.v269;
            l.v408 = l.v270;
            l.v409 = l.v261;
            l.v410 = l.v398;
            l.v411 = ((l.v397 as i64) as i32);
            l.v412 = l.v262;
            l.v413 = ((l.v263 as i64) as i8);
            l.v414 = l.v259;
            return Some(if (0_i64 != 1_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(590);
        }
        463 => {
            return Some(497);
        }
        464 => {
            l.v421 = 0_i64;
            return Some(if (l.v421 == 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(590);
        }
        466 => {
            return Some(496);
        }
        467 => {
            l.v414 = l.v421;
            return Some(if (0_i64 == 0_i64) { 468 } else { 470 });
        }
        468 => {
            return Some(590);
        }
        469 => {
            return Some(495);
        }
        470 => {
            l.v426 = ((l.v272 as i64) as i128);
            l.v420 = l.v268;
            l.v427 = (0_i64 as i128);
            // __asm_ucomiss(__asm_xorpd(v426, v426), v427);
            l.v428 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 471 } else { 480 });
        }
        471 => {
            l.v422 = 0_i64;
            // unsigned char v429 = *v422;
            l.v415 = (0_i64 != 0_i64);
            return Some(match 0_i64 {
                _ => 479, /* unrecovered default arm at 0xabdde0 */
            });
        }
        472 => {
            return Some(839);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(845);
        }
        475 => {
            return Some(476);
        }
        476 => {
            // *v422 = 0;
            // *(int32_t *)(v400 + (int64_t)&g257) = 0;
            // *(int64_t *)(v400 + (int64_t)&g254) = 0;
            l.v415 = (0_i64 != 0_i64);
            return Some(839);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(494);
        }
        _ => None,
    }
}

// split-helper 13/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part12(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            l.v423 = (0_i64 as i128);
            l.v430 = (0_i64 as i32);
            l.v431 = (l.v430 as i64);
            l.v432 = ((({ let _d = 2147483648_i64; if _d == 0 { 0_i64 } else { (l.v430 as i64).wrapping_rem(_d) } }).wrapping_sub(8388608_i64)) as u32);
            l.v424 = (0_i64 as i128);
            l.v433 = (0_i64 as i128);
            return Some(if ((l.v430 as i64) < 0_i64) { 481 } else { 487 });
        }
        481 => {
            l.v434 = 0_i64;
            l.v435 = 0_i64;
            l.v425 = ((l.v433 as i64) as i128);
            l.v416 = l.v435;
            l.v418 = l.v434;
            l.v417 = l.v435;
            l.v419 = l.v434;
            return Some(if ((l.v432 as i64) < 2130706432_i64) { 482 } else { 484 });
        }
        482 => {
            return Some(973);
        }
        483 => {
            return Some(486);
        }
        484 => {
            return Some(979);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(493);
        }
        487 => {
            l.v436 = (0_i64 as i128);
            l.v437 = 0_i64;
            l.v438 = 0_i64;
            l.v425 = ((l.v436 as i64) as i128);
            l.v416 = l.v438;
            l.v418 = l.v437;
            l.v417 = l.v438;
            l.v419 = l.v437;
            return Some(if ((l.v432 as i64) >= 2130706432_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(979);
        }
        489 => {
            return Some(492);
        }
        490 => {
            return Some(973);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            return Some(498);
        }
        498 => {
            // __asm_movupd_95(*(int128_t *)(a1 + (int64_t)&g146), v249);
            // __asm_movupd_95(*(int128_t *)v256, v247);
            // *(int64_t *)(a1 + (int64_t)&g150) = v34;
            // *(int64_t *)(a1 + (int64_t)&g151) = v26;
            // *(int64_t *)(a1 + (int64_t)&g152) = v31;
            // *(int64_t *)(a1 + (int64_t)&g153) = __asm_movsd(v58);
            // *(int64_t *)(a1 + (int64_t)&g154) = __asm_movsd(v248);
            // *(int64_t *)(a1 + (int64_t)&g155) = __asm_movsd(v67);
            // *(int32_t *)(a1 + (int64_t)&g156) = (int32_t)v24;
            // *v254 = v23;
            // *(char *)(a1 + (int64_t)&g158) = v250;
            // *(char *)(a1 + (int64_t)&g159) = (char)v37;
            // *(char *)(a1 + (int64_t)&g160) = (char)v33;
            // *(char *)(a1 + (int64_t)&g161) = (char)v25;
            // *(int64_t *)(a1 + (int64_t)&g243) = v252;
            // *(int64_t *)(a1 + (int64_t)&g245) = v253;
            l.v439 = l.v52;
            l.v440 = 0_i64;
            return Some(if (0_i64 == 1_i64) { 499 } else { 506 });
        }
        499 => {
            l.v441 = 0_i64;
            l.v442 = 0_i64;
            l.v443 = 0_i64;
            l.v439 = 0_i64;
            l.v440 = 0_i64;
            return Some(500);
        }
        500 => {
            return Some(if (l.v443 != 0_i64) { 501 } else { 505 });
        }
        501 => {
            l.v444 = l.v442;
            l.v442 = 0_i64;
            // v443 -= 0x1208;
            l.v445 = (0_i64 as i32);
            l.v439 = l.v443;
            l.v440 = l.v442;
            return Some(if ((l.v445 as i64) == 0_i64) { 502 } else { 504 });
        }
        502 => {
            return Some(505);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v439 = 0_i64;
            l.v440 = 0_i64;
            return Some(500);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v446 = l.v440;
            l.v447 = (0_i64 as i8);
            l.v448 = (0_i64 as i8);
            l.v449 = (0_i64 as i128);
            l.v47 = 0_i64;
            l.v46 = 1_i64;
            // function_a07480(&v47, v449);
            l.v450 = (0_i64 as i128);
            l.v451 = (0_i64 as i128);
            l.v452 = 0_i64;
            // unsigned char v453 = *(char *)(a1 + (int64_t)&g136);
            return Some(if (0_i64 == -1_i64) { 507 } else { 513 });
        }
        507 => {
            l.v462 = l.v439;
            l.v458 = -1_i64;
            l.v454 = l.v251;
            l.v463 = l.v439;
            l.v460 = -1_i64;
            l.v456 = l.v251;
            return Some(if (0_i64 != -1_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(645);
        }
        509 => {
            return Some(512);
        }
        510 => {
            return Some(663);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(531);
        }
        513 => {
            l.v469 = 0_i64;
            return Some(if (l.v469 == 0_i64) { 514 } else { 520 });
        }
        514 => {
            l.v462 = l.v439;
            l.v458 = 0_i64;
            l.v454 = 1_i64;
            l.v463 = l.v439;
            l.v460 = 0_i64;
            l.v456 = 1_i64;
            return Some(if (0_i64 == -1_i64) { 515 } else { 517 });
        }
        515 => {
            return Some(663);
        }
        516 => {
            return Some(519);
        }
        517 => {
            return Some(645);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(530);
        }
        _ => None,
    }
}

// split-helper 14/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part13(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v470 = 0_i64;
            l.size2 = (l.v469 as i32);
            l.mem3 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 521 } else { 523 });
        }
        521 => {
            panic!("allocation failed");
            l.v466 = ((l.v1 as i64) as i8);
            l.v465 = (l.v1 as i64);
            l.v464 = (l.v1 as i64);
            l.v467 = ((l.v451 as i64) as i128);
            l.v468 = ((l.v249 as i64) as i128);
            l.v461 = l.v439;
            l.v459 = l.v469;
            l.v455 = 0_i64;
            l.v457 = l.v251;
            return Some(837);
        }
        522 => {
            return Some(529);
        }
        523 => {
            l.v471 = (l.mem3.len() as i64);
            // memcpy: memcpy(mem3, (int64_t *)v470, size2);
            l.v462 = l.v469;
            l.v458 = l.v469;
            l.v454 = l.v471;
            l.v463 = l.v469;
            l.v460 = l.v469;
            l.v456 = l.v471;
            return Some(if (0_i64 != -1_i64) { 524 } else { 526 });
        }
        524 => {
            return Some(645);
        }
        525 => {
            return Some(528);
        }
        526 => {
            return Some(663);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            l.v16 = ((l.v472 as i64) as i128);
            l.v473 = l.v474;
            l.v475 = (0_i64 as u32);
            l.v476 = l.v473;
            l.v477 = ((l.v16 as i64) as i128);
            l.result = l.v478;
            l.v479 = 4294967295_i64;
            return Some(if ((l.v475 as i64) == -1_i64) { 533 } else { 535 });
        }
        533 => {
            return Some(560);
        }
        534 => {
            return Some(559);
        }
        535 => {
            l.v485 = (l.v475 as i64);
            l.v486 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v485.wrapping_rem(_d) } }) as u64);
            l.v476 = l.v473;
            l.v477 = ((l.v16 as i64) as i128);
            l.result = l.v478;
            l.v479 = l.v485;
            return Some(if (0_i64 > (l.v486 as i64)) { 536 } else { 556 });
        }
        536 => {
            l.v487 = 0_i64;
            l.v488 = 0_i64;
            l.v476 = l.v473;
            l.v477 = ((l.v16 as i64) as i128);
            l.result = l.v478;
            l.v479 = l.v485;
            return Some(if (0_i64 != 1_i64) { 537 } else { 539 });
        }
        537 => {
            return Some(560);
        }
        538 => {
            return Some(555);
        }
        539 => {
            l.v489 = (0_i64 as i8);
            l.v476 = l.v473;
            l.v477 = ((l.v16 as i64) as i128);
            l.result = l.v478;
            l.v479 = l.v485;
            return Some(if ((l.v489 as i64) != 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(560);
        }
        541 => {
            return Some(554);
        }
        542 => {
            l.v490 = l.v491;
            l.v492 = l.v493;
            l.v494 = ((l.v495 as i64) as i32);
            // *(int64_t *)(v20 + (int64_t)&g252) = v478;
            l.v496 = 0_i64;
            l.v17 = 0_i64;
            return Some(if (l.v17 == 0_i64) { 543 } else { 545 });
        }
        543 => {
            l.v497 = 0_i64;
            l.v483 = ((l.v494 as i64) as i32);
            l.v482 = l.v492;
            l.v484 = l.v490;
            l.v480 = l.v497;
            l.v481 = l.result2;
            return Some(991);
        }
        544 => {
            return Some(553);
        }
        545 => {
            l.v498 = l.v17;
            l.v499 = 0_i64;
            // *v498 = v499;
            l.v500 = ((l.v494 as i64) as i32);
            l.v501 = l.v502;
            l.v503 = l.v504;
            l.v505 = l.v506;
            l.v507 = l.v492;
            l.v508 = l.v490;
            l.v509 = l.v510;
            l.v511 = l.v473;
            l.v512 = l.v513;
            l.v18 = l.v485;
            l.v514 = l.v515;
            return Some(if (l.v499 == 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(132);
        }
        547 => {
            return Some(552);
        }
        548 => {
            l.v516 = 0_i64;
            l.v517 = 0_i64;
            l.v47 = 0_i64;
            l.v46 = 8_i64;
            l.v518 = (0_i64 as i128);
            // __asm_movups_93(0, v518);
            // __asm_movups_93((int128_t)v513, v518);
            // function_130e130(&v47, v485);
            l.v519 = 0_i64;
            l.v520 = (0_i64 as i128);
            l.v521 = (0_i64 as i128);
            l.v522 = (0_i64 as i128);
            l.v523 = (0_i64 as i32);
            // __asm_movaps_94(v522);
            // __asm_movaps_94(v521);
            l.v381 = 0_i64;
            l.v524 = l.v516;
            l.v525 = 0_i64;
            // *v524 = v525;
            l.v483 = ((l.v523 as i64) as i32);
            l.v482 = l.v519;
            l.v484 = 1_i64;
            l.v480 = 0_i64;
            l.v481 = 0_i64;
            return Some(if (l.v525 == 0_i64) { 549 } else { 550 });
        }
        549 => {
            l.v483 = ((l.v523 as i64) as i32);
            l.v482 = l.v519;
            l.v484 = 1_i64;
            l.v480 = 0_i64;
            l.v481 = l.v517;
            return Some(550);
        }
        550 => {
            return Some(991);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(558);
        }
        556 => {
            return Some(560);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part14(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            l.v526 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 561 } else { 563 });
        }
        561 => {
            l._ret = Ok(l.result);
            return None;
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v527 = (0_i64 as u32);
            return Some(if ((l.v527 as i64) == -1_i64) { 564 } else { 566 });
        }
        564 => {
            // *v526 = 0;
            l._ret = Err(4294967295_i64);
            return None;
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v528 = ((l.v527 as i64) as u64);
            l.v529 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v528 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if (0_i64 <= (l.v529 as i64)) { 567 } else { 569 });
        }
        567 => {
            // *v526 = 0;
            l._ret = Ok(l.result2);
            return None;
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.result3 = 0_i64;
            l.result4 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 570 } else { 572 });
        }
        570 => {
            // *v526 = 0;
            l._ret = Ok(l.result3);
            return None;
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v530 = (0_i64 as i8);
            return Some(if ((l.v530 as i64) != 0_i64) { 573 } else { 575 });
        }
        573 => {
            // *v526 = 0;
            l._ret = Ok(l.result4);
            return None;
        }
        574 => {
            return Some(575);
        }
        575 => {
            l.v531 = ((l.v477 as i64) as i128);
            l.v47 = 0_i64;
            l.v46 = 8_i64;
            l.v532 = (0_i64 as i128);
            // __asm_movups_93(0, v532);
            // __asm_movups_93((int128_t)v513, v532);
            // function_130e130(&v47, v528);
            l.v533 = 0_i64;
            l.v534 = (0_i64 as i128);
            l.v535 = (0_i64 as i128);
            l.v536 = (0_i64 as i128);
            l.v537 = 0_i64;
            l.v538 = 0_i64;
            l.v539 = 0_i64;
            l.v381 = 0_i64;
            l.v540 = 0_i64;
            l.v541 = (0_i64 as i128);
            l.v542 = (0_i64 as i128);
            l.v543 = (0_i64 as i128);
            l.v544 = (0_i64 as i128);
            l.v545 = 0_i64;
            // __asm_movaps_94(__asm_movaps((int128_t)v533));
            l.v546 = 0_i64;
            l.v547 = 0_i64;
            l.v548 = 0_i64;
            l.v47 = l.v548;
            return Some(if (l.v545 == 0_i64) { 576 } else { 584 });
        }
        576 => {
            l.v549 = l.v540;
            return Some(if (l.v548 != 0_i64) { 577 } else { 578 });
        }
        577 => {
            // free((int64_t *)v46);
            l.v549 = 0_i64;
            return Some(578);
        }
        578 => {
            l.v550 = l.v549;
            return Some(if (l.v510 != 0_i64) { 579 } else { 580 });
        }
        579 => {
            // free((int64_t *)v547);
            l.v550 = 0_i64;
            return Some(580);
        }
        580 => {
            l.result5 = l.v550;
            return Some(if (l.v546 != 0_i64) { 581 } else { 582 });
        }
        581 => {
            // free((int64_t *)1);
            l.result5 = 0_i64;
            return Some(582);
        }
        582 => {
            // *v526 = 0;
            l._ret = Ok(l.result5);
            return None;
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(585);
        }
        585 => {
            return Some(if true { 586 } else { 587 });
        }
        586 => {
            // function_13130d0(&v47, (int64_t)&v381, v479);
            return Some(585);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v551 = ((l.v368 as i64) as i8);
            l.v552 = l.v367;
            l.v553 = l.v363;
            l.v554 = l.v362;
            l.v555 = l.v361;
            l.v556 = l.v360;
            l.v557 = l.v359;
            l.v558 = ((l.v364 as i64) as i32);
            l.v559 = l.v365;
            l.v560 = l.v366;
            l.v561 = l.v373;
            l.v562 = l.v375;
            l.v563 = l.v374;
            l.v564 = l.v369;
            l.v565 = l.v372;
            l.v566 = l.v370;
            l.v567 = l.v371;
            l.v568 = ((l.v376 as i64) as i128);
            l.v569 = ((l.v377 as i64) as i128);
            panic!("allocation failed");
            l.v571 = l.v358;
            l.v572 = l.v357;
            l.v573 = l.v355;
            return Some(633);
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v381 = -1_i64;
            l.v611 = ((l.v402 as i64) as i128);
            l.v628 = l.v401;
            l.v613 = l.v414;
            l.v615 = l.v400;
            return Some(639);
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v842 = (l.v353 as i8);
            l.v843 = (l.v844 as i8);
            l.v450 = (0_i64 as i128);
            l.v845 = (l.v679 as i64);
            l.v792 = ((l.v347 as i64) as i8);
            l.v790 = ((l.v345 as i64) as i8);
            l.v788 = ((l.v343 as i64) as i8);
            l.v786 = ((l.v341 as i64) as i32);
            l.v784 = l.v339;
            l.v782 = ((l.v337 as i64) as i32);
            l.v780 = ((l.v335 as i64) as i8);
            l.v778 = l.v333;
            l.v776 = l.v331;
            l.v774 = l.v329;
            l.v772 = l.v327;
            l.v770 = l.v325;
            l.v768 = l.v323;
            l.v766 = ((l.v321 as i64) as i8);
            l.v764 = ((l.v319 as i64) as i8);
            l.v762 = ((l.v317 as i64) as i16);
            l.v760 = ((l.v315 as i64) as i32);
            l.v758 = l.v313;
            l.v756 = l.v311;
            l.v754 = ((l.v309 as i64) as i8);
            l.v752 = l.v307;
            l.v750 = l.v123;
            l.v748 = l.v304;
            l.v746 = l.v302;
            l.v744 = l.v300;
            l.v742 = l.v298;
            l.v740 = l.v846;
            l.v738 = l.v296;
            l.v736 = ((l.v843 as i64) as i8);
            l.v734 = ((l.v842 as i64) as i8);
            l.v732 = l.v124;
            l.v730 = ((l.v126 as i64) as i128);
            l.v728 = l.v287;
            l.v797 = l.v845;
            l.v704 = ((l.v347 as i64) as i8);
            l.v706 = ((l.v345 as i64) as i8);
            l.v708 = ((l.v343 as i64) as i8);
            l.v723 = ((l.v341 as i64) as i32);
            l.v722 = l.v339;
            l.v721 = ((l.v337 as i64) as i32);
            l.v678 = ((l.v335 as i64) as i8);
            l.v676 = l.v333;
            l.v720 = l.v331;
            l.v719 = l.v329;
            l.v718 = l.v327;
            l.v717 = l.v325;
            l.v716 = l.v323;
            l.v710 = ((l.v321 as i64) as i8);
            l.v702 = ((l.v319 as i64) as i8);
            l.v700 = ((l.v317 as i64) as i16);
            l.v674 = ((l.v315 as i64) as i32);
            l.v673 = l.v313;
            l.v672 = l.v311;
            l.v685 = ((l.v309 as i64) as i8);
            l.v670 = l.v307;
            l.v668 = l.v123;
            l.v666 = l.v304;
            l.v664 = l.v302;
            l.v662 = l.v300;
            l.v660 = l.v298;
            l.v715 = l.v846;
            l.v658 = l.v296;
            l.v682 = ((l.v843 as i64) as i8);
            l.v714 = ((l.v842 as i64) as i8);
            l.v680 = l.v124;
            l.v656 = ((l.v126 as i64) as i128);
            l.v654 = l.v127;
            l.v652 = l.v287;
            return Some(if (l.v845 == -1_i64) { 593 } else { 595 });
        }
        593 => {
            return Some(669);
        }
        594 => {
            return Some(597);
        }
        595 => {
            return Some(723);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v847 = l.v128;
            l.v848 = l.v130;
            l.v849 = ((l.v132 as i64) as i128);
            l.v850 = 0_i64;
            l.v851 = (0_i64 as i128);
            l.v852 = (0_i64 as i128);
            l.v853 = (0_i64 as i128);
            l.v854 = 0_i64;
            l.v855 = 0_i64;
            l.v856 = (0_i64 as i128);
            l.v857 = (0_i64 as i32);
            return Some(if ((l.v857 as i64) != 0_i64) { 599 } else { 613 });
        }
        599 => {
            l.v858 = (l.v857 as i64);
            l.v859 = 0_i64;
            return Some(if (0_i64 == 8_i64) { 600 } else { 604 });
        }
        _ => None,
    }
}

// split-helper 16/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part15(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(if (0_i64 == 8092765406154025059_i64) { 601 } else { 603 });
        }
        601 => {
            // function_a9e890(v123, "chatBGOpshowPingnoHPbarsSECURINGhitColordmgColordmgScalemedalSatmedalHuehitmKColhitmSpacprogOpacprogOffXprogOffYpr...
            // __asm_movq_98(0x100000000000000 * v844 >> 56, v852);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(592);
        }
        602 => {
            return Some(603);
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v860 = (l.v858.wrapping_add(4294967295_i64));
            l.v861 = (0_i64 as u64);
            return Some(605);
        }
        605 => {
            return Some(if ((l.v861 as i64) != 0_i64) { 606 } else { 612 });
        }
        606 => {
            l.v858 = 0_i64;
            l.v859 = 0_i64;
            return Some(if (0_i64 == 8_i64) { 607 } else { 611 });
        }
        607 => {
            return Some(if (0_i64 == 8092765406154025059_i64) { 608 } else { 610 });
        }
        608 => {
            // function_a9e890(v123, "chatBGOpshowPingnoHPbarsSECURINGhitColordmgColordmgScalemedalSatmedalHuehitmKColhitmSpacprogOpacprogOffXprogOffYpr...
            // __asm_movq_98(0x100000000000000 * v844 >> 56, v852);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(592);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v860 = (l.v858.wrapping_add(4294967295_i64));
            l.v861 = (0_i64 as u64);
            return Some(605);
        }
        612 => {
            return Some(613);
        }
        613 => {
            l.v862 = (0_i64 as i128);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(614);
        }
        614 => {
            return Some(if (0_i64 == 0_i64) { 615 } else { 631 });
        }
        615 => {
            l.v863 = (l.v854.wrapping_add(16_i64));
            l.v854 = l.v863;
            l.v855 = 0_i64;
            l.v856 = (0_i64 as i128);
            l.v857 = (0_i64 as i32);
            return Some(if ((l.v857 as i64) != 0_i64) { 616 } else { 630 });
        }
        616 => {
            l.v858 = (l.v857 as i64);
            l.v859 = 0_i64;
            return Some(if (0_i64 == 8_i64) { 617 } else { 621 });
        }
        617 => {
            return Some(if (0_i64 == 8092765406154025059_i64) { 618 } else { 620 });
        }
        618 => {
            // function_a9e890(v123, "chatBGOpshowPingnoHPbarsSECURINGhitColordmgColordmgScalemedalSatmedalHuehitmKColhitmSpacprogOpacprogOffXprogOffYpr...
            // __asm_movq_98(0x100000000000000 * v844 >> 56, v852);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(592);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v860 = (l.v858.wrapping_add(4294967295_i64));
            l.v861 = (0_i64 as u64);
            return Some(622);
        }
        622 => {
            return Some(if ((l.v861 as i64) != 0_i64) { 623 } else { 629 });
        }
        623 => {
            l.v858 = 0_i64;
            l.v859 = 0_i64;
            return Some(if (0_i64 == 8_i64) { 624 } else { 628 });
        }
        624 => {
            return Some(if (0_i64 == 8092765406154025059_i64) { 625 } else { 627 });
        }
        625 => {
            // function_a9e890(v123, "chatBGOpshowPingnoHPbarsSECURINGhitColordmgColordmgScalemedalSatmedalHuehitmKColhitmSpacprogOpacprogOffXprogOffYpr...
            // __asm_movq_98(0x100000000000000 * v844 >> 56, v852);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(592);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v860 = (l.v858.wrapping_add(4294967295_i64));
            l.v861 = (0_i64 as u64);
            return Some(622);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v862 = (0_i64 as i128);
            l.v126 = ((l.v853 as i64) as i128);
            l.v127 = l.v123;
            return Some(614);
        }
        631 => {
            return Some(592);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v574 = ((l.v551 as i64) as i8);
            l.v575 = l.v552;
            l.v576 = l.v553;
            l.v577 = l.v554;
            l.v578 = l.v555;
            l.v579 = l.v556;
            l.v580 = l.v557;
            l.v581 = ((l.v558 as i64) as i32);
            l.v582 = l.v559;
            l.v583 = l.v560;
            l.v584 = l.v561;
            l.v585 = l.v586;
            l.v587 = l.v588;
            l.v589 = l.v562;
            l.v590 = l.v563;
            l.v591 = l.v564;
            l.v592 = l.v565;
            l.v593 = l.v566;
            l.v594 = l.v567;
            l.v595 = ((l.v568 as i64) as i128);
            l.v596 = ((l.v569 as i64) as i128);
            l.v597 = l.v571;
            l.v598 = l.v572;
            l.v232 = ((l.v551 as i64) as i8);
            l.v233 = l.v552;
            l.v234 = ((l.v558 as i64) as i32);
            l.v235 = l.v559;
            l.v236 = l.v560;
            l.v237 = l.v561;
            l.v238 = l.v562;
            l.v239 = l.v563;
            l.v240 = l.v564;
            l.v241 = l.v565;
            l.v242 = l.v566;
            l.v243 = l.v567;
            l.v244 = ((l.v568 as i64) as i128);
            l.v245 = ((l.v569 as i64) as i128);
            l.v246 = l.v562;
            return Some(if (0_i64 == -1_i64) { 634 } else { 636 });
        }
        634 => {
            return Some(750);
        }
        635 => {
            return Some(638);
        }
        636 => {
            return Some(291);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v611 as i64) as i128);
            l.v612 = l.v613;
            l.v614 = l.v615;
            l.v616 = l.v407;
            l.v617 = l.v399;
            l.v618 = ((l.v413 as i64) as i8);
            l.v619 = l.v412;
            l.v620 = ((l.v411 as i64) as i32);
            l.v502 = l.v410;
            l.v621 = l.v409;
            l.v504 = l.v408;
            l.v506 = l.v407;
            l.v622 = l.v406;
            l.v623 = l.v405;
            l.v624 = l.v404;
            l.v625 = l.v403;
            l.v626 = ((l.v611 as i64) as i128);
            l.v627 = l.v628;
            l.v19 = l.v613;
            l.v629 = l.v615;
            l.v630 = l.v407;
            l.v21 = l.v399;
            return Some(if (0_i64 == -1_i64) { 640 } else { 642 });
        }
        _ => None,
    }
}

// split-helper 17/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part16(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            return Some(160);
        }
        641 => {
            return Some(644);
        }
        642 => {
            return Some(150);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            l.v631 = 0_i64;
            return Some(if (l.v631 == 0_i64) { 646 } else { 652 });
        }
        646 => {
            l.v646 = 0_i64;
            l.v644 = 0_i64;
            l.v642 = l.v463;
            l.v640 = l.v460;
            l.v632 = 1_i64;
            l.v634 = l.v646;
            l.v636 = l.v456;
            l.v638 = 0_i64;
            l.v645 = 0_i64;
            l.v643 = l.v463;
            l.v641 = l.v460;
            l.v639 = 1_i64;
            l.v633 = 1_i64;
            l.v635 = l.v646;
            l.v637 = l.v456;
            return Some(if (l.v646 != 0_i64) { 647 } else { 649 });
        }
        647 => {
            return Some(796);
        }
        648 => {
            return Some(651);
        }
        649 => {
            return Some(768);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(662);
        }
        652 => {
            l.v647 = 0_i64;
            l.size3 = (l.v631 as i32);
            l.mem4 = vec![0u8; ((l.size3 as i64) as usize).min(65536)];
            l.v135 = ((l.v1 as i64) as i8);
            l.v137 = (l.v1 as i64);
            l.v153 = (l.v1 as i64);
            l.v155 = ((l.v451 as i64) as i128);
            l.v157 = ((l.v249 as i64) as i128);
            l.v159 = l.v463;
            l.v161 = l.v460;
            l.v163 = l.v456;
            l.v165 = l.v631;
            return Some(if l.mem4.is_empty() { 653 } else { 655 });
        }
        653 => {
            return Some(802);
        }
        654 => {
            return Some(661);
        }
        655 => {
            l.v648 = (l.mem4.len() as i64);
            // memcpy: memcpy(mem4, (int64_t *)v647, size3);
            l.v649 = 0_i64;
            l.v644 = l.v631;
            l.v642 = l.v631;
            l.v640 = l.v460;
            l.v632 = l.v648;
            l.v634 = l.v649;
            l.v636 = l.v456;
            l.v638 = l.v631;
            l.v645 = l.v631;
            l.v643 = l.v631;
            l.v641 = l.v460;
            l.v639 = 1_i64;
            l.v633 = l.v648;
            l.v635 = l.v649;
            l.v637 = l.v456;
            return Some(if (l.v649 != 0_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(796);
        }
        657 => {
            return Some(660);
        }
        658 => {
            return Some(768);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.v650 = 0_i64;
            l.v644 = -1_i64;
            l.v642 = l.v462;
            l.v640 = l.v458;
            l.v632 = l.v454;
            l.v634 = l.v650;
            l.v636 = l.v454;
            l.v638 = l.v458;
            l.v645 = -1_i64;
            l.v643 = l.v462;
            l.v641 = l.v458;
            l.v639 = 1_i64;
            l.v633 = l.v454;
            l.v635 = 0_i64;
            l.v637 = l.v454;
            return Some(if (l.v650 == 0_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(768);
        }
        665 => {
            return Some(668);
        }
        666 => {
            return Some(796);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            l.v651 = l.v652;
            l.v653 = l.v654;
            l.v655 = ((l.v656 as i64) as i128);
            l.v657 = l.v658;
            l.v659 = l.v660;
            l.v661 = l.v662;
            l.v663 = l.v664;
            l.v665 = l.v666;
            l.v667 = l.v668;
            l.v669 = l.v670;
            l.v671 = l.v672;
            l.data = l.v673;
            l.n = ((l.v674 as i64) as i32);
            l.v675 = l.v676;
            l.v677 = ((l.v678 as i64) as i8);
            l.v679 = (l.v651 as i128);
            // __asm_movups_93((int128_t)data9, __asm_movaps(v450));
            // __asm_movsd(__asm_movsd_92(v680));
            l.v681 = (0_i64 as i128);
            // __asm_movsd(v681);
            l.v683 = (0_i64 as i8);
            l.v684 = (((l.v685 as i64).wrapping_sub((l.v683 as i64))) as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v681 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v684 as i64) != 0_i64) { 670 } else { 672 });
        }
        670 => {
            return Some(291);
        }
        671 => {
            return Some(722);
        }
        672 => {
            // unsigned char v696 = llvm_ctpop_i8(v684);
            l.v697 = (0_i64 as i128);
            // __asm_ucomisd(v697, *(int64_t *)(v653 + (int64_t)&g86));
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v697 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 673 } else { 675 });
        }
        673 => {
            return Some(291);
        }
        674 => {
            return Some(721);
        }
        675 => {
            l.v698 = (0_i64 as i128);
            // __asm_ucomisd(v698, *(int64_t *)(v653 + (int64_t)&g87));
            l.v699 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v699 as i64) != (l.v700 as i64)) { 676 } else { 678 });
        }
        676 => {
            return Some(291);
        }
        677 => {
            return Some(720);
        }
        678 => {
            l.v701 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v702 as i64) != (l.v701 as i64)) { 679 } else { 681 });
        }
        679 => {
            return Some(291);
        }
        _ => None,
    }
}

// split-helper 18/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part17(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(719);
        }
        681 => {
            l.v703 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v704 as i64) != (l.v703 as i64)) { 682 } else { 684 });
        }
        682 => {
            return Some(291);
        }
        683 => {
            return Some(718);
        }
        684 => {
            l.v705 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v706 as i64) != (l.v705 as i64)) { 685 } else { 687 });
        }
        685 => {
            return Some(291);
        }
        686 => {
            return Some(717);
        }
        687 => {
            l.v707 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v708 as i64) != (l.v707 as i64)) { 688 } else { 690 });
        }
        688 => {
            return Some(291);
        }
        689 => {
            return Some(716);
        }
        690 => {
            l.v709 = (0_i64 as i8);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v710 as i64) != (l.v709 as i64)) { 691 } else { 693 });
        }
        691 => {
            return Some(291);
        }
        692 => {
            return Some(715);
        }
        693 => {
            l.v711 = 0_i64;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (l.v711 != (l.n as i64)) { 694 } else { 696 });
        }
        694 => {
            return Some(291);
        }
        695 => {
            return Some(714);
        }
        696 => {
            l.data2 = 0_i64;
            l.v712 = (0_i64 as i32);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if ((l.v712 as i64) != 0_i64) { 697 } else { 699 });
        }
        697 => {
            return Some(291);
        }
        698 => {
            return Some(713);
        }
        699 => {
            l.v713 = l.v381;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v698 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (l.v713 != 0_i64) { 700 } else { 702 });
        }
        700 => {
            return Some(291);
        }
        701 => {
            return Some(712);
        }
        702 => {
            l.v693 = ((l.v714 as i64) as i8);
            l.v694 = l.v715;
            l.v686 = l.v716;
            l.v687 = l.v717;
            l.v688 = l.v718;
            l.v689 = l.v719;
            l.v690 = l.v720;
            l.v691 = ((l.v721 as i64) as i32);
            l.v692 = l.v722;
            l.n5 = ((l.v723 as i64) as i32);
            l.v695 = ((l.v698 as i64) as i128);
            return Some(if (l.v713 != 0_i64) { 703 } else { 705 });
        }
        703 => {
            return Some(1040);
        }
        704 => {
            return Some(711);
        }
        705 => {
            // unsigned char v724 = llvm_ctpop_i8((char)v713);
            l.v725 = (0_i64 as i128);
            // __asm_ucomisd(v725, *(int64_t *)(v653 + (int64_t)&g29));
            l.v695 = ((l.v725 as i64) as i128);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v725 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(291);
        }
        707 => {
            return Some(710);
        }
        708 => {
            return Some(1040);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(712);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(714);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(718);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part18(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            return Some(722);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l.v727 = l.v728;
            l.v729 = ((l.v730 as i64) as i128);
            l.v731 = l.v732;
            l.v733 = ((l.v734 as i64) as i8);
            l.v735 = ((l.v736 as i64) as i8);
            l.v737 = l.v738;
            l.v739 = l.v740;
            l.v741 = l.v742;
            l.v743 = l.v744;
            l.v745 = l.v746;
            l.v747 = l.v748;
            l.v749 = l.v750;
            l.v751 = l.v752;
            l.v753 = ((l.v754 as i64) as i8);
            l.v755 = l.v756;
            l.v757 = l.v758;
            l.v759 = ((l.v760 as i64) as i32);
            l.v761 = ((l.v762 as i64) as i16);
            l.v763 = ((l.v764 as i64) as i8);
            l.v765 = ((l.v766 as i64) as i8);
            l.v767 = l.v768;
            l.v769 = l.v770;
            l.v771 = l.v772;
            l.v773 = l.v774;
            l.v775 = l.v776;
            l.v777 = l.v778;
            l.v779 = ((l.v780 as i64) as i8);
            l.v781 = ((l.v782 as i64) as i32);
            l.v783 = l.v784;
            l.v785 = ((l.v786 as i64) as i32);
            l.v787 = ((l.v788 as i64) as i8);
            l.v789 = ((l.v790 as i64) as i8);
            l.v791 = ((l.v792 as i64) as i8);
            return Some(if (l.data9 != 0_i64) { 724 } else { 744 });
        }
        724 => {
            l.v793 = (l.data9.wrapping_add(80_i64));
            return Some(if (0_i64 >= 1_i64) { 725 } else { 726 });
        }
        725 => {
            // free((int64_t *)*(int64_t *)(v793 - 48));
            return Some(726);
        }
        726 => {
            return Some(if (0_i64 != 0_i64) { 727 } else { 728 });
        }
        727 => {
            // free((int64_t *)*(int64_t *)(v793 - 72));
            return Some(728);
        }
        728 => {
            return Some(if (0_i64 >= 1_i64) { 729 } else { 730 });
        }
        729 => {
            // free((int64_t *)*(int64_t *)(v793 - 24));
            return Some(730);
        }
        730 => {
            return Some(if (0_i64 >= 1_i64) { 731 } else { 732 });
        }
        731 => {
            // free((int64_t *)*(int64_t *)v793);
            return Some(732);
        }
        732 => {
            l.v795 = (l.v794.wrapping_sub(1_i64));
            l.v796 = (l.v793.wrapping_add(120_i64));
            l.v794 = l.v795;
            return Some(733);
        }
        733 => {
            return Some(if (l.v795 != 0_i64) { 734 } else { 743 });
        }
        734 => {
            l.v793 = l.v796;
            return Some(if (0_i64 >= 1_i64) { 735 } else { 736 });
        }
        735 => {
            // free((int64_t *)*(int64_t *)(v793 - 48));
            return Some(736);
        }
        736 => {
            return Some(if (0_i64 != 0_i64) { 737 } else { 738 });
        }
        737 => {
            // free((int64_t *)*(int64_t *)(v793 - 72));
            return Some(738);
        }
        738 => {
            return Some(if (0_i64 >= 1_i64) { 739 } else { 740 });
        }
        739 => {
            // free((int64_t *)*(int64_t *)(v793 - 24));
            return Some(740);
        }
        740 => {
            return Some(if (0_i64 >= 1_i64) { 741 } else { 742 });
        }
        741 => {
            // free((int64_t *)*(int64_t *)v793);
            return Some(742);
        }
        742 => {
            l.v795 = (l.v794.wrapping_sub(1_i64));
            l.v796 = (l.v793.wrapping_add(120_i64));
            l.v794 = l.v795;
            return Some(733);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(if (l.v797 != 0_i64) { 745 } else { 746 });
        }
        745 => {
            // free((int64_t *)data9);
            return Some(746);
        }
        746 => {
            l.v704 = ((l.v791 as i64) as i8);
            l.v706 = ((l.v789 as i64) as i8);
            l.v708 = ((l.v787 as i64) as i8);
            l.v723 = ((l.v785 as i64) as i32);
            l.v722 = l.v783;
            l.v721 = ((l.v781 as i64) as i32);
            l.v678 = ((l.v779 as i64) as i8);
            l.v676 = l.v777;
            l.v720 = l.v775;
            l.v719 = l.v773;
            l.v718 = l.v771;
            l.v717 = l.v769;
            l.v716 = l.v767;
            l.v710 = ((l.v765 as i64) as i8);
            l.v702 = ((l.v763 as i64) as i8);
            l.v700 = ((l.v761 as i64) as i16);
            l.v674 = ((l.v759 as i64) as i32);
            l.v673 = l.v757;
            l.v672 = l.v755;
            l.v685 = ((l.v753 as i64) as i8);
            l.v670 = l.v751;
            l.v668 = l.v749;
            l.v666 = l.v747;
            l.v664 = l.v745;
            l.v662 = l.v743;
            l.v660 = l.v741;
            l.v715 = l.v739;
            l.v658 = l.v737;
            l.v682 = ((l.v735 as i64) as i8);
            l.v714 = ((l.v733 as i64) as i8);
            l.v680 = l.v731;
            l.v656 = ((l.v729 as i64) as i128);
            l.v654 = l.v749;
            l.v652 = l.v727;
            return Some(if (l.data9 != 0_i64) { 747 } else { 748 });
        }
        747 => {
            // free((int64_t *)data9);
            l.v704 = ((l.v791 as i64) as i8);
            l.v706 = ((l.v789 as i64) as i8);
            l.v708 = ((l.v787 as i64) as i8);
            l.v723 = ((l.v785 as i64) as i32);
            l.v722 = l.v783;
            l.v721 = ((l.v781 as i64) as i32);
            l.v678 = ((l.v779 as i64) as i8);
            l.v676 = l.v777;
            l.v720 = l.v775;
            l.v719 = l.v773;
            l.v718 = l.v771;
            l.v717 = l.v769;
            l.v716 = l.v767;
            l.v710 = ((l.v765 as i64) as i8);
            l.v702 = ((l.v763 as i64) as i8);
            l.v700 = ((l.v761 as i64) as i16);
            l.v674 = ((l.v759 as i64) as i32);
            l.v673 = l.v757;
            l.v672 = l.v755;
            l.v685 = ((l.v753 as i64) as i8);
            l.v670 = l.v751;
            l.v668 = l.v749;
            l.v666 = l.v747;
            l.v664 = l.v745;
            l.v662 = l.v743;
            l.v660 = l.v741;
            l.v715 = l.v739;
            l.v658 = l.v737;
            l.v682 = ((l.v735 as i64) as i8);
            l.v714 = ((l.v733 as i64) as i8);
            l.v680 = l.v731;
            l.v656 = ((l.v729 as i64) as i128);
            l.v654 = l.v749;
            l.v652 = l.v727;
            return Some(748);
        }
        748 => {
            return Some(669);
        }
        749 => {
            return Some(750);
        }
        750 => {
            l.v798 = l.v597;
            l.v799 = ((l.v596 as i64) as i128);
            l.v800 = ((l.v595 as i64) as i128);
            l.v801 = l.v594;
            l.v802 = l.v593;
            l.v803 = l.v592;
            l.v804 = l.v591;
            l.v805 = l.v590;
            l.v806 = l.v589;
            l.v807 = l.v587;
            l.v808 = l.v585;
            l.v809 = l.v584;
            l.v810 = l.v583;
            l.v811 = l.v582;
            l.v812 = ((l.v581 as i64) as i32);
            l.v813 = l.v580;
            l.v814 = l.v578;
            l.v815 = l.v576;
            l.v816 = l.v575;
            l.v817 = ((l.v574 as i64) as i8);
            return Some(if (l.v810 != 0_i64) { 751 } else { 752 });
        }
        751 => {
            // free((int64_t *)v598);
            return Some(752);
        }
        752 => {
            return Some(if ((l.v818 as i64) != 0_i64) { 753 } else { 754 });
        }
        753 => {
            // free((int64_t *)data9);
            return Some(754);
        }
        754 => {
            // function_adb210((int64_t *)&v819);
            // function_addad0((int64_t *)&v820);
            return Some(if (l.v577 >= 1_i64) { 755 } else { 756 });
        }
        755 => {
            // free((int64_t *)v814);
            return Some(756);
        }
        756 => {
            return Some(if (l.v579 >= 1_i64) { 757 } else { 758 });
        }
        757 => {
            // free((int64_t *)v813);
            return Some(758);
        }
        758 => {
            return Some(if (l.v821 != 0_i64) { 759 } else { 760 });
        }
        759 => {
            // free((int64_t *)v815);
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part19(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            l.v822 = (l.v679 as i64);
            l.v263 = ((l.v817 as i64) as i8);
            l.v262 = l.v816;
            l.v397 = ((l.v812 as i64) as i32);
            l.v398 = l.v811;
            l.v261 = l.v810;
            l.v268 = l.v809;
            l.v270 = l.v806;
            l.v269 = l.v805;
            l.v264 = l.v804;
            l.v267 = l.v803;
            l.v265 = l.v802;
            l.v266 = l.v801;
            l.v271 = ((l.v800 as i64) as i128);
            l.v272 = ((l.v799 as i64) as i128);
            l.v260 = l.v798;
            l.v259 = 0_i64;
            l.v258 = l.v806;
            l.v257 = -1_i64;
            return Some(if (l.v822 != -1_i64) { 761 } else { 766 });
        }
        761 => {
            // function_a9e9e0(data9, data9);
            return Some(if (l.v822 != 0_i64) { 762 } else { 763 });
        }
        762 => {
            // free((int64_t *)data9);
            return Some(763);
        }
        763 => {
            l.v263 = ((l.v817 as i64) as i8);
            l.v262 = l.v816;
            l.v397 = ((l.v812 as i64) as i32);
            l.v398 = l.v811;
            l.v261 = l.v810;
            l.v268 = l.v809;
            l.v270 = l.v806;
            l.v269 = l.v805;
            l.v264 = l.v804;
            l.v267 = l.v803;
            l.v265 = l.v802;
            l.v266 = l.v801;
            l.v271 = ((l.v800 as i64) as i128);
            l.v272 = ((l.v799 as i64) as i128);
            l.v260 = l.v798;
            l.v258 = l.v806;
            l.v257 = l.v822;
            return Some(if (l.v808 != 0_i64) { 764 } else { 765 });
        }
        764 => {
            // free((int64_t *)v807);
            l.v263 = ((l.v817 as i64) as i8);
            l.v262 = l.v816;
            l.v397 = ((l.v812 as i64) as i32);
            l.v398 = l.v811;
            l.v261 = l.v810;
            l.v268 = l.v809;
            l.v270 = l.v806;
            l.v269 = l.v805;
            l.v264 = l.v804;
            l.v267 = l.v803;
            l.v265 = l.v802;
            l.v266 = l.v801;
            l.v271 = ((l.v800 as i64) as i128);
            l.v272 = ((l.v799 as i64) as i128);
            l.v260 = l.v798;
            l.v258 = l.v806;
            l.v257 = l.v822;
            return Some(765);
        }
        765 => {
            return Some(766);
        }
        766 => {
            return Some(461);
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.v823 = l.v637;
            l.v824 = l.v633;
            l.v825 = l.v639;
            l.v826 = l.v641;
            l.v827 = l.v645;
            // __asm_movupd_95(v1, __asm_xorpd(v451, v451));
            l.v381 = 2_i64;
            // __asm_movups_93(v818, __asm_movaps(v450));
            l.v819 = (0_i64 as i32);
            l.v820 = (-1_i64 as i128);
            // __asm_movupd_95(v1, __asm_movapd((int128_t)v452));
            l.v821 = l.v635;
            l.v679 = (-1_i64 as i128);
            l.v828 = (0_i64 as i8);
            l.v829 = (0_i64 as i16);
            l.v830 = ((l.v248 as i64) as i128);
            l.v831 = l.v643;
            return Some(if (l.v446 == 0_i64) { 769 } else { 771 });
        }
        769 => {
            return Some(804);
        }
        770 => {
            return Some(795);
        }
        771 => {
            l.v833 = 0_i64;
            // __asm_movups_93(v1, __asm_movups(*(int128_t *)v833));
            l.v836 = 0_i64;
            l.v837 = 0_i64;
            // function_aa0290(&v47, v837, v836);
            // __asm_movups_93(0, __asm_movups((int128_t)v47));
            l.v834 = 0_i64;
            l.v838 = (0_i64 as u64);
            return Some(if ((l.v838 as i64) >= 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(933);
        }
        773 => {
            return Some(794);
        }
        774 => {
            return Some(if (0_i64 == 0_i64) { 775 } else { 777 });
        }
        775 => {
            return Some(933);
        }
        776 => {
            return Some(793);
        }
        777 => {
            return Some(if ((l.v838 as i64) >= 0_i64) { 778 } else { 780 });
        }
        778 => {
            return Some(933);
        }
        779 => {
            return Some(792);
        }
        780 => {
            l.v839 = 0_i64;
            return Some(if (l.v839 != 0_i64) { 781 } else { 783 });
        }
        781 => {
            return Some(933);
        }
        782 => {
            return Some(791);
        }
        783 => {
            return Some(if (0_i64 != 0_i64) { 784 } else { 785 });
        }
        784 => {
            l.v450 = (0_i64 as i128);
            l.v47 = 0_i64;
            // function_225270(&g311, 1, &v47, &g279, &g304);
            return Some(785);
        }
        785 => {
            l.v840 = (0_i64 as u64);
            l.v835 = (0_i64 != 0_i64);
            l.v832 = 0_i64;
            return Some(if ((l.v840 as i64) < 0_i64) { 786 } else { 788 });
        }
        786 => {
            return Some(1036);
        }
        787 => {
            return Some(790);
        }
        788 => {
            return Some(933);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            l.v841 = 0_i64;
            l.size4 = (l.v634 as i32);
            l.mem5 = vec![0u8; ((l.size4 as i64) as usize).min(65536)];
            l.v134 = ((l.v1 as i64) as i8);
            l.v136 = (l.v1 as i64);
            l.v152 = (l.v1 as i64);
            l.v154 = ((l.v451 as i64) as i128);
            l.v156 = ((l.v249 as i64) as i128);
            l.v158 = l.v642;
            l.v160 = l.v640;
            l.v162 = l.v632;
            l.v133 = l.v634;
            l.v164 = l.v638;
            return Some(if l.mem5.is_empty() { 797 } else { 799 });
        }
        797 => {
            return Some(64);
        }
        798 => {
            return Some(801);
        }
        799 => {
            // memcpy: memcpy(mem5, (int64_t *)v841, size4);
            l.v645 = l.v644;
            l.v643 = l.v634;
            l.v641 = l.v640;
            l.v639 = (l.mem5.len() as i64);
            l.v633 = l.v632;
            l.v635 = l.v634;
            l.v637 = 0_i64;
            return Some(768);
        }
        _ => None,
    }
}

// split-helper 21/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part20(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(802);
        }
        802 => {
            panic!("allocation failed");
            l.v41 = ((l.v135 as i64) as i8);
            l.v40 = l.v137;
            l.v166 = l.v139;
            l.v167 = l.v141;
            l.v168 = l.v143;
            l.v169 = l.v145;
            l.v170 = l.v147;
            l.v171 = ((l.v149 as i64) as i32);
            l.v172 = l.v151;
            l.v38 = l.v153;
            l.v173 = l.v52;
            l.v174 = l.a1;
            l.v175 = l.a3;
            l.v176 = l.v44;
            l.v177 = l.v45;
            l.v178 = l.v51;
            l.v179 = l.result2;
            l.v56 = ((l.v155 as i64) as i128);
            l.v60 = ((l.v157 as i64) as i128);
            l.v36 = l.v159;
            l.v28 = l.v161;
            l.v180 = l.v163;
            return Some(158);
        }
        803 => {
            return Some(804);
        }
        804 => {
            l.v1094 = ((l.v830 as i64) as i128);
            l.v1095 = ((l.v829 as i64) as i16);
            l.v1096 = ((l.v828 as i64) as i8);
            return Some(if (0_i64 != 0_i64) { 805 } else { 806 });
        }
        805 => {
            l.v1098 = 0_i64;
            l.v1097 = 0_i64;
            return Some(807);
        }
        806 => {
            // function_ada5b0(&v47, v52);
            l.v1099 = (0_i64 as i128);
            l.v1100 = (0_i64 as i128);
            l.v1101 = 0_i64;
            // __asm_movupd_95(*v1101, v1100);
            l.v1102 = 0_i64;
            // __asm_movupd_95(*v1102, v1099);
            l.v1098 = l.v1101;
            l.v1097 = l.v1102;
            return Some(807);
        }
        807 => {
            l.v1103 = (0_i64 as i128);
            l.v1104 = (0_i64 as i128);
            l.v1105 = 0_i64;
            l.v381 = 0_i64;
            l.v1106 = ((l.v1103 as i64) as i128);
            l.v1107 = ((l.v1104 as i64) as i128);
            l.v1108 = l.v831;
            return Some(if (0_i64 == 1_i64) { 808 } else { 835 });
        }
        808 => {
            l.v1114 = (0_i64 as u32);
            l.v1115 = 0_i64;
            l.v1116 = 0_i64;
            l.v1117 = 0_i64;
            l.v1106 = ((l.v1103 as i64) as i128);
            l.v1107 = ((l.v1104 as i64) as i128);
            l.v1108 = (l.v1114 as i64);
            return Some(809);
        }
        809 => {
            return Some(if (l.v1117 != 0_i64) { 810 } else { 834 });
        }
        810 => {
            l.v1110 = l.v1116;
            l.v1116 = 0_i64;
            // v1117 -= 0x1208;
            return Some(if (0_i64 == (l.v1114 as i64)) { 811 } else { 833 });
        }
        811 => {
            l.v1111 = (0_i64 as u64);
            return Some(if ((l.v1111 as i64) >= 0_i64) { 812 } else { 814 });
        }
        812 => {
            return Some(1100);
        }
        813 => {
            return Some(832);
        }
        814 => {
            l.v1118 = 0_i64;
            l.v1119 = 0_i64;
            l.v1120 = (0_i64 as u64);
            return Some(if ((l.v1120 as i64) < 0_i64) { 815 } else { 817 });
        }
        815 => {
            return Some(1100);
        }
        816 => {
            return Some(831);
        }
        817 => {
            l.v1121 = 0_i64;
            return Some(if ((l.v1120 as i64) >= 0_i64) { 818 } else { 820 });
        }
        818 => {
            return Some(1100);
        }
        819 => {
            return Some(830);
        }
        820 => {
            l.v1122 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 821 } else { 823 });
        }
        821 => {
            return Some(1100);
        }
        822 => {
            return Some(829);
        }
        823 => {
            l.v1123 = (0_i64 as i128);
            // __asm_ucomisd(v1123, *(int64_t *)(v1122 + 168));
            l.v1113 = ((l.v1123 as i64) as i128);
            l.v1109 = l.v1119;
            l.v1112 = ((l.v1123 as i64) as i128);
            return Some(if ((l.v1111 as i64) < 0_i64) { 824 } else { 826 });
        }
        824 => {
            return Some(1112);
        }
        825 => {
            return Some(828);
        }
        826 => {
            return Some(1106);
        }
        827 => {
            return Some(828);
        }
        828 => {
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v1106 = ((l.v1103 as i64) as i128);
            l.v1107 = ((l.v1104 as i64) as i128);
            l.v1108 = (l.v1114 as i64);
            return Some(809);
        }
        834 => {
            return Some(835);
        }
        835 => {
            return Some(847);
        }
        836 => {
            return Some(837);
        }
        837 => {
            panic!("allocation failed");
            l.v368 = ((l.v466 as i64) as i8);
            l.v367 = l.v465;
            l.v363 = l.v1136;
            l.v362 = l.v1137;
            l.v361 = l.v1138;
            l.v360 = l.v1139;
            l.v359 = l.v1140;
            l.v364 = ((l.v1141 as i64) as i32);
            l.v365 = l.v1142;
            l.v366 = l.v464;
            l.v373 = l.v52;
            l.v375 = l.a1;
            l.v374 = l.a3;
            l.v369 = l.v44;
            l.v372 = l.v45;
            l.v370 = l.v51;
            l.v371 = l.result2;
            l.v376 = ((l.v467 as i64) as i128);
            l.v377 = ((l.v468 as i64) as i128);
            l.v358 = l.v461;
            l.v357 = l.v459;
            l.v355 = l.v455;
            l.v356 = l.v457;
            return Some(588);
        }
        838 => {
            return Some(839);
        }
        839 => {
            l.v1383 = (0_i64 as i128);
            // __asm_ucomisd(v1383, *(int64_t *)(v400 + (int64_t)&g248));
            return Some(if (0_i64 != 0_i64) { 840 } else { 842 });
        }
        _ => None,
    }
}

// split-helper 22/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part21(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            // *v422 = 2;
            return Some(845);
        }
        841 => {
            return Some(844);
        }
        842 => {
            l.v1268 = 0_i64;
            return Some(1004);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            // function_ada5b0(&v381, v420);
            l.v1384 = 0_i64;
            l.v1200 = (0_i64 as i128);
            l.v1198 = (0_i64 as i8);
            return Some(947);
        }
        846 => {
            return Some(847);
        }
        847 => {
            l.v1124 = ((l.v1106 as i64) as i128);
            l.v1125 = (0_i64 as u64);
            l.v1126 = (0_i64 as i32);
            return Some(if (l.v446 != 0_i64) { 848 } else { 849 });
        }
        848 => {
            l.v1127 = (0_i64 as i32);
            l.v1126 = ((l.v1127 as i64) as i32);
            return Some(849);
        }
        849 => {
            return Some(if ((l.v1125 as i64) >= 76861433640456466_i64) { 850 } else { 851 });
        }
        850 => {
            panic!("capacity overflow");
            return Some(851);
        }
        851 => {
            l.v1128 = 0_i64;
            l.v1129 = 0_i64;
            return Some(if ((l.v1125 as i64) == 0_i64) { 852 } else { 854 });
        }
        852 => {
            l.v1130 = 8_i64;
            l.v1131 = l.v827;
            l.v1132 = ((l.v447 as i64) as i8);
            l.v1133 = ((l.v448 as i64) as i8);
            l.v1134 = 0_i64;
            l.v1135 = 0_i64;
            return Some(1010);
        }
        853 => {
            return Some(932);
        }
        854 => {
            l.size5 = 0_i64;
            l.mem6 = vec![0u8; (l.size5 as usize).min(65536)];
            l.v466 = (l.v1105 as i8);
            l.v465 = l.v1105;
            l.v1136 = l.v825;
            l.v1137 = l.v826;
            l.v1138 = l.v823;
            l.v1139 = l.v827;
            l.v1140 = l.v824;
            l.v1141 = (0_i64 as i32);
            l.v1142 = 1_i64;
            l.v464 = 0_i64;
            l.v467 = ((l.v1124 as i64) as i128);
            l.v468 = ((l.v1107 as i64) as i128);
            l.v461 = l.v1108;
            l.v459 = l.size5;
            l.v455 = l.a1;
            l.v457 = l.v1129;
            return Some(if l.mem6.is_empty() { 855 } else { 857 });
        }
        855 => {
            return Some(837);
        }
        856 => {
            return Some(931);
        }
        857 => {
            l.v1143 = (l.mem6.len() as i64);
            l.v1144 = 0_i64;
            l.v1145 = ((0_i64 | 0_i64) != 0_i64);
            l.v1146 = 0_i64;
            l.v1147 = l.size5;
            l.v1148 = 0_i64;
            l.v1149 = l.a3;
            return Some(858);
        }
        858 => {
            return Some(if true { 859 } else { 929 });
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v1152 = l.v1147;
            l.v1153 = l.v1154;
            l.v1155 = l.v1156;
            l.v1157 = 0_i64;
            l.v1158 = (0_i64 as i8);
            l.v1159 = 0_i64;
            l.v1160 = (0_i64 as i32);
            l.v1161 = ((l.v1145 as i64) as i8);
            l.v1162 = l.v1152;
            l.v1163 = l.v1157;
            return Some(if (l.v1159 != -1_i64) { 861 } else { 887 });
        }
        861 => {
            l.v1160 = (0_i64 as i32);
            l.v1161 = (1_i64 as i8);
            l.v1162 = l.v1152;
            l.v1163 = l.v1157;
            return Some(if (0_i64 != 0_i64) { 862 } else { 886 });
        }
        862 => {
            l.v1164 = 0_i64;
            l.v1165 = 0_i64;
            l.data6 = l.v1164;
            l.n3 = (l.v1165 as i32);
            l.v1166 = 0_i64;
            l.data5 = (l.v1166.wrapping_add(l.v1128));
            return Some(if (0_i64 == l.v1165) { 863 } else { 867 });
        }
        863 => {
            return Some(if (0_i64 == 0_i64) { 864 } else { 866 });
        }
        864 => {
            return Some(929);
        }
        865 => {
            return Some(866);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(if (0_i64 == l.v1165) { 868 } else { 872 });
        }
        868 => {
            return Some(if (0_i64 == 0_i64) { 869 } else { 871 });
        }
        869 => {
            return Some(929);
        }
        870 => {
            return Some(871);
        }
        871 => {
            return Some(872);
        }
        872 => {
            l.v1167 = (l.v1166.wrapping_add(32_i64));
            l.v1168 = (0_i64 as i32);
            return Some(873);
        }
        873 => {
            return Some(if (l.v1167 != l.v1144) { 874 } else { 885 });
        }
        874 => {
            l.v1166 = l.v1167;
            l.data5 = (l.v1166.wrapping_add(l.v1128));
            return Some(if (0_i64 == l.v1165) { 875 } else { 879 });
        }
        875 => {
            l.v1168 = (1_i64 as i32);
            return Some(if (0_i64 == 0_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(885);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(879);
        }
        879 => {
            return Some(if (0_i64 == l.v1165) { 880 } else { 884 });
        }
        _ => None,
    }
}

// split-helper 23/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part22(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            l.v1168 = (1_i64 as i32);
            return Some(if (0_i64 == 0_i64) { 881 } else { 883 });
        }
        881 => {
            return Some(885);
        }
        882 => {
            return Some(883);
        }
        883 => {
            return Some(884);
        }
        884 => {
            l.v1167 = (l.v1166.wrapping_add(32_i64));
            l.v1168 = (0_i64 as i32);
            return Some(873);
        }
        885 => {
            l.v1160 = ((l.v1168 as i64) as i32);
            l.v1161 = (0_i64 as i8);
            l.v1162 = l.v1164;
            l.v1163 = 0_i64;
            return Some(886);
        }
        886 => {
            return Some(887);
        }
        887 => {
            l.v1169 = ((l.v1160 as i64) as i32);
            l.v1170 = (0_i64 as i32);
            l.v1171 = (0_i64 as i8);
            l.v1172 = 0_i64;
            l.v1173 = 0_i64;
            l.v1174 = l.v1162;
            l.v1175 = (0_i64 as i8);
            return Some(if ((l.v1161 as i64) == 0_i64) { 888 } else { 912 });
        }
        888 => {
            l.data8 = l.v1172;
            l.n4 = (l.v1173 as i32);
            l.v1176 = 0_i64;
            l.data7 = (l.v1176.wrapping_add(l.v1128));
            return Some(if (0_i64 == l.v1173) { 889 } else { 893 });
        }
        889 => {
            return Some(if (0_i64 == 0_i64) { 890 } else { 892 });
        }
        890 => {
            return Some(929);
        }
        891 => {
            return Some(892);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(if (0_i64 == l.v1173) { 894 } else { 898 });
        }
        894 => {
            return Some(if (0_i64 == 0_i64) { 895 } else { 897 });
        }
        895 => {
            return Some(929);
        }
        896 => {
            return Some(897);
        }
        897 => {
            return Some(898);
        }
        898 => {
            l.v1177 = (l.v1176.wrapping_add(32_i64));
            l.v1174 = l.v1144;
            l.v1175 = (0_i64 as i8);
            return Some(899);
        }
        899 => {
            return Some(if (l.v1177 != l.v1144) { 900 } else { 911 });
        }
        900 => {
            l.v1176 = l.v1177;
            l.data7 = (l.v1176.wrapping_add(l.v1128));
            return Some(if (0_i64 == l.v1173) { 901 } else { 905 });
        }
        901 => {
            l.v1174 = l.v1176;
            l.v1175 = (1_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 902 } else { 904 });
        }
        902 => {
            return Some(911);
        }
        903 => {
            return Some(904);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(if (0_i64 == l.v1173) { 906 } else { 910 });
        }
        906 => {
            l.v1174 = l.v1176;
            l.v1175 = (1_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 907 } else { 909 });
        }
        907 => {
            return Some(911);
        }
        908 => {
            return Some(909);
        }
        909 => {
            return Some(910);
        }
        910 => {
            l.v1177 = (l.v1176.wrapping_add(32_i64));
            l.v1174 = l.v1144;
            l.v1175 = (0_i64 as i8);
            return Some(899);
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v1178 = ((l.v1175 as i64) as i8);
            l.v1179 = l.v1174;
            l.v1180 = 0_i64;
            l.v1181 = (0_i64 as i32);
            l.v1182 = (0_i64 as i8);
            // v1183 = v1182 & (char)(v1181 == v1126 == (v1181 != 0));
            l.v1184 = l.v1149;
            return Some(if (l.v1159 == -1_i64) { 913 } else { 915 });
        }
        913 => {
            return Some(66);
        }
        914 => {
            return Some(928);
        }
        915 => {
            l.v1150 = 0_i64;
            l.v1184 = 0_i64;
            return Some(if (l.v1150 == 0_i64) { 916 } else { 918 });
        }
        916 => {
            return Some(66);
        }
        917 => {
            return Some(927);
        }
        918 => {
            l.v1151 = 0_i64;
            l.size6 = (l.v1150 as i32);
            l.mem7 = vec![0u8; ((l.size6 as i64) as usize).min(65536)];
            return Some(if l.mem7.is_empty() { 919 } else { 921 });
        }
        919 => {
            return Some(929);
        }
        _ => None,
    }
}

// split-helper 24/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part23(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            l.v1185 = (l.mem7.len() as i64);
            // memcpy: memcpy(mem7, (int64_t *)v1151, size6);
            l.v1186 = (l.v1150 as i8);
            l.v1187 = l.v1185;
            l.v1188 = l.v1150;
            l.v1189 = ((l.v1186 as i64) as i8);
            l.v1190 = l.v1150;
            l.v1191 = l.v1185;
            l.v1192 = l.v1150;
            l.v1193 = ((l.v1186 as i64) as i8);
            l.v1194 = l.v1150;
            return Some(if ((l.v1158 as i64) == 0_i64) { 922 } else { 924 });
        }
        922 => {
            return Some(78);
        }
        923 => {
            return Some(926);
        }
        924 => {
            return Some(72);
        }
        925 => {
            return Some(926);
        }
        926 => {
            return Some(927);
        }
        927 => {
            return Some(928);
        }
        928 => {
            return Some(858);
        }
        929 => {
            l.v134 = (l.v1105 as i8);
            l.v136 = l.v1105;
            l.v138 = l.v825;
            l.v140 = l.v826;
            l.v142 = l.v823;
            l.v144 = l.v827;
            l.v146 = l.v824;
            l.v148 = (0_i64 as i32);
            l.v150 = 1_i64;
            l.v152 = 0_i64;
            l.v154 = ((l.v1124 as i64) as i128);
            l.v156 = ((l.v1107 as i64) as i128);
            l.v158 = l.v1180;
            l.v160 = 0_i64;
            l.v162 = l.v1151;
            l.v133 = l.v1150;
            l.v164 = l.v1173;
            return Some(64);
        }
        930 => {
            return Some(931);
        }
        931 => {
            return Some(932);
        }
        932 => {
            return Some(933);
        }
        933 => {
            l.v1195 = (0_i64 as u64);
            return Some(if ((l.v1195 as i64) < 0_i64) { 934 } else { 936 });
        }
        934 => {
            return Some(985);
        }
        935 => {
            return Some(946);
        }
        936 => {
            return Some(if ((l.v1195 as i64) >= 0_i64) { 937 } else { 939 });
        }
        937 => {
            return Some(985);
        }
        938 => {
            return Some(945);
        }
        939 => {
            l.v1197 = 0_i64;
            l.v835 = (1_i64 != 0_i64);
            l.v832 = l.v1197;
            l.v1196 = l.v1197;
            return Some(if (0_i64 == 0_i64) { 940 } else { 942 });
        }
        940 => {
            return Some(1036);
        }
        941 => {
            return Some(944);
        }
        942 => {
            return Some(1034);
        }
        943 => {
            return Some(944);
        }
        944 => {
            return Some(945);
        }
        945 => {
            return Some(946);
        }
        946 => {
            return Some(947);
        }
        947 => {
            // function_ada800(&v47, v421, &v381, (int64_t)v1198, &v450);
            // memcpy: memcpy((int64_t *)&v450, &v46, 520);
            l.v1199 = ((l.v1200 as i64) as i128);
            l.v1201 = l.v47;
            return Some(if ((l.v1198 as i64) != 0_i64) { 948 } else { 949 });
        }
        948 => {
            l.v1202 = (0_i64 as i128);
            l.v1203 = (0_i64 as i128);
            l.v450 = (0_i64 as i128);
            l.v1199 = ((l.v1203 as i64) as i128);
            l.v1201 = 0_i64;
            return Some(949);
        }
        949 => {
            l.v381 = l.v1201;
            // memcpy: memcpy(&v726, (int64_t *)&v450, 520);
            l.v611 = ((l.v1199 as i64) as i128);
            l.v628 = 520_i64;
            l.v613 = -1_i64;
            l.v615 = l.v408;
            return Some(if (l.v1201 == -1_i64) { 950 } else { 952 });
        }
        950 => {
            return Some(639);
        }
        951 => {
            return Some(972);
        }
        952 => {
            l.v1204 = 0_i64;
            return Some(if (l.v1204 == -1_i64) { 953 } else { 955 });
        }
        953 => {
            // memcpy: memcpy(&v47, &v381, 528);
            l.v1205 = ((l.v413 as i64) as i8);
            l.v1206 = l.v412;
            l.v1207 = ((l.v411 as i64) as i32);
            l.v1208 = l.v410;
            l.v1209 = l.v409;
            l.v1210 = l.v408;
            l.v1211 = l.v407;
            l.v1212 = l.v406;
            l.v1213 = l.v405;
            l.v1214 = l.v404;
            l.v1215 = l.v403;
            l.v1216 = ((l.v1199 as i64) as i128);
            l.v1217 = l.v1201;
            l.v1218 = l.v408;
            l.v1219 = l.v407;
            l.v1220 = -1_i64;
            return Some(154);
        }
        954 => {
            return Some(971);
        }
        955 => {
            l.v1221 = (0_i64 as i8);
            l.v1222 = (((l.v50 as i64).wrapping_sub((l.v1221 as i64))) as i8);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1199 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if ((l.v1222 as i64) == 0_i64) { 956 } else { 969 });
        }
        956 => {
            // unsigned char v1223 = llvm_ctpop_i8(v1222);
            l.v1225 = (0_i64 as i128);
            l.v1226 = (0_i64 as i32);
            // __asm_ucomiss_103(v1225, v1226);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1225 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 957 } else { 968 });
        }
        957 => {
            l.v1227 = (0_i64 as i128);
            l.v1228 = (0_i64 as i32);
            // __asm_ucomiss_103(v1227, v1228);
            l.v1229 = (0_i64 as i8);
            l.v1230 = (((l.v50 as i64).wrapping_sub((l.v1229 as i64))) as i8);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1227 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if ((l.v1230 as i64) == 0_i64) { 958 } else { 967 });
        }
        958 => {
            // unsigned char v1231 = llvm_ctpop_i8(v1230);
            l.v1232 = (0_i64 as i128);
            l.v1233 = 0_i64;
            // __asm_ucomisd(v1232, v1233);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1232 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 959 } else { 966 });
        }
        959 => {
            l.v1234 = (0_i64 as i128);
            l.v1235 = (0_i64 as i32);
            // __asm_ucomiss_103(v1234, v1235);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1234 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if ((l.v50 as i64) == 0_i64) { 960 } else { 965 });
        }
        _ => None,
    }
}

// split-helper 25/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part24(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            l.v1237 = 0_i64;
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1234 as i64) as i128);
            l.v612 = l.v1201;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if (l.v1237 != 0_i64) { 961 } else { 964 });
        }
        961 => {
            l.v1238 = 0_i64;
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1234 as i64) as i128);
            l.v612 = l.v1239;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(if (l.v1238 != 0_i64) { 962 } else { 963 });
        }
        962 => {
            l.v1241 = (0_i64 as i128);
            l.v1242 = (0_i64 as i32);
            // __asm_ucomiss_103(v1241, v1242);
            l.v599 = ((l.v413 as i64) as i8);
            l.v600 = l.v412;
            l.v601 = ((l.v411 as i64) as i32);
            l.v602 = l.v410;
            l.v603 = l.v409;
            l.v604 = l.v408;
            l.v605 = l.v407;
            l.v606 = l.v406;
            l.v607 = l.v405;
            l.v608 = l.v404;
            l.v609 = l.v403;
            l.v610 = ((l.v1241 as i64) as i128);
            l.v612 = l.v1239;
            l.v614 = l.v408;
            l.v616 = l.v407;
            l.v617 = l.v1204;
            return Some(963);
        }
        963 => {
            return Some(964);
        }
        964 => {
            return Some(965);
        }
        965 => {
            return Some(966);
        }
        966 => {
            return Some(967);
        }
        967 => {
            return Some(968);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(150);
        }
        970 => {
            return Some(971);
        }
        971 => {
            return Some(972);
        }
        972 => {
            return Some(973);
        }
        973 => {
            l.v1243 = (0_i64 as i128);
            l.v1244 = (0_i64 as i128);
            l.v1245 = ((l.v425 as i64) as i128);
            l.v1246 = ((l.v1244 as i64) as i128);
            l.v1247 = ((l.v1243 as i64) as i128);
            l.v1248 = l.v418;
            l.v1249 = ((l.v423 as i64) as i128);
            l.v1250 = ((l.v1244 as i64) as i128);
            l.v1251 = ((l.v1243 as i64) as i128);
            l.v1252 = l.v418;
            return Some(if (l.v416 < 8388607_i64) { 974 } else { 976 });
        }
        974 => {
            return Some(1006);
        }
        975 => {
            return Some(978);
        }
        976 => {
            return Some(1008);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(979);
        }
        979 => {
            l.v1253 = (0_i64 as i128);
            l.v1254 = (0_i64 as i128);
            l.v1255 = (0_i64 as i128);
            l.v1245 = ((l.v1253 as i64) as i128);
            l.v1246 = ((l.v1255 as i64) as i128);
            l.v1247 = ((l.v1254 as i64) as i128);
            l.v1248 = l.v419;
            l.v1249 = ((l.v423 as i64) as i128);
            l.v1250 = ((l.v1255 as i64) as i128);
            l.v1251 = ((l.v1254 as i64) as i128);
            l.v1252 = l.v419;
            return Some(if (l.v417 >= 8388607_i64) { 980 } else { 982 });
        }
        980 => {
            return Some(1008);
        }
        981 => {
            return Some(984);
        }
        982 => {
            return Some(1006);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(985);
        }
        985 => {
            l.v835 = (1_i64 != 0_i64);
            l.v832 = 0_i64;
            l.v1196 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 986 } else { 988 });
        }
        986 => {
            return Some(1034);
        }
        987 => {
            return Some(990);
        }
        988 => {
            return Some(1036);
        }
        989 => {
            return Some(990);
        }
        990 => {
            return Some(991);
        }
        991 => {
            l.v1256 = (0_i64 as i128);
            l.v1257 = (0_i64 as i128);
            l.v1258 = (0_i64 as i128);
            l.v1259 = (0_i64 as i128);
            l.v1260 = 0_i64;
            // __asm_movaps_94(__asm_movaps((int128_t)v482));
            l.v1261 = 0_i64;
            l.v1262 = 0_i64;
            l.v1263 = 0_i64;
            l.v47 = l.v1263;
            return Some(if (l.v1260 != 0_i64) { 992 } else { 996 });
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(if true { 994 } else { 995 });
        }
        994 => {
            // function_13130d0(&v47, v481, v485);
            return Some(993);
        }
        995 => {
            return Some(996);
        }
        996 => {
            l.v1264 = l.v480;
            return Some(if (l.v1263 != 0_i64) { 997 } else { 998 });
        }
        997 => {
            // free((int64_t *)v46);
            l.v1264 = 0_i64;
            return Some(998);
        }
        998 => {
            l.v1265 = l.v1264;
            return Some(if (l.v510 != 0_i64) { 999 } else { 1000 });
        }
        999 => {
            // free((int64_t *)v1262);
            l.v1265 = 0_i64;
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part25(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            l.v476 = 0_i64;
            l.v477 = ((l.v1256 as i64) as i128);
            l.result = l.v1265;
            l.v479 = l.v485;
            return Some(if (l.v1261 != 0_i64) { 1001 } else { 1002 });
        }
        1001 => {
            // free(v484);
            l.v476 = l.v1261;
            l.v477 = ((l.v1256 as i64) as i128);
            l.result = 0_i64;
            l.v479 = l.v485;
            return Some(1002);
        }
        1002 => {
            return Some(560);
        }
        1003 => {
            return Some(1004);
        }
        1004 => {
            // function_ada5b0(&v381, v420);
            l.v1266 = (0_i64 as i128);
            l.v1267 = (0_i64 as i128);
            l.v1269 = (0_i64 as i128);
            // __asm_movups_93(v1, __asm_movups(v1269));
            l.v450 = (0_i64 as i128);
            l.v1200 = ((l.v1266 as i64) as i128);
            l.v1198 = (0_i64 as i8);
            return Some(947);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            l.v1270 = (0_i64 as i128);
            l.v1271 = 0_i64;
            // *(int64_t *)v1271 = v1252;
            // __asm_movlps(*(int64_t *)(v400 + (int64_t)&g254), v1270);
            l.v1272 = 0_i64;
            // *(int32_t *)(v400 + (int64_t)&g256) = (int32_t)v1272;
            // *(int32_t *)(v400 + (int64_t)&g257) = 0x3f800000;
            // *(char *)(v400 + (int64_t)&g258) = 1;
            l.v1273 = (0_i64 as i128);
            l.v1274 = 0_i64;
            // *(int64_t *)(v400 + (int64_t)&g248) = v1274;
            l.v1268 = l.v1271;
            return Some(1004);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            l.v1249 = (0_i64 as i128);
            l.v1250 = ((l.v1246 as i64) as i128);
            l.v1251 = ((l.v1247 as i64) as i128);
            l.v1252 = l.v1248;
            return Some(1006);
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            return Some(if ((l.v819 as i64) != 0_i64) { 1011 } else { 1012 });
        }
        1011 => {
            // free((int64_t *)8);
            return Some(1012);
        }
        1012 => {
            l.v819 = (l.v1135 as i32);
            l.v1275 = (0_i64 as i8);
            l.v1276 = ((l.v1132 as i64) as i8);
            l.v1277 = ((l.v1133 as i64) as i8);
            l.v1278 = l.v1134;
            l.v1279 = (0_i64 as i8);
            l.v1280 = (0_i64 != 0_i64);
            l.v1281 = ((l.v1124 as i64) as i128);
            l.v1282 = ((l.v1094 as i64) as i128);
            return Some(if ((l.v1275 as i64) == 0_i64) { 1013 } else { 1016 });
        }
        1013 => {
            l.v1283 = 0_i64;
            l.v1276 = ((l.v1132 as i64) as i8);
            l.v1277 = ((l.v1133 as i64) as i8);
            l.v1278 = l.v1134;
            l.v1279 = (0_i64 as i8);
            l.v1280 = (1_i64 != 0_i64);
            l.v1281 = ((l.v1124 as i64) as i128);
            l.v1282 = ((l.v1094 as i64) as i128);
            return Some(if (l.v1283 != 0_i64) { 1014 } else { 1015 });
        }
        1014 => {
            l.v1284 = 0_i64;
            l.v1285 = 0_i64;
            l.v1286 = 0_i64;
            // function_a967e0(a1, "streamModemode.doubleXPdmgTypecanvas#game-overlaycustomDamagescoreShadowplayMedals__frvr-krunker-dev-tools-render-de...
            l.v450 = (0_i64 as i128);
            // __asm_movups_93(v1, __asm_movaps((int128_t)v1286));
            // __asm_movups_93(v1, __asm_movaps((int128_t)v1284));
            // __asm_movups_93(v1, __asm_movaps((int128_t)v1285));
            l.v1287 = 0_i64;
            l.v1288 = 0_i64;
            l.v49 = l.v1129;
            // function_adb2a0(&v47, v52, v1287, v1288, &v450, v1128, v1129, 0);
            l.v1289 = 0_i64;
            l.v1290 = (0_i64 as i8);
            // function_addad0((int64_t *)&v820);
            // __asm_movups_93(v1, __asm_movups(v1));
            l.v1291 = (0_i64 as i128);
            l.v1292 = (0_i64 as i128);
            l.v1293 = (0_i64 as i128);
            // __asm_movupd_95(v1, __asm_movupd((int128_t)v51));
            // __asm_movups_93(v1, v1293);
            // __asm_movupd_95(v1, v1292);
            // __asm_movupd_95(0, v1291);
            l.v1276 = (l.v1285 as i8);
            l.v1277 = (l.v1286 as i8);
            l.v1278 = l.v1284;
            l.v1279 = ((l.v1290 as i64) as i8);
            l.v1280 = (0_i64 != 0_i64);
            l.v1281 = ((l.v1291 as i64) as i128);
            l.v1282 = ((l.v1293 as i64) as i128);
            return Some(1015);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            l.v1294 = (0_i64 as i8);
            l.v1295 = ((l.v1125 as i64) as i32);
            l.v1296 = ((l.v1281 as i64) as i128);
            // function_a9e890(a1, "shwChatchatTimerchatTextOutlinechatOpoldScoreboardleaderTypescoreBoardTriggeruiScalingscaleUIhideNamesshowMessagesch...
            l.v1297 = (0_i64 as i128);
            // __asm_ucomisd(v1297, 0x4000000000000000);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 1017 } else { 1027 });
        }
        1017 => {
            l.v1298 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1018 } else { 1020 });
        }
        1018 => {
            l.v1299 = 0_i64;
            // function_a9e890(a1, "chatTimerchatTextOutlinechatOpoldScoreboardleaderTypescoreBoardTriggeruiScalingscaleUIhideNamesshowMessageschatFilte...
            l.v1300 = (0_i64 as i128);
            l.v1301 = (0_i64 as i128);
            // __asm_ucomisd_97(v1301, v1300);
            l.v47 = 0_i64;
            l.v46 = 8_i64;
            // __asm_movupd_95(0, __asm_xorpd(v1296, v1296));
            l.v348 = ((l.v250 as i64) as i8);
            l.v346 = ((l.v447 as i64) as i8);
            l.v344 = ((l.v448 as i64) as i8);
            l.v342 = (0_i64 as i32);
            l.v340 = l.v1130;
            l.v338 = ((l.v1295 as i64) as i32);
            l.v336 = (l.v1105 as i8);
            l.v334 = l.v1105;
            l.v332 = l.v825;
            l.v330 = l.v826;
            l.v328 = l.v823;
            l.v326 = l.v827;
            l.v324 = l.v824;
            l.v322 = ((l.v1096 as i64) as i8);
            l.v320 = (0_i64 as i8);
            l.v318 = ((l.v1095 as i64) as i16);
            l.v316 = (0_i64 as i32);
            l.v314 = 1_i64;
            l.v312 = 0_i64;
            l.v310 = ((l.v1294 as i64) as i8);
            l.v308 = l.v52;
            l.v306 = l.a1;
            l.v305 = l.a3;
            l.v303 = l.v44;
            l.v301 = l.v45;
            l.v299 = l.v51;
            l.v297 = l.result2;
            l.v351 = l.v55;
            l.v295 = l.v1299;
            l.v294 = ((l.v1300 as i64) as i128);
            l.v292 = ((l.v1301 as i64) as i128);
            l.v290 = 9_i64;
            l.v352 = 0_i64;
            l.v288 = 0_i64;
            return Some(281);
        }
        1019 => {
            return Some(1026);
        }
        1020 => {
            l.v1302 = ((l.v1282 as i64) as i128);
            // function_a9e890(a1, "chatTimerchatTextOutlinechatOpoldScoreboardleaderTypescoreBoardTriggeruiScalingscaleUIhideNamesshowMessageschatFilte...
            l.v1303 = 0_i64;
            // function_b68290();
            return Some(if (0_i64 == 0_i64) { 1021 } else { 1023 });
        }
        1021 => {
            // __asm_movsd(v1296);
            l.v1304 = (0_i64 as i128);
            l.v1305 = (0_i64 as i128);
            l.v1306 = 0_i64;
            l.v1307 = (0_i64 as u64);
            l.v1308 = (0_i64.wrapping_sub(6_i64));
            l.v1309 = ((l.v1307 as i64).wrapping_sub(l.v1308));
            l.v1310 = 0_i64;
            // function_ade420((int64_t *)&v450, 120 * v1308 + v1310, v1309);
            l.v1311 = (0_i64 as i128);
            // __asm_ucomisd_97(v1311, __asm_xorpd(v1304, v1304));
            l.v1312 = ((l.v250 as i64) as i8);
            l.v1313 = ((l.v447 as i64) as i8);
            l.v1314 = ((l.v448 as i64) as i8);
            l.v1315 = (0_i64 as i32);
            l.v1316 = l.v1130;
            l.v1317 = ((l.v1295 as i64) as i32);
            l.v43 = (l.v1105 as i8);
            l.v42 = l.v1105;
            l.v1318 = l.v825;
            l.v1319 = l.v826;
            l.v1320 = l.v823;
            l.v1321 = l.v827;
            l.v1322 = l.v824;
            l.v1323 = ((l.v1096 as i64) as i8);
            l.v1324 = (0_i64 as i8);
            l.v1325 = ((l.v1095 as i64) as i16);
            l.v1326 = (0_i64 as i32);
            l.v1327 = 1_i64;
            l.v39 = 0_i64;
            l.v1328 = ((l.v1294 as i64) as i8);
            l.v1329 = l.v52;
            l.v1330 = l.a1;
            l.v1331 = l.a3;
            l.v1332 = l.v44;
            l.v1333 = l.v51;
            l.v1334 = l.result2;
            l.v48 = l.v1306;
            l.v59 = ((l.v1305 as i64) as i128);
            l.v62 = ((l.v1302 as i64) as i128);
            l.v68 = ((l.v1311 as i64) as i128);
            l.v35 = l.v1309;
            l.v27 = 0_i64;
            return Some(156);
        }
        1022 => {
            return Some(1025);
        }
        1023 => {
            l.v1335 = 0_i64;
            l.v1336 = 0_i64;
            // function_ade420(&v47, v1335, v1336);
            l.v1061 = ((l.v250 as i64) as i8);
            l.v1062 = ((l.v447 as i64) as i8);
            l.v1063 = ((l.v448 as i64) as i8);
            l.v1064 = (0_i64 as i32);
            l.v1065 = l.v1130;
            l.v1066 = ((l.v1295 as i64) as i32);
            l.v1067 = (l.v1105 as i8);
            l.v1068 = l.v1105;
            l.v1069 = l.v825;
            l.v1070 = l.v826;
            l.v1071 = l.v823;
            l.v1072 = l.v827;
            l.v1073 = l.v824;
            l.v1074 = ((l.v1096 as i64) as i8);
            l.v1075 = (0_i64 as i8);
            l.v1076 = ((l.v1095 as i64) as i16);
            l.v1077 = (0_i64 as i32);
            l.v1078 = 1_i64;
            l.v1079 = 0_i64;
            l.v1080 = ((l.v1294 as i64) as i8);
            l.v1081 = l.v52;
            l.v1082 = l.a1;
            l.v1083 = l.a3;
            l.v1084 = l.v44;
            l.v1085 = l.v45;
            l.v1086 = l.v51;
            l.v1087 = l.result2;
            l.v1088 = l.v55;
            l.v1089 = l.v1303;
            l.v1090 = ((l.v1297 as i64) as i128);
            l.v1091 = ((l.v1302 as i64) as i128);
            l.v1092 = l.v1336;
            l.v1093 = 0_i64;
            return Some(207);
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            return Some(1033);
        }
        1027 => {
            // *(int64_t *)(a1 + (int64_t)&g26) = 0;
            l.v1337 = (l.v679 as i64);
            l.v792 = ((l.v250 as i64) as i8);
            l.v790 = ((l.v447 as i64) as i8);
            l.v788 = ((l.v448 as i64) as i8);
            l.v786 = (0_i64 as i32);
            l.v784 = l.v1130;
            l.v782 = ((l.v1295 as i64) as i32);
            l.v780 = (l.v1105 as i8);
            l.v778 = l.v1105;
            l.v776 = l.v825;
            l.v774 = l.v826;
            l.v772 = l.v823;
            l.v770 = l.v827;
            l.v768 = l.v824;
            l.v766 = ((l.v1096 as i64) as i8);
            l.v764 = (0_i64 as i8);
            l.v762 = ((l.v1095 as i64) as i16);
            l.v760 = (0_i64 as i32);
            l.v758 = 1_i64;
            l.v756 = 0_i64;
            l.v754 = ((l.v1294 as i64) as i8);
            l.v752 = l.v52;
            l.v750 = l.a1;
            l.v748 = l.a3;
            l.v746 = l.v44;
            l.v744 = l.v45;
            l.v742 = l.v51;
            l.v740 = l.v1131;
            l.v738 = l.result2;
            l.v736 = ((l.v1276 as i64) as i8);
            l.v734 = ((l.v1277 as i64) as i8);
            l.v732 = l.v1278;
            l.v730 = ((l.v1297 as i64) as i128);
            l.v728 = -1_i64;
            l.v797 = l.v1337;
            l.v704 = ((l.v250 as i64) as i8);
            l.v706 = ((l.v447 as i64) as i8);
            l.v708 = ((l.v448 as i64) as i8);
            l.v723 = (0_i64 as i32);
            l.v722 = l.v1130;
            l.v721 = ((l.v1295 as i64) as i32);
            l.v678 = (l.v1105 as i8);
            l.v676 = l.v1105;
            l.v720 = l.v825;
            l.v719 = l.v826;
            l.v718 = l.v823;
            l.v717 = l.v827;
            l.v716 = l.v824;
            l.v710 = ((l.v1096 as i64) as i8);
            l.v702 = (0_i64 as i8);
            l.v700 = ((l.v1095 as i64) as i16);
            l.v674 = (0_i64 as i32);
            l.v673 = 1_i64;
            l.v672 = 0_i64;
            l.v685 = ((l.v1294 as i64) as i8);
            l.v670 = l.v52;
            l.v668 = l.a1;
            l.v666 = l.a3;
            l.v664 = l.v44;
            l.v662 = l.v45;
            l.v660 = l.v51;
            l.v715 = l.v1131;
            l.v658 = l.result2;
            l.v682 = ((l.v1276 as i64) as i8);
            l.v714 = ((l.v1277 as i64) as i8);
            l.v680 = l.v1278;
            l.v656 = ((l.v1297 as i64) as i128);
            l.v654 = l.a1;
            l.v652 = -1_i64;
            return Some(if (l.v1337 != -1_i64) { 1028 } else { 1030 });
        }
        1028 => {
            return Some(723);
        }
        1029 => {
            return Some(1032);
        }
        1030 => {
            return Some(669);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            l.v450 = (0_i64 as i128);
            l.v47 = 0_i64;
            // function_225270(&g313, 1, &v47, &g280, &g304);
            l.v835 = (0_i64 != 0_i64);
            l.v832 = l.v1196;
            return Some(1036);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            l.v1338 = (0_i64 as i128);
            l.v1339 = (0_i64 as i128);
            // __asm_ucomisd_97(v1338, v1339);
            // unsigned char v1340 = *(char *)(v832 + 224) & (char)!v835;
            l.v1341 = 0_i64;
            l.v1342 = (0_i64 as i128);
            // __asm_ucomisd_97(v1339, v1342);
            l.v1343 = (0_i64 as i128);
            l.v1344 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 1037 } else { 1038 });
        }
        1037 => {
            l.v1344 = (0_i64 as i128);
            return Some(1038);
        }
        1038 => {
            // __asm_ucomisd_97(v1343, v1344);
            // *v1341 = __asm_movsd(v1343);
            l.v828 = (0_i64 as i8);
            l.v829 = (0_i64 as i16);
            l.v830 = ((l.v1344 as i64) as i128);
            l.v831 = l.v446;
            return Some(804);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part26(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        1040 => {
            l.v1345 = ((l.v695 as i64) as i128);
            l.v1346 = 0_i64;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1345 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (l.v1346 != l.v675) { 1041 } else { 1043 });
        }
        1041 => {
            return Some(291);
        }
        1042 => {
            return Some(1053);
        }
        1043 => {
            l.v1347 = ((l.v1345 as i64) as i128);
            return Some(if (l.v675 != 0_i64) { 1044 } else { 1046 });
        }
        1044 => {
            return Some(1054);
        }
        1045 => {
            return Some(1052);
        }
        1046 => {
            // unsigned char v1348 = llvm_ctpop_i8(v677);
            l.v1349 = (0_i64 as i128);
            // __asm_ucomisd(v1349, *(int64_t *)(v653 + (int64_t)&g31));
            l.v1347 = ((l.v1349 as i64) as i128);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1349 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(291);
        }
        1048 => {
            return Some(1051);
        }
        1049 => {
            return Some(1054);
        }
        1050 => {
            return Some(1051);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            l.v1350 = ((l.v1347 as i64) as i128);
            l.v1351 = 0_i64;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (l.v1351 != (l.n5 as i64)) { 1055 } else { 1057 });
        }
        1055 => {
            return Some(291);
        }
        1056 => {
            return Some(1083);
        }
        1057 => {
            l.data10 = 0_i64;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (0_i64 != 0_i64) { 1058 } else { 1060 });
        }
        1058 => {
            return Some(291);
        }
        1059 => {
            return Some(1082);
        }
        1060 => {
            l.v1352 = (l.v691 as i64);
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (0_i64 != l.v1352) { 1061 } else { 1063 });
        }
        1061 => {
            return Some(291);
        }
        1062 => {
            return Some(1081);
        }
        1063 => {
            l.v1353 = 0_i64;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v653;
            return Some(if (0_i64 == 0_i64) { 1064 } else { 1066 });
        }
        1064 => {
            return Some(291);
        }
        1065 => {
            return Some(1080);
        }
        1066 => {
            l.v1354 = (l.v693 as i64);
            l.v1355 = 0_i64;
            l.v181 = ((l.v677 as i64) as i8);
            l.v182 = l.v675;
            l.v183 = l.v690;
            l.v184 = l.v689;
            l.v185 = l.v688;
            l.v186 = l.v687;
            l.v187 = l.v686;
            l.v188 = ((l.n as i64) as i32);
            l.v189 = l.data;
            l.v190 = l.v671;
            l.v191 = l.v669;
            l.v216 = l.v1354;
            l.v218 = l.v694;
            l.v192 = l.v667;
            l.v193 = l.v665;
            l.v194 = l.v663;
            l.v195 = l.v661;
            l.v196 = l.v659;
            l.v197 = l.v657;
            l.v198 = ((l.v1350 as i64) as i128);
            l.v199 = ((l.v655 as i64) as i128);
            l.v200 = l.v1355;
            l.v201 = l.v1352;
            l.v202 = l.data;
            l.v203 = l.v651;
            return Some(if ((l.v820 as i64) == -1_i64) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(209);
        }
        1068 => {
            return Some(1079);
        }
        1069 => {
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v667;
            return Some(if (l.v1355 == -1_i64) { 1070 } else { 1072 });
        }
        1070 => {
            return Some(291);
        }
        1071 => {
            return Some(1078);
        }
        1072 => {
            l.v1356 = 0_i64;
            l.v1357 = (l.v1356 as i8);
            l.v205 = ((l.v677 as i64) as i8);
            l.v206 = l.v675;
            l.v207 = l.v690;
            l.v208 = l.v689;
            l.v209 = l.v688;
            l.v210 = l.v687;
            l.v211 = l.v686;
            l.v212 = ((l.n as i64) as i32);
            l.v213 = l.data;
            l.v214 = l.v671;
            l.v215 = l.v669;
            l.v217 = l.v1354;
            l.v219 = l.v694;
            l.v220 = l.v667;
            l.v221 = l.v665;
            l.v222 = l.v663;
            l.v223 = l.v661;
            l.v224 = l.v659;
            l.v225 = l.v657;
            l.v226 = (0_i64 as i8);
            l.v227 = (1_i64 != 0_i64);
            l.v228 = ((l.v655 as i64) as i128);
            l.v229 = l.v1352;
            l.v230 = l.data;
            l.v231 = l.v651;
            l.v232 = ((l.v677 as i64) as i8);
            l.v233 = l.v675;
            l.v234 = ((l.n as i64) as i32);
            l.v235 = l.data;
            l.v236 = l.v671;
            l.v237 = l.v669;
            l.v238 = l.v667;
            l.v239 = l.v665;
            l.v240 = l.v663;
            l.v241 = l.v661;
            l.v242 = l.v659;
            l.v243 = l.v657;
            l.v244 = ((l.v1350 as i64) as i128);
            l.v245 = ((l.v655 as i64) as i128);
            l.v246 = l.v667;
            return Some(if ((l.v1357 as i64) != 0_i64) { 1073 } else { 1075 });
        }
        1073 => {
            return Some(349);
        }
        1074 => {
            return Some(1077);
        }
        1075 => {
            return Some(291);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/28 | addr=0xabdde0 | source=crates/kr-ui/src/canvas.rs:898 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_abdde0_part27(l: &mut LocalsABDDE0, pc: usize) -> Option<usize> {
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            l.v1358 = ((l.v57 as i64) as i128);
            l.v1359 = ((l.v63 as i64) as i128);
            l.v1360 = l.v30;
            return Some(if ((l.v54 as i64) >= 0_i64) { 1085 } else { 1087 });
        }
        1085 => {
            return Some(1096);
        }
        1086 => {
            return Some(1089);
        }
        1087 => {
            l.v1361 = 0_i64;
            l.v1363 = ((l.v57 as i64) as i128);
            l.v1362 = l.v30;
            return Some(1098);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            return Some(1090);
        }
        1090 => {
            l.v1364 = 0_i64;
            l.v1365 = (0_i64 as i128);
            l.v1361 = l.v22;
            l.v1363 = ((l.v1365 as i64) as i128);
            l.v1362 = l.v32;
            l.v1358 = ((l.v1365 as i64) as i128);
            l.v1359 = ((l.v65 as i64) as i128);
            l.v1360 = l.v32;
            return Some(if ((l.v54 as i64) < 0_i64) { 1091 } else { 1093 });
        }
        1091 => {
            return Some(1098);
        }
        1092 => {
            return Some(1095);
        }
        1093 => {
            return Some(1096);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            l.v1366 = (0_i64 as i128);
            l.v1367 = (0_i64 as i128);
            l.v1368 = 0_i64;
            l.v1369 = (0_i64 as u32);
            l.v1370 = 0_i64;
            l.v1371 = (0_i64 as i128);
            l.v1372 = (0_i64 as i128);
            l.v1373 = (0_i64 as i128);
            l.v1374 = 0_i64;
            l.v58 = ((l.v1358 as i64) as i128);
            l.v61 = ((l.v1372 as i64) as i128);
            l.v64 = ((l.v1359 as i64) as i128);
            l.v66 = ((l.v1367 as i64) as i128);
            l.v67 = ((l.v1373 as i64) as i128);
            l.v26 = (l.v54 as i64);
            l.v31 = l.v1360;
            l.v34 = l.v1368;
            l.v37 = l.v1370;
            l.v33 = 0_i64;
            l.v24 = (l.v1369 as i64);
            l.v25 = 0_i64;
            l.v23 = (1_i64 as i8);
            return Some(215);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            l.v1375 = 0_i64;
            l.v1358 = ((l.v1363 as i64) as i128);
            l.v1359 = (0_i64 as i128);
            l.v1360 = l.v1362;
            return Some(1096);
        }
        1099 => {
            return Some(1100);
        }
        1100 => {
            l.v1113 = ((l.v1103 as i64) as i128);
            return Some(if ((l.v1111 as i64) >= 0_i64) { 1101 } else { 1103 });
        }
        1101 => {
            return Some(1106);
        }
        1102 => {
            return Some(1105);
        }
        1103 => {
            l.v1109 = 0_i64;
            l.v1112 = ((l.v1103 as i64) as i128);
            return Some(1112);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            return Some(1106);
        }
        1106 => {
            l.v1106 = ((l.v1113 as i64) as i128);
            l.v1107 = ((l.v1104 as i64) as i128);
            l.v1108 = (l.v1111 as i64);
            return Some(if ((l.v1111 as i64) >= 0_i64) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(847);
        }
        1108 => {
            return Some(1111);
        }
        1109 => {
            l.v1376 = 0_i64;
            return Some(1118);
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            l.v1377 = ((l.v1112 as i64) as i128);
            l.v1378 = 0_i64;
            l.v1379 = (0_i64 as i128);
            // __asm_ucomisd(v1379, *(int64_t *)(v1378 + v1109));
            l.v1376 = l.v1109;
            l.v1106 = ((l.v1379 as i64) as i128);
            l.v1107 = ((l.v1104 as i64) as i128);
            l.v1108 = (l.v1111 as i64);
            return Some(if ((l.v1111 as i64) >= 0_i64) { 1113 } else { 1115 });
        }
        1113 => {
            return Some(847);
        }
        1114 => {
            return Some(1117);
        }
        1115 => {
            return Some(1118);
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            l.v1380 = 0_i64;
            l.v1381 = (0_i64 as i128);
            l.v1382 = (0_i64 as i128);
            // __asm_ucomisd_97(v1381, v1382);
            l.v1106 = ((l.v1381 as i64) as i128);
            l.v1107 = ((l.v1382 as i64) as i128);
            l.v1108 = (l.v1111 as i64);
            return Some(847);
        }
        1119 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xabdde0 | size=13253B | source=crates/kr-ui/src/canvas.rs:898
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_abdde0(a1: i64, result2: i64, a3: i64) -> Result<i64, i64> {
    let mut l = LocalsABDDE0 {
        a1,
        a3,
        data: 0_i64,
        data10: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        data6: 0_i64,
        data7: 0_i64,
        data8: 0_i64,
        data9: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        mem5: Vec::new(),
        mem6: Vec::new(),
        mem7: Vec::new(),
        mem8: Vec::new(),
        mem9: Vec::new(),
        n: 0_i32,
        n2: 0_i32,
        n3: 0_i32,
        n4: 0_i32,
        n5: 0_i32,
        result: 0_i64,
        result2,
        result3: 0_i64,
        result4: 0_i64,
        result5: 0_i64,
        size: 0_i32,
        size2: 0_i32,
        size3: 0_i32,
        size4: 0_i32,
        size5: 0_i64,
        size6: 0_i32,
        size7: 0_i32,
        size8: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v1000: 0_u64,
        v1001: 0_i128,
        v1002: 0_i128,
        v1003: 0_i64,
        v1004: 0_i64,
        v1005: 0_i128,
        v1006: 0_i64,
        v1007: 0_i128,
        v1008: 0_i128,
        v1009: 0_i128,
        v101: 0_i128,
        v1010: 0_i64,
        v1011: 0_i128,
        v1012: 0_i64,
        v1013: 0_i64,
        v1014: 0_i64,
        v1015: 0_i64,
        v1016: 0_i32,
        v1017: 0_i64,
        v1018: 0_i8,
        v1019: 0_i64,
        v102: 0_i128,
        v1020: 0_u32,
        v1021: 0_i8,
        v1022: 0_i64,
        v1023: 0_i32,
        v1024: 0_i64,
        v1025: 0_i64,
        v1026: 0_i64,
        v1027: 0_i64,
        v1028: 0_i128,
        v1029: 0_u64,
        v103: 0_i64,
        v1030: 0_u64,
        v1031: 0_i64,
        v1032: 0_i64,
        v1033: 0_i8,
        v1034: 0_i128,
        v1035: 0_i64,
        v1036: 0_i128,
        v1037: 0_i64,
        v1038: 0_i128,
        v1039: 0_i128,
        v104: 0_i64,
        v1040: 0_i128,
        v1041: 0_i64,
        v1042: 0_i64,
        v1043: 0_i64,
        v1044: 0_i64,
        v1045: 0_i128,
        v1046: 0_i128,
        v1047: 0_i128,
        v1048: 0_i128,
        v1049: 0_i64,
        v105: 0_i64,
        v1050: 0_i64,
        v1051: 0_i64,
        v1052: 0_i64,
        v1053: 0_i32,
        v1054: 0_i128,
        v1055: 0_i128,
        v1056: 0_i64,
        v1057: 0_i64,
        v1058: 0_i64,
        v106: 0_i64,
        v1060: 0_i128,
        v1061: 0_i8,
        v1062: 0_i8,
        v1063: 0_i8,
        v1064: 0_i32,
        v1065: 0_i64,
        v1066: 0_i32,
        v1067: 0_i8,
        v1068: 0_i64,
        v1069: 0_i64,
        v107: 0_i64,
        v1070: 0_i64,
        v1071: 0_i64,
        v1072: 0_i64,
        v1073: 0_i64,
        v1074: 0_i8,
        v1075: 0_i8,
        v1076: 0_i16,
        v1077: 0_i32,
        v1078: 0_i64,
        v1079: 0_i64,
        v108: 0_i128,
        v1080: 0_i8,
        v1081: 0_i64,
        v1082: 0_i64,
        v1083: 0_i64,
        v1084: 0_i64,
        v1085: 0_i64,
        v1086: 0_i64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0_i64,
        v109: 0_i128,
        v1090: 0_i128,
        v1091: 0_i128,
        v1092: 0_i64,
        v1093: 0_i64,
        v1094: 0_i128,
        v1095: 0_i16,
        v1096: 0_i8,
        v1097: 0_i64,
        v1098: 0_i64,
        v1099: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_i128,
        v1101: 0_i64,
        v1102: 0_i64,
        v1103: 0_i128,
        v1104: 0_i128,
        v1105: 0_i64,
        v1106: 0_i128,
        v1107: 0_i128,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: 0_i64,
        v1110: 0_i64,
        v1111: 0_u64,
        v1112: 0_i128,
        v1113: 0_i128,
        v1114: 0_u32,
        v1115: 0_i64,
        v1116: 0_i64,
        v1117: 0_i64,
        v1118: 0_i64,
        v1119: 0_i64,
        v112: 0_i64,
        v1120: 0_u64,
        v1121: 0_i64,
        v1122: 0_i64,
        v1123: 0_i128,
        v1124: 0_i128,
        v1125: 0_u64,
        v1126: 0_i32,
        v1127: 0_i32,
        v1128: 0_i64,
        v1129: 0_i64,
        v113: 0_i32,
        v1130: 0_i64,
        v1131: 0_i64,
        v1132: 0_i8,
        v1133: 0_i8,
        v1134: 0_i64,
        v1135: 0_i64,
        v1136: 0_i64,
        v1137: 0_i64,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i128,
        v1140: 0_i64,
        v1141: 0_i32,
        v1142: 0_i64,
        v1143: 0_i64,
        v1144: 0_i64,
        v1145: false,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i64,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i64,
        v1153: 0_i64,
        v1154: 0_i64,
        v1155: 0_i64,
        v1156: 0_i64,
        v1157: 0_i64,
        v1158: 0_i8,
        v1159: 0_i64,
        v116: 0_i64,
        v1160: 0_i32,
        v1161: 0_i8,
        v1162: 0_i64,
        v1163: 0_i64,
        v1164: 0_i64,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1168: 0_i32,
        v1169: 0_i32,
        v117: 0_i64,
        v1170: 0_i32,
        v1171: 0_i8,
        v1172: 0_i64,
        v1173: 0_i64,
        v1174: 0_i64,
        v1175: 0_i8,
        v1176: 0_i64,
        v1177: 0_i64,
        v1178: 0_i8,
        v1179: 0_i64,
        v118: 0_i128,
        v1180: 0_i64,
        v1181: 0_i32,
        v1182: 0_i8,
        v1184: 0_i64,
        v1185: 0_i64,
        v1186: 0_i8,
        v1187: 0_i64,
        v1188: 0_i64,
        v1189: 0_i8,
        v119: 0_i128,
        v1190: 0_i64,
        v1191: 0_i64,
        v1192: 0_i64,
        v1193: 0_i8,
        v1194: 0_i64,
        v1195: 0_u64,
        v1196: 0_i64,
        v1197: 0_i64,
        v1198: 0_i8,
        v1199: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v1200: 0_i128,
        v1201: 0_i64,
        v1202: 0_i128,
        v1203: 0_i128,
        v1204: 0_i64,
        v1205: 0_i8,
        v1206: 0_i64,
        v1207: 0_i32,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_i128,
        v1210: 0_i64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_i64,
        v1215: 0_i64,
        v1216: 0_i128,
        v1217: 0_i64,
        v1218: 0_i64,
        v1219: 0_i64,
        v122: 0_i128,
        v1220: 0_i64,
        v1221: 0_i8,
        v1222: 0_i8,
        v1224: 0_i32,
        v1225: 0_i128,
        v1226: 0_i32,
        v1227: 0_i128,
        v1228: 0_i32,
        v1229: 0_i8,
        v123: 0_i64,
        v1230: 0_i8,
        v1232: 0_i128,
        v1233: 0_i64,
        v1234: 0_i128,
        v1235: 0_i32,
        v1236: 0_i64,
        v1237: 0_i64,
        v1238: 0_i64,
        v1239: 0_i64,
        v124: 0_i64,
        v1240: 0_i32,
        v1241: 0_i128,
        v1242: 0_i32,
        v1243: 0_i128,
        v1244: 0_i128,
        v1245: 0_i128,
        v1246: 0_i128,
        v1247: 0_i128,
        v1248: 0_i64,
        v1249: 0_i128,
        v125: 0_i128,
        v1250: 0_i128,
        v1251: 0_i128,
        v1252: 0_i64,
        v1253: 0_i128,
        v1254: 0_i128,
        v1255: 0_i128,
        v1256: 0_i128,
        v1257: 0_i128,
        v1258: 0_i128,
        v1259: 0_i128,
        v126: 0_i128,
        v1260: 0_i64,
        v1261: 0_i64,
        v1262: 0_i64,
        v1263: 0_i64,
        v1264: 0_i64,
        v1265: 0_i64,
        v1266: 0_i128,
        v1267: 0_i128,
        v1268: 0_i64,
        v1269: 0_i128,
        v127: 0_i64,
        v1270: 0_i128,
        v1271: 0_i64,
        v1272: 0_i64,
        v1273: 0_i128,
        v1274: 0_i64,
        v1275: 0_i8,
        v1276: 0_i8,
        v1277: 0_i8,
        v1278: 0_i64,
        v1279: 0_i8,
        v128: 0_i64,
        v1280: false,
        v1281: 0_i128,
        v1282: 0_i128,
        v1283: 0_i64,
        v1284: 0_i64,
        v1285: 0_i64,
        v1286: 0_i64,
        v1287: 0_i64,
        v1288: 0_i64,
        v1289: 0_i64,
        v129: 0_i64,
        v1290: 0_i8,
        v1291: 0_i128,
        v1292: 0_i128,
        v1293: 0_i128,
        v1294: 0_i8,
        v1295: 0_i32,
        v1296: 0_i128,
        v1297: 0_i128,
        v1298: 0_i64,
        v1299: 0_i64,
        v13: 0_i8,
        v130: 0_i64,
        v1300: 0_i128,
        v1301: 0_i128,
        v1302: 0_i128,
        v1303: 0_i64,
        v1304: 0_i128,
        v1305: 0_i128,
        v1306: 0_i64,
        v1307: 0_u64,
        v1308: 0_i64,
        v1309: 0_i64,
        v131: 0_i64,
        v1310: 0_i64,
        v1311: 0_i128,
        v1312: 0_i8,
        v1313: 0_i8,
        v1314: 0_i8,
        v1315: 0_i32,
        v1316: 0_i64,
        v1317: 0_i32,
        v1318: 0_i64,
        v1319: 0_i64,
        v132: 0_i128,
        v1320: 0_i64,
        v1321: 0_i64,
        v1322: 0_i64,
        v1323: 0_i8,
        v1324: 0_i8,
        v1325: 0_i16,
        v1326: 0_i32,
        v1327: 0_i64,
        v1328: 0_i8,
        v1329: 0_i64,
        v133: 0_i64,
        v1330: 0_i64,
        v1331: 0_i64,
        v1332: 0_i64,
        v1333: 0_i64,
        v1334: 0_i64,
        v1335: 0_i64,
        v1336: 0_i64,
        v1337: 0_i64,
        v1338: 0_i128,
        v1339: 0_i128,
        v134: 0_i8,
        v1341: 0_i64,
        v1342: 0_i128,
        v1343: 0_i128,
        v1344: 0_i128,
        v1345: 0_i128,
        v1346: 0_i64,
        v1347: 0_i128,
        v1349: 0_i128,
        v135: 0_i8,
        v1350: 0_i128,
        v1351: 0_i64,
        v1352: 0_i64,
        v1353: 0_i64,
        v1354: 0_i64,
        v1355: 0_i64,
        v1356: 0_i64,
        v1357: 0_i8,
        v1358: 0_i128,
        v1359: 0_i128,
        v136: 0_i64,
        v1360: 0_i64,
        v1361: 0_i64,
        v1362: 0_i64,
        v1363: 0_i128,
        v1364: 0_i64,
        v1365: 0_i128,
        v1366: 0_i128,
        v1367: 0_i128,
        v1368: 0_i64,
        v1369: 0_u32,
        v137: 0_i64,
        v1370: 0_i64,
        v1371: 0_i128,
        v1372: 0_i128,
        v1373: 0_i128,
        v1374: 0_i64,
        v1375: 0_i64,
        v1376: 0_i64,
        v1377: 0_i128,
        v1378: 0_i64,
        v1379: 0_i128,
        v138: 0_i64,
        v1380: 0_i64,
        v1381: 0_i128,
        v1382: 0_i128,
        v1383: 0_i128,
        v1384: 0_i64,
        v1385: 0_i64,
        v1386: 0_i64,
        v1387: 0_i64,
        v1388: 0_i64,
        v1389: 0_i8,
        v139: 0_i64,
        v1390: 0_i64,
        v1391: 0_i64,
        v1392: 0_i64,
        v1393: 0_i64,
        v1394: 0_i64,
        v1395: 0_i64,
        v1396: 0_i8,
        v1397: 0_i64,
        v1398: 0_i64,
        v1399: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v1400: 0_i64,
        v1401: 0_i8,
        v1402: 0_i64,
        v1403: 0_i64,
        v1404: 0_i64,
        v1405: 0_i64,
        v1406: 0_i64,
        v1407: 0_i64,
        v1408: 0_i64,
        v1409: 0_i64,
        v141: 0_i64,
        v1410: 0_i8,
        v1411: 0_i64,
        v1412: 0_i32,
        v1413: 0_i64,
        v1414: 0_i64,
        v1415: 0_i64,
        v1416: 0_i64,
        v1417: 0_i64,
        v1418: 0_i64,
        v1419: 0_i64,
        v142: 0_i64,
        v1420: 0_i64,
        v1421: 0_i64,
        v1422: 0_i64,
        v1423: 0_i64,
        v1424: 0_i64,
        v1425: 0_i64,
        v1426: 0_i64,
        v1427: 0_i64,
        v1428: 0_i64,
        v1429: 0_i64,
        v143: 0_i64,
        v1430: 0_i64,
        v1431: 0_i64,
        v1432: 0_i64,
        v1433: 0_i64,
        v1434: 0_i64,
        v1435: 0_i64,
        v1436: 0_i64,
        v1437: 0_i64,
        v1438: 0_i64,
        v1439: 0_i64,
        v144: 0_i64,
        v1440: 0_i128,
        v1441: 0_i64,
        v1442: 0_i64,
        v1444: 0_i128,
        v1445: 0_i64,
        v1446: 0_i64,
        v1447: 0_i64,
        v1448: 0_i64,
        v1449: 0_i128,
        v145: 0_i64,
        v1450: 0_i64,
        v1451: 0_i64,
        v1452: 0_i64,
        v1453: 0_i64,
        v1454: 0_i64,
        v1455: 0_i64,
        v1456: 0_i64,
        v1457: 0_i64,
        v1458: 0_i64,
        v1459: 0_i32,
        v146: 0_i64,
        v1460: 0_i64,
        v1461: 0_i8,
        v1462: 0_i64,
        v147: 0_i64,
        v148: 0_i32,
        v149: 0_i32,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i8,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i32,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i8,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i32,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i8,
        v227: false,
        v228: 0_i128,
        v229: 0_i64,
        v23: 0_i8,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i8,
        v233: 0_i64,
        v234: 0_i32,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i64,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_i8,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i8,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i8,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i128,
        v272: 0_i128,
        v274: 0_i64,
        v275: 0_i128,
        v276: 0_i64,
        v278: 0_i32,
        v279: 0_i8,
        v28: 0_i64,
        v280: 0_i8,
        v281: 0_i8,
        v283: 0_i8,
        v284: 0_i64,
        v286: 0_i128,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i8,
        v31: 0_i64,
        v310: 0_i8,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i32,
        v316: 0_i32,
        v317: 0_i16,
        v318: 0_i16,
        v319: 0_i8,
        v32: 0_i64,
        v320: 0_i8,
        v321: 0_i8,
        v322: 0_i8,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i8,
        v336: 0_i8,
        v337: 0_i32,
        v338: 0_i32,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i32,
        v342: 0_i32,
        v343: 0_i8,
        v344: 0_i8,
        v345: 0_i8,
        v346: 0_i8,
        v347: 0_i8,
        v348: 0_i8,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i32,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i8,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i128,
        v377: 0_i128,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i32,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i128,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i128,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i8,
        v410: 0_i64,
        v411: 0_i32,
        v412: 0_i64,
        v413: 0_i8,
        v414: 0_i64,
        v415: false,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0_i128,
        v43: 0_i8,
        v430: 0_i32,
        v431: 0_i64,
        v432: 0_u32,
        v433: 0_i128,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i128,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i32,
        v446: 0_i64,
        v447: 0_i8,
        v448: 0_i8,
        v449: 0_i128,
        v45: 0_i64,
        v450: 0_i128,
        v451: 0_i128,
        v452: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i8,
        v467: 0_i128,
        v468: 0_i128,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i128,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_u32,
        v476: 0_i64,
        v477: 0_i128,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i32,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_u64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i8,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i32,
        v495: 0_i32,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i128,
        v50: 0_i8,
        v500: 0_i32,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i128,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i128,
        v521: 0_i128,
        v522: 0_i128,
        v523: 0_i32,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_u32,
        v528: 0_u64,
        v529: 0_u64,
        v53: 0_i64,
        v530: 0_i8,
        v531: 0_i128,
        v532: 0_i128,
        v533: 0_i64,
        v534: 0_i128,
        v535: 0_i128,
        v536: 0_i128,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_u64,
        v540: 0_i64,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i128,
        v544: 0_i128,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i8,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i32,
        v559: 0_i64,
        v56: 0_i128,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i128,
        v569: 0_i128,
        v57: 0_i128,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_i8,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i128,
        v580: 0_i64,
        v581: 0_i32,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i128,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i128,
        v596: 0_i128,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i8,
        v6: 0_i64,
        v60: 0_i128,
        v600: 0_i64,
        v601: 0_i32,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i128,
        v610: 0_i128,
        v611: 0_i128,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i8,
        v619: 0_i64,
        v62: 0_i128,
        v620: 0_i32,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i128,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i128,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i128,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i128,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i128,
        v656: 0_i128,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i128,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i128,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i32,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i8,
        v678: 0_i8,
        v679: 0_i128,
        v68: 0_i128,
        v680: 0_i64,
        v681: 0_i128,
        v682: 0_i8,
        v683: 0_i8,
        v684: 0_i8,
        v685: 0_i8,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i64,
        v690: 0_i64,
        v691: 0_i32,
        v692: 0_i64,
        v693: 0_i8,
        v694: 0_i64,
        v695: 0_i128,
        v697: 0_i128,
        v698: 0_i128,
        v699: 0_i8,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i16,
        v701: 0_i8,
        v702: 0_i8,
        v703: 0_i8,
        v704: 0_i8,
        v705: 0_i8,
        v706: 0_i8,
        v707: 0_i8,
        v708: 0_i8,
        v709: 0_i8,
        v71: 0_i128,
        v710: 0_i8,
        v711: 0_i64,
        v712: 0_i32,
        v713: 0_i64,
        v714: 0_i8,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0_i64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i32,
        v722: 0_i64,
        v723: 0_i32,
        v725: 0_i128,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i128,
        v73: 0_i128,
        v730: 0_i128,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i8,
        v734: 0_i8,
        v735: 0_i8,
        v736: 0_i8,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_i64,
        v74: 0_i128,
        v740: 0_i64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_i64,
        v745: 0_i64,
        v746: 0_i64,
        v747: 0_i64,
        v748: 0_i64,
        v749: 0_i64,
        v75: 0_i128,
        v750: 0_i64,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i8,
        v754: 0_i8,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_i64,
        v759: 0_i32,
        v76: 0_i128,
        v760: 0_i32,
        v761: 0_i16,
        v762: 0_i16,
        v763: 0_i8,
        v764: 0_i8,
        v765: 0_i8,
        v766: 0_i8,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i64,
        v77: 0_i128,
        v770: 0_i64,
        v771: 0_i64,
        v772: 0_i64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i8,
        v78: 0_i64,
        v780: 0_i8,
        v781: 0_i32,
        v782: 0_i32,
        v783: 0_i64,
        v784: 0_i64,
        v785: 0_i32,
        v786: 0_i32,
        v787: 0_i8,
        v788: 0_i8,
        v789: 0_i8,
        v79: 0_i128,
        v790: 0_i8,
        v791: 0_i8,
        v792: 0_i8,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_i64,
        v798: 0_i64,
        v799: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v800: 0_i128,
        v801: 0_i64,
        v802: 0_i64,
        v803: 0_i64,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i64,
        v807: 0_i64,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i64,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_i32,
        v813: 0_i64,
        v814: 0_i64,
        v815: 0_i64,
        v816: 0_i64,
        v817: 0_i8,
        v818: 0_i128,
        v819: 0_i32,
        v82: 0_i64,
        v820: 0_i128,
        v821: 0_i64,
        v822: 0_i64,
        v823: 0_i64,
        v824: 0_i64,
        v825: 0_i64,
        v826: 0_i64,
        v827: 0_i64,
        v828: 0_i8,
        v829: 0_i16,
        v83: 0_i64,
        v830: 0_i128,
        v831: 0_i64,
        v832: 0_i64,
        v833: 0_i64,
        v834: 0_i64,
        v835: false,
        v836: 0_i64,
        v837: 0_i64,
        v838: 0_u64,
        v839: 0_i64,
        v84: 0_i64,
        v840: 0_u64,
        v841: 0_i64,
        v842: 0_i8,
        v843: 0_i8,
        v844: 0_i64,
        v845: 0_i64,
        v846: 0_i64,
        v847: 0_i64,
        v848: 0_i64,
        v849: 0_i128,
        v85: 0_i64,
        v850: 0_i64,
        v851: 0_i128,
        v852: 0_i128,
        v853: 0_i128,
        v854: 0_i64,
        v855: 0_i64,
        v856: 0_i128,
        v857: 0_i32,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_u64,
        v862: 0_i128,
        v863: 0_i64,
        v864: 0_i128,
        v865: 0_i64,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_i64,
        v87: 0_i128,
        v870: 0_i64,
        v871: 0_i64,
        v872: 0_i64,
        v873: 0_i64,
        v874: 0_i32,
        v875: 0_i64,
        v876: 0_i8,
        v877: 0_i128,
        v878: 0_i64,
        v879: 0_i128,
        v88: 0_i128,
        v880: 0_i64,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_i64,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i64,
        v893: 0_i64,
        v894: 0_i64,
        v895: 0_i8,
        v896: 0_i64,
        v897: 0_i32,
        v898: 0_i64,
        v899: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0_i128,
        v903: 0_i64,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i64,
        v907: 0_i64,
        v908: 0_i64,
        v909: 0_i64,
        v91: 0_i64,
        v910: 0_i64,
        v911: 0_i64,
        v912: 0_i64,
        v913: 0_i64,
        v914: 0_i32,
        v915: 0_i32,
        v916: 0_i64,
        v917: 0_i64,
        v918: 0_i8,
        v919: 0_i8,
        v92: 0_i64,
        v920: 0_u32,
        v921: 0_i8,
        v922: 0_i64,
        v923: 0_i32,
        v924: 0_i64,
        v925: 0_i64,
        v926: 0_i64,
        v927: 0_i64,
        v928: 0_i128,
        v929: 0_u64,
        v93: 0_i128,
        v930: 0_u64,
        v931: 0_i64,
        v932: 0_i64,
        v933: 0_i8,
        v934: 0_i128,
        v935: 0_i64,
        v936: 0_i128,
        v937: 0_i128,
        v938: 0_i128,
        v939: 0_i64,
        v94: 0_i128,
        v940: 0_i64,
        v941: 0_i64,
        v942: 0_i64,
        v943: 0_i128,
        v944: 0_i128,
        v945: 0_i128,
        v946: 0_i128,
        v947: 0_i64,
        v948: 0_i64,
        v949: 0_i64,
        v95: 0_i64,
        v950: 0_i64,
        v951: 0_i32,
        v952: 0_i64,
        v953: 0_i128,
        v954: 0_i128,
        v955: 0_i64,
        v956: 0_i64,
        v957: 0_i64,
        v958: 0_i64,
        v959: 0_i8,
        v96: 0_i64,
        v960: 0_i64,
        v961: 0_i64,
        v962: 0_i64,
        v963: 0_i64,
        v964: 0_i64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0_i128,
        v970: 0_i64,
        v971: 0_i64,
        v972: 0_i64,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i32,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_i128,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i128,
        v983: 0_i128,
        v984: 0_i128,
        v985: 0_i64,
        v986: 0_i64,
        v987: 0_i128,
        v988: 0_i128,
        v989: 0_i64,
        v99: 0_i128,
        v990: 0_i128,
        v991: 0_i32,
        v992: 0_i128,
        v993: 0_i128,
        v994: 0_i128,
        v995: 0_i64,
        v996: 0_i64,
        v997: 0_i64,
        v998: 0_i64,
        v999: 0_i64,
        _ret: Ok(0_i64),
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_abdde0_part0(&mut l, _pc),
            1 => sub_abdde0_part1(&mut l, _pc),
            2 => sub_abdde0_part2(&mut l, _pc),
            3 => sub_abdde0_part3(&mut l, _pc),
            4 => sub_abdde0_part4(&mut l, _pc),
            5 => sub_abdde0_part5(&mut l, _pc),
            6 => sub_abdde0_part6(&mut l, _pc),
            7 => sub_abdde0_part7(&mut l, _pc),
            8 => sub_abdde0_part8(&mut l, _pc),
            9 => sub_abdde0_part9(&mut l, _pc),
            10 => sub_abdde0_part10(&mut l, _pc),
            11 => sub_abdde0_part11(&mut l, _pc),
            12 => sub_abdde0_part12(&mut l, _pc),
            13 => sub_abdde0_part13(&mut l, _pc),
            14 => sub_abdde0_part14(&mut l, _pc),
            15 => sub_abdde0_part15(&mut l, _pc),
            16 => sub_abdde0_part16(&mut l, _pc),
            17 => sub_abdde0_part17(&mut l, _pc),
            18 => sub_abdde0_part18(&mut l, _pc),
            19 => sub_abdde0_part19(&mut l, _pc),
            20 => sub_abdde0_part20(&mut l, _pc),
            21 => sub_abdde0_part21(&mut l, _pc),
            22 => sub_abdde0_part22(&mut l, _pc),
            23 => sub_abdde0_part23(&mut l, _pc),
            24 => sub_abdde0_part24(&mut l, _pc),
            25 => sub_abdde0_part25(&mut l, _pc),
            26 => sub_abdde0_part26(&mut l, _pc),
            27 => sub_abdde0_part27(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xaecec0 | size=598B | source=crates/kr-ui/src/canvas.rs:898
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_aecec0(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    v2 = (0_i64 as i128);
    v3 = (0_i64 as i128);
    v4 = (0_i64 as i128);
    v5 = 0_i64;
    v6 = 0_i64;
    v7 = 0_i64;
    // function_ac11b0();
    v8 = (a3.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        // function_1726d0(&g299);
        panic!("allocation failed");
    }
    v9 = (v5 as i128);
    // *v8 = -1;
    v10 = (a3.wrapping_add(32_i64));
    // function_1307460(v10);
    // __asm_movlps(*(int64_t *)(a3 + 484), __asm_movaps(v9));
    // *(char *)(a3 + 492) = 1;
    v11 = 0_i64;
    mem = vec![0u8; (192_i64 as usize).min(65536)];
    if mem.is_empty() {
        panic!("allocation failed");
    }
    v12 = (0_i64 as i128);
    v13 = (0_i64 as i128);
    v14 = 0_i64;
    v15 = 0_i64;
    // __asm_movsd_92(v11);
    // __asm_movsd_92(v7);
    // function_ac4430();
    if (0_i64 != 0_i64) {
        // *mem = 0x41200000;
        // *(char *)((int64_t)mem + 8) = 0;
        // function_1125fb0(v10);
        // __asm_movsd_92(v14);
        // __asm_movsd_92(v15);
        // __asm_movsd_92(v11);
        // function_1127620(v10);
    }
    mem.clear();
    // *v8 = *v8 + 1;
    // function_ada2d0(a1 + (int64_t)&g239);
    return 0_i64;
    0_i64
}

// split-locals | addr=0x112e040 | source=crates/kr-ui/src/canvas.rs:? | blocks=125 | chunks=4
#[allow(dead_code)]
struct Locals112E040 {
    _r8: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a6: i64,
    a7: i64,
    a8: i8,
    a9: i64,
    dest: i64,
    i: i64,
    sizea: u64,
    src: i64,
    v100: i16,
    v101: i8,
    v102: i16,
    v103: i8,
    v104: i64,
    v105: i128,
    v106: i64,
    v107: i128,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i32,
    v111: i32,
    v112: i32,
    v113: i64,
    v114: i128,
    v115: i16,
    v116: i32,
    v117: i64,
    v118: i64,
    v119: i128,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i128,
    v125: i64,
    v126: i128,
    v127: i64,
    v128: i128,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: i128,
    v133: i64,
    v134: i128,
    v135: i64,
    v136: i128,
    v137: i64,
    v138: i64,
    v139: i32,
    v14: i64,
    v140: i32,
    v141: i8,
    v142: i64,
    v143: i128,
    v144: i32,
    v145: i32,
    v146: i32,
    v147: i128,
    v148: i64,
    v149: i16,
    v15: u64,
    v150: i8,
    v152: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u128,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: u64,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v54: i64,
    v55: u64,
    v56: u64,
    v57: i128,
    v58: i128,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v65: i64,
    v67: u64,
    v68: i128,
    v70: i64,
    v71: i64,
    v73: i8,
    v74: i64,
    v75: i32,
    v76: i32,
    v77: i32,
    v78: i32,
    v79: i32,
    v80: i32,
    v83: i64,
    v85: i64,
    v86: i64,
    v87: f32,
    v88: i128,
    v89: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i128,
    v95: i8,
    v96: i32,
    v97: f32,
    v98: u64,
    v99: i32,
    _ret: i64,
}

// split-helper 1/4 | addr=0x112e040 | source=crates/kr-ui/src/canvas.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112e040_part0(l: &mut Locals112E040, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.src = l.a3;
            return Some(if ((l.a4 as i64) > 16_i64) { 1 } else { 12 });
        }
        1 => {
            l.v13 = 2611923443488327891_i64;
            l.v14 = 1376283091369227076_i64;
            return Some(if ((((l.a4 as i64).wrapping_sub(17_i64)).wrapping_shr((4_i64 as u32))) != 0_i64) { 2 } else { 8 });
        }
        2 => {
            l.v15 = ((((((l.a4 as i64).wrapping_sub(17_i64)).wrapping_shr((4_i64 as u32))).wrapping_add(1_i64)) & -2_i64) as u64);
            l.v16 = l.a3;
            return Some(3);
        }
        3 => {
            l.v13 = (((0_i64 ^ l.v13).wrapping_mul((0_i64 ^ -6626703657320631856_i64))) ^ (((0_i64 ^ l.v13).wrapping_mul((0_i64 ^ -6626703657320631856_i64))).wrapping_shr((64_i64 as u32))));
            l.v17 = (0_i64 ^ l.v14);
            l.v18 = 0_i64;
            l.v16 = (l.v16 as i64).wrapping_add(4_i64);
            l.v14 = ((l.v17.wrapping_mul((l.v18 ^ -6626703657320631856_i64))) ^ ((l.v17.wrapping_mul((l.v18 ^ -6626703657320631856_i64))).wrapping_shr((64_i64 as u32))));
            l.v15 = ((l.v15 as i64).wrapping_sub(2_i64) as u64);
            return Some(if ((l.v15 as i64) != 0_i64) { 3 } else { 4 });
        }
        4 => {
            return Some(if ((((l.a4 as i64).wrapping_sub(17_i64)) & 16_i64) != 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(10);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(9);
        }
        8 => {
            l.v16 = l.a3;
            return Some(9);
        }
        9 => {
            l.v19 = (((0_i64 ^ l.v13).wrapping_mul((0_i64 ^ -6626703657320631856_i64))) as u128);
            l.v13 = l.v14;
            l.v14 = ((l.v19 as i64) ^ 0_i64);
            return Some(10);
        }
        10 => {
            l.v11 = (0_i64 ^ l.v13);
            l.v12 = (0_i64 ^ l.v14);
            return Some(21);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.a4 as i64) <= 7_i64) { 13 } else { 19 });
        }
        13 => {
            return Some(if ((l.a4 as i64) <= 3_i64) { 14 } else { 17 });
        }
        14 => {
            l.v11 = 2611923443488327891_i64;
            l.v12 = 1376283091369227076_i64;
            return Some(if ((l.a4 as i64) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v11 = (0_i64 ^ 2611923443488327891_i64);
            l.v12 = ((0_i64 | (0_i64.wrapping_shl((8_i64 as u32)))) ^ 1376283091369227076_i64);
            return Some(16);
        }
        16 => {
            return Some(18);
        }
        17 => {
            l.v11 = (0_i64 ^ 2611923443488327891_i64);
            l.v12 = (0_i64 ^ 1376283091369227076_i64);
            return Some(18);
        }
        18 => {
            return Some(20);
        }
        19 => {
            l.v11 = (0_i64 ^ 2611923443488327891_i64);
            l.v12 = (0_i64 ^ 1376283091369227076_i64);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            // _RDX = *(_QWORD *)(_R8 + 16);
            l.v21 = (((-1065810590584100411_i64.wrapping_mul((0_i64.wrapping_add((1452335207727870361_i64.wrapping_mul(((l.v12.wrapping_mul(l.v11)) ^ ((l.a4 as i64) ^ ((l.v12.wrapping_mul(l.v11)).wrapping_shr((64_i64 as u32))))))))))).wrapping_add(1410596496415909735_i64)) as u64);
            return Some(if (0_i64 != 0_i64) { 22 } else { 36 });
        }
        22 => {
            l.v22 = (((4_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)) as u64);
            l.v23 = l.a2;
            return Some(if ((((((4_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) & 7_i64) != 0_i64) { 23 } else { 30 });
        }
        23 => {
            l.v24 = (4_i64.wrapping_mul((((((4_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) & 7_i64)));
            l.v25 = 0_i64;
            return Some(24);
        }
        24 => {
            l.v26 = 0_i64;
            l.v21 = ((-1065810590584100411_i64.wrapping_mul((l.v26.wrapping_add((l.v21 as i64))))) as u64);
            l.v24 = (l.v24 as i64).wrapping_sub(4_i64);
            return Some(if (l.v24 != 0_i64) { 24 } else { 25 });
        }
        25 => {
            return Some(if ((l.v22 as i64) < 28_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(38);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(33);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v25 = 0_i64;
            return Some(if ((l.v22 as i64) >= 28_i64) { 31 } else { 35 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v27 = ((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(((l.v21 as i64).wrapping_add(0_i64)))).wrapping_add(0_i64)))).wrapping_add(0_i64)))).wrapping_add(0_i64)))).wrapping_add(0_i64)))).wrapping_add(0_i64)))).wrapping_add(0_i64)))) as u64);
            l.v28 = 0_i64;
            l.v25 = (l.v25 as i64).wrapping_add(8_i64);
            l.v21 = ((-1065810590584100411_i64.wrapping_mul(((l.v27 as i64).wrapping_add(l.v28)))) as u64);
            return Some(if (l.v25 != (0_i64.wrapping_add((4_i64.wrapping_mul(0_i64))))) { 32 } else { 34 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(37);
        }
        36 => {
            l.v23 = l.a2;
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v29 = 0_i64;
            l.v30 = 0_i64;
            l.v85 = 0_i64;
            l.v31 = (((-1065810590584100411_i64.wrapping_mul((l.v85.wrapping_sub((1065810590584100411_i64.wrapping_mul((l.v30.wrapping_sub((1065810590584100411_i64.wrapping_mul((l.v29.wrapping_add((l.v21 as i64))))))))))))) as u64).rotate_left(26_i64 as u32) as i64);
            l.v32 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 39 } else { 53 });
        }
        39 => {
            l.v33 = ((((-1065810590584100411_i64.wrapping_mul(l.v31)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v34 = 0_i64;
            l.v35 = (0_i64 as u64);
            l.v36 = (0_i64 as i128);
            l.v37 = (0_i64 as i128);
            l.v38 = 0_i64;
            l.v39 = (l.v33 as i64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x112e040 | source=crates/kr-ui/src/canvas.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112e040_part1(l: &mut Locals112E040, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if true { 41 } else { 52 });
        }
        41 => {
            l.v40 = ((l.v35 as i64) & l.v39);
            l.v41 = (0_i64 as i128);
            // _EDI = _mm_movemask_epi8(_mm_cmpeq_epi8(v41, v37));
            return Some(if (0_i64 != 0_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(43);
        }
        43 => {
            // __asm { tzcnt   r8d, edi }
            return Some(if (l.v31 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(104);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l._r8 = (0_i64.wrapping_sub(1_i64));
            l._r8 = (((l._r8 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64));
            // _EDI = _R8;
            return Some(if (l._r8 != 0_i64) { 43 } else { 47 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (0_i64 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(52);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v39 = (l.v38.wrapping_add((l.v40.wrapping_add(16_i64))));
            l.v38 = (l.v38 as i64).wrapping_add(16_i64);
            return Some(40);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v83 = l.v32;
            l.v87 = (0_i64 as f32);
            // v88.m128i_i64[0] = v29;
            l.v43 = l.v23;
            l.v44 = 0_i64;
            l.v89 = l.v43;
            // v93[0] = v44;
            // v93[1] = v45;
            l.v92 = 0_i64;
            l.v100 = (l.v30 as i16);
            l.v101 = (l.v85 as i8);
            l.v96 = (0_i64 as i32);
            l.v97 = ((0_i64.wrapping_mul((l.v87 as i64))) as f32);
            l.v98 = (-4294967296_i64 as u64);
            l.v102 = (0_i64 as i16);
            l.v103 = (0_i64 as i8);
            l.v99 = (0_i64 as i32);
            l.v94 = (0_i64 as i128);
            l.v95 = (2_i64 as i8);
            // v104[3] = 0;
            // v104[4] = 8;
            l.v105 = (0_i64 as i128);
            l.v113 = 4726978171704967168_i64;
            l.v110 = (0_i64 as i32);
            l.v111 = (0_i64 as i32);
            l.v114 = (0_i64 as i128);
            // v104[0] = 0;
            l.v112 = (0_i64 as i32);
            l.v115 = (8_i64 as i16);
            l.v116 = (196608_i64 as i32);
            l.v106 = 4_i64;
            l.v107 = (0_i64 as i128);
            l.v108 = 4_i64;
            l.v109 = 0_i64;
            l.v142 = 0_i64;
            l.v117 = 0_i64;
            l.v118 = 1_i64;
            l.v119 = (0_i64 as i128);
            l.v120 = 8_i64;
            l.v121 = 0_i64;
            l.v144 = (0_i64 as i32);
            l.v145 = (131072_i64 as i32);
            l.v143 = (0_i64 as i128);
            l.v146 = (0_i64 as i32);
            l.v149 = (0_i64 as i16);
            l.v140 = (2_i64 as i32);
            l.v139 = (0_i64 as i32);
            l.v147 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v123 = 4_i64;
            l.v124 = (0_i64 as i128);
            l.v125 = 4_i64;
            l.v126 = (0_i64 as i128);
            l.v127 = 4_i64;
            l.v128 = (0_i64 as i128);
            l.v129 = 4_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = 8_i64;
            l.v132 = (0_i64 as i128);
            l.v133 = 8_i64;
            l.v134 = (0_i64 as i128);
            l.v135 = 8_i64;
            l.v150 = (0_i64 as i8);
            l.v148 = 0_i64;
            l.v136 = (0_i64 as i128);
            l.v137 = 8_i64;
            l.v138 = 0_i64;
            l.v141 = (2_i64 as i8);
            return Some(if (((l.a4 as i64) & -9223372036854775808_i64) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            panic!("capacity overflow");
            return Some(55);
        }
        55 => {
            l.v86 = l.v44;
            return Some(if ((l.a4 as i64) != 0_i64) { 56 } else { 60 });
        }
        56 => {
            l.v49 = 0_i64;
            return Some(if (l.v49 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            panic!("allocation failed");
            l._ret = 0_i64;
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v50 = l.v49;
            l.v51 = l.v89;
            // memcpy: memcpy(v49, src, a4);
            return Some(61);
        }
        60 => {
            l.v50 = 1_i64;
            l.v51 = l.v89;
            return Some(61);
        }
        61 => {
            // dest[0] = a4;
            // dest[1] = v50;
            // dest[2] = a4;
            // v152[0] = 0;
            // v152[1] = 8;
            // v152[2] = 0;
            // v91[0] = 0;
            // v91[2] = 0;
            // sub_10C8CC0(v104, v51, dest, v152, &v92, v91);
            // sub_10C91B0(v104, v51, 1000000.0);
            // memcpy: memcpy(dest, v104, sizeof(dest));
            l.v33 = ((((-1065810590584100411_i64.wrapping_mul(l.v31)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v54 = l.a1;
            return Some(if (0_i64 == 0_i64) { 62 } else { 63 });
        }
        62 => {
            // sub_1DB840(a1, a1 + 32);
            l.v54 = l.a1;
            return Some(63);
        }
        63 => {
            l.v34 = 0_i64;
            l.v55 = (0_i64 as u64);
            l.v56 = (((l.v33 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v59 = 0_i64;
            l.v60 = (l.v33 as i64);
            l.v61 = 0_i64;
            l.sizea = ((l.v55 as i64) as u64);
            l.v88 = ((l.v58 as i64) as i128);
            return Some(64);
        }
        64 => {
            return Some(if true { 65 } else { 85 });
        }
        65 => {
            l.v62 = ((l.v55 as i64) & l.v60);
            l.v63 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v63, v58));
            return Some(if (0_i64 != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(85);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            // HIDWORD(_R9) = HIDWORD(sizea);
            return Some(if (l.v59 != 1_i64) { 70 } else { 74 });
        }
        70 => {
            // _RCX = (unsigned int)_mm_movemask_epi8(v63);
            return Some(if (0_i64 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            l.v59 = 0_i64;
            return Some(84);
        }
        72 => {
            return Some(73);
        }
        73 => {
            // __asm { tzcnt   ecx, ecx }
            // _RCX = sizea & (v62 + _RCX);
            return Some(74);
        }
        74 => {
            return Some(if (0_i64 != 0_i64) { 75 } else { 83 });
        }
        75 => {
            l.v73 = (0_i64 as i8);
            return Some(if ((l.v73 as i64) >= 0_i64) { 76 } else { 77 });
        }
        76 => {
            // _RCX = (unsigned int)_mm_movemask_epi8(_mm_load_si128(v34));
            // __asm { tzcnt   ecx, ecx }
            l.v73 = (0_i64 as i8);
            return Some(77);
        }
        77 => {
            // v34->m128i_i8[_RCX] = v56;
            // v34[1].m128i_i8[sizea & (_RCX - 16)] = v56;
            // *(__m128i *)(v54 + 16) = _mm_sub_epi64( _mm_loadu_si128((const __m128i *)(v54 + 16)), (__m128i)_mm_shuffle_pd( (__m128d)_mm_cvtsi32_si128...
            l.v74 = (2305843009213693865_i64.wrapping_mul(0_i64));
            // *((_QWORD *)&v34[-43] - 87 * _RCX - 1) = v31;
            // memcpy: memcpy((char *)&v34[-43] - 696 * _RCX, dest, 0x2A8u);
            l.v32 = l.v83;
            // v34->m128i_i64[v74 - 1] = v83;
            return Some(if (0_i64 != 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(100);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x112e040 | source=crates/kr-ui/src/canvas.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112e040_part2(l: &mut Locals112E040, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            // sub_15EF448(v93);
            l.v32 = l.v83;
            return Some(100);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v59 = 1_i64;
            return Some(84);
        }
        84 => {
            l.v60 = (l.v61.wrapping_add((l.v62.wrapping_add(16_i64))));
            l.v61 = (l.v61 as i64).wrapping_add(16_i64);
            l.v55 = ((l.sizea as i64) as u64);
            return Some(64);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if true { 87 } else { 94 });
        }
        87 => {
            // __asm { tzcnt   r9d, r8d }
            return Some(if (l.v31 == 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(94);
        }
        89 => {
            return Some(90);
        }
        90 => {
            // _R9 = (unsigned int)(_R8D - 1);
            // LOWORD(_R9) = _R8D & (_R8D - 1);
            // _R8D = _R9;
            return Some(if (0_i64 == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(69);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(86);
        }
        94 => {
            l.v65 = 0_i64;
            // memcpy: memcpy(v152, v65 - 688, 0x2B0u);
            // memcpy: memcpy(v65 - 688, dest, 0x2A8u);
            l.v32 = l.v83;
            // *((_QWORD *)v65 - 1) = v83;
            return Some(if (0_i64 != -1_i64) { 95 } else { 96 });
        }
        95 => {
            // sub_10C9360(v152);
            l.v32 = l.v83;
            return Some(96);
        }
        96 => {
            return Some(if (0_i64 == 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(81);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v35 = ((l.sizea as i64) as u64);
            l.v37 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            panic!("runtime panic");
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if true { 106 } else { 114 });
        }
        106 => {
            l.v67 = (((l.v35 as i64) & (l.v33 as i64)) as u64);
            l.v68 = (0_i64 as i128);
            // _ECX = _mm_movemask_epi8(_mm_cmpeq_epi8(v68, v37));
            return Some(if (0_i64 != 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(114);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(if (0_i64 != 0_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(102);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v33 = ((l.i.wrapping_add(((l.v67 as i64).wrapping_add(16_i64)))) as u64);
            return Some(105);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if true { 116 } else { 123 });
        }
        116 => {
            // __asm { tzcnt   edx, ecx }
            l.v70 = (-696_i64.wrapping_mul(((l.v35 as i64) & ((l.v67 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v31 == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(123);
        }
        118 => {
            return Some(119);
        }
        119 => {
            // _RDX = (unsigned int)(_ECX - 1);
            // LOWORD(_RDX) = _ECX & (_ECX - 1);
            // _ECX = _RDX;
            return Some(if (0_i64 == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x112e040 | source=crates/kr-ui/src/canvas.rs:? | blocks=120..125
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112e040_part3(l: &mut Locals112E040, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(110);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(115);
        }
        123 => {
            l.v71 = 0_i64;
            // *((_QWORD *)v71 - 1) = v32;
            l._ret = (l.v71.wrapping_sub(688_i64));
            return None;
        }
        124 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x112e040 | size=2544B | source=crates/kr-ui/src/canvas.rs:?
// attributed_module=kr_ui::canvas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/canvas.rs:931 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_112e040(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut _r8: i64, mut a6: i64, mut a7: i64, mut a8: i8, mut a9: i64) -> i64 {
    let mut l = Locals112E040 {
        _r8,
        a1,
        a2,
        a3,
        a4,
        a6,
        a7,
        a8,
        a9,
        dest: 0_i64,
        i: 0_i64,
        sizea: 0_u64,
        src: 0_i64,
        v100: 0_i16,
        v101: 0_i8,
        v102: 0_i16,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_i32,
        v112: 0_i32,
        v113: 0_i64,
        v114: 0_i128,
        v115: 0_i16,
        v116: 0_i32,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_i64,
        v126: 0_i128,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i8,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0_i32,
        v145: 0_i32,
        v146: 0_i32,
        v147: 0_i128,
        v148: 0_i64,
        v149: 0_i16,
        v15: 0_u64,
        v150: 0_i8,
        v152: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u128,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v65: 0_i64,
        v67: 0_u64,
        v68: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v73: 0_i8,
        v74: 0_i64,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_i32,
        v78: 0_i32,
        v79: 0_i32,
        v80: 0_i32,
        v83: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0.0_f32,
        v88: 0_i128,
        v89: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_i8,
        v96: 0_i32,
        v97: 0.0_f32,
        v98: 0_u64,
        v99: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_112e040_part0(&mut l, _pc),
            1 => sub_112e040_part1(&mut l, _pc),
            2 => sub_112e040_part2(&mut l, _pc),
            3 => sub_112e040_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=1002 | chunks=26
#[allow(dead_code)]
struct Locals112EA30 {
    _r8: i64,
    a1: i64,
    a10: f64,
    a11: i128,
    a12: i128,
    a13: i64,
    a14: u8,
    a15: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a6: u64,
    a7: i128,
    a8: f64,
    a9: f64,
    i: i64,
    j: i64,
    k: i64,
    m: i64,
    ptr: i64,
    si128: i128,
    size: i64,
    v100: i64,
    v101: i64,
    v102: u32,
    v103: f64,
    v104: f64,
    v105: f64,
    v106: i128,
    v107: f64,
    v108: f64,
    v109: f64,
    v110: f64,
    v111: i32,
    v112: i8,
    v113: u32,
    v114: i32,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: f64,
    v129: f64,
    v130: f64,
    v131: f64,
    v132: i64,
    v133: i128,
    v134: i128,
    v135: f64,
    v136: i64,
    v137: i128,
    v138: i64,
    v139: i64,
    v140: i64,
    v142: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v150: i32,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: f32,
    v158: f32,
    v159: i64,
    v160: f32,
    v161: i64,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: i32,
    v17: i64,
    v170: i64,
    v171: i32,
    v172: u64,
    v173: i64,
    v174: i128,
    v175: i128,
    v176: f32,
    v177: i64,
    v178: i64,
    v179: i128,
    v18: f32,
    v181: i128,
    v182: i128,
    v183: i64,
    v184: u64,
    v186: i64,
    v187: i128,
    v188: i128,
    v189: i64,
    v19: i128,
    v190: i128,
    v191: i64,
    v192: i128,
    v193: i128,
    v194: u64,
    v195: i64,
    v196: i128,
    v197: u32,
    v198: i64,
    v199: u64,
    v20: f64,
    v200: u64,
    v201: i128,
    v202: i128,
    v203: u64,
    v204: i128,
    v205: i128,
    v206: i128,
    v207: i128,
    v208: i128,
    v209: i32,
    v21: f64,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: f32,
    v214: i32,
    v215: i128,
    v216: i8,
    v217: i32,
    v218: f32,
    v219: i32,
    v22: i128,
    v220: i32,
    v221: i32,
    v222: f32,
    v223: i32,
    v224: i32,
    v225: i32,
    v226: f32,
    v227: i32,
    v228: i32,
    v229: i32,
    v23: i8,
    v230: i32,
    v231: i32,
    v232: i16,
    v233: u64,
    v234: i64,
    v235: i64,
    v236: i128,
    v237: i128,
    v238: i64,
    v239: u64,
    v24: i64,
    v240: i128,
    v241: i64,
    v242: i64,
    v243: i64,
    v245: i128,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: f32,
    v251: i64,
    v252: f32,
    v253: i64,
    v254: u64,
    v255: u64,
    v256: i64,
    v257: i128,
    v258: i128,
    v259: i64,
    v26: u64,
    v262: i8,
    v264: i64,
    v265: u64,
    v266: i128,
    v267: i128,
    v269: u64,
    v27: i64,
    v271: u64,
    v272: i128,
    v273: i64,
    v274: u64,
    v275: u64,
    v276: u64,
    v277: u32,
    v278: i128,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: u32,
    v282: i128,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: u32,
    v288: bool,
    v289: i64,
    v29: u64,
    v290: u32,
    v291: i64,
    v292: i64,
    v293: u64,
    v294: u64,
    v295: i128,
    v296: i64,
    v299: i8,
    v30: u128,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i128,
    v306: i64,
    v308: i64,
    v309: u64,
    v31: i64,
    v310: u64,
    v311: i128,
    v312: i128,
    v313: i128,
    v314: i128,
    v315: f32,
    v316: u32,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i128,
    v323: i128,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i32,
    v328: i128,
    v329: u64,
    v33: u128,
    v330: u64,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i128,
    v338: i128,
    v34: u128,
    v340: i128,
    v341: i64,
    v342: i128,
    v343: i32,
    v344: u64,
    v347: i8,
    v348: i64,
    v35: i64,
    v351: u64,
    v352: i128,
    v353: i128,
    v354: i64,
    v355: i64,
    v356: i64,
    v358: i8,
    v359: i64,
    v36: u64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: u64,
    v366: i128,
    v367: u64,
    v368: i128,
    v369: i64,
    v37: u64,
    v370: bool,
    v371: u64,
    v372: i128,
    v373: i64,
    v374: i128,
    v375: i64,
    v376: i64,
    v377: u32,
    v378: i64,
    v379: u64,
    v38: i64,
    v380: u64,
    v381: i128,
    v382: i128,
    v383: i128,
    v384: i128,
    v385: i128,
    v386: i128,
    v387: i128,
    v388: i64,
    v389: i64,
    v39: u64,
    v390: i128,
    v391: i128,
    v392: u64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i128,
    v397: i128,
    v398: i64,
    v399: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: u64,
    v405: u64,
    v406: i128,
    v407: i128,
    v408: i128,
    v409: i128,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: u64,
    v413: u64,
    v414: i64,
    v415: u64,
    v416: u64,
    v417: u64,
    v418: i32,
    v419: u64,
    v42: u64,
    v420: u64,
    v421: u64,
    v422: i128,
    v423: i128,
    v425: u64,
    v426: i128,
    v429: u64,
    v430: i128,
    v431: i128,
    v432: i128,
    v434: u64,
    v435: i128,
    v437: i64,
    v438: u64,
    v439: i64,
    v44: i64,
    v440: i128,
    v441: i128,
    v442: i128,
    v443: i64,
    v444: i64,
    v445: u64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i128,
    v450: i64,
    v451: i128,
    v452: i64,
    v453: i128,
    v454: i64,
    v455: u64,
    v456: u64,
    v457: i128,
    v458: u64,
    v459: u64,
    v46: i128,
    v460: i128,
    v461: i128,
    v462: i128,
    v463: i128,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i128,
    v470: i64,
    v471: i128,
    v472: u64,
    v473: u64,
    v474: i128,
    v475: i128,
    v476: i128,
    v477: i128,
    v478: i64,
    v479: i64,
    v48: u64,
    v480: i64,
    v481: i64,
    v482: i128,
    v483: i64,
    v484: i128,
    v485: u64,
    v486: u64,
    v487: i128,
    v488: i128,
    v489: i128,
    v49: i128,
    v490: i128,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i128,
    v496: i64,
    v497: i128,
    v498: u64,
    v499: u64,
    v50: u64,
    v500: i128,
    v501: i128,
    v502: i128,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i32,
    v51: u64,
    v510: i32,
    v511: i32,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i16,
    v516: i64,
    v517: u64,
    v518: u64,
    v519: u64,
    v520: u64,
    v521: i64,
    v522: i64,
    v523: u64,
    v524: u64,
    v525: u64,
    v526: i64,
    v527: i64,
    v528: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v533: i128,
    v534: i128,
    v535: i128,
    v536: i128,
    v537: i64,
    v538: i128,
    v539: i64,
    v54: i128,
    v540: i64,
    v541: u32,
    v542: u64,
    v543: i128,
    v544: i64,
    v545: i128,
    v546: i128,
    v547: i128,
    v548: i128,
    v550: i128,
    v551: i128,
    v552: i128,
    v553: f64,
    v554: f64,
    v555: i128,
    v556: i64,
    v557: i128,
    v558: i128,
    v559: i64,
    v56: u64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i128,
    v564: i64,
    v565: i64,
    v566: i128,
    v567: i64,
    v568: i128,
    v569: i64,
    v57: i128,
    v570: i16,
    v571: i64,
    v572: i64,
    v573: i128,
    v574: i128,
    v575: u64,
    v576: i16,
    v577: i128,
    v578: i128,
    v579: i128,
    v58: i64,
    v580: i128,
    v581: i128,
    v583: i128,
    v584: i64,
    v585: i128,
    v586: i128,
    v587: i64,
    v588: i16,
    v589: i8,
    v59: bool,
    v590: i8,
    v591: i128,
    v592: i128,
    v593: i64,
    v594: i32,
    v595: i8,
    v596: i16,
    v597: i8,
    v598: u64,
    v60: i64,
    v600: i128,
    v601: i128,
    v602: i128,
    v603: i128,
    v604: i64,
    v605: i128,
    v606: i128,
    v607: i64,
    v608: i128,
    v609: i128,
    v61: i64,
    v610: i64,
    v611: i64,
    v612: i32,
    v614: i128,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i64,
    v619: i128,
    v62: i64,
    v620: i64,
    v621: i128,
    v622: i64,
    v623: i128,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i128,
    v630: u64,
    v631: i128,
    v632: i128,
    v633: i64,
    v634: i32,
    v635: i128,
    v636: i64,
    v637: i128,
    v638: i32,
    v639: i128,
    v64: u64,
    v640: i64,
    v641: u64,
    v642: i64,
    v643: i128,
    v644: i64,
    v645: f32,
    v646: i32,
    v647: i16,
    v648: i64,
    v65: i128,
    v650: i32,
    v651: i32,
    v652: i32,
    v653: f32,
    v654: i8,
    v655: i128,
    v66: u64,
    v67: u64,
    v68: i64,
    v69: i64,
    v71: i128,
    v72: i8,
    v73: i128,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i8,
    v79: i128,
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
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part0(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // _BOOL8 v549;
            // __m512i v599;
            // void (__fastcall **v649)(_QWORD *);
            // v563.m128_u64[0] = a6;
            // v561[0] = a4;
            l.v562 = l.a2;
            // v569[0] = a1;
            l.v17 = 1095216660480_i64;
            l.v18 = (0_i64 as f32);
            // v19.m128_u64[0] = *(unsigned int *)(_R8 + 8);
            // v592.m128_u64[0] = _R8;
            // *(_QWORD *)&v20 = *(unsigned int *)(_R8 + 12);
            // v19.m128_f32[0] = v19.m128_f32[0] * v19.m128_f32[0];
            // *(float *)&v20 = (float)(*(float *)&v20 * *(float *)&v20) + v19.m128_f32[0];
            // a12.m128_f32[0] = (float)(fsqrt(*(float *)&v20) + v18) * 0.5;
            l.v21 = ((((l.v21 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as f64);
            // *(float *)&v21 = fmaxf(a12.m128_f32[0], 0.001);
            l.v22 = (1048576000_i64 as i128);
            return Some(if ((l.a13 & 1095216660480_i64) != 1095216660480_i64) { 1 } else { 6 });
        }
        1 => {
            // a12.m128_f32[0] = a12.m128_f32[0] * *(float *)&a13;
            // *(_QWORD *)&v20 = 1065353216;
            l.a11 = (0_i64 as i128);
            l.v23 = (0_i64 as i8);
            l.v19 = (1065353216_i64 as i128);
            // v19.m128_f32[0] = 1.0 / *(float *)&v21;
            return Some(if (((l.v23 as i64) & 1_i64) == 0_i64) { 2 } else { 3 });
        }
        2 => {
            // a12.m128_u64[0] = 1065353216;
            return Some(3);
        }
        3 => {
            l.v24 = 0_i64;
            return Some(if (((l.v23 as i64) & 1_i64) == 0_i64) { 4 } else { 5 });
        }
        4 => {
            l.v24 = l.a13;
            return Some(5);
        }
        5 => {
            // a7.m128_f32[0] = a7.m128_f32[0] * a12.m128_f32[0];
            l.v17 = ((l.a13 & 281470681743360_i64) | l.v24);
            return Some(6);
        }
        6 => {
            // v565[0] = (void *)v17;
            // *(float *)v22.m128i_i32 = fmaxf(0.25 / *(float *)&v21, 0.0099999998);
            l.v25 = (28_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 != 0_i64) { 7 } else { 24 });
        }
        7 => {
            l._r8 = 2611923443488327891_i64;
            l.a6 = (1452335207727870361_i64 as u64);
            l.v26 = (0_i64 as u64);
            // _R13 = 0xA4093822299F31D0LL;
            l.a2 = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(match 0_i64 {
                0_i64 => 10, /* unrecovered variant at 0x112ea30 */
                1_i64 => 12, /* unrecovered variant at 0x112ea30 */
                2_i64 => 15, /* unrecovered variant at 0x112ea30 */
                3_i64 => 17, /* unrecovered variant at 0x112ea30 */
                4_i64 => 20, /* unrecovered variant at 0x112ea30 */
                _ => 22, /* unrecovered default arm at 0x112ea30 */
            });
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v27 = 0_i64;
            l.v28 = 0_i64;
            l.v29 = ((-1065810590584100411_i64.wrapping_mul((l.v26 as i64))) as u64);
            return Some(13);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v27 = 0_i64;
            l.v28 = 0_i64;
            l.v29 = (((-1065810590584100411_i64.wrapping_mul((l.v26 as i64))).wrapping_sub(1065810590584100411_i64)) as u64);
            return Some(13);
        }
        13 => {
            l.v26 = ((-1065810590584100411_i64.wrapping_mul((l.v28.wrapping_sub((1065810590584100411_i64.wrapping_mul((l.v27.wrapping_add((l.v29 as i64))))))))) as u64);
            return Some(22);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v30 = (((0_i64 ^ 2611923443488327891_i64).wrapping_mul((0_i64 ^ 1376283091369227076_i64))) as u128);
            l.v31 = ((1452335207727870361_i64.wrapping_mul((l.v26 as i64))).wrapping_sub(1358571946880660922_i64));
            l.v32 = ((l.v30 as i64) ^ (0_i64 ^ 16_i64));
            return Some(18);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v33 = (((0_i64 ^ 2611923443488327891_i64).wrapping_mul((0_i64 ^ -6626703657320631856_i64))) as u128);
            l.v34 = (((0_i64 ^ 1376283091369227076_i64).wrapping_mul((0_i64 ^ (0_i64 ^ (l.v33 as i64))))) as u128);
            l.v31 = ((1452335207727870361_i64.wrapping_mul((l.v26 as i64))).wrapping_sub(2037857920320991383_i64));
            l.v32 = ((l.v34 as i64) ^ (0_i64 ^ 24_i64));
            return Some(18);
        }
        18 => {
            l.v26 = ((-1065810590584100411_i64.wrapping_mul((l.v31.wrapping_add(l.v32)))) as u64);
            return Some(22);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v26 = (((-1065810590584100411_i64.wrapping_mul((l.v26 as i64))).wrapping_sub(4263242362336401644_i64)) as u64);
            return Some(22);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.a2 = (l.a2 as i64).wrapping_add(28_i64);
            return Some(if (l.v25 != l.a2) { 8 } else { 23 });
        }
        23 => {
            return Some(25);
        }
        24 => {
            l.v26 = (0_i64 as u64);
            return Some(25);
        }
        25 => {
            l.v35 = 0_i64;
            l.v36 = ((0_i64.wrapping_shr((32_i64 as u32))) as u64);
            l.v37 = ((-1065810590584100411_i64.wrapping_mul((0_i64.wrapping_add(((1452335207727870361_i64.wrapping_mul((l.v26 as i64))).wrapping_add(((1452335207727870361_i64.wrapping_mul(0_i64)).wrapping_add((-1065810590584100411_i64.wrapping_mul((l.a14 as i64))))))))))) as u64);
            l.v38 = 1095216660480_i64;
            return Some(if ((0_i64 & 1095216660480_i64) != 1095216660480_i64) { 26 } else { 27 });
        }
        26 => {
            l.v38 = ((((0_i64 as u64) >> 32) & 0xFF) as i64);
            l.v35 = (0_i64 & 0xFFFF_FFFF_i64);
            l.v37 = ((-1065810590584100411_i64.wrapping_mul(((0_i64.wrapping_shr((40_i64 as u32))).wrapping_sub((1065810590584100411_i64.wrapping_mul((((((0_i64 as u64) >> 32) & 0xFF) as i64).wrapping_sub((1065810590584100411_i64.wrapping_mul(((0_i64 & 0xFFFF_FFFF_i64).wrapping_add((l.v37 as i64))))))))))))) as u64);
            return Some(27);
        }
        27 => {
            l.v39 = ((0_i64.wrapping_sub(1488_i64)) as u64);
            l.v40 = (l.v39 as i64);
            l.v566 = ((l.a7 as i64) as i128);
            return Some(if (0_i64 != 1_i64) { 28 } else { 32 });
        }
        28 => {
            // v583.m128_i32[0] = v22.m128i_i32[0];
            l.v527 = 0_i64;
            l.v36 = ((0_i64.wrapping_shr((32_i64 as u32))) as u64);
            // v22.m128i_i64[0] = v583.m128_u32[0];
            l.v40 = l.v527;
            return Some(if (l.v527 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            // sub_225610(&stru_324EFB8, a2);
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (0_i64 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            // sub_1726D0( &stru_31F2400, a2, v35, v38, _R8, a6, *(double *)a7.m128_u64, v21, v20, *(double *)v19.m128_u64, *(double *)a11.m128_u64, *(d...
            return Some(34);
        }
        34 => {
            l.v41 = (((l.v37 as i64) as u64).rotate_left(26_i64 as u32) as i64);
            // *v40 = -1;
            return Some(if (0_i64 != 0_i64) { 35 } else { 55 });
        }
        35 => {
            l.v42 = ((((-1065810590584100411_i64.wrapping_mul(l.v41)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            // _RCX = v42 >> 57;
            l.v35 = 0_i64;
            l.v44 = 0_i64;
            l.v45 = (0_i64 as i128);
            l.v46 = (0_i64 as i128);
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 45 });
        }
        37 => {
            l.v48 = ((l.v44 & (l.v42 as i64)) as u64);
            l.v49 = (0_i64 as i128);
            l.v19 = (0_i64 as i128);
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(45);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part1(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            // _RCX = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v49, (__m128i)-1LL));
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(56);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v42 = ((l.i.wrapping_add(((l.v48 as i64).wrapping_add(16_i64)))) as u64);
            return Some(36);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if true { 47 } else { 54 });
        }
        47 => {
            // __asm { tzcnt   ecx, r8d }
            l.v50 = ((l.v35.wrapping_sub((16_i64.wrapping_mul((l.v44 & ((l.v48 as i64).wrapping_add(0_i64))))))) as u64);
            return Some(if (l.v41 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(77);
        }
        49 => {
            return Some(50);
        }
        50 => {
            // _RCX = (unsigned int)(_R8 - 1);
            // LOWORD(_RCX) = _R8 & (_R8 - 1);
            l._r8 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(41);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(46);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if (0_i64 != 0_i64) { 57 } else { 85 });
        }
        57 => {
            l.v51 = ((((-1065810590584100411_i64.wrapping_mul(l.v41)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            // _RCX = v51 >> 57;
            l.v35 = 0_i64;
            l.v53 = 0_i64;
            l.v54 = (0_i64 as i128);
            l.v46 = (0_i64 as i128);
            return Some(58);
        }
        58 => {
            return Some(if true { 59 } else { 67 });
        }
        59 => {
            l.v56 = ((l.v53 & (l.v51 as i64)) as u64);
            l.v57 = (0_i64 as i128);
            l.v19 = (0_i64 as i128);
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(67);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            // _RCX = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v57, (__m128i)-1LL));
            return Some(if (0_i64 != 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(86);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v51 = ((l.j.wrapping_add(((l.v56 as i64).wrapping_add(16_i64)))) as u64);
            return Some(58);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if true { 69 } else { 76 });
        }
        69 => {
            // __asm { tzcnt   ecx, r8d }
            l.v50 = ((l.v35.wrapping_sub((16_i64.wrapping_mul((l.v53 & ((l.v56 as i64).wrapping_add(0_i64))))))) as u64);
            return Some(if (l.v41 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(76);
        }
        71 => {
            return Some(72);
        }
        72 => {
            // _RCX = (unsigned int)(_R8 - 1);
            // LOWORD(_RCX) = _R8 & (_R8 - 1);
            l._r8 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(63);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(68);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v58 = 0_i64;
            l.v59 = (0_i64 != 0_i64);
            return Some(if (((l.v59 as i64) != 0_i64) || (0_i64 == (0_i64.wrapping_neg()))) { 78 } else { 79 });
        }
        78 => {
            panic!("BUG()");
            return Some(79);
        }
        79 => {
            l.v564 = l.v61;
            l.v62 = 0_i64;
            return Some(if (l.v62 != 0_i64) { 80 } else { 83 });
        }
        _ => None,
    }
}

// split-helper 3/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part2(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            // sub_113BCD0(v62);
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            // ++*v40;
            return Some(318);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            // *v40 = 0;
            // ptr[0] = nullptr;
            // ptr[1] = &byte_4;
            // v65.m128_u64[0] = 0;
            l.v614 = (0_i64 as i128);
            // *(_QWORD *)v615 = 1;
            // *(_OWORD *)&v615[4] = 0;
            // v578.m128i_i64[0] = v39;
            // v583.m128_i32[0] = v22.m128i_i32[0];
            // v574.m128_u64[0] = v36;
            return Some(if (0_i64 == 0_i64) { 87 } else { 92 });
        }
        87 => {
            l.v97 = 0_i64;
            l.v39 = (0_i64 as u64);
            // _R13 = *(_QWORD *)v615;
            // v568.m128_u64[0] = 0;
            // v567[0] = nullptr;
            return Some(if (0_i64 == 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(183);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(173);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v66 = (((l.a3 as i64).wrapping_add(l.v25)) as u64);
            l.v67 = (0_i64 as u64);
            l.v68 = 0_i64;
            l.v69 = l.ptr;
            l.si128 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i8);
            return Some(93);
        }
        93 => {
            l.v75 = (l.a3 as i64);
            l.a3 = ((l.a3 as i64).wrapping_add(28_i64) as u64);
            l.v74 = (0_i64 as u64);
            return Some(match 0_i64 {
                0_i64 => 95, /* unrecovered variant at 0x112ea30 */
                1_i64 => 96, /* unrecovered variant at 0x112ea30 */
                2_i64 => 117, /* unrecovered variant at 0x112ea30 */
                3_i64 => 129, /* unrecovered variant at 0x112ea30 */
                4_i64 => 143, /* unrecovered variant at 0x112ea30 */
                _ => 154, /* unrecovered default arm at 0x112ea30 */
            });
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v65 = (0_i64 as i128);
            l.v35 = (2_i64.wrapping_mul(0_i64));
            return Some(if (l.v35 <= 4278190079_i64) { 97 } else { 115 });
        }
        97 => {
            l.v19 = (0_i64 as i128);
            return Some(if ((2_i64.wrapping_mul(0_i64)) < 4278190080_i64) { 98 } else { 114 });
        }
        98 => {
            return Some(if ((l.v74 as i64) != 0_i64) { 99 } else { 105 });
        }
        99 => {
            return Some(if (((l.v72 as i64) & 1_i64) != 0_i64) { 100 } else { 104 });
        }
        100 => {
            l.v76 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 101 } else { 102 });
        }
        101 => {
            l.v94 = l.v69;
            // LODWORD(v561[0]) = _mm_cvtsi128_si32((__m128i)v65);
            // LODWORD(v567[0]) = _mm_cvtsi128_si32((__m128i)v19);
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            l.v19 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v94;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v67 = (0_i64 as u64);
            return Some(102);
        }
        102 => {
            l.v77 = 0_i64;
            // *((_DWORD *)ptr[1] + 2 * v76) = _mm_cvtsi128_si32((__m128i)v65);
            // v77[2 * v76 + 1] = _mm_cvtsi128_si32((__m128i)v19);
            // v614.m128i_i64[0] = v76 + 1;
            l.v72 = (1_i64 as i8);
            l.v78 = (0_i64 as i8);
            return Some(147);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(110);
        }
        105 => {
            return Some(if (((l.v72 as i64) & 1_i64) != 0_i64) { 106 } else { 109 });
        }
        106 => {
            return Some(if ((l.v67 as i64) == 0_i64) { 107 } else { 108 });
        }
        107 => {
            // v568.m128_u64[0] = v67;
            l.v95 = ((l.v36 as i64) as u64);
            l.v96 = l.v68;
            // LODWORD(v561[0]) = _mm_cvtsi128_si32((__m128i)v65);
            // LODWORD(v567[0]) = _mm_cvtsi128_si32((__m128i)v19);
            // sub_1E5F30( v68, v67, v35, v74, _R8, v69, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64);
            l.v19 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.ptr;
            l.v68 = l.v96;
            l.v36 = ((l.v95 as i64) as u64);
            l.v67 = (0_i64 as u64);
            return Some(108);
        }
        108 => {
            // *(_BYTE *)(*(_QWORD *)v615 + v67++) = 5;
            // *(_QWORD *)&v615[4] = v67;
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v85 = 0_i64;
            // *(_DWORD *)&v615[8] = _mm_cvtsi128_si32((__m128i)v65);
            // *(_DWORD *)&v615[10] = _mm_cvtsi128_si32((__m128i)v19);
            return Some(if (0_i64 == 0_i64) { 111 } else { 112 });
        }
        111 => {
            l.v87 = l.v69;
            // LODWORD(v561[0]) = _mm_cvtsi128_si32((__m128i)v65);
            // LODWORD(v567[0]) = _mm_cvtsi128_si32((__m128i)v19);
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            l.v19 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v87;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v67 = (0_i64 as u64);
            return Some(112);
        }
        112 => {
            l.v86 = 0_i64;
            // *((_DWORD *)ptr[1] + 2 * v85) = _mm_cvtsi128_si32((__m128i)v65);
            // v86[2 * v85 + 1] = _mm_cvtsi128_si32((__m128i)v19);
            // v614.m128i_i64[0] = v85 + 1;
            l.v72 = (1_i64 as i8);
            l.v78 = (3_i64 as i8);
            return Some(147);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(154);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v73 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v74 = (0_i64 as u64);
            return Some(if ((l.v74 as i64) == 0_i64) { 118 } else { 127 });
        }
        118 => {
            return Some(if (((l.v72 as i64) & 1_i64) == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(151);
        }
        _ => None,
    }
}

// split-helper 4/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part3(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v19 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v83 = 0_i64;
            l.v84 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 122 } else { 123 });
        }
        122 => {
            l.v89 = l.v69;
            // *(__m128 *)v561 = v65;
            l.v568 = ((l.v19 as i64) as i128);
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            l.v19 = ((l.v568 as i64) as i128);
            l.v65 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v89;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v83 = 0_i64;
            return Some(123);
        }
        123 => {
            l.v74 = (0_i64 as u64);
            // _mm_storel_ps((double *)ptr[1] + v84, v19);
            l.v35 = (l.v84.wrapping_add(1_i64));
            // v614.m128i_i64[0] = v84 + 1;
            return Some(if ((l.v84.wrapping_add(1_i64)) == l.v83) { 124 } else { 125 });
        }
        124 => {
            l.v90 = l.v69;
            // *(__m128 *)v561 = v65;
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            // v65.m128_u64[0] = _mm_load_si128((const __m128i *)v561).m128i_u64[0];
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v90;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v74 = (0_i64 as u64);
            return Some(125);
        }
        125 => {
            // *(_QWORD *)(v74 + 8 * v84 + 8) = v65.m128_u64[0];
            // v614.m128i_i64[0] = v84 + 2;
            l.v67 = (0_i64 as u64);
            l.v78 = (1_i64 as i8);
            l.v72 = (1_i64 as i8);
            return Some(147);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(154);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v19 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            l.v74 = ((2_i64.wrapping_mul(0_i64)) as u64);
            l.v74 = ((((l.v74 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as u64);
            l.v35 = (2_i64.wrapping_mul(0_i64));
            l.v35 = (((l.v35 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            l.v65 = (0_i64 as i128);
            l._r8 = 0_i64;
            return Some(if ((l._r8 == 0_i64) && (((l.v74 as i64) == 0_i64) && (l.v35 == 0_i64))) { 130 } else { 141 });
        }
        130 => {
            return Some(if (((l.v72 as i64) & 1_i64) == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(151);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.a11 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v80 = 0_i64;
            l.v81 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 134 } else { 135 });
        }
        134 => {
            l.v91 = l.v69;
            // *(__m128 *)v561 = v19;
            l.v568 = ((l.v65 as i64) as i128);
            // *(__m128 *)v567 = a11;
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            l.a11 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v19 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v91;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v80 = 0_i64;
            return Some(135);
        }
        135 => {
            l.v74 = (0_i64 as u64);
            // _mm_storel_ps((double *)ptr[1] + v81, a11);
            // v614.m128i_i64[0] = v81 + 1;
            return Some(if ((l.v81.wrapping_add(1_i64)) == l.v80) { 136 } else { 137 });
        }
        136 => {
            l.v92 = l.v69;
            // *(__m128 *)v561 = v19;
            l.v568 = ((l.v65 as i64) as i128);
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            // v65.m128_u64[0] = _mm_load_si128((const __m128i *)&v568).m128i_u64[0];
            l.v19 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v92;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v80 = 0_i64;
            l.v74 = (0_i64 as u64);
            return Some(137);
        }
        137 => {
            // *(_QWORD *)(v74 + 8 * v81 + 8) = v65.m128_u64[0];
            l.v35 = (l.v81.wrapping_add(2_i64));
            // v614.m128i_i64[0] = v81 + 2;
            return Some(if ((l.v81.wrapping_add(2_i64)) == l.v80) { 138 } else { 139 });
        }
        138 => {
            l.v93 = l.v69;
            // *(__m128 *)v561 = v19;
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            // v19.m128_u64[0] = (unsigned __int64)v561[0];
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v93;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v74 = (0_i64 as u64);
            return Some(139);
        }
        139 => {
            // *(_QWORD *)(v74 + 8 * v81 + 16) = v19.m128_u64[0];
            // v614.m128i_i64[0] = v81 + 3;
            l.v67 = (0_i64 as u64);
            l.v72 = (1_i64 as i8);
            l.v78 = (2_i64 as i8);
            return Some(147);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(154);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if (((l.v72 as i64) & 1_i64) != 0_i64) { 144 } else { 150 });
        }
        144 => {
            l.v65 = (0_i64 as i128);
            l.v82 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 145 } else { 146 });
        }
        145 => {
            l.v88 = l.v69;
            // *(__m128 *)v561 = v65;
            // sub_1E5D80( v69, v67, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64, *(double *)v19.m128_u64, *(double *)...
            // v65.m128_u64[0] = _mm_load_si128((const __m128i *)v561).m128i_u64[0];
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.v88;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v67 = (0_i64 as u64);
            return Some(146);
        }
        146 => {
            // *((_QWORD *)ptr[1] + v82) = v65.m128_u64[0];
            // v614.m128i_i64[0] = v82 + 1;
            l.v78 = (4_i64 as i8);
            l.v72 = (0_i64 as i8);
            return Some(147);
        }
        147 => {
            return Some(if ((l.v67 as i64) == 0_i64) { 148 } else { 149 });
        }
        148 => {
            // v568.m128_u64[0] = v67;
            // sub_1E5F30( v68, v67, v35, v74, _R8, v69, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64);
            l.v71 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            l.v69 = l.ptr;
            l.v68 = 0_i64;
            l.v36 = (0_i64 as u64);
            l.v67 = (0_i64 as u64);
            return Some(149);
        }
        149 => {
            // *(_BYTE *)(*(_QWORD *)v615 + v67++) = v78;
            // *(_QWORD *)&v615[4] = v67;
            return Some(152);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v72 = (0_i64 as i8);
            return Some(152);
        }
        152 => {
            return Some(154);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(if ((l.a3 as i64) != (l.v66 as i64)) { 93 } else { 155 });
        }
        155 => {
            return Some(if (((l.v72 as i64) & 1_i64) != 0_i64) { 156 } else { 159 });
        }
        156 => {
            return Some(if ((l.v67 as i64) == 0_i64) { 157 } else { 158 });
        }
        157 => {
            l.v40 = (l.v67 as i64);
            // sub_1E5F30( &v614.m128i_u64[1], v67, v35, v74, _R8, v69, *(double *)v65.m128_u64, *(double *)si128.m128i_i64, *(double *)v71.m128i_i64);
            l.v67 = (l.v40 as u64);
            return Some(158);
        }
        158 => {
            // *(_BYTE *)(*(_QWORD *)v615 + v67++) = 5;
            return Some(159);
        }
        159 => {
            l.v97 = 0_i64;
            l.v39 = (0_i64 as u64);
            // _R13 = *(_QWORD *)v615;
            // v567[0] = (void *)v614.m128i_i64[0];
            return Some(if (0_i64 > 0_i64) { 160 } else { 179 });
        }
        _ => None,
    }
}

// split-helper 5/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part4(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.a3 = ((l.v67 as i64) as u64);
            return Some(if (0_i64 == 0_i64) { 161 } else { 175 });
        }
        161 => {
            // free(ptr[1]);
            l.v97 = 0_i64;
            l.v67 = ((l.a3 as i64) as u64);
            // v568.m128_u64[0] = a3;
            return Some(if ((l.v39 as i64) <= (l.a3 as i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(183);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if ((l.v67 as i64) != 0_i64) { 166 } else { 172 });
        }
        166 => {
            l.v98 = 0_i64;
            return Some(if (l.v98 != 0_i64) { 167 } else { 169 });
        }
        167 => {
            // _R13 = (__int64)v98;
            return Some(183);
        }
        168 => {
            return Some(169);
        }
        169 => {
            panic!("allocation failed");
            return Some(170);
        }
        170 => {
            panic!("allocation failed");
            return Some(171);
        }
        171 => {
            panic!("index out of bounds");
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            // free((void *)_R13);
            // _R13 = 1;
            return Some(183);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v40 = (8_i64.wrapping_mul(0_i64));
            l.v97 = 0_i64;
            l.v67 = ((l.a3 as i64) as u64);
            return Some(if (l.v97 == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(170);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            // v568.m128_u64[0] = v67;
            return Some(if ((l.v39 as i64) > (l.v67 as i64)) { 180 } else { 182 });
        }
        180 => {
            return Some(165);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v99 = 0_i64;
            return Some(if ((l.v99 == 0_i64) || (0_i64 == 0_i64)) { 184 } else { 188 });
        }
        184 => {
            panic!("allocation failed");
            return Some(185);
        }
        185 => {
            panic!("allocation failed");
            return Some(186);
        }
        186 => {
            panic!("allocation failed");
            return Some(718);
        }
        187 => {
            return Some(188);
        }
        188 => {
            // *(_QWORD *)&v601 = 512;
            // *((_QWORD *)&v601 + 1) = v100;
            // *(_QWORD *)&v602 = 0;
            // *((_QWORD *)&v602 + 1) = 1024;
            l.v603 = (l.v101 as i128);
            l.v571 = 0_i64;
            // v593[0] = v97;
            return Some(if (0_i64 == -1_i64) { 189 } else { 256 });
        }
        189 => {
            l.v630 = (-36028797027352577_i64 as u64);
            l.v631 = (0_i64 as i128);
            // ptr[0] = nullptr;
            // ptr[1] = &byte_4;
            l.v614 = (0_i64 as i128);
            // *(_QWORD *)v615 = 4;
            // *(_OWORD *)&v615[4] = 0;
            l.v616 = 0_i64;
            // *(_OWORD *)v617 = 0;
            // *(_QWORD *)&v617[16] = 8;
            // *(_OWORD *)&v617[24] = 0;
            l.v618 = 0_i64;
            l.v619 = (0_i64 as i128);
            l.v620 = 0_i64;
            l.v621 = (0_i64 as i128);
            l.v622 = 0_i64;
            l.v623 = (0_i64 as i128);
            l.v624 = 0_i64;
            l.v625 = 0_i64;
            l.v626 = 4294967295_i64;
            // *(_QWORD *)&v628[4] = 0;
            // memset: memset(v627, 0, 19);
            // *(_QWORD *)&v628[12] = 4;
            // *(_QWORD *)&v628[28] = 0;
            // *(_QWORD *)&v628[36] = 4;
            // *(_QWORD *)&v628[52] = 0;
            // *(_QWORD *)&v628[60] = 16;
            l.v594 = (0_i64 as i32);
            l.v595 = (((l.a14 as i64) ^ 1_i64) as i8);
            l.v596 = (257_i64 as i16);
            l.v597 = (0_i64 as i8);
            l.v610 = 0_i64;
            l.v611 = 0_i64;
            l.v612 = (0_i64 as i32);
            // memset: memset(&v584[32], 0, 24);
            // v604[0] = *(__m128i *)&v628[4];
            // *(__m128i *)((char *)&v604[1] + 8) = *(__m128i *)&v628[28];
            // v604[3] = *(__m128i *)&v628[52];
            // v604[4].m128i_i64[0] = 0;
            // *(_QWORD *)&v628[4] = 0;
            // *(_QWORD *)&v628[12] = 4;
            // *(_OWORD *)&v628[20] = 0;
            // *(_QWORD *)&v628[36] = 4;
            // *(_OWORD *)&v628[44] = 0;
            // *(_QWORD *)&v628[60] = 16;
            // *(_QWORD *)&v629 = 0;
            // DWORD2(v629) = -1;
            // BYTE12(v629) = 0;
            l.v605 = (0_i64 as i128);
            // *(_QWORD *)&v606 = 0x7FC000007FC00000LL;
            l.v607 = (((l.v607 as i64) & !0xFFFF_FFFF_i64) | (-1_i64 & 0xFFFF_FFFF_i64));
            // v604[1].m128i_i64[0] = 0;
            // v604[2].m128i_i64[1] = 0;
            // v604[4].m128i_i32[2] = -1;
            // v604[4].m128i_i8[12] = 0;
            // DWORD2(v606) = 0;
            l.v606 = ((((l.v606 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as i128);
            // *(_QWORD *)v584 = _R13;
            // *(_QWORD *)&v584[8] = _R13 + v568.m128_u64[0];
            // *(_QWORD *)&v584[16] = v97;
            // *(_QWORD *)&v584[24] = &v97[8 * (__int64)v567[0]];
            return Some(190);
        }
        190 => {
            return Some(if (2_i64 != 0_i64) { 191 } else { 255 });
        }
        191 => {
            // sub_113BD10(&v599, v584);
            return Some(match 0_i64 {
                0_i64 => 193, /* unrecovered variant at 0x112ea30 */
                1_i64 => 195, /* unrecovered variant at 0x112ea30 */
                2_i64 => 197, /* unrecovered variant at 0x112ea30 */
                3_i64 => 199, /* unrecovered variant at 0x112ea30 */
                4_i64 => 201, /* unrecovered variant at 0x112ea30 */
                _ => 203, /* unrecovered default arm at 0x112ea30 */
            });
        }
        192 => {
            return Some(193);
        }
        193 => {
            // DWORD2(v606) = 0;
            // *(_QWORD *)&v605 = *(__int64 *)((char *)v599.m512i_i64 + 4);
            l.v607 = (((l.v607 as i64) & !0xFFFF_FFFF_i64) | (-1_i64 & 0xFFFF_FFFF_i64));
            return Some(190);
        }
        194 => {
            return Some(195);
        }
        195 => {
            // sub_13B15F0( v604, 0xFFFFFFFFLL, *(float *)&v599.m512i_i32[3], *(float *)&v599.m512i_i32[4], *(float *)&v599.m512i_i32[5], *(float *)&v59...
            return Some(190);
        }
        196 => {
            return Some(197);
        }
        197 => {
            // sub_13B21A0( v604, 0xFFFFFFFFLL, *(float *)&v599.m512i_i32[3], *(float *)&v599.m512i_i32[4], *(float *)&v599.m512i_i32[5], *(float *)&v59...
            return Some(190);
        }
        198 => {
            return Some(199);
        }
        199 => {
            // sub_13B1930( v604, 0xFFFFFFFFLL, *(float *)&v599.m512i_i32[3], *(float *)&v599.m512i_i32[4], *(float *)&v599.m512i_i32[5], *(float *)&v59...
            return Some(190);
        }
        _ => None,
    }
}

// split-helper 6/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part5(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            // sub_13B2680( v604, 0xFFFFFFFFLL, *(float *)&v599.m512i_i32[3], *(float *)&v599.m512i_i32[4], *(float *)&v599.m512i_i32[5], *(float *)&v59...
            return Some(190);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v587 = l.v607;
            l.v586 = ((l.v606 as i64) as i128);
            l.v585 = ((l.v605 as i64) as i128);
            // memcpy: qmemcpy(v584, v604, sizeof(v584));
            // sub_13B27A0(&v599, v584);
            l.v629 = ((l.v600 as i64) as i128);
            // *(__m512i *)&v628[4] = v599;
            // sub_13B2B50(ptr, &v594, 0, &v610);
            return Some(if (0_i64 != 0_i64) { 204 } else { 205 });
        }
        204 => {
            // free(ptr[1]);
            return Some(205);
        }
        205 => {
            return Some(if (0_i64 != 0_i64) { 206 } else { 207 });
        }
        206 => {
            // free(*(void **)v615);
            return Some(207);
        }
        207 => {
            l.v115 = l.v616;
            l.v116 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 208 } else { 221 });
        }
        208 => {
            l.v117 = 0_i64;
            // _R13 = (__int64)&free;
            return Some(209);
        }
        209 => {
            l.v118 = 0_i64;
            return Some(if (l.v118 != 0_i64) { 210 } else { 219 });
        }
        210 => {
            return Some(if (0_i64 != 0_i64) { 211 } else { 212 });
        }
        211 => {
            // free(v118[1]);
            return Some(212);
        }
        212 => {
            return Some(if (0_i64 != 0_i64) { 213 } else { 214 });
        }
        213 => {
            // free(v118[4]);
            return Some(214);
        }
        214 => {
            return Some(if (0_i64 != 0_i64) { 215 } else { 216 });
        }
        215 => {
            // free(v118[9]);
            return Some(216);
        }
        216 => {
            return Some(if (0_i64 != 0_i64) { 217 } else { 218 });
        }
        217 => {
            // free(v118[17]);
            return Some(218);
        }
        218 => {
            // free(v118);
            return Some(219);
        }
        219 => {
            l.v117 = (l.v117 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v116 != l.v117) { 209 } else { 220 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if (0_i64 != 0_i64) { 222 } else { 223 });
        }
        222 => {
            // free(v115);
            return Some(223);
        }
        223 => {
            l.v119 = 0_i64;
            l.a3 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 224 } else { 235 });
        }
        224 => {
            l.v120 = 0_i64;
            // _R13 = (__int64)&free;
            return Some(225);
        }
        225 => {
            l.v121 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 226 } else { 227 });
        }
        226 => {
            // free(v121[1]);
            return Some(227);
        }
        227 => {
            return Some(if (0_i64 != 0_i64) { 228 } else { 229 });
        }
        228 => {
            // free(v121[4]);
            return Some(229);
        }
        229 => {
            return Some(if (0_i64 != 0_i64) { 230 } else { 231 });
        }
        230 => {
            // free(v121[9]);
            return Some(231);
        }
        231 => {
            return Some(if (0_i64 != 0_i64) { 232 } else { 233 });
        }
        232 => {
            // free(v121[17]);
            return Some(233);
        }
        233 => {
            l.v120 = (l.v120 as i64).wrapping_add(1_i64) as i64;
            // free(v121);
            return Some(if ((l.a3 as i64) != l.v120) { 225 } else { 234 });
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(if (0_i64 != 0_i64) { 236 } else { 237 });
        }
        236 => {
            // free(v119);
            return Some(237);
        }
        237 => {
            l.v122 = 0_i64;
            l.v39 = (l.v571 as u64);
            l.v123 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 238 } else { 239 });
        }
        238 => {
            // free(v618);
            return Some(239);
        }
        239 => {
            return Some(if (0_i64 != 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part6(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            // free(v620);
            return Some(241);
        }
        241 => {
            return Some(if (0_i64 != 0_i64) { 242 } else { 243 });
        }
        242 => {
            // free(v622);
            return Some(243);
        }
        243 => {
            return Some(if (0_i64 != 0_i64) { 244 } else { 245 });
        }
        244 => {
            // free(v624);
            return Some(245);
        }
        245 => {
            return Some(if (0_i64 != 0_i64) { 246 } else { 247 });
        }
        246 => {
            // free(*(void **)&v628[12]);
            return Some(247);
        }
        247 => {
            return Some(if (0_i64 != 0_i64) { 248 } else { 249 });
        }
        248 => {
            // free(*(void **)&v628[36]);
            return Some(249);
        }
        249 => {
            return Some(if (0_i64 != 0_i64) { 250 } else { 251 });
        }
        250 => {
            // free(*(void **)&v628[60]);
            return Some(251);
        }
        251 => {
            return Some(253);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(255);
        }
        254 => {
            return Some(190);
        }
        255 => {
            return Some(285);
        }
        256 => {
            l.v610 = 0_i64;
            l.v611 = 0_i64;
            l.v612 = (0_i64 as i32);
            // v604[1].m128i_i64[0] = (__int64)v97;
            // v604[1].m128i_i64[1] = (__int64)&v97[8 * (__int64)v567[0]];
            // v604[0].m128i_i64[0] = _R13;
            // v604[0].m128i_i64[1] = v568.m128_u64[0] + _R13;
            // memset: memset(&v604[2], 0, 24);
            // ptr[1] = nullptr;
            // v614.m128i_i64[0] = LODWORD(v565[0]) | 0x4080000000000000LL;
            // v614.m128i_i32[2] = v583.m128_i32[0];
            // v614.m128i_i8[12] = v574.m128_i8[0];
            // *(__int16 *)((char *)&v614.m128i_i16[6] + 1) = v574.m128_i16[0];
            l.v651 = ((((l.v651 as i64) & !0xFFFF_i64) | (-1_i64 & 0xFFFF_i64)) as i32);
            l.v648 = 0_i64;
            // v649 = (void (__fastcall **)(_QWORD *))&unk_31F7680;
            l.v641 = (-4294967296_i64 as u64);
            l.v642 = 4_i64;
            l.v643 = (0_i64 as i128);
            l.v644 = 0_i64;
            l.v645 = ((0_i64.wrapping_mul(0_i64)) as f32);
            l.v646 = (0_i64 as i32);
            l.v647 = (1_i64 as i16);
            // *(_QWORD *)v615 = 0;
            // *(_QWORD *)&v615[8] = 0xFFFFFFFF00000000LL;
            // *(_DWORD *)v617 = 0;
            // *(_OWORD *)&v617[12] = xmmword_1FA61F0;
            // *(_QWORD *)&v617[28] = -1;
            // *(_DWORD *)&v617[36] = 0;
            l.v619 = (0_i64 as i128);
            l.v620 = -1_i64;
            l.v621 = (0_i64 as i128);
            l.v622 = (((l.v622 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            // *(_QWORD *)&v623 = 0;
            l.v624 = -4294967296_i64;
            l.v626 = (((l.v626 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            // *(_OWORD *)&v627[4] = xmmword_1FA61F0;
            // *(_QWORD *)v628 = -1;
            // *(_DWORD *)&v628[8] = 0;
            // *(_OWORD *)&v628[20] = xmmword_1FA61F0;
            // *(_QWORD *)&v628[36] = -1;
            // *(_OWORD *)&v628[44] = xmmword_1FA9200;
            // *(_DWORD *)&v628[60] = 0;
            // *(_QWORD *)&v629 = 0;
            l.v630 = (-4294967296_i64 as u64);
            // DWORD2(v631) = 0;
            l.v632 = (0_i64 as i128);
            l.v633 = -1_i64;
            l.v634 = (0_i64 as i32);
            l.v635 = (0_i64 as i128);
            l.v636 = -1_i64;
            l.v637 = (0_i64 as i128);
            l.v638 = (0_i64 as i32);
            l.v650 = (0_i64 as i32);
            l.v639 = (0_i64 as i128);
            l.v640 = 2_i64;
            l.v652 = (0_i64 as i32);
            l.v653 = (0_i64 as f32);
            l.v654 = (0_i64 as i8);
            // ptr[0] = nullptr;
            l.v102 = (0_i64 as u32);
            l.a3 = (l.v604 as u64);
            // *(_OWORD *)v561 = 0x7FC00000u;
            // v565[0] = (void *)2143289344;
            return Some(257);
        }
        257 => {
            return Some(if (2_i64 != 0_i64) { 258 } else { 284 });
        }
        258 => {
            l.v103 = (0_i64 as f64);
            l.v107 = ((l.v105 as i64) as f64);
            l.v108 = ((l.v104 as i64) as f64);
            l.v106 = (0_i64 as i128);
            l.v109 = (0_i64 as f64);
            return Some(match 0_i64 {
                0_i64 => 260, /* unrecovered variant at 0x112ea30 */
                1_i64 => 264, /* unrecovered variant at 0x112ea30 */
                2_i64 => 268, /* unrecovered variant at 0x112ea30 */
                3_i64 => 271, /* unrecovered variant at 0x112ea30 */
                4_i64 => 273, /* unrecovered variant at 0x112ea30 */
                _ => 280, /* unrecovered default arm at 0x112ea30 */
            });
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v654 = (0_i64 as i8);
            // *(_QWORD *)&v110 = v614.m128i_u32[0];
            // *(float *)&v110 = *(float *)v614.m128i_i32 * 0.5;
            // *(_OWORD *)v561 = v599.m512i_u32[2];
            // v565[0] = *(void **)((char *)v599.m512i_i64 + 4);
            // *((_QWORD *)&v586 + 1) = *(__int64 *)((char *)v599.m512i_i64 + 4);
            // *(float *)&v587 = *(float *)v614.m128i_i32 * 0.5;
            l.v587 = (((l.v587 as i64) & 0xFFFF_FFFF_i64) | ((l.v652 as i64).wrapping_shl(32)));
            l.v590 = (0_i64 as i8);
            // *(_DWORD *)&v584[16] = 0;
            // *(_DWORD *)&v584[20] = v102;
            // *(_DWORD *)&v584[32] = 0;
            // *(_OWORD *)&v584[44] = xmmword_1FA61F0;
            // *(_QWORD *)&v584[60] = -1;
            // *(_DWORD *)&v584[68] = 0;
            l.v585 = (0_i64 as i128);
            // *(_QWORD *)&v586 = -1;
            l.v588 = (0_i64 as i16);
            // *(_QWORD *)v584 = 0;
            l.v589 = (0_i64 as i8);
            l.v111 = (0_i64 as i32);
            return Some(if (((l.v111 as i64) != 65535_i64) && ((l.v651 as i64) == 65535_i64)) { 261 } else { 262 });
        }
        261 => {
            l.v651 = ((l.v111 as i64) as i32);
            return Some(262);
        }
        262 => {
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as u32;
            return Some(274);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v112 = (0_i64 as i8);
            // *(float *)&v113 = *(float *)v614.m128i_i32 * 0.5;
            // _mm_storel_ps((double *)&v586 + 1, (__m128)*(unsigned __int64 *)((char *)&v599.m512i_u64[1] + 4));
            l.v587 = ((l.v113 as i64) | 9205357638345293824_i64);
            l.v590 = ((l.v112 as i64) as i8);
            // *(_DWORD *)&v584[16] = 0;
            // *(_DWORD *)&v584[20] = v102;
            // *(_DWORD *)&v584[32] = 0;
            // *(_OWORD *)&v584[44] = xmmword_1FA61F0;
            // *(_QWORD *)&v584[60] = -1;
            // *(_DWORD *)&v584[68] = 0;
            l.v585 = (0_i64 as i128);
            // *(_QWORD *)&v586 = -1;
            l.v588 = (0_i64 as i16);
            // *(_QWORD *)v584 = 0;
            l.v589 = (0_i64 as i8);
            // *(_OWORD *)v565 = v106;
            l.v114 = (0_i64 as i32);
            return Some(if (((l.v114 as i64) != 65535_i64) && ((l.v651 as i64) == 65535_i64)) { 265 } else { 266 });
        }
        265 => {
            l.v651 = ((l.v114 as i64) as i32);
            return Some(266);
        }
        266 => {
            return Some(269);
        }
        267 => {
            return Some(268);
        }
        268 => {
            // *(_QWORD *)v584 = __PAIR64__((unsigned int)v561[0], (unsigned int)v565[0]);
            // *(__m128 *)&v584[8] = _mm_movelh_ps( (__m128)*(unsigned __int64 *)((char *)&v599.m512i_u64[1] + 4), (__m128)*(unsigned __int64 *)((char *...
            // *(_OWORD *)v565 = *(unsigned __int64 *)((char *)&v599.m512i_u64[2] + 4);
            // sub_13B0780(ptr, v584, v102 - 1, v102, 1, &unk_31F0510);
            return Some(269);
        }
        269 => {
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as u32;
            // *(__m128 *)v561 = _mm_shuffle_ps(*(__m128 *)v565, *(__m128 *)v565, 85);
            return Some(274);
        }
        270 => {
            return Some(271);
        }
        271 => {
            // *(_QWORD *)v584 = __PAIR64__((unsigned int)v561[0], (unsigned int)v565[0]);
            // *(__m128 *)&v584[8] = _mm_movelh_ps( (__m128)*(unsigned __int64 *)((char *)&v599.m512i_u64[1] + 4), (__m128)*(unsigned __int64 *)((char *...
            // *(_OWORD *)v561 = v599.m512i_u32[8];
            // v565[0] = *(void **)((char *)&v599.m512i_i64[3] + 4);
            // *(_QWORD *)&v584[24] = *(__int64 *)((char *)&v599.m512i_i64[3] + 4);
            // sub_13B0170(ptr, v584, v102 - 1, v102, 1, &unk_31F0510);
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as u32;
            return Some(274);
        }
        272 => {
            return Some(273);
        }
        273 => {
            // sub_13ABCD0( ptr, v599.m512i_u8[1], 1, &unk_31F0510, v103, *(double *)((char *)&v599.m512i_i64[1] + 4), *(double *)((char *)&v599.m512i_i...
            return Some(274);
        }
        274 => {
            return Some(if ((l.v651 as i64) == 65535_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(257);
        }
        276 => {
            return Some(277);
        }
        277 => {
            // ((void (__fastcall **)(__int128 **))v649)[6](v648);
            return Some(278);
        }
        278 => {
            l.v122 = 0_i64;
            l.v39 = (l.v571 as u64);
            l.v123 = 0_i64;
            return Some(282);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part7(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            // ((void (__fastcall *)(__int128 **, double, double, double))v649[2 * (unsigned int)((_WORD)v651 != 0xFFFF) + 4])( v648, v103, v108, v107);
            return Some(278);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(284);
        }
        283 => {
            return Some(257);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v124 = 0_i64;
            return Some(if (l.v124 == 0_i64) { 286 } else { 287 });
        }
        286 => {
            panic!("allocation failed");
            return Some(287);
        }
        287 => {
            l.v132 = l.v124;
            // *v124 = 1;
            // v124[1] = 1;
            l.v133 = ((l.v601 as i64) as i128);
            l.v134 = ((l.v602 as i64) as i128);
            l.v135 = (0_i64 as f64);
            // *((_OWORD *)v124 + 3) = v603;
            // *((_OWORD *)v124 + 2) = v134;
            // *((_OWORD *)v124 + 1) = v133;
            l.v564 = l.v124;
            return Some(if (0_i64 != 1_i64) { 288 } else { 292 });
        }
        288 => {
            l.v528 = 0_i64;
            l.v132 = l.v564;
            l.v122 = l.v528;
            return Some(if (l.v528 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(30);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(if (0_i64 != 0_i64) { 293 } else { 294 });
        }
        293 => {
            // sub_1726D0( &stru_31F2418, a2, v132, v125, v126, v127, *(double *)&v133, *(double *)&v134, v135, v128, v129, v130, v131);
            return Some(294);
        }
        294 => {
            // *(_QWORD *)v122 = -1;
            l.v136 = (l.v122.wrapping_add(8_i64));
            return Some(if (0_i64 > 255_i64) { 295 } else { 309 });
        }
        295 => {
            l.v137 = (0_i64 as i128);
            l.v614 = (0_i64 as i128);
            // *(__m128i *)ptr = v137;
            // *(_OWORD *)(v122 + 24) = *(&off_326F5A0 + 1);
            // *v136 = _mm_load_si128((const __m128i *)&off_326F5A0);
            // _R13 = v122 + 40;
            l.a3 = (0_i64 as u64);
            return Some(if ((l.a3 as i64) != 0_i64) { 296 } else { 308 });
        }
        296 => {
            // v561[0] = (void *)(v122 + 40);
            // v565[0] = (void *)(v122 + 8);
            // v578.m128i_i64[0] = v122;
            l.v138 = 0_i64;
            return Some(if (l.v138 != 0_i64) { 297 } else { 305 });
        }
        297 => {
            l.v139 = 0_i64;
            l.v140 = (0_i64.wrapping_add(16_i64));
            // _EBX = ~_mm_movemask_epi8(_mm_load_si128((const __m128i *)*(_QWORD *)v561[0]));
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(if true { 300 } else { 301 });
        }
        300 => {
            l.v142 = (0_i64 as i128);
            l.v139 = (l.v139 as i64).wrapping_sub(256_i64);
            l.v140 = (l.v140 as i64).wrapping_add(1_i64) as i64;
            // _EBX = _mm_movemask_epi8(v142);
            return Some(299);
        }
        301 => {
            // __asm { tzcnt   ecx, ebx }
            l.v144 = (l.v139.wrapping_sub((16_i64.wrapping_mul(0_i64))));
            l.v145 = 0_i64;
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 302 } else { 303 });
        }
        302 => {
            // sub_113BCD0(*(void **)(v144 - 8));
            l.v132 = l.v564;
            return Some(303);
        }
        303 => {
            // _EBX &= _EBX - 1;
            l.v138 = (l.v138 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v138 != 0_i64) { 298 } else { 304 });
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v146 = (16_i64.wrapping_mul((l.a3 as i64)));
            l.a3 = ((l.a3 as i64).wrapping_mul(17_i64) as u64);
            l.v122 = 0_i64;
            l.v39 = (l.v571 as u64);
            l.v123 = 0_i64;
            l.v136 = 0_i64;
            // _R13 = (__int64)v561[0];
            return Some(if ((l.a3 as i64) != -33_i64) { 306 } else { 307 });
        }
        306 => {
            l.a3 = (0_i64 as u64);
            // free((void *)(*(_QWORD *)v561[0] - v146 - 16));
            l.v136 = (l.a3 as i64);
            l.v132 = l.v564;
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v133 = (0_i64 as i128);
            // *(_QWORD *)&v134 = v614.m128i_i64[0];
            // *(__m128i *)(_R13 + 16) = v614;
            // *(_OWORD *)_R13 = v133;
            return Some(309);
        }
        309 => {
            // *v132 = 2;
            l.v147 = 0_i64;
            return Some(if (l.v147 != 0_i64) { 310 } else { 313 });
        }
        310 => {
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 311 } else { 312 });
        }
        311 => {
            // sub_113BCD0(v147);
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            // ++*(_QWORD *)v122;
            return Some(if (0_i64 != 0_i64) { 314 } else { 315 });
        }
        314 => {
            // free(v123);
            return Some(315);
        }
        315 => {
            return Some(if (0_i64 != 0_i64) { 316 } else { 317 });
        }
        316 => {
            // free((void *)v39);
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v148 = l.v564;
            return Some(if (0_i64 == 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(999);
        }
        _ => None,
    }
}

// split-helper 9/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part8(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            // _RDI = v563.m128_u64[0];
            l.v150 = (0_i64 as i32);
            return Some(if (0_i64 == 0_i64) { 322 } else { 369 });
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if (0_i64 != 0_i64) { 324 } else { 351 });
        }
        324 => {
            l.v183 = 0_i64;
            l.v39 = (0_i64 as u64);
            l.v184 = (0_i64 as u64);
            // _RCX = v184 >> 57;
            l.a3 = (0_i64 as u64);
            l.v186 = 0_i64;
            l.v187 = (0_i64 as i128);
            l.v188 = (0_i64 as i128);
            l.v189 = 0_i64;
            l.v190 = (-1_i64 as i128);
            return Some(325);
        }
        325 => {
            return Some(if true { 326 } else { 334 });
        }
        326 => {
            l.v191 = (l.v186 & (l.v184 as i64));
            l.v192 = (0_i64 as i128);
            l.v193 = (0_i64 as i128);
            // _R13 = (unsigned int)_mm_movemask_epi8(v193);
            return Some(if (0_i64 != 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(334);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            // _RCX = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v192, v190));
            return Some(if (0_i64 != 0_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(352);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v184 = (0_i64 as u64);
            l.v189 = (l.v189 as i64).wrapping_add(16_i64);
            return Some(325);
        }
        334 => {
            // v561[0] = v191;
            // LODWORD(v567[0]) = v150;
            // *(__m128i *)v565 = v188;
            // v568.m128_u64[0] = v189;
            l.v578 = ((l.v192 as i64) as i128);
            return Some(335);
        }
        335 => {
            return Some(if true { 336 } else { 343 });
        }
        336 => {
            l.v194 = ((l.v39 as i64) as u64);
            // __asm { tzcnt   ecx, r13d }
            l.v39 = ((-80_i64.wrapping_mul((l.v186 & 0_i64))) as u64);
            return Some(if (0_i64 != 0_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(343);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v197 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v197 = ((((l.v197 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as u32);
            l.v59 = (0_i64 != 0_i64);
            // _R13 = v197;
            l.v191 = 0_i64;
            l.v39 = ((l.v194 as i64) as u64);
            l.v150 = (0_i64 as i32);
            l.v188 = (0_i64 as i128);
            l.v189 = 0_i64;
            l.v190 = (-1_i64 as i128);
            l.v192 = (0_i64 as i128);
            return Some(if ((l.v59 as i64) != 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(330);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(335);
        }
        343 => {
            l.a3 = ((l.a3 as i64).wrapping_add((l.v39 as i64)) as u64);
            // *(_QWORD *)(a3 - 40) = v194;
            l.v201 = (0_i64 as i128);
            // *(_OWORD *)v615 = *(_OWORD *)(a3 - 16);
            l.v614 = ((l.v201 as i64) as i128);
            // *(_OWORD *)ptr = *(_OWORD *)(a3 - 48);
            l.v182 = ((l.v566 as i64) as i128);
            l.v150 = (0_i64 as i32);
            l._r8 = l.v564;
            l.v199 = (0_i64 as u64);
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) != 2_i64) { 344 } else { 350 });
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v570 = (0_i64 as i16);
            l.v195 = (0_i64.wrapping_add(0_i64));
            l.v202 = (0_i64 as i128);
            // *(float *)v202.m128i_i32 = (float)((float)((float)(int)v195 * 0.00048828125) + (float)((float)v614.m128i_i32[0] * 0.00048828125)) * 0.5;
            // *(float *)v196.m128i_i32 = (float)((float)((float)(v614.m128i_i32[1] + v614.m128i_i32[3]) * 0.00048828125) + (float)((float)v614.m128i_i3...
            l.v203 = ((0_i64.wrapping_shl((32_i64 as u32))) as u64);
            l.v200 = (((l.v203 as i64) | 0_i64) as u64);
            l.v203 = ((((l.v203 as i64) & !0xFFFF_i64) | (1_i64 & 0xFFFF_i64)) as u64);
            l.v598 = ((l.v203 as i64) as u64);
            return Some(if ((l.v150 as i64) == 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(366);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(361);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(359);
        }
        351 => {
            return Some(352);
        }
        352 => {
            // v584[28] = 5;
            l.v198 = 0_i64;
            return Some(if (l.v198 == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(719);
        }
        354 => {
            return Some(355);
        }
        355 => {
            // v604[0].m128i_i64[0] = 64;
            // v604[0].m128i_i64[1] = (__int64)v198;
            // v198[3] = -1;
            // v198[2] = -1;
            // v198[1] = -1;
            // *v198 = -1;
            // v604[1].m128i_i64[0] = 64;
            // sub_10E0B10((unsigned int)ptr, v569[0], (unsigned int)v584, 4, 4, 0, 0, 1, 1, (__int64)v604, 0);
            l.v182 = ((l.v566 as i64) as i128);
            l._r8 = l.v564;
            l.v199 = (0_i64 as u64);
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) != 2_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(345);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v598 = (0_i64 as u64);
            l.v200 = (0_i64 as u64);
            return Some(if ((l.v150 as i64) != 0_i64) { 360 } else { 365 });
        }
        _ => None,
    }
}

// split-helper 10/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part9(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(if (0_i64 == 0_i64) { 362 } else { 364 });
        }
        362 => {
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            return Some(367);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v199 = (0_i64 as u64);
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            // v182.m128_f32[0] = v182.m128_f32[0] * *(float *)(v199 + 16);
            return Some(367);
        }
        367 => {
            l.v577 = (0_i64 as i128);
            l.v209 = (0_i64 as i32);
            l.v195 = (((l.v195 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            // v578.m128i_i64[0] = v195;
            l.v579 = (0_i64 as i128);
            return Some(422);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v39 = (0_i64 as u64);
            l.a3 = ((32_i64.wrapping_mul((l.v39 as i64))) as u64);
            return Some(if ((32_i64.wrapping_mul((l.v39 as i64))) > 9223372036854775800_i64) { 370 } else { 372 });
        }
        370 => {
            return Some(764);
        }
        371 => {
            return Some(372);
        }
        372 => {
            // _R13 = *(_QWORD *)(v563.m128_u64[0] + 32);
            return Some(if ((l.a3 as i64) != 0_i64) { 373 } else { 380 });
        }
        373 => {
            l.v151 = 0_i64;
            // _RDI = v563.m128_u64[0];
            l.v152 = l.v151;
            l.v153 = (l.v39 as i64);
            return Some(if (l.v151 == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(720);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(393);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(384);
        }
        380 => {
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            return Some(if ((l.v39 as i64) == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(393);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(if ((l.v39 as i64) == 1_i64) { 385 } else { 386 });
        }
        385 => {
            l.v154 = 0_i64;
            return Some(392);
        }
        386 => {
            l.v155 = (0_i64.wrapping_add(24_i64));
            l.v156 = (l.v152.wrapping_add(13_i64));
            l.v154 = 0_i64;
            return Some(387);
        }
        387 => {
            l.v157 = ((0_i64.wrapping_mul(0_i64)) as f32);
            // *(__m128i *)(v156 - 13) = *(const __m128i *)((char *)v155 - 20);
            // *((_DWORD *)v156 - 9) = 1;
            // *(v156 - 8) = v157;
            l.v158 = ((0_i64.wrapping_mul(0_i64)) as f32);
            // *(__m128i *)(v156 - 5) = _mm_loadu_si128(v155);
            // *((_DWORD *)v156 - 1) = 1;
            // *v156 = v158;
            l.v154 = (l.v154 as i64).wrapping_add(2_i64);
            l.v155 = (l.v155.wrapping_add(40_i64));
            l.v156 = (l.v156 as i64).wrapping_add(16_i64);
            return Some(if (((l.v39 as i64) & -2_i64) != l.v154) { 387 } else { 388 });
        }
        388 => {
            return Some(if (((l.v39 as i64) & 1_i64) == 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(393);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v159 = (5_i64.wrapping_mul(l.v154));
            l.v160 = ((0_i64.wrapping_mul(0_i64)) as f32);
            l.v161 = (8_i64.wrapping_mul(l.v154));
            // *(__m128i *)&v152[v161] = _mm_loadu_si128((const __m128i *)(_R13 + 4 * v159 + 4));
            // LODWORD(v152[v161 + 4]) = 1;
            // v152[v161 + 5] = v160;
            return Some(393);
        }
        393 => {
            // v614.m128i_i64[1] = 4;
            // ptr[0] = v153;
            // ptr[1] = v152;
            // v614.m128i_i64[0] = v39;
            // v617[32] = 0;
            return Some(if ((l.v150 as i64) == 1_i64) { 394 } else { 395 });
        }
        394 => {
            l.v162 = (0_i64 as i128);
            l.v163 = (0_i64 as i128);
            l.v164 = (0_i64 as i128);
            l.v165 = (0_i64 as i128);
            // v165.m128_f32[0] = fmaxf(fsqrt(v165.m128_f32[0] + v164.m128_f32[0]), 0.001);
            l.v577 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            l.v167 = (0_i64 as i128);
            // v167.m128_f32[0] = v167.m128_f32[0] + v166.m128_f32[0];
            // *(__m128 *)v565 = v167;
            l.v168 = (0_i64 as i128);
            return Some(396);
        }
        395 => {
            l.v165 = (0_i64 as i128);
            // *(_OWORD *)v565 = *(unsigned int *)(_RDI + 12);
            // v165.m128_f32[0] = fmaxf(v165.m128_f32[0] - *(float *)v565, 0.001);
            l.v577 = (0_i64 as i128);
            l.v168 = (1065353216_i64 as i128);
            return Some(396);
        }
        396 => {
            l.v568 = ((l.v168 as i64) as i128);
            // *(__m128 *)v561 = v165;
            // sub_10FAA90(v604, v152, v39, *(double *)v165.m128_u64);
            l.a3 = (0_i64 as u64);
            // sub_11339B0(v584, v569[0], v604[0].m128i_i64[1], v604[1].m128i_i64[0]);
            return Some(if (0_i64 != 0_i64) { 397 } else { 398 });
        }
        397 => {
            // free((void *)a3);
            return Some(398);
        }
        398 => {
            return Some(if (0_i64 == 2_i64) { 399 } else { 411 });
        }
        399 => {
            // sub_10FB3A0(&v614.m128i_u64[1]);
            return Some(if ((l.v39 as i64) != 0_i64) { 400 } else { 407 });
        }
        _ => None,
    }
}

// split-helper 11/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part10(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.a3 = ((l.v152.wrapping_add(6_i64)) as u64);
            return Some(401);
        }
        401 => {
            return Some(if (0_i64 == 3_i64) { 402 } else { 405 });
        }
        402 => {
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 403 } else { 404 });
        }
        403 => {
            // sub_10FB270(*(void **)a3);
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.a3 = ((l.a3 as i64).wrapping_add(32_i64) as u64);
            l.v39 = (l.v39 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v39 as i64) != 0_i64) { 401 } else { 406 });
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(if (l.v153 != 0_i64) { 408 } else { 409 });
        }
        408 => {
            // free(v152);
            return Some(409);
        }
        409 => {
            return Some(323);
        }
        410 => {
            return Some(411);
        }
        411 => {
            // *(__m128 *)v569 = _mm_unpacklo_ps((__m128)xmmword_1FA6A60, _mm_xor_ps(*(__m128 *)v565, (__m128)xmmword_1FA4220));
            // *(__m128 *)v561 = _mm_shuffle_ps(*(__m128 *)v561, *(__m128 *)v561, 0);
            l.a3 = (0_i64 as u64);
            // _R13 = *(unsigned int *)&v584[20];
            l.v570 = (0_i64 as i16);
            l.v169 = ((0_i64.wrapping_add(0_i64)) as i32);
            // v567[0] = v152;
            l.v170 = l.v153;
            l.v171 = ((0_i64.wrapping_add(0_i64)) as i32);
            // sub_10FB3A0(&v614.m128i_u64[1]);
            l.v174 = (0_i64 as i128);
            // v174.m128_f32[0] = (float)(int)a3 * 0.00048828125;
            l.v175 = (0_i64 as i128);
            l.v176 = ((l.v171 as i64) as f32);
            l.v177 = l.v170;
            l.v178 = 0_i64;
            // *(float *)&v175 = (float)v169 * 0.00048828125;
            // *(_OWORD *)v565 = v175;
            // v179.m128_f32[0] = (float)(v176 * 0.00048828125) + (float)((float)(int)_R13 * 0.00048828125);
            l.v563 = ((l.v179 as i64) as i128);
            l._r8 = l.v564;
            l.v181 = ((l.v577 as i64) as i128);
            l.v182 = ((l.v566 as i64) as i128);
            return Some(if ((l.v39 as i64) != 0_i64) { 412 } else { 419 });
        }
        412 => {
            l.a3 = ((0_i64.wrapping_add(24_i64)) as u64);
            l.v579 = ((l.v174 as i64) as i128);
            return Some(413);
        }
        413 => {
            return Some(if (0_i64 == 3_i64) { 414 } else { 417 });
        }
        414 => {
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 415 } else { 416 });
        }
        415 => {
            // sub_10FB270(*(void **)a3);
            l.v182 = ((l.v566 as i64) as i128);
            l.v174 = ((l.v579 as i64) as i128);
            l.v181 = ((l.v577 as i64) as i128);
            l._r8 = l.v564;
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.a3 = ((l.a3 as i64).wrapping_add(32_i64) as u64);
            l.v39 = (l.v39 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v39 as i64) != 0_i64) { 413 } else { 418 });
        }
        418 => {
            return Some(419);
        }
        419 => {
            // v174.m128_f32[0] = v174.m128_f32[0] + 0.00024414062;
            l.v206 = ((l.v563 as i64) as i128);
            // v206.m128_f32[0] = v563.m128_f32[0] * 0.5;
            l.v563 = ((l.v206 as i64) as i128);
            l.v207 = (0_i64 as i128);
            l.v208 = (0_i64 as i128);
            // *(float *)&v208 = *(float *)v565 + -0.00024414062;
            // *(_OWORD *)v565 = v208;
            return Some(if (l.v177 != 0_i64) { 420 } else { 421 });
        }
        420 => {
            l.v579 = ((l.v174 as i64) as i128);
            // *(__m128 *)v569 = v207;
            // free(v178);
            l.v207 = (0_i64 as i128);
            l.v182 = ((l.v566 as i64) as i128);
            l.v174 = ((l.v579 as i64) as i128);
            l.v181 = ((l.v577 as i64) as i128);
            l._r8 = l.v564;
            return Some(421);
        }
        421 => {
            l.v577 = (0_i64 as i128);
            l.v579 = (0_i64 as i128);
            l.v204 = (0_i64 as i128);
            l.v209 = (32_i64 as i32);
            l.v205 = (1065353216_i64 as i128);
            l.v172 = ((((l.v172 as i64) & !0xFFFF_i64) | (1_i64 & 0xFFFF_i64)) as u64);
            l.v598 = ((l.v172 as i64) as u64);
            l.v200 = (0_i64 as u64);
            // v578.m128i_i64[0] = 0;
            return Some(422);
        }
        422 => {
            l.v575 = ((l.v200 as i64) as u64);
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            // v212.m128_u64[0] = 1056964608;
            l.v213 = (((0_i64.wrapping_mul(0_i64)).wrapping_add(0_i64)) as f32);
            l.v214 = ((l.v213 as i64) as i32);
            // v215.m128_u64[0] = 0;
            return Some(if ((l.v213 as i64) < 0_i64) { 423 } else { 424 });
        }
        423 => {
            l.v214 = (0_i64 as i32);
            return Some(424);
        }
        424 => {
            l.v216 = (0_i64 as i8);
            return Some(if ((l.v213 as i64) > 0_i64) { 425 } else { 426 });
        }
        425 => {
            l.v214 = (-1_i64 as i32);
            return Some(426);
        }
        426 => {
            l.v217 = (255_i64 as i32);
            return Some(if (((l.v216 as i64) & 8_i64) == 0_i64) { 427 } else { 428 });
        }
        427 => {
            l.v217 = ((l.v214 as i64) as i32);
            return Some(428);
        }
        428 => {
            // v609.m128_i32[0] = v217;
            l.v218 = (((0_i64.wrapping_mul(0_i64)).wrapping_add(0_i64)) as f32);
            l.v219 = ((l.v218 as i64) as i32);
            return Some(if ((l.v218 as i64) < 0_i64) { 429 } else { 430 });
        }
        429 => {
            l.v219 = (0_i64 as i32);
            return Some(430);
        }
        430 => {
            return Some(if ((l.v218 as i64) > 0_i64) { 431 } else { 432 });
        }
        431 => {
            l.v219 = (-1_i64 as i32);
            return Some(432);
        }
        432 => {
            l.v220 = (((l.v219 as i64).wrapping_shl((8_i64 as u32))) as i32);
            l.v221 = (65280_i64 as i32);
            return Some(if (((l.v216 as i64) & 4_i64) == 0_i64) { 433 } else { 434 });
        }
        433 => {
            l.v221 = ((l.v220 as i64) as i32);
            return Some(434);
        }
        434 => {
            // v568.m128_i32[0] = v221;
            l.v222 = (((0_i64.wrapping_mul(0_i64)).wrapping_add(0_i64)) as f32);
            l.v223 = ((l.v222 as i64) as i32);
            return Some(if ((l.v222 as i64) < 0_i64) { 435 } else { 436 });
        }
        435 => {
            l.v223 = (0_i64 as i32);
            return Some(436);
        }
        436 => {
            return Some(if ((l.v222 as i64) > 0_i64) { 437 } else { 438 });
        }
        437 => {
            l.v223 = (-1_i64 as i32);
            return Some(438);
        }
        438 => {
            l.v224 = (((l.v223 as i64).wrapping_shl((16_i64 as u32))) as i32);
            l.v225 = (16711680_i64 as i32);
            return Some(if (((l.v216 as i64) & 2_i64) == 0_i64) { 439 } else { 440 });
        }
        439 => {
            l.v225 = ((l.v224 as i64) as i32);
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part11(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            // v580.m128_i32[0] = v225;
            l.v226 = (((0_i64.wrapping_mul(0_i64)).wrapping_add(0_i64)) as f32);
            l.v227 = ((l.v226 as i64) as i32);
            return Some(if ((l.v226 as i64) < 0_i64) { 441 } else { 442 });
        }
        441 => {
            l.v227 = (0_i64 as i32);
            return Some(442);
        }
        442 => {
            return Some(if ((l.v226 as i64) > 0_i64) { 443 } else { 444 });
        }
        443 => {
            l.v227 = (-1_i64 as i32);
            return Some(444);
        }
        444 => {
            // v573.m128_i32[0] = *(_DWORD *)(v562 + 192);
            l.v228 = (((l.v227 as i64).wrapping_shl((24_i64 as u32))) as i32);
            l.v59 = (0_i64 != 0_i64);
            l.v229 = (-16777216_i64 as i32);
            return Some(if ((l.v59 as i64) != 0_i64) { 445 } else { 446 });
        }
        445 => {
            l.v229 = ((l.v228 as i64) as i32);
            return Some(446);
        }
        446 => {
            // v655.m128_i32[0] = v229;
            // LODWORD(v567[0]) = *(_DWORD *)a15;
            l.v230 = ((((0_i64 & 0xFFFF_FFFF_i64).wrapping_shl((6_i64 as u32))).wrapping_add((l.v209 as i64))) as i32);
            l.v231 = (((l.v230 as i64).wrapping_add(16384_i64)) as i32);
            return Some(if (0_i64 == 0_i64) { 447 } else { 448 });
        }
        447 => {
            l.v231 = ((l.v230 as i64) as i32);
            return Some(448);
        }
        448 => {
            l.v571 = (((l.v571 as i64) & !0xFFFF_FFFF_i64) | ((l.v231 as i64) & 0xFFFF_FFFF_i64));
            l.v583 = (0_i64 as i128);
            l.v591 = (0_i64 as i128);
            // *(_OWORD *)v593 = *(unsigned __int64 *)(a15 + 8);
            l.v574 = (0_i64 as i128);
            l.v232 = (0_i64 as i16);
            l.v233 = (0_i64 as u64);
            // _RDI = 8 * v233;
            // v563.m128_u64[0] = v233;
            l.v576 = ((l.v232 as i64) as i16);
            // size[0] = 8 * v233;
            return Some(if ((l.v233 as i64) == 0_i64) { 449 } else { 451 });
        }
        449 => {
            l.v264 = 0_i64;
            l.v265 = (0_i64 as u64);
            // *(_OWORD *)&v599.m512i_u64[2] = *(&off_326F5A0 + 1);
            l.v258 = (0_i64 as i128);
            // *(__m128i *)v599.m512i_i8 = v258;
            l.v64 = (4_i64 as u64);
            // v565[0] = &byte_4;
            return Some(494);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v234 = 0_i64;
            l.v235 = 0_i64;
            return Some(if (l.v235 == 0_i64) { 452 } else { 454 });
        }
        452 => {
            return Some(185);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            l.v238 = 0_i64;
            l.v239 = (0_i64 as u64);
            return Some(455);
        }
        455 => {
            l.v240 = (0_i64 as i128);
            // _mm_storel_ps( &v235[v238++], _mm_add_ps(_mm_add_ps((__m128)_mm_unpackhi_pd((__m128d)v240, (__m128d)v240), v240), v237));
            return Some(if ((l.v239 as i64) != l.v238) { 455 } else { 456 });
        }
        456 => {
            // v561[0] = v235;
            // v569[0] = *((void **)v564 + 6);
            // v566.m128_u64[0] = *((_QWORD *)v564 + 7);
            // *(_OWORD *)&v599.m512i_u64[2] = *(&off_326F5A0 + 1);
            // *(__m128i *)v599.m512i_i8 = _mm_load_si128((const __m128i *)&off_326F5A0);
            l.v39 = ((4_i64.wrapping_mul((l.v239 as i64))) as u64);
            // v565[0] = malloc(4 * v239);
            return Some(if (0_i64 == 0_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(186);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v241 = 0_i64;
            l.v242 = 0_i64;
            l.v243 = 0_i64;
            return Some(460);
        }
        460 => {
            l.v250 = (0_i64 as f32);
            l.v251 = (l.v250 as i64);
            return Some(if ((l.v250 as i64) > 0_i64) { 461 } else { 462 });
        }
        461 => {
            l.v251 = 9223372036854775807_i64;
            return Some(462);
        }
        462 => {
            l.v252 = (0_i64 as f32);
            l.v243 = 0_i64;
            l.v253 = (l.v252 as i64);
            return Some(if ((l.v252 as i64) > 0_i64) { 463 } else { 464 });
        }
        463 => {
            l.v253 = 9223372036854775807_i64;
            return Some(464);
        }
        464 => {
            l.v254 = ((((-1065810590584100411_i64.wrapping_mul((l.v253.wrapping_sub((1065810590584100411_i64.wrapping_mul(l.v251)))))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v255 = (((l.v254 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v256 = 0_i64;
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v248 = 0_i64;
            l.v247 = (l.v254 as i64);
            l._r8 = 0_i64;
            return Some(465);
        }
        465 => {
            return Some(if true { 466 } else { 482 });
        }
        466 => {
            // _RDX = v599.m512i_i64[1] & v247;
            l.v245 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            // _ESI = _mm_movemask_epi8((__m128i)v212);
            return Some(if (0_i64 != 0_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(482);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            // v212.m128_u64[0] = -1;
            return Some(if (0_i64 != 0_i64) { 471 } else { 481 });
        }
        471 => {
            return Some(if (0_i64 == 0_i64) { 472 } else { 473 });
        }
        472 => {
            // sub_1D83B0(&v599, &v599.m512i_u64[4], _RDX, v248, v563.m128_u64[0], v561[0]);
            l.v243 = 0_i64;
            l._r8 = 0_i64;
            l.v256 = 0_i64;
            l.v241 = 0_i64;
            return Some(473);
        }
        473 => {
            l.v259 = (l.v256 & (l.v254 as i64));
            // _ECX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)((char *)v241 + v259)));
            return Some(if (0_i64 == 0_i64) { 474 } else { 477 });
        }
        474 => {
            // _RDX = 16;
            return Some(475);
        }
        475 => {
            l.v259 = (l.v256 & (0_i64.wrapping_add(l.v259)));
            // _ECX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)((char *)v241 + v259)));
            // _RDX += 16;
            return Some(if (0_i64 == 0_i64) { 475 } else { 476 });
        }
        476 => {
            return Some(477);
        }
        477 => {
            // __asm { tzcnt   edx, ecx }
            // _RDX = v256 & (v259 + _RDX);
            l.v262 = (0_i64 as i8);
            return Some(if ((l.v262 as i64) >= 0_i64) { 478 } else { 479 });
        }
        478 => {
            // _ECX = _mm_movemask_epi8(_mm_load_si128(v241));
            // __asm { tzcnt   edx, ecx }
            l.v262 = (0_i64 as i8);
            return Some(479);
        }
        479 => {
            // v241->m128i_i8[_RDX] = v255;
            // v241[1].m128i_i8[v256 & (_RDX - 16)] = v255;
            l.v249 = 0_i64;
            // *((_QWORD *)v249 - 3) = v251;
            // *((_QWORD *)v249 - 2) = v253;
            // *((_DWORD *)v249 - 2) = v242;
            l.v258 = (0_i64 as i128);
            // *(__m128i *)&v599.m512i_u64[2] = v258;
            l.v241 = 0_i64;
            return Some(492);
        }
        _ => None,
    }
}

// split-helper 13/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part12(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v247 = (l.v248.wrapping_add((0_i64.wrapping_add(16_i64))));
            l.v248 = (l.v248 as i64).wrapping_add(16_i64);
            return Some(465);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(if true { 484 } else { 491 });
        }
        484 => {
            // __asm { tzcnt   edi, esi }
            // _RDI = -3LL * (v599.m512i_i64[1] & (_RDX + _RDI));
            return Some(if ((0_i64 == l.v251) && (0_i64 == l.v253)) { 485 } else { 487 });
        }
        485 => {
            return Some(491);
        }
        486 => {
            return Some(487);
        }
        487 => {
            // _RDI = (unsigned int)(_ESI - 1);
            // LOWORD(_RDI) = _ESI & (_ESI - 1);
            // _ESI = _RDI;
            return Some(if (0_i64 == 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(470);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(483);
        }
        491 => {
            l.v249 = 0_i64;
            return Some(492);
        }
        492 => {
            // *((_DWORD *)v565[0] + v242++) = *((_DWORD *)v249 - 2);
            return Some(if (l.v242 != l._r8) { 460 } else { 493 });
        }
        493 => {
            l.v233 = (0_i64 as u64);
            l.v264 = 0_i64;
            l.v265 = (0_i64 as u64);
            l.v64 = (l.v243 as u64);
            return Some(494);
        }
        494 => {
            l.v266 = (0_i64 as i128);
            // v604[1] = *((__m128i *)&off_326F5A0 + 1);
            l.v267 = (0_i64 as i128);
            // v604[0] = (__m128i)off_326F5A0;
            // _RCX = 0xAAAAAAAAAAAAAAABLL;
            l.v269 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v265 as i64).wrapping_div(_d) } }))) as u64);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            // v561[0] = (void *)v64;
            return Some(if ((l.v269 as i64) <= 2_i64) { 495 } else { 497 });
        }
        495 => {
            // *(_QWORD *)&v601 = 0;
            // *((_QWORD *)&v601 + 1) = 4;
            // *(_QWORD *)&v602 = 0;
            // *(__m256i *)v584 = off_326F5A0;
            // v572[0] = &byte_4;
            return Some(592);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v271 = (0_i64 as u64);
            l.v215 = (-1_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v273 = 0_i64;
            return Some(498);
        }
        498 => {
            l.v274 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v274 as i64)) { 499 } else { 500 });
        }
        499 => {
            panic!("index out of bounds");
            return Some(500);
        }
        500 => {
            l.v275 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v275 as i64)) { 501 } else { 502 });
        }
        501 => {
            panic!("index out of bounds");
            return Some(502);
        }
        502 => {
            l.v276 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v276 as i64)) { 503 } else { 504 });
        }
        503 => {
            panic!("index out of bounds");
            return Some(504);
        }
        504 => {
            l._r8 = 0_i64;
            // _RDI = *((unsigned int *)v565[0] + v274);
            l.v277 = (0_i64 as u32);
            // _RCX = *((unsigned int *)v565[0] + v276);
            // ptr[0] = (void *)__PAIR64__(v277, _RDI);
            // LODWORD(ptr[1]) = _RCX;
            // v569[0] = v264;
            // v566.m128_u64[0] = v269;
            return Some(if ((0_i64 != 0_i64) && ((0_i64 != (l.v277 as i64)) && ((l.v277 as i64) != 0_i64))) { 505 } else { 552 });
        }
        505 => {
            l._r8 = 0_i64;
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(if (2_i64 != 0_i64) { 508 } else { 551 });
        }
        508 => {
            l.v285 = 0_i64;
            l.v286 = l._r8;
            return Some(if (l.v285 == 2_i64) { 509 } else { 510 });
        }
        509 => {
            l.v286 = 0_i64;
            return Some(510);
        }
        510 => {
            l.v287 = (0_i64 as u32);
            l.v288 = (0_i64 != 0_i64);
            l.v289 = (l.v285.wrapping_sub(1_i64));
            return Some(if ((l.v288 as i64) != 0_i64) { 511 } else { 512 });
        }
        511 => {
            l.v289 = 2_i64;
            return Some(512);
        }
        512 => {
            l.v290 = (0_i64 as u32);
            l.v173 = 0_i64;
            l.v291 = (l.v287 as i64);
            l.v292 = (l.v287 as i64);
            return Some(if ((l.v290 as i64) > (l.v287 as i64)) { 513 } else { 514 });
        }
        513 => {
            l.v292 = (l.v290 as i64);
            return Some(514);
        }
        514 => {
            return Some(if ((l.v290 as i64) < (l.v287 as i64)) { 515 } else { 516 });
        }
        515 => {
            l.v291 = (l.v290 as i64);
            return Some(516);
        }
        516 => {
            l.v293 = ((((-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul(l.v291)).wrapping_add(l.v292)))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v294 = (((l.v293 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v295 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v284 = 0_i64;
            l.v283 = (l.v293 as i64);
            return Some(517);
        }
        517 => {
            return Some(if true { 518 } else { 538 });
        }
        518 => {
            // _RCX = v273 & v283;
            l.v278 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            // _RDI = (unsigned int)_mm_movemask_epi8((__m128i)v212);
            return Some(if (0_i64 != 0_i64) { 519 } else { 533 });
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part13(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(if true { 521 } else { 528 });
        }
        521 => {
            l.v279 = l._r8;
            // __asm { tzcnt   r8d, edi }
            l.v280 = (-3_i64.wrapping_mul((l.v273 & (0_i64.wrapping_add(l._r8)))));
            return Some(if ((0_i64 == l.v291) && (0_i64 == l.v292)) { 522 } else { 524 });
        }
        522 => {
            return Some(528);
        }
        523 => {
            return Some(524);
        }
        524 => {
            l.v281 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v281 = ((((l.v281 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as u32);
            l.v59 = (0_i64 != 0_i64);
            // _RDI = v281;
            l._r8 = l.v279;
            return Some(if ((l.v59 as i64) != 0_i64) { 525 } else { 527 });
        }
        525 => {
            return Some(534);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(520);
        }
        528 => {
            // ++*(_DWORD *)(v271 + 8 * v280 - 16);
            l._r8 = l.v279;
            return Some(if (l.v279 == 3_i64) { 529 } else { 531 });
        }
        529 => {
            return Some(553);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(506);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v282 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(538);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v283 = (l.v284.wrapping_add((0_i64.wrapping_add(16_i64))));
            l.v284 = (l.v284 as i64).wrapping_add(16_i64);
            return Some(517);
        }
        538 => {
            return Some(if (0_i64 == 0_i64) { 539 } else { 540 });
        }
        539 => {
            // v572[0] = (void *)_R8;
            // v581.m128_i32[0] = v173;
            // sub_1D7A00( v604, &v604[2], v271, _RCX, _R8, 0xF1357AEA2E62A9C5LL, *(double *)v258.m128i_i64, *(double *)v282.m128i_i64, *(double *)v212....
            l.v173 = 0_i64;
            l._r8 = 0_i64;
            l.v215 = (-1_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            l.v273 = 0_i64;
            l.v271 = (0_i64 as u64);
            return Some(540);
        }
        540 => {
            l.v296 = (l.v273 & (l.v293 as i64));
            // _EAX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v271 + v296)));
            return Some(if (0_i64 == 0_i64) { 541 } else { 544 });
        }
        541 => {
            // _RCX = 16;
            return Some(542);
        }
        542 => {
            l.v296 = (l.v273 & (0_i64.wrapping_add(l.v296)));
            // _EAX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v271 + v296)));
            // _RCX += 16;
            return Some(if (0_i64 == 0_i64) { 542 } else { 543 });
        }
        543 => {
            return Some(544);
        }
        544 => {
            // __asm { tzcnt   ecx, eax }
            // _RCX = v273 & (v296 + _RCX);
            l.v299 = (0_i64 as i8);
            return Some(if ((l.v299 as i64) >= 0_i64) { 545 } else { 546 });
        }
        545 => {
            // _EAX = _mm_movemask_epi8(_mm_load_si128((const __m128i *)v271));
            // __asm { tzcnt   ecx, eax }
            l.v299 = (0_i64 as i8);
            return Some(546);
        }
        546 => {
            // _RDI = v273 & (_RCX - 16);
            // *(_BYTE *)(v271 + _RCX) = v294;
            // *(_BYTE *)(v271 + _RDI + 16) = v294;
            // _RCX = -3 * _RCX;
            // *(_DWORD *)(v271 + 8 * _RCX - 24) = v291;
            // *(_DWORD *)(v271 + 8 * _RCX - 20) = v292;
            // *(_DWORD *)(v271 + 8 * _RCX - 16) = 1;
            // *(_DWORD *)(v271 + 8 * _RCX - 12) = v287;
            // *(_DWORD *)(v271 + 8 * _RCX - 8) = v290;
            // *(_DWORD *)(v271 + 8 * _RCX - 4) = v173;
            l.v258 = (0_i64 as i128);
            // v604[1] = v258;
            return Some(if (l._r8 != 3_i64) { 547 } else { 549 });
        }
        547 => {
            return Some(507);
        }
        548 => {
            return Some(549);
        }
        549 => {
            return Some(551);
        }
        550 => {
            return Some(507);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v264 = (0_i64.wrapping_add(12_i64));
            l.v269 = ((0_i64.wrapping_sub(3_i64)) as u64);
            l.v233 = (0_i64 as u64);
            return Some(if ((0_i64.wrapping_sub(3_i64)) >= 3_i64) { 498 } else { 554 });
        }
        554 => {
            l.v301 = 0_i64;
            l.v302 = 0_i64;
            // *(_QWORD *)&v601 = 0;
            // *((_QWORD *)&v601 + 1) = 4;
            // *(_QWORD *)&v602 = 0;
            return Some(if (0_i64 != 0_i64) { 555 } else { 559 });
        }
        555 => {
            // _RCX = (24 * v604[0].m128i_i64[1]) & 0xFFFFFFFFFFFFFFF0LL;
            l.v173 = (0_i64.wrapping_sub((0_i64.wrapping_sub(32_i64))));
            // LOBYTE(v569[0]) = _RCX + v604[0].m128i_i64[1] == -49;
            return Some(if (0_i64 != 0_i64) { 556 } else { 558 });
        }
        556 => {
            return Some(561);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(581);
        }
        559 => {
            // LOBYTE(v569[0]) = 1;
            return Some(if (0_i64 != 0_i64) { 560 } else { 580 });
        }
        _ => None,
    }
}

// split-helper 15/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part14(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v258 = (0_i64 as i128);
            // _RCX = (unsigned int)~_mm_movemask_epi8(v258);
            l.v303 = (0_i64.wrapping_add(16_i64));
            l.v304 = 4_i64;
            l.v64 = (0_i64 as u64);
            l.v305 = (0_i64 as i128);
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(if true { 564 } else { 565 });
        }
        564 => {
            l.v258 = (0_i64 as i128);
            l.v301 = (l.v301 as i64).wrapping_sub(384_i64);
            l.v303 = (l.v303 as i64).wrapping_add(1_i64) as i64;
            // _RCX = (unsigned int)_mm_movemask_epi8(v258);
            return Some(563);
        }
        565 => {
            // _EBX = _RCX;
            // __asm { tzcnt   ecx, ebx }
            l.v308 = (-3_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 == 1_i64) { 566 } else { 577 });
        }
        566 => {
            l._r8 = (l.v233 as i64);
            l.v309 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v309 as i64)) { 567 } else { 568 });
        }
        567 => {
            panic!("index out of bounds");
            return Some(568);
        }
        568 => {
            l.v310 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v310 as i64)) { 569 } else { 570 });
        }
        569 => {
            panic!("index out of bounds");
            return Some(570);
        }
        570 => {
            l.v271 = (0_i64 as u64);
            l.v258 = (0_i64 as i128);
            l.v311 = (0_i64 as i128);
            l.v312 = (0_i64 as i128);
            // v215.m128_u64[0] = _mm_shuffle_ps(v312, v312, 85).m128_u64[0];
            // v215.m128_f32[0] = v215.m128_f32[0] + v312.m128_f32[0];
            l.v212 = (0_i64 as i128);
            // v212.m128_f32[0] = fsqrt(v215.m128_f32[0]);
            return Some(if (0_i64 >= 0_i64) { 571 } else { 576 });
        }
        571 => {
            // _RDI = *(unsigned int *)(v301 + 8 * v308 - 4);
            return Some(if ((l.v233 as i64) <= 0_i64) { 572 } else { 573 });
        }
        572 => {
            panic!("index out of bounds");
            return Some(573);
        }
        573 => {
            l.v212 = (0_i64 as i128);
            l.v313 = (0_i64 as i128);
            l.v314 = (0_i64 as i128);
            l.v315 = ((0_i64.wrapping_add(0_i64)) as f32);
            l.v316 = (0_i64 as u32);
            l.v271 = ((((l.v271 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as u64);
            return Some(if ((l.v64 as i64) == (l.v601 as i64)) { 574 } else { 575 });
        }
        574 => {
            // v566.m128_u64[0] = v64;
            // v572[0] = (void *)v173;
            l.v581 = ((l.v313 as i64) as i128);
            // v608.m128_i8[0] = v315 > 0.0;
            // sub_1E21D0( &v601, v64, v271, 0, v233, 0xF1357AEA2E62A9C5LL, v315, *(double *)v314.m128_u64, *(double *)v212.m128_u64, *(double *)v313.m1...
            l.v271 = (0_i64 as u64);
            l.v316 = (0_i64 as u32);
            l.v313 = ((l.v581 as i64) as i128);
            l.v305 = (0_i64 as i128);
            l.v173 = 0_i64;
            l.v267 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v64 = (0_i64 as u64);
            l.v233 = (0_i64 as u64);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            l.v304 = 0_i64;
            return Some(575);
        }
        575 => {
            l.v316 = ((((l.v316 as i64) & !0xFF_i64) | ((l.v271 as i64) & 0xFF_i64)) as u32);
            l.v258 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            l.v306 = (16_i64.wrapping_mul((l.v64 as i64)));
            // *(_DWORD *)(v304 + v306) = v309;
            // *(_DWORD *)(v304 + v306 + 4) = v310;
            // _mm_storel_ps((double *)(v304 + 16 * v64++ + 8), v215);
            // *(_QWORD *)&v602 = v64;
            return Some(576);
        }
        576 => {
            return Some(577);
        }
        577 => {
            // _RCX = _EBX & (unsigned int)(_EBX - 1);
            l.v302 = (l.v302 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v302 != 0_i64) { 562 } else { 578 });
        }
        578 => {
            return Some(582);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v64 = (0_i64 as u64);
            return Some(582);
        }
        582 => {
            // v566.m128_u64[0] = v64;
            return Some(if ((0_i64 & 0xFF_i64) == 0_i64) { 583 } else { 584 });
        }
        583 => {
            // free((void *)v173);
            l.v267 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v64 = (0_i64 as u64);
            l.v233 = (0_i64 as u64);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            return Some(584);
        }
        584 => {
            // v572[0] = *((void **)&v601 + 1);
            return Some(if ((l.v64 as i64) >= 2_i64) { 585 } else { 590 });
        }
        585 => {
            return Some(if ((l.v64 as i64) >= 21_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(721);
        }
        587 => {
            return Some(588);
        }
        588 => {
            // sub_113BF60(v572[0], v64, v271, _RCX, _R8, 0xF1357AEA2E62A9C5LL);
            return Some(589);
        }
        589 => {
            l.v266 = (0_i64 as i128);
            // *(__m256i *)v584 = off_326F5A0;
            l.v267 = (0_i64 as i128);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            l.v233 = (0_i64 as u64);
            l.v64 = (0_i64 as u64);
            l.v272 = (0_i64 as i128);
            return Some(598);
        }
        590 => {
            // *(__m128i *)&v584[16] = v266;
            // *(_OWORD *)v584 = v267;
            return Some(if ((l.v64 as i64) == 0_i64) { 591 } else { 597 });
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v614 = ((l.v266 as i64) as i128);
            // *(_OWORD *)ptr = v267;
            l.v358 = (1_i64 as i8);
            l.v359 = 0_i64;
            l.v39 = (0_i64 as u64);
            // _RDX = 0;
            l.v360 = 0_i64;
            return Some(if ((l.v233 as i64) == 0_i64) { 593 } else { 595 });
        }
        593 => {
            return Some(713);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(716);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v317 = 0_i64;
            l.v318 = (0_i64.wrapping_add((16_i64.wrapping_mul((l.v64 as i64)))));
            l.v215 = (-1_i64 as i128);
            l.v319 = 0_i64;
            return Some(599);
        }
        599 => {
            l.v326 = 0_i64;
            l.v327 = (0_i64 as i32);
            l.v328 = (0_i64 as i128);
            l.v329 = ((((-1065810590584100411_i64.wrapping_mul(0_i64)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v330 = (((l.v329 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v331 = (0_i64 as i128);
            l.v332 = (0_i64 as i128);
            l.v333 = (0_i64 as i128);
            l.v334 = 0_i64;
            l.v335 = (l.v329 as i64);
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part15(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(if true { 601 } else { 617 });
        }
        601 => {
            l.v336 = (0_i64 & l.v335);
            l.v337 = (0_i64 as i128);
            l.v338 = (0_i64 as i128);
            // _EDI = _mm_movemask_epi8(v338);
            return Some(if (0_i64 != 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(617);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v340 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 606 } else { 616 });
        }
        606 => {
            return Some(if (0_i64 == 0_i64) { 607 } else { 608 });
        }
        607 => {
            // *(__m128i *)v569 = v328;
            // sub_1D0390( v584, v319, v334, *(_QWORD *)&v584[8], _R8, 0xF1357AEA2E62A9C5LL, *(double *)v333.m128i_i64, *(double *)v340.m128i_i64, *(dou...
            l.v328 = (0_i64 as i128);
            l.v319 = 0_i64;
            l.v215 = (-1_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v233 = (0_i64 as u64);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            l.v331 = (0_i64 as i128);
            return Some(608);
        }
        608 => {
            l.v348 = (0_i64 & (l.v329 as i64));
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v331 + v348)));
            return Some(if (0_i64 == 0_i64) { 609 } else { 612 });
        }
        609 => {
            l.v355 = 16_i64;
            return Some(610);
        }
        610 => {
            l.v348 = (0_i64 & (l.v355.wrapping_add(l.v348)));
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v331 + v348)));
            l.v355 = (l.v355 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 610 } else { 611 });
        }
        611 => {
            return Some(612);
        }
        612 => {
            // __asm { tzcnt   edx, edx }
            // _RDX = *((_QWORD *)&v331 + 1) & (v348 + _RDX);
            l._r8 = 0_i64;
            return Some(if ((l._r8 & 128_i64) == 0_i64) { 613 } else { 614 });
        }
        613 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_load_si128((const __m128i *)v331));
            // __asm { tzcnt   edx, edx }
            l._r8 = 0_i64;
            return Some(614);
        }
        614 => {
            // *(_BYTE *)(v331 + _RDX) = v330;
            // *(_BYTE *)(v331 + (*((_QWORD *)&v331 + 1) & (_RDX - 16)) + 16) = v330;
            l.v341 = ((l.v331 as i64).wrapping_sub((24_i64.wrapping_mul(0_i64))));
            l._r8 = (((l._r8 as i64) & !0xFF_i64) | ((l._r8 & 1_i64) & 0xFF_i64));
            // *(_DWORD *)(v341 - 24) = v327;
            l.v342 = (0_i64 as i128);
            // *(__m128i *)(v341 - 20) = _mm_unpacklo_epi64((__m128i)0LL, v328);
            // *(_DWORD *)(v341 - 4) = 0;
            // *(__m128i *)&v584[16] = _mm_sub_epi64( _mm_load_si128((const __m128i *)&v584[16]), (__m128i)_mm_shuffle_ps((__m128)_mm_cvtsi32_si128((uns...
            l.v343 = (1_i64 as i32);
            return Some(627);
        }
        615 => {
            return Some(616);
        }
        616 => {
            l.v335 = (l.v334.wrapping_add((l.v336.wrapping_add(16_i64))));
            l.v334 = (l.v334 as i64).wrapping_add(16_i64);
            return Some(600);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(if true { 619 } else { 626 });
        }
        619 => {
            // __asm { tzcnt   r8d, edi }
            l._r8 = (-3_i64.wrapping_mul((0_i64 & (l.v336.wrapping_add(l._r8)))));
            return Some(if (0_i64 == (l.v327 as i64)) { 620 } else { 622 });
        }
        620 => {
            return Some(626);
        }
        621 => {
            return Some(622);
        }
        622 => {
            l._r8 = (0_i64.wrapping_sub(1_i64));
            l._r8 = (((l._r8 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64));
            // _EDI = _R8;
            return Some(if (l._r8 == 0_i64) { 623 } else { 625 });
        }
        623 => {
            return Some(605);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(618);
        }
        626 => {
            l.v341 = (0_i64.wrapping_add((8_i64.wrapping_mul(l._r8))));
            l.v342 = (0_i64 as i128);
            l.v343 = ((0_i64.wrapping_add(1_i64)) as i32);
            return Some(627);
        }
        627 => {
            // _mm_storel_ps((double *)(v341 - 20), _mm_add_ps(v342, (__m128)v328));
            // *(_DWORD *)(v341 - 4) = v343;
            l.v344 = ((((-1065810590584100411_i64.wrapping_mul(l.v326)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v351 = (((l.v344 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v352 = (0_i64 as i128);
            l.v353 = (0_i64 as i128);
            l.v325 = 0_i64;
            l.v324 = (l.v344 as i64);
            return Some(628);
        }
        628 => {
            return Some(if true { 629 } else { 645 });
        }
        629 => {
            l.v320 = (0_i64 & l.v324);
            l.v321 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            // _RDI = (unsigned int)_mm_movemask_epi8((__m128i)v212);
            return Some(if (0_i64 != 0_i64) { 630 } else { 632 });
        }
        630 => {
            return Some(645);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v323 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 634 } else { 644 });
        }
        634 => {
            return Some(if (0_i64 == 0_i64) { 635 } else { 636 });
        }
        635 => {
            l.v356 = l.v319;
            // *(__m128i *)v569 = v328;
            // sub_1D0390( v584, v319, v325, *((_QWORD *)&v331 + 1), _R8, 0xF1357AEA2E62A9C5LL, *(double *)v353.m128i_i64, *(double *)v323.m128i_i64, *(...
            l.v328 = (0_i64 as i128);
            l.v319 = l.v356;
            l.v215 = (-1_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            l.v233 = (0_i64 as u64);
            // _R9 = 0xF1357AEA2E62A9C5LL;
            l.v331 = (0_i64 as i128);
            return Some(636);
        }
        636 => {
            l.v344 = (((l.v344 as i64) & 0_i64) as u64);
            // _EDX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v331 + v344)));
            return Some(if (0_i64 == 0_i64) { 637 } else { 640 });
        }
        637 => {
            l.v354 = 16_i64;
            return Some(638);
        }
        638 => {
            l.v344 = ((0_i64 & (l.v354.wrapping_add((l.v344 as i64)))) as u64);
            // _EDX = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)(v331 + v344)));
            l.v354 = (l.v354 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 638 } else { 639 });
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part16(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            // __asm { tzcnt   r8d, edx }
            l._r8 = (0_i64 & ((l.v344 as i64).wrapping_add(l._r8)));
            l.v347 = (0_i64 as i8);
            return Some(if ((l.v347 as i64) >= 0_i64) { 641 } else { 642 });
        }
        641 => {
            // _EDX = _mm_movemask_epi8(_mm_load_si128((const __m128i *)v331));
            // __asm { tzcnt   r8d, edx }
            l.v347 = (0_i64 as i8);
            return Some(642);
        }
        642 => {
            // *(_BYTE *)(v331 + _R8) = v351;
            // *(_BYTE *)(v331 + (*((_QWORD *)&v331 + 1) & (_R8 - 16)) + 16) = v351;
            l._r8 = (l._r8.wrapping_neg());
            // _RDI = 3 * _R8;
            // _RCX = v331 + 24 * _R8;
            // *(_DWORD *)(_RCX - 24) = v326;
            // *(__m128i *)(_RCX - 20) = _mm_unpacklo_epi64((__m128i)0LL, v328);
            // *(_DWORD *)(_RCX - 4) = 0;
            l.v321 = (0_i64 as i128);
            // *(__m128i *)&v584[16] = _mm_sub_epi64(_mm_load_si128((const __m128i *)&v584[16]), v321);
            return Some(655);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v324 = (l.v325.wrapping_add((l.v320.wrapping_add(16_i64))));
            l.v325 = (l.v325 as i64).wrapping_add(16_i64);
            return Some(628);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(if true { 647 } else { 654 });
        }
        647 => {
            // __asm { tzcnt   r8d, edi }
            l._r8 = (-3_i64.wrapping_mul((0_i64 & (l.v320.wrapping_add(l._r8)))));
            return Some(if (0_i64 == l.v326) { 648 } else { 650 });
        }
        648 => {
            return Some(654);
        }
        649 => {
            return Some(650);
        }
        650 => {
            l._r8 = (0_i64.wrapping_sub(1_i64));
            l._r8 = (((l._r8 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64));
            // _RDI = (unsigned int)_R8;
            return Some(if (l._r8 == 0_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(633);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(646);
        }
        654 => {
            // _RCX = v331 + 8 * _R8;
            return Some(655);
        }
        655 => {
            // _mm_storel_ps((double *)(_RCX - 20), _mm_add_ps((__m128)v328, (__m128)*(unsigned __int64 *)(_RCX - 20)));
            // ++*(_DWORD *)(_RCX - 4);
            l.v317 = (l.v317 as i64).wrapping_add(16_i64);
            return Some(if (l.v317 != l.v318) { 599 } else { 656 });
        }
        656 => {
            l.v369 = 0_i64;
            l.v64 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 657 } else { 658 });
        }
        657 => {
            // _RCX = (24LL * *(_QWORD *)&v584[8]) & 0xFFFFFFFFFFFFFFF0LL;
            l.v344 = ((0_i64.wrapping_sub((0_i64.wrapping_sub(32_i64)))) as u64);
            l.v370 = ((0_i64.wrapping_add(0_i64)) != 0_i64);
            return Some(659);
        }
        658 => {
            l.v370 = (1_i64 != 0_i64);
            return Some(659);
        }
        659 => {
            // _RDX = v566.m128_u64[0];
            l.v372 = (0_i64 as i128);
            l.v614 = ((l.v266 as i64) as i128);
            // *(_OWORD *)ptr = v267;
            return Some(if (0_i64 == 0_i64) { 660 } else { 662 });
        }
        660 => {
            l.v359 = 0_i64;
            l.v39 = (0_i64 as u64);
            return Some(709);
        }
        661 => {
            return Some(662);
        }
        662 => {
            // _EBP = ~_mm_movemask_epi8(v372);
            l.v530 = (0_i64.wrapping_add(16_i64));
            l.v531 = 0_i64;
            // v581.m128_i8[0] = v370;
            // HIDWORD(_RAX) = (unsigned __int64)sub_1D9AC0( ptr, *(_QWORD *)&v584[24], v615, _RCX, _R8, 0xF1357AEA2E62A9C5LL, *(double *)v372.m128i_i64...
            // _R9 = v531;
            l.v533 = (0_i64 as i128);
            l.v233 = (0_i64 as u64);
            l.v370 = (0_i64 != 0_i64);
            l.v534 = (1065353216_i64 as i128);
            l.v535 = (0_i64 as i128);
            l.v536 = (-1_i64 as i128);
            return Some(663);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(if (2_i64 != 0_i64) { 665 } else { 708 });
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(if (0_i64 == 0_i64) { 667 } else { 668 });
        }
        667 => {
            l.v543 = (0_i64 as i128);
            l.v369 = (l.v369 as i64).wrapping_sub(384_i64);
            l.v530 = (l.v530 as i64).wrapping_add(1_i64) as i64;
            // _EBP = _mm_movemask_epi8(v543);
            // LOWORD(_EBP) = ~(_WORD)_EBP;
            return Some(666);
        }
        668 => {
            // v569[0] = (void *)v530;
            // __asm { tzcnt   eax, ebp }
            l.v544 = (-3_i64.wrapping_mul(0_i64));
            l.v545 = (0_i64 as i128);
            // v545.m128_f32[0] = (float)*(int *)(v369 + 8 * v544 - 4);
            l.v546 = (0_i64 as i128);
            l.v547 = (0_i64 as i128);
            l.v548 = (0_i64 as i128);
            // v549 = v548.m128_f32[0] < 0.000099999997;
            l.v550 = (0_i64 as i128);
            l.v551 = (0_i64 as i128);
            l.v552 = (0_i64 as i128);
            // *(_QWORD *)&v553 = _mm_shuffle_ps(v552, v552, 85).m128_u64[0];
            // *(float *)&v553 = *(float *)&v553 + v552.m128_f32[0];
            l.v554 = ((((l.v554 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as f64);
            // *(float *)&v554 = fsqrt(*(float *)&v553);
            l.v555 = ((l.v534 as i64) as i128);
            // v555.m128_f32[0] = v534.m128_f32[0] / *(float *)&v554;
            l.v215 = (0_i64 as i128);
            return Some(if (0_i64 <= 0_i64) { 669 } else { 670 });
        }
        669 => {
            l.v215 = ((l.v551 as i64) as i128);
            return Some(670);
        }
        670 => {
            l.v556 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 671 } else { 672 });
        }
        671 => {
            l.v559 = 0_i64;
            l.v608 = ((l.v215 as i64) as i128);
            // sub_1D9AC0( ptr, 1, v615, v549, _R8, _R9, *(double *)v551.m128_u64, v554, v553, *(double *)v215.m128_u64, *(double *)v533.m128_u64);
            l.v215 = ((l.v608 as i64) as i128);
            l.v536 = (-1_i64 as i128);
            l.v535 = (0_i64 as i128);
            l.v534 = (1065353216_i64 as i128);
            // _R9 = v559;
            l.v533 = (0_i64 as i128);
            l.v233 = (0_i64 as u64);
            l.v370 = (0_i64 != 0_i64);
            return Some(672);
        }
        672 => {
            // _EBP &= _EBP - 1;
            // --_R9;
            // _RAX = (unsigned int)v556;
            l.v542 = ((((-1065810590584100411_i64.wrapping_mul(l.v556)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v359 = 0_i64;
            l.v39 = (0_i64 as u64);
            // _RCX = v542 >> 57;
            l.v557 = (0_i64 as i128);
            l.v558 = (0_i64 as i128);
            // _RDI = 0;
            l.v64 = (0_i64 as u64);
            return Some(673);
        }
        673 => {
            return Some(if true { 674 } else { 698 });
        }
        674 => {
            l.v537 = (0_i64 & (l.v542 as i64));
            l.v538 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 675 } else { 689 });
        }
        675 => {
            return Some(676);
        }
        676 => {
            return Some(if true { 677 } else { 684 });
        }
        677 => {
            l.v539 = 0_i64;
            // __asm { tzcnt   r9d, r8d }
            l.v540 = (-3_i64.wrapping_mul((0_i64 & (l.v537.wrapping_add(0_i64)))));
            return Some(if (0_i64 == 0_i64) { 678 } else { 680 });
        }
        678 => {
            return Some(684);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part17(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            l.v541 = ((l._r8.wrapping_sub(1_i64)) as u32);
            l.v541 = ((((l.v541 as i64) & !0xFFFF_i64) | ((l._r8 & (l._r8.wrapping_sub(1_i64))) & 0xFFFF_i64)) as u32);
            l.v59 = (0_i64 != 0_i64);
            l._r8 = (l.v541 as i64);
            // _R9 = v539;
            l.v370 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 681 } else { 683 });
        }
        681 => {
            return Some(690);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(676);
        }
        684 => {
            // _RAX = (unsigned __int64)ptr[0] + 4 * v540;
            // _mm_storel_ps((double *)(_RAX - 8), v215);
            // _R9 = v539;
            l.v370 = (0_i64 != 0_i64);
            l.v530 = 0_i64;
            // _RDX = v566.m128_u64[0];
            return Some(if (0_i64 == 0_i64) { 685 } else { 687 });
        }
        685 => {
            return Some(709);
        }
        686 => {
            return Some(687);
        }
        687 => {
            return Some(663);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(if (0_i64 == 1_i64) { 691 } else { 693 });
        }
        691 => {
            return Some(698);
        }
        692 => {
            return Some(693);
        }
        693 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(v538);
            return Some(if (0_i64 != 0_i64) { 694 } else { 696 });
        }
        694 => {
            // __asm { tzcnt   edx, edx }
            // _RDX = (unsigned __int64)ptr[1] & (v537 + _RDX);
            return Some(698);
        }
        695 => {
            return Some(696);
        }
        696 => {
            // _RDI = 0;
            return Some(697);
        }
        697 => {
            l.v542 = (((l.v64 as i64).wrapping_add((l.v537.wrapping_add(16_i64)))) as u64);
            l.v64 = ((l.v64 as i64).wrapping_add(16_i64) as u64);
            l.v233 = (0_i64 as u64);
            l.v533 = (0_i64 as i128);
            l.v370 = (0_i64 != 0_i64);
            l.v536 = (-1_i64 as i128);
            return Some(673);
        }
        698 => {
            return Some(if (0_i64 == 0_i64) { 699 } else { 701 });
        }
        699 => {
            // _RDI = 1;
            return Some(697);
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v64 = (0_i64 as u64);
            return Some(if (((l.v64 as i64) & 128_i64) == 0_i64) { 702 } else { 703 });
        }
        702 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_load_si128((const __m128i *)ptr[0]));
            // __asm { tzcnt   edx, edx }
            l.v64 = (0_i64 as u64);
            return Some(703);
        }
        703 => {
            l.v64 = ((((l.v64 as i64) & !0xFF_i64) | (((l.v64 as i64) & 1_i64) & 0xFF_i64)) as u64);
            // _RDI = (unsigned __int64)ptr[1] & (_RDX - 16);
            // *((_BYTE *)ptr[0] + _RDX) = _RCX;
            // *((_BYTE *)v359 + _RDI + 16) = _RCX;
            l.v614 = (0_i64 as i128);
            // _RCX = -3LL * _RDX;
            // *((_DWORD *)v359 - 3 * _RDX - 3) = _RAX;
            // _mm_storel_ps((double *)((char *)v359 - 12 * _RDX - 8), v215);
            l.v530 = 0_i64;
            // _RDX = v566.m128_u64[0];
            return Some(if (0_i64 != 0_i64) { 704 } else { 706 });
        }
        704 => {
            return Some(664);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(708);
        }
        707 => {
            return Some(664);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(if (!((l.v370 as i64) != 0_i64)) { 710 } else { 711 });
        }
        710 => {
            // free((void *)v344);
            // _RDX = v566.m128_u64[0];
            l.v233 = (0_i64 as u64);
            return Some(711);
        }
        711 => {
            l.v358 = (0_i64 as i8);
            l.v360 = 0_i64;
            return Some(if ((l.v233 as i64) == 0_i64) { 712 } else { 715 });
        }
        712 => {
            return Some(713);
        }
        713 => {
            l.v364 = 0_i64;
            return Some(762);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.a3 = (0_i64 as u64);
            // _R13 = size[0];
            l.v361 = 0_i64;
            return Some(if (l.v361 == 0_i64) { 717 } else { 723 });
        }
        717 => {
            return Some(718);
        }
        718 => {
            panic!("allocation failed");
            return Some(719);
        }
        719 => {
            panic!("allocation failed");
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part18(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            panic!("allocation failed");
            return Some(721);
        }
        721 => {
            // sub_10B3BA0(v572[0], v64, v271, _RCX, _R8, _R9, *(double *)v258.m128i_i64);
            return Some(589);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l.v362 = l.v361;
            return Some(if (l.v360 != 0_i64) { 724 } else { 751 });
        }
        724 => {
            l.v233 = (0_i64 as u64);
            l.v363 = 0_i64;
            l.v364 = l.v362;
            return Some(725);
        }
        725 => {
            return Some(if true { 726 } else { 750 });
        }
        726 => {
            // _RCX = v363++;
            l.v64 = (0_i64 as u64);
            l.v367 = ((((-1065810590584100411_i64.wrapping_mul((l.v64 as i64))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v212 = (0_i64 as i128);
            l.v368 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            return Some(727);
        }
        727 => {
            return Some(if true { 728 } else { 736 });
        }
        728 => {
            l.v365 = (((l.v39 as i64) & (l.v367 as i64)) as u64);
            l.v366 = (0_i64 as i128);
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 729 } else { 731 });
        }
        729 => {
            return Some(736);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 733 } else { 735 });
        }
        733 => {
            return Some(746);
        }
        734 => {
            return Some(735);
        }
        735 => {
            l.v367 = ((0_i64.wrapping_add(((l.v365 as i64).wrapping_add(16_i64)))) as u64);
            return Some(727);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(if true { 738 } else { 745 });
        }
        738 => {
            // __asm { tzcnt   r9d, r8d }
            // _R9 = -3LL * (v39 & (v365 + _R9));
            return Some(if ((l.v64 as i64) == 0_i64) { 739 } else { 741 });
        }
        739 => {
            return Some(745);
        }
        740 => {
            return Some(741);
        }
        741 => {
            // _R9 = (unsigned int)(_R8 - 1);
            // LOWORD(_R9) = _R8 & (_R8 - 1);
            l._r8 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 742 } else { 744 });
        }
        742 => {
            return Some(732);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(737);
        }
        745 => {
            l.v215 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            return Some(746);
        }
        746 => {
            // _mm_storel_ps(&v364[_RCX], v212);
            return Some(if (l.v363 == (l.v233 as i64)) { 747 } else { 749 });
        }
        747 => {
            // _RDX = a3;
            return Some(762);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(725);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v364 = l.v361;
            return Some(if (0_i64 < 4_i64) { 752 } else { 754 });
        }
        752 => {
            l.v233 = (0_i64 as u64);
            l.v371 = (0_i64 as u64);
            // _RDX = a3;
            return Some(758);
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v233 = (0_i64 as u64);
            l.v371 = ((0_i64 & -4_i64) as u64);
            // _RCX = 0;
            l.v373 = 0_i64;
            return Some(755);
        }
        755 => {
            l.v374 = (0_i64 as i128);
            // *(__m128i *)&v364[_RCX] = _mm_loadu_si128((const __m128i *)&v373[8 * _RCX]);
            // *(__m128i *)&v364[_RCX + 2] = v374;
            // _RCX += 4;
            return Some(if ((l.v371 as i64) != 0_i64) { 755 } else { 756 });
        }
        756 => {
            // _RDX = a3;
            return Some(if ((l.v233 as i64) != (l.v371 as i64)) { 757 } else { 761 });
        }
        757 => {
            return Some(758);
        }
        758 => {
            // _RCX = (__int64)v561[0];
            return Some(759);
        }
        759 => {
            // v364[v371] = *(double *)(_RCX + 8 * v371);
            l.v371 = (l.v371 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v233 as i64) != (l.v371 as i64)) { 759 } else { 760 });
        }
        _ => None,
    }
}

// split-helper 20/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part19(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(if (0_i64 >= 230584300921369396_i64) { 763 } else { 765 });
        }
        763 => {
            return Some(764);
        }
        764 => {
            panic!("capacity overflow");
            return Some(765);
        }
        765 => {
            // v569[0] = v364;
            // v566.m128_u64[0] = _RDX;
            return Some(if ((40_i64.wrapping_mul(0_i64)) != 0_i64) { 766 } else { 828 });
        }
        766 => {
            // _R13 = _RDX;
            // size[0] = 40 * _RDX;
            l.v375 = 0_i64;
            l.v233 = (0_i64 as u64);
            l.a3 = (l.v375 as u64);
            l.v376 = l.v562;
            l.v377 = (0_i64 as u32);
            return Some(if (l.v375 != 0_i64) { 767 } else { 826 });
        }
        767 => {
            // v581.m128_u64[0] = _R13;
            l.v378 = 0_i64;
            return Some(if ((l.v358 as i64) != 0_i64) { 768 } else { 770 });
        }
        768 => {
            return Some(832);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(if (l.v360 == 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(773);
        }
        773 => {
            panic!("runtime panic");
            return Some(774);
        }
        774 => {
            // _RCX = 0;
            return Some(775);
        }
        775 => {
            l.v419 = (0_i64 as u64);
            l.v420 = ((((-1065810590584100411_i64.wrapping_mul((l.v419 as i64))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v421 = (0_i64 as u64);
            l.v422 = (0_i64 as i128);
            l.v423 = (0_i64 as i128);
            return Some(776);
        }
        776 => {
            return Some(if true { 777 } else { 785 });
        }
        777 => {
            l.v425 = (((l.v39 as i64) & (l.v420 as i64)) as u64);
            l.v426 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v426, v423));
            return Some(if (0_i64 != 0_i64) { 778 } else { 780 });
        }
        778 => {
            return Some(785);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            l._r8 = 0_i64;
            return Some(if (l._r8 != 0_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(773);
        }
        783 => {
            return Some(784);
        }
        784 => {
            l.v420 = ((l.k.wrapping_add(((l.v425 as i64).wrapping_add(16_i64)))) as u64);
            return Some(776);
        }
        785 => {
            return Some(786);
        }
        786 => {
            return Some(if true { 787 } else { 794 });
        }
        787 => {
            // __asm { tzcnt   r9d, r8d }
            // _R9 = -3LL * (v39 & (v425 + _R9));
            return Some(if ((l.v419 as i64) == 0_i64) { 788 } else { 790 });
        }
        788 => {
            return Some(794);
        }
        789 => {
            return Some(790);
        }
        790 => {
            // _R9 = (unsigned int)(_R8D - 1);
            // LOWORD(_R9) = _R8D & (_R8D - 1);
            // _R8D = _R9;
            return Some(if (0_i64 == 0_i64) { 791 } else { 793 });
        }
        791 => {
            return Some(781);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(786);
        }
        794 => {
            l.v429 = ((((-1065810590584100411_i64.wrapping_mul((l.v421 as i64))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v430 = (0_i64 as i128);
            l.v431 = (0_i64 as i128);
            l.v432 = (0_i64 as i128);
            return Some(795);
        }
        795 => {
            return Some(if true { 796 } else { 803 });
        }
        796 => {
            l.v434 = (((l.v39 as i64) & (l.v429 as i64)) as u64);
            l.v435 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v435, v432));
            return Some(if (0_i64 != 0_i64) { 797 } else { 799 });
        }
        797 => {
            return Some(803);
        }
        798 => {
            return Some(799);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part20(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            l.v437 = 0_i64;
            return Some(if (l.v437 != 0_i64) { 801 } else { 802 });
        }
        801 => {
            panic!("runtime panic");
            return Some(802);
        }
        802 => {
            l.v429 = ((l.m.wrapping_add(((l.v434 as i64).wrapping_add(16_i64)))) as u64);
            return Some(795);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(if true { 805 } else { 812 });
        }
        805 => {
            // __asm { tzcnt   r9d, r8d }
            // _R9 = -3LL * (v39 & (v434 + _R9));
            return Some(if ((l.v421 as i64) == 0_i64) { 806 } else { 808 });
        }
        806 => {
            return Some(812);
        }
        807 => {
            return Some(808);
        }
        808 => {
            // _R9 = (unsigned int)(_R8D - 1);
            // LOWORD(_R9) = _R8D & (_R8D - 1);
            // _R8D = _R9;
            return Some(if (0_i64 == 0_i64) { 809 } else { 811 });
        }
        809 => {
            return Some(800);
        }
        810 => {
            return Some(811);
        }
        811 => {
            return Some(804);
        }
        812 => {
            l.v438 = ((l.v233 as i64) as u64);
            return Some(if ((l.v233 as i64) <= (l.v419 as i64)) { 813 } else { 815 });
        }
        813 => {
            return Some(171);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(if ((l.v233 as i64) <= (l.v421 as i64)) { 816 } else { 817 });
        }
        816 => {
            panic!("index out of bounds");
            return Some(817);
        }
        817 => {
            l.v212 = (0_i64 as i128);
            l.v439 = (5_i64.wrapping_mul(0_i64));
            l.v64 = (0_i64 as u64);
            l.v215 = (0_i64 as i128);
            l.v440 = (0_i64 as i128);
            l.v441 = (0_i64 as i128);
            l.v442 = (0_i64 as i128);
            // *(__m128 *)(a3 + 8 * v439) = _mm_sub_ps(_mm_movelh_ps(v440, v215), v212);
            // *(__m128 *)(a3 + 8 * v439 + 16) = _mm_add_ps(_mm_shuffle_ps(v441, _mm_movelh_ps(v442, v215), 34), v212);
            // *(_DWORD *)(a3 + 8 * v439 + 32) = v419;
            // *(_DWORD *)(a3 + 8 * v439 + 36) = v421;
            // ++_RCX;
            return Some(if (0_i64 != 0_i64) { 775 } else { 818 });
        }
        818 => {
            l.v376 = l.v562;
            l.v377 = (0_i64 as u32);
            return Some(if ((l.v39 as i64) == 0_i64) { 819 } else { 821 });
        }
        819 => {
            return Some(836);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            l.v379 = ((((12_i64.wrapping_mul((l.v39 as i64))).wrapping_add(24_i64)) & -16_i64) as u64);
            return Some(if (((l.v379 as i64).wrapping_add((l.v39 as i64))) != -17_i64) { 823 } else { 824 });
        }
        823 => {
            // free((char *)v359 - v379);
            l.v377 = (0_i64 as u32);
            l.v233 = (0_i64 as u64);
            l.v376 = l.v562;
            return Some(824);
        }
        824 => {
            return Some(836);
        }
        825 => {
            return Some(826);
        }
        826 => {
            return Some(185);
        }
        827 => {
            return Some(828);
        }
        828 => {
            l.a3 = (4_i64 as u64);
            l.v376 = l.v562;
            l.v377 = (0_i64 as u32);
            // v581.m128_u64[0] = 0;
            l.v378 = 0_i64;
            return Some(if ((l.v358 as i64) == 0_i64) { 829 } else { 831 });
        }
        829 => {
            return Some(771);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(832);
        }
        832 => {
            // v566.m128_u64[0] = 0;
            return Some(if ((l.v39 as i64) != 0_i64) { 833 } else { 835 });
        }
        833 => {
            return Some(822);
        }
        834 => {
            return Some(835);
        }
        835 => {
            return Some(836);
        }
        836 => {
            return Some(if ((l.v601 as i64) != 0_i64) { 837 } else { 838 });
        }
        837 => {
            // free(v572[0]);
            l.v377 = (0_i64 as u32);
            l.v233 = (0_i64 as u64);
            l.v376 = l.v562;
            return Some(838);
        }
        838 => {
            return Some(if ((l.v233 as i64) != 0_i64) { 839 } else { 840 });
        }
        839 => {
            // free(v565[0]);
            l.v377 = (0_i64 as u32);
            l.v233 = (0_i64 as u64);
            l.v376 = l.v562;
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part21(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            // v568.m128_i32[0] |= v609.m128_i32[0];
            // v580.m128_i32[0] |= v655.m128_i32[0];
            return Some(if (0_i64 != 0_i64) { 841 } else { 844 });
        }
        841 => {
            l.v380 = (((24_i64.wrapping_mul(0_i64)) & -16_i64) as u64);
            return Some(if (((l.v380 as i64).wrapping_add(0_i64)) != -49_i64) { 842 } else { 843 });
        }
        842 => {
            // free((void *)(v599.m512i_i64[0] - v380 - 32));
            l.v377 = (0_i64 as u32);
            l.v233 = (0_i64 as u64);
            l.v376 = l.v562;
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            // v568.m128_i32[0] |= v580.m128_i32[0];
            l.v381 = (0_i64 as i128);
            l.v382 = (0_i64 as i128);
            l.v383 = (0_i64 as i128);
            l.v384 = (0_i64 as i128);
            l.v385 = (0_i64 as i128);
            l.v386 = (0_i64 as i128);
            l.v387 = (0_i64 as i128);
            l.v388 = l.v564;
            l.v389 = 0_i64;
            l.v390 = ((l.v577 as i64) as i128);
            l.v391 = ((l.v579 as i64) as i128);
            l.v392 = ((l.v575 as i64) as u64);
            l.v393 = 0_i64;
            l.v592 = ((l.v387 as i64) as i128);
            // *(__m128 *)v572 = v384;
            return Some(if (l.v389 != 0_i64) { 845 } else { 858 });
        }
        845 => {
            l.v394 = 0_i64;
            l.v395 = (8_i64.wrapping_mul(l.v389));
            // v565[0] = (void *)(a15 + 64);
            l.v396 = (0_i64 as i128);
            // v385.m128i_i64[0] = *(unsigned int *)(a15 + 140);
            l.v397 = (0_i64 as i128);
            // v397.m128_f32[0] = *(float *)v385.m128i_i32;
            l.v398 = 0_i64;
            // v608.m128_u64[0] = (unsigned __int64)(v376 + 22);
            l.v609 = ((l.v396 as i64) as i128);
            l.v655 = ((l.v397 as i64) as i128);
            return Some(846);
        }
        846 => {
            return Some(if ((l.v233 as i64) == l.v398) { 847 } else { 848 });
        }
        847 => {
            panic!("index out of bounds");
            return Some(848);
        }
        848 => {
            l.v404 = (0_i64 as u64);
            l.v405 = (((((l.v404 as i64) as u64) >> 32) as i64) as u64);
            l.v409 = (0_i64 as i128);
            return Some(if (0_i64 > 0_i64) { 849 } else { 850 });
        }
        849 => {
            // v385.m128i_i64[0] = _mm_cvtsi32_si128(HIDWORD(v404)).m128i_u64[0];
            l.v406 = (0_i64 as i128);
            l.v407 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // v212.m128_f32[0] = v212.m128_f32[0] + *(float *)&v404;
            // v215.m128_f32[0] = v215.m128_f32[0] + *(float *)v385.m128i_i32;
            l.v404 = ((((l.v404 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v405 = (0_i64 as u64);
            return Some(850);
        }
        850 => {
            l.v386 = (0_i64 as i128);
            return Some(if ((0_i64 & 0xFF_i64) != 0_i64) { 851 } else { 852 });
        }
        851 => {
            l.v408 = (0_i64 as i128);
            l.v385 = (0_i64 as i128);
            l.v386 = (0_i64 as i128);
            return Some(852);
        }
        852 => {
            l.v399 = ((l.v405 as i64).wrapping_shl((32_i64 as u32)));
            l.v400 = (l.v399 | (l.v404 as i64));
            return Some(if (0_i64 != 0_i64) { 853 } else { 854 });
        }
        853 => {
            l.v400 = (l.v392 as i64);
            return Some(854);
        }
        854 => {
            l.v401 = 0_i64;
            return Some(if (l.v401 == 0_i64) { 855 } else { 856 });
        }
        855 => {
            // *(__m128 *)size = v409;
            l.v580 = ((l.v386 as i64) as i128);
            // sub_1DDFB0( v608.m128_u64[0], v64, v376, v399, v388, v392, *(double *)v385.m128i_i64, *(double *)v386.m128_u64, *(double *)v212.m128_u64,...
            l.v386 = ((l.v580 as i64) as i128);
            l.v409 = (0_i64 as i128);
            l.v397 = ((l.v655 as i64) as i128);
            l.v396 = ((l.v609 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v377 = (0_i64 as u32);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v376 = l.v562;
            return Some(856);
        }
        856 => {
            l.v402 = 0_i64;
            l.v403 = (88_i64.wrapping_mul(l.v401));
            // _mm_storel_ps((double *)(v402 + 88 * v401), v409);
            // *(_QWORD *)(v402 + v403 + 8) = v400;
            // *(_DWORD *)(v402 + v403 + 16) = v568.m128_i32[0];
            // *(_DWORD *)(v402 + v403 + 20) = (_DWORD)v571;
            l.v64 = (0_i64 as u64);
            l.v385 = (0_i64 as i128);
            // *(_OWORD *)(v402 + v403 + 24) = *(_OWORD *)v565[0];
            // _mm_storel_ps((double *)(v402 + 88 * v401 + 40), v386);
            // *(__m128 *)(v402 + v403 + 48) = v390;
            // *(__m128 *)(v402 + v403 + 64) = v391;
            // _mm_storel_ps((double *)(v402 + 88 * v401 + 80), v397);
            // v376[24] = v401 + 1;
            l.v398 = (l.v398 as i64).wrapping_add(1_i64) as i64;
            l.v59 = (0_i64 != 0_i64);
            l.v395 = (l.v395 as i64).wrapping_sub(8_i64);
            l.v378 = 0_i64;
            return Some(if (!((l.v59 as i64) != 0_i64)) { 846 } else { 857 });
        }
        857 => {
            return Some(858);
        }
        858 => {
            l.v410 = (0_i64 as u64);
            l.v411 = 0_i64;
            l.v412 = (0_i64 as u64);
            l.v413 = ((0_i64.wrapping_sub((l.v410 as i64))) as u64);
            // v609.m128_u64[0] = v410;
            return Some(if ((l.v412 as i64) > (l.v413 as i64)) { 859 } else { 885 });
        }
        859 => {
            l.v560 = l.v562;
            // sub_1DC630(v562 + 200, v410, v412, 4, 4);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v377 = (0_i64 as u32);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v410 = (0_i64 as u64);
            l.v414 = 0_i64;
            return Some(if ((l.v412 as i64) < 12_i64) { 860 } else { 862 });
        }
        860 => {
            return Some(890);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(863);
        }
        863 => {
            return Some(if ((l.v411.wrapping_sub((l.v414.wrapping_add((4_i64.wrapping_mul((l.v410 as i64))))))) > -32_i64) { 864 } else { 866 });
        }
        864 => {
            return Some(890);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v447 = (4_i64.wrapping_mul((l.v410 as i64)));
            l.v415 = (((l.v412 as i64) & -8_i64) as u64);
            l.v410 = ((l.v410 as i64).wrapping_add(((l.v412 as i64) & -8_i64)) as u64);
            l.v385 = (0_i64 as i128);
            l.v448 = (l.v414.wrapping_add((l.v447.wrapping_add(16_i64))));
            l.v449 = 0_i64;
            return Some(867);
        }
        867 => {
            l.v386 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            // *(__m128 *)(v448 + 4 * v449 - 16) = v386;
            // *(__m128 *)(v448 + 4 * v449) = v212;
            l.v449 = (l.v449 as i64).wrapping_add(8_i64);
            return Some(if ((l.v415 as i64) != l.v449) { 867 } else { 868 });
        }
        868 => {
            return Some(if ((l.v412 as i64) != (l.v415 as i64)) { 869 } else { 884 });
        }
        869 => {
            return Some(870);
        }
        870 => {
            l.v416 = ((l.v415 as i64) as u64);
            l.v417 = (((l.v412 as i64) & 3_i64) as u64);
            return Some(if (((l.v412 as i64) & 3_i64) != 0_i64) { 871 } else { 877 });
        }
        871 => {
            l.v418 = (0_i64 as i32);
            return Some(872);
        }
        872 => {
            // *(_DWORD *)(v414 + 4 * v410++) = v418 + *(_DWORD *)(v411 + 4 * v416++);
            l.v417 = (l.v417 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v417 as i64) != 0_i64) { 872 } else { 873 });
        }
        873 => {
            return Some(if (((l.v415 as i64).wrapping_sub((l.v412 as i64))) > -4_i64) { 874 } else { 876 });
        }
        874 => {
            return Some(894);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(881);
        }
        877 => {
            l.v418 = (0_i64 as i32);
            return Some(if (((l.v415 as i64).wrapping_sub((l.v412 as i64))) > -4_i64) { 878 } else { 880 });
        }
        878 => {
            return Some(894);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part22(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            l.v443 = (l.v414.wrapping_add(((4_i64.wrapping_mul((l.v410 as i64))).wrapping_add(12_i64))));
            l.v444 = (l.v411.wrapping_add(((4_i64.wrapping_mul((l.v416 as i64))).wrapping_add(12_i64))));
            l.v445 = (((l.v412 as i64).wrapping_sub((l.v416 as i64))) as u64);
            l.v446 = 0_i64;
            return Some(882);
        }
        882 => {
            // *(_DWORD *)(v443 + 4 * v446 - 12) = v418 + *(_DWORD *)(v444 + 4 * v446 - 12);
            // *(_DWORD *)(v443 + 4 * v446 - 8) = v418 + *(_DWORD *)(v444 + 4 * v446 - 8);
            // *(_DWORD *)(v443 + 4 * v446 - 4) = v418 + *(_DWORD *)(v444 + 4 * v446 - 4);
            // *(_DWORD *)(v443 + 4 * v446) = v418 + *(_DWORD *)(v444 + 4 * v446);
            l.v446 = (l.v446 as i64).wrapping_add(4_i64);
            return Some(if ((l.v445 as i64) != l.v446) { 882 } else { 883 });
        }
        883 => {
            l.v410 = ((l.v410 as i64).wrapping_add(l.v446) as u64);
            return Some(884);
        }
        884 => {
            return Some(893);
        }
        885 => {
            return Some(if ((l.v412 as i64) != 0_i64) { 886 } else { 892 });
        }
        886 => {
            l.v414 = 0_i64;
            return Some(if ((l.v412 as i64) >= 12_i64) { 887 } else { 889 });
        }
        887 => {
            return Some(863);
        }
        888 => {
            return Some(889);
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v415 = (0_i64 as u64);
            return Some(870);
        }
        891 => {
            return Some(892);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(894);
        }
        894 => {
            l.v450 = l.v562;
            // *(_QWORD *)(v562 + 216) = v410;
            return Some(if (0_i64 != 0_i64) { 895 } else { 956 });
        }
        895 => {
            // v565[0] = (void *)(40 * v566.m128_u64[0]);
            l.v385 = (0_i64 as i128);
            l.v583 = ((l.v385 as i64) as i128);
            l.v451 = (0_i64 as i128);
            l.v452 = (l.a15.wrapping_add(64_i64));
            l.v453 = (0_i64 as i128);
            // v453.m128_f32[0] = v451.m128_f32[0];
            l.v454 = 0_i64;
            // size[0] = v450 + 176;
            l.v566 = ((l.v451 as i64) as i128);
            l.v573 = ((l.v453 as i64) as i128);
            return Some(896);
        }
        896 => {
            l.v455 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v455 as i64)) { 897 } else { 899 });
        }
        897 => {
            return Some(940);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v456 = (0_i64 as u64);
            return Some(if ((l.v456 as i64) <= (l.v455 as i64)) { 900 } else { 902 });
        }
        900 => {
            return Some(943);
        }
        901 => {
            return Some(902);
        }
        902 => {
            l.v457 = (0_i64 as i128);
            l.v458 = (0_i64 as u64);
            l.v459 = (((((l.v458 as i64) as u64) >> 32) as i64) as u64);
            return Some(if (0_i64 > 0_i64) { 903 } else { 904 });
        }
        903 => {
            // v385.m128i_i64[0] = _mm_cvtsi32_si128(HIDWORD(v458)).m128i_u64[0];
            l.v460 = (0_i64 as i128);
            l.v461 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // v212.m128_f32[0] = v212.m128_f32[0] + *(float *)&v458;
            // v215.m128_f32[0] = v215.m128_f32[0] + *(float *)v385.m128i_i32;
            l.v458 = ((((l.v458 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v459 = (0_i64 as u64);
            return Some(904);
        }
        904 => {
            l.v462 = (0_i64 as i128);
            return Some(if ((0_i64 & 0xFF_i64) != 0_i64) { 905 } else { 906 });
        }
        905 => {
            l.v463 = (0_i64 as i128);
            l.v385 = (0_i64 as i128);
            l.v462 = (0_i64 as i128);
            return Some(906);
        }
        906 => {
            l.v464 = 0_i64;
            l.v465 = ((l.v459 as i64).wrapping_shl((32_i64 as u32)));
            l.v466 = (l.v465 | (l.v458 as i64));
            return Some(if (0_i64 != 0_i64) { 907 } else { 908 });
        }
        907 => {
            l.v466 = (l.v392 as i64);
            return Some(908);
        }
        908 => {
            return Some(if (l.v464 == 0_i64) { 909 } else { 910 });
        }
        909 => {
            l.v580 = (0_i64 as i128);
            l.v591 = ((l.v462 as i64) as i128);
            // sub_1DDFB0( size[0], v456, v450, v465, v388, v392, *(double *)v385.m128i_i64, *(double *)v462.m128_u64, *(double *)v212.m128_u64, *(doubl...
            l.v462 = ((l.v591 as i64) as i128);
            l.v457 = ((l.v580 as i64) as i128);
            l.v453 = ((l.v573 as i64) as i128);
            l.v451 = ((l.v566 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v450 = l.v562;
            return Some(910);
        }
        910 => {
            l.v467 = 0_i64;
            l.v468 = (88_i64.wrapping_mul(l.v464));
            // _mm_storel_ps((double *)(v467 + 88 * v464), v457);
            // *(_QWORD *)(v467 + v468 + 8) = v466;
            // *(_DWORD *)(v467 + v468 + 16) = v568.m128_i32[0];
            // *(_DWORD *)(v467 + v468 + 20) = (_DWORD)v571;
            l.v469 = (0_i64 as i128);
            // *(__m128 *)(v467 + v468 + 24) = *v452;
            // _mm_storel_ps((double *)(v467 + 88 * v464 + 40), v462);
            // *(__m128 *)(v467 + v468 + 48) = v390;
            // *(__m128 *)(v467 + v468 + 64) = v391;
            // _mm_storel_ps((double *)(v467 + 88 * v464 + 80), v453);
            l.v470 = (l.v464.wrapping_add(1_i64));
            // *(_QWORD *)(v450 + 192) = v464 + 1;
            l.v455 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v455 as i64)) { 911 } else { 913 });
        }
        911 => {
            return Some(940);
        }
        912 => {
            return Some(913);
        }
        913 => {
            l.v456 = (0_i64 as u64);
            return Some(if ((l.v456 as i64) <= (l.v455 as i64)) { 914 } else { 916 });
        }
        914 => {
            return Some(943);
        }
        915 => {
            return Some(916);
        }
        916 => {
            l.v471 = (0_i64 as i128);
            l.v472 = (0_i64 as u64);
            l.v473 = (((((l.v472 as i64) as u64) >> 32) as i64) as u64);
            return Some(if (0_i64 > 0_i64) { 917 } else { 918 });
        }
        917 => {
            // v469.m128_u64[0] = _mm_cvtsi32_si128(HIDWORD(v472)).m128i_u64[0];
            l.v474 = (0_i64 as i128);
            l.v475 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // v212.m128_f32[0] = v212.m128_f32[0] + *(float *)&v472;
            // v215.m128_f32[0] = v215.m128_f32[0] + v469.m128_f32[0];
            l.v472 = ((((l.v472 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v473 = (0_i64 as u64);
            return Some(918);
        }
        918 => {
            l.v476 = (0_i64 as i128);
            return Some(if ((0_i64 & 0xFF_i64) != 0_i64) { 919 } else { 920 });
        }
        919 => {
            l.v477 = (0_i64 as i128);
            l.v469 = (0_i64 as i128);
            l.v476 = (0_i64 as i128);
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part23(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            l.v478 = ((l.v473 as i64).wrapping_shl((32_i64 as u32)));
            l.v479 = (l.v478 | (l.v472 as i64));
            return Some(if (0_i64 != 0_i64) { 921 } else { 922 });
        }
        921 => {
            l.v479 = (l.v392 as i64);
            return Some(922);
        }
        922 => {
            return Some(if (l.v470 == 0_i64) { 923 } else { 924 });
        }
        923 => {
            l.v580 = (0_i64 as i128);
            l.v591 = ((l.v476 as i64) as i128);
            // sub_1DDFB0( size[0], v456, v450, v478, v388, v392, *(double *)v469.m128_u64, *(double *)v476.m128_u64, *(double *)v212.m128_u64, *(double...
            l.v476 = ((l.v591 as i64) as i128);
            l.v471 = ((l.v580 as i64) as i128);
            l.v453 = ((l.v573 as i64) as i128);
            l.v451 = ((l.v566 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v450 = l.v562;
            return Some(924);
        }
        924 => {
            l.v480 = 0_i64;
            l.v481 = (88_i64.wrapping_mul(l.v470));
            // _mm_storel_ps((double *)(v480 + 88 * v470), v471);
            // *(_QWORD *)(v480 + v481 + 8) = v479;
            // *(_DWORD *)(v480 + v481 + 16) = v568.m128_i32[0];
            // *(_DWORD *)(v480 + v481 + 20) = (_DWORD)v571;
            l.v482 = (0_i64 as i128);
            // *(__m128 *)(v480 + v481 + 24) = *v452;
            // _mm_storel_ps((double *)(v480 + 88 * v470 + 40), v476);
            // *(__m128 *)(v480 + v481 + 48) = v390;
            // *(__m128 *)(v480 + v481 + 64) = v391;
            // _mm_storel_ps((double *)(v480 + 88 * v470 + 80), v453);
            l.v483 = (l.v464.wrapping_add(2_i64));
            // *(_QWORD *)(v450 + 192) = v464 + 2;
            l.v455 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v455 as i64)) { 925 } else { 927 });
        }
        925 => {
            return Some(940);
        }
        926 => {
            return Some(927);
        }
        927 => {
            l.v456 = (0_i64 as u64);
            return Some(if ((l.v456 as i64) <= (l.v455 as i64)) { 928 } else { 930 });
        }
        928 => {
            return Some(943);
        }
        929 => {
            return Some(930);
        }
        930 => {
            l.v484 = (0_i64 as i128);
            l.v485 = (0_i64 as u64);
            l.v486 = (((((l.v485 as i64) as u64) >> 32) as i64) as u64);
            return Some(if (0_i64 > 0_i64) { 931 } else { 932 });
        }
        931 => {
            // v482.m128_u64[0] = _mm_cvtsi32_si128(HIDWORD(v485)).m128i_u64[0];
            l.v487 = (0_i64 as i128);
            l.v488 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // v212.m128_f32[0] = v212.m128_f32[0] + *(float *)&v485;
            // v215.m128_f32[0] = v215.m128_f32[0] + v482.m128_f32[0];
            l.v485 = ((((l.v485 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v486 = (0_i64 as u64);
            return Some(932);
        }
        932 => {
            l.v489 = (0_i64 as i128);
            return Some(if ((0_i64 & 0xFF_i64) != 0_i64) { 933 } else { 934 });
        }
        933 => {
            l.v490 = (0_i64 as i128);
            l.v482 = (0_i64 as i128);
            l.v489 = (0_i64 as i128);
            return Some(934);
        }
        934 => {
            l.v491 = ((l.v486 as i64).wrapping_shl((32_i64 as u32)));
            l.v492 = (l.v491 | (l.v485 as i64));
            return Some(if (0_i64 != 0_i64) { 935 } else { 936 });
        }
        935 => {
            l.v492 = (l.v392 as i64);
            return Some(936);
        }
        936 => {
            return Some(if (l.v483 == 0_i64) { 937 } else { 938 });
        }
        937 => {
            l.v580 = (0_i64 as i128);
            l.v591 = ((l.v489 as i64) as i128);
            // sub_1DDFB0( size[0], v456, v450, v491, v388, v392, *(double *)v482.m128_u64, *(double *)v489.m128_u64, *(double *)v212.m128_u64, *(double...
            l.v489 = ((l.v591 as i64) as i128);
            l.v484 = ((l.v580 as i64) as i128);
            l.v453 = ((l.v573 as i64) as i128);
            l.v451 = ((l.v566 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v450 = l.v562;
            return Some(938);
        }
        938 => {
            l.v493 = 0_i64;
            l.v494 = (88_i64.wrapping_mul(l.v483));
            // _mm_storel_ps((double *)(v493 + 88 * v483), v484);
            // *(_QWORD *)(v493 + v494 + 8) = v492;
            // *(_DWORD *)(v493 + v494 + 16) = v568.m128_i32[0];
            // *(_DWORD *)(v493 + v494 + 20) = (_DWORD)v571;
            l.v495 = (0_i64 as i128);
            // *(__m128 *)(v493 + v494 + 24) = *v452;
            // _mm_storel_ps((double *)(v493 + 88 * v483 + 40), v489);
            // *(__m128 *)(v493 + v494 + 48) = v390;
            // *(__m128 *)(v493 + v494 + 64) = v391;
            // _mm_storel_ps((double *)(v493 + 88 * v483 + 80), v451);
            l.v496 = (l.v464.wrapping_add(3_i64));
            // *(_QWORD *)(v450 + 192) = v464 + 3;
            l.v455 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) <= (l.v455 as i64)) { 939 } else { 941 });
        }
        939 => {
            return Some(940);
        }
        940 => {
            panic!("index out of bounds");
            return Some(941);
        }
        941 => {
            l.v456 = (0_i64 as u64);
            return Some(if ((l.v456 as i64) <= (l.v455 as i64)) { 942 } else { 944 });
        }
        942 => {
            return Some(943);
        }
        943 => {
            panic!("index out of bounds");
            return Some(944);
        }
        944 => {
            l.v497 = (0_i64 as i128);
            l.v498 = (0_i64 as u64);
            l.v499 = (((((l.v498 as i64) as u64) >> 32) as i64) as u64);
            return Some(if (0_i64 > 0_i64) { 945 } else { 946 });
        }
        945 => {
            // v495.m128_u64[0] = _mm_cvtsi32_si128(HIDWORD(v498)).m128i_u64[0];
            l.v500 = (0_i64 as i128);
            l.v501 = (0_i64 as i128);
            l.v212 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            // v212.m128_f32[0] = v212.m128_f32[0] + *(float *)&v498;
            // v215.m128_f32[0] = v215.m128_f32[0] + v495.m128_f32[0];
            l.v498 = ((((l.v498 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v499 = (0_i64 as u64);
            return Some(946);
        }
        946 => {
            l.v386 = (0_i64 as i128);
            return Some(if ((0_i64 & 0xFF_i64) != 0_i64) { 947 } else { 948 });
        }
        947 => {
            l.v502 = (0_i64 as i128);
            l.v495 = (0_i64 as i128);
            l.v386 = (0_i64 as i128);
            return Some(948);
        }
        948 => {
            l.v503 = ((l.v499 as i64).wrapping_shl((32_i64 as u32)));
            l.v504 = (l.v503 | (l.v498 as i64));
            return Some(if (0_i64 != 0_i64) { 949 } else { 950 });
        }
        949 => {
            l.v504 = (l.v392 as i64);
            return Some(950);
        }
        950 => {
            return Some(if (l.v496 == 0_i64) { 951 } else { 952 });
        }
        951 => {
            l.v580 = (0_i64 as i128);
            l.v591 = ((l.v386 as i64) as i128);
            // sub_1DDFB0( size[0], v456, v450, v503, v388, v392, *(double *)v495.m128_u64, *(double *)v386.m128_u64, *(double *)v212.m128_u64, *(double...
            l.v386 = ((l.v591 as i64) as i128);
            l.v497 = ((l.v580 as i64) as i128);
            l.v453 = ((l.v573 as i64) as i128);
            l.v451 = ((l.v566 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v450 = l.v562;
            return Some(952);
        }
        952 => {
            l.v505 = 0_i64;
            l.v506 = (88_i64.wrapping_mul(l.v496));
            // _mm_storel_ps((double *)(v505 + 88 * v496), v497);
            // *(_QWORD *)(v505 + v506 + 8) = v504;
            // *(_DWORD *)(v505 + v506 + 16) = v568.m128_i32[0];
            // *(_DWORD *)(v505 + v506 + 20) = (_DWORD)v571;
            l.v385 = (0_i64 as i128);
            // *(__m128 *)(v505 + v506 + 24) = *v452;
            // _mm_storel_ps((double *)(v505 + 88 * v496 + 40), v386);
            // *(__m128 *)(v505 + v506 + 48) = v390;
            // *(__m128 *)(v505 + v506 + 64) = v391;
            // _mm_storel_ps((double *)(v505 + 88 * v496 + 80), v451);
            // *(_QWORD *)(v450 + 192) = v464 + 4;
            l.v507 = 0_i64;
            return Some(if ((0_i64.wrapping_sub(l.v507)) < 6_i64) { 953 } else { 954 });
        }
        953 => {
            // sub_1DC630(v450 + 200, v507, 6, 4, 4);
            l.v453 = ((l.v573 as i64) as i128);
            l.v451 = ((l.v566 as i64) as i128);
            // v384.m128_i32[0] = (__int32)v572[0];
            l.v387 = ((l.v592 as i64) as i128);
            l.v393 = 0_i64;
            l.v392 = ((l.v575 as i64) as u64);
            l.v391 = ((l.v579 as i64) as i128);
            l.v233 = (0_i64 as u64);
            l.v390 = ((l.v577 as i64) as i128);
            l.v388 = l.v564;
            l.v507 = 0_i64;
            return Some(954);
        }
        954 => {
            l.v508 = 0_i64;
            // *(_DWORD *)(v508 + 4 * v507) = v464;
            // *(_DWORD *)(v508 + 4 * v507 + 4) = v464 + 1;
            // *(_DWORD *)(v508 + 4 * v507 + 8) = v464 + 2;
            // *(_DWORD *)(v508 + 4 * v507 + 12) = v464 + 1;
            // *(_DWORD *)(v508 + 4 * v507 + 16) = v464 + 3;
            // *(_DWORD *)(v508 + 4 * v507 + 20) = v464 + 2;
            l.v450 = l.v562;
            l.v410 = ((l.v507.wrapping_add(6_i64)) as u64);
            // *(_QWORD *)(v562 + 216) = v410;
            l.v454 = (l.v454 as i64).wrapping_add(40_i64);
            l.v378 = 0_i64;
            return Some(if (0_i64 != l.v454) { 896 } else { 955 });
        }
        955 => {
            return Some(956);
        }
        956 => {
            l.v509 = (0_i64 as i32);
            l.v510 = (((l.v410 as i64).wrapping_sub(0_i64)) as i32);
            l.v511 = (0_i64 as i32);
            l.v512 = 0_i64;
            return Some(if (l.v512 == 0_i64) { 957 } else { 958 });
        }
        957 => {
            // sub_1DDCD0( v450 + 224, *(double *)v385.m128i_i64, *(double *)v386.m128_u64, *(double *)v212.m128_u64, *(double *)v215.m128_u64, *(double...
            l.v233 = (0_i64 as u64);
            l.v450 = l.v562;
            return Some(958);
        }
        958 => {
            l.v513 = 0_i64;
            l.v514 = (28_i64.wrapping_mul(l.v512));
            // *(_DWORD *)(v513 + v514) = v511;
            // *(_DWORD *)(v513 + v514 + 4) = v509;
            // *(_DWORD *)(v513 + v514 + 8) = v510;
            // *(_WORD *)(v513 + v514 + 12) = v598;
            // *(_WORD *)(v513 + v514 + 14) = v570;
            // *(_QWORD *)(v450 + 240) = v512 + 1;
            l.v515 = (0_i64 as i16);
            l.v516 = 0_i64;
            return Some(if (l.v516 == 0_i64) { 959 } else { 960 });
        }
        959 => {
            // sub_22DC20( v450 + 248, *(double *)v385.m128i_i64, *(double *)v386.m128_u64, *(double *)v212.m128_u64, *(double *)v215.m128_u64, *(double...
            l.v233 = (0_i64 as u64);
            l.v450 = l.v562;
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part24(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            // *(_WORD *)(*(_QWORD *)(v450 + 256) + 2 * v516) = v515;
            // *(_QWORD *)(v450 + 264) = v516 + 1;
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) == 0_i64) { 961 } else { 963 });
        }
        961 => {
            return Some(992);
        }
        962 => {
            return Some(963);
        }
        963 => {
            l.v517 = (0_i64 as u64);
            l.v518 = (0_i64 as u64);
            l.v519 = ((l.v517 as i64) as u64);
            l.v520 = (((l.v517 as i64).wrapping_sub((l.v518 as i64))) as u64);
            return Some(if ((l.v517 as i64) <= (l.v518 as i64)) { 964 } else { 966 });
        }
        964 => {
            return Some(989);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v521 = 0_i64;
            return Some(if ((l.v520 as i64) > (0_i64.wrapping_sub((l.v518 as i64)))) { 967 } else { 984 });
        }
        967 => {
            // sub_1DC630(v450 + 272, *(_QWORD *)(v450 + 288), v520, 2, 4);
            l.v233 = (0_i64 as u64);
            l.v450 = l.v562;
            l.v521 = 0_i64;
            l.v522 = (0_i64.wrapping_add((4_i64.wrapping_mul(l.v521))));
            return Some(if ((l.v520 as i64) < 2_i64) { 968 } else { 970 });
        }
        968 => {
            return Some(988);
        }
        969 => {
            return Some(970);
        }
        970 => {
            return Some(971);
        }
        971 => {
            l.v523 = (((l.v517 as i64).wrapping_add((!(l.v518 as i64)))) as u64);
            l.v524 = (((l.v523 as i64) & 7_i64) as u64);
            return Some(if (((l.v520 as i64).wrapping_sub(2_i64)) >= 7_i64) { 972 } else { 978 });
        }
        972 => {
            l.v525 = (((l.v523 as i64) & -8_i64) as u64);
            return Some(973);
        }
        973 => {
            // *v522 = 0;
            // v522[2] = 0;
            // v522[4] = 0;
            // v522[6] = 0;
            // v522[8] = 0;
            // v522[10] = 0;
            // v522[12] = 0;
            // v522[14] = 0;
            l.v522 = (l.v522 as i64).wrapping_add(16_i64);
            l.v525 = ((l.v525 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v525 as i64) != 0_i64) { 973 } else { 974 });
        }
        974 => {
            l.v450 = l.v562;
            return Some(if ((l.v524 as i64) == 0_i64) { 975 } else { 977 });
        }
        975 => {
            return Some(982);
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(979);
        }
        978 => {
            l.v450 = l.v562;
            return Some(979);
        }
        979 => {
            return Some(980);
        }
        980 => {
            // *v522 = 0;
            l.v522 = (l.v522 as i64).wrapping_add(2_i64);
            l.v524 = (l.v524 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v524 as i64) != 0_i64) { 980 } else { 981 });
        }
        981 => {
            return Some(982);
        }
        982 => {
            l.v521 = ((l.v520 as i64).wrapping_add((l.v521.wrapping_sub(1_i64))));
            return Some(988);
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v522 = (0_i64.wrapping_add((4_i64.wrapping_mul((l.v518 as i64)))));
            return Some(if ((l.v520 as i64) >= 2_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(971);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(988);
        }
        988 => {
            // *v522 = 0;
            l.v519 = ((l.v521.wrapping_add(1_i64)) as u64);
            return Some(989);
        }
        989 => {
            // *(_QWORD *)(v450 + 288) = v519;
            return Some(if (((l.v517 as i64).wrapping_sub(1_i64)) >= (l.v519 as i64)) { 990 } else { 991 });
        }
        990 => {
            panic!("index out of bounds");
            return Some(991);
        }
        991 => {
            l.v526 = 0_i64;
            // *(_WORD *)(v526 + 4 * v517 - 4) = 1;
            // *(_WORD *)(v526 + 4 * v517 - 2) = v576;
            return Some(992);
        }
        992 => {
            return Some(if ((l.v233 as i64) != 0_i64) { 993 } else { 994 });
        }
        993 => {
            // free(v378);
            l.v233 = (0_i64 as u64);
            return Some(994);
        }
        994 => {
            return Some(if (0_i64 != 0_i64) { 995 } else { 996 });
        }
        995 => {
            // free((void *)a3);
            l.v233 = (0_i64 as u64);
            return Some(996);
        }
        996 => {
            return Some(if ((l.v233 as i64) != 0_i64) { 997 } else { 998 });
        }
        997 => {
            // free(v561[0]);
            return Some(998);
        }
        998 => {
            l.v148 = l.v564;
            return Some(999);
        }
        999 => {
            l.v59 = (0_i64 != 0_i64);
            return Some(if ((l.v59 as i64) != 0_i64) { 1000 } else { 1001 });
        }
        _ => None,
    }
}

// split-helper 26/26 | addr=0x112ea30 | source=crates/kr-ui/src/canvas.rs:? | blocks=1000..1002
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_112ea30_part25(l: &mut Locals112EA30, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            // sub_113BCD0(v148);
            return Some(1001);
        }
        1001 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x112ea30 | size=20350B | source=crates/kr-ui/src/canvas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_112ea30(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut _r8: i64, mut a6: u64, mut a7: i128, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: i128, mut a12: i128, mut a13: i64, mut a14: u8, mut a15: i64) {
    let mut l = Locals112EA30 {
        _r8,
        a1,
        a10,
        a11,
        a12,
        a13,
        a14,
        a15,
        a2,
        a3,
        a4,
        a6,
        a7,
        a8,
        a9,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        m: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        size: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_u32,
        v103: 0.0_f64,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0_i128,
        v107: 0.0_f64,
        v108: 0.0_f64,
        v109: 0.0_f64,
        v110: 0.0_f64,
        v111: 0_i32,
        v112: 0_i8,
        v113: 0_u32,
        v114: 0_i32,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0.0_f64,
        v129: 0.0_f64,
        v130: 0.0_f64,
        v131: 0.0_f64,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0.0_f64,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i64,
        v139: 0_i64,
        v140: 0_i64,
        v142: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v150: 0_i32,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0.0_f32,
        v158: 0.0_f32,
        v159: 0_i64,
        v160: 0.0_f32,
        v161: 0_i64,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0_i32,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_u64,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0.0_f32,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i128,
        v18: 0.0_f32,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_u64,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_u64,
        v195: 0_i64,
        v196: 0_i128,
        v197: 0_u32,
        v198: 0_i64,
        v199: 0_u64,
        v20: 0.0_f64,
        v200: 0_u64,
        v201: 0_i128,
        v202: 0_i128,
        v203: 0_u64,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0_i32,
        v21: 0.0_f64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0.0_f32,
        v214: 0_i32,
        v215: 0_i128,
        v216: 0_i8,
        v217: 0_i32,
        v218: 0.0_f32,
        v219: 0_i32,
        v22: 0_i128,
        v220: 0_i32,
        v221: 0_i32,
        v222: 0.0_f32,
        v223: 0_i32,
        v224: 0_i32,
        v225: 0_i32,
        v226: 0.0_f32,
        v227: 0_i32,
        v228: 0_i32,
        v229: 0_i32,
        v23: 0_i8,
        v230: 0_i32,
        v231: 0_i32,
        v232: 0_i16,
        v233: 0_u64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i64,
        v239: 0_u64,
        v24: 0_i64,
        v240: 0_i128,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v245: 0_i128,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0.0_f32,
        v251: 0_i64,
        v252: 0.0_f32,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_u64,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i64,
        v26: 0_u64,
        v262: 0_i8,
        v264: 0_i64,
        v265: 0_u64,
        v266: 0_i128,
        v267: 0_i128,
        v269: 0_u64,
        v27: 0_i64,
        v271: 0_u64,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_u64,
        v275: 0_u64,
        v276: 0_u64,
        v277: 0_u32,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_u32,
        v282: 0_i128,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_u32,
        v288: false,
        v289: 0_i64,
        v29: 0_u64,
        v290: 0_u32,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_u64,
        v295: 0_i128,
        v296: 0_i64,
        v299: 0_i8,
        v30: 0_u128,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i128,
        v306: 0_i64,
        v308: 0_i64,
        v309: 0_u64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_i128,
        v312: 0_i128,
        v313: 0_i128,
        v314: 0_i128,
        v315: 0.0_f32,
        v316: 0_u32,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i128,
        v323: 0_i128,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i32,
        v328: 0_i128,
        v329: 0_u64,
        v33: 0_u128,
        v330: 0_u64,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i128,
        v338: 0_i128,
        v34: 0_u128,
        v340: 0_i128,
        v341: 0_i64,
        v342: 0_i128,
        v343: 0_i32,
        v344: 0_u64,
        v347: 0_i8,
        v348: 0_i64,
        v35: 0_i64,
        v351: 0_u64,
        v352: 0_i128,
        v353: 0_i128,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v358: 0_i8,
        v359: 0_i64,
        v36: 0_u64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_u64,
        v366: 0_i128,
        v367: 0_u64,
        v368: 0_i128,
        v369: 0_i64,
        v37: 0_u64,
        v370: false,
        v371: 0_u64,
        v372: 0_i128,
        v373: 0_i64,
        v374: 0_i128,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_u32,
        v378: 0_i64,
        v379: 0_u64,
        v38: 0_i64,
        v380: 0_u64,
        v381: 0_i128,
        v382: 0_i128,
        v383: 0_i128,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i128,
        v387: 0_i128,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_u64,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_u64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i64,
        v399: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_u64,
        v405: 0_u64,
        v406: 0_i128,
        v407: 0_i128,
        v408: 0_i128,
        v409: 0_i128,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_u64,
        v413: 0_u64,
        v414: 0_i64,
        v415: 0_u64,
        v416: 0_u64,
        v417: 0_u64,
        v418: 0_i32,
        v419: 0_u64,
        v42: 0_u64,
        v420: 0_u64,
        v421: 0_u64,
        v422: 0_i128,
        v423: 0_i128,
        v425: 0_u64,
        v426: 0_i128,
        v429: 0_u64,
        v430: 0_i128,
        v431: 0_i128,
        v432: 0_i128,
        v434: 0_u64,
        v435: 0_i128,
        v437: 0_i64,
        v438: 0_u64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i128,
        v441: 0_i128,
        v442: 0_i128,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_u64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i128,
        v450: 0_i64,
        v451: 0_i128,
        v452: 0_i64,
        v453: 0_i128,
        v454: 0_i64,
        v455: 0_u64,
        v456: 0_u64,
        v457: 0_i128,
        v458: 0_u64,
        v459: 0_u64,
        v46: 0_i128,
        v460: 0_i128,
        v461: 0_i128,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i128,
        v470: 0_i64,
        v471: 0_i128,
        v472: 0_u64,
        v473: 0_u64,
        v474: 0_i128,
        v475: 0_i128,
        v476: 0_i128,
        v477: 0_i128,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_u64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_i128,
        v485: 0_u64,
        v486: 0_u64,
        v487: 0_i128,
        v488: 0_i128,
        v489: 0_i128,
        v49: 0_i128,
        v490: 0_i128,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i128,
        v496: 0_i64,
        v497: 0_i128,
        v498: 0_u64,
        v499: 0_u64,
        v50: 0_u64,
        v500: 0_i128,
        v501: 0_i128,
        v502: 0_i128,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i32,
        v51: 0_u64,
        v510: 0_i32,
        v511: 0_i32,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i16,
        v516: 0_i64,
        v517: 0_u64,
        v518: 0_u64,
        v519: 0_u64,
        v520: 0_u64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_u64,
        v524: 0_u64,
        v525: 0_u64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v533: 0_i128,
        v534: 0_i128,
        v535: 0_i128,
        v536: 0_i128,
        v537: 0_i64,
        v538: 0_i128,
        v539: 0_i64,
        v54: 0_i128,
        v540: 0_i64,
        v541: 0_u32,
        v542: 0_u64,
        v543: 0_i128,
        v544: 0_i64,
        v545: 0_i128,
        v546: 0_i128,
        v547: 0_i128,
        v548: 0_i128,
        v550: 0_i128,
        v551: 0_i128,
        v552: 0_i128,
        v553: 0.0_f64,
        v554: 0.0_f64,
        v555: 0_i128,
        v556: 0_i64,
        v557: 0_i128,
        v558: 0_i128,
        v559: 0_i64,
        v56: 0_u64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i128,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i128,
        v567: 0_i64,
        v568: 0_i128,
        v569: 0_i64,
        v57: 0_i128,
        v570: 0_i16,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i128,
        v574: 0_i128,
        v575: 0_u64,
        v576: 0_i16,
        v577: 0_i128,
        v578: 0_i128,
        v579: 0_i128,
        v58: 0_i64,
        v580: 0_i128,
        v581: 0_i128,
        v583: 0_i128,
        v584: 0_i64,
        v585: 0_i128,
        v586: 0_i128,
        v587: 0_i64,
        v588: 0_i16,
        v589: 0_i8,
        v59: false,
        v590: 0_i8,
        v591: 0_i128,
        v592: 0_i128,
        v593: 0_i64,
        v594: 0_i32,
        v595: 0_i8,
        v596: 0_i16,
        v597: 0_i8,
        v598: 0_u64,
        v60: 0_i64,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i128,
        v603: 0_i128,
        v604: 0_i64,
        v605: 0_i128,
        v606: 0_i128,
        v607: 0_i64,
        v608: 0_i128,
        v609: 0_i128,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i32,
        v614: 0_i128,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i128,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_i128,
        v622: 0_i64,
        v623: 0_i128,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i128,
        v630: 0_u64,
        v631: 0_i128,
        v632: 0_i128,
        v633: 0_i64,
        v634: 0_i32,
        v635: 0_i128,
        v636: 0_i64,
        v637: 0_i128,
        v638: 0_i32,
        v639: 0_i128,
        v64: 0_u64,
        v640: 0_i64,
        v641: 0_u64,
        v642: 0_i64,
        v643: 0_i128,
        v644: 0_i64,
        v645: 0.0_f32,
        v646: 0_i32,
        v647: 0_i16,
        v648: 0_i64,
        v65: 0_i128,
        v650: 0_i32,
        v651: 0_i32,
        v652: 0_i32,
        v653: 0.0_f32,
        v654: 0_i8,
        v655: 0_i128,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v71: 0_i128,
        v72: 0_i8,
        v73: 0_i128,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i8,
        v79: 0_i128,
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
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i64,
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
            0 => sub_112ea30_part0(&mut l, _pc),
            1 => sub_112ea30_part1(&mut l, _pc),
            2 => sub_112ea30_part2(&mut l, _pc),
            3 => sub_112ea30_part3(&mut l, _pc),
            4 => sub_112ea30_part4(&mut l, _pc),
            5 => sub_112ea30_part5(&mut l, _pc),
            6 => sub_112ea30_part6(&mut l, _pc),
            7 => sub_112ea30_part7(&mut l, _pc),
            8 => sub_112ea30_part8(&mut l, _pc),
            9 => sub_112ea30_part9(&mut l, _pc),
            10 => sub_112ea30_part10(&mut l, _pc),
            11 => sub_112ea30_part11(&mut l, _pc),
            12 => sub_112ea30_part12(&mut l, _pc),
            13 => sub_112ea30_part13(&mut l, _pc),
            14 => sub_112ea30_part14(&mut l, _pc),
            15 => sub_112ea30_part15(&mut l, _pc),
            16 => sub_112ea30_part16(&mut l, _pc),
            17 => sub_112ea30_part17(&mut l, _pc),
            18 => sub_112ea30_part18(&mut l, _pc),
            19 => sub_112ea30_part19(&mut l, _pc),
            20 => sub_112ea30_part20(&mut l, _pc),
            21 => sub_112ea30_part21(&mut l, _pc),
            22 => sub_112ea30_part22(&mut l, _pc),
            23 => sub_112ea30_part23(&mut l, _pc),
            24 => sub_112ea30_part24(&mut l, _pc),
            25 => sub_112ea30_part25(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
