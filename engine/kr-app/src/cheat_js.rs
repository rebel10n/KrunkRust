// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/cheat_js.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x59f680 | source=crates/kr-app/src/cheat_js.rs:41 | blocks=93 | chunks=3
#[allow(dead_code)]
struct Locals59F680 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    i: u64,
    v10: i64,
    v11: bool,
    v12: i32,
    v13: i32,
    v14: i32,
    v15: u32,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i16,
    v21: i32,
    v22: u32,
    v23: u8,
    v24: i64,
    v25: i64,
    v26: f64,
    v27: i64,
    v28: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v5: i64,
    v6: u32,
    v7: i64,
    v8: bool,
    v9: i64,
}

// split-helper 1/3 | addr=0x59f680 | source=crates/kr-app/src/cheat_js.rs:41 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59f680_part0(l: &mut Locals59F680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v16;
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 6 });
        }
        1 => {
            l.v8 = (1_i64 != 0_i64);
            l.v9 = (0_i64.wrapping_add(2_i64));
            l.v10 = 0_i64;
            l.v11 = ((if (l.a4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.a4 < 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(27);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(72);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v5 = (l.a2.wrapping_add((l.a3 as i64)));
            l.v6 = ((((((l.v6 as i64) >> 16) << 16) | ((l.a2 as u16) as i64))) as u32);
            l.v35 = l.a1;
            return Some(if (((l.v6 as i64) & 128_i64) == 0_i64) { 7 } else { 10 });
        }
        7 => {
            l.v7 = (l.a2.wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | ((0_i64 as u16) as i64))) as u32);
            return Some(23);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v12 = (((l.v6 as i64) & 31_i64) as i32);
            l.v13 = (((l.a2.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v6 as i64) <= 223_i64) { 11 } else { 13 });
        }
        11 => {
            l.v7 = (l.a2.wrapping_add(2_i64));
            l.v6 = ((((((l.v6 as i64) >> 16) << 16) | ((((l.v13 as i64) | ((l.v12 as i64).wrapping_shl((6_i64 as u32)))) as u16) as i64))) as u32);
            return Some(8);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v14 = ((((l.v13 as i64).wrapping_shl((6_i64 as u32))) | ((l.a2.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v6 as i64) < 240_i64) { 14 } else { 18 });
        }
        14 => {
            l.v7 = (l.a2.wrapping_add(3_i64));
            l.v6 = ((((l.v12 as i64).wrapping_shl((12_i64 as u32))) | (l.v14 as i64)) as u32);
            return Some(if ((l.v6 as i64) <= 65535_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(8);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(22);
        }
        18 => {
            l.v7 = (l.a2.wrapping_add(4_i64));
            l.v6 = (((((l.v6 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v14 as i64).wrapping_shl((6_i64 as u32))) | ((l.a2.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(if ((l.v6 as i64) <= 65535_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(8);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | (((((l.v6 as i64) & 1023_i64) | 56320_i64) as u16) as i64))) as u32);
            l.v6 = (((((l.v6 as i64).wrapping_shr((10_i64 as u32))).wrapping_add(16320_i64)) | 55296_i64) as u32);
            return Some(23);
        }
        23 => {
            l.a2 = 6148914691236517205_i64;
            let _ = (0_i64, (if ((-6148914691236517205_i64.wrapping_mul((l.v5.wrapping_sub(l.v7)))) > 6148914691236517205_i64) { 1_i64 } else { 0_i64 }));
            l.a3 = ((0_i64.wrapping_add((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v5.wrapping_sub(l.v7)).wrapping_div(_d) } }).wrapping_sub(((if ((l.v15 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))))) as u64);
            l.v17 = 3_i64;
            return Some(if ((l.a3 as i64) >= 4_i64) { 24 } else { 25 });
        }
        24 => {
            l.v17 = (0_i64.wrapping_add((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v5.wrapping_sub(l.v7)).wrapping_div(_d) } }).wrapping_sub(((if ((l.v15 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))))));
            return Some(25);
        }
        25 => {
            return Some(if ((l.a3 as i64) > 4611686018427387902_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.a3 as i64)]);
            return Some(28);
        }
        28 => {
            l.v18 = (l.v17.wrapping_add(1_i64));
            l.v34 = (2_i64.wrapping_mul(l.v18));
            l.v19 = malloc(&[(2_i64.wrapping_mul(l.v18))]);
            return Some(if (l.v19 == 0_i64) { 29 } else { 32 });
        }
        29 => {
            let _ = sub_16c973(&[2_i64, l.v34]);
            return Some(30);
        }
        30 => {
            l.v26 = (sub_16c973(&[1_i64, l.a4]) as f64);
            return Some(31);
        }
        31 => {
            let _ = sub_172890(&[0_i64, (l.v26 as i64)]);
            return Some(32);
        }
        32 => {
            let _ = (l.v19, (l.v6 as i64));
            l.v31 = l.v18;
            l.v32 = l.v19;
            l.v33 = 1_i64;
            l.v10 = 1_i64;
            return Some(33);
        }
        33 => {
            return Some(if true { 34 } else { 68 });
        }
        34 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(48);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if (l.v7 == l.v5) { 38 } else { 40 });
        }
        38 => {
            return Some(68);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x59f680 | source=crates/kr-app/src/cheat_js.rs:41 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59f680_part1(l: &mut Locals59F680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | ((l.v7 as u16) as i64))) as u32);
            return Some(if (((l.v15 as i64) & 128_i64) == 0_i64) { 41 } else { 46 });
        }
        41 => {
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v20 = (0_i64 as i16);
            return Some(if (l.v10 != l.v31) { 42 } else { 44 });
        }
        42 => {
            return Some(67);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(52);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v21 = (((l.v15 as i64) & 31_i64) as i32);
            l.a2 = ((l.v7.wrapping_add(1_i64)) & 63_i64);
            return Some(if ((l.v15 as i64) <= 223_i64) { 47 } else { 54 });
        }
        47 => {
            l.v7 = (l.v7 as i64).wrapping_add(2_i64);
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | (((l.a2 | ((l.v21 as i64).wrapping_shl((6_i64 as u32)))) as u16) as i64))) as u32);
            return Some(48);
        }
        48 => {
            l.v20 = (0_i64 as i16);
            return Some(if (l.v10 != l.v31) { 49 } else { 51 });
        }
        49 => {
            return Some(67);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_18ae00(&[l.v31, l.v10, ({ let _ = ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v5.wrapping_sub(l.v7)).wrapping_div(_d) } }).wrapping_sub(((if ((l.v20 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((-6148914691236517205_i64.wrapping_mul((l.v5.wrapping_sub(l.v7)))) > 6148914691236517205_i64) { 1_i64 } else { 0_i64 }))))).wrapping_add(2_i64)); ({ let _ = 2_i64; 2_i64 }) })]);
            l.v19 = l.v32;
            return Some(67);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.a2 = (l.a2.wrapping_shl((6_i64 as u32)));
            l.v22 = ((l.a2 | ((l.v7.wrapping_add(2_i64)) & 63_i64)) as u32);
            return Some(if ((l.v15 as i64) < 240_i64) { 55 } else { 59 });
        }
        55 => {
            l.v7 = (l.v7 as i64).wrapping_add(3_i64);
            l.a3 = ((((l.v21 as i64).wrapping_shl((12_i64 as u32))) | (l.v22 as i64)) as u64);
            l.v15 = ((l.a3 as i64) as u32);
            return Some(if ((l.a3 as i64) <= 65535_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(48);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(63);
        }
        59 => {
            l.v23 = ((l.v7.wrapping_add(3_i64)) as u8);
            l.v7 = (l.v7 as i64).wrapping_add(4_i64);
            l.a3 = (((l.v22 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v15 = (((((l.v21 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | ((l.a3 as i64) | ((l.v23 as i64) & 63_i64))) as u32);
            return Some(if ((l.v15 as i64) <= 65535_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(48);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v20 = ((((l.v15 as i64) & 1023_i64) | 56320_i64) as i16);
            l.v15 = (((((l.v15 as i64).wrapping_shr((10_i64 as u32))).wrapping_add(16320_i64)) | 55296_i64) as u32);
            return Some(if (l.v10 == l.v31) { 64 } else { 66 });
        }
        64 => {
            return Some(52);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = ((l.v19.wrapping_add(0_i64)), (l.v15 as i64));
            l.v33 = l.v10;
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | (((l.v20 as i64) as u16) as i64))) as u32);
            return Some(33);
        }
        68 => {
            l.v9 = l.v32;
            l.v8 = ((if (l.v31 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = l.v35;
            l.v11 = ((if (l.a4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.a4 < 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(27);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.v11 as i64) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            l.v27 = 1_i64;
            return Some(90);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v24 = l.a1;
            l.v25 = malloc(&[l.a4]);
            return Some(if (l.v25 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(30);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if (l.v10 == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(31);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x59f680 | source=crates/kr-app/src/cheat_js.rs:41 | blocks=80..93
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59f680_part2(l: &mut Locals59F680, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v27 = l.v25;
            l.v28 = 0_i64;
            l.i = (0_i64 as u64);
            return Some(82);
        }
        82 => {
            return Some(if ((l.i as i64) != l.a4) { 83 } else { 89 });
        }
        83 => {
            l.v30 = 0_i64;
            return Some(if ((l.v28.wrapping_add(1_i64)) != l.v10) { 85 } else { 86 });
        }
        84 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as u64;
            return Some(82);
        }
        85 => {
            l.v30 = (l.v28.wrapping_add(1_i64));
            return Some(86);
        }
        86 => {
            return Some(if (((l.v10 | (l.i as i64)).wrapping_shr((32_i64 as u32))) == 0_i64) { 87 } else { 88 });
        }
        87 => {
            l.v28 = ({ let _d = l.v10; if _d == 0 { 0_i64 } else { (l.i as i64).wrapping_rem(_d) } });
            return Some(88);
        }
        88 => {
            let _ = ((l.v25.wrapping_add((l.i as i64))), ((l.i as i64).wrapping_add(((l.v9.wrapping_add((2_i64.wrapping_mul(l.v28)))) ^ (0_i64.wrapping_add(((l.i as i64).wrapping_sub((5_i64.wrapping_mul((({ let _d = 5_i64; if _d == 0 { 0_i64 } else { (l.i as i64).wrapping_div(_d) } }) & -2_i64)))))))))));
            l.v28 = l.v30;
            return Some(82);
        }
        89 => {
            l.a1 = l.v24;
            return Some(90);
        }
        90 => {
            let _ = (l.a1, l.a4);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v27);
            let _ = ((l.a1.wrapping_add(2_i64)), l.a4);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 91 } else { 92 });
        }
        91 => {
            let _ = free(&[l.v9]);
            return Some(92);
        }
        92 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x59f680 | size=1030B | source=crates/kr-app/src/cheat_js.rs:41
// attributed_module=kr_app::cheat_js | attr_crate=kr-app | attr_source=crates/kr-app/src/cheat_js.rs:41 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_59f680(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64) {
    let mut l = Locals59F680 {
        a1,
        a2,
        a3,
        a4,
        i: 0_u64,
        v10: 0_i64,
        v11: false,
        v12: 0_i32,
        v13: 0_i32,
        v14: 0_i32,
        v15: 0_u32,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i16,
        v21: 0_i32,
        v22: 0_u32,
        v23: 0_u8,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v5: 0_i64,
        v6: 0_u32,
        v7: 0_i64,
        v8: false,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_59f680_part0(&mut l, _pc),
            1 => sub_59f680_part1(&mut l, _pc),
            2 => sub_59f680_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=517 | chunks=13
#[allow(dead_code)]
struct Locals59CCC0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i64,
    a6: i64,
    n: u64,
    size: u64,
    src: i64,
    v10: i32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u32,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: u64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: i128,
    v12: u64,
    v120: i64,
    v121: i32,
    v122: u32,
    v123: i16,
    v124: i128,
    v125: f64,
    v126: i32,
    v127: i32,
    v128: i32,
    v129: u8,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u64,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: u32,
    v143: i64,
    v144: i64,
    v145: u32,
    v146: i64,
    v147: i8,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i128,
    v152: i128,
    v153: i64,
    v154: i64,
    v155: i128,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v169: i128,
    v17: i64,
    v170: i64,
    v171: u64,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: u64,
    v176: i64,
    v177: i64,
    v178: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: u64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i128,
    v188: i8,
    v189: i64,
    v19: i64,
    v190: i128,
    v191: i128,
    v192: i8,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i64,
    v198: i64,
    v199: i128,
    v20: u64,
    v200: u64,
    v201: i8,
    v202: i64,
    v203: i8,
    v204: i64,
    v205: i8,
    v206: i64,
    v207: i8,
    v208: i64,
    v209: i8,
    v21: i128,
    v210: i64,
    v211: i8,
    v212: i64,
    v213: i8,
    v214: i64,
    v215: i8,
    v216: i64,
    v217: i8,
    v218: i64,
    v219: i8,
    v22: i64,
    v220: i64,
    v222: i8,
    v223: i64,
    v224: i128,
    v225: i128,
    v226: i8,
    v227: i64,
    v228: i128,
    v229: i128,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i128,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: bool,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: u32,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u32,
    v56: bool,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i128,
    v70: i128,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i8,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i64,
    v81: i8,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: f64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: u128,
    v96: i64,
    v97: i64,
    v98: i128,
    v99: u32,
}

// split-helper 1/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part0(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_32e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59f560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59f680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m512i v160;
            // __m512i v161;
            // __m512i v179;
            // __m512i v221;
            l.v181 = l.a2;
            l.v182 = ((l.a3 as i64) as u64);
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 4 });
        }
        1 => {
            let _ = (l.a1, -1_i64);
            return Some(2);
        }
        2 => {
            let _ = sub_59f560(&[l.a6]);
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v153 = l.a6;
            l.v180 = l.a2;
            l.n = ((l.a3 as i64) as u64);
            l.v8 = sub_a05910(&[l.a4, l.a5]);
            l.v10 = (l.v9 as i32);
            l.v11 = (((l.v9.wrapping_add(3_i64)).wrapping_shr((2_i64 as u32))) as u64);
            l.v12 = ((3_i64.wrapping_mul((l.v11 as i64))) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 5 } else { 9 });
        }
        5 => {
            l.v13 = calloc(&[(3_i64.wrapping_mul((l.v11 as i64))), 1_i64]);
            return Some(if (l.v13 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(26);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v6 = l.v13;
            return Some(10);
        }
        9 => {
            l.v6 = (0_i64.wrapping_add(1_i64));
            return Some(10);
        }
        10 => {
            let _ = sub_32e130(&[l.src, 0_i64, l.v8, (l.v10 as i64), l.v6, (3_i64.wrapping_mul((l.v11 as i64))), ((l.v10 as i64) & 3_i64)]);
            return Some(if (l.src == 2_i64) { 11 } else { 17 });
        }
        11 => {
            return Some(if ((l.src.wrapping_add(8_i64)) == 255_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(13);
        }
        13 => {
            return Some(if ((l.v11 as i64) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = free(&[l.v6]);
            return Some(15);
        }
        15 => {
            let _ = (l.a1, -1_i64);
            let _ = sub_59f560(&[l.v153]);
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v157 = l.a1;
            return Some(if ((l.src.wrapping_add(16_i64)) < (l.v12 as i64)) { 18 } else { 19 });
        }
        18 => {
            l.v12 = ((l.src.wrapping_add(16_i64)) as u64);
            return Some(19);
        }
        19 => {
            let _ = sub_59f680(&[l.v196, l.v180, (l.n as i64), (l.v12 as i64)]);
            l.v15 = (l.v196.wrapping_add(0_i64));
            l.v16 = (l.v196.wrapping_add(1_i64));
            return Some(if ((l.size as i64) < (l.v12 as i64)) { 20 } else { 21 });
        }
        20 => {
            l.v12 = ((l.size as i64) as u64);
            return Some(21);
        }
        21 => {
            return Some(if ((l.v12 as i64) == 0_i64) { 22 } else { 24 });
        }
        22 => {
            l.v18 = (0_i64.wrapping_add(1_i64));
            return Some(61);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v17 = malloc(&[(l.v12 as i64)]);
            return Some(if (l.v17 == 0_i64) { 25 } else { 28 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_16c973(&[1_i64, (l.v12 as i64)]);
            return Some(215);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v18 = l.v17;
            return Some(if ((l.v12 as i64) < 4_i64) { 29 } else { 31 });
        }
        29 => {
            l.v19 = 0_i64;
            return Some(52);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v19 = 0_i64;
            return Some(if (((l.v16.wrapping_sub(l.v18)) > -32_i64) || ((l.v6.wrapping_sub(l.v18)) > -32_i64)) { 32 } else { 34 });
        }
        32 => {
            return Some(52);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v14 = 9223372036854775776_i64;
            return Some(if ((l.v12 as i64) < 32_i64) { 35 } else { 43 });
        }
        35 => {
            l.v19 = 0_i64;
            return Some(36);
        }
        36 => {
            l.v29 = l.v19;
            l.v19 = ((l.v12 as i64) & 9223372036854775804_i64);
            return Some(37);
        }
        37 => {
            l.v14 = ((l.v16.wrapping_add(l.v29)) ^ (l.v6.wrapping_add(l.v29)));
            let _ = ((l.v18.wrapping_add(l.v29)), l.v14);
            l.v29 = (l.v29 as i64).wrapping_add(4_i64);
            return Some(if (l.v19 != l.v29) { 37 } else { 38 });
        }
        38 => {
            return Some(if ((l.v12 as i64) == l.v19) { 39 } else { 41 });
        }
        39 => {
            return Some(61);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part1(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59fa90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(52);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v19 = ((l.v12 as i64) & 9223372036854775776_i64);
            l.v27 = 0_i64;
            return Some(44);
        }
        44 => {
            l.v28 = (_mm_xor_ps(&[(l.v6.wrapping_add((l.v27.wrapping_add(16_i64)))), (l.v16.wrapping_add((l.v27.wrapping_add(16_i64))))]) as i128);
            let _ = ((l.v18.wrapping_add(l.v27)), _mm_xor_pd(&[(l.v6.wrapping_add(l.v27)), (l.v16.wrapping_add(l.v27))]));
            let _ = ((l.v18.wrapping_add((l.v27.wrapping_add(16_i64)))), (l.v28 as i64));
            l.v27 = (l.v27 as i64).wrapping_add(32_i64);
            return Some(if (l.v19 != l.v27) { 44 } else { 45 });
        }
        45 => {
            return Some(if ((l.v12 as i64) == l.v19) { 46 } else { 48 });
        }
        46 => {
            return Some(61);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (((l.v12 as i64) & 28_i64) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(36);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v14 = l.v19;
            l.v20 = (((l.v12 as i64) & 3_i64) as u64);
            return Some(if (((l.v12 as i64) & 3_i64) != 0_i64) { 53 } else { 56 });
        }
        53 => {
            l.v14 = l.v19;
            return Some(54);
        }
        54 => {
            let _ = ((l.v18.wrapping_add(l.v14)), ((l.v16.wrapping_add(l.v14)) ^ (l.v6.wrapping_add(l.v14))));
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as i64;
            l.v20 = (l.v20 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v20 as i64) != 0_i64) { 54 } else { 55 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if ((l.v19.wrapping_sub((l.v12 as i64))) <= -4_i64) { 57 } else { 60 });
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = ((l.v18.wrapping_add(l.v14)), ((l.v16.wrapping_add(l.v14)) ^ (l.v6.wrapping_add(l.v14))));
            let _ = ((l.v18.wrapping_add((l.v14.wrapping_add(1_i64)))), ((l.v16.wrapping_add((l.v14.wrapping_add(1_i64)))) ^ (l.v6.wrapping_add((l.v14.wrapping_add(1_i64))))));
            let _ = ((l.v18.wrapping_add((l.v14.wrapping_add(2_i64)))), ((l.v16.wrapping_add((l.v14.wrapping_add(2_i64)))) ^ (l.v6.wrapping_add((l.v14.wrapping_add(2_i64))))));
            let _ = ((l.v18.wrapping_add((l.v14.wrapping_add(3_i64)))), ((l.v16.wrapping_add((l.v14.wrapping_add(3_i64)))) ^ (l.v6.wrapping_add((l.v14.wrapping_add(3_i64))))));
            l.v14 = (l.v14 as i64).wrapping_add(4_i64);
            return Some(if ((l.v12 as i64) != l.v14) { 58 } else { 59 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (l.v15 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[l.v16]);
            return Some(63);
        }
        63 => {
            let _ = sub_30b8b0(&[0_i64, l.v18, (l.v12 as i64), l.v14]);
            l.v21 = (0_i64 as i128);
            let _ = ((l.src.wrapping_add(24_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(56_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 128_i64);
            let _ = sub_59fa90(&[0_i64, l.src]);
            l.v22 = (0_i64.wrapping_add(0_i64));
            l.v166 = l.v18;
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(79);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v23 = (l.src.wrapping_add(40_i64));
            return Some(if ((l.src.wrapping_add(40_i64)) < (l.src.wrapping_add(32_i64))) { 67 } else { 84 });
        }
        67 => {
            l.v24 = 4294977024_i64;
            return Some(68);
        }
        68 => {
            return Some(if true { 69 } else { 76 });
        }
        69 => {
            l.v25 = (((l.src.wrapping_add(24_i64)).wrapping_add(l.v23)) as u64);
            return Some(if (((l.v25 as i64) > 32_i64) || (!(_bittest64(&[l.v24, (l.v25 as i64)]) != 0_i64))) { 70 } else { 72 });
        }
        70 => {
            return Some(76);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if ((l.src.wrapping_add(32_i64)) == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(85);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(68);
        }
        76 => {
            l.v165 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.src.wrapping_add(40_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(0_i64)), 22_i64);
            l.v156 = ((l.v12 as i64) as u64);
            l.v30 = (0_i64.wrapping_add(0_i64));
            l.v31 = sub_1776a30(&[(l.src.wrapping_add(24_i64)), 4294977024_i64, (l.src.wrapping_add(24_i64))]);
            let _ = ((0_i64.wrapping_add(1_i64)), sub_21cac0(&[0_i64, l.v31]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            l.v32 = ((if (l.v30 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v12 = ((l.v156 as i64) as u64);
            return Some(if (!((l.v32 as i64) != 0_i64)) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[l.v165]);
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v26 = (l.v21 as i64);
            l.v22 = -1_i64;
            return Some(if (l.src == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part2(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9aae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db22f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db8d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(91);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(87);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v26 = (l.v21 as i64);
            return Some(if (l.src != 0_i64) { 86 } else { 109 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v33 = ((l.v12 as i64) as u64);
            l.v34 = l.v22;
            let _ = free(&[(l.src.wrapping_add(8_i64))]);
            l.v22 = l.v34;
            l.v12 = ((l.v33 as i64) as u64);
            return Some(if (l.v22 != -1_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(110);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v42 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 1_i64) { 92 } else { 96 });
        }
        92 => {
            l.v44 = ((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(if ((((l.v44 & 3_i64).wrapping_sub(2_i64)) < 2_i64) || ((l.v44 & 3_i64) == 0_i64)) { 93 } else { 95 });
        }
        93 => {
            return Some(101);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.n = ((0_i64.wrapping_add(1_i64)) as u64);
            let _ = (l.v44.wrapping_sub(1_i64));
            return Some(100);
        }
        96 => {
            return Some(if (((0_i64.wrapping_add(1_i64)) != 0_i64) || (((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64)) { 97 } else { 99 });
        }
        97 => {
            return Some(101);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v43 = ((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64));
            l.n = ((0_i64.wrapping_add(1_i64)) as u64);
            let _ = free(&[l.v43]);
            return Some(100);
        }
        100 => {
            l.v42 = (l.n as i64);
            return Some(101);
        }
        101 => {
            let _ = free(&[l.v42]);
            let _ = (l.v157, -1_i64);
            return Some(if (l.v26 > 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[((l.v21 as i64).wrapping_add(1_i64))]);
            return Some(103);
        }
        103 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = free(&[l.v166]);
            return Some(105);
        }
        105 => {
            l.a6 = l.v153;
            return Some(if ((l.v11 as i64) != 0_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = free(&[l.v6]);
            l.a6 = l.v153;
            return Some(107);
        }
        107 => {
            return Some(2);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v165 = l.v22;
            l.v35 = (0_i64.wrapping_add(2_i64));
            l.v178 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v26 > 0_i64) { 111 } else { 112 });
        }
        111 => {
            let _ = free(&[((l.v21 as i64).wrapping_add(1_i64))]);
            return Some(112);
        }
        112 => {
            l.v175 = ((l.v11 as i64) as u64);
            l.v8 = l.v166;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 113 } else { 114 });
        }
        113 => {
            l.v36 = __readfsqword(&[4294967272_i64]);
            l.v37 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(115);
        }
        114 => {
            l.v36 = sub_1846ab0(&[]);
            let _ = __writefsqword(&[4294967280_i64, (l.v37 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(115);
        }
        115 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v36.wrapping_add(1_i64))]);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 0_i64);
            l.v169 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v170 = l.v36;
            l.v171 = ((l.v37 as i64) as u64);
            l.v172 = (0_i64 as i128);
            l.v173 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v174 = (0_i64 as i128);
            l.v38 = sub_1db8d00(&[]);
            let _ = sub_1d9a3d0(&[l.v38, 0_i64]);
            return Some(if (l.v38 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(120);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v162 = l.v35;
            let _ = sub_1d9aae0(&[l.v38, ((l.v174 as i64).wrapping_add(8_i64))]);
            let _ = sub_1d9aae0(&[l.v38, ((l.v174 as i64).wrapping_add(12_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), ("RustClass".as_ptr() as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            return Some(if ((sub_1db22f0(&[l.v38, DWORD2(&[(l.v174 as i64)]), 0_i64]) != 0_i64) || ({ let _ = ({ let _ = (0_i64.wrapping_add(0_i64)); ("RustFunction".as_ptr() as i64) }); ({ let _ = ({ let _ = (0_i64.wrapping_add(1_i64)); 0_i64 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(2_i64)); 0_i64 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(3_i64)); 0_i64 }); ({ let _ = ({ let _ = (0_i64.wrapping_add(4_i64)); 0_i64 }); (sub_1db22f0(&[l.v38, ((((l.v174 as i64) as u64) >> 32) as i64), 0_i64]) != 0_i64) }) }) }) }) })) { 119 } else { 122 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part3(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16fb120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e3a250 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59f560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_16fb120(&[l.src]);
            l.v39 = ((l.v175 as i64) as u64);
            l.v40 = l.v157;
            return Some(155);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v45 = malloc(&[160_i64]);
            return Some(if (l.v45 == 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = sub_16c986(&[8_i64, 160_i64]);
            return Some(124);
        }
        124 => {
            l.v46 = l.v45;
            let _ = memcpy(&[l.v45, l.src, 160_i64]);
            let _ = sub_1d9a3b0(&[l.v38, l.v46]);
            l.v47 = malloc(&[64_i64]);
            return Some(if (l.v47 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(174);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v48 = l.v47;
            let _ = (l.v47, 1_i64);
            let _ = ((l.v47.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v47.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v47.wrapping_add(5_i64)), l.v38);
            let _ = ((l.v47.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v47.wrapping_add(2_i64)), -1_i64);
            let _ = sub_1d9a3c0(&[(l.v47.wrapping_add(5_i64)), 268435456_i64]);
            let _ = ((l.v48.wrapping_add(2_i64)), -1_i64);
            let _ = sub_1d9a440(&[(l.v48.wrapping_add(5_i64)), 0_i64]);
            l.v164 = l.v48;
            let _ = ((l.v48.wrapping_add(2_i64)), 0_i64);
            l.v49 = sub_18308d0(&[1_i64]);
            l.v54 = (l.v49.wrapping_add(10_i64));
            return Some(if ((if (10_i64).overflowing_add(l.v49).1 { 1_i64 } else { 0_i64 }) != 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(135);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v55 = ((l.v50 as i64) as u32);
            return Some(if ((l.v50 as i64) >= 1000000000_i64) { 131 } else { 136 });
        }
        131 => {
            l.v56 = ((if (1_i64).overflowing_add(l.v54).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v54 = (l.v49.wrapping_add(11_i64));
            return Some(if (!((l.v56 as i64) != 0_i64)) { 132 } else { 134 });
        }
        132 => {
            l.v55 = (((l.v50 as i64).wrapping_sub(1000000000_i64)) as u32);
            return Some(137);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v51, l.v52, l.v53]);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v57 = malloc(&[16_i64]);
            return Some(if (l.v57 == 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(139);
        }
        139 => {
            let _ = (l.v57, l.v54);
            l.v159 = l.v57;
            let _ = ((l.v57.wrapping_add(2_i64)), (l.v55 as i64));
            l.v58 = l.v164;
            return Some(if ((l.v164.wrapping_add(2_i64)) != 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(171);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = ((l.v164.wrapping_add(2_i64)), -1_i64);
            l.v59 = (l.v58.wrapping_add(5_i64));
            l.v60 = sub_1d9a3a0(&[l.v59]);
            let _ = sub_1d9a3f0(&[l.v59, 0_i64, l.v60]);
            l.v61 = sub_1d9a3a0(&[l.v59]);
            l.v62 = l.v61;
            l.v63 = (l.v61.wrapping_add(48_i64));
            l.v39 = ((l.v175 as i64) as u64);
            return Some(if (l.v63 != 0_i64) { 143 } else { 148 });
        }
        143 => {
            l.v64 = (l.v61.wrapping_add(56_i64));
            return Some(if (l.v64 != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = l.v63;
            return Some(145);
        }
        145 => {
            return Some(if ((l.v64.wrapping_add(8_i64)) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = free(&[l.v63]);
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = ((l.v62.wrapping_add(48_i64)), l.v159);
            let _ = ((l.v62.wrapping_add(56_i64)), 0_i64);
            l.v65 = l.v164;
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v32 as i64) != 0_i64)) { 149 } else { 151 });
        }
        149 => {
            return Some(171);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = ((l.v65.wrapping_add(2_i64)), -1_i64);
            l.v66 = sub_1e3a250(&[(l.v65.wrapping_add(5_i64))]);
            l.v40 = l.v157;
            l.v8 = l.v166;
            return Some(if (l.v66 == 0_i64) { 152 } else { 166 });
        }
        152 => {
            let _ = (0_i64.wrapping_add(2_i64));
            l.v32 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_5a0fd0(&[l.v65]);
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = sub_59f560(&[l.v153]);
            l.v41 = l.v165;
            return Some(156);
        }
        156 => {
            let _ = (l.v40, -1_i64);
            return Some(if (l.v41 != 0_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = free(&[l.v178]);
            return Some(158);
        }
        158 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = free(&[l.v8]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part4(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16fa0c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db3b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dbb9b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59fc30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return None;
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = free(&[l.v6]);
            return None;
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(276);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v32 as i64) != 0_i64)) { 170 } else { 172 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(172);
        }
        172 => {
            let _ = ((l.v65.wrapping_add(2_i64)), -1_i64);
            l.v67 = l.v66;
            let _ = sub_1d9a420(&[l.v66]);
            l.v68 = malloc(&[64_i64]);
            return Some(if (l.v68 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            let _ = sub_16c986(&[8_i64, 64_i64]);
            return Some(175);
        }
        175 => {
            let _ = (l.v68, 1_i64);
            let _ = ((l.v68.wrapping_add(1_i64)), 1_i64);
            l.v69 = ((l.v153.wrapping_add(1_i64)) as i128);
            l.v70 = ((l.v153.wrapping_add(2_i64)) as i128);
            let _ = ((l.v68.wrapping_add(1_i64)), l.v153);
            let _ = ((l.v68.wrapping_add(2_i64)), (l.v69 as i64));
            l.v158 = l.v68;
            let _ = ((l.v68.wrapping_add(3_i64)), (l.v70 as i64));
            let _ = sub_1d9a420(&[l.v67]);
            l.v71 = sub_1dbb9b0(&[l.v67]);
            l.v153 = l.v67;
            let _ = ((l.v155 as i64), l.v72);
            return Some(if (l.v72 != 6_i64) { 176 } else { 286 });
        }
        176 => {
            let _ = ((l.v176.wrapping_add(0_i64)), l.v67);
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), l.v71);
            let _ = ((l.v176.wrapping_add(1_i64)), l.v71);
            let _ = ((l.v176.wrapping_add(2_i64)), l.v72);
            let _ = sub_1d9a420(&[l.v67]);
            let _ = sub_59fc30(&[(l.v222 as i64), l.v67, 1_i64, 0_i64]);
            l.v77 = ((l.v222 as i64) as i8);
            return Some(if ((l.v222 as i64) != -1_i64) { 177 } else { 182 });
        }
        177 => {
            l.v191 = ((l.v225 as i64) as i128);
            l.v190 = ((l.v224 as i64) as i128);
            let _ = qmemcpy(&[l.v189, l.v223, 0_i64]);
            return Some(178);
        }
        178 => {
            l.v78 = (l.v189 as i128);
            l.v79 = ((l.v189.wrapping_add(15_i64)) as i128);
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v191 as i64));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v190 as i64));
            return Some(179);
        }
        179 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v78 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v79 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v77 as i64));
            return Some(180);
        }
        180 => {
            let _ = sub_1db3b70(&[l.v153, ((l.v155 as i64).wrapping_add(1_i64)), (l.v155 as i64)]);
            let _ = sub_1db6470(&[l.v153]);
            return Some(289);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = sub_16fa0c0(&[(l.v188 as i64), (l.v223.wrapping_add(7_i64)), 1_i64]);
            l.v77 = ((l.v188 as i64) as i8);
            return Some(if ((l.v188 as i64) != -1_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(178);
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 5_i64, (l.v189.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 186 } else { 188 });
        }
        186 => {
            let _ = (0_i64, 0_i64);
            return Some(180);
        }
        187 => {
            return Some(188);
        }
        188 => {
            let _ = sub_1d9a420(&[l.v67]);
            let _ = sub_59fc30(&[(l.v226 as i64), l.v67, 1_i64, 0_i64]);
            l.v77 = ((l.v226 as i64) as i8);
            return Some(if ((l.v226 as i64) != -1_i64) { 189 } else { 192 });
        }
        189 => {
            l.v195 = ((l.v229 as i64) as i128);
            l.v194 = ((l.v228 as i64) as i128);
            let _ = qmemcpy(&[l.v193, l.v227, 0_i64]);
            return Some(190);
        }
        190 => {
            l.v78 = (l.v193 as i128);
            l.v79 = ((l.v193.wrapping_add(15_i64)) as i128);
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v195 as i64));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v194 as i64));
            return Some(179);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = sub_16fa0c0(&[(l.v192 as i64), (l.v227.wrapping_add(7_i64)), 0_i64]);
            l.v77 = ((l.v192 as i64) as i8);
            return Some(if ((l.v192 as i64) != -1_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(190);
        }
        194 => {
            return Some(195);
        }
        195 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 6_i64, (l.v193.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(283);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = sub_1d9a420(&[l.v67]);
            let _ = sub_5a0130(&[(l.v201 as i64), l.v67]);
            l.v81 = ((l.v201 as i64) as i8);
            return Some(if ((l.v201 as i64) != -1_i64) { 199 } else { 202 });
        }
        199 => {
            l.v82 = (l.v202 as i128);
            l.v83 = ((l.v202.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v202.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v202.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part5(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a01a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a03c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v85 as i64));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v84 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v82 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v83 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v81 as i64));
            return Some(284);
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 5_i64, (l.v202.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(283);
        }
        204 => {
            return Some(205);
        }
        205 => {
            let _ = sub_1d9a420(&[l.v67]);
            let _ = sub_5a01a0(&[(l.v203 as i64), l.v67]);
            l.v81 = ((l.v203 as i64) as i8);
            return Some(if ((l.v203 as i64) != -1_i64) { 206 } else { 208 });
        }
        206 => {
            l.v82 = (l.v204 as i128);
            l.v83 = ((l.v204.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v204.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v204.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 5_i64, (l.v204.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(283);
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = sub_1d9a420(&[l.v67]);
            let _ = sub_5a0210(&[(l.v205 as i64), l.v67]);
            l.v81 = ((l.v205 as i64) as i8);
            return Some(if ((l.v205 as i64) != -1_i64) { 212 } else { 214 });
        }
        212 => {
            l.v82 = (l.v206 as i128);
            l.v83 = ((l.v206.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v206.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v206.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 7_i64, (l.v206.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(283);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(276);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0280(&[(l.v207 as i64), l.v153, l.v158]);
            l.v81 = ((l.v207 as i64) as i8);
            return Some(if ((l.v207 as i64) != -1_i64) { 222 } else { 224 });
        }
        222 => {
            l.v82 = (l.v208 as i128);
            l.v83 = ((l.v208.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v208.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v208.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 1_i64, (l.v208.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 225 } else { 282 });
        }
        225 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(276);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0320(&[(l.v209 as i64), l.v153, l.v158]);
            l.v81 = ((l.v209 as i64) as i8);
            return Some(if ((l.v209 as i64) != -1_i64) { 229 } else { 231 });
        }
        229 => {
            l.v82 = (l.v210 as i128);
            l.v83 = ((l.v210.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v210.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v210.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 4_i64, (l.v210.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 232 } else { 281 });
        }
        232 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(276);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a03c0(&[(l.v211 as i64), l.v153, l.v158]);
            l.v81 = ((l.v211 as i64) as i8);
            return Some(if ((l.v211 as i64) != -1_i64) { 236 } else { 238 });
        }
        236 => {
            l.v82 = (l.v212 as i128);
            l.v83 = ((l.v212.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v212.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v212.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        237 => {
            return Some(238);
        }
        238 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 4_i64, (l.v212.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 239 } else { 280 });
        }
        239 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part6(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db3b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a05a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a06e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(276);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0460(&[(l.v213 as i64), l.v153, l.v158]);
            l.v81 = ((l.v213 as i64) as i8);
            return Some(if ((l.v213 as i64) != -1_i64) { 243 } else { 245 });
        }
        243 => {
            l.v82 = (l.v214 as i128);
            l.v83 = ((l.v214.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v214.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v214.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 4_i64, (l.v214.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 246 } else { 279 });
        }
        246 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(276);
        }
        248 => {
            return Some(249);
        }
        249 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0500(&[(l.v215 as i64), l.v153, l.v158]);
            l.v81 = ((l.v215 as i64) as i8);
            return Some(if ((l.v215 as i64) != -1_i64) { 250 } else { 252 });
        }
        250 => {
            l.v82 = (l.v216 as i128);
            l.v83 = ((l.v216.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v216.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v216.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        251 => {
            return Some(252);
        }
        252 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 6_i64, (l.v216.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 253 } else { 278 });
        }
        253 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(276);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a05a0(&[(l.v217 as i64), l.v153, l.v158]);
            l.v81 = ((l.v217 as i64) as i8);
            return Some(if ((l.v217 as i64) != -1_i64) { 257 } else { 259 });
        }
        257 => {
            l.v82 = (l.v218 as i128);
            l.v83 = ((l.v218.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v218.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v218.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 4_i64, (l.v218.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 260 } else { 277 });
        }
        260 => {
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v32 as i64) != 0_i64)) { 261 } else { 275 });
        }
        261 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0640(&[(l.v219 as i64), l.v153, l.v158]);
            l.v81 = ((l.v219 as i64) as i8);
            return Some(if ((l.v219 as i64) != -1_i64) { 262 } else { 264 });
        }
        262 => {
            l.v82 = (l.v220 as i128);
            l.v83 = ((l.v220.wrapping_add(15_i64)) as i128);
            l.v84 = ((l.v220.wrapping_add(31_i64)) as i128);
            l.v85 = ((l.v220.wrapping_add(47_i64)) as i128);
            return Some(200);
        }
        263 => {
            return Some(264);
        }
        264 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 5_i64, (l.v220.wrapping_add(7_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 265 } else { 273 });
        }
        265 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a06e0(&[0_i64, l.v153, l.v158]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 266 } else { 270 });
        }
        266 => {
            let _ = sub_5a0030(&[0_i64, l.v176, 0_i64, 4_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(406);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = (0_i64, 0_i64);
            return Some(271);
        }
        270 => {
            let _ = (0_i64, 0_i64);
            return Some(271);
        }
        271 => {
            l.v87 = l.v153;
            let _ = sub_1db3b70(&[l.v153, ((l.v155 as i64).wrapping_add(1_i64)), (l.v155 as i64)]);
            return Some(422);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(283);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            let _ = BUG(&[]);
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

// split-helper 8/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part7(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_153e7f8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a3a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            let _ = (0_i64, 0_i64);
            return Some(284);
        }
        284 => {
            l.v40 = l.v157;
            return Some(180);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v73 = sub_1d9a430(&[l.v67]);
            l.v74 = sub_1d9a3a0(&[l.v73]);
            l.v75 = l.v74;
            l.v76 = (l.v74.wrapping_add(1_i64));
            let _ = (l.v74, 0_i64);
            return Some(if (l.v75 != 0_i64) { 287 } else { 288 });
        }
        287 => {
            let _ = sub_153e7f8(&[l.v75, l.v76]);
            return Some(288);
        }
        288 => {
            let _ = sub_1db6470(&[l.v67]);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v155 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 9_i64);
            return Some(289);
        }
        289 => {
            l.v32 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 290 } else { 291 });
        }
        290 => {
            let _ = sub_5a0bd0(&[l.v158]);
            return Some(291);
        }
        291 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(431);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            let _ = sub_5a0e10(&[0_i64]);
            l.v162 = -2_i64;
            return Some(296);
        }
        296 => {
            l.v80 = l.v153;
            return Some(297);
        }
        297 => {
            return Some(if true { 298 } else { 505 });
        }
        298 => {
            let _ = sub_1db6470(&[l.v80]);
            l.v107 = l.v164;
            l.v32 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = ((l.v107.wrapping_add(2_i64)), -1_i64);
            let _ = sub_1db6470(&[l.v80]);
            let _ = ((l.v107.wrapping_add(2_i64)), 0_i64);
            return Some(305);
        }
        300 => {
            return Some(if (l.v80 <= 1_i64) { 301 } else { 304 });
        }
        301 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) == 0_i64) || ({ let _ = ({ l.v80 = l.v153; (l.v80 as i64) }); (sub_220540(&[]) != 0_i64) })) { 302 } else { 303 });
        }
        302 => {
            let _ = sub_172620(&[0_i64, 42_i64, 0_i64]);
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            let _ = sub_1db6470(&[l.v80]);
            l.v107 = l.v164;
            return Some(305);
        }
        305 => {
            l.v39 = ((l.v175 as i64) as u64);
            l.v108 = (l.v107.wrapping_sub(1_i64));
            l.v32 = ((if (l.v107 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v107, l.v108);
            l.v41 = l.v165;
            return Some(if ((l.v32 as i64) != 0_i64) { 306 } else { 314 });
        }
        306 => {
            let _ = sub_5a0fd0(&[l.v107]);
            l.v41 = l.v165;
            l.v32 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v32 as i64) != 0_i64)) { 307 } else { 313 });
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v110 = l.v162;
            return Some(if (l.v162 == -2_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(156);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(322);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(318);
        }
        314 => {
            l.v109 = (l.v108.wrapping_sub(1_i64));
            let _ = (l.v107, l.v109);
            return Some(if (l.v109 != 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(308);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            let _ = sub_5a0fd0(&[l.v107]);
            l.v41 = l.v165;
            l.v110 = l.v162;
            return Some(if (l.v162 == -2_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(156);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part8(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59f680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v111 = (0_i64 as u64);
            return Some(if (l.v110 != -1_i64) { 323 } else { 324 });
        }
        323 => {
            l.v111 = ((l.v155 as i64) as u64);
            return Some(324);
        }
        324 => {
            l.v112 = l.v158;
            l.v164 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v110 == -1_i64) { 325 } else { 326 });
        }
        325 => {
            l.v112 = 1_i64;
            return Some(326);
        }
        326 => {
            let _ = sub_59f680(&[0_i64, l.v181, (l.v182 as i64), (l.v111 as i64)]);
            l.v114 = (0_i64.wrapping_add(1_i64));
            l.v113 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) < (l.v111 as i64)) { 327 } else { 328 });
        }
        327 => {
            l.v111 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(328);
        }
        328 => {
            return Some(if ((l.v111 as i64) == 0_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(367);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v153 = (0_i64.wrapping_add(0_i64));
            l.v115 = sub_308640(&[(l.v111 as i64), 1_i64]);
            return Some(if (l.v115 == 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(405);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v164 = l.v115;
            return Some(if ((l.v111 as i64) < 4_i64) { 335 } else { 346 });
        }
        335 => {
            l.v116 = 0_i64;
            return Some(336);
        }
        336 => {
            l.v117 = l.v116;
            l.v118 = (((l.v111 as i64) & 3_i64) as u64);
            return Some(if (((l.v111 as i64) & 3_i64) != 0_i64) { 337 } else { 340 });
        }
        337 => {
            l.v117 = l.v116;
            return Some(338);
        }
        338 => {
            let _ = ((l.v115.wrapping_add(l.v117)), ((l.v114.wrapping_add(l.v117)) ^ (l.v112.wrapping_add(l.v117))));
            l.v117 = (l.v117 as i64).wrapping_add(1_i64) as i64;
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v118 as i64) != 0_i64) { 338 } else { 339 });
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(if ((l.v116.wrapping_sub((l.v111 as i64))) <= -4_i64) { 341 } else { 344 });
        }
        341 => {
            return Some(342);
        }
        342 => {
            let _ = ((l.v115.wrapping_add(l.v117)), ((l.v114.wrapping_add(l.v117)) ^ (l.v112.wrapping_add(l.v117))));
            let _ = ((l.v115.wrapping_add((l.v117.wrapping_add(1_i64)))), ((l.v114.wrapping_add((l.v117.wrapping_add(1_i64)))) ^ (l.v112.wrapping_add((l.v117.wrapping_add(1_i64))))));
            let _ = ((l.v115.wrapping_add((l.v117.wrapping_add(2_i64)))), ((l.v114.wrapping_add((l.v117.wrapping_add(2_i64)))) ^ (l.v112.wrapping_add((l.v117.wrapping_add(2_i64))))));
            let _ = ((l.v115.wrapping_add((l.v117.wrapping_add(3_i64)))), ((l.v114.wrapping_add((l.v117.wrapping_add(3_i64)))) ^ (l.v112.wrapping_add((l.v117.wrapping_add(3_i64))))));
            l.v117 = (l.v117 as i64).wrapping_add(4_i64);
            return Some(if ((l.v111 as i64) != l.v117) { 342 } else { 343 });
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(366);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v116 = 0_i64;
            return Some(if (((l.v114.wrapping_sub(l.v115)) > -32_i64) || ((l.v112.wrapping_sub(l.v115)) > -32_i64)) { 347 } else { 349 });
        }
        347 => {
            return Some(336);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(if ((l.v111 as i64) >= 32_i64) { 350 } else { 359 });
        }
        350 => {
            l.v116 = ((l.v111 as i64) & 9223372036854775776_i64);
            l.v137 = 0_i64;
            return Some(351);
        }
        351 => {
            l.v138 = (_mm_xor_pd(&[(l.v112.wrapping_add((l.v137.wrapping_add(16_i64)))), (l.v114.wrapping_add((l.v137.wrapping_add(16_i64))))]) as i128);
            let _ = ((l.v115.wrapping_add(l.v137)), _mm_xor_pd(&[(l.v112.wrapping_add(l.v137)), (l.v114.wrapping_add(l.v137))]));
            let _ = ((l.v115.wrapping_add((l.v137.wrapping_add(16_i64)))), (l.v138 as i64));
            l.v137 = (l.v137 as i64).wrapping_add(32_i64);
            return Some(if (l.v116 != l.v137) { 351 } else { 352 });
        }
        352 => {
            return Some(if ((l.v111 as i64) == l.v116) { 353 } else { 355 });
        }
        353 => {
            return Some(366);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(if (((l.v111 as i64) & 28_i64) == 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(336);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(360);
        }
        359 => {
            l.v116 = 0_i64;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part9(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v139 = l.v116;
            l.v116 = ((l.v111 as i64) & 9223372036854775804_i64);
            return Some(361);
        }
        361 => {
            let _ = ((l.v115.wrapping_add(l.v139)), ((l.v114.wrapping_add(l.v139)) ^ (l.v112.wrapping_add(l.v139))));
            l.v139 = (l.v139 as i64).wrapping_add(4_i64);
            return Some(if (l.v116 != l.v139) { 361 } else { 362 });
        }
        362 => {
            return Some(if ((l.v111 as i64) != l.v116) { 363 } else { 365 });
        }
        363 => {
            return Some(336);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v113 = l.v153;
            return Some(367);
        }
        367 => {
            l.v163 = (l.v111 as i64);
            return Some(if (l.v113 != 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = free(&[l.v114]);
            return Some(369);
        }
        369 => {
            let _ = ((l.v119 as i64), 0_i64);
            return Some(if (l.v162 != -1_i64) { 370 } else { 371 });
        }
        370 => {
            let _ = ((l.v119 as i64), l.v158);
            return Some(371);
        }
        371 => {
            let _ = (((l.v119 as i64).wrapping_add(1_i64)), (l.v155 as i64));
            return Some(if (l.v162 == -1_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = (((l.v119 as i64).wrapping_add(1_i64)), 9_i64);
            return Some(373);
        }
        373 => {
            let _ = (0_i64, (l.v119 as i64));
            let _ = (l.src, l.v181);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.src]);
            l.v120 = (0_i64.wrapping_add(1_i64));
            l.v155 = (0_i64 as i128);
            l.v153 = ((0_i64.wrapping_add(1_i64)).wrapping_add((0_i64.wrapping_add(2_i64))));
            l.v121 = (-2128831035_i64 as i32);
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | ((0_i64 as u16) as i64))) as u32);
            return Some(374);
        }
        374 => {
            return Some(if true { 375 } else { 397 });
        }
        375 => {
            return Some(if ((l.v122 as i64) != 0_i64) { 377 } else { 379 });
        }
        376 => {
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | (((l.v123 as i64) as u16) as i64))) as u32);
            return Some(374);
        }
        377 => {
            return Some(384);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if (l.v120 == l.v153) { 380 } else { 382 });
        }
        380 => {
            return Some(397);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | ((l.v120 as u16) as i64))) as u32);
            return Some(if (((l.v122 as i64) & 128_i64) == 0_i64) { 383 } else { 386 });
        }
        383 => {
            l.v120 = (l.v120.wrapping_add(1_i64));
            return Some(384);
        }
        384 => {
            l.v123 = (0_i64 as i16);
            return Some(396);
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.v126 = (((l.v122 as i64) & 31_i64) as i32);
            l.v127 = (((l.v120.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v122 as i64) <= 223_i64) { 387 } else { 389 });
        }
        387 => {
            l.v120 = (l.v120.wrapping_add(2_i64));
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | ((((l.v127 as i64) | ((l.v126 as i64).wrapping_shl((6_i64 as u32)))) as u16) as i64))) as u32);
            return Some(384);
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v128 = ((((l.v127 as i64).wrapping_shl((6_i64 as u32))) | ((l.v120.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v122 as i64) < 240_i64) { 390 } else { 391 });
        }
        390 => {
            l.v120 = (l.v120.wrapping_add(3_i64));
            l.v122 = ((((l.v126 as i64).wrapping_shl((12_i64 as u32))) | (l.v128 as i64)) as u32);
            return Some(392);
        }
        391 => {
            l.v129 = ((0_i64.wrapping_add(3_i64)) as u8);
            l.v122 = (((((l.v126 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v128 as i64).wrapping_shl((6_i64 as u32))) | ((l.v129 as i64) & 63_i64))) as u32);
            return Some(392);
        }
        392 => {
            return Some(if ((l.v122 as i64) <= 65535_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(384);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v123 = ((((l.v122 as i64) & 1023_i64) | 56320_i64) as i16);
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | ((((((l.v122 as i64).wrapping_shr((10_i64 as u32))).wrapping_add(16320_i64)) | 55296_i64) as u16) as i64))) as u32);
            return Some(396);
        }
        396 => {
            let _ = (((l.v124 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(((l.v122 as i64) ^ (l.v121 as i64)).wrapping_mul(((16777619.0_f64).to_bits() as i64))), ((4294967296.0_f64).to_bits() as i64)]));
            l.v125 = ((_mm_cmplt_sd(&[(l.v124 as i64), 0_i64]).wrapping_add(0_i64)) as f64);
            l.v121 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (((!(l.v125 as i64)) & ((l.v124 as i64).wrapping_add(0_i64))) | ((((l.v124 as i64).wrapping_add(0_i64)).wrapping_add(((4294967296.0_f64).to_bits() as i64))) & (l.v125 as i64)))])]) as i32);
            return Some(374);
        }
        397 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v121 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, 0_i64]);
            return Some(if ((l.v155 as i64) != 0_i64) { 398 } else { 399 });
        }
        398 => {
            let _ = free(&[((l.v155 as i64).wrapping_add(1_i64))]);
            return Some(399);
        }
        399 => {
            l.v111 = ((l.n as i64) as u64);
            return Some(if (((l.n as i64) & -9223372036854775808_i64) != 0_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part10(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_16f9e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fae80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16faf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9d2e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9d300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1daf060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db3b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0880 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0a00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_16c9a0(&[l.v131, l.v132, l.v130]);
            return Some(401);
        }
        401 => {
            l.v133 = sub_308640(&[(l.n as i64), 1_i64]);
            return Some(if (l.v133 != 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(505);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v86 = (sub_16c973(&[1_i64, (l.v111 as i64)]) as f64);
            return Some(406);
        }
        406 => {
            l.v148 = sub_1d9d2e0(&[l.v153, (l.v86 as i64)]);
            l.v150 = l.v149;
            let _ = sub_1d9a420(&[l.v153]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v153);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v148);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v150);
            let _ = sub_5a0780(&[0_i64, 0_i64, 0_i64, 4_i64, l.v176]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 407 } else { 426 });
        }
        407 => {
            let _ = sub_1db3b70(&[l.v153, l.v148, l.v150]);
            let _ = sub_1db6470(&[l.v153]);
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_5a0880(&[0_i64, l.v153]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 408 } else { 410 });
        }
        408 => {
            let _ = (0_i64, 0_i64);
            l.v40 = l.v157;
            return Some(295);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v87 = (0_i64.wrapping_add(2_i64));
            let _ = sub_5a0a00(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 411 } else { 420 });
        }
        411 => {
            let _ = ((l.v155 as i64), (0_i64.wrapping_add(1_i64)));
            l.v151 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = sub_1d9a420(&[l.v153]);
            l.v158 = (l.v151 as i64);
            let _ = sub_16faf30(&[0_i64, l.v153, (l.v151 as i64), ((l.v151 as i64).wrapping_add(1_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 412 } else { 416 });
        }
        412 => {
            let _ = sub_16fae80(&[l.src, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 255_i64) { 413 } else { 414 });
        }
        413 => {
            l.v152 = ((l.src.wrapping_add(24_i64)) as i128);
            l.v163 = (l.src.wrapping_add(40_i64));
            let _ = sub_1db6470(&[(l.src.wrapping_add(16_i64))]);
            let _ = sub_5a0ae0(&[0_i64, (l.src.wrapping_add(24_i64))]);
            let _ = sub_1db3b70(&[(l.v152 as i64), ((l.v152 as i64).wrapping_add(1_i64)), l.v163]);
            let _ = sub_1db6470(&[(l.v152 as i64)]);
            return Some(415);
        }
        414 => {
            let _ = (0_i64, l.src);
            return Some(415);
        }
        415 => {
            return Some(417);
        }
        416 => {
            let _ = (0_i64, 0_i64);
            return Some(417);
        }
        417 => {
            return Some(if ((l.v155 as i64) != 0_i64) { 418 } else { 419 });
        }
        418 => {
            let _ = free(&[(l.v151 as i64)]);
            return Some(419);
        }
        419 => {
            return Some(421);
        }
        420 => {
            let _ = (0_i64, 0_i64);
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            let _ = sub_1db6470(&[l.v87]);
            l.v40 = l.v157;
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(295);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(430);
        }
        426 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_1db3b70(&[l.v153, l.v148, l.v150]);
            let _ = sub_1db6470(&[l.v153]);
            l.v40 = l.v157;
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(295);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v88 = l.v153;
            let _ = sub_5a0c00(&[l.src, l.v153, l.v178, l.v162, ("eval_script".as_ptr() as i64), 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 255_i64) { 432 } else { 434 });
        }
        432 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.src.wrapping_add(8_i64)));
            let _ = sub_1d9a420(&[l.v153]);
            l.v93 = (0_i64.wrapping_add(3_i64));
            l.v94 = l.v153;
            l.v95 = (__PAIR128__(&[(0_i64.wrapping_add(2_i64)), l.v153]) as u128);
            return Some(488);
        }
        433 => {
            return Some(434);
        }
        434 => {
            let _ = (0_i64, l.src);
            l.v89 = sub_1d9d300(&[l.v153]);
            l.v91 = l.v90;
            let _ = sub_1d9a420(&[l.v153]);
            let _ = ((l.v198.wrapping_add(0_i64)), l.v153);
            l.v158 = l.v89;
            let _ = ((l.v198.wrapping_add(1_i64)), l.v89);
            l.v162 = l.v91;
            let _ = ((l.v198.wrapping_add(2_i64)), l.v91);
            l.v92 = -1_i64;
            return Some(if ((sub_16f9e50(&[l.v198]).wrapping_sub(15_i64)) >= 249_i64) { 435 } else { 456 });
        }
        435 => {
            let _ = sub_16fb520(&[l.src, 0_i64, 7_i64, l.v153]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 436 } else { 439 });
        }
        436 => {
            let _ = (0_i64, l.src);
            return Some(437);
        }
        437 => {
            let _ = sub_5a0e10(&[0_i64]);
            return Some(457);
        }
        438 => {
            return Some(439);
        }
        439 => {
            let _ = ((l.v155 as i64), (l.src.wrapping_add(8_i64)));
            l.v99 = ((l.src.wrapping_add(16_i64)) as u32);
            let _ = (l.src, sub_1daf060(&[l.v153, l.v158, l.v162, (l.src.wrapping_add(16_i64))]));
            let _ = ((l.src.wrapping_add(8_i64)), l.v100);
            let _ = sub_16fb410(&[0_i64, l.v153, l.src]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part11(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f9e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f9f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fb580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db1190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db3b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1df5910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = (0_i64, 0_i64);
            l.v88 = (l.v155 as i64);
            let _ = sub_1db1190(&[(l.v155 as i64), (l.v99 as i64)]);
            let _ = sub_1db6470(&[(l.v155 as i64)]);
            return Some(437);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v187 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v88 = l.v153;
            let _ = sub_1d9a420(&[l.v153]);
            l.v186 = l.v153;
            return Some(if (sub_16f9e50(&[l.v186]) >= 3_i64) { 443 } else { 447 });
        }
        443 => {
            let _ = sub_16fb580(&[l.src, l.v186]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 444 } else { 446 });
        }
        444 => {
            let _ = (0_i64, l.src);
            l.v88 = (l.src.wrapping_add(0_i64));
            let _ = sub_1db1190(&[(l.v155 as i64), (l.v99 as i64)]);
            let _ = sub_1db6470(&[(l.v155 as i64)]);
            return Some(437);
        }
        445 => {
            return Some(446);
        }
        446 => {
            let _ = ((0_i64.wrapping_add(3_i64)), (l.src.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.src.wrapping_add(8_i64)));
            return Some(448);
        }
        447 => {
            let _ = ((0_i64.wrapping_add(1_i64)), -1_i64);
            l.v88 = l.v153;
            let _ = sub_1db3b70(&[l.v153, (l.v187 as i64), ((l.v187 as i64).wrapping_add(1_i64))]);
            let _ = sub_1db6470(&[l.v153]);
            return Some(448);
        }
        448 => {
            let _ = sub_1db1190(&[(l.v155 as i64), (l.v99 as i64)]);
            let _ = sub_1db6470(&[(l.v155 as i64)]);
            return Some(if ((0_i64.wrapping_add(1_i64)) != -1_i64) { 449 } else { 455 });
        }
        449 => {
            let _ = ((l.v155 as i64), (0_i64.wrapping_add(3_i64)));
            l.v88 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 450 } else { 451 });
        }
        450 => {
            l.v92 = (0_i64.wrapping_add(1_i64));
            return Some(454);
        }
        451 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 452 } else { 453 });
        }
        452 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(456);
        }
        456 => {
            return Some(457);
        }
        457 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_16f9f60(&[l.src, l.v153]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 458 } else { 460 });
        }
        458 => {
            let _ = sub_5a0e10(&[l.src]);
            return Some(501);
        }
        459 => {
            return Some(460);
        }
        460 => {
            let _ = qmemcpy(&[0_i64, (l.src.wrapping_add(8_i64)), 24_i64]);
            let _ = sub_1d9a420(&[l.v153]);
            let _ = sub_16f9f60(&[l.src, l.v153]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 255_i64) { 461 } else { 500 });
        }
        461 => {
            l.v102 = (l.src.wrapping_add(8_i64));
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(24_i64)));
            l.v163 = (l.src.wrapping_add(16_i64));
            return Some(if (l.v92 == -1_i64) { 462 } else { 463 });
        }
        462 => {
            let _ = sub_5a0e80(&[l.v183]);
            return Some(464);
        }
        463 => {
            l.v183 = l.v92;
            l.v184 = l.v88;
            l.v185 = (l.v155 as i64);
            return Some(464);
        }
        464 => {
            let _ = sub_16fb520(&[l.src, 0_i64, 5_i64, l.v102]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 465 } else { 469 });
        }
        465 => {
            let _ = (0_i64, l.src);
            return Some(if (l.v183 != 0_i64) { 466 } else { 467 });
        }
        466 => {
            let _ = free(&[l.v184]);
            return Some(467);
        }
        467 => {
            return Some(471);
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v104 = (l.src.wrapping_add(8_i64));
            l.v105 = ((l.src.wrapping_add(16_i64)) as u32);
            let _ = sub_16fb460(&[l.src, l.v183, l.v102]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 470 } else { 473 });
        }
        470 => {
            let _ = (0_i64, l.src);
            let _ = sub_1db1190(&[l.v104, (l.v105 as i64)]);
            let _ = sub_1db6470(&[l.v104]);
            return Some(471);
        }
        471 => {
            let _ = sub_5a0e10(&[0_i64]);
            return Some(481);
        }
        472 => {
            return Some(473);
        }
        473 => {
            let _ = ((l.v155 as i64), (l.v12 as i64));
            l.v140 = l.v102;
            l.v141 = (l.src.wrapping_add(16_i64));
            l.v142 = ((l.v105 as i64) as u32);
            l.v143 = (l.src.wrapping_add(24_i64));
            let _ = sub_1db6470(&[(l.src.wrapping_add(8_i64))]);
            l.v177 = l.v140;
            l.v144 = l.v140;
            l.v145 = ((l.v142 as i64) as u32);
            return Some(if (sub_1df5910(&[l.v144, l.v163, ((l.v155 as i64).wrapping_add(1_i64)), (l.v142 as i64), l.v141, l.v143]) < 0_i64) { 474 } else { 478 });
        }
        474 => {
            l.v146 = l.v177;
            let _ = sub_16fb3d0(&[0_i64, l.v177]);
            l.v147 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = sub_1db1190(&[l.v104, (l.v145 as i64)]);
            let _ = sub_1db6470(&[l.v104]);
            l.v32 = ((if ((l.v147 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v102 = l.v146;
            l.v12 = ((l.v155 as i64) as u64);
            l.v8 = l.v166;
            return Some(if (!((l.v32 as i64) != 0_i64)) { 475 } else { 477 });
        }
        475 => {
            return Some(471);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(479);
        }
        478 => {
            let _ = sub_1db1190(&[l.v104, (l.v142 as i64)]);
            let _ = sub_1db6470(&[l.v104]);
            return Some(479);
        }
        479 => {
            let _ = sub_1d9a420(&[l.v153]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v153);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_5a0ed0(&[l.src, 0_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 480 } else { 484 });
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0x59ccc0 | source=crates/kr-app/src/cheat_js.rs:75 | blocks=480..517
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_59ccc0_part12(l: &mut Locals59CCC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f9fe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16fafc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db3b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a1320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = sub_5a0e10(&[l.src]);
            l.v12 = ((l.v155 as i64) as u64);
            l.v102 = l.v177;
            l.v8 = l.v166;
            return Some(481);
        }
        481 => {
            let _ = sub_1db3b70(&[l.v102, l.v163, ((l.v155 as i64).wrapping_add(1_i64))]);
            let _ = sub_1db6470(&[l.v102]);
            return Some(482);
        }
        482 => {
            l.v106 = (0_i64.wrapping_add(0_i64));
            let _ = sub_1db3b70(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = sub_1db6470(&[l.v106]);
            return Some(504);
        }
        483 => {
            return Some(484);
        }
        484 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v177);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v163);
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v155 as i64).wrapping_add(1_i64)));
            let _ = sub_5a0780(&[l.src, 0_i64, 0_i64, 1_i64, 0_i64]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 255_i64) { 485 } else { 487 });
        }
        485 => {
            let _ = sub_5a0e10(&[l.src]);
            l.v12 = ((l.v155 as i64) as u64);
            l.v8 = l.v166;
            return Some(482);
        }
        486 => {
            return Some(487);
        }
        487 => {
            l.v95 = (0_i64 as u128);
            l.v93 = (0_i64.wrapping_add(2_i64));
            let _ = sub_1db3b70(&[l.v153, l.v158, l.v162]);
            let _ = sub_1db6470(&[l.v153]);
            let _ = sub_5a0e10(&[0_i64]);
            l.v94 = l.v153;
            l.v12 = ((l.v155 as i64) as u64);
            l.v8 = l.v166;
            return Some(488);
        }
        488 => {
            let _ = sub_16fafc0(&[0_i64, l.v94, ((l.v95 as i64).wrapping_add(1_i64)), l.v93, 0_i64]);
            let _ = sub_1db3b70(&[(l.v95 as i64), ((l.v95 as i64).wrapping_add(1_i64)), l.v93]);
            let _ = sub_1db6470(&[(l.v95 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 489 } else { 492 });
        }
        489 => {
            let _ = sub_5a0e10(&[0_i64]);
            l.v96 = -2_i64;
            return Some(490);
        }
        490 => {
            l.v40 = l.v157;
            l.v162 = l.v96;
            return Some(296);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 493 } else { 495 });
        }
        493 => {
            l.v96 = -1_i64;
            return Some(490);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v97 = (0_i64.wrapping_add(1_i64));
            l.v98 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = sub_16f9fe0(&[l.src, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 255_i64) { 496 } else { 498 });
        }
        496 => {
            l.v103 = (l.src.wrapping_add(8_i64));
            let _ = ((l.v155 as i64), (l.src.wrapping_add(24_i64)));
            l.v158 = (l.src.wrapping_add(16_i64));
            let _ = sub_1db3b70(&[l.v97, (l.v98 as i64), ((l.v98 as i64).wrapping_add(1_i64))]);
            let _ = sub_1db6470(&[l.v97]);
            l.v96 = l.v103;
            return Some(490);
        }
        497 => {
            return Some(498);
        }
        498 => {
            let _ = sub_5a0e10(&[l.src]);
            let _ = sub_1db3b70(&[l.v97, (l.v98 as i64), ((l.v98 as i64).wrapping_add(1_i64))]);
            let _ = sub_1db6470(&[l.v97]);
            l.v162 = -2_i64;
            l.v40 = l.v157;
            return Some(296);
        }
        499 => {
            return Some(500);
        }
        500 => {
            let _ = sub_5a0e10(&[l.src]);
            l.v101 = (0_i64.wrapping_add(0_i64));
            let _ = sub_1db3b70(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = sub_1db6470(&[l.v101]);
            return Some(501);
        }
        501 => {
            return Some(if ((l.v92.wrapping_sub(1_i64)) <= -3_i64) { 502 } else { 503 });
        }
        502 => {
            let _ = free(&[l.v88]);
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v80 = l.v153;
            let _ = sub_1db3b70(&[l.v153, l.v158, l.v162]);
            let _ = sub_1db6470(&[l.v153]);
            let _ = sub_5a0e10(&[0_i64]);
            l.v162 = -2_i64;
            l.v40 = l.v157;
            return Some(297);
        }
        505 => {
            l.v154 = l.v133;
            let _ = memcpy(&[l.v133, l.v180, (l.v111 as i64)]);
            l.v134 = l.v164;
            l.v135 = l.v163;
            let _ = sub_5a1320(&[(l.v199 as i64), l.v164, l.v163]);
            return Some(if (l.v135 != 0_i64) { 506 } else { 507 });
        }
        506 => {
            let _ = free(&[l.v134]);
            return Some(507);
        }
        507 => {
            let _ = qmemcpy(&[(l.v157.wrapping_add(6_i64)), l.src, 24_i64]);
            l.v136 = ((l.n as i64) as u64);
            let _ = (l.v157, (l.n as i64));
            let _ = ((l.v157.wrapping_add(1_i64)), l.v154);
            let _ = ((l.v157.wrapping_add(2_i64)), (l.v136 as i64));
            let _ = ((l.v157.wrapping_add(3_i64)), (l.v199 as i64));
            let _ = ((l.v157.wrapping_add(5_i64)), (l.v200 as i64));
            return Some(if ((l.v162.wrapping_sub(1_i64)) <= -3_i64) { 508 } else { 509 });
        }
        508 => {
            let _ = free(&[l.v158]);
            return Some(509);
        }
        509 => {
            return Some(if (l.v165 != 0_i64) { 510 } else { 511 });
        }
        510 => {
            let _ = free(&[l.v178]);
            return Some(511);
        }
        511 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 512 } else { 513 });
        }
        512 => {
            let _ = free(&[l.v8]);
            return Some(513);
        }
        513 => {
            return Some(if ((l.v175 as i64) != 0_i64) { 514 } else { 516 });
        }
        514 => {
            return Some(164);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x59ccc0 | size=10391B | source=crates/kr-app/src/cheat_js.rs:75
// attributed_module=kr_app::cheat_js | attr_crate=kr-app | attr_source=crates/kr-app/src/cheat_js.rs:75 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_59ccc0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut l = Locals59CCC0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        n: 0_u64,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u32,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_i128,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i32,
        v122: 0_u32,
        v123: 0_i16,
        v124: 0_i128,
        v125: 0.0_f64,
        v126: 0_i32,
        v127: 0_i32,
        v128: 0_i32,
        v129: 0_u8,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u32,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_u32,
        v146: 0_i64,
        v147: 0_i8,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i128,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_u64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i8,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i128,
        v192: 0_i8,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v198: 0_i64,
        v199: 0_i128,
        v20: 0_u64,
        v200: 0_u64,
        v201: 0_i8,
        v202: 0_i64,
        v203: 0_i8,
        v204: 0_i64,
        v205: 0_i8,
        v206: 0_i64,
        v207: 0_i8,
        v208: 0_i64,
        v209: 0_i8,
        v21: 0_i128,
        v210: 0_i64,
        v211: 0_i8,
        v212: 0_i64,
        v213: 0_i8,
        v214: 0_i64,
        v215: 0_i8,
        v216: 0_i64,
        v217: 0_i8,
        v218: 0_i64,
        v219: 0_i8,
        v22: 0_i64,
        v220: 0_i64,
        v222: 0_i8,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i8,
        v227: 0_i64,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i128,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: false,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u32,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u32,
        v56: false,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i128,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i8,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i8,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0.0_f64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u128,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_u32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_59ccc0_part0(&mut l, _pc),
            1 => sub_59ccc0_part1(&mut l, _pc),
            2 => sub_59ccc0_part2(&mut l, _pc),
            3 => sub_59ccc0_part3(&mut l, _pc),
            4 => sub_59ccc0_part4(&mut l, _pc),
            5 => sub_59ccc0_part5(&mut l, _pc),
            6 => sub_59ccc0_part6(&mut l, _pc),
            7 => sub_59ccc0_part7(&mut l, _pc),
            8 => sub_59ccc0_part8(&mut l, _pc),
            9 => sub_59ccc0_part9(&mut l, _pc),
            10 => sub_59ccc0_part10(&mut l, _pc),
            11 => sub_59ccc0_part11(&mut l, _pc),
            12 => sub_59ccc0_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x5a17b0 | size=984B | source=crates/kr-app/src/cheat_js.rs:281
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a17b0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut n: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut s2: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i8 = 0_i8;
    let mut v12: i128 = 0_i128;
    let mut v13: i32 = 0_i32;
    let mut v14: i128 = 0_i128;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i32 = 0_i32;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: u64 = 0_u64;
    let mut v29: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: u64 = 0_u64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i32 = 0_i32;
    let mut v39: f64 = 0.0_f64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: u64 = 0_u64;
    let mut v47: i64 = 0_i64;
    let mut v49: u64 = 0_u64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16fb580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d99e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d9a420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1db6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a1b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a1;
                v4 = a3;
                _pc = if ((a3.wrapping_add(2_i64)) == 0_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = (a1, 12_i64);
                let _ = ((a1.wrapping_add(8_i64)), 1_i64);
                let _ = ((a1.wrapping_add(16_i64)), 0_i64);
                _pc = 55;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v6 = a2;
                v7 = (a3.wrapping_add(1_i64));
                let _ = sub_1d9a420(&[v4]);
                v8 = v7;
                v9 = (v7.wrapping_add(1_i64));
                let _ = sub_1d9a420(&[v4]);
                let _ = ((v52.wrapping_add(0_i64)), v4);
                let _ = ((v52.wrapping_add(1_i64)), sub_1d99e50(&[v4, v8, v9]));
                let _ = ((v52.wrapping_add(2_i64)), v10);
                let _ = sub_16fb580(&[v47, v52]);
                let _ = sub_1db6470(&[v4]);
                v11 = (v47 as i8);
                _pc = if (v47 != 255_i64) { 4 } else { 6 };
            }
            4 => {
                v12 = ((v50 as i64) as i128);
                let _ = ((v3.wrapping_add(48_i64)), _mm_loadu_si128(&[(v51 as i64)]));
                let _ = ((v3.wrapping_add(32_i64)), (v12 as i64));
                v13 = ((((v47 as u64) >> 32) as i64) as i32);
                let _ = ((v3.wrapping_add(1_i64)), (v47.wrapping_add(1_i64)));
                let _ = ((v3.wrapping_add(4_i64)), (v13 as i64));
                v14 = (_mm_loadu_si128(&[ptr]) as i128);
                v15 = ((v49 as i64) as u64);
                let _ = (v3, (v11 as i64));
                let _ = ((v3.wrapping_add(8_i64)), (v14 as i64));
                let _ = ((v3.wrapping_add(24_i64)), (v15 as i64));
                let _ = sub_1db6470(&[v4]);
                _pc = 55;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v16 = (4294967295_i64 as u64);
                v40 = (ptr.wrapping_add(0_i64));
                s2 = (ptr.wrapping_add(1_i64));
                n = ((v49 as i64) as u64);
                let _ = sub_1db6470(&[v4]);
                _pc = if ((v6.wrapping_add(40_i64)) == 0_i64) { 7 } else { 13 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (v40 == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 54;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 52;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v41 = v4;
                v42 = v3;
                v17 = ((v6.wrapping_add(44_i64)) as i32);
                v18 = ((4_i64.wrapping_mul((v6.wrapping_add(40_i64)))) as u64);
                v19 = malloc(&[(v18 as i64)]);
                _pc = if (v19 == 0_i64) { 14 } else { 16 };
            }
            14 => {
                v39 = (sub_16c973(&[4_i64, (v18 as i64)]) as f64);
                return sub_5a1b90(&[(v39 as i64)]);
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v20 = v19;
                let _ = (v19, (v17 as i64));
                v47 = 1_i64;
                let _ = ((ptr.wrapping_add(0_i64)), v19);
                v21 = (v6.wrapping_add(24_i64));
                v46 = ((v6.wrapping_add(32_i64)) as u64);
                v45 = 1_i64;
                i = 1_i64;
                _pc = 17;
            }
            17 => {
                _pc = if (i != 0_i64) { 18 } else { 46 };
            }
            18 => {
                v23 = 0_i64;
                let _ = ((ptr.wrapping_add(1_i64)), i);
                v16 = ((v20.wrapping_add((v23.wrapping_sub(1_i64)))) as u64);
                _pc = if ((v46 as i64) <= (v16 as i64)) { 20 } else { 21 };
            }
            19 => {
                let _ = ((ptr.wrapping_add(1_i64)), i);
                _pc = 17;
            }
            20 => {
                let _ = sub_172658(&[(v20.wrapping_add((v23.wrapping_sub(1_i64)))), (v46 as i64), 0_i64]);
                _pc = 21;
            }
            21 => {
                v24 = ((168_i64.wrapping_mul((v16 as i64))).wrapping_add(v21));
                _pc = if ((v24.wrapping_add(128_i64)) != 0_i64) { 22 } else { 26 };
            }
            22 => {
                v25 = sub_10c1d00(&[(v24.wrapping_add(132_i64))]);
                _pc = if ((v26 == (n as i64)) && (bcmp(&[v25, s2, (n as i64)]) == 0_i64)) { 23 } else { 25 };
            }
            23 => {
                v4 = v41;
                _pc = 50;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v27 = ((v24.wrapping_add(32_i64)) as u64);
                v28 = ((v24.wrapping_add(40_i64)) as u64);
                _pc = if ((v28 as i64) > (v45.wrapping_sub(i))) { 27 } else { 28 };
            }
            27 => {
                let _ = sub_18ae00(&[v47, i, (v24.wrapping_add(40_i64)), 4_i64, 4_i64]);
                i = (ptr.wrapping_add(1_i64));
                v45 = v47;
                v20 = (ptr.wrapping_add(0_i64));
                _pc = 32;
            }
            28 => {
                _pc = if ((v28 as i64) == 0_i64) { 29 } else { 31 };
            }
            29 => {
                _pc = 17;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v29 = (((v27 as i64).wrapping_add((4_i64.wrapping_mul((v28 as i64))))) as u64);
                v30 = (4_i64.wrapping_mul((v28 as i64)));
                _pc = if ((v30.wrapping_sub(4_i64)) < 28_i64) { 33 } else { 35 };
            }
            33 => {
                _pc = 42;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v31 = (v20.wrapping_add(i));
                _pc = if ((v31 < (v29 as i64)) && ((v27 as i64) < (v31.wrapping_add(v30)))) { 36 } else { 38 };
            }
            36 => {
                _pc = 42;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v32 = ((((v30.wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) as u64);
                v29 = ((v29 as i64).wrapping_sub((4_i64.wrapping_mul(((v32 as i64) & 9223372036854775800_i64)))) as u64);
                v33 = (v20.wrapping_add((i.wrapping_add(4_i64))));
                i = (i as i64).wrapping_add(((v32 as i64) & 9223372036854775800_i64));
                v34 = ((v27 as i64).wrapping_add((v30.wrapping_sub(16_i64))));
                v35 = 0_i64;
                _pc = 39;
            }
            39 => {
                v36 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(v34.wrapping_add(((4_i64.wrapping_mul(v35)).wrapping_sub(16_i64))))]), 27_i64]) as i128);
                let _ = ((v33.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(v34.wrapping_add((4_i64.wrapping_mul(v35))))]), 27_i64]));
                let _ = (v33, (v36 as i64));
                v33 = (v33 as i64).wrapping_add(2_i64);
                v35 = (v35 as i64).wrapping_sub(8_i64);
                _pc = if ((((v32 as i64) & 9223372036854775800_i64).wrapping_neg()) != v35) { 39 } else { 40 };
            }
            40 => {
                _pc = if ((v32 as i64) != ((v32 as i64) & 9223372036854775800_i64)) { 41 } else { 45 };
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v37 = (((v29 as i64).wrapping_sub(4_i64)) as i32);
                v29 = ((v29 as i64).wrapping_sub(4_i64) as u64);
                let _ = ((v20.wrapping_add(0_i64)), (v37 as i64));
                _pc = if ((v29 as i64) != (v27 as i64)) { 43 } else { 44 };
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 17;
            }
            46 => {
                _pc = if (v47 == 0_i64) { 47 } else { 49 };
            }
            47 => {
                v3 = v42;
                v4 = v41;
                v16 = (4294967295_i64 as u64);
                _pc = 8;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v20 = (ptr.wrapping_add(0_i64));
                v4 = v41;
                v16 = (4294967295_i64 as u64);
                _pc = 50;
            }
            50 => {
                let _ = free(&[v20]);
                v3 = v42;
                _pc = if (v40 != 0_i64) { 51 } else { 53 };
            }
            51 => {
                _pc = 52;
            }
            52 => {
                let _ = free(&[s2]);
                _pc = 53;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                let _ = sub_1d9a420(&[v4]);
                let _ = ((v3.wrapping_add(8_i64)), v4);
                let _ = ((v3.wrapping_add(16_i64)), (v16 as i64));
                let _ = ((v3.wrapping_add(24_i64)), 0_i64);
                let _ = (v3, -1_i64);
                _pc = 55;
            }
            55 => {
                let _ = sub_1db6470(&[v4]);
                return v3;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x5a3b70 | source=crates/kr-app/src/cheat_js.rs:304 | blocks=114 | chunks=3
#[allow(dead_code)]
struct Locals5A3B70 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i8,
    a6: u32,
    a7: i8,
    ptr: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: i64,
    v27: i32,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: u64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i32,
    v46: bool,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: i64,
    v56: i128,
    v57: i64,
    v58: i64,
    v59: i128,
    v60: i64,
    v61: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
}

// split-helper 1/3 | addr=0x5a3b70 | source=crates/kr-app/src/cheat_js.rs:304 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a3b70_part0(l: &mut Locals5A3B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1150a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1151270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5a4150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a4240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ((l.v72.wrapping_add(0_i64)), l.a3);
            let _ = ((l.v72.wrapping_add(1_i64)), l.a4);
            let _ = ((l.v72.wrapping_add(2_i64)), l.a3);
            let _ = ((l.v72.wrapping_add(3_i64)), l.a4);
            let _ = ((l.v72.wrapping_add(4_i64)), 0_i64);
            let _ = sub_1150a60(&[l.v61, l.v72, 0_i64, l.a4, 0_i64]);
            let _ = sub_1151270(&[(l.v59 as i64), l.ptr, l.v63]);
            l.v11 = (l.v59 as i64);
            return Some(if ((l.v59 as i64) == -1_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, -1_i64);
            let _ = sub_5a4150(&[l.v61]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v58 = ((l.v59 as i64).wrapping_add(1_i64));
            l.v64 = l.v60;
            let _ = sub_5a4150(&[l.v61]);
            let _ = ((l.v59 as i64), 0_i64);
            let _ = (((l.v59 as i64).wrapping_add(1_i64)), 4_i64);
            l.v60 = 0_i64;
            return Some(if (((l.a5 as i64) & 1_i64) == 0_i64) { 4 } else { 17 });
        }
        4 => {
            l.v26 = (l.a2.wrapping_add(24_i64));
            return Some(if ((l.a2.wrapping_add(24_i64)) != 0_i64) { 5 } else { 11 });
        }
        5 => {
            l.v66 = l.a1;
            l.v67 = l.v11;
            l.v27 = ((l.a2.wrapping_add(28_i64)) as i32);
            l.v18 = ((4_i64.wrapping_mul(l.v26)) as u64);
            l.v28 = malloc(&[(l.v18 as i64)]);
            return Some(if (l.v28 != 0_i64) { 6 } else { 8 });
        }
        6 => {
            l.v20 = l.v28;
            let _ = (l.v28, (l.v27 as i64));
            l.v68 = (l.a2.wrapping_add(8_i64));
            l.v15 = l.a2;
            l.v65 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v23 = 1_i64;
            l.v22 = 1_i64;
            return Some(50);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_16c973(&[4_i64, (l.v18 as i64)]);
            let _ = sub_5a4150(&[l.v57]);
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = ((l.a1.wrapping_add(2_i64)), l.v60);
            let _ = (l.a1, (l.v59 as i64));
            l.v48 = l.v58;
            l.v49 = l.v64;
            return Some(if (l.v64 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(111);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(98);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v65 = ((l.a2.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v65 as i64) <= (l.a6 as i64)) { 18 } else { 37 });
        }
        18 => {
            let _ = (l.a1, -1_i64);
            l.v51 = l.v64;
            l.v48 = l.v58;
            return Some(if (l.v64 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(111);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v52 = l.v58;
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 36 });
        }
        23 => {
            let _ = sub_5a4240(&[(l.v52.wrapping_add(4_i64))]);
            return Some(if ((l.v52.wrapping_add(40_i64)) >= 3_i64) { 24 } else { 28 });
        }
        24 => {
            let _ = free(&[(l.v52.wrapping_add(38_i64))]);
            return Some(if (l.v52 >= 7_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = free(&[(l.v52.wrapping_add(1_i64))]);
            return Some(27);
        }
        27 => {
            return Some(32);
        }
        28 => {
            return Some(if (l.v52 >= 7_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(26);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v52 = (l.v52 as i64).wrapping_add(42_i64);
            return Some(if (((l.v51.wrapping_neg()).wrapping_neg()) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(111);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(22);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v12 = (l.a2.wrapping_add(8_i64));
            l.v13 = (168_i64.wrapping_mul((l.a6 as i64)));
            l.v14 = (l.v12.wrapping_add((l.v13.wrapping_add(40_i64))));
            return Some(if (l.v14 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(12);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x5a3b70 | source=crates/kr-app/src/cheat_js.rs:304 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a3b70_part1(l: &mut Locals5A3B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v15 = l.a2;
            l.v66 = l.a1;
            l.v67 = l.v11;
            l.v16 = ((l.v12.wrapping_add((l.v13.wrapping_add(32_i64)))) as u64);
            l.v17 = l.v14;
            l.v18 = ((4_i64.wrapping_mul(l.v14)) as u64);
            l.v19 = malloc(&[(4_i64.wrapping_mul(l.v14))]);
            return Some(if (l.v19 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(9);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v20 = l.v19;
            l.v21 = (((l.v16 as i64).wrapping_add((l.v18 as i64))) as u64);
            l.v68 = l.v12;
            return Some(if ((((l.v18 as i64).wrapping_sub(4_i64)) >= 28_i64) && (((l.v16 as i64) >= (l.v20.wrapping_add(({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v18 as i64).wrapping_div(_d) } })))) || (l.v20 >= (l.v21 as i64)))) { 44 } else { 52 });
        }
        44 => {
            l.v53 = (((((l.v18 as i64).wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) as u64);
            l.v22 = ((l.v53 as i64) & 9223372036854775800_i64);
            l.v21 = ((l.v21 as i64).wrapping_sub((4_i64.wrapping_mul(((l.v53 as i64) & 9223372036854775800_i64)))) as u64);
            l.v54 = ((l.v18 as i64).wrapping_add(((l.v16 as i64).wrapping_sub(16_i64))));
            l.v55 = 0_i64;
            return Some(45);
        }
        45 => {
            l.v56 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v54.wrapping_sub(1_i64))]), 27_i64]) as i128);
            let _ = ((l.v20.wrapping_add(l.v55)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[l.v54]), 27_i64]));
            let _ = ((l.v20.wrapping_add((l.v55.wrapping_add(4_i64)))), (l.v56 as i64));
            l.v55 = (l.v55 as i64).wrapping_add(8_i64);
            l.v54 = (l.v54 as i64).wrapping_sub(2_i64);
            return Some(if (l.v22 != l.v55) { 45 } else { 46 });
        }
        46 => {
            l.v23 = l.v17;
            return Some(if ((l.v53 as i64) != l.v22) { 47 } else { 49 });
        }
        47 => {
            return Some(53);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v24 = l.v58;
            return Some(56);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v22 = 0_i64;
            l.v23 = l.v17;
            return Some(53);
        }
        53 => {
            l.v24 = l.v58;
            return Some(54);
        }
        54 => {
            l.v25 = (((l.v21 as i64).wrapping_sub(4_i64)) as i32);
            l.v21 = ((l.v21 as i64).wrapping_sub(4_i64) as u64);
            let _ = ((l.v20.wrapping_add(0_i64)), (l.v25 as i64));
            return Some(if ((l.v21 as i64) != (l.v16 as i64)) { 54 } else { 55 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v69 = l.v23;
            l.v61 = l.v23;
            l.ptr = l.v20;
            l.v71 = (l.v24.wrapping_sub(42_i64));
            l.v70 = (336_i64.wrapping_mul(l.v64));
            return Some(57);
        }
        57 => {
            l.v29 = 0_i64;
            l.v63 = l.v22;
            l.v30 = ((l.v20.wrapping_add((l.v29.wrapping_sub(1_i64)))) as u64);
            l.v31 = l.v70;
            l.v32 = l.v71;
            return Some(58);
        }
        58 => {
            return Some(if (l.v31 == 0_i64) { 59 } else { 87 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if ((l.v65 as i64) <= (l.v30 as i64)) { 61 } else { 62 });
        }
        61 => {
            let _ = sub_172658(&[(l.v30 as i64), (l.v65 as i64), 0_i64]);
            return Some(62);
        }
        62 => {
            l.v34 = ((l.v68.wrapping_add(((168_i64.wrapping_mul((l.v30 as i64))).wrapping_add(32_i64)))) as u64);
            l.v35 = ((l.v68.wrapping_add(((168_i64.wrapping_mul((l.v30 as i64))).wrapping_add(40_i64)))) as u64);
            l.v36 = l.v69;
            return Some(if ((l.v35 as i64) > (l.v69.wrapping_sub(l.v22))) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_18ae00(&[l.v61, l.v22, (l.v35 as i64), 4_i64, 4_i64]);
            l.v22 = l.v63;
            l.v36 = l.v61;
            l.v20 = l.ptr;
            return Some(68);
        }
        64 => {
            return Some(if ((l.v35 as i64) == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(82);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v37 = (((l.v34 as i64).wrapping_add((4_i64.wrapping_mul((l.v35 as i64))))) as u64);
            l.v38 = (4_i64.wrapping_mul((l.v35 as i64)));
            return Some(if ((l.v38.wrapping_sub(4_i64)) < 28_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(78);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v39 = (l.v20.wrapping_add(l.v22));
            return Some(if ((l.v39 < (l.v37 as i64)) && ((l.v34 as i64) < (l.v39.wrapping_add(l.v38)))) { 72 } else { 74 });
        }
        72 => {
            return Some(78);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v40 = ((((l.v38.wrapping_sub(4_i64)).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) as u64);
            l.v37 = ((l.v37 as i64).wrapping_sub((4_i64.wrapping_mul(((l.v40 as i64) & 9223372036854775800_i64)))) as u64);
            l.v41 = (l.v20.wrapping_add((l.v22.wrapping_add(4_i64))));
            l.v22 = (l.v22 as i64).wrapping_add(((l.v40 as i64) & 9223372036854775800_i64));
            l.v42 = ((l.v34 as i64).wrapping_add((l.v38.wrapping_sub(16_i64))));
            l.v43 = 0_i64;
            return Some(75);
        }
        75 => {
            l.v44 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v42.wrapping_add(((4_i64.wrapping_mul(l.v43)).wrapping_sub(16_i64))))]), 27_i64]) as i128);
            let _ = ((l.v41.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v42.wrapping_add((4_i64.wrapping_mul(l.v43))))]), 27_i64]));
            let _ = (l.v41, (l.v44 as i64));
            l.v41 = (l.v41 as i64).wrapping_add(2_i64);
            l.v43 = (l.v43 as i64).wrapping_sub(8_i64);
            return Some(if ((((l.v40 as i64) & 9223372036854775800_i64).wrapping_neg()) != l.v43) { 75 } else { 76 });
        }
        76 => {
            return Some(if ((l.v40 as i64) != ((l.v40 as i64) & 9223372036854775800_i64)) { 77 } else { 81 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v45 = (((l.v37 as i64).wrapping_sub(4_i64)) as i32);
            l.v37 = ((l.v37 as i64).wrapping_sub(4_i64) as u64);
            let _ = ((l.v20.wrapping_add(0_i64)), (l.v45 as i64));
            return Some(if ((l.v37 as i64) != (l.v34 as i64)) { 79 } else { 80 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x5a3b70 | source=crates/kr-app/src/cheat_js.rs:304 | blocks=80..114
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a3b70_part2(l: &mut Locals5A3B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a4240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v69 = l.v36;
            l.v63 = l.v22;
            return Some(if (l.v22 == 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(94);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(57);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.v72.wrapping_add(0_i64)), 0_i64);
            l.v32 = (l.v32 as i64).wrapping_add(336_i64);
            l.v31 = (l.v31 as i64).wrapping_sub(336_i64);
            return Some(if (sub_5a48c0(&[l.v15, l.v32, 0_i64, (l.v30 as i64), l.v72]) == 0_i64) { 58 } else { 88 });
        }
        88 => {
            l.v33 = l.v60;
            return Some(if (l.v60 == (l.v59 as i64)) { 89 } else { 90 });
        }
        89 => {
            let _ = sub_178920(&[(l.v59 as i64)]);
            return Some(90);
        }
        90 => {
            let _ = ((((l.v59 as i64).wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v33)))), (l.v30 as i64));
            l.v60 = (l.v33.wrapping_add(1_i64));
            return Some(if ((l.a7 as i64) != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(60);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v46 = ((if (l.v61 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v47 = l.v66;
            let _ = ((l.v66.wrapping_add(2_i64)), l.v60);
            let _ = (l.v47, (l.v59 as i64));
            l.v48 = l.v58;
            l.v11 = l.v67;
            return Some(if (!((l.v46 as i64) != 0_i64)) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[l.ptr]);
            return Some(96);
        }
        96 => {
            l.v49 = l.v64;
            return Some(if (l.v64 != 0_i64) { 97 } else { 110 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v50 = l.v48;
            return Some(99);
        }
        99 => {
            let _ = sub_5a4240(&[(l.v50.wrapping_add(4_i64))]);
            return Some(if ((l.v50.wrapping_add(40_i64)) >= 3_i64) { 100 } else { 104 });
        }
        100 => {
            let _ = free(&[(l.v50.wrapping_add(38_i64))]);
            return Some(if (l.v50 >= 7_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = free(&[(l.v50.wrapping_add(1_i64))]);
            return Some(103);
        }
        103 => {
            return Some(108);
        }
        104 => {
            return Some(if (l.v50 >= 7_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(102);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v50 = (l.v50 as i64).wrapping_add(42_i64);
            l.v49 = (l.v49 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v49 != 0_i64) { 99 } else { 109 });
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if (l.v11 != 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = free(&[l.v48]);
            return Some(113);
        }
        113 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5a3b70 | size=1504B | source=crates/kr-app/src/cheat_js.rs:304
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a3b70(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i8, mut a6: u32, mut a7: i8) {
    let mut l = Locals5A3B70 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        ptr: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i32,
        v46: false,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i128,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5a3b70_part0(&mut l, _pc),
            1 => sub_5a3b70_part1(&mut l, _pc),
            2 => sub_5a3b70_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=456 | chunks=12
#[allow(dead_code)]
struct Locals5A48C0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: u32,
    a5: i64,
    i: i64,
    ptr: i64,
    result: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: u64,
    v104: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i64,
    v111: u32,
    v12: u64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: bool,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i8,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i32,
    v42: i32,
    v43: i32,
    v44: i32,
    v45: i64,
    v46: i32,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: bool,
    v52: i64,
    v53: u64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: u64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i8,
    v70: i32,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i32,
    v76: i32,
    v77: i32,
    v78: i32,
    v79: i64,
    v8: i64,
    v81: i32,
    v82: i32,
    v83: i32,
    v84: u64,
    v85: u64,
    v86: u64,
    v87: i64,
    v88: i64,
    v89: i32,
    v90: u64,
    v91: i64,
    v92: u64,
    v94: u64,
    v95: u64,
    v96: i64,
    v97: i8,
    v98: i8,
    v99: i64,
    _ret: i64,
}

// split-helper 1/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part0(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v7 = (l.a5 as i8);
            l.v8 = (l.a5.wrapping_add(1_i64));
            return Some(if ((l.a5 & (if ((l.a3 as i64) == l.v8) { 1_i64 } else { 0_i64 })) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v5 = (((((l.v5 as i64) >> 8) << 8) | (((if ((l.a4 as i64) == (l.a5.wrapping_add(4_i64))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l._ret = l.v5;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v10 = ((l.a2.wrapping_add(4_i64)) as u64);
            l.v5 = (l.v10 as i64);
            return Some(if ((l.v10 as i64) >= 4_i64) { 4 } else { 5 });
        }
        4 => {
            l.v5 = (l.a2.wrapping_add(6_i64));
            return Some(5);
        }
        5 => {
            return Some(if ((l.a3 as i64) >= l.v5) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_172658(&[(l.a3 as i64), l.v5, 0_i64]);
            return Some(7);
        }
        7 => {
            return Some(if ((l.v10 as i64) < 4_i64) { 8 } else { 12 });
        }
        8 => {
            l.v11 = (l.a2.wrapping_add(((11_i64.wrapping_mul((l.a3 as i64))).wrapping_add(5_i64))));
            return Some(if ((l.v11.wrapping_add(48_i64)) != 1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(24);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(16);
        }
        12 => {
            l.v11 = ((l.a2.wrapping_add(5_i64)).wrapping_add((88_i64.wrapping_mul((l.a3 as i64)))));
            return Some(if ((l.v11.wrapping_add(48_i64)) != 1_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(24);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v12 = ((l.a3 as i64) as u64);
            l.v13 = l.a2;
            l.v14 = ((l.a1.wrapping_add(16_i64)) as u64);
            l.v15 = ((l.a4 as i64) as u64);
            return Some(if ((l.v14 as i64) <= (l.a4 as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = sub_172658(&[(l.v15 as i64), (l.v14 as i64), 0_i64]);
            return Some(19);
        }
        19 => {
            l.a2 = l.v13;
            l.a3 = ((l.v12 as i64) as u64);
            return Some(if (((l.a1.wrapping_add(8_i64)).wrapping_add(((168_i64.wrapping_mul((l.a4 as i64))).wrapping_add(152_i64)))) != (l.v11.wrapping_add(52_i64))) { 20 } else { 23 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l._ret = l.v5;
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v109 = (l.v5 as u64);
            l.v103 = ((l.a3 as i64) as u64);
            l.v98 = ((l.v7 as i64) as i8);
            l.v104 = l.v8;
            l.v99 = l.a1;
            l.v102 = l.a2;
            l.v101 = l.a5;
            return Some(if ((l.v11.wrapping_add(56_i64)) == 1_i64) { 25 } else { 31 });
        }
        25 => {
            l.v16 = ((l.a1.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v16 as i64) <= (l.a4 as i64)) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_172658(&[(l.a4 as i64), (l.v16 as i64), 0_i64]);
            return Some(27);
        }
        27 => {
            l.v17 = (l.a1.wrapping_add(8_i64));
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.v17.wrapping_add(((168_i64.wrapping_mul((l.a4 as i64))).wrapping_add(128_i64)))) != 1_i64) || ((l.v17.wrapping_add(((168_i64.wrapping_mul((l.a4 as i64))).wrapping_add(132_i64)))) != (l.v11.wrapping_add(60_i64)))) { 28 } else { 30 });
        }
        28 => {
            l._ret = l.v5;
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v18 = ((l.v11.wrapping_add(80_i64)) as u64);
            return Some(if ((l.v18 as i64) < 5_i64) { 32 } else { 46 });
        }
        32 => {
            l.v19 = (l.v11.wrapping_add(64_i64));
            l.v20 = l.a1;
            return Some(if ((l.v18 as i64) != 0_i64) { 33 } else { 45 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v21 = ((l.a4 as i64) as u64);
            l.v22 = ((l.v20.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v22 as i64) <= (l.a4 as i64)) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_172658(&[(l.a4 as i64), (l.v22 as i64), 0_i64]);
            return Some(36);
        }
        36 => {
            l.v23 = (l.v19.wrapping_add((l.v18 as i64)));
            l.v24 = (l.v20.wrapping_add(8_i64));
            return Some(37);
        }
        37 => {
            l.a5 = 0_i64;
            return Some(38);
        }
        38 => {
            return Some(if ((4_i64.wrapping_mul((l.v24.wrapping_add(((168_i64.wrapping_mul((l.a4 as i64))).wrapping_add(64_i64)))))) == l.a5) { 39 } else { 41 });
        }
        39 => {
            return Some(21);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part1(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1152bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v25 = ((if ((l.a5.wrapping_add((l.v24.wrapping_add(((168_i64.wrapping_mul((l.a4 as i64))).wrapping_add(56_i64)))))) == l.v19) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a5 = (l.a5 as i64).wrapping_add(4_i64);
            return Some(if (!((l.v25 as i64) != 0_i64)) { 38 } else { 42 });
        }
        42 => {
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v19 != l.v23) { 37 } else { 43 });
        }
        43 => {
            return Some(51);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(50);
        }
        46 => {
            l.v19 = (l.v11.wrapping_add(64_i64));
            l.v18 = ((l.v11.wrapping_add(72_i64)) as u64);
            l.v20 = l.a1;
            return Some(if ((l.v18 as i64) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(34);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v24 = (l.v20.wrapping_add(8_i64));
            l.v22 = ((l.v20.wrapping_add(16_i64)) as u64);
            l.v21 = ((l.a4 as i64) as u64);
            return Some(51);
        }
        51 => {
            l.v26 = (l.v11.wrapping_add(16_i64));
            l.v96 = (l.v24.wrapping_add((168_i64.wrapping_mul((l.v21 as i64)))));
            l.v95 = ((l.v22 as i64) as u64);
            l.v94 = ((l.v21 as i64) as u64);
            return Some(if ((l.v22 as i64) <= (l.v21 as i64)) { 52 } else { 55 });
        }
        52 => {
            return Some(if (l.v26 != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_172658(&[(l.v21 as i64), (l.v22 as i64), 0_i64]);
            return Some(54);
        }
        54 => {
            return Some(67);
        }
        55 => {
            l.v27 = (l.v11.wrapping_add(8_i64));
            l.v28 = (l.v27.wrapping_add((40_i64.wrapping_mul(l.v26))));
            return Some(56);
        }
        56 => {
            return Some(if (l.v27 != l.v28) { 57 } else { 66 });
        }
        57 => {
            l.v29 = (l.v27.wrapping_add(40_i64));
            l.v30 = ((l.v96.wrapping_add(80_i64)).wrapping_sub(32_i64));
            l.v31 = (32_i64.wrapping_mul((l.v96.wrapping_add(88_i64))));
            return Some(58);
        }
        58 => {
            return Some(if (l.v31 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(21);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v32 = (l.v30.wrapping_add(32_i64));
            l.v31 = (l.v31 as i64).wrapping_sub(32_i64);
            l.v25 = ((if ((l.v30.wrapping_add(32_i64)) == (l.v27.wrapping_add(32_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v30 = (l.v30 as i64).wrapping_add(32_i64);
            return Some(if (!((l.v25 as i64) != 0_i64)) { 58 } else { 62 });
        }
        62 => {
            l.v33 = (sub_1152bc0(&[l.v27, (l.v27.wrapping_add(36_i64)), (l.v32.wrapping_add(16_i64)), (l.v32.wrapping_add(24_i64)), l.a5]) as i8);
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v27 = l.v29;
            return Some(if ((l.v33 as i64) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            l._ret = l.v5;
            return None;
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(56);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if ((l.v11.wrapping_add(40_i64)) == 0_i64) { 68 } else { 154 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v84 = (((l.v103 as i64).wrapping_add(1_i64)) as u64);
            l.v5 = (((((l.v5 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (((l.v103 as i64).wrapping_add(1_i64)) < (l.v109 as i64)) { 70 } else { 152 });
        }
        70 => {
            l.v85 = ((l.v102.wrapping_add(40_i64)) as u64);
            l.v86 = ((l.v85 as i64) as u64);
            return Some(if ((l.v85 as i64) >= 3_i64) { 71 } else { 72 });
        }
        71 => {
            l.v86 = ((l.v102.wrapping_add(39_i64)) as u64);
            return Some(72);
        }
        72 => {
            return Some(if ((l.v103 as i64) >= (l.v86 as i64)) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_172658(&[(l.v103 as i64), (l.v86 as i64), 0_i64]);
            return Some(74);
        }
        74 => {
            l.v87 = l.v102;
            return Some(if ((l.v85 as i64) < 3_i64) { 75 } else { 76 });
        }
        75 => {
            l.v88 = (l.v102.wrapping_add(38_i64));
            return Some(77);
        }
        76 => {
            l.v88 = (l.v102.wrapping_add(38_i64));
            return Some(77);
        }
        77 => {
            return Some(match (l.v88.wrapping_add((l.v103 as i64))) {
                0_i64 => 79, /* unrecovered variant at 0x5a48c0 */
                1_i64 => 121, /* unrecovered variant at 0x5a48c0 */
                2_i64 => 128, /* unrecovered variant at 0x5a48c0 */
                3_i64 => 136, /* unrecovered variant at 0x5a48c0 */
                _ => 151, /* unrecovered default arm at 0x5a48c0 */
            });
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part2(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5a48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v98 as i64) != 0_i64) { 82 } else { 108 });
        }
        82 => {
            return Some(if ((l.v84 as i64) == l.v104) { 83 } else { 96 });
        }
        83 => {
            l.v89 = ((l.v101.wrapping_add(4_i64)) as i32);
            l.v90 = ((l.v94 as i64) as u64);
            return Some(84);
        }
        84 => {
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(120_i64)))) == 1_i64) { 85 } else { 95 });
        }
        85 => {
            l.v90 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(124_i64)))) as u64);
            let _ = qmemcpy(&[l.ptr, l.v101, 24_i64]);
            return Some(if (sub_5a48c0(&[l.v99, l.v87, l.v104, (l.v90 as i64), l.ptr]) != 0_i64) { 86 } else { 88 });
        }
        86 => {
            l._ret = l.v5;
            return None;
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if ((l.v90 as i64) == (l.v89 as i64)) { 89 } else { 91 });
        }
        89 => {
            return Some(95);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v87 = l.v102;
            return Some(if ((l.v95 as i64) <= (l.v90 as i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(118);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(84);
        }
        95 => {
            return Some(106);
        }
        96 => {
            l.v90 = ((l.v94 as i64) as u64);
            return Some(97);
        }
        97 => {
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(120_i64)))) == 1_i64) { 98 } else { 105 });
        }
        98 => {
            l.v90 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(124_i64)))) as u64);
            let _ = qmemcpy(&[l.ptr, l.v101, 24_i64]);
            return Some(if (sub_5a48c0(&[l.v99, l.v87, (l.v84 as i64), (l.v90 as i64), l.ptr]) != 0_i64) { 99 } else { 101 });
        }
        99 => {
            l._ret = l.v5;
            return None;
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v87 = l.v102;
            return Some(if ((l.v95 as i64) <= (l.v90 as i64)) { 102 } else { 104 });
        }
        102 => {
            return Some(118);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(97);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(21);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v90 = ((l.v94 as i64) as u64);
            return Some(109);
        }
        109 => {
            return Some(if true { 110 } else { 120 });
        }
        110 => {
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(120_i64)))) != 1_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(21);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v90 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v90 as i64))).wrapping_add(124_i64)))) as u64);
            let _ = qmemcpy(&[l.ptr, l.v101, 24_i64]);
            return Some(if (sub_5a48c0(&[l.v99, l.v87, (l.v84 as i64), (l.v90 as i64), l.ptr]) != 0_i64) { 114 } else { 116 });
        }
        114 => {
            l._ret = l.result;
            return None;
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v87 = l.v102;
            return Some(if ((l.v95 as i64) <= (l.v90 as i64)) { 117 } else { 119 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = sub_172658(&[(l.v90 as i64), (l.v95 as i64), 0_i64]);
            return Some(119);
        }
        119 => {
            return Some(109);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part3(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5a48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(123);
        }
        123 => {
            return Some(if ((l.v96.wrapping_add(120_i64)) == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(21);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v91 = (l.v96.wrapping_add(124_i64));
            return Some(134);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(130);
        }
        130 => {
            return Some(if ((l.v96.wrapping_add(136_i64)) == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(21);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v91 = (l.v96.wrapping_add(140_i64));
            return Some(134);
        }
        134 => {
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((sub_5a48c0(&[l.v99, l.v102, ((l.v103 as i64).wrapping_add(1_i64)), l.v91, l.v101]) as u32) as i64)));
            l._ret = l.v5;
            return None;
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(138);
        }
        138 => {
            l.v92 = ((l.v94 as i64) as u64);
            return Some(139);
        }
        139 => {
            return Some(if (2_i64 != 0_i64) { 140 } else { 150 });
        }
        140 => {
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v92 as i64))).wrapping_add(136_i64)))) != 1_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(21);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v92 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v92 as i64))).wrapping_add(140_i64)))) as u64);
            let _ = qmemcpy(&[l.ptr, l.v101, 24_i64]);
            return Some(if (sub_5a48c0(&[l.v99, l.v87, (l.v84 as i64), (l.v92 as i64), l.ptr]) == 0_i64) { 144 } else { 148 });
        }
        144 => {
            l.v87 = l.v102;
            return Some(if ((l.v95 as i64) <= (l.v92 as i64)) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_172658(&[(l.v92 as i64), (l.v95 as i64), 0_i64]);
            return Some(146);
        }
        146 => {
            return Some(139);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l._ret = l.v5;
            return None;
        }
        149 => {
            return Some(139);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l._ret = l.v5;
            return None;
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v34 = (l.v11.wrapping_add(32_i64));
            l.v108 = (l.v34.wrapping_add((32_i64.wrapping_mul((l.v11.wrapping_add(40_i64))))));
            l.v97 = (((l.v99.wrapping_add(24_i64)) & (if ((l.a4 as i64) == (l.v99.wrapping_add(28_i64))) { 1_i64 } else { 0_i64 })) as i8);
            return Some(155);
        }
        155 => {
            l.v100 = l.v34;
            return Some(match l.v34 {
                0_i64 => 157, /* unrecovered variant at 0x5a48c0 */
                1_i64 => 165, /* unrecovered variant at 0x5a48c0 */
                2_i64 => 173, /* unrecovered variant at 0x5a48c0 */
                3_i64 => 180, /* unrecovered variant at 0x5a48c0 */
                4_i64 => 187, /* unrecovered variant at 0x5a48c0 */
                5_i64 => 195, /* unrecovered variant at 0x5a48c0 */
                6_i64 => 210, /* unrecovered variant at 0x5a48c0 */
                7_i64 => 236, /* unrecovered variant at 0x5a48c0 */
                8_i64 => 252, /* unrecovered variant at 0x5a48c0 */
                9_i64 => 269, /* unrecovered variant at 0x5a48c0 */
                10_i64 => 294, /* unrecovered variant at 0x5a48c0 */
                11_i64 => 309, /* unrecovered variant at 0x5a48c0 */
                12_i64 => 334, /* unrecovered variant at 0x5a48c0 */
                13_i64 => 343, /* unrecovered variant at 0x5a48c0 */
                14_i64 => 351, /* unrecovered variant at 0x5a48c0 */
                15_i64 => 362, /* unrecovered variant at 0x5a48c0 */
                16_i64 => 382, /* unrecovered variant at 0x5a48c0 */
                17_i64 => 387, /* unrecovered variant at 0x5a48c0 */
                18_i64 => 389, /* unrecovered variant at 0x5a48c0 */
                _ => 391, /* unrecovered default arm at 0x5a48c0 */
            });
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 158 } else { 160 });
        }
        158 => {
            return Some(167);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part4(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            return Some(if (((l.v34.wrapping_add(4_i64)) & (l.v96.wrapping_add(156_i64))) == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(21);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(400);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 166 } else { 168 });
        }
        166 => {
            return Some(167);
        }
        167 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(168);
        }
        168 => {
            return Some(if (((l.v34.wrapping_add(4_i64)) & (l.v96.wrapping_add(156_i64))) != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(21);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(400);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 174 } else { 175 });
        }
        174 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(175);
        }
        175 => {
            return Some(if ((l.v96.wrapping_add(136_i64)) != 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(21);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(400);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 181 } else { 182 });
        }
        181 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(182);
        }
        182 => {
            return Some(if ((l.v96.wrapping_add(144_i64)) != 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(21);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(400);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 188 } else { 190 });
        }
        188 => {
            return Some(202);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(if (((l.v96.wrapping_add(136_i64)) != 0_i64) || ((l.v96.wrapping_add(144_i64)) != 0_i64)) { 191 } else { 193 });
        }
        191 => {
            return Some(21);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(400);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 196 } else { 198 });
        }
        196 => {
            return Some(18);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v41 = ((l.v34.wrapping_add(4_i64)) as i32);
            l.v75 = ((l.v100.wrapping_add(8_i64)) as i32);
            l.v76 = (1_i64 as i32);
            return Some(if ((l.v96.wrapping_add(136_i64)) == 1_i64) { 199 } else { 205 });
        }
        199 => {
            l.v76 = (1_i64 as i32);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part5(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(140_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 201 } else { 203 });
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = sub_172658(&[(l.v15 as i64), (l.v14 as i64), 0_i64]);
            return Some(203);
        }
        203 => {
            l.v76 = (l.v76 as i64).wrapping_add(1_i64) as i32;
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(136_i64)))) != 0_i64) { 200 } else { 204 });
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if ((l.v41 as i64) == 0_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(230);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(221);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 211 } else { 213 });
        }
        211 => {
            return Some(18);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v41 = ((l.v34.wrapping_add(4_i64)) as i32);
            l.v75 = ((l.v100.wrapping_add(8_i64)) as i32);
            l.v76 = (1_i64 as i32);
            return Some(if ((l.v96.wrapping_add(144_i64)) == 1_i64) { 214 } else { 219 });
        }
        214 => {
            l.v76 = (1_i64 as i32);
            return Some(215);
        }
        215 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(148_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 216 } else { 217 });
        }
        216 => {
            let _ = sub_172658(&[(l.v15 as i64), (l.v95 as i64), 0_i64]);
            return Some(217);
        }
        217 => {
            l.v76 = (l.v76 as i64).wrapping_add(1_i64) as i32;
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(144_i64)))) != 0_i64) { 215 } else { 218 });
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if ((l.v41 as i64) != 0_i64) { 220 } else { 229 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v44 = (((l.v76 as i64).wrapping_sub((l.v75 as i64))) as i32);
            l.v45 = (!(l.v41 as i64));
            l.v14 = ((l.v45 | ((l.v44 as i64).wrapping_add(2147483648_i64))) as u64);
            return Some(if ((l.v45 | ((l.v44 as i64).wrapping_add(2147483648_i64))) == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(330);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v78 = (({ let _d = (l.v41 as i64); if _d == 0 { 0_i64 } else { (l.v44 as i64).wrapping_rem(_d) } }) as i32);
            l.v77 = (({ let _d = (l.v41 as i64); if _d == 0 { 0_i64 } else { (l.v44 as i64).wrapping_div(_d) } }) as i32);
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.v78 as i64) != 0_i64) || ((l.v77 as i64) < 0_i64)) { 226 } else { 228 });
        }
        226 => {
            l._ret = l.v5;
            return None;
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(234);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(if ((l.v76 as i64) != (l.v75 as i64)) { 231 } else { 233 });
        }
        231 => {
            return Some(21);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(400);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 237 } else { 239 });
        }
        237 => {
            return Some(254);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if ((l.v96.wrapping_add(136_i64)) != 1_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part6(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        240 => {
            return Some(400);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v46 = (1_i64 as i32);
            l.v15 = ((l.v94 as i64) as u64);
            l.v14 = ((l.v95 as i64) as u64);
            return Some(243);
        }
        243 => {
            return Some(if true { 244 } else { 251 });
        }
        244 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(140_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 245 } else { 247 });
        }
        245 => {
            return Some(18);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v46 = ((l.v46 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v96.wrapping_add(152_i64))) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(136_i64)))) == 0_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(264);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(243);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 253 } else { 255 });
        }
        253 => {
            return Some(254);
        }
        254 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(255);
        }
        255 => {
            return Some(if ((l.v96.wrapping_add(144_i64)) != 1_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(400);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v46 = (1_i64 as i32);
            l.v15 = ((l.v94 as i64) as u64);
            l.v14 = ((l.v95 as i64) as u64);
            return Some(259);
        }
        259 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(148_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 260 } else { 262 });
        }
        260 => {
            return Some(18);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v46 = ((l.v46 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v96.wrapping_add(152_i64))) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(144_i64)))) != 0_i64) { 259 } else { 263 });
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(if ((l.v46 as i64) != 1_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(21);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(400);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 270 } else { 272 });
        }
        270 => {
            return Some(18);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v81 = ((l.v96.wrapping_add(152_i64)) as i32);
            return Some(if ((l.v96.wrapping_add(136_i64)) == 1_i64) { 273 } else { 282 });
        }
        273 => {
            l.v82 = (1_i64 as i32);
            return Some(274);
        }
        274 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(140_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 275 } else { 277 });
        }
        275 => {
            return Some(18);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v82 = ((l.v82 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v81 as i64)) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(136_i64)))) != 0_i64) { 274 } else { 278 });
        }
        278 => {
            return Some(if ((l.v82 as i64) != 1_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(21);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part7(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if ((l.v96.wrapping_add(144_i64)) == 1_i64) { 283 } else { 292 });
        }
        283 => {
            l.v83 = (1_i64 as i32);
            l.v15 = ((l.v94 as i64) as u64);
            l.v14 = ((l.v95 as i64) as u64);
            return Some(284);
        }
        284 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(148_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 285 } else { 287 });
        }
        285 => {
            return Some(18);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v83 = ((l.v83 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v81 as i64)) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(144_i64)))) != 0_i64) { 284 } else { 288 });
        }
        288 => {
            return Some(if ((l.v83 as i64) != 1_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(21);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(400);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 295 } else { 297 });
        }
        295 => {
            return Some(18);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v41 = ((l.v34.wrapping_add(4_i64)) as i32);
            l.v42 = ((l.v100.wrapping_add(8_i64)) as i32);
            l.v43 = (1_i64 as i32);
            return Some(if ((l.v96.wrapping_add(136_i64)) == 1_i64) { 298 } else { 304 });
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(140_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 300 } else { 302 });
        }
        300 => {
            return Some(18);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v43 = ((l.v43 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v96.wrapping_add(152_i64))) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(136_i64)))) != 0_i64) { 299 } else { 303 });
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(if ((l.v41 as i64) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(327);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(321);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v14 = ((l.v95 as i64) as u64);
            l.v15 = ((l.v94 as i64) as u64);
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 310 } else { 312 });
        }
        310 => {
            return Some(18);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v41 = ((l.v34.wrapping_add(4_i64)) as i32);
            l.v42 = ((l.v100.wrapping_add(8_i64)) as i32);
            l.v43 = (1_i64 as i32);
            return Some(if ((l.v96.wrapping_add(144_i64)) == 1_i64) { 313 } else { 319 });
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v15 = ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(148_i64)))) as u64);
            return Some(if ((l.v95 as i64) <= (l.v15 as i64)) { 315 } else { 317 });
        }
        315 => {
            return Some(18);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v43 = ((l.v43 as i64).wrapping_add((if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(152_i64)))) == (l.v96.wrapping_add(152_i64))) { 1_i64 } else { 0_i64 })) as i32);
            return Some(if ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v15 as i64))).wrapping_add(144_i64)))) != 0_i64) { 314 } else { 318 });
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(if ((l.v41 as i64) == 0_i64) { 320 } else { 326 });
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part8(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1728d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(if ((l.v43 as i64) != (l.v42 as i64)) { 322 } else { 324 });
        }
        322 => {
            return Some(21);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(400);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v44 = (((l.v43 as i64).wrapping_sub((l.v42 as i64))) as i32);
            return Some(if ((l.v41 as i64) == -1_i64) { 328 } else { 332 });
        }
        328 => {
            l.v45 = ((l.v44 as i64).wrapping_neg());
            return Some(if (__OFSUB__(&[((l.v44 as i64).wrapping_neg()), 1_i64]) != 0_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(330);
        }
        330 => {
            let _ = sub_1728d0(&[0_i64, (l.v14 as i64), l.v45]);
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(225);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v79 = ((l.v34.wrapping_add(16_i64)).wrapping_sub(336_i64));
            l.i = (336_i64.wrapping_mul((l.v34.wrapping_add(24_i64))));
            return Some(335);
        }
        335 => {
            return Some(if (l.i != 0_i64) { 336 } else { 341 });
        }
        336 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v79 = (l.v79 as i64).wrapping_add(336_i64);
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (sub_5a48c0(&[l.v99, l.v79, 0_i64, (l.a4 as i64), l.ptr]) != 0_i64) { 338 } else { 340 });
        }
        337 => {
            l.i = (l.i as i64).wrapping_sub(336_i64);
            return Some(335);
        }
        338 => {
            l._ret = l.v5;
            return None;
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(335);
        }
        341 => {
            return Some(400);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v39 = ((l.v34.wrapping_add(16_i64)).wrapping_sub(336_i64));
            l.v40 = (336_i64.wrapping_mul((l.v34.wrapping_add(24_i64))));
            return Some(344);
        }
        344 => {
            return Some(if (l.v40 != 0_i64) { 345 } else { 349 });
        }
        345 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v39 = (l.v39 as i64).wrapping_add(336_i64);
            l.v40 = (l.v40 as i64).wrapping_sub(336_i64);
            return Some(if (sub_5a48c0(&[l.v99, l.v39, 0_i64, (l.a4 as i64), l.ptr]) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(400);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(344);
        }
        349 => {
            return Some(21);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v47 = (l.v34.wrapping_add(24_i64));
            return Some(if (l.v47 == 0_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(21);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 355 } else { 356 });
        }
        355 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(356);
        }
        356 => {
            l.v48 = (l.v34.wrapping_add(16_i64));
            l.v49 = (l.v48.wrapping_add((42_i64.wrapping_mul(l.v47))));
            l.v107 = l.v49;
            return Some(357);
        }
        357 => {
            return Some(if ((l.v96.wrapping_add(40_i64)) == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(451);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part9(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5a48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), (l.v96.wrapping_add(32_i64)));
            l.v106 = (0_i64.wrapping_add(1_i64));
            l.v5 = (l.ptr.wrapping_add(0_i64));
            l.v50 = 1_i64;
            l.v51 = (0_i64 != 0_i64);
            l.v52 = l.v106;
            l.v53 = ((l.v95 as i64) as u64);
            return Some(391);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(if ((l.v95 as i64) <= (l.v94 as i64)) { 363 } else { 364 });
        }
        363 => {
            let _ = sub_172658(&[(l.v94 as i64), (l.v95 as i64), 0_i64]);
            return Some(364);
        }
        364 => {
            return Some(if ((l.v96.wrapping_add(40_i64)) != 0_i64) { 365 } else { 367 });
        }
        365 => {
            return Some(21);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v35 = (l.v96.wrapping_add(16_i64));
            return Some(if (l.v35 == 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(400);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v36 = (4_i64.wrapping_mul(l.v35));
            l.v37 = 0_i64;
            return Some(371);
        }
        371 => {
            return Some(if true { 372 } else { 381 });
        }
        372 => {
            l.v38 = (((l.v96.wrapping_add(8_i64)).wrapping_add(l.v37)) as u64);
            return Some(if ((l.v95 as i64) <= (l.v38 as i64)) { 373 } else { 374 });
        }
        373 => {
            let _ = sub_172658(&[(l.v38 as i64), (l.v95 as i64), 0_i64]);
            return Some(374);
        }
        374 => {
            return Some(if (((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v38 as i64))).wrapping_add(160_i64)))) == 0_i64) && ((l.v24.wrapping_add(((168_i64.wrapping_mul((l.v38 as i64))).wrapping_add(112_i64)))) != 0_i64)) { 375 } else { 377 });
        }
        375 => {
            return Some(21);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v37 = (l.v37 as i64).wrapping_add(4_i64);
            return Some(if (l.v36 == l.v37) { 378 } else { 380 });
        }
        378 => {
            return Some(400);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(371);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(if ((l.v97 as i64) != 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(400);
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(21);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(400);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(21);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v25 = ((if (l.v51 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v55 = l.ptr;
            return Some(if (!((l.v25 as i64) != 0_i64)) { 393 } else { 394 });
        }
        393 => {
            l.v55 = l.v5;
            return Some(394);
        }
        394 => {
            let _ = (l.v52, (l.v50.wrapping_sub(1_i64)));
            l.v56 = ((l.v55.wrapping_add((l.v50.wrapping_sub(1_i64)))) as u64);
            l.v57 = ((l.v48.wrapping_add(4_i64)) as u64);
            return Some(if ((l.v57 as i64) >= 4_i64) { 395 } else { 396 });
        }
        395 => {
            l.v57 = ((l.v48.wrapping_add(6_i64)) as u64);
            return Some(396);
        }
        396 => {
            let _ = ((l.v110.wrapping_add(1_i64)), ((l.v57 as i64).wrapping_sub(1_i64)));
            l.v111 = ((l.a4 as i64) as u32);
            let _ = ((l.v110.wrapping_add(0_i64)), 1_i64);
            return Some(if (sub_5a48c0(&[l.v99, l.v48, 0_i64, (l.v56 as i64), l.v110]) != 0_i64) { 397 } else { 405 });
        }
        397 => {
            return Some(if (l.v106 > 32_i64) { 398 } else { 399 });
        }
        398 => {
            let _ = free(&[l.v5]);
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part10(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18b0a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v34 = (l.v100.wrapping_add(32_i64));
            return Some(if ((l.v100.wrapping_add(32_i64)) == l.v108) { 401 } else { 403 });
        }
        401 => {
            return Some(69);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(155);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if ((l.v53 as i64) <= (l.v56 as i64)) { 406 } else { 407 });
        }
        406 => {
            let _ = sub_172658(&[(l.v56 as i64), (l.v53 as i64), 0_i64]);
            return Some(407);
        }
        407 => {
            l.v60 = (168_i64.wrapping_mul((l.v56 as i64)));
            return Some(if ((l.v24.wrapping_add((l.v60.wrapping_add(144_i64)))) == 1_i64) { 408 } else { 423 });
        }
        408 => {
            l.v61 = ((l.v24.wrapping_add((l.v60.wrapping_add(148_i64)))) as i32);
            l.v62 = l.v106;
            return Some(if (l.v106 <= 32_i64) { 409 } else { 412 });
        }
        409 => {
            l.v66 = l.ptr;
            l.v67 = l.v106;
            return Some(if (l.v106 == 0_i64) { 410 } else { 411 });
        }
        410 => {
            let _ = sub_18b0a0(&[l.ptr, l.v59, l.v106, l.ptr]);
            l.v66 = (l.ptr.wrapping_add(0_i64));
            l.v62 = (l.ptr.wrapping_add(1_i64));
            l.v67 = (l.ptr.wrapping_add(1_i64));
            return Some(411);
        }
        411 => {
            let _ = ((l.v66.wrapping_add(l.v62)), (l.v61 as i64));
            let _ = (l.v67, (l.v67.wrapping_add(1_i64)));
            return Some(415);
        }
        412 => {
            l.v63 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(1_i64)) == l.v106) { 413 } else { 414 });
        }
        413 => {
            let _ = sub_18b0a0(&[l.ptr, l.v59, l.v58, (l.ptr.wrapping_add(1_i64))]);
            l.v5 = (l.ptr.wrapping_add(0_i64));
            l.v63 = (l.ptr.wrapping_add(1_i64));
            return Some(414);
        }
        414 => {
            let _ = ((l.v5.wrapping_add(l.v63)), (l.v61 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v63.wrapping_add(1_i64)));
            return Some(415);
        }
        415 => {
            l.v53 = ((l.v95 as i64) as u64);
            l.v64 = ((l.v48.wrapping_add(40_i64)) as u64);
            l.v65 = ((l.v64 as i64) as u64);
            return Some(if ((l.v64 as i64) >= 3_i64) { 416 } else { 422 });
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v65 = ((l.v48.wrapping_add(39_i64)) as u64);
            return Some(if ((l.v65 as i64) == 0_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(445);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(431);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(427);
        }
        423 => {
            l.v64 = ((l.v48.wrapping_add(40_i64)) as u64);
            l.v65 = ((l.v64 as i64) as u64);
            return Some(if ((l.v64 as i64) >= 3_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(417);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(if ((l.v65 as i64) == 0_i64) { 428 } else { 430 });
        }
        428 => {
            return Some(445);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v68 = (l.v48.wrapping_add(38_i64));
            return Some(if ((l.v64 as i64) >= 3_i64) { 432 } else { 433 });
        }
        432 => {
            l.v68 = (l.v48.wrapping_add(38_i64));
            return Some(433);
        }
        433 => {
            return Some(if ((l.v68.wrapping_add(((l.v65 as i64).wrapping_sub(1_i64)))) == 0_i64) { 434 } else { 444 });
        }
        434 => {
            l.v69 = (l.v24.wrapping_add(l.v60));
            return Some(if ((l.v69.wrapping_add(40_i64)) != 0_i64) { 435 } else { 443 });
        }
        435 => {
            l.v70 = ((l.v69.wrapping_add(32_i64)) as i32);
            l.v71 = l.v106;
            return Some(if (l.v106 <= 32_i64) { 436 } else { 439 });
        }
        436 => {
            l.v73 = l.ptr;
            l.v74 = l.v106;
            return Some(if (l.v106 == 0_i64) { 437 } else { 438 });
        }
        437 => {
            let _ = sub_18b0a0(&[l.ptr, l.v59, l.v106, l.ptr]);
            l.v73 = (l.ptr.wrapping_add(0_i64));
            l.v71 = (l.ptr.wrapping_add(1_i64));
            l.v74 = (l.ptr.wrapping_add(1_i64));
            return Some(438);
        }
        438 => {
            let _ = ((l.v73.wrapping_add(l.v71)), (l.v70 as i64));
            let _ = (l.v74, (l.v74.wrapping_add(1_i64)));
            return Some(442);
        }
        439 => {
            l.v72 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(1_i64)) == l.v106) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x5a48c0 | source=crates/kr-app/src/cheat_js.rs:316 | blocks=440..456
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a48c0_part11(l: &mut Locals5A48C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18b0a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = sub_18b0a0(&[l.ptr, l.v59, l.v68, (l.ptr.wrapping_add(1_i64))]);
            l.v72 = (l.ptr.wrapping_add(1_i64));
            return Some(441);
        }
        441 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v72)), (l.v70 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v72.wrapping_add(1_i64)));
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v5 = (l.ptr.wrapping_add(0_i64));
            l.v51 = ((if (l.v106 >= 33_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v54 = l.v106;
            l.v52 = l.v106;
            return Some(if (l.v106 >= 33_i64) { 446 } else { 447 });
        }
        446 => {
            l.v52 = (l.ptr.wrapping_add(1_i64));
            l.v54 = (l.ptr.wrapping_add(1_i64));
            return Some(447);
        }
        447 => {
            l.v50 = l.v54;
            return Some(if (l.v50 != 0_i64) { 392 } else { 448 });
        }
        448 => {
            l.v49 = l.v107;
            return Some(if (l.v106 >= 33_i64) { 449 } else { 450 });
        }
        449 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(450);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v48 = (l.v48 as i64).wrapping_add(42_i64);
            l.v5 = (((((l.v5 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (l.v48 != l.v49) { 452 } else { 454 });
        }
        452 => {
            return Some(357);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l._ret = l.v5;
            return None;
        }
        455 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5a48c0 | size=4177B | source=crates/kr-app/src/cheat_js.rs:316
// attributed_module=kr_app::cheat_js | attr_crate=kr-app | attr_source=crates/kr-app/src/cheat_js.rs:325 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a48c0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u32, mut a5: i64) -> i64 {
    let mut l = Locals5A48C0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u32,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: false,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i8,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i32,
        v42: 0_i32,
        v43: 0_i32,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: false,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i8,
        v70: 0_i32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_i32,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_i64,
        v81: 0_i32,
        v82: 0_i32,
        v83: 0_i32,
        v84: 0_u64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i32,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_u64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i8,
        v98: 0_i8,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5a48c0_part0(&mut l, _pc),
            1 => sub_5a48c0_part1(&mut l, _pc),
            2 => sub_5a48c0_part2(&mut l, _pc),
            3 => sub_5a48c0_part3(&mut l, _pc),
            4 => sub_5a48c0_part4(&mut l, _pc),
            5 => sub_5a48c0_part5(&mut l, _pc),
            6 => sub_5a48c0_part6(&mut l, _pc),
            7 => sub_5a48c0_part7(&mut l, _pc),
            8 => sub_5a48c0_part8(&mut l, _pc),
            9 => sub_5a48c0_part9(&mut l, _pc),
            10 => sub_5a48c0_part10(&mut l, _pc),
            11 => sub_5a48c0_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6056b0 | size=966B | source=crates/kr-app/src/cheat_js.rs:317
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6056b0(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: u32, mut a5: u32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: u8 = 0_u8;
    let mut v18: bool = false;
    let mut v19: i8 = 0_i8;
    let mut v20: i32 = 0_i32;
    let mut v21: u64 = 0_u64;
    let mut v22: i32 = 0_i32;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v30: u8 = 0_u8;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v37: i8 = 0_i8;
    let mut v38: u32 = 0_u32;
    let mut v39: u64 = 0_u64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ce70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6056b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v38 = ((a5 as i64) as u32);
                v6 = (((a3 as i64) & 16777215_i64) as u64);
                v7 = ((a2.wrapping_add(16_i64)) as u64);
                _pc = if ((v7 as i64) <= (v6 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[(v6 as i64), (v7 as i64), 0_i64]);
                _pc = 2;
            }
            2 => {
                result = (a2.wrapping_add(8_i64));
                v9 = (result.wrapping_add(((2184_i64.wrapping_mul((v6 as i64))).wrapping_add(1728_i64))));
                _pc = if (v9 != 0_i64) { 3 } else { 41 };
            }
            3 => {
                v11 = (result.wrapping_add(((2184_i64.wrapping_mul((v6 as i64))).wrapping_add(1720_i64))));
                v12 = (4_i64.wrapping_mul(v9));
                v13 = 0_i64;
                v39 = ((a4 as i64) as u64);
                v40 = (168_i64.wrapping_mul((a4 as i64)));
                v42 = v12;
                v41 = v11;
                _pc = 4;
            }
            4 => {
                v14 = (v11.wrapping_add(v13));
                v15 = (((v11.wrapping_add(v13)) & 16777215_i64) as u64);
                v16 = ((a2.wrapping_add(16_i64)) as u64);
                _pc = if ((v16 as i64) <= (v15 as i64)) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_172658(&[(v15 as i64), (v16 as i64), 0_i64]);
                _pc = 6;
            }
            6 => {
                result = (a2.wrapping_add(8_i64));
                v17 = ((result.wrapping_add(((2184_i64.wrapping_mul((v15 as i64))).wrapping_add(2174_i64)))) as u8);
                v18 = ((if ((v17 as i64) < 12_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v19 = (((v17 as i64).wrapping_sub(12_i64)) as i8);
                _pc = if ((v18 as i64) != 0_i64) { 7 } else { 8 };
            }
            7 => {
                v19 = (3_i64 as i8);
                _pc = 8;
            }
            8 => {
                _pc = match (v19 as i64) {
                    0_i64 => 10, /* unrecovered variant at 0x6056b0 */
                    1_i64 => 18, /* unrecovered variant at 0x6056b0 */
                    2_i64 => 35, /* unrecovered variant at 0x6056b0 */
                    3_i64 => 37, /* unrecovered variant at 0x6056b0 */
                    _ => 39, /* unrecovered default arm at 0x6056b0 */
                };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v20 = (sub_604eb0(&[a1, a2, v14, 1_i64, (a4 as i64), (v38 as i64)]) as i32);
                v21 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((v21 as i64) <= (v39 as i64)) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_172658(&[(v39 as i64), (v21 as i64), 0_i64]);
                _pc = 12;
            }
            12 => {
                v22 = ((v20 as i64) as i32);
                v23 = (a1.wrapping_add(1_i64));
                v24 = (v23.wrapping_add(v40));
                v25 = (v23.wrapping_add((v40.wrapping_add(16_i64))));
                _pc = if (v25 == (v23.wrapping_add(v40))) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_178920(&[(v23.wrapping_add(v40))]);
                _pc = 14;
            }
            14 => {
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(v25)))), (v22 as i64));
                let _ = ((v24.wrapping_add(2_i64)), (v25.wrapping_add(1_i64)));
                v26 = (v24.wrapping_add(5_i64));
                _pc = if (v26 == (v24.wrapping_add(3_i64))) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_178920(&[(v24.wrapping_add(3_i64))]);
                _pc = 16;
            }
            16 => {
                result = (v24.wrapping_add(4_i64));
                let _ = ((result.wrapping_add((4_i64.wrapping_mul(v26)))), (v22 as i64));
                let _ = ((v24.wrapping_add(5_i64)), (v26.wrapping_add(1_i64)));
                _pc = 33;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v27 = ((2184_i64.wrapping_mul((v15 as i64))).wrapping_add(result));
                v28 = ((a1.wrapping_add(2_i64)) as u64);
                v29 = (v27.wrapping_add(1816_i64));
                let _ = ((v43 as i64), 0_i64);
                let _ = (((v43 as i64).wrapping_add(1_i64)), 1_i64);
                v44 = 0_i64;
                let _ = ((v47.wrapping_add(2_i64)), 1610612768_i64);
                let _ = ((v47.wrapping_add(0_i64)), (v43 as i64));
                let _ = ((v47.wrapping_add(1_i64)), 0_i64);
                v30 = ((v27.wrapping_add(1839_i64)) as u8);
                v31 = (((((v31 as i64) >> 8) << 8) | ((((v30 as i64).wrapping_add(64_i64)) as u8) as i64)));
                _pc = if (((v30 as i64).wrapping_add(64_i64)) >= 24_i64) { 19 } else { 20 };
            }
            19 => {
                v31 = (((((v31 as i64) >> 8) << 8) | ((24_i64 as u8) as i64)));
                _pc = 20;
            }
            20 => {
                _pc = if ((v30 as i64) >= 216_i64) { 21 } else { 22 };
            }
            21 => {
                v29 = (v27.wrapping_add(1816_i64));
                _pc = 22;
            }
            22 => {
                v31 = v31;
                _pc = if ((v30 as i64) >= 216_i64) { 23 } else { 24 };
            }
            23 => {
                v31 = (v27.wrapping_add(1824_i64));
                _pc = 24;
            }
            24 => {
                _pc = if (sub_34ce70(&[v47, v29, v31]) != 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = sub_172770(&[0_i64, 55_i64, (v37 as i64), 0_i64, 0_i64]);
                _pc = 26;
            }
            26 => {
                v46 = v44;
                v45 = ((v43 as i64) as i128);
                _pc = if ((v28 as i64) == a1) { 27 } else { 28 };
            }
            27 => {
                let _ = sub_18c380(&[a1]);
                _pc = 28;
            }
            28 => {
                v32 = (a1.wrapping_add(1_i64));
                v33 = (168_i64.wrapping_mul((v28 as i64)));
                let _ = ((v32.wrapping_add(v33)), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(8_i64)))), 4_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(32_i64)))), 4_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(40_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(56_i64)))), 4_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(80_i64)))), 8_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(88_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(96_i64)))), (v45 as i64));
                let _ = ((v32.wrapping_add((v33.wrapping_add(112_i64)))), v46);
                let _ = ((v32.wrapping_add((v33.wrapping_add(120_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(124_i64)))), (a4 as i64));
                let _ = ((v32.wrapping_add((v33.wrapping_add(136_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(152_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v33.wrapping_add(160_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(2_i64)), ((v28 as i64).wrapping_add(1_i64)));
                _pc = if ((v28 as i64) < (v39 as i64)) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_172658(&[(v39 as i64), ((v28 as i64).wrapping_add(1_i64)), 0_i64]);
                _pc = 30;
            }
            30 => {
                v34 = (v32.wrapping_add(v40));
                v35 = (v32.wrapping_add((v40.wrapping_add(16_i64))));
                _pc = if (v35 == (v32.wrapping_add(v40))) { 31 } else { 32 };
            }
            31 => {
                let _ = sub_178920(&[(v32.wrapping_add(v40))]);
                _pc = 32;
            }
            32 => {
                result = (v34.wrapping_add(8_i64));
                let _ = ((result.wrapping_add((4_i64.wrapping_mul(v35)))), (v28 as i64));
                let _ = ((v34.wrapping_add(16_i64)), (v35.wrapping_add(1_i64)));
                _pc = 33;
            }
            33 => {
                v12 = v42;
                v11 = v41;
                _pc = 39;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                result = sub_6056b0(&[a1, a2, v14, (a4 as i64), (v38 as i64)]);
                _pc = 39;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 39;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                v13 = (v13 as i64).wrapping_add(4_i64);
                _pc = if (v12 != v13) { 4 } else { 40 };
            }
            40 => {
                _pc = 41;
            }
            41 => {
                return result;
            }
            42 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=734 | chunks=19
#[allow(dead_code)]
struct Locals8A0AD0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    dest: i64,
    n: i64,
    result: u8,
    src: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i32,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: f64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: u64,
    v123: i64,
    v124: i128,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: f64,
    v131: i64,
    v132: i64,
    v133: u64,
    v134: u64,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: u64,
    v139: i128,
    v14: i64,
    v140: f64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: i8,
    v15: bool,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: i128,
    v154: f64,
    v155: bool,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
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
    v17: i128,
    v170: u64,
    v171: i64,
    v172: i8,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i32,
    v179: i8,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: bool,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i32,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i32,
    v199: i64,
    v20: u64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: u64,
    v206: i128,
    v207: f64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: i128,
    v213: i32,
    v214: i64,
    v215: i8,
    v216: i64,
    v218: i64,
    v219: i64,
    v220: i8,
    v221: i128,
    v223: u64,
    v224: i64,
    v225: u64,
    v226: i64,
    v229: i128,
    v23: i64,
    v230: u32,
    v231: i32,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i128,
    v239: i64,
    v24: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v248: i64,
    v25: u64,
    v26: i8,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i128,
    v33: f64,
    v34: i32,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: i64,
    v4: u64,
    v40: i32,
    v41: i64,
    v42: u32,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: u32,
    v51: u64,
    v52: u32,
    v53: i64,
    v54: u64,
    v55: i32,
    v56: i64,
    v57: i32,
    v58: i64,
    v59: i64,
    v6: i32,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u64,
    v68: i64,
    v69: i8,
    v7: i64,
    v70: u64,
    v71: i128,
    v72: f64,
    v73: i32,
    v74: i32,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i64,
    v9: u64,
    v90: i8,
    v91: u64,
    v92: u64,
    v93: u8,
    v94: i128,
    v95: i64,
    v96: i64,
    v98: i64,
    v99: u64,
    _ret: u8,
}

// split-helper 1/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part0(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b46d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i ptr;
            // __m256i v228;
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            l.v4 = (l.a3 as u64);
            l.v6 = (l.a3 as i32);
            return Some(if ((l.v6 as i64) == 147_i64) { 1 } else { 120 });
        }
        1 => {
            let _ = sub_b46d90(&[0_i64, (l.a3.wrapping_add(8_i64))]);
            let _ = sub_b46d90(&[(l.v221 as i64), ((l.v4 as i64).wrapping_add(88_i64))]);
            return Some(if (((0_i64.wrapping_add(0_i64)) != 3_i64) || ((l.v221 as i64) != 3_i64)) { 2 } else { 5 });
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = sub_5946b0(&[(l.v221 as i64)]);
            let _ = sub_5946b0(&[0_i64]);
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v10 = ((0_i64.wrapping_add(3_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) < 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(110);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v11 = (l.a1.wrapping_add(57440_i64));
            l.v218 = (l.n.wrapping_add(0_i64));
            l.v12 = (l.n.wrapping_add(1_i64));
            l.v226 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 9 } else { 111 });
        }
        9 => {
            l.v224 = 1_i64;
            l.v15 = ((if ((l.n.wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.n.wrapping_add(1_i64)) & -9223372036854775808_i64) == 0_i64) { 10 } else { 109 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = ((l.v229 as i64), l.v12);
            return Some(if ((l.v15 as i64) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v234 = 1_i64;
            return Some(18);
        }
        13 => {
            l.v30 = malloc(&[l.v12]);
            return Some(if (l.v30 == 0_i64) { 14 } else { 17 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_16c973(&[1_i64, l.v12]);
            return Some(24);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v234 = l.v30;
            let _ = memcpy(&[l.v30, l.v218, l.v12]);
            return Some(18);
        }
        18 => {
            l.v34 = (l.v11 as i32);
            l.v35 = sub_18308d0(&[1_i64]);
            l.v37 = l.v35;
            l.v213 = ((l.v38 as i64) as i32);
            l.v39 = 0_i64;
            l.v225 = ((l.v4 as i64) as u64);
            return Some(if ((l.v34 as i64) == 2_i64) { 19 } else { 20 });
        }
        19 => {
            l.v232 = (0_i64 as i128);
            l.v12 = 8_i64;
            l.v40 = (0_i64 as i32);
            l.v223 = (0_i64 as u64);
            l.v219 = 0_i64;
            l.v233 = 0_i64;
            return Some(72);
        }
        20 => {
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 8_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            l.v41 = (l.a1.wrapping_add(60928_i64));
            return Some(if (l.v41 == -1_i64) { 21 } else { 22 });
        }
        21 => {
            l.v12 = 8_i64;
            l.v223 = (0_i64 as u64);
            l.v219 = 0_i64;
            l.v40 = (0_i64 as i32);
            return Some(71);
        }
        22 => {
            let _ = (((l.v232 as i64).wrapping_add(0_i64)), l.v35);
            l.v42 = (sub_604eb0(&[l.src, (l.a1.wrapping_add(60512_i64)), l.v41, 0_i64, l.v36, (l.a1.wrapping_add(64532_i64))]) as u32);
            let _ = ((l.src.wrapping_add(24_i64)), 1_i64);
            l.v43 = (l.src.wrapping_add(16_i64));
            l.v230 = ((l.v42 as i64) as u32);
            l.v223 = ((l.v42 as i64) as u64);
            return Some(if ((l.src.wrapping_add(16_i64)) == 0_i64) { 23 } else { 26 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v219 = 0_i64;
            return Some(57);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v12 = (l.src.wrapping_add(8_i64));
            l.v44 = 0_i64;
            l.v219 = (l.src.wrapping_add(16_i64));
            return Some(27);
        }
        27 => {
            l.v46 = ((l.v12.wrapping_add(((168_i64.wrapping_mul(l.v44)).wrapping_add(40_i64)))) as u64);
            return Some(if ((l.v46 as i64) != 0_i64) { 28 } else { 54 });
        }
        28 => {
            l.v47 = (l.v12.wrapping_add(((168_i64.wrapping_mul(l.v44)).wrapping_add(32_i64))));
            l.v4 = ((4_i64.wrapping_mul((l.v46 as i64))) as u64);
            l.v48 = malloc(&[(4_i64.wrapping_mul((l.v46 as i64)))]);
            return Some(if (l.v48 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            let _ = sub_16c973(&[4_i64, (4_i64.wrapping_mul((l.v46 as i64)))]);
            return Some(30);
        }
        30 => {
            let _ = sub_172658(&[(l.v4 as i64), l.v219, 0_i64]);
            return Some(31);
        }
        31 => {
            l.v49 = l.v48;
            let _ = memcpy(&[l.v48, l.v47, (4_i64.wrapping_mul((l.v46 as i64)))]);
            l.v51 = (l.v49 as u64);
            return Some(if ((l.v46 as i64) != 1_i64) { 32 } else { 49 });
        }
        32 => {
            l.v43 = l.v219;
            return Some(if (l.v219 > (l.v51 as i64)) { 33 } else { 47 });
        }
        33 => {
            l.v4 = ((l.v4 as i64).wrapping_add(l.v49) as u64);
            l.v52 = ((l.v49.wrapping_add(1_i64)) as u32);
            l.v53 = (168_i64.wrapping_mul((l.v51 as i64)));
            let _ = ((l.v12.wrapping_add((l.v53.wrapping_add(136_i64)))), 0_i64);
            let _ = ((l.v12.wrapping_add((l.v53.wrapping_add(144_i64)))), 1_i64);
            let _ = ((l.v12.wrapping_add((l.v53.wrapping_add(148_i64)))), (l.v52 as i64));
            l.v54 = (2_i64 as u64);
            return Some(34);
        }
        34 => {
            return Some(if true { 35 } else { 46 });
        }
        35 => {
            return Some(if (((l.v54 as i64).wrapping_sub((l.v46 as i64))) == 2_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_172658(&[(l.v46 as i64), (l.v46 as i64), 0_i64]);
            return Some(37);
        }
        37 => {
            l.v55 = (0_i64 as i32);
            return Some(if ((l.v54 as i64) < (l.v46 as i64)) { 38 } else { 39 });
        }
        38 => {
            l.v50 = ((l.v49.wrapping_add((l.v54 as i64))) as u32);
            l.v55 = (1_i64 as i32);
            return Some(39);
        }
        39 => {
            l.v51 = ((l.v49.wrapping_add(((l.v54 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if (l.v219 <= (l.v51 as i64)) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part1(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(46);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v56 = (l.v49.wrapping_add(((4_i64.wrapping_mul((l.v54 as i64))).wrapping_sub(4_i64))));
            l.v57 = ((l.v56.wrapping_sub(1_i64)) as i32);
            l.v58 = (168_i64.wrapping_mul((l.v51 as i64)));
            let _ = ((l.v12.wrapping_add((l.v58.wrapping_add(136_i64)))), 1_i64);
            let _ = ((l.v12.wrapping_add((l.v58.wrapping_add(140_i64)))), (l.v57 as i64));
            let _ = ((l.v12.wrapping_add((l.v58.wrapping_add(144_i64)))), (l.v55 as i64));
            let _ = ((l.v12.wrapping_add((l.v58.wrapping_add(148_i64)))), (l.v50 as i64));
            l.v54 = (l.v54 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v56.wrapping_add(1_i64)) == (l.v4 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(53);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(34);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = sub_172658(&[(l.v51 as i64), l.v219, 0_i64]);
            return Some(49);
        }
        49 => {
            l.v43 = l.v219;
            return Some(if (l.v219 <= (l.v51 as i64)) { 50 } else { 52 });
        }
        50 => {
            return Some(48);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v45 = (168_i64.wrapping_mul((l.v51 as i64)));
            let _ = ((l.v12.wrapping_add((l.v45.wrapping_add(136_i64)))), 0_i64);
            let _ = ((l.v12.wrapping_add((l.v45.wrapping_add(144_i64)))), 0_i64);
            return Some(53);
        }
        53 => {
            let _ = free(&[l.v49]);
            return Some(54);
        }
        54 => {
            l.v44 = (l.v44.wrapping_add(1_i64));
            return Some(if (l.v44 != l.v43) { 27 } else { 55 });
        }
        55 => {
            return Some(if (l.v43 <= (l.v223 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_172658(&[(l.v223 as i64), l.v219, 0_i64]);
            return Some(58);
        }
        58 => {
            l.v59 = (168_i64.wrapping_mul((l.v223 as i64)));
            l.v60 = (l.v12.wrapping_add(((168_i64.wrapping_mul((l.v223 as i64))).wrapping_add(40_i64))));
            l.v223 = (1_i64 as u64);
            return Some(if (l.v60 != 0_i64) { 59 } else { 68 });
        }
        59 => {
            l.v61 = (l.v12.wrapping_add((l.v59.wrapping_add(32_i64))));
            l.v62 = (4_i64.wrapping_mul(l.v60));
            l.v63 = 0_i64;
            return Some(60);
        }
        60 => {
            l.v4 = ((l.v61.wrapping_add(l.v63)) as u64);
            return Some(if (l.v219 <= (l.v4 as i64)) { 61 } else { 63 });
        }
        61 => {
            return Some(30);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v64 = sub_10c1d00(&[(l.v12.wrapping_add(((168_i64.wrapping_mul((l.v4 as i64))).wrapping_add(152_i64))))]);
            return Some(if ((l.v65 == 4_i64) && (bcmp(&[l.v64, 0_i64, 4_i64]) == 0_i64)) { 64 } else { 66 });
        }
        64 => {
            l.v223 = (1_i64 as u64);
            l.v40 = (1_i64 as i32);
            return Some(70);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v63 = (l.v63 as i64).wrapping_add(4_i64);
            return Some(if (l.v62 != l.v63) { 60 } else { 67 });
        }
        67 => {
            l.v40 = (0_i64 as i32);
            return Some(69);
        }
        68 => {
            l.v40 = (0_i64 as i32);
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v39 = 0_i64;
            l.v37 = ((l.v232 as i64).wrapping_add(0_i64));
            return Some(71);
        }
        71 => {
            l.v233 = l.src;
            l.v232 = ((l.src.wrapping_add(40_i64)) as i128);
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v73 as i64));
            let _ = ((l.dest.wrapping_add(0_i64)), l.v37);
            let _ = ((((l.dest.wrapping_add(1_i64)) as u32) as i64), (l.v213 as i64));
            let _ = sub_18307c0(&[l.src, 0_i64, l.dest]);
            l.v74 = ((l.src.wrapping_add(16_i64)) as i32);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            l.v74 = (0_i64 as i32);
            return Some(75);
        }
        74 => {
            l.v39 = (l.src.wrapping_add(8_i64));
            return Some(75);
        }
        75 => {
            l.v75 = malloc(&[5_i64]);
            return Some(if (l.v75 != 0_i64) { 76 } else { 106 });
        }
        76 => {
            let _ = ((l.v75.wrapping_add(4_i64)), 99_i64);
            let _ = (l.v75, 1663922795_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 5_i64);
            let _ = ((l.src.wrapping_add(24_i64)), l.v75);
            let _ = ((l.src.wrapping_add(32_i64)), 5_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            let _ = (l.src, 1_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 16777216_i64);
            l.v79 = 0_i64;
            return Some(77);
        }
        77 => {
            return Some(if (l.v79 == -1_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_224dc0(&[l.v78, (l.src.wrapping_add(16_i64)), l.v76, l.v77]);
            return Some(79);
        }
        79 => {
            l.v78 = (l.v79.wrapping_add(1_i64));
            l.v80 = l.v79;
            l.v79 = _InterlockedCompareExchange64(&[0_i64, (l.v79.wrapping_add(1_i64)), l.v79]);
            return Some(if (l.v80 != l.v79) { 77 } else { 80 });
        }
        _ => None,
    }
}

// split-helper 3/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part2(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v231 = ((l.v40 as i64) as i32);
            l.v214 = l.v39;
            l.v81 = sub_1831930(&[l.v78, (l.src.wrapping_add(16_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v81);
            let _ = sub_18465d0(&[l.dest, 0_i64]);
            l.v82 = malloc(&[48_i64]);
            return Some(if (l.v82 == 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(82);
        }
        82 => {
            l.v83 = l.v82;
            let _ = (l.v82, 1_i64);
            let _ = ((l.v82.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v82]) > 0_i64) { 83 } else { 104 });
        }
        83 => {
            l.v84 = malloc(&[160_i64]);
            return Some(if (l.v84 == 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = sub_16c986(&[8_i64, 160_i64]);
            return Some(85);
        }
        85 => {
            l.v85 = l.v84;
            l.v86 = l.v226;
            let _ = (l.v85, l.v226);
            let _ = ((l.v85.wrapping_add(1_i64)), l.v224);
            let _ = ((l.v85.wrapping_add(2_i64)), l.v86);
            l.v87 = (l.v229 as i64);
            let _ = ((l.v85.wrapping_add(3_i64)), (l.v229 as i64));
            let _ = ((l.v85.wrapping_add(4_i64)), l.v234);
            let _ = ((l.v85.wrapping_add(5_i64)), l.v87);
            let _ = ((l.v85.wrapping_add(6_i64)), l.v233);
            let _ = ((l.v85.wrapping_add(7_i64)), l.v12);
            let _ = ((l.v85.wrapping_add(8_i64)), l.v219);
            let _ = ((l.v85.wrapping_add(18_i64)), (l.v223 as i64));
            let _ = ((l.v85.wrapping_add(19_i64)), (l.v230 as i64));
            let _ = ((l.v85.wrapping_add(20_i64)), (l.v231 as i64));
            let _ = ((l.v85.wrapping_add(21_i64)), (l.v4 as i64));
            let _ = _mm_storel_ps(&[(l.v85.wrapping_add(11_i64)), (l.v232 as i64)]);
            let _ = ((l.v85.wrapping_add(12_i64)), l.v214);
            let _ = ((l.v85.wrapping_add(26_i64)), (l.v74 as i64));
            let _ = ((l.v85.wrapping_add(14_i64)), l.v219);
            l.v88 = (l.v248 as i128);
            let _ = ((l.v85.wrapping_add(120_i64)), l.dest);
            let _ = ((l.v85.wrapping_add(136_i64)), (l.v88 as i64));
            let _ = ((l.v85.wrapping_add(19_i64)), l.v83);
            return Some(if (_InterlockedIncrement64(&[l.v81]) > 0_i64) { 86 } else { 103 });
        }
        86 => {
            l.v89 = malloc(&[24_i64]);
            l.v4 = ((l.v225 as i64) as u64);
            return Some(if (l.v89 == 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(88);
        }
        88 => {
            let _ = (l.v89, l.v81);
            let _ = ((l.v89.wrapping_add(1_i64)), l.v85);
            let _ = ((l.v89.wrapping_add(2_i64)), 0_i64);
            l.v90 = (sub_1832060(&[16777216_i64, l.v89]) as i8);
            l.v92 = ((l.v91 as i64) as u64);
            return Some(if (((l.v90 as i64) & 1_i64) != 0_i64) { 89 } else { 96 });
        }
        89 => {
            return Some(if (_InterlockedDecrement64(&[l.v83]) == 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = sub_1c801d0(&[l.v83]);
            return Some(91);
        }
        91 => {
            return Some(if (_InterlockedDecrement64(&[l.v81]) == 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_182f2d0(&[l.v81]);
            return Some(93);
        }
        93 => {
            return Some(if (((((l.v92 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v92 as i64) & 3_i64) != 0_i64)) { 94 } else { 95 });
        }
        94 => {
            let _ = ((l.v92 as i64).wrapping_sub(1_i64));
            return Some(95);
        }
        95 => {
            return Some(101);
        }
        96 => {
            let _ = pthread_detach(&[(l.v91 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v81]) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_182f2d0(&[l.v81]);
            return Some(98);
        }
        98 => {
            return Some(if (_InterlockedDecrement64(&[l.v83]) == 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_1c801d0(&[l.v83]);
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(3);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = BUG(&[]);
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_16c973(&[1_i64, 5_i64]);
            return Some(15);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = sub_16c9a0(&[l.v8, (l.v9 as i64), l.v7]);
            return Some(111);
        }
        111 => {
            l.v13 = (0_i64.wrapping_add(2_i64));
            l.v14 = malloc(&[(0_i64.wrapping_add(3_i64))]);
            return Some(if (l.v14 != 0_i64) { 112 } else { 117 });
        }
        112 => {
            l.v224 = l.v14;
            let _ = memcpy(&[l.v14, l.v13, (l.v10 as i64)]);
            l.v15 = ((if (l.v12 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v12 >= 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(11);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(110);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = sub_16c973(&[1_i64, (l.v10 as i64)]);
            return Some(107);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part3(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_104f520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10751e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1075610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_107cec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_88c940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if (((l.a1.wrapping_add(83760_i64)) == 0_i64) || (((l.v6 as i64) == 84_i64) || ((l.v6 as i64) == 87_i64))) { 121 } else { 730 });
        }
        121 => {
            l.v226 = l.a2;
            l.v16 = (l.a1.wrapping_add(43248_i64));
            return Some(if (sub_846790(&[(l.a1.wrapping_add(43248_i64)), (l.a1.wrapping_add(84336_i64))]) == 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_613a90(&[l.src, (l.a1.wrapping_add(84336_i64))]);
            let _ = sub_60a220(&[(l.a1.wrapping_add(43248_i64))]);
            let _ = ((l.a1.wrapping_add(43280_i64)), (l.src.wrapping_add(32_i64)));
            l.v17 = (l.src as i128);
            let _ = ((l.a1.wrapping_add(43264_i64)), (l.src.wrapping_add(16_i64)));
            let _ = (l.v16, (l.v17 as i64));
            l.v6 = ((((((l.v6 as i64) >> 8) << 8) | (((l.v4 as i64) as u8) as i64))) as i32);
            return Some(123);
        }
        123 => {
            return Some(if ((l.v6 as i64) != 13_i64) { 124 } else { 557 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if ((l.v6 as i64) == 16_i64) { 126 } else { 130 });
        }
        126 => {
            return Some(if (sub_88c940(&[l.a1, ((l.v4 as i64).wrapping_add(8_i64)), (l.a4 as i64)]) != 0_i64) { 127 } else { 129 });
        }
        127 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v6 = ((((((l.v6 as i64) >> 8) << 8) | (((l.v4 as i64) as u8) as i64))) as i32);
            return Some(130);
        }
        130 => {
            return Some(if ((l.v6 as i64) == 155_i64) { 131 } else { 149 });
        }
        131 => {
            return Some(if (((l.v4 as i64).wrapping_add(8_i64)) != -1_i64) { 132 } else { 148 });
        }
        132 => {
            l.v105 = ((l.v4 as i64).wrapping_add(16_i64));
            l.v106 = ((l.v4 as i64).wrapping_add(24_i64));
            return Some(if (l.v106 == 4_i64) { 133 } else { 143 });
        }
        133 => {
            return Some(if (l.v105 == 1919120235_i64) { 134 } else { 142 });
        }
        134 => {
            let _ = sub_104f520(&[(l.v221 as i64), (l.a1.wrapping_add(40312_i64)), ((l.v4 as i64).wrapping_add(40_i64)), ((l.v4 as i64).wrapping_add(48_i64))]);
            return Some(if ((l.v221 as i64) != -1_i64) { 135 } else { 140 });
        }
        135 => {
            let _ = ((l.v248.wrapping_add(0_i64)), (l.n.wrapping_add(0_i64)));
            let _ = (l.dest, (l.v221 as i64));
            return Some(if (0_i64 > 1_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.dest);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 12_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 12_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 2_i64, l.src]);
            return Some(137);
        }
        137 => {
            return Some(if ((l.dest.wrapping_add(0_i64)) != 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = free(&[(l.dest.wrapping_add(1_i64))]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v107 = (l.a1.wrapping_add(40312_i64));
            l.v108 = ((l.v4 as i64).wrapping_add(40_i64));
            l.v109 = ((l.v4 as i64).wrapping_add(48_i64));
            l.v106 = 4_i64;
            return Some(144);
        }
        143 => {
            l.v107 = (l.a1.wrapping_add(40312_i64));
            l.v108 = ((l.v4 as i64).wrapping_add(40_i64));
            l.v109 = ((l.v4 as i64).wrapping_add(48_i64));
            return Some(144);
        }
        144 => {
            return Some(if (sub_107cec0(&[l.v107, l.v105, l.v106, l.v108, l.v109]) != 0_i64) { 145 } else { 147 });
        }
        145 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(179);
        }
        149 => {
            return Some(if ((l.v6 as i64) == 148_i64) { 150 } else { 178 });
        }
        150 => {
            return Some(if ((l.a1.wrapping_add(40512_i64)) != 1_i64) { 151 } else { 153 });
        }
        151 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v99 = ((l.a1.wrapping_add(41056_i64)) as u64);
            return Some(if ((l.v99 as i64) > 255_i64) { 154 } else { 156 });
        }
        154 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v9 = (((l.v4 as i64).wrapping_add(8_i64)) as u64);
            l.v100 = ((l.v4 as i64).wrapping_add(8_i64));
            return Some(if (l.v100 <= -9223372036854775799_i64) { 157 } else { 162 });
        }
        157 => {
            let _ = sub_b765a0(&[0_i64]);
            return Some(158);
        }
        158 => {
            let _ = sub_10751e0(&[l.dest, ((l.v4 as i64).wrapping_add(48_i64)), 0_i64]);
            let _ = sub_1075610(&[(l.v221 as i64), l.dest]);
            let _ = ((l.src.wrapping_add(20_i64)), l.n);
            let _ = ((l.src.wrapping_add(4_i64)), (l.v221 as i64));
            return Some(if ((l.v99 as i64) == (l.a1.wrapping_add(41040_i64))) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_1cb820(&[(l.a1.wrapping_add(41040_i64))]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part4(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1020320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a97a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e8b330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v150 = (l.a1.wrapping_add(41048_i64));
            l.v151 = (80_i64.wrapping_mul((l.v99 as i64)));
            let _ = ((l.v150.wrapping_add(l.v151)), 15_i64);
            let _ = ((l.v150.wrapping_add((l.v151.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v150.wrapping_add((l.v151.wrapping_add(24_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v150.wrapping_add((l.v151.wrapping_add(32_i64)))), 0_i64);
            let _ = qmemcpy(&[(l.v150.wrapping_add((l.v151.wrapping_add(36_i64)))), l.src, 36_i64]);
            let _ = ((l.a1.wrapping_add(41056_i64)), ((l.v99 as i64).wrapping_add(1_i64)));
            let _ = sub_e8b330(&[l.dest]);
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v101 = 0_i64;
            l.v102 = ((l.v4 as i64).wrapping_add(32_i64));
            return Some(if (l.v100 == -1_i64) { 163 } else { 164 });
        }
        163 => {
            l.v101 = ((l.v4 as i64).wrapping_add(32_i64));
            return Some(164);
        }
        164 => {
            l.v103 = (0_i64.wrapping_add(1_i64));
            l.v225 = ((l.v4 as i64) as u64);
            l.v104 = ((l.v4 as i64).wrapping_add(24_i64));
            return Some(if (l.v100 != -1_i64) { 165 } else { 166 });
        }
        165 => {
            l.v104 = (0_i64.wrapping_add(1_i64));
            return Some(166);
        }
        166 => {
            return Some(if (l.v101 < 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(110);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if (l.v101 == 0_i64) { 170 } else { 172 });
        }
        170 => {
            l.v102 = 0_i64;
            return Some(174);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v123 = malloc(&[l.v101]);
            return Some(if (l.v123 != 0_i64) { 173 } else { 176 });
        }
        173 => {
            l.v103 = l.v123;
            let _ = memcpy(&[l.v123, l.v104, l.v101]);
            return Some(174);
        }
        174 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v102);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v103);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v102);
            l.v4 = ((l.v225 as i64) as u64);
            return Some(158);
        }
        175 => {
            return Some(176);
        }
        176 => {
            let _ = sub_16c973(&[1_i64, l.v102]);
            return Some(329);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = sub_1020320(&[(l.a1.wrapping_add(38448_i64)), (l.v4 as i64)]);
            let _ = sub_a97a50(&[(l.a1.wrapping_add(26296_i64)), (l.v4 as i64), (l.a1.wrapping_add(38448_i64))]);
            l.v110 = l.v226;
            return Some(if ((l.a1.wrapping_add(57440_i64)) != 2_i64) { 180 } else { 239 });
        }
        180 => {
            l.v111 = ((l.v4 as i64) as i32);
            return Some(if ((l.v111 as i64) == 91_i64) { 181 } else { 205 });
        }
        181 => {
            l.v116 = ((((l.v4 as i64).wrapping_add(328_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v116 as i64) {
                0_i64 => 183, /* unrecovered variant at 0x8a0ad0 */
                _ => 192, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v122 = (((l.v4 as i64).wrapping_add(344_i64)) as u64);
            return Some(if (((l.v4 as i64).wrapping_add(336_i64)) != 0_i64) { 184 } else { 185 });
        }
        184 => {
            l.v117 = ((l.v122 as i64) as f64);
            return Some(186);
        }
        185 => {
            l.v124 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v122 as i64), 0_i64]), 0_i64]) as i128);
            l.v117 = (((_mm_unpackhi_pd(&[(l.v124 as i64), (l.v124 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v124 as i64).wrapping_add(0_i64)))) as f64);
            return Some(186);
        }
        186 => {
            return Some(194);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v117 = (((l.v4 as i64).wrapping_add(336_i64)) as f64);
            return Some(194);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v117 = (((l.v4 as i64).wrapping_add(336_i64)) as f64);
            return Some(194);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(240);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v118 = fmin(&[fmax(&[(l.v117 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]);
            return Some(195);
        }
        195 => {
            l.v125 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v126 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(196);
        }
        196 => {
            return Some(if (l.v126 != 0_i64) { 197 } else { 203 });
        }
        197 => {
            l.v127 = (l.v125.wrapping_add(4616_i64));
            l.v126 = (l.v126 as i64).wrapping_sub(4616_i64);
            l.v15 = ((if ((l.v125.wrapping_add(9144_i64)) == l.v118) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v125 = (l.v125 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 198 } else { 202 });
        }
        198 => {
            l.v128 = (l.a1.wrapping_add(70040_i64));
            return Some(if ((l.v128.wrapping_add(16_i64)) != 0_i64) { 199 } else { 200 });
        }
        199 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part5(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_62c390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.v128.wrapping_add(16_i64)), -1_i64);
            let _ = sub_62c390(&[(l.v128.wrapping_add(24_i64)), l.v118, l.v126, l.v125, (l.v127.wrapping_add(3472_i64)), (l.v127.wrapping_add(3488_i64))]);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v128.wrapping_add(16_i64))]); 0_i64 });
            l.v110 = l.v226;
            return Some(240);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(196);
        }
        203 => {
            return Some(240);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if ((l.v111 as i64) == 44_i64) { 206 } else { 238 });
        }
        206 => {
            l.v112 = ((l.v4 as i64).wrapping_add(8_i64));
            return Some(if (l.v112 != 0_i64) { 207 } else { 237 });
        }
        207 => {
            return Some(if ((l.a1.wrapping_add(42672_i64)) == 1_i64) { 208 } else { 218 });
        }
        208 => {
            l.v113 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v114 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(209);
        }
        209 => {
            return Some(if (l.v114 != 0_i64) { 210 } else { 217 });
        }
        210 => {
            l.v115 = (l.v113.wrapping_add(4616_i64));
            l.v114 = (l.v114 as i64).wrapping_sub(4616_i64);
            l.v15 = ((if ((l.v113.wrapping_add(9144_i64)) == (l.a1.wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v113 = (l.v113 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 211 } else { 216 });
        }
        211 => {
            return Some(if (((l.v115.wrapping_add(4550_i64)) == 0_i64) && ((l.a1.wrapping_add(57409_i64)) == 0_i64)) { 212 } else { 214 });
        }
        212 => {
            return Some(240);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(220);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(209);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if ((l.a1.wrapping_add(57409_i64)) == 1_i64) { 219 } else { 236 });
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.v112.wrapping_add(152_i64)) != 1_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(240);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v118 = (l.v112.wrapping_add(156_i64));
            return Some(if ((l.a1.wrapping_add(43704_i64)) == 1_i64) { 224 } else { 234 });
        }
        224 => {
            l.v119 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v120 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(225);
        }
        225 => {
            return Some(if (l.v120 != 0_i64) { 226 } else { 233 });
        }
        226 => {
            l.v121 = (l.v119.wrapping_add(4616_i64));
            l.v120 = (l.v120 as i64).wrapping_sub(4616_i64);
            l.v15 = ((if ((l.v119.wrapping_add(9144_i64)) == l.v118) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v119 = (l.v119 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 227 } else { 232 });
        }
        227 => {
            return Some(if (((l.v121.wrapping_add(4546_i64)) != 0_i64) || ((l.v121.wrapping_add(4547_i64)) == 1_i64)) { 228 } else { 230 });
        }
        228 => {
            return Some(195);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(240);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(225);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(195);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part6(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_863ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_863ca0(&[l.a1, l.v110, (l.v4 as i64), (l.a4 as i64)]);
            l.v129 = (l.a1.wrapping_add(43640_i64));
            let _ = ((l.a1.wrapping_add(43640_i64)), 0_i64);
            return Some(if (l.v129 == 0_i64) { 241 } else { 243 });
        }
        241 => {
            return Some(505);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v225 = ((l.v4 as i64) as u64);
            l.v130 = (sub_b7f800(&[(l.v129.wrapping_add(624_i64))]) as f64);
            l.v131 = (l.v130 as i64);
            l.v12 = 0_i64;
            return Some(if ((l.v130 as i64) < ((0.0_f64).to_bits() as i64)) { 244 } else { 245 });
        }
        244 => {
            l.v131 = 0_i64;
            return Some(245);
        }
        245 => {
            l.v132 = -1_i64;
            return Some(if ((l.v130 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 246 } else { 247 });
        }
        246 => {
            l.v132 = l.v131;
            return Some(247);
        }
        247 => {
            l.v133 = (l.v132 as u64);
            return Some(if ((l.v130 as i64) < ((0.0_f64).to_bits() as i64)) { 248 } else { 249 });
        }
        248 => {
            l.v133 = (0_i64 as u64);
            return Some(249);
        }
        249 => {
            l.v134 = (((l.v130 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if (((((l.v130 as i64) & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) >= 1023_i64) { 250 } else { 251 });
        }
        250 => {
            l.v133 = (0_i64 as u64);
            return Some(251);
        }
        251 => {
            return Some(if ((l.v134 as i64) < 4503599627370495_i64) { 252 } else { 253 });
        }
        252 => {
            l.v133 = (l.v132 as u64);
            return Some(253);
        }
        253 => {
            return Some(if (fabs(&[(l.v130 as i64)]) == ((0.0_f64).to_bits() as i64)) { 254 } else { 255 });
        }
        254 => {
            l.v133 = (l.v132 as u64);
            return Some(255);
        }
        255 => {
            l.v135 = (l.v129.wrapping_add(904_i64));
            l.v136 = sub_b7cca0(&[(l.v129.wrapping_add(904_i64)), 0_i64, 12_i64, (l.v134 as i64), l.v131]);
            l.v224 = l.v129;
            l.v223 = ((l.v133 as i64) as u64);
            return Some(if (l.v136 != 0_i64) { 256 } else { 286 });
        }
        256 => {
            l.v137 = (5_i64 as u64);
            return Some(if ((l.v136 ^ -9223372036854775808_i64) < 10_i64) { 257 } else { 258 });
        }
        257 => {
            l.v137 = ((l.v136 ^ -9223372036854775808_i64) as u64);
            return Some(258);
        }
        258 => {
            return Some(match (l.v137 as i64) {
                0_i64 => 260, /* unrecovered variant at 0x8a0ad0 */
                _ => 283, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(276);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v12 = (l.v136.wrapping_add(8_i64));
            return Some(285);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v138 = ((l.v136.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v136.wrapping_add(8_i64)) != 0_i64) { 265 } else { 266 });
        }
        265 => {
            l.v140 = ((l.v138 as i64) as f64);
            return Some(267);
        }
        266 => {
            l.v139 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v138 as i64), 0_i64]), 0_i64]) as i128);
            l.v140 = (((_mm_unpackhi_pd(&[(l.v139 as i64), (l.v139 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v139 as i64).wrapping_add(0_i64)))) as f64);
            return Some(267);
        }
        267 => {
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | (((if ((l.v140 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(285);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(if ((l.v136.wrapping_add(8_i64)) != ((0.0_f64).to_bits() as i64)) { 270 } else { 272 });
        }
        270 => {
            return Some(278);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(276);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(if ((l.v136.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 275 } else { 277 });
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v12 = 0_i64;
            return Some(279);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(279);
        }
        279 => {
            return Some(285);
        }
        _ => None,
    }
}

// split-helper 8/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part7(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | (((if ((l.v136.wrapping_add(((8_i64.wrapping_mul((if (l.v136 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(285);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(285);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = ((l.a1.wrapping_add(57430_i64)), l.v12);
            l.v141 = malloc(&[2088_i64]);
            return Some(if (l.v141 == 0_i64) { 287 } else { 288 });
        }
        287 => {
            let _ = sub_16c986(&[8_i64, 2088_i64]);
            return Some(288);
        }
        288 => {
            l.v144 = l.v141;
            let _ = (l.v141, 1_i64);
            let _ = ((l.v141.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v141.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v141.wrapping_add(3_i64)), -1_i64);
            l.v145 = sub_b7cca0(&[(l.v129.wrapping_add(904_i64)), 0_i64, 4_i64, l.v142, l.v143]);
            return Some(if (l.v145 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(432);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if (l.v145 != -1_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(432);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v146 = (l.v145.wrapping_add(3_i64));
            return Some(if (l.v146 == 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(432);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v147 = (l.v145.wrapping_add(2_i64));
            l.v148 = (5_i64 as u64);
            return Some(if (((l.v224.wrapping_add(1064_i64)) ^ -9223372036854775808_i64) < 10_i64) { 298 } else { 299 });
        }
        298 => {
            l.v148 = (((l.v224.wrapping_add(1064_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(299);
        }
        299 => {
            return Some(match (l.v148 as i64) {
                0_i64 => 301, /* unrecovered variant at 0x8a0ad0 */
                _ => 553, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(317);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v149 = ((l.v224.wrapping_add(1072_i64)) as i8);
            return Some(320);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v152 = ((l.v224.wrapping_add(1080_i64)) as u64);
            return Some(if ((l.v224.wrapping_add(1072_i64)) != 0_i64) { 306 } else { 307 });
        }
        306 => {
            l.v154 = ((l.v152 as i64) as f64);
            return Some(308);
        }
        307 => {
            l.v153 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v152 as i64), 0_i64]), 0_i64]) as i128);
            l.v154 = (((_mm_unpackhi_pd(&[(l.v153 as i64), (l.v153 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v153 as i64).wrapping_add(0_i64)))) as f64);
            return Some(308);
        }
        308 => {
            l.v155 = ((if ((l.v154 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(551);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(if ((l.v224.wrapping_add(1072_i64)) != ((0.0_f64).to_bits() as i64)) { 311 } else { 313 });
        }
        311 => {
            return Some(319);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(317);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(if ((l.v224.wrapping_add(1072_i64)) == ((0.0_f64).to_bits() as i64)) { 316 } else { 318 });
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v215 = (0_i64 as i8);
            return Some(321);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v149 = (1_i64 as i8);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part8(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc80d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v215 = ((l.v149 as i64) as i8);
            return Some(321);
        }
        321 => {
            let _ = sub_5af260(&[l.src, l.v147, l.v146, 40_i64, 0_i64, 3_i64]);
            l.v156 = (l.src.wrapping_add(8_i64));
            let _ = sub_5af260(&[l.v237, (l.src.wrapping_add(8_i64)), (l.src.wrapping_add(16_i64)), 41_i64, 0_i64, 3_i64]);
            return Some(if (l.src != 0_i64) { 322 } else { 323 });
        }
        322 => {
            let _ = free(&[l.v156]);
            return Some(323);
        }
        323 => {
            let _ = (l.src, (l.v238 as i64));
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            l.v12 = (l.v238 as i64);
            let _ = ((l.src.wrapping_add(32_i64)), (l.v238 as i64));
            let _ = sub_5f3650(&[l.dest, l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 324 } else { 325 });
        }
        324 => {
            l.v174 = (l.dest.wrapping_add(1_i64));
            return Some(538);
        }
        325 => {
            l.v221 = (l.dest as i128);
            let _ = (l.n, l.v248);
            let _ = sub_a25b08(&[0_i64, (l.v221 as i64)]);
            let _ = sub_5946b0(&[(l.v221 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 326 } else { 537 });
        }
        326 => {
            let _ = qmemcpy(&[l.v235, (0_i64.wrapping_add(1_i64)), 31_i64]);
            let _ = (l.v239, (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v239.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v239);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 327 } else { 407 });
        }
        327 => {
            l.v157 = malloc(&[7_i64]);
            return Some(if (l.v157 == 0_i64) { 328 } else { 351 });
        }
        328 => {
            return Some(329);
        }
        329 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(330);
        }
        330 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(331);
        }
        331 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(match l.v209 {
                0_i64 => 333, /* unrecovered variant at 0x8a0ad0 */
                1_i64 => 335, /* unrecovered variant at 0x8a0ad0 */
                2_i64 => 337, /* unrecovered variant at 0x8a0ad0 */
                3_i64 => 345, /* unrecovered variant at 0x8a0ad0 */
                _ => 347, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.result = (0_i64 as u8);
            return Some(349);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.result = ((l.v209.wrapping_add(1_i64)) as u8);
            return Some(349);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v210 = (l.v209.wrapping_add(8_i64));
            return Some(if (l.v210 != 0_i64) { 338 } else { 342 });
        }
        338 => {
            return Some(if (l.v210 == 1_i64) { 339 } else { 340 });
        }
        339 => {
            l.v211 = ((l.v209.wrapping_add(16_i64)) as f64);
            return Some(341);
        }
        340 => {
            l.v211 = ((l.v209.wrapping_add(16_i64)) as f64);
            return Some(341);
        }
        341 => {
            l.result = ((if ((l.v211 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            return Some(343);
        }
        342 => {
            l.v212 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v209.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.result = ((if (((_mm_unpackhi_pd(&[(l.v212 as i64), (l.v212 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v212 as i64).wrapping_add(0_i64)))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            return Some(343);
        }
        343 => {
            return Some(349);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.result = ((if ((l.v209.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(349);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.result = (1_i64 as u8);
            return Some(349);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l._ret = ((l.result as i64) as u8);
            return None;
        }
        350 => {
            return Some(351);
        }
        351 => {
            let _ = ((l.v157.wrapping_add(3_i64)), 1919906913_i64);
            let _ = (l.v157, 1634038371_i64);
            let _ = ((l.v221 as i64), 7_i64);
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), l.v157);
            let _ = ((l.n.wrapping_add(0_i64)), 7_i64);
            l.v160 = sub_b7cca0(&[l.v135, 0_i64, 7_i64, l.v158, l.v159]);
            l.v161 = 0_i64;
            return Some(if (l.v160 == 0_i64) { 352 } else { 353 });
        }
        352 => {
            l.v160 = 0_i64;
            return Some(353);
        }
        353 => {
            let _ = sub_fc80d0(&[l.src, l.v160]);
            let _ = sub_5944d0(&[l.dest, (0_i64.wrapping_add(1_i64)), (l.v221 as i64), l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 354 } else { 355 });
        }
        354 => {
            let _ = sub_5946b0(&[l.dest]);
            return Some(355);
        }
        355 => {
            l.v162 = malloc(&[2_i64]);
            return Some(if (l.v162 == 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(330);
        }
        357 => {
            return Some(358);
        }
        358 => {
            let _ = (l.v162, 25705_i64);
            let _ = ((l.v221 as i64), 2_i64);
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), l.v162);
            let _ = ((l.n.wrapping_add(0_i64)), 2_i64);
            l.v165 = sub_b7cca0(&[l.v135, 0_i64, 2_i64, l.v163, l.v164]);
            return Some(if (l.v165 != 0_i64) { 359 } else { 360 });
        }
        359 => {
            l.v161 = l.v165;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part9(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc80d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_fc80d0(&[l.src, l.v161]);
            let _ = sub_5944d0(&[l.dest, (0_i64.wrapping_add(1_i64)), (l.v221 as i64), l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 361 } else { 362 });
        }
        361 => {
            let _ = sub_5946b0(&[l.dest]);
            return Some(362);
        }
        362 => {
            l.v166 = l.v12;
            l.v167 = malloc(&[5_i64]);
            return Some(if (l.v167 == 0_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(107);
        }
        364 => {
            return Some(365);
        }
        365 => {
            let _ = ((l.v167.wrapping_add(4_i64)), 77_i64);
            let _ = (l.v167, 1282629992_i64);
            let _ = ((l.v221 as i64), 5_i64);
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), l.v167);
            let _ = ((l.n.wrapping_add(0_i64)), 5_i64);
            l.v170 = (5_i64 as u64);
            l.v171 = sub_b7cca0(&[l.v135, 0_i64, 5_i64, l.v168, l.v169]);
            return Some(if (l.v171 != 0_i64) { 366 } else { 396 });
        }
        366 => {
            return Some(if ((l.v171 ^ -9223372036854775808_i64) < 10_i64) { 367 } else { 368 });
        }
        367 => {
            l.v170 = ((l.v171 ^ -9223372036854775808_i64) as u64);
            return Some(368);
        }
        368 => {
            return Some(match (l.v170 as i64) {
                0_i64 => 370, /* unrecovered variant at 0x8a0ad0 */
                _ => 393, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(397);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v172 = ((l.v171.wrapping_add(8_i64)) as i8);
            return Some(398);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v205 = ((l.v171.wrapping_add(16_i64)) as u64);
            l.v12 = l.v166;
            return Some(if ((l.v171.wrapping_add(8_i64)) != 0_i64) { 375 } else { 376 });
        }
        375 => {
            l.v207 = ((l.v205 as i64) as f64);
            return Some(377);
        }
        376 => {
            l.v206 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v205 as i64), 0_i64]), 0_i64]) as i128);
            l.v207 = (((_mm_unpackhi_pd(&[(l.v206 as i64), (l.v206 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v206 as i64).wrapping_add(0_i64)))) as f64);
            return Some(377);
        }
        377 => {
            l.v172 = ((if ((l.v207 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(395);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v12 = l.v166;
            return Some(if ((l.v171.wrapping_add(8_i64)) != ((0.0_f64).to_bits() as i64)) { 380 } else { 382 });
        }
        380 => {
            return Some(388);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(386);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v12 = l.v166;
            return Some(if ((l.v171.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 385 } else { 387 });
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.v172 = (0_i64 as i8);
            return Some(389);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v172 = (1_i64 as i8);
            return Some(389);
        }
        389 => {
            return Some(395);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v172 = ((if ((l.v171.wrapping_add(((8_i64.wrapping_mul((if (l.v171 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(398);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v172 = (1_i64 as i8);
            return Some(398);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(399);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v172 = (0_i64 as i8);
            return Some(398);
        }
        398 => {
            l.v12 = l.v166;
            return Some(399);
        }
        399 => {
            let _ = ((l.src.wrapping_add(1_i64)), (l.v172 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), 1_i64);
            let _ = sub_5944d0(&[l.dest, (0_i64.wrapping_add(1_i64)), (l.v221 as i64), l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part10(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5b3a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_5946b0(&[l.dest]);
            return Some(401);
        }
        401 => {
            l.v173 = malloc(&[8_i64]);
            return Some(if (l.v173 == 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(331);
        }
        403 => {
            return Some(404);
        }
        404 => {
            let _ = (l.v173, 7809639104528148079_i64);
            let _ = ((l.v221 as i64), 8_i64);
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), l.v173);
            let _ = ((l.n.wrapping_add(0_i64)), 8_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (l.v215 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), 1_i64);
            let _ = sub_5944d0(&[l.dest, (0_i64.wrapping_add(1_i64)), (l.v221 as i64), l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 405 } else { 406 });
        }
        405 => {
            let _ = sub_5946b0(&[l.dest]);
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            let _ = (l.v248, (0_i64.wrapping_add(2_i64)));
            let _ = (l.dest, 0_i64);
            let _ = sub_a5b3a0(&[l.src]);
            return Some(408);
        }
        408 => {
            return Some(if (l.v237 != 0_i64) { 409 } else { 410 });
        }
        409 => {
            let _ = free(&[l.v12]);
            return Some(410);
        }
        410 => {
            l.v176 = (l.v144.wrapping_add(3_i64));
            let _ = memcpy(&[l.dest, l.src, 2064_i64]);
            return Some(if (_InterlockedCompareExchange8(&[(l.v144.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 411 } else { 415 });
        }
        411 => {
            let _ = sub_209230(&[(l.v144.wrapping_add(2_i64))]);
            l.v177 = l.v176;
            return Some(if (l.v176 == -1_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(425);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(419);
        }
        415 => {
            l.v177 = l.v176;
            return Some(if (l.v176 == -1_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(425);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(if (l.v177 == 2_i64) { 420 } else { 423 });
        }
        420 => {
            return Some(if ((l.v144.wrapping_add(4_i64)) != 0_i64) { 421 } else { 422 });
        }
        421 => {
            let _ = free(&[(l.v144.wrapping_add(5_i64))]);
            return Some(422);
        }
        422 => {
            return Some(424);
        }
        423 => {
            let _ = sub_6e6820(&[(l.v144.wrapping_add(3_i64))]);
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            let _ = memcpy(&[(l.v144.wrapping_add(3_i64)), l.dest, 2064_i64]);
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v144.wrapping_add(16_i64)), 255_i64]) & 2_i64) != 0_i64) { 426 } else { 431 });
        }
        426 => {
            let _ = sub_208fc0(&[(l.v144.wrapping_add(2_i64))]);
            return Some(if (_InterlockedCompareExchange8(&[(l.v144.wrapping_add(16_i64)), 1_i64, 0_i64]) == 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(436);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(434);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v144.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(434);
        }
        434 => {
            let _ = sub_209230(&[(l.v144.wrapping_add(2_i64))]);
            return Some(435);
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v178 = ((l.v144.wrapping_add(6_i64)) as i32);
            l.v179 = (_InterlockedExchangeAdd8(&[(l.v144.wrapping_add(16_i64)), 255_i64]) as i8);
            l.v4 = ((l.v225 as i64) as u64);
            return Some(if ((l.v178 as i64) != -1_i64) { 437 } else { 441 });
        }
        437 => {
            return Some(if (((l.v179 as i64) & 2_i64) != 0_i64) { 438 } else { 439 });
        }
        438 => {
            let _ = sub_208fc0(&[(l.v144.wrapping_add(2_i64))]);
            return Some(439);
        }
        439 => {
            return Some(493);
        }
        _ => None,
    }
}

// split-helper 12/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part11(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(if (((l.v179 as i64) & 2_i64) != 0_i64) { 442 } else { 446 });
        }
        442 => {
            let _ = sub_208fc0(&[(l.v144.wrapping_add(2_i64))]);
            l.v208 = _InterlockedIncrement64(&[l.v144]);
            return Some(if ((((if (l.v208 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v184 as i64)) | (if (l.v208 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(105);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(450);
        }
        446 => {
            return Some(if (_InterlockedIncrement64(&[l.v144]) <= 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(105);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(if (0_i64 != 2_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = sub_18c3f0(&[]);
            return Some(452);
        }
        452 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v180 = 0_i64; (l.v180 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 453 } else { 454 });
        }
        453 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(454);
        }
        454 => {
            l.v10 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 455 } else { 459 });
        }
        455 => {
            l.v181 = 0_i64;
            l.v182 = malloc(&[0_i64]);
            return Some(if (l.v182 == 0_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(118);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v216 = l.v182;
            let _ = memcpy(&[l.v182, l.v181, (l.v10 as i64)]);
            return Some(460);
        }
        459 => {
            l.v216 = 1_i64;
            return Some(460);
        }
        460 => {
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 461 } else { 465 });
        }
        461 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(if (0_i64 == 2_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(471);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(469);
        }
        465 => {
            return Some(if (0_i64 == 2_i64) { 466 } else { 468 });
        }
        466 => {
            return Some(471);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            let _ = sub_1aa8c0(&[]);
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v183 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v183 == 0_i64) { 470 } else { 472 });
        }
        472 => {
            l.v184 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 == 1_i64) { 473 } else { 517 });
        }
        473 => {
            l.v185 = 0_i64;
            l.v186 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v186 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v184 as i64)) | (if (l.v186 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(105);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v187 = (l.v185.wrapping_add(98_i64));
            return Some(if (l.v187 != 0_i64) { 477 } else { 481 });
        }
        477 => {
            return Some(if (_InterlockedIncrement64(&[l.v187]) <= 0_i64) { 478 } else { 480 });
        }
        478 => {
            return Some(105);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part12(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75ed70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7f3ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8061f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_871f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a7ee0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v188 = ((l.v185.wrapping_add(49_i64)) as i128);
            return Some(482);
        }
        481 => {
            l.v188 = (0_i64 as i128);
            return Some(482);
        }
        482 => {
            l.v229 = ((l.v188 as i64) as i128);
            let _ = (l.src, 0_i64);
            l.v193 = (posix_memalign(&[l.src, 128_i64, 4096_i64]) as i32);
            l.v194 = 0_i64;
            l.v195 = l.src;
            return Some(if ((l.v193 as i64) == 0_i64) { 483 } else { 484 });
        }
        483 => {
            l.v194 = l.src;
            return Some(484);
        }
        484 => {
            return Some(if (l.v194 != 0_i64) { 485 } else { 516 });
        }
        485 => {
            let _ = (l.src, 204_i64);
            let _ = ((l.v195.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(32_i64)), l.v185);
            let _ = ((l.v195.wrapping_add(40_i64)), l.v183);
            let _ = ((l.v195.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(56_i64)), (l.v10 as i64));
            let _ = ((l.v195.wrapping_add(64_i64)), l.v216);
            let _ = ((l.v195.wrapping_add(72_i64)), (l.v10 as i64));
            let _ = ((l.v195.wrapping_add(80_i64)), l.v144);
            let _ = ((l.v195.wrapping_add(88_i64)), (l.v223 as i64));
            let _ = ((l.v195.wrapping_add(3936_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(3944_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(3960_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(3976_i64)), (l.v229 as i64));
            l.v196 = sub_5e7af0(&[(l.v185.wrapping_add(62_i64)), l.v195]);
            let _ = (l.src, l.v183);
            l.v197 = (l.v185.wrapping_add(96_i64));
            return Some(if (l.v197 != 0_i64) { 486 } else { 487 });
        }
        486 => {
            let _ = ({ let _ = (l.v197.wrapping_add((((((l.v185.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.src });
            return Some(487);
        }
        487 => {
            return Some(if (l.v196 != 0_i64) { 488 } else { 489 });
        }
        488 => {
            let _ = sub_19d2530(&[(l.v185.wrapping_add(16_i64)), l.v196, 0_i64]);
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v4 = ((l.v225 as i64) as u64);
            return Some(if (_InterlockedCompareExchange64(&[l.v194, 132_i64, 204_i64]) != 204_i64) { 491 } else { 492 });
        }
        491 => {
            let _ = l.v194;
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            let _ = ((l.a1.wrapping_add(85273_i64)), 3_i64);
            l.v202 = (l.a1.wrapping_add(83760_i64));
            return Some(if (l.v202 != 0_i64) { 494 } else { 497 });
        }
        494 => {
            let _ = sub_871f00(&[l.v202]);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(83768_i64))]) == 0_i64) { 495 } else { 496 });
        }
        495 => {
            let _ = sub_75ed70(&[(l.a1.wrapping_add(83768_i64))]);
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            let _ = ((l.a1.wrapping_add(83760_i64)), l.v224);
            let _ = ((l.a1.wrapping_add(83768_i64)), l.v144);
            let _ = sub_8a7ee0(&[l.a1]);
            return Some(if ((l.a1.wrapping_add(83760_i64)) == 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(505);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v203 = (l.a1.wrapping_add(83768_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v203.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 501 } else { 502 });
        }
        501 => {
            let _ = sub_209230(&[(l.v203.wrapping_add(16_i64))]);
            return Some(502);
        }
        502 => {
            l.v204 = (l.v203.wrapping_add(24_i64));
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v203.wrapping_add(16_i64)), 255_i64]) & 2_i64) != 0_i64) { 503 } else { 510 });
        }
        503 => {
            let _ = sub_208fc0(&[(l.v203.wrapping_add(16_i64))]);
            return Some(if (l.v204 == -1_i64) { 504 } else { 509 });
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(if ((l.v4 as i64) == 7_i64) { 506 } else { 507 });
        }
        506 => {
            let _ = sub_8061f0(&[l.a1, l.v226, (l.a4 as i64)]);
            return Some(507);
        }
        507 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(514);
        }
        510 => {
            return Some(if (l.v204 == -1_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(505);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            let _ = sub_7f3ae0(&[l.a1, l.v226, (l.a4 as i64)]);
            return Some(505);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(536);
        }
        517 => {
            l.v189 = 0_i64;
            l.v190 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v190 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v184 as i64)) | (if (l.v190 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 518 } else { 520 });
        }
        518 => {
            return Some(105);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part13(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v191 = (l.v189.wrapping_add(66_i64));
            return Some(if (l.v191 != 0_i64) { 521 } else { 525 });
        }
        521 => {
            return Some(if (_InterlockedIncrement64(&[l.v191]) <= 0_i64) { 522 } else { 524 });
        }
        522 => {
            return Some(105);
        }
        523 => {
            return Some(524);
        }
        524 => {
            l.v192 = ((l.v189.wrapping_add(33_i64)) as i128);
            return Some(526);
        }
        525 => {
            l.v192 = (0_i64 as i128);
            return Some(526);
        }
        526 => {
            l.v229 = ((l.v192 as i64) as i128);
            let _ = (l.src, 0_i64);
            l.v198 = (posix_memalign(&[l.src, 128_i64, 4096_i64]) as i32);
            l.v194 = 0_i64;
            l.v199 = l.src;
            return Some(if ((l.v198 as i64) == 0_i64) { 527 } else { 528 });
        }
        527 => {
            l.v194 = l.src;
            return Some(528);
        }
        528 => {
            return Some(if (l.v194 != 0_i64) { 529 } else { 535 });
        }
        529 => {
            let _ = (l.src, 204_i64);
            let _ = ((l.v199.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(32_i64)), l.v189);
            let _ = ((l.v199.wrapping_add(40_i64)), l.v183);
            let _ = ((l.v199.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(56_i64)), (l.v10 as i64));
            let _ = ((l.v199.wrapping_add(64_i64)), l.v216);
            let _ = ((l.v199.wrapping_add(72_i64)), (l.v10 as i64));
            let _ = ((l.v199.wrapping_add(80_i64)), l.v144);
            let _ = ((l.v199.wrapping_add(88_i64)), (l.v223 as i64));
            let _ = ((l.v199.wrapping_add(3936_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(3944_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(3960_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(3976_i64)), (l.v229 as i64));
            l.v200 = sub_5e7af0(&[(l.v189.wrapping_add(39_i64)), l.v199]);
            let _ = (l.src, l.v183);
            l.v201 = (l.v189.wrapping_add(64_i64));
            return Some(if (l.v201 != 0_i64) { 530 } else { 531 });
        }
        530 => {
            let _ = ({ let _ = (l.v201.wrapping_add((((((l.v189.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.src });
            return Some(531);
        }
        531 => {
            return Some(if (l.v200 != 0_i64) { 532 } else { 533 });
        }
        532 => {
            let _ = sub_19d4920(&[0_i64, l.v200]);
            return Some(533);
        }
        533 => {
            return Some(490);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = sub_16c986(&[128_i64, 4096_i64]);
            return Some(537);
        }
        537 => {
            l.v174 = (0_i64.wrapping_add(1_i64));
            return Some(538);
        }
        538 => {
            l.v236 = l.v174;
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v248.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 1610612768_i64);
            let _ = (l.src, l.dest);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            return Some(if (sub_1774c20(&[l.v236, l.src]) == 0_i64) { 539 } else { 548 });
        }
        539 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v248.wrapping_add(0_i64)));
            l.v221 = (l.dest as i128);
            return Some(if (l.v174 == (0_i64.wrapping_add(1_i64))) { 540 } else { 543 });
        }
        540 => {
            l.v175 = ((l.v174.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v175.wrapping_sub(2_i64)) >= 2_i64) && (l.v175 != 0_i64)) { 541 } else { 542 });
        }
        541 => {
            let _ = ((l.v174.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(542);
        }
        542 => {
            return Some(546);
        }
        543 => {
            return Some(if ((l.v174 == 0_i64) && ((l.v174.wrapping_add(2_i64)) != 0_i64)) { 544 } else { 545 });
        }
        544 => {
            let _ = free(&[(l.v174.wrapping_add(1_i64))]);
            return Some(545);
        }
        545 => {
            return Some(546);
        }
        546 => {
            let _ = free(&[l.v174]);
            let _ = (((l.v235.wrapping_add(2_i64)).wrapping_add(7_i64)), (l.n.wrapping_add(0_i64)));
            let _ = ((l.v235.wrapping_add(7_i64)), (l.v221 as i64));
            let _ = ((l.v239.wrapping_add(7_i64)), (l.v221 as i64));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v221 as i64));
            let _ = ((l.src.wrapping_add(24_i64)), (l.n.wrapping_add(0_i64)));
            let _ = (l.src, 2_i64);
            return Some(408);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(555);
        }
        549 => {
            return Some(550);
        }
        550 => {
            l.v155 = ((if ((l.v224.wrapping_add(((8_i64.wrapping_mul((if ((l.v224.wrapping_add(1064_i64)) == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1080_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(551);
        }
        551 => {
            l.v149 = ((if (l.v155 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(320);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v149 = (1_i64 as i8);
            return Some(320);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(556);
        }
        556 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v220 as i64), 0_i64, 0_i64]);
            return Some(557);
        }
        557 => {
            return Some(if ((l.a1.wrapping_add(57434_i64)) == 1_i64) { 558 } else { 597 });
        }
        558 => {
            l.v18 = ((l.v4 as i64).wrapping_add(8_i64));
            l.v19 = (l.v18.wrapping_add(1384_i64));
            l.v20 = (5_i64 as u64);
            return Some(if ((l.v19 ^ -9223372036854775808_i64) < 10_i64) { 559 } else { 560 });
        }
        559 => {
            l.v20 = ((l.v19 ^ -9223372036854775808_i64) as u64);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part14(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a3540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(match (l.v20 as i64) {
                0_i64 => 562, /* unrecovered variant at 0x8a0ad0 */
                _ => 592, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        561 => {
            return Some(562);
        }
        562 => {
            return Some(598);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(if ((l.v18.wrapping_add(1392_i64)) == 0_i64) { 565 } else { 567 });
        }
        565 => {
            return Some(598);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(593);
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.v31 = ((l.v18.wrapping_add(1400_i64)) as u64);
            return Some(if ((l.v18.wrapping_add(1392_i64)) != 0_i64) { 570 } else { 571 });
        }
        570 => {
            l.v33 = ((l.v31 as i64) as f64);
            return Some(572);
        }
        571 => {
            l.v32 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v31 as i64), 0_i64]), 0_i64]) as i128);
            l.v33 = (((_mm_unpackhi_pd(&[(l.v32 as i64), (l.v32 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v32 as i64).wrapping_add(0_i64)))) as f64);
            return Some(572);
        }
        572 => {
            return Some(if ((l.v33 as i64) == ((0.0_f64).to_bits() as i64)) { 573 } else { 575 });
        }
        573 => {
            return Some(598);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(593);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(if ((l.v18.wrapping_add(1392_i64)) == ((0.0_f64).to_bits() as i64)) { 578 } else { 580 });
        }
        578 => {
            return Some(598);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(593);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(if ((l.v18.wrapping_add(1392_i64)) != ((0.0_f64).to_bits() as i64)) { 583 } else { 585 });
        }
        583 => {
            return Some(593);
        }
        584 => {
            return Some(585);
        }
        585 => {
            return Some(598);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(if ((l.v18.wrapping_add(((8_i64.wrapping_mul((if (l.v19 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1400_i64)))) == 0_i64) { 588 } else { 590 });
        }
        588 => {
            return Some(598);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(593);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(593);
        }
        593 => {
            let _ = ((l.a1.wrapping_add(57434_i64)), 0_i64);
            let _ = (l.src, 4_i64);
            let _ = sub_b47780(&[(l.a1.wrapping_add(84064_i64)), l.src]);
            return Some(595);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if (((l.a1.wrapping_add(20053_i64)) == 1_i64) && ((l.a1.wrapping_add(25497_i64)) != 0_i64)) { 599 } else { 603 });
        }
        599 => {
            let _ = sub_8a3540(&[l.src, (l.v4 as i64)]);
            return Some(if ((l.a1.wrapping_add(56624_i64)) != 255_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part15(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_104ffb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = sub_8719c0(&[(l.a1.wrapping_add(56624_i64))]);
            return Some(601);
        }
        601 => {
            let _ = memcpy(&[(l.a1.wrapping_add(56624_i64)), l.src, 408_i64]);
            let _ = ((l.a1.wrapping_add(26084_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(19728_i64)), 1_i64);
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        602 => {
            return Some(603);
        }
        603 => {
            return Some(if ((l.a1.wrapping_add(56624_i64)) != 255_i64) { 604 } else { 605 });
        }
        604 => {
            let _ = sub_8719c0(&[(l.a1.wrapping_add(56624_i64))]);
            return Some(605);
        }
        605 => {
            let _ = ((l.a1.wrapping_add(56624_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(26084_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(24787_i64)) != 0_i64) { 606 } else { 673 });
        }
        606 => {
            l.v23 = ((l.v4 as i64).wrapping_add(8_i64));
            l.v24 = (l.v23.wrapping_add(1384_i64));
            l.v25 = (5_i64 as u64);
            return Some(if ((l.v24 ^ -9223372036854775808_i64) < 10_i64) { 607 } else { 608 });
        }
        607 => {
            l.v25 = ((l.v24 ^ -9223372036854775808_i64) as u64);
            return Some(608);
        }
        608 => {
            return Some(match (l.v25 as i64) {
                0_i64 => 610, /* unrecovered variant at 0x8a0ad0 */
                _ => 633, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(626);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v26 = ((l.v23.wrapping_add(1392_i64)) as i8);
            return Some(635);
        }
        613 => {
            return Some(614);
        }
        614 => {
            l.v70 = ((l.v23.wrapping_add(1400_i64)) as u64);
            return Some(if ((l.v23.wrapping_add(1392_i64)) != 0_i64) { 615 } else { 616 });
        }
        615 => {
            l.v72 = ((l.v70 as i64) as f64);
            return Some(617);
        }
        616 => {
            l.v71 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v70 as i64), 0_i64]), 0_i64]) as i128);
            l.v72 = (((_mm_unpackhi_pd(&[(l.v71 as i64), (l.v71 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v71 as i64).wrapping_add(0_i64)))) as f64);
            return Some(617);
        }
        617 => {
            l.v26 = ((if ((l.v72 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(635);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(if ((l.v23.wrapping_add(1392_i64)) != ((0.0_f64).to_bits() as i64)) { 620 } else { 622 });
        }
        620 => {
            return Some(628);
        }
        621 => {
            return Some(622);
        }
        622 => {
            return Some(626);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(if ((l.v23.wrapping_add(1392_i64)) == ((0.0_f64).to_bits() as i64)) { 625 } else { 627 });
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v26 = (0_i64 as i8);
            return Some(629);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v26 = (1_i64 as i8);
            return Some(629);
        }
        629 => {
            return Some(635);
        }
        630 => {
            return Some(631);
        }
        631 => {
            l.v26 = ((if ((l.v23.wrapping_add(((8_i64.wrapping_mul((if (l.v24 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1400_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(635);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v26 = (1_i64 as i8);
            return Some(635);
        }
        634 => {
            return Some(635);
        }
        635 => {
            let _ = ((((l.v235.wrapping_add(0_i64)) as u8) as i64), (l.v26 as i64));
            l.v93 = ((l.a1.wrapping_add(57435_i64)) as u8);
            let _ = ((l.a1.wrapping_add(57435_i64)), (l.v26 as i64));
            return Some(if ((l.a1.wrapping_add(57440_i64)) == 2_i64) { 636 } else { 641 });
        }
        636 => {
            return Some(if (((l.v93 as i64) | ((l.v26 as i64) ^ 1_i64)) != 0_i64) { 637 } else { 640 });
        }
        637 => {
            return Some(638);
        }
        638 => {
            let _ = sub_104ffb0(&[(l.a1.wrapping_add(40312_i64))]);
            l.v6 = ((((((l.v6 as i64) >> 8) << 8) | (((l.v4 as i64) as u8) as i64))) as i32);
            return Some(125);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part16(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1779590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b44e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(665);
        }
        641 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.v235);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            l.v94 = (l.src as i128);
            let _ = sub_631200(&[l.src, (l.a1.wrapping_add(57440_i64)), (l.src.wrapping_add(8_i64)), (l.src.wrapping_add(16_i64))]);
            return Some(if (l.src > 0_i64) { 642 } else { 643 });
        }
        642 => {
            let _ = free(&[(l.src.wrapping_add(8_i64))]);
            return Some(643);
        }
        643 => {
            return Some(if ((l.v94 as i64) != 0_i64) { 644 } else { 645 });
        }
        644 => {
            let _ = free(&[((l.v94 as i64).wrapping_add(1_i64))]);
            return Some(645);
        }
        645 => {
            return Some(if (((l.v93 as i64) != 0_i64) || ((((l.v235.wrapping_add(0_i64)) as u8) as i64) == 0_i64)) { 646 } else { 648 });
        }
        646 => {
            return Some(638);
        }
        647 => {
            return Some(648);
        }
        648 => {
            let _ = sub_631200(&[l.src, (l.a1.wrapping_add(57440_i64)), 0_i64, 30_i64]);
            return Some(if (l.src > 0_i64) { 649 } else { 650 });
        }
        649 => {
            let _ = free(&[(l.src.wrapping_add(8_i64))]);
            return Some(650);
        }
        650 => {
            let _ = sub_a59070(&[0_i64, 0_i64, 21_i64, 8_i64, 0_i64]);
            l.v95 = (0_i64.wrapping_add(1_i64));
            let _ = sub_1779590(&[l.src, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = ((l.v221 as i64), 0_i64);
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v248.wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), (l.v221 as i64));
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.src, l.dest]) != 0_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(556);
        }
        652 => {
            return Some(653);
        }
        653 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.n.wrapping_add(0_i64)));
            let _ = (0_i64, (l.v221 as i64));
            let _ = sub_5946b0(&[l.src]);
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 654 } else { 655 });
        }
        654 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(655);
        }
        655 => {
            l.v96 = (l.src.wrapping_add(8_i64));
            let _ = sub_631200(&[l.dest, (l.a1.wrapping_add(57440_i64)), (l.src.wrapping_add(8_i64)), (l.src.wrapping_add(16_i64))]);
            return Some(if ((l.dest.wrapping_add(0_i64)) > 0_i64) { 656 } else { 657 });
        }
        656 => {
            let _ = free(&[(l.dest.wrapping_add(1_i64))]);
            return Some(657);
        }
        657 => {
            return Some(if (l.src != 0_i64) { 658 } else { 659 });
        }
        658 => {
            let _ = free(&[l.v96]);
            return Some(659);
        }
        659 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 660 } else { 661 });
        }
        660 => {
            let _ = free(&[l.v95]);
            return Some(661);
        }
        661 => {
            return Some(if ((((l.v235.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 662 } else { 664 });
        }
        662 => {
            return Some(638);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(if (0_i64 > 2_i64) { 666 } else { 671 });
        }
        666 => {
            l.v241 = 3_i64;
            l.v242 = 0_i64;
            l.v243 = 21_i64;
            l.v245 = 0_i64;
            l.v246 = 39_i64;
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 21_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 33_i64);
            l.v244 = 425201762305_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 667 } else { 668 });
        }
        667 => {
            let _ = (0_i64, 0_i64);
            return Some(668);
        }
        668 => {
            l.v98 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 669 } else { 670 });
        }
        669 => {
            l.v98 = 0_i64;
            return Some(670);
        }
        670 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v98, l.src]); 0_i64 });
            return Some(671);
        }
        671 => {
            return Some(638);
        }
        672 => {
            return Some(673);
        }
        673 => {
            let _ = ((l.a1.wrapping_add(84483_i64)), 1_i64);
            l.v27 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v27 != -1_i64) { 674 } else { 686 });
        }
        674 => {
            let _ = ((l.a1.wrapping_add(84481_i64)), 1_i64);
            l.v28 = (l.a1.wrapping_add(84072_i64));
            let _ = ((l.src.wrapping_add(16_i64)), -1_i64);
            let _ = ((l.src.wrapping_add(0_i64)), 1_i64);
            let _ = sub_b44e90(&[l.dest, l.v27, l.v28, l.src]);
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 2_i64) { 675 } else { 685 });
        }
        675 => {
            return Some(if ((((l.dest.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 676 } else { 680 });
        }
        676 => {
            return Some(if ((l.v248.wrapping_add(0_i64)) > 0_i64) { 677 } else { 679 });
        }
        677 => {
            l.v29 = (l.v248.wrapping_add(1_i64));
            return Some(682);
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(684);
        }
        _ => None,
    }
}

// split-helper 18/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part17(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_829180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b485c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(if ((l.dest.wrapping_add(1_i64)) != 0_i64) { 681 } else { 683 });
        }
        681 => {
            l.v29 = l.v248;
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            let _ = sub_b485c0(&[(0_i64.wrapping_add(l.a1))]);
            let _ = ((l.a1.wrapping_add(50992_i64)), 0_i64);
            let _ = sub_829180(&[l.a1]);
            let _ = ((l.a1.wrapping_add(85273_i64)), 0_i64);
            return Some(if (((l.a1.wrapping_add(57440_i64)) == 2_i64) && ((l.a1.wrapping_add(24788_i64)) != 0_i64)) { 687 } else { 728 });
        }
        687 => {
            return Some(if ((l.a1.wrapping_add(25024_i64)) != -1_i64) { 688 } else { 727 });
        }
        688 => {
            let _ = sub_30da80(&[l.src, (l.a1.wrapping_add(25032_i64)), (l.a1.wrapping_add(25040_i64))]);
            l.v66 = l.src;
            return Some(if (l.src != -1_i64) { 689 } else { 726 });
        }
        689 => {
            l.v67 = ((l.v4 as i64) as u64);
            l.v68 = (l.src.wrapping_add(8_i64));
            return Some(match (l.src.wrapping_add(16_i64)) {
                14_i64 => 691, /* unrecovered variant at 0x8a0ad0 */
                19_i64 => 696, /* unrecovered variant at 0x8a0ad0 */
                21_i64 => 701, /* unrecovered variant at 0x8a0ad0 */
                26_i64 => 706, /* unrecovered variant at 0x8a0ad0 */
                _ => 715, /* unrecovered default arm at 0x8a0ad0 */
            });
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(if (bcmp(&[0_i64, (l.src.wrapping_add(8_i64)), 14_i64]) != 0_i64) { 692 } else { 694 });
        }
        692 => {
            return Some(716);
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(710);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(if (bcmp(&[0_i64, (l.src.wrapping_add(8_i64)), 19_i64]) == 0_i64) { 697 } else { 699 });
        }
        697 => {
            return Some(710);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(716);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(if (bcmp(&[0_i64, (l.src.wrapping_add(8_i64)), 21_i64]) != 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(716);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(710);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(if (bcmp(&[0_i64, (l.src.wrapping_add(8_i64)), 26_i64]) != 0_i64) { 707 } else { 709 });
        }
        707 => {
            return Some(716);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v69 = (1_i64 as i8);
            return Some(if (l.v66 == 0_i64) { 711 } else { 713 });
        }
        711 => {
            return Some(720);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(718);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v69 = (0_i64 as i8);
            return Some(if (l.v66 != 0_i64) { 717 } else { 719 });
        }
        717 => {
            return Some(718);
        }
        718 => {
            let _ = free(&[l.v68]);
            return Some(719);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/19 | addr=0x8a0ad0 | source=crates/kr-app/src/cheat_js.rs:521 | blocks=720..734
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8a0ad0_part18(l: &mut Locals8A0AD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v15 = ((if ((l.v69 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v4 = ((l.v67 as i64) as u64);
            return Some(if ((l.v15 as i64) != 0_i64) { 721 } else { 723 });
        }
        721 => {
            return Some(725);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(727);
        }
        727 => {
            let _ = sub_89e570(&[l.a1, l.v226, 0_i64, 0_i64, 9_i64]);
            return Some(728);
        }
        728 => {
            l._ret = (sub_8719c0(&[(l.v4 as i64)]) as u8);
            return None;
        }
        729 => {
            return Some(730);
        }
        730 => {
            let _ = memcpy(&[l.src, l.a3, 408_i64]);
            l.v21 = (l.a1.wrapping_add(55464_i64));
            return Some(if (l.v21 == (l.a1.wrapping_add(55448_i64))) { 731 } else { 732 });
        }
        731 => {
            let _ = sub_18d700(&[(l.a1.wrapping_add(55448_i64))]);
            return Some(732);
        }
        732 => {
            l.result = (memcpy(&[((l.a1.wrapping_add(55456_i64)).wrapping_add((408_i64.wrapping_mul(l.v21)))), l.src, 408_i64]) as u8);
            let _ = ((l.a1.wrapping_add(55464_i64)), (l.v21.wrapping_add(1_i64)));
            l._ret = ((l.result as i64) as u8);
            return None;
        }
        733 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8a0ad0 | size=10071B | source=crates/kr-app/src/cheat_js.rs:521
// attributed_module=kr_app::cheat_js | attr_crate=kr-app | attr_source=crates/kr-app/src/cheat_js.rs:182 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8a0ad0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) -> u8 {
    let mut l = Locals8A0AD0 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i64,
        n: 0_i64,
        result: 0_u8,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i32,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0.0_f64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0.0_f64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_u64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0.0_f64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i8,
        v15: false,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_i128,
        v154: 0.0_f64,
        v155: false,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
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
        v17: 0_i128,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i8,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i32,
        v179: 0_i8,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: false,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i32,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i32,
        v199: 0_i64,
        v20: 0_u64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_i128,
        v207: 0.0_f64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0_i128,
        v213: 0_i32,
        v214: 0_i64,
        v215: 0_i8,
        v216: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v220: 0_i8,
        v221: 0_i128,
        v223: 0_u64,
        v224: 0_i64,
        v225: 0_u64,
        v226: 0_i64,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_u32,
        v231: 0_i32,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i128,
        v239: 0_i64,
        v24: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v248: 0_i64,
        v25: 0_u64,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i128,
        v33: 0.0_f64,
        v34: 0_i32,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_u32,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u32,
        v51: 0_u64,
        v52: 0_u32,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i32,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i32,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_u64,
        v71: 0_i128,
        v72: 0.0_f64,
        v73: 0_i32,
        v74: 0_i32,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i8,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_u8,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v98: 0_i64,
        v99: 0_u64,
        _ret: 0_u8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8a0ad0_part0(&mut l, _pc),
            1 => sub_8a0ad0_part1(&mut l, _pc),
            2 => sub_8a0ad0_part2(&mut l, _pc),
            3 => sub_8a0ad0_part3(&mut l, _pc),
            4 => sub_8a0ad0_part4(&mut l, _pc),
            5 => sub_8a0ad0_part5(&mut l, _pc),
            6 => sub_8a0ad0_part6(&mut l, _pc),
            7 => sub_8a0ad0_part7(&mut l, _pc),
            8 => sub_8a0ad0_part8(&mut l, _pc),
            9 => sub_8a0ad0_part9(&mut l, _pc),
            10 => sub_8a0ad0_part10(&mut l, _pc),
            11 => sub_8a0ad0_part11(&mut l, _pc),
            12 => sub_8a0ad0_part12(&mut l, _pc),
            13 => sub_8a0ad0_part13(&mut l, _pc),
            14 => sub_8a0ad0_part14(&mut l, _pc),
            15 => sub_8a0ad0_part15(&mut l, _pc),
            16 => sub_8a0ad0_part16(&mut l, _pc),
            17 => sub_8a0ad0_part17(&mut l, _pc),
            18 => sub_8a0ad0_part18(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x59f560 | size=276B | source=crates/kr-app/src/cheat_js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_59f560(mut a1: i64) {
    #[allow(non_snake_case)]
    let free = |ptr: *mut u8, cap: usize, elem_size: usize, align: usize| unsafe {
        if cap != 0 && !ptr.is_null() {
            let layout = std::alloc::Layout::from_size_align(cap * elem_size, align)
                .expect("invalid dealloc layout");
            std::alloc::dealloc(ptr, layout);
        }
    };
    unsafe {
        let hdr = a1 as usize as *const u64;
        let ptr = *hdr.add(1) as usize as *mut u8;
        let v8 = *hdr.add(2) as usize;
        if v8 != 0 {
            let mut i: usize = 0;
            while i != v8 {
                let v2 = ptr.add(168 * i) as *const u64;
                if *v2.add(0) != 0 {
                    free(*v2.add(1) as usize as *mut u8, *v2.add(0) as usize, 1, 1);
                }
                if *v2.add(3) != 0 {
                    free(*v2.add(4) as usize as *mut u8, *v2.add(3) as usize, 1, 1);
                }
                if *v2.add(6) != 0 {
                    free(*v2.add(7) as usize as *mut u8, *v2.add(6) as usize, 1, 1);
                }
                let v3 = *v2.add(10) as usize as *mut u64;
                let mut v4 = *v2.add(11) as usize;
                if v4 != 0 {
                    let mut v5 = v3.add(2);
                    while v4 != 0 {
                        let inner_cap = *v5.sub(1) as usize;
                        if inner_cap != 0 {
                            free(*v5 as usize as *mut u8, inner_cap, 1, 1);
                        }
                        v5 = v5.add(4);
                        v4 -= 1;
                    }
                }
                if *v2.add(9) != 0 {
                    free(v3 as *mut u8, *v2.add(9) as usize, 32, 8);
                }
                if *v2.add(12) != 0 {
                    free(*v2.add(13) as usize as *mut u8, *v2.add(12) as usize, 1, 1);
                }
                i += 1;
            }
        }
        if *hdr.add(0) != 0 {
            free(ptr, *hdr.add(0) as usize, 168, 8);
        }
    }
}

#[cfg(test)]
mod cheat_js_lifted_tests {
    use super::*;

    fn alloc_bytes(n: usize) -> (u64, u64) {
        let layout = std::alloc::Layout::from_size_align(n, 1).unwrap();
        let p = unsafe { std::alloc::alloc_zeroed(layout) };
        assert!(!p.is_null());
        (n as u64, p as usize as u64)
    }

    #[test]
    fn test_0x59f560_drops_nested_record_vec() {
        // Allocate one 168-byte record with 4 byte buffers and 1 nested 32-byte entry vec.
        let inner_layout = std::alloc::Layout::from_size_align(32, 8).unwrap();
        let inner_ptr = unsafe { std::alloc::alloc_zeroed(inner_layout) } as *mut u64;
        let (ic, ip) = alloc_bytes(16);
        unsafe {
            *inner_ptr.add(1) = ic;
            *inner_ptr.add(2) = ip;
        }

        let rec_layout = std::alloc::Layout::from_size_align(168, 8).unwrap();
        let rec_ptr = unsafe { std::alloc::alloc_zeroed(rec_layout) } as *mut u64;
        let (c0, p0) = alloc_bytes(8);
        let (c1, p1) = alloc_bytes(12);
        let (c2, p2) = alloc_bytes(4);
        let (c3, p3) = alloc_bytes(20);
        unsafe {
            *rec_ptr.add(0) = c0;
            *rec_ptr.add(1) = p0;
            *rec_ptr.add(3) = c1;
            *rec_ptr.add(4) = p1;
            *rec_ptr.add(6) = c2;
            *rec_ptr.add(7) = p2;
            *rec_ptr.add(9) = 1;
            *rec_ptr.add(10) = inner_ptr as usize as u64;
            *rec_ptr.add(11) = 1;
            *rec_ptr.add(12) = c3;
            *rec_ptr.add(13) = p3;
        }

        let hdr = [1_u64, rec_ptr as usize as u64, 1_u64];
        sub_59f560(&hdr as *const [u64; 3] as usize as i64);

        // Empty vec is a no-op.
        let empty = [0_u64, 0_u64, 0_u64];
        sub_59f560(&empty as *const [u64; 3] as usize as i64);
    }
}

// evidence=ida-playable | addr=0x5a4150 | size=231B | source=crates/kr-app/src/cheat_js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a4150(mut a1: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u8 = 0_u8;
    let mut v5: bool = false;
    let mut v6: i8 = 0_i8;
    let mut v7: bool = false;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10b97c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                ptr = (a1.wrapping_add(1_i64));
                v2 = (a1.wrapping_add(2_i64));
                _pc = if (v2 != 0_i64) { 1 } else { 38 };
            }
            1 => {
                v3 = (a1.wrapping_add(1_i64));
                _pc = 2;
            }
            2 => {
                v4 = ((v3.wrapping_add(39_i64)) as u8);
                v5 = ((if ((v4 as i64) < 218_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v6 = (((v4 as i64).wrapping_add(38_i64)) as i8);
                _pc = if ((v5 as i64) != 0_i64) { 3 } else { 4 };
            }
            3 => {
                v6 = (1_i64 as i8);
                _pc = 4;
            }
            4 => {
                _pc = match (v6 as i64) {
                    0_i64 => 6, /* unrecovered variant at 0x5a4150 */
                    1_i64 => 21, /* unrecovered variant at 0x5a4150 */
                    _ => 29, /* unrecovered default arm at 0x5a4150 */
                };
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = match v3 {
                    0_i64 => 8, /* unrecovered variant at 0x5a4150 */
                    1_i64 => 9, /* unrecovered variant at 0x5a4150 */
                    2_i64 => 10, /* unrecovered variant at 0x5a4150 */
                    3_i64 => 11, /* unrecovered variant at 0x5a4150 */
                    4_i64 => 12, /* unrecovered variant at 0x5a4150 */
                    8_i64 => 13, /* unrecovered variant at 0x5a4150 */
                    _ => 17, /* unrecovered default arm at 0x5a4150 */
                };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((v3.wrapping_add(31_i64)) == 216_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = free(&[(v3.wrapping_add(8_i64))]);
                _pc = 15;
            }
            15 => {
                _pc = 19;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 36;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 35;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((v3.wrapping_add(39_i64)) != 216_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 30;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = free(&[(v3.wrapping_add(16_i64))]);
                v7 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v7 as i64) != 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 32;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 35;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v7 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v7 as i64) != 0_i64) { 31 } else { 33 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = sub_10b97c0(&[v3]);
                _pc = 33;
            }
            33 => {
                _pc = 35;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v3 = (v3 as i64).wrapping_add(40_i64);
                v2 = (v2 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v2 != 0_i64) { 2 } else { 37 };
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = if (a1 != 0_i64) { 39 } else { 40 };
            }
            39 => {
                let _ = free(&[ptr]);
                _pc = 40;
            }
            40 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x5a4240 | size=640B | source=crates/kr-app/src/cheat_js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a4240(mut a1: i64) {
    let mut ptr: i64 = 0_i64;
    let mut ptra: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i32 = 0_i32;
    let mut v17: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a4240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a44c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a5920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = a1;
                _pc = if (a1 <= 3_i64) { 1 } else { 18 };
            }
            1 => {
                _pc = if (v1 != 0_i64) { 2 } else { 17 };
            }
            2 => {
                v11 = (a1.wrapping_add(1_i64));
                v12 = 0_i64;
                v23 = v11;
                v21 = v1;
                _pc = 3;
            }
            3 => {
                v13 = (v11.wrapping_add((11_i64.wrapping_mul(v12))));
                _pc = if ((v13.wrapping_add(10_i64)) >= 5_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = free(&[(v13.wrapping_add(8_i64))]);
                _pc = 5;
            }
            5 => {
                let _ = sub_5a5920(&[v13]);
                ptra = (v13.wrapping_add(4_i64));
                v14 = (v13.wrapping_add(5_i64));
                _pc = if (v14 != 0_i64) { 6 } else { 13 };
            }
            6 => {
                v15 = (ptra.wrapping_add(3_i64));
                _pc = 7;
            }
            7 => {
                v16 = ((v15.wrapping_sub(6_i64)) as i32);
                _pc = if (((v16 as i64) == 12_i64) || (((v16 as i64) == 13_i64) || ((v16 as i64) == 14_i64))) { 8 } else { 11 };
            }
            8 => {
                v17 = (v15.wrapping_sub(1_i64));
                let _ = sub_5a44c0(&[v17, v15]);
                _pc = if ((v15.wrapping_sub(2_i64)) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = free(&[v17]);
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v15 = (v15 as i64).wrapping_add(4_i64);
                v14 = (v14 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v14 != 0_i64) { 7 } else { 12 };
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((v13.wrapping_add(3_i64)) != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = free(&[ptra]);
                _pc = 15;
            }
            15 => {
                v12 = (v12 as i64).wrapping_add(1_i64) as i64;
                v11 = v23;
                _pc = if (v12 != v21) { 3 } else { 16 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 59;
            }
            18 => {
                v24 = (a1.wrapping_add(1_i64));
                v25 = (a1.wrapping_add(2_i64));
                _pc = if (v25 != 0_i64) { 19 } else { 57 };
            }
            19 => {
                v2 = 0_i64;
                _pc = 20;
            }
            20 => {
                _pc = if true { 21 } else { 33 };
            }
            21 => {
                v20 = v2;
                v3 = (v24.wrapping_add((88_i64.wrapping_mul(v2))));
                _pc = if ((v3.wrapping_add(10_i64)) >= 5_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = free(&[(v3.wrapping_add(8_i64))]);
                _pc = 23;
            }
            23 => {
                let _ = sub_5a5920(&[v3]);
                v4 = (v3.wrapping_add(4_i64));
                v26 = v3;
                v5 = (v3.wrapping_add(5_i64));
                _pc = if (v5 != 0_i64) { 24 } else { 26 };
            }
            24 => {
                _pc = 33;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = if ((v26.wrapping_add(3_i64)) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[v4]);
                _pc = 29;
            }
            29 => {
                v2 = (v20.wrapping_add(1_i64));
                _pc = if ((v20.wrapping_add(1_i64)) == v25) { 30 } else { 32 };
            }
            30 => {
                _pc = 58;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 20;
            }
            33 => {
                v6 = 0_i64;
                ptr = v4;
                v22 = v5;
                _pc = 34;
            }
            34 => {
                _pc = if true { 35 } else { 56 };
            }
            35 => {
                _pc = if (((v4.wrapping_add((32_i64.wrapping_mul(v6)))).wrapping_sub(12_i64)) <= 2_i64) { 36 } else { 52 };
            }
            36 => {
                v7 = (v4.wrapping_add((32_i64.wrapping_mul(v6))));
                v8 = (v7.wrapping_add(2_i64));
                v9 = (v7.wrapping_add(3_i64));
                _pc = if (v9 != 0_i64) { 37 } else { 49 };
            }
            37 => {
                v10 = (v7.wrapping_add(2_i64));
                _pc = 38;
            }
            38 => {
                let _ = sub_5a4240(&[(v10.wrapping_add(32_i64))]);
                _pc = if ((v10.wrapping_add(320_i64)) >= 3_i64) { 39 } else { 43 };
            }
            39 => {
                let _ = free(&[(v10.wrapping_add(304_i64))]);
                _pc = if (v10 >= 7_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 41;
            }
            41 => {
                let _ = free(&[(v10.wrapping_add(8_i64))]);
                _pc = 42;
            }
            42 => {
                _pc = 47;
            }
            43 => {
                _pc = if (v10 >= 7_i64) { 44 } else { 46 };
            }
            44 => {
                _pc = 41;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v10 = (v10 as i64).wrapping_add(336_i64);
                v9 = (v9 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v9 != 0_i64) { 38 } else { 48 };
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v4 = ptr;
                v5 = v22;
                _pc = if ((v7.wrapping_add(1_i64)) != 0_i64) { 50 } else { 51 };
            }
            50 => {
                let _ = free(&[v8]);
                _pc = 51;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                _pc = if (0_i64 == v5) { 53 } else { 55 };
            }
            53 => {
                _pc = 27;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                _pc = 34;
            }
            56 => {
                _pc = 57;
            }
            57 => {
                _pc = 58;
            }
            58 => {
                let _ = free(&[v24]);
                _pc = 59;
            }
            59 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x5a44c0 | source=crates/kr-app/src/cheat_js.rs:? | blocks=102 | chunks=3
#[allow(dead_code)]
struct Locals5A44C0 {
    a1: i64,
    a2: i64,
    ptr: i64,
    ptra: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i32,
    v29: i64,
    v3: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v37: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v5: u64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0x5a44c0 | source=crates/kr-app/src/cheat_js.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a44c0_part0(l: &mut Locals5A44C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a44c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (l.a2 != 0_i64) { 1 } else { 101 });
        }
        1 => {
            l.v2 = 0_i64;
            return Some(2);
        }
        2 => {
            l.v40 = l.v2;
            l.v3 = (336_i64.wrapping_mul(l.v2));
            l.v4 = (l.a1.wrapping_add(l.v3));
            l.v5 = ((l.a1.wrapping_add((l.v3.wrapping_add(32_i64)))) as u64);
            l.v39 = (l.a1.wrapping_add(l.v3));
            return Some(if ((l.v5 as i64) <= 3_i64) { 3 } else { 34 });
        }
        3 => {
            return Some(if ((l.v5 as i64) != 0_i64) { 4 } else { 33 });
        }
        4 => {
            l.v33 = (l.a1.wrapping_add((l.v3.wrapping_add(40_i64))));
            l.v20 = 0_i64;
            l.v35 = (l.a1.wrapping_add((l.v3.wrapping_add(32_i64))));
            return Some(5);
        }
        5 => {
            l.v21 = (l.v33.wrapping_add((88_i64.wrapping_mul(l.v20))));
            return Some(if ((l.v21.wrapping_add(80_i64)) >= 5_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = free(&[(l.v21.wrapping_add(64_i64))]);
            return Some(7);
        }
        7 => {
            l.v22 = (l.v21.wrapping_add(8_i64));
            l.v23 = (l.v21.wrapping_add(16_i64));
            return Some(if (l.v23 != 0_i64) { 8 } else { 19 });
        }
        8 => {
            l.v24 = (l.v22.wrapping_add(31_i64));
            return Some(9);
        }
        9 => {
            return Some(match (l.v24.wrapping_sub(31_i64)) {
                0_i64 => 11, /* unrecovered variant at 0x5a44c0 */
                _ => 13, /* unrecovered default arm at 0x5a44c0 */
            });
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(17);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if (l.v24 == 216_i64) { 14 } else { 15 });
        }
        14 => {
            l.v25 = l.v22;
            let _ = free(&[(l.v24.wrapping_sub(23_i64))]);
            l.v22 = l.v25;
            return Some(15);
        }
        15 => {
            return Some(17);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v24 = (l.v24 as i64).wrapping_add(40_i64);
            l.v23 = (l.v23 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v23 != 0_i64) { 9 } else { 18 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (l.v21 != 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = free(&[l.v22]);
            return Some(21);
        }
        21 => {
            l.ptra = (l.v21.wrapping_add(32_i64));
            l.v26 = (l.v21.wrapping_add(40_i64));
            return Some(if (l.v26 != 0_i64) { 22 } else { 29 });
        }
        22 => {
            l.v27 = (l.ptra.wrapping_add(3_i64));
            return Some(23);
        }
        23 => {
            l.v28 = ((l.v27.wrapping_sub(6_i64)) as i32);
            return Some(if (((l.v28 as i64) == 12_i64) || (((l.v28 as i64) == 13_i64) || ((l.v28 as i64) == 14_i64))) { 24 } else { 27 });
        }
        24 => {
            l.v29 = (l.v27.wrapping_sub(1_i64));
            let _ = sub_5a44c0(&[l.v29, l.v27]);
            return Some(if ((l.v27.wrapping_sub(2_i64)) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = free(&[l.v29]);
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v27 = (l.v27 as i64).wrapping_add(4_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v26 != 0_i64) { 23 } else { 28 });
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.v21.wrapping_add(24_i64)) != 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = free(&[l.ptra]);
            return Some(31);
        }
        31 => {
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v20 != l.v35) { 5 } else { 32 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(90);
        }
        34 => {
            l.v37 = (l.v4.wrapping_add(40_i64));
            l.v41 = (l.v4.wrapping_add(48_i64));
            return Some(if (l.v41 != 0_i64) { 35 } else { 88 });
        }
        35 => {
            l.v6 = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 63 });
        }
        37 => {
            l.v34 = l.v6;
            l.v7 = (l.v37.wrapping_add((88_i64.wrapping_mul(l.v6))));
            return Some(if ((l.v7.wrapping_add(10_i64)) >= 5_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = free(&[(l.v7.wrapping_add(8_i64))]);
            return Some(39);
        }
        39 => {
            l.v8 = (l.v7.wrapping_add(1_i64));
            l.v9 = (l.v7.wrapping_add(2_i64));
            return Some(if (l.v9 != 0_i64) { 40 } else { 51 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x5a44c0 | source=crates/kr-app/src/cheat_js.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a44c0_part1(l: &mut Locals5A44C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a4240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v10 = (l.v8.wrapping_add(31_i64));
            return Some(41);
        }
        41 => {
            return Some(match (l.v10.wrapping_sub(31_i64)) {
                0_i64 => 43, /* unrecovered variant at 0x5a44c0 */
                _ => 45, /* unrecovered default arm at 0x5a44c0 */
            });
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(49);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (l.v10 == 216_i64) { 46 } else { 47 });
        }
        46 => {
            l.v11 = l.v8;
            let _ = free(&[(l.v10.wrapping_sub(23_i64))]);
            l.v8 = l.v11;
            return Some(47);
        }
        47 => {
            return Some(49);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v10 = (l.v10 as i64).wrapping_add(40_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v9 != 0_i64) { 41 } else { 50 });
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (l.v7 != 0_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = free(&[l.v8]);
            return Some(53);
        }
        53 => {
            l.v12 = l.v7;
            l.v13 = (l.v7.wrapping_add(4_i64));
            l.v32 = l.v12;
            l.v14 = (l.v12.wrapping_add(5_i64));
            return Some(if (l.v14 != 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(63);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if ((l.v32.wrapping_add(3_i64)) != 0_i64) { 58 } else { 59 });
        }
        58 => {
            let _ = free(&[l.v13]);
            return Some(59);
        }
        59 => {
            l.v6 = (l.v34.wrapping_add(1_i64));
            return Some(if ((l.v34.wrapping_add(1_i64)) == l.v41) { 60 } else { 62 });
        }
        60 => {
            return Some(89);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(36);
        }
        63 => {
            l.v15 = 0_i64;
            l.ptr = (l.v12.wrapping_add(5_i64));
            return Some(64);
        }
        64 => {
            return Some(if (2_i64 != 0_i64) { 65 } else { 87 });
        }
        65 => {
            return Some(if (((l.v13.wrapping_add((32_i64.wrapping_mul(l.v15)))).wrapping_sub(12_i64)) <= 2_i64) { 66 } else { 82 });
        }
        66 => {
            l.v16 = (l.v13.wrapping_add((32_i64.wrapping_mul(l.v15))));
            l.v17 = (l.v16.wrapping_add(2_i64));
            l.v18 = (l.v16.wrapping_add(3_i64));
            return Some(if (l.v18 != 0_i64) { 67 } else { 79 });
        }
        67 => {
            l.v19 = (l.v16.wrapping_add(2_i64));
            return Some(68);
        }
        68 => {
            let _ = sub_5a4240(&[(l.v19.wrapping_add(32_i64))]);
            return Some(if ((l.v19.wrapping_add(320_i64)) >= 3_i64) { 69 } else { 73 });
        }
        69 => {
            let _ = free(&[(l.v19.wrapping_add(304_i64))]);
            return Some(if (l.v19 >= 7_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = free(&[(l.v19.wrapping_add(8_i64))]);
            return Some(72);
        }
        72 => {
            return Some(77);
        }
        73 => {
            return Some(if (l.v19 >= 7_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(71);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v19 = (l.v19 as i64).wrapping_add(336_i64);
            l.v18 = (l.v18 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v18 != 0_i64) { 68 } else { 78 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v14 = l.ptr;
            return Some(if ((l.v16.wrapping_add(1_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x5a44c0 | source=crates/kr-app/src/cheat_js.rs:? | blocks=80..102
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5a44c0_part2(l: &mut Locals5A44C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[l.v17]);
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (0_i64 == l.v14) { 83 } else { 85 });
        }
        83 => {
            return Some(57);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(64);
        }
        86 => {
            return Some(64);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = free(&[l.v37]);
            return Some(90);
        }
        90 => {
            return Some(if ((l.v39.wrapping_add(320_i64)) >= 3_i64) { 91 } else { 95 });
        }
        91 => {
            let _ = free(&[(l.v39.wrapping_add(304_i64))]);
            return Some(if (l.v39 >= 7_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = free(&[(l.v39.wrapping_add(8_i64))]);
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            return Some(if (l.v39 >= 7_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(93);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v2 = (l.v40.wrapping_add(1_i64));
            return Some(if ((l.v40.wrapping_add(1_i64)) != l.a2) { 2 } else { 100 });
        }
        100 => {
            return Some(101);
        }
        101 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5a44c0 | size=1013B | source=crates/kr-app/src/cheat_js.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5a44c0(mut a1: i64, mut a2: i64) {
    let mut l = Locals5A44C0 {
        a1,
        a2,
        ptr: 0_i64,
        ptra: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i32,
        v29: 0_i64,
        v3: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v37: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5a44c0_part0(&mut l, _pc),
            1 => sub_5a44c0_part1(&mut l, _pc),
            2 => sub_5a44c0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
